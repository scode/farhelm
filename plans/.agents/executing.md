# Picking and executing a plan

How an executor picks a plan, claims it, runs it, blocks, delivers, gives a claim back and closes, with the step numbers
every other file cites. Executors and drainers read all of it before step 1 of `plans/.agents/executing.md`, "Executing
one plan", since steps 9, 10 and 12 and the paragraphs after step 12 govern work that starts at step 6. The planner
reads it to write goal files that match it, and the landing monitor reads it for the shared bookkeeping files listed
under `plans/.agents/executing.md`, "Picking: "pick a plan to execute", "execute the next plan"", and the cold read of
step 10.

## Picking: "pick a plan to execute", "execute the next plan"

Those requests, and "use the planning system and pick one item to execute", mean: pick one plan by the judgment in this
section, then execute it. "Execute the next plan in order" takes the first eligible plan regardless of conflicts.
"Execute plan X" takes X if it is eligible and otherwise says why (in flight, held, blocked, waiting on a dependency)
and stops; it does not wait. A held plan stays held even when named: only the maintainer's "unhold plan X" schedules it.

A plan is eligible when it is `pending` and every plan it runs after is gone from `INDEX.md`. A `held` plan is never
eligible, and neither is a plan that runs after one.

Unlanded work is every listed plan that is in flight, or that has open `plan/<slug>/*` PRs whatever its state (including
a pending plan that has PRs from an earlier round). When judging a candidate, its own PRs do not count.

The judgment: take the oldest eligible plan unless it conflicts with unlanded work. A conflict means that whichever of
the two lands second would have to redo design work, not just merge text. That is the case when:

- both change what the same user action, state transition or rule does;
- one changes an interface, invariant, data format or wire message that the other's new code relies on (a shared test
  helper's guarantees included);
- one moves, splits or renames code the other edits;
- both change the same rule of the module spec tree (the same rule ID) in different directions.

The following kinds of overlap are not conflicts on their own: edits to different concerns in the same function;
neighboring lines, or a comment next to the other plan's code; comments or docs describing behavior the other plan
changes; adjacent rules in one spec file, their summary lines included; each plan adding its own entries to an
exhaustive match, a list, a registry, a manifest, a screenshot or golden set, or a shared test callback; renaming a
local name inside a shared test helper that the other plan does not edit, where no caller or test can see a difference
(no path, name or value they read changes); and a guess at which functions or files a plan with no PR yet will edit
(what its goal file says it will change, in whatever terms, still counts under the cases above). The landing monitor's
careful rebase absorbs overlap of those kinds, and skipping plans over it left executors idle beside eligible work.

Touching the same crate or the same file is not enough on its own either, and these shared bookkeeping files never
count: `TODO.md`, `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, `review_feedback_queue/` (its index and the
feedback files PRs delete), `releasing/changelog.d/`, `website/docs-notes.d/`, and `plans/`. Adding a schema version to
the helm's or the supervisor's database never counts either: two plans that each append the next migration step (with
its fresh-schema statements, version stamp and historical-schema fixtures) only collide at the end of the ladder, and
whichever lands second renumbers its step at rebase (`.agents/careful-rebase.md`). Two plans that change the same table
or column still conflict on that ground. Bumping the wire protocol version (`PROTOCOL_VERSION` in `farhelm-proto`) never
counts for the same reason: two plans that each take the next number only collide on the constant, the test that pins it
and the comments and spec sentences that cite the number, and whichever lands second moves past main's number at rebase
(`.agents/careful-rebase.md`). Two plans that change the same message variant, struct or field still conflict on that
ground.

Skipping a plan for a conflict does not, on its own, hold back newer candidates that conflict with it: a burst of small
plans may go ahead of a big one that touches what they touch. What bounds the big one's wait is its pass count, which
`queue status` shows on every eligible or blocked plan as `passed over N`: the number of other plans claimed while it
was eligible or blocked. Once N reaches the script's limit, status marks the plan `(overdue)`. Skip any candidate that
would conflict with an eligible overdue plan, wherever that candidate sits in the queue, so the conflicting unlanded
work drains and the overdue plan starts. Between overdue plans that conflict with each other, the one listed first goes
first. A blocked overdue plan holds nothing back while it waits for its answer, but its count keeps growing, so it does
not go back to the end of the line when answered. If every eligible plan is skipped, take nothing.

To judge, read `queue status`, the candidates' plan files, and for unlanded work its plan file and the `gh pr diff` of
its open PRs. Record the pick and its reasoning in the executor log.

The executor log and the plan's working log are records (`plans/.agents/outside-files.md`, "Files outside the
repository"): `cargo xtask records path executor` and `cargo xtask records path plan/<slug>` print their directories,
and the steps below push them, per `plans/.agents/outside-files.md`, "When records are pushed", right before each step
that changes GitHub. An operational failure (exit 1, or a `cargo` build failure) stops the flow before that step, while
a usage error (exit 2) is a bad command line to fix and rerun, as that file says.

## Executing one plan

**Exception for the 59 pending outcomes recorded in #6855.** For a plan carrying the instruction
`Defer spec review to landing (#6855)` for one of those outcomes, skip the independent spec reviews in steps 8 and 11
while the work follows the plan. The landing monitor normally checks the same work again. With no executor review, the
first condition for skipping that check fails, so the monitor reviews the full rebased change even in a round of one.
Record “Spec review deferred to landing (#6855)” in the log and delivery report.

Before each push and again before delivery, compare the actual change with the plan, including its approved spec edits
and decisions. If execution diverges from the plan or you cannot tell, use the normal reviews below for the rest of the
run, covering the whole change before delivery. A choice the plan leaves to the executor is within plan. Keep the spec
reading, checks, approval requirements, code review, tests and user-facing text review in either case. This exception
does not let the executor decide an unapproved change that needs the maintainer.

1. Read the executor log (`log.md` in the directory `cargo xtask records path executor` prints). If it records a claim,
   `jj git fetch` and run `queue status` (and `queue history <slug>` where the line alone does not settle it), then go
   by the verb the log says you were running:
   - Nothing pending (you were working on the plan): if the line carries your claim id, resume at step 5; otherwise the
     claim was released while you were away.
   - `claiming`: your id on the line means the claim landed; resume at step 5. Otherwise it never landed: clear the log
     entry and pick afresh, with no notification.
   - `unclaiming`: your id still on the line means the `unclaim` never landed; run it again. Once it has landed, finish
     the close it was part of: step 12 if the plan is still unclaimed, or, if another executor has claimed it since, the
     reset for a released claim (`plans/.agents/close-reset.md`, "Clean-main boundary"), recorded in the executor log
     only.
   - `blocking` or `delivering`: if `history` shows that commit with your claim id, it landed, whatever the line says
     now (the monitor or a review may already have moved on); finish closing (step 12). If not and your id is still on
     the line, run the verb again. Otherwise the claim was released.

   A released claim means: drop it from the executor log, push nothing more for that plan and write nothing more to its
   working log, run the reset for a released claim (`plans/.agents/close-reset.md`, "Clean-main boundary"), and continue
   with a fresh pick. A release is the maintainer's own doing, so it is not worth a notification.
2. Apply the clean-main boundary, then run `cargo xtask records settings` and follow `plans/.agents/outside-files.md`,
   "The maintainer's settings". If the slot is paused, stop here and do what that section says instead of the rest of
   this step. Otherwise run `queue status` and pick (`plans/.agents/executing.md`, "Picking: "pick a plan to execute",
   "execute the next plan""). Nothing picked: the round is over.
3. Claim. Generate a claim id (`python3 -c 'import secrets; print(secrets.token_hex(3))'`), write slug, id and
   `claiming` to the executor log, push it (`cargo xtask records push executor -m 'claim <slug>'`), then
   `queue claim <slug> --claim <id>`. Exit 10 means someone else got there first: pick again, reusing the analysis you
   already have for the remaining candidates. Exit 3 is ambiguous: settle it before claiming anything else, by the
   exit-3 rule under `plans/.agents/queue.md`, "States, and the script that moves them". Run `queue status`; if the line
   carries your id, the claim landed. If it still shows `pending`, run the same `claim` again with the same id and
   settle that result the same way. If it shows someone else's claim, the plan is theirs: clear the entry from the
   executor log and pick again. Never move on with a claim still uncertain: the executor log records one claim, so a
   second pick would lose track of the first, and a first claim that landed late would then sit in flight with nobody
   working on it.
4. Re-check. Run `queue status` again. If a plan claimed since your pick conflicts with this one (the judgment under
   `plans/.agents/executing.md`, "Picking: "pick a plan to execute", "execute the next plan""), give the claim back
   (write `unclaiming` to the executor log, push `executor`, then `queue unclaim`) and pick again from step 2, whose
   boundary brings the checkout up to the `main` the unclaim just moved. The exception is a plan that was overdue when
   you picked it, racing one that was not: keep the overdue one, and the other plan's executor gives way. When neither
   or both were overdue, only the plan listed later in `INDEX.md` gives way, so that two executors that claimed
   conflicting plans at the same moment do not both give theirs back.
5. Run `jj git fetch`, then read the plan file from the freshly fetched `main@origin`, including any `## Decisions`. The
   fetch in step 2 came before the pick and the claim, so the local `main@origin` can predate a revision or an answer to
   this plan that landed in between; the claim itself goes through GitHub and does not update it. Then run
   `cargo xtask records path plan/<slug>`: its `log.md` is the plan's working log, wherever the goal file says the log
   lives (`plans/.agents/outside-files.md`, "Files outside the repository"), and its `notes/` holds what earlier holders
   left for you. Open your claim in the log with an entry naming your slot and claim id. On a resume, read the
   maintainer's settings again (`plans/.agents/outside-files.md`, "The maintainer's settings"): they say where this
   plan's slow builds and suites run.
6. Set up the base from the clean `main@origin` working copy. If the plan has open `plan/<slug>/*` PRs (a resume), track
   those bookmarks, rebase that stack onto `main@origin` as a careful rebase (`.agents/careful-rebase.md`), and build on
   its tip; otherwise start a new change on `main@origin`. Either way, mark the start of the plan's builds for the prune
   at close (`plans/.agents/close-reset.md`, "Pruning build leftovers"). Conflicts in the shared bookkeeping files
   listed under `plans/.agents/executing.md`, "Picking: "pick a plan to execute", "execute the next plan"" are
   mechanical: keep both sides. A conflict that needs a design decision is a block (step 10). A plan PR the maintainer
   closed without merging is the maintainer rejecting it, unless a Decisions entry says otherwise: block with that as
   the question rather than rebuilding it or carrying on above it. Once this base is set up, stay on it for the rest of
   the run: do not rebase onto `main@origin` again between PRs or before delivery.
7. Resume check, whenever the plan has a working log or open PRs. Read the whole working log, the open PRs, and the
   Decisions, then write a "where this stands" entry in the working log: what is built and pushed, what is half done,
   what the latest decision asks for, and what comes next. GitHub is authoritative for what was pushed: the log was last
   pushed before the holder's last GitHub step, so it may lack an entry naming the last code push, or may end with an
   intent whose GitHub step never ran; go by what GitHub shows. Nobody inspects another holder's checkout or scratch
   directory: whatever an earlier holder did not push is gone, and what it left for you is in the record's `notes/`. A
   sub-agent then checks the entry against the same sources. Reconcile any disagreement before working. If the plan
   cannot be reconciled, block with that as the question (step 10), so that it reaches the landing monitor rather than
   stopping the next executor the same way. Always start your own resource watchdog.
8. When the settings read in step 2 (or step 5, on a resume) give this slot boats or the SSH test worker, run the plan's
   slow builds and tests there, in this step and in step 11, starting with the first one. The few reasons to run one
   locally instead are in `plans/.agents/outside-files.md`, "The maintainer's settings".

   Run the plan file as the goal. For a single plan, set the harness's goal to it if the harness lets the model set its
   own goal; otherwise, and always within a drain, behave exactly as if it were the harness-provided goal under the
   outer request. A drain does not register each plan as a harness goal, because a plan that blocks could not be cleared
   to make room for the next one. Do not rebase the stack onto `main@origin` mid-run — not between PRs, not because
   `main` moved underneath (protocol or schema bumps, bookkeeping updates, or overlapping files), and not to avoid later
   conflicts. Rebasing mid-stack duplicates work across concurrent executors and compounds cost on long stacks; the
   landing monitor owns the single serialized careful rebase onto `main@origin` when the plan lands
   (`plans/.agents/landing.md`, "A landing round", step 2). If you or a reviewer notices `main` has moved in a way that
   affects the stack, note it for the report and keep building on the step-6 base. A plan's `## Release note` section is
   the maintainer's entry for the release, not part of the goal: each PR still leaves the changelog fragment
   `AGENTS.md`, "Changelog fragments", asks for, describing what that PR built. Where what got built departs from the
   plan's entry (a renamed control, a part left out, a limitation the entry does not mention), the fragment's context
   paragraphs say how, so the release agent can flag the entry (`releasing/.agents/changelog.md`, "Plans' release
   notes"). Never edit the section itself. Do not edit user-facing docs pages under `website/src/content/docs/` (other
   than `custom-agent-contract.md` for CLI custom-agent contract changes) or `scripts/docs-shots/` while executing a
   code/spec plan (`website/AGENTS.md`, "Regular changes do not edit docs pages"); if a subtle gotcha would otherwise be
   easy to miss from the diff and `CONTRACT/`, drop a brief pointer note in `website/docs-notes.d/` instead. On any
   qualifying PR, finish its ordinary code-review gate and resolve its code-review findings before launching the
   spec-compliance review, so code fixes do not invalidate an already completed spec review and force a repeat. Every PR
   that edits a spec file (a module's CONTRACT or INTERNALS, a product part, a `SHARED/` contract, a manifest, or a
   `spec-lore/` HISTORY change that alters a maintainer confirmation or retired ID) gets one complete spec-compliance
   review (`.agents/spec-compliance-review.md`, one per shard when the routing is split, each told whether it is the
   lead, as its "Fan-out over shards" says) before the push that first carries the edit, given the diff inputs that
   file's "Inputs" section names: the PR's base and head as git commit ids, the goal file with its `## Decisions`, and
   its `## Spec compliance` section. On a PR that edits no spec file, screen its actual effects against the plan's
   `## Spec compliance` `### Must change` list and `.agents/spec-compliance-review.md`, "Checks beyond the verdicts"
   ("Co-change prompt": public interfaces, wire messages, database schema, CLI surface, installer/updater): if a planned
   spec edit is missing, add it in this PR; if an unplanned boundary or concern changed, or you are unsure whether an
   obligation changed, run this review even without a spec edit. Ordinary code-only PRs need no step-8 spec review
   (normal code review and step 11 cover them). That holds for every plan, including one whose goal file predates the
   review or does not mention it. Resolve findings and decide the follow-up tier under
   `.agents/spec-compliance-review.md`, "Repeating a review": close purely local wording, comment and history fixes
   without a review (Tier 0, without restarting ordinary code review, scope reassessment or unaffected runtime checks);
   on an intermediate PR of a multi-PR plan, defer non-behavior spec or `HISTORY.md` fixes with no newly routed paths
   (`--since <prev>` reports `newly_routed` empty) to step 11 (Tier 1a); run a fresh blind delta review via
   `scripts/spec-for --diff <base>..<head> --since <prev>` when routing expanded or a localized spec or code fix
   requires verification (Tier 1b); and run a full all-shard rerun only on root or category 1/2 rule changes, broad
   redesigns or broken coverage (Tier 2) — or block under step 10 when a finding needs the maintainer or cannot be
   resolved within the plan. For a genuine one-PR plan, one spec review commissioned for both step 8 and step 11 scopes
   (exact base, final candidate, full plan reconciliation, current `## Decisions` and complete coverage) satisfies both
   steps.
9. Before every push of a plan bookmark, confirm step 8's spec-review trigger and code-only screen still hold for the PR
   as amended (and, for a PR that already had a spec-compliance review, check any amendment since the last reviewed
   revision against `.agents/spec-compliance-review.md`, "Repeating a review", using Tier 0, Tier 1a, Tier 1b `--since`
   or Tier 2 as applicable), then run `queue status` and confirm the line still carries your claim id. If it does not,
   stop pushing and treat the claim as released (step 1). Then push the records
   (`cargo xtask records push plan/<slug> executor -m 'push <bookmark>'`), then the bookmark. After each push, record
   the pushed commits in the working log.
10. Blocking: when the remaining work waits on a decision only the maintainer can make (the goal file's unattended
    fallback), push everything that is consistent, then write the question for the Blocked section
    (`plans/.agents/maintainer-writing.md`, "Writing for the maintainer"). Have a sub-agent cold-read it, asking whether
    the maintainer could decide from this text alone and whether it breaks public-repo hygiene, and revise until it
    passes. Write `blocking` to the executor log, push `plan/<slug>` and `executor`, run
    `queue block <slug> --claim <id> --question <file>`, and close (step 12). Do not notify: the landing monitor answers
    the block or notifies the maintainer about it (`plans/AGENTS.md`, "Notifications"). A rule change that needs the
    maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") and that the plan's
    `## Spec compliance` section and Decisions do not approve is such a decision, whether you or the review found it:
    block explaining the product impact and the concrete decision needed in plain terms (with the rule's ID only as a
    searchable reference, its current text, and the proposed new text), rather than editing the rule or building around
    it.
11. Finishing: when the done criterion holds, do not rebase the stack onto `main@origin`. Leave the careful rebase onto
    `main@origin` to the landing monitor (`plans/.agents/landing.md`, "A landing round", step 2), so every finished plan
    goes through one serialized rebase at landing. Have the spec-compliance review run (one per shard when the routing
    is split, each told whether it is the lead, as its "Fan-out over shards" says) on the whole stack, from the stack's
    base commit (the parent of its bottom PR from step 6, not a freshly fetched `main@origin`) to its tip, with the
    inputs step 8 names (unless a one-PR plan's combined step-8 review already covers the final candidate and current
    `## Decisions` with complete coverage and no changed premise). This full fresh blind stack pass is the pre-delivery
    backstop that covers every step-8 Tier 1a deferral as well as cross-PR interactions. Fix every finding tagged "fix
    in this work" in the owning PR, restructuring rather than correcting on top, and decide the follow-up tier under
    `.agents/spec-compliance-review.md`, "Repeating a review" (Tier 1a deferral never applies at step 11; close locally
    verified text fixes under Tier 0; when a stack fix amends a PR and needs review, use a Tier 1b fresh blind delta
    review routed by `scripts/spec-for --diff <stack-base>..<new-tip> --since <prev-tip>` — or a Tier 2 full whole-stack
    rerun when required — adding the amended PR's own diff command only if later PRs reverted a path out of the net
    stack diff, and giving both commit ranges so one review covers both obligations without doubling shards). A finding
    tagged as needing the maintainer is a block (step 10), and an incomplete outcome is never delivered on: supply or
    fix what it names and rerun the missing coverage, or block (step 10) when that cannot be done within the plan. Next,
    if the whole stack's net diff adds or modifies any user-visible in-app wording (GUI labels, headings, help text,
    tooltips, dialogs, errors, notices, placeholders, menus, or end-user CLI output), run one holistic user-facing text
    review over `<stack-base>..<tip>` per `.agents/user-facing-text-review.md` (hard-coded to `gemini-4-neon` at `high`
    effort via Antigravity; never run per-PR at step 8). Fold accepted wording fixes back into their owning PRs, update
    any affected hardcoded-string unit tests (and GUI goldens if rendered scenes changed), verify affected tests pass
    and check `.agents/spec-compliance-review.md`, "Repeating a review" (pure UI-copy fixes close locally under Tier 0;
    run Tier 1b `--since` only if a spec rule's scope changed). For a plan with a `## Effort` section, confirm the
    completed TODO(s) are gone and include the reassessment and next-step recommendation in the report. Leave the brief
    alone for ordinary code plans or when the goal leaves it to review. Otherwise, for research and investigation plans,
    confirm the stack records the findings and open questions in a dedicated section of the linked brief and
    `python3 -B scripts/todo-picker.py check` passes (`efforts/AGENTS.md`, "Reassessment"). Leave `Status:`, existing
    direction and decisions unchanged. Only plan review adds `## Review of <plan-slug>` or new TODOs for the effort.
    Never take later steps on the strength of the brief. Before writing the report, fold any small, obvious, unambiguous
    detail you or a reviewer noticed into the owning PR instead of leaving it as a report leftover (`plans/AGENTS.md`,
    "Trivial fixes go in the work, not the report"). Then write the report (`plans/.agents/maintainer-writing.md`,
    "Writing for the maintainer"), saying what the spec-compliance review concluded (distinguishing "reviewed clean at
    this revision", "reviewed, then verified via delta review", and "reviewed, then corrected locally"), any record-only
    finding the maintainer should see, and what the user-facing text review concluded (or that it was skipped because no
    user-facing text changed), and have a sub-agent cold-read it, asking whether the maintainer could approve or ask for
    a follow-up from it alone, whether every leftover says why it was left over, and whether it breaks public-repo
    hygiene. Revise until it passes, write `delivering` to the executor log, push `plan/<slug>` and `executor`, and run
    `queue deliver <slug> --claim <id> --report <file>`. The plan is now `[complete]`, and the monitor lands it from
    there.
12. Close: return to clean `main` with the reset under `plans/.agents/close-reset.md`, "Clean-main boundary", prune
    build leftovers (`plans/.agents/close-reset.md`, "Pruning build leftovers"), stop its resource watchdog, write a
    closing entry for the plan in the executor log that names any paths the reset discarded and roughly what the prune
    freed, clear the claim from the executor log, and push `executor`. The closing entry goes to the executor log, not
    the plan's: once the claim has ended, nothing writes the plan's record, because a new holder may already be
    appending to it. Closing ends the plan's resume-log protocol and its review demands, as an express stop; the next
    plan starts its own.

`block` or `deliver` exiting 10 means the claim was released while you worked: push nothing more (no bookmark and no
plan record), record it in the executor log only, run the reset for a released claim (`plans/.agents/close-reset.md`,
"Clean-main boundary"), and prune build leftovers. To give a claim back for any other reason (the maintainer stops the
flow mid-plan, a `gh` login that expired, a disk alert that cannot be cleared), push what is consistent, write the
working log, write `unclaiming` to the executor log, push `plan/<slug>` and `executor`, run `queue unclaim`, and close
(step 12). Notify unless the maintainer asked for the stop: an expired login or a full disk stops every plan on the
machine until someone fixes it, and the plan goes back to `pending`, where the landing monitor does not pick it up. If
pushing the consistent work failed (the expired login, say), close with the reset for a released claim instead of the
full one, so the unpushed work at least stays in this checkout for the maintainer, and say so in the working log and the
notification. No later claimer looks for it there: the next holder starts from what GitHub and the plan's record hold.

To notify, follow `plans/AGENTS.md`, "Notifications". An executor notifies only when it stops in a way the landing
monitor will not pick up, whatever a plan's goal file says. A block and a delivery both reach the monitor through the
queue, so neither notifies: the monitor answers a block or notifies the maintainer about it, and lands a delivery (its
report reaches the maintainer through `REPORTS.md`). An executor that dies cannot notify at all. Nothing in the planning
system watches for that: keeping the executors and the landing monitor running is the maintainer's job, done out of
band, and taking a claim away from an executor (`plans/.agents/release-help.md`, "Releasing: "release plan X"") is a
manual action the maintainer takes only once that executor is gone.
