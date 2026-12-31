# Landing

The landing monitor: starting and resuming, a landing round with its cross-plan review and each plan's spec-compliance
review, blocking or stopping a landing, answering blocks on the maintainer's behalf, and waiting between rounds. The
landing monitor reads it before reading its log, and again at every round boundary (`plans/AGENTS.md`, "Flows and
reading lists"). The release plan X flow cites its flags.

## Landing: "monitor for complete plans", "land the complete plans"

NOTE: Landing does not wait for the maintainer. Executors deliver finished plans as `[complete]`, the monitor lands
them, and the maintainer reads the reports afterwards (`plans/.agents/reviewing.md`, "Reviewing the plans: "review the
plans""). That makes the monitor's own review of what it lands the last check before main, so it is done on purpose, not
by letting version control report conflicts.

"Monitor for complete plans" runs landing rounds until the maintainer says stop, waiting in between. "Land the complete
plans" is one round, then stop. Run either in its own checkout, and only one at a time: landing claims keep two monitors
from landing the same plan, but each would review what it is about to land without seeing what the other lands.

The mechanical steps in this file have commands in `scripts/plans-landing/`, whose `README.md` lists them in the order a
round uses them: `landing.py` for the round's steps and the monitor log, `idle-watch.ts` for the wait between rounds,
and `notify.sh` for notifications. They carry out this file's rules and change none of them; where the two disagree,
this file wins. Every decision (conflict resolutions, the review, the checks, the notes' text, blocking) stays with the
monitor.

### Starting and resuming

Read the monitor log first: `log.md` in the directory `cargo xtask records path landing` prints
(`plans/.agents/outside-files.md`, "Files outside the repository"). Check for the ntfy topic file (`plans/AGENTS.md`,
"Notifications"), unless the log already records the maintainer's choice to run without notifications. If the log
records a landing claim, `jj git fetch` and run `queue status` and `queue history <slug>`, then go by the verb the log
says you were running:

- Nothing pending (you were landing it): if the line carries your claim id, carry on with that plan from step 2 of the
  round in `plans/.agents/landing.md`, "A landing round", after the cross-plan review that opens the round (main may
  have moved while the monitor was down). Read which of its PRs GitHub shows merged rather than trusting the log's list,
  since a merge may have happened after the log was last written. If the line no longer carries your id, the maintainer
  released the claim: clear it and leave the plan to the next round.
- `starting`: your id on the line means the claim landed; carry on as in the first item of this list. Otherwise it never
  landed: clear it.
- `blocking`, `stopping` or `recording`: if `history` shows that commit with your claim id, it landed; clear the claim
  from the log, and for `blocking` or `stopping` notify, since the crash may have come before the notification went out.
  If not and your id is still on the line, run the verb again. Otherwise the maintainer released the claim: clear it and
  leave the plan alone.

A dirty working copy found here belongs to the recorded landing (a rebase or a fix in progress): carry on with it when
the landing carries on, and reset it the way an executor's close does (`plans/.agents/close-reset.md`, "Clean-main
boundary") when the claim was cleared. Only a dirty working copy with no recorded claim aborts the start, as the
clean-main boundary says.

Then write `running` to the Status section. If the log's newest round entry is an `r<n> started` entry (no `r<n> ended`
follows it), round `<n>` was under way: resume it from its record, `round/<n>` (`cargo xtask records path round/<n>`).
Otherwise start a round. Before continuing past the opening review verify the recorded checkpoint against current inputs
as below. Regenerate the inventory and run `check` on the saved ledger. Resume only unfinished or invalidated groups and
repeat reconciliation. Rebuild missing evidence from the current stacks if old commits or notes are unavailable. A
missing checkpoint confers no coverage. Reverify a recorded skip instead. `landing.py round-start` refusing a number
because its record already holds a round means the same thing: that round was started, so resume it rather than starting
another.

### Pushing the monitor's records

The monitor's log and the current round's text files are records, pushed per `plans/.agents/outside-files.md`, "When
records are pushed": `cargo xtask records push landing round/<n> -m '<what comes next>'`, or `push landing` outside a
round. Push right before anything that changes GitHub (a landing claim verb, `answer`, `block`, a push of a rebased
stack, marking a PR ready, a merge, a TODO or docs PR), and also at moments that change nothing on GitHub but that a
replacement monitor would otherwise repeat: before each notification you send (except the one reporting that a records
push failed), right after recording a block as left for the maintainer, when stopping, and at the end of every round.
`scripts/plans-landing/landing.py` does the pushes its own commands need (`claim`, `land`, `record`, `land-docs-prs`,
`round-end`); push by hand before the GitHub steps you take yourself. A usage error (exit 2 from a hand-run `records`
call or from `landing.py`, or running `cargo xtask` from a subdirectory) is a bad command line to fix and rerun before
proceeding (`plans/.agents/outside-files.md`, "Files outside the repository"). An operational records failure (exit 1
from `records`, a `cargo` build failure, or a records failure inside a `landing.py` command) means: do not take that
step, notify, leave any landing claim where it is (this is not a block and not a `stop-landing`), write `stopped` with
the reason to the Status section, and stop. Writing the log needs the records remote too, since `path landing` fetches
first; when it cannot be reached, write the Status line by hand in `log.md` in the directory `path landing` printed
earlier (the landing slot's clone: `log.md` in `farhelm/landing/` under `~/.fh-records/clones/landing/`).

### A landing round

Apply the clean-main boundary, then run `cargo xtask records settings` and follow `plans/.agents/outside-files.md`, "The
maintainer's settings": a paused monitor starts no round and answers no block, and the other settings say where this
round's slow builds and suites run. A round resumed from its record reads them too, and is finished even when paused.

Then run `queue status` and record the main commit id it prints
(`scripts/plans-landing/landing.py round-start --round <n>` runs it and records that commit and the round's `[complete]`
plans in the round's record, `round/<n>`). `<n>` is one more than the newest round number in the monitor log's
`r<n> started` entries, which `round-start` writes itself (and `round-end` writes `r<n> ended`); `round-start` refuses a
number whose record already holds a round. Bulky outputs (the diffs) go in a scratch directory of the round's own, never
in the record. Look at its flags:

- `complete, no open PRs, merged ...`: a landing merged the whole stack and stopped before `landed`, and its claim was
  released. Finish it in this round: claim it with `start-landing`, confirm from GitHub that the merged PRs are the
  plan's whole stack (the report's PR list), and run `landed` with those numbers and notes that say the landing was
  finished after a released claim. Nothing else about it needs doing, and its dependents wait until it is recorded.
- `complete, but no open PRs and none found merged`: the plan's PRs were closed, and nothing moves until the maintainer
  decides what happens to it; notify, and leave it. Search can lag a fresh merge by a minute, so look again on the next
  round before believing it.
- `landing, no open PRs` on a landing claim that is not yours: another monitor or an interrupted one, which only the
  maintainer can sort out; notify and leave it.

Any other flag is for information and needs nothing. These flags stay up across rounds, so notify for each once (per
claim id, or per plan for the second), and keep what has been notified in the monitor log's `## Monitor state`.

Handle each `[blocked]` plan per `plans/.agents/landing.md`, "Answering blocks", unless the log already leaves that
specific block for the maintainer. Answering takes nothing from the round: a blocked plan is not landed, and an answered
one goes back to an executor.

If no plan is `[complete]`, the round is over: end it with `landing.py round-end` like any other round. Every round, an
empty one included, ends with `round-end`, whose `r<n> ended` entry is what marks it finished for a resume and for
anyone reading the log.

Only a round with at least one stack in `plans.txt` counts toward priority, even if the monitor ends up blocking that
stack. `round-start` saves the expedited plan's ticket in `expedite.txt` alongside the round's plans. `round-end`
reserves the next claim for that plan if the same wait is still active, before recording the end. An empty round or a
request made during the round gives executors no full round to try independent work.

NOTE: A round's plans are fixed when it starts: the plans this `queue status` shows as `[complete]`, and no others. Land
every one of them (merged, or blocked, or given back) before claiming anything else. A plan that completes while the
round runs belongs to the next round, which starts as soon as this one ends (`plans/.agents/landing.md`, "Waiting
between rounds"), however small it looks and however much it overlaps the plans in flight. Every executor builds and
tests on main, so each hour a finished plan waits unmerged is an hour of other work on a staler main than it could have.
Do not:

- claim (`start-landing`) a plan that completed after the round started, even to "review it in parallel";
- add such a plan to the round's stack, or restack the round to fit it in;
- restart a round's combined checks so that they also cover a newly completed plan;
- hold back a plan whose checks have passed so that it can merge together with plans that are still being checked;
- treat a watcher wake-up during a round as a reason to change the round. Note the newly completed plans in the monitor
  log and leave them `[complete]`.

On 2026-10-10 a round that started with three plans grew to nine this way, one claim at a time, and nothing merged for
about two hours.

Blocks do not wait for the next round: a plan that blocks while a round runs would otherwise sit until the round ends,
which can be an hour or more with browser tests. When a round has plans to land, start
`scripts/plans-landing/idle-watch.ts --blocks-only --baseline-from <the round's status head>`, with
`--ignore-blocked <slug>` for each block the monitor log records as left for the maintainer, as a background command
whose exit wakes the session (run the way `plans/.agents/watching.md`, "Drain and keep monitoring", runs the watcher),
and record its task handle and baseline in the monitor log. It wakes only for a plan that is blocked now and was not at
its baseline. On a block wake (`watcher exit 0: changed ...` or `blocked <slug>`), run `queue status`, answer per
`plans/.agents/landing.md`, "Answering blocks", each `[blocked]` plan in it not already left for the maintainer, and
restart the watcher with that status's head as baseline and any block left for the maintainer added to
`--ignore-blocked`. A block the monitor made itself at landing and is already answering needs only the restart. The
council can deliberate beside the round's checks. Keep its record PR separate from the stack under test ("Answering
blocks" below). TODO entries stay pending in the monitor log until the round ends, as step 4 there says. A block wake
never changes the round: the list above still holds, and a plan that completed meanwhile waits for the next round. If it
exits with a usage or argument error (`wake watcher exit 2: usage: ...` or an `idle-watch.ts` argument error), fix the
command line and start it again once. Any other exit means the mid-round wake is not working: record it in the log and
carry on without it, since the round's end answers blocks anyway. Stop it before starting the watcher between rounds.

Before anything merges, review on purpose what has landed on main since each complete plan's stack was based, and what
is about to land together: the diffs, not the titles, read against each other. Look for interactions that produce no
textual conflict: something one change renamed or repurposed that another relies on, a contract a new caller assumes
that another change altered, a new caller of changed code, a changed invariant, lock or ordering, a rule change in a
spec file that another change now contradicts. `.agents/careful-rebase.md` lists the kinds; apply them across the whole
set, not one stack at a time. Follow the cross-plan reading list in `plans/AGENTS.md`, "Flows and reading lists".

Have one fresh-context reader do this independently by default. Skip this reader only in a one-plan round where the
round's stack verifies conditions (c) and (d) of step 2. Check the actual paths of intervening commits and compare net
diffs. Record that evidence and recheck it at step 2 and before merging. If it no longer holds, run the independent
interaction check before merging. Step 2 still applies, including full review for deferred plans.

For an independent read follow `scripts/plans-landing/README.md`, "Accounting for a cross-plan read". Prepare RANGES
from the stacked Git IDs and consecutive main segments between bases. Map each plan to its intervening segments. Verify
the endpoints against the round, including all plans and intervening main. Run
`scripts/plans-landing/cross-review.ts prepare RANGES NEW_DIR` in the checkout with scratch paths. Both reads use its
patches. Give the reader the directory, RANGES, segment map, combined tip ID, goals with Decisions, delivered ranges,
each range's head checkout and routing command, and the cross-plan reading list. Keep every handoff neutral, including
supplements. Never supply your conclusions, other reviewers' findings or proposed fixes. A split rule listing alone
never calls for another reader. If the diffs cannot fit, divide by area with every hunk assigned. Each reader reports
changed callers, contracts, state, ordering and assumptions even when it found no bug. One independent lead compares
across areas and opens the hunks behind possible interactions. Add a specialist only for a named risk the lead cannot
cover. For a step 2 interaction use `.agents/spec-compliance-review.md`, "Choosing the landing review", item 5.

Have the independent lead collect the readers' dispositions in one ledger and run
`scripts/plans-landing/cross-review.ts check RANGES LEDGER` before returning a verdict. Return the first counts even if
later checks pass. Finish uncovered work and rerun until it passes. Record your own conclusions before opening theirs.
Verify the ranges and run the check yourself on the independent ledger. Compare the judgments, resolve disagreements and
complete missing reads or failed routing before merging. Return only open or invalidated work to the reader, then repeat
the closing comparison. The check verifies accounting only. Review the evidence too. Only this cross-plan check can
resume its reader. Never count a resumed specialist toward step 2. Fixes still follow
`.agents/spec-compliance-review.md`, "Repeating a review".

At each handoff back from the lead, copy the small text checkpoint to `cross/<snapshot>/` inside the round record
(number snapshots from 1, one per inventory). Include RANGES, the segment map, goal and Decisions revisions, the ledger,
its concise supporting notes, open work and first counts. Keep your own judgments separate. Push with the next ordinary
records push. Patches, inventories and raw findings stay in scratch. Give a replacement reader the open questions and
evidence without earlier verdicts on the work it must judge.

If a verdict-changing interaction was missed because a rule went unread, log the failed case and add a standing
`cross full` line naming the affected modules and rule files to the monitor log's `## Monitor state`. Check for these
lines every round. Require both reads to cover the full must-read sets of shards touching those areas from then on,
starting immediately. Pass those scopes to the reader without the verdict.

When inputs change (including a rebase, fix or dropped plan), check what changed against the rest of the round. Keep the
original ranges for an unchanged merge of a reviewed tree and bookkeeping-only main movement after the snapshot,
verifying that equivalence and checking for changed goals or Decisions first. For changed ranges prepare a fresh
inventory. Carry forward only dispositions matched to unchanged material with unchanged dependencies, remapping IDs
after comparison. Never just replace the digest. Recheck affected interactions and the final comparison and verify
coverage again. If the independent read was skipped, keep checking the skip conditions instead. Record the round's
review separately from step 2 per `.agents/spec-review-measurement.md`, "Recording a pass".

Fix what is obvious as part of the landing — including small, unambiguous details belonging to the plan (such as a
missing validation-inventory entry or a trivial one-line fix) rather than parking them in the landing notes
(`plans/AGENTS.md`, "Trivial fixes go in the work, not the report"); a conflict that needs a design decision blocks the
plan it concerns (the paragraph after the numbered list in this section), and the round goes on with the others. Use
`landing.py bases` and `stack` in `scripts/plans-landing/` for the bases and stacked plans in queue order with their
conflicts listed. When the independent read is skipped, the monitor still checks the plan and intervening main.

Then, for each `[complete]` plan in queue order:

1. Claim it. Generate a claim id (`python3 -c 'import secrets; print(secrets.token_hex(3))'`), write slug, id and
   `starting` to the monitor log, push the records, then `queue start-landing <slug> --claim <id>`. Exit 10 means it is
   no longer complete (the maintainer abandoned or released it): skip it. Exit 3 follows the rule under
   `plans/.agents/queue.md`, "States, and the script that moves them". `landing.py claim` does this step.
2. Fetch, and rebase its stack onto `main@origin` as a careful rebase. Conflicts in the shared bookkeeping files listed
   under `plans/.agents/executing.md`, "Picking: "pick a plan to execute", "execute the next plan"" are mechanical: keep
   both sides. When this plan and something already on main each added a database schema version, renumber this plan's
   step per `.agents/careful-rebase.md`, whether or not the rebase reported a conflict; likewise when each bumped the
   wire protocol version, move this plan's bumps past main's latest number per the same file, judging from the plan's
   diff before the rebase. Main has moved since the review before step 1 if an earlier plan just landed; check what that
   plan changed against this one again. Then run the spec-compliance review on the rebased stack — unless all four
   clean-rebase skip conditions hold: (a) step 11 completed a valid spec-compliance review of the delivered stack with
   no unresolved findings or coverage gaps, (b) this plan is the only plan in the round, (c) since the stack's
   pre-rebase base, `main` gained only the shared bookkeeping files listed under `plans/.agents/executing.md`, "Picking:
   "pick a plan to execute", "execute the next plan"" (`TODO.md`, `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`,
   `review_feedback_queue/`, `releasing/changelog.d/`, `website/docs-notes.d/`, `plans/`), and (d) the rebase changed
   nothing in the stack's own net diff (no conflict resolution, no schema or protocol renumbering and no edits, verified
   by comparing the pre-rebase and rebased diffs). When all four hold, skip the landing spec-compliance review and
   record that basis in the landing notes. Verify (a) and choose the review per `.agents/spec-compliance-review.md`,
   "Choosing the landing review", using the delivery report and `log.md` in `cargo xtask records path plan/<slug>` (read
   only). For an unchanged, already reviewed stack, normally use one independent reader plus any targeted specialists
   and sampled audit. Deferred or unverified reviews get full coverage. Tell each reviewer its scope, target and lead
   assignment. Give it the stack's pre-rebase base, the rebased range and the ranges of the round's other plans, as git
   commit ids, with the plan's goal file and its `## Spec compliance` section. An incomplete outcome is never landed on:
   supply or fix what it names and rerun the missing coverage, or block the plan (the paragraph after this list) when
   that cannot be done as part of the landing. Fix a "fix in this work" finding as part of the landing when the fix is
   obvious — and fold in any small, unambiguous detail a reviewer noted as optional or `record only` when it meets
   `plans/AGENTS.md`, "Trivial fixes go in the work, not the report" — and decide the follow-up tier under
   `.agents/spec-compliance-review.md`, "Repeating a review" (close locally determined fixes under Tier 0, run a Tier 1b
   fresh blind delta review via `scripts/spec-for --diff <rebased-base>..<new-tip> --since <prev-tip>` for localized
   fixes, or run a Tier 2 full rerun on root/category 1/2 changes, broad redesigns or broken coverage). One that needs a
   design decision, and any finding tagged as needing the maintainer, blocks the plan (the paragraph after this list);
   `plans/.agents/landing.md`, "Answering blocks", then handles that block like any other.
3. Confirm no PR in the stack touches `plans/`, and that a code/spec plan does not edit user-facing docs pages under
   `website/src/content/docs/` (except `custom-agent-contract.md`) or `scripts/docs-shots/` (`website/AGENTS.md`,
   "Regular changes do not edit docs pages"). If a code/spec plan slipped unintended user-facing docs edits into a PR,
   strip them at landing (leaving an optional factual pointer note in `website/docs-notes.d/` if they surfaced a
   non-obvious gotcha) rather than landing them. Do not re-run `.agents/user-facing-text-review.md` at landing unless
   the landing rebase or fix itself introduces or edits user-visible in-app wording.
4. Run the checks the rebase calls for, per `AGENTS.md`, "Tests and validation", and `.agents/validation.md`. Whatever
   else they are, they include `python3 -B scripts/spec-for check` on the rebased stack's tip, as a gate: nothing merges
   while it reports an error. Fix an error the rebase caused as part of the landing, and check any fix against
   `.agents/spec-compliance-review.md`, "Repeating a review" (using Tier 0 local close, Tier 1b `--since <prev-tip>`
   delta review against the last reviewed head — or the clean rebased tip step 2 verified against step 11 if step 2
   skipped — or Tier 2 when required); one that needs a design decision blocks the plan like a failing check without an
   obvious fix. When the settings read at the round's start give this slot boats or the SSH test worker
   (`plans/.agents/outside-files.md`, "The maintainer's settings"), or the maintainer has asked for Tensorlake in this
   flow, run the slow builds, lints and suites there per `.agents/boat.md`, `.agents/test-worker.md` or
   `.agents/tensorlake.md`, within the budget the maintainer gave.
5. Land the stack with `landing.py land`. It puts all of the plan's commits on main in one go, after which GitHub shows
   each PR as merged, and records them in the monitor log. When it stops, its message says why; once that is dealt with,
   run it again and it goes on from there. If GitHub keeps showing a PR open although its commit is on main,
   `queue landed` will refuse, so keep the claim and notify instead of blocking the plan. Never push main by hand:
   moving it before GitHub has registered the rebased branches makes GitHub close PRs without merging them. If `land`
   cannot be used, merge bottom-up per `jjstack` instead, marking each PR ready as it lands. Before each merge done that
   way, run `queue claim-check <slug> --claim <id>`, never the much slower `queue status`, and merge only if it exits 0.
   If it exits 10, the maintainer released the claim, so stop landing that plan and treat it as released
   (`plans/.agents/landing.md`, "Starting and resuming"); for any other exit see `plans/.agents/queue.md`. Bookkeeping
   commits make main move often, so a merge refused because the base branch changed means re-read and retry, not stop
   (`land` retries by itself, but stops when main gained anything else while it ran); if main gained non-bookkeeping
   changes, check them against the stack (running step 2's landing spec-compliance review if step 2 had skipped on the
   bookkeeping-only rule and reassessing the review choice for changed interactions), and if a PR head had to be edited
   before merging, check the delta against `.agents/spec-compliance-review.md`, "Repeating a review" (Tier 0, Tier 1b
   `--since <prev-tip>`, or Tier 2 as applicable). `land` makes the same claim check before it pushes the branches and
   again before it moves main, and then compares main with the tree the checks tested (`landing.py tested` records it
   when they start).
6. Write the landing notes. They become the report's `### Landing` section, which the maintainer reads after the fact,
   so follow `plans/.agents/maintainer-writing.md`, "Writing for the maintainer", and `plans/AGENTS.md`, "Public-repo
   hygiene", and use `####` or deeper headings if any. Say what else landed in the same round or since the stack was
   based and whether any of it interacted with this plan, which independent checks step 2 ran or why it skipped on a
   clean bookkeeping-only rebase, which fixes the landing made and why (distinguishing fixes closed locally, verified
   via delta review, or re-reviewed in full), any leftover or follow-up the landing leaves behind with a brief
   explanation of why it is a leftover (`plans/.agents/maintainer-writing.md`, "Writing for the maintainer"), the checks
   run, reused and skipped (as redacted commands and recorder run ids, per `.agents/test-evidence.md`), and anything in
   the executor's report that the landing made untrue. Check the report against every council answer in the plan's
   Decisions. Supply any missing account of the block and decision in the landing notes, including the confidence level,
   tradeoff and record link. This also covers plans delivered under older instructions. `landing.py assemble-notes`
   fills the round's shared checks into a plan's notes and rewraps them.
7. Write `recording` to the monitor log, push the records, then
   `queue landed <slug> --claim <id> --merged <every PR number that landed> --notes <file>`, which refuses while any of
   the plan's PRs is still open and checks that each named PR merged. Clear the claim from the monitor log, and return
   to a clean `main` (`jj new main@origin`). `landing.py record` does the log and `queue landed` parts.

When a landing needs a decision only the maintainer can make (a conflict that needs a design choice, checks that fail
without an obvious fix, a PR closed without merging), push nothing that is not consistent, then write the question per
`plans/.agents/maintainer-writing.md`, "Writing for the maintainer", naming which of the plan's PRs already merged and
what main now holds of the plan. Have a sub-agent cold-read it as in `plans/.agents/executing.md`, "Executing one plan",
step 10, write `blocking` to the monitor log, push the records, run `queue block <slug> --claim <id> --question <file>`,
return to a clean `main`, answer the block per `plans/.agents/landing.md`, "Answering blocks" (which notifies only for a
block left for the maintainer), and go on with the next plan.

A failure that is not a decision (an expired GitHub login, a disk that is full) is the monitor's own problem: write
`stopping`, push the records, run `queue stop-landing <slug> --claim <id>` if it can still reach GitHub, write `stopped`
with the reason to the Status section, push the records again, notify with the reason, and stop. A plan left in
`[landing]` because even that failed shows up in `queue status` for whoever looks next, and `release plan X` returns it
to `[complete]`.

Validation during a landing never ends on a clock. Do not pass the recorder's `--timeout`, wrap a command in `timeout`,
or give any other hard-coded deadline the power to kill a test run or a build. A deadline picked before the run starts
is a guess about how slow the machine and the failures will be, and a run killed at that minute reports everything it
had not reached as "did not run", which is evidence of nothing. Start a long run in the background with nothing that
ends it on a timer. If you want to look at it after a while, arm something that only wakes you: a watcher on the run's
log, or the harness's own scheduled wake-up. On waking, investigate: read the progress and the failures so far, then
keep waiting, start a narrower run, or stop this one on purpose because what it is still doing no longer helps. Stopping
a run is that decision, made with the evidence in hand, never a timer's. Time limits that belong to a suite itself, such
as Playwright's per-test timeout or the nextest configuration's slow-test settings, are unaffected. Where the harness
caps how long a background command may live, use the longest cap it allows and wake well before it, so the cap is never
what ends the run.

### Answering blocks

Apply this to blocks from executors and from landing, even when the maintainer is present. A status request changes
nothing. If a decision already covers the question, use it. Send a plain test failure back for repair. In either case
skip the council and go straight to writing the answer. For any unsettled product choice, including one the monitor
would otherwise leave for the maintainer, consult the product council before answering or notifying.

1. Read `product-council/AGENTS.md`, `product-council/PRINCIPLES.md` and `product-council/.agents/convening.md` in full.
   Follow the convening procedure through debate, verification and landing the record. Give the council the original
   problem and relevant decisions, including what has already merged. Mark reserved questions as usual. If the monitor's
   checkout is busy, use a separate clean checkout of main under the monitor's scratch directory for the council PR.
   Push the monitor records from its own checkout before GitHub writes. Log the plan, blocking claim or commit, run
   directory and record PR so a resume can finish the same consultation. Recheck the block on main before acting. If it
   changed, discard the stale answer and reassess. Reuse an already landed record for the same block.
2. Apply the outcome to each question:
   - **Confident or tentative** — once the record is on main, follow the council's choice on the maintainer's behalf.
     This delegation covers reserved product choices too. It does not supply a separately required authorization
     (`AGENTS.md`, "Unattended runs"). Check for approvals already given. If any required approval is missing, leave the
     plan blocked and notify with the recommendation and the approval still needed.
   - **Deadlocked** — leave the plan blocked and notify the maintainer. Explain the competing positions or missing fact
     in conversation and link the record. Never break the tie yourself. One unresolved question holds the plan.
   - If a member fails, follow `product-council/AGENTS.md`, "A missing model stops the council". Leave the block in
     place and notify if the council cannot finish. Continue with unrelated plans.

   For a block left for the maintainer, record its slug, blocking claim or commit, reason and any council record in the
   monitor log's `## Monitor state`, push immediately, then notify once per block per `plans/AGENTS.md`,
   "Notifications". Ignore only that block while waiting. Stop here for this block. A later block on the same plan gets
   a fresh decision.

   When all questions are settled, write the answer per `plans/.agents/maintainer-writing.md`, "Writing for the
   maintainer", and `plans/AGENTS.md`, "Public-repo hygiene". Identify the monitor as acting under this delegation. For
   each council choice give its outcome, the decision, tradeoff, any remaining uncertainty and a link to the record.
   Require the executor to include the original block and the choice in the report as an FYI or possible follow-up. A
   later change of mind is a follow-up.
3. Record the answer you are about to give in the monitor log, push the records, and run
   `queue answer <slug> --decision <file>`, never with `--hold`, which is the maintainer's to ask for. A plan that
   blocked while on hold goes back on hold by itself; it still needs the answer. Exit 10 means someone else answered or
   changed the plan first: leave it. Verify that the original question and answer appear together under `## Decisions`
   on main. This is how the next executor gets the decision even if it claims the plan immediately.
4. For every judgment call the answer makes (not for a plain instruction to fix failing tests), add a TODO entry: one
   entry per call, in TODO.md's `## Plan decisions to revisit` section, never another bucket, starting with a bold
   `**Revisit <the decision>.**` handle and saying what was decided on the maintainer's behalf, on which date, for which
   plan (use ``From plan `<slug>`.``, never a `Plan:` assignment), and what the alternative was. Land the entries as a
   TODO-only PR per `jjstack`, on the latest main, with `dprint check TODO.md` and
   `python3 -B scripts/todo-picker.py check`. Report unrelated pre-existing dangling assignments and carry on. CI runs
   only on demand, so land without waiting for checks. Do it from a clean `main` in the monitor's checkout, never while
   a check run or a landing is using that checkout; until then, keep the pending entries in the monitor log's
   `## Monitor state`. `landing.py land-docs-prs` opens and lands such a PR from a committed bookmark and a message
   file.
5. Do not notify: nothing waits on the maintainer. Record the answer and the TODO PR in the monitor log.

### Waiting between rounds

A monitor the maintainer's settings pause waits as `plans/.agents/outside-files.md`, "The maintainer's settings", says,
not as this section does.

"Monitor for complete plans" waits the way a monitoring executor does (`plans/.agents/watching.md`, "Drain and keep
monitoring"), with the same watcher run the same way, except for its role, what its exits mean, and a `--max-wait 6600`
that makes it wake about every 110 minutes even when nothing changed. That wake exists only to catch a complete or
blocked plan the watcher should have woken for and did not, and `idle-watch.ts` handles it without waking the agent
unless a round is due. Nothing in it judges whether other agents are alive: keeping the executors running is the
maintainer's job, done out of band. The monitor also wakes for a plan that blocks, which it answers
(`plans/.agents/landing.md`, "Answering blocks"); during a round, the blocks-only watcher that
`plans/.agents/landing.md`, "A landing round", starts does that instead.

Before starting the watcher at the end of a round, stop the round's blocks-only watcher (its exit is then ignored, like
that of any watcher the agent stopped itself), and measure the checkout with `du -sh` on its directory. If it reports
more than 50 GB, run `cargo clean` in the checkout and delete the one-off outputs listed in
`plans/.agents/close-reset.md`, "Pruning build leftovers", once nothing the round started is still building or testing,
even though the next round's first build is then slower. The monitor builds and tests every plan it lands in this one
checkout and, unlike an executor, prunes nothing between plans; its checkout reached 350 GB that way on 2026-10-18.
`landing.py round-end` returns to a clean `main`, abandons the local copies of the round's merged PR heads, writes the
round's `r<n> ended` entry, pushes the records, and prints the checkout's size and a `queue status` whose head is the
watcher's baseline.

`scripts/plans-landing/idle-watch.ts` runs the watcher below and handles its `idle` exit itself as the list says
(`queue status`, then a restart with the same commit), waking the session only for a change, an actionable flag, a block
it was not told to ignore, a watcher usage error, or an error that retrying cannot fix (HTTP 401, 403 or 404). Run it
the way the watcher is run.

- Start
  `scripts/plans-watch.sh --repo <OWNER/NAME> --baseline-from <commit> --wake-check <checkout>/scripts/plans-queue.py --wake-for lander --max-wait 6600`,
  where `<commit>` is the main commit id printed by a `queue status` run when the round has finished, not the one from
  its start. If that status still shows a `[complete]` plan with open PRs (one whose landing claim was released during
  the round, or one delivered while it ran), run another round instead of waiting: the watcher only wakes for what
  changes after its baseline, so anything already complete there would wait for an unrelated change. With
  `--wake-for lander` it exits only when a plan is `[complete]` with a report it did not have at that commit (newly
  delivered, delivered again after a follow-up, or given back to `[complete]` by a release), or when a plan is
  `[blocked]` that was not blocked at that commit. Record its task handle and the commit in the monitor log.
- `changed` (status 0): run a round.
- `idle` (status 10): run `queue status`. If it shows a `[complete]` plan with open PRs, or a `[blocked]` plan not left
  for the maintainer, run a round: the watcher should have woken for it, and this catches any way it did not. Otherwise
  act on its flags only (as at the start of a round), then start the watcher again with the same commit.
- `error:` (status 3): if the line mentions HTTP 401 or 403, the GitHub login needs the maintainer; notify, write
  `stopped` with the reason, and stop. Otherwise keep restarting the watcher with `--interval 1800 --max-wait 3600`, as
  executors do (`plans/.agents/watching.md`), until one exits `changed` or `idle`, which also restores the default
  interval and cap; an outage still being retried is not notified.
- `usage:` (status 2 from `plans-watch.sh`, `wake watcher exit 2: usage: ...` with status 0 from `idle-watch.ts`, or an
  `idle-watch.ts` argument error such as `--baseline-from is required` with status 1): the command line is wrong. Fix
  the arguments from the error line and start the watcher again once; if that also fails with a usage error, notify,
  write `stopped` with the reason, and stop.
- Anything else: notify, write `stopped` with the reason, and stop.

Rewrite the Status section on every wake, at the end of every round, when stopping, and whenever you check on a long
validation run, so whoever reads it sees what the monitor last did; when the maintainer says stop, write
`stopped <time>: stopped by the maintainer` and push the records. "Land the complete plans" writes
`stopped <time>: one round finished` when its round ends, since no watcher follows it. The monitor notifies only for the
conditions this section names (a block it left for the maintainer, a landing it could not finish, the `queue status`
flags listed under "A landing round", and monitoring that stopped for any reason other than the maintainer), each of
which can stop progress until the maintainer acts. A landing that went through is not worth a notification; it shows up
in `REPORTS.md` for the next review.
