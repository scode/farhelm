# Read Direct-Agent Bulk-Replace Eligibility Under One Coherent Lock

Add a single-lock snapshot helper on DirectAgentHandle and an entry_info_with_direct helper so check_bulk_replace cannot
split-read direct-agent status and conversation.

## Goal

Execute the recorded triage outcome `## trailing-bulk-replace-direct-agent-split-lock.md` (`fix code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/bulk-replace-direct-agent-snapshot/01-bulk-replace-atomic-snap`, and draft PR on
`scode/farhelm`.

`Supervisor::check_bulk_replace` (`crates/farhelm-supervisor/src/service/core.rs`) currently reads
`direct.carried_run()`, `direct.status()`, and `super::status::entry_info(entry)` across three unsynchronized reads,
allowing host adoption or an in-flight conversation report between reads to let bulk Replace delete a resumable
direct-agent session. Add a single-lock snapshot helper on `DirectAgentHandle` (locking `shared.state` before
`shared.status`, matching `close_if`'s lock order, without cloning the transcript) and use it via an internal
`entry_info_with_direct` helper in `status.rs`.

### Acceptance criteria

- Add a single-lock snapshot helper on `DirectAgentHandle` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs`)
  locking `shared.state` then `shared.status` (without cloning the transcript) returning
  `(DirectStatus, Option<Conversation>, continues_no_conversation)` coherently.
- Add an internal `entry_info_with_direct` helper in `crates/farhelm-supervisor/src/service/status.rs` and use that
  single snapshot for both the eligibility check and `SessionInfo` construction in `Supervisor::check_bulk_replace`
  (`crates/farhelm-supervisor/src/service/core.rs`).
- Add a unit regression test proving an uncommitted conversation read atomically with status causes `check_bulk_replace`
  to refuse.
- Remove `review_feedback_queue/trailing-bulk-replace-direct-agent-split-lock.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-bulk-replace-direct-agent-split-lock.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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

- Triage outcome `trailing-bulk-replace-direct-agent-split-lock.md` (`fix code`, clearly-settled rule, ~100-line size
  gate; narrowed to the remaining uncommitted-conversation split-lock TOCTOU since `#5542` fixed `replaying`).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `crates/farhelm-proto/CONTRACT.md` (`R-M429Y`), `CONTRACT/session-list.md` (`R-CH7N8`),
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-BQ832` lock ordering).
- Do NOT expose `continues_no_conversation` on `CoreStatus` (format-1 `.view.json` goldens pin `CoreStatus`).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Follow `close_if`'s exact lock order (`shared.state` then `shared.status`) in the snapshot helper without cloning
  transcript events.

## Implementation outline

Add the single-lock snapshot helper on `DirectAgentHandle` (`direct_agent/runtime.rs`), add `entry_info_with_direct` in
`service/status.rs`, wire `Supervisor::check_bulk_replace` (`service/core.rs`) to use the one snapshot, and add a
regression test.

### Planned paths

- `crates/farhelm-supervisor/src/direct_agent/runtime.rs`
- `crates/farhelm-supervisor/src/service/status.rs`
- `crates/farhelm-supervisor/src/service/core.rs`

### Planned PR

1. **`plan/bulk-replace-direct-agent-snapshot/01-bulk-replace-atomic-snap`** — implements
   `## trailing-bulk-replace-direct-agent-split-lock.md` (`fix code`), including any listed spec/manifest/history
   updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and
   changelog fragment (if required).

### Validation

- Run targeted supervisor tests covering bulk Replace and direct-agent runtime via `python3 scripts/record-test-run.py`.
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
`cargo xtask records path plan/bulk-replace-direct-agent-snapshot` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/bulk-replace-direct-agent-snapshot/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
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
`farhelm-plan-bulk-replace-direct-agent-snapshot-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/bulk-replace-direct-agent-snapshot` record
directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file,
the executing session's scratch directory, and any worktree or build directory created on another filesystem, at a
60-second interval with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's
Monitor pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run
`watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal`
requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/bulk-replace-direct-agent-snapshot/01-bulk-replace-atomic-snap`. Keep
the PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup
commits on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/bulk-replace-direct-agent-snapshot` and `executor` records first (`plans/.agents/outside-files.md`, "When records
are pushed").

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

Record consequential implementation choices in `plan/bulk-replace-direct-agent-snapshot`'s `log.md` with a scannable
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

The goal is achieved when draft PR `plan/bulk-replace-direct-agent-snapshot/01-bulk-replace-atomic-snap` exists on
GitHub, satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review
gate, passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible
text changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/service/status.rs crates/farhelm-supervisor/src/service/core.rs
```

### Must honor

- `R-M429Y` (`farhelm-proto/CONTRACT.md`) & `R-CH7N8` (`CONTRACT/session-list.md`): Bulk Replace refuses resumable or
  unverifiable direct-agent sources.
- `R-BQ832` (`direct_agent/INTERNALS.md`): Preserve lock ordering (`shared.state` then `shared.status`).

### Must change

None.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (closes split-lock TOCTOU on bulk Replace deletion;
  opened `farhelm-proto/CONTRACT.md`, `CONTRACT/session-list.md`, `CONTRACT/destructive-consent.md`); all others **No**.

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

> Blocked on 2026-12-22 (claim a95385).
>
> ### What this was about
>
> Replacing several sessions at once ("bulk Replace") starts a new session for each selected one and deletes the old
> one. It must refuse a session whose agent still has a conversation to resume, because deleting the session loses the
> way back to that conversation.
>
> For an agent Farhelm runs directly, without a terminal (today only Antigravity (ACP)), that check looked at the
> agent's state several times in a row. If the agent named its conversation and then exited around those looks, Farhelm
> could see an ended session with nothing to resume, and delete it. The window is a fraction of a second. A code review
> found it; no report of it happening is known.
>
> Triage decided to fix this by looking once, and set a limit: stop and ask if the code, tests and docs come to more
> than about 100 changed lines.
>
> ### What is built
>
> The fix is complete in one draft PR (#5967) and has passed its code review and its check against the product rules.
> Bulk Replace now takes a single look at the agent and decides from that. A new test covers an ended agent whose
> conversation was never saved: it fails on the old check and passes on the new one. No test reproduces the exact
> timing. The 459 related tests that were run all pass.
>
> One behavior is stricter than before. If an agent has ended and the last thing Farhelm heard from it names a
> conversation that was never saved, bulk Replace now refuses that session. The user can still replace it on its own,
> which gives up that conversation. Restart works only if Farhelm manages to save the conversation when it tries again;
> otherwise it is refused too, as it was before this change.
>
> ### The question
>
> Counting code, tests, comments and spec metadata, the change adds 149 lines and removes 46, over the limit of
> about 100. That leaves out the changelog note and the triage and review-queue records, which the limit excludes, so
> GitHub shows more. Is that acceptable?
>
> - **Land it as it is (recommended).** The extra lines add no new feature. They come from letting the session list and
>   bulk Replace build a session's row with the same code, and from tests and comments. The cost is a larger change to
>   the code that builds every session's row in the list, which the existing tests cover.
> - **Ask for a smaller version.** Bulk Replace would decide from one look, but build the row it compares from a second
>   one. That departs from the single look triage asked for, since the two can again describe different moments. The
>   code reviewer found no version well under the limit that still does what triage asked. The size of this version has
>   not been worked out.
> - **Drop it.** The rare loss described above stays possible.

The maintainer's answer:

The landing monitor answered this on the maintainer's behalf (`plans/.agents/landing.md`, "Answering blocks").

Land the fix as it is (option 1): 149 added and 46 removed lines instead of about 100. The limit was there to catch a
fix that turns out to be more than a small one. This one adds no feature, and the extra lines are tests, comments and
one shared way to build a session's row. The smaller version would look at the agent twice again, which is what triage
asked to stop doing.

The stricter case is fine too: bulk Replace now refuses an ended agent that last named a conversation Farhelm never
saved. That keeps the user from losing the conversation without being told, and they can still replace that session on
its own. Say so in the changelog entry if it doesn't already.

Nothing else is left to build. Write the delivery report and deliver.

If the maintainer later sees this differently, that is a follow-up, not a reason to stop the plan.
