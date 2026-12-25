# Clear the 197 dropped findings from the review queue

The maintainer decided to drop 197 review findings. This plan takes them out of the queue in one PR, so they no longer
wait for a plan. Nothing changes for someone using Farhelm.

## Goal

- Every entry of `TRIAGE_OUTCOMES.md` whose Outcome is `discard` and whose Execution is this plan is gone from that file
  and stands, otherwise unchanged, at the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field. There were
  197 when this plan was written.
- The finding's file under `review_feedback_queue/` and its line in `review_feedback_queue/INDEX.md` are gone for each
  of them, and for nothing else. The index still matches the files that remain.
- No code comment points at a file that this removes.
- No code, rule or behavior changes.

## Outcomes

All entries of `TRIAGE_OUTCOMES.md` with Outcome `discard` whose Execution names this plan, in ledger order. Each says
"Remove the feedback file and its index entry. No change to code or rules." The entries hold the decisions in full and
are binding. An entry with any other Outcome, or planned elsewhere, is not part of this plan.

## Decisions already made

From the maintainer, on 2026-12-24:

- The 197 findings are dropped, by several answers that each entry quotes. A `discard` says that a finding is not worth
  the maintainer's time now, not that it is wrong.
- All of them go in one PR ("One for all 197"). This is their exception to one PR per outcome in
  `review_feedback_queue/.agents/execute-outcomes.md`.

From the planner:

- A script in the session's scratch directory does the move, because moving 197 entries by hand invites a slip. It is
  not committed: the job is done once.
- The one code comment that cites a dropped finding's file is reworded rather than left dangling. Other findings,
  council records, reports, plans and review history that name a dropped finding stay as they are. They are records, and
  the archive resolves the name.

## Implementation outline

1. Select the entries by their Outcome and Execution fields, not by a list of names. If a selected entry's file or index
   entry is already gone, move the entry anyway and say so in the PR.
2. Move each entry to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` in ledger order. Only its Execution field changes, to say
   that the finding was dropped as decided, with the change ID, the bookmark and, once it exists, the PR's link.
3. Delete the finding files and their index lines. An index entry can be wrapped over several lines; the whole entry
   goes.
4. In `crates/gui/farhelm-gui/src/direct_agent/tests.rs`, the doc comment of
   `a_hold_begun_by_a_card_over_a_dismissed_display_does_not_blame_the_window` cites
   `review_feedback_queue/trailing-transcript-links-left-stale-dismissed-bounds.md` and says "Until that is fixed".
   Refer to the NOTE on `TranscriptLinks::left` in `crates/gui/farhelm-gui/src/direct_agent/links.rs`, which explains
   the leftover, and say plainly that the hold must not advise a larger window. The rest of the comment and the test
   stay. At planning this was the only reference in code, scripts or instruction files to a file that goes; search once
   more for references added since, and treat them the same way.
5. Prove the result with the script's own checks, against the base commit: every entry of the two ledger files before is
   in exactly one of them after, with the same text apart from Execution; apart from files already gone in step 1, the
   removed files equal the selected entries; every remaining file has an index entry and the other way round.

Nothing here needs a product test: the only Rust change is a comment. Run the formatters on the changed files,
`python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py`, and the checks `.agents/validation.md` names
for these paths. The PR's type is `chore`, so it needs no changelog fragment.

## PR stack

| PR | Bookmark             | Findings                      | Size                                 | Rules edited |
| -- | -------------------- | ----------------------------- | ------------------------------------ | ------------ |
| 1  | `01-remove-findings` | all `discard` entries, one PR | 197 files deleted, 197 entries moved | none         |

## Dependencies

None. Other plans remove their own findings from the same shared files, and the landing monitor's rebase keeps both
sides.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/drop-settled-findings`: after claiming the plan, find its directory with
`cargo xtask records path plan/drop-settled-findings`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/drop-settled-findings/<nn>-<short-name>`. Never mark a
PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-drop-settled-findings-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

This plan changes no behavior and no rule. The execution-time review in `plans/.agents/executing.md`, "Executing one
plan", steps 8 and 11, still applies, and `.agents/spec-compliance-review.md`, "Repeating a review", decides whether it
is repeated. A rule change that needs the maintainer is a block.

### Must honor

- R-7RPY1 (the reworded comment cites it): the advice about a larger window appears only when the display did not fit in
  the window or could only be shown over the link itself.

### Must change

None.

### Concerns

All of them: no. The change moves bookkeeping text, deletes findings and rewords one comment. It touches no wire
message, saved data, restart or update path, installer, command-line surface, outbound connection, credential, trust
decision, destructive action, or per-agent or per-provider branch.

## Release note

No release note needed.
