# plans/ rules

This directory holds a queue of planned work. A plan is a goal file written by the `scode-build-goal` skill, for one
TODO.md entry or one triaged review outcome by default. Group related follow-ups from landed plans as described under
"Follow-up TODO entries" below. Executing a plan means running it the way `/goal` would. Any number of executors work
through the queue at once, each in its own checkout and each holding one plan at a time. A finished plan lands without
waiting for the maintainer: one monitor merges what the executors finish, and the maintainer reads each landed plan's
report afterwards, then approves it or asks for a follow-up. Only a blocked plan waits on the maintainer before anything
moves.

NOTE: A plan is not a design document or a spec. It is the instructions for an unattended run that builds the work as a
stack of PRs. The module spec tree (`AGENTS.md`, "Farhelm agent instructions") stays authoritative over anything a plan
says: a plan changes a rule only through a spec edit it carries as an explicit step, approved at planning when the rule
needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer").

After a compaction or resume, re-read this file, every file in your role's reading list, and every phase file and other
instruction file that governs work still unfinished (your plan's goal file included) before your next action
(`AGENTS.md`, "Reading these instructions"). On a fresh start, read this file and your reading list, then your log;
after a compaction or resume, read the log first. Executors, drainers and the landing monitor keep their own log
(`plans/.agents/outside-files.md`, "Files outside the repository"), and record in it the flow in progress and the
reading list they work from, so a compacted session can find both. For a landed-plan review, read the local review log
first on resume (`plans/.agents/reviewing.md`, "Keeping the review across compaction and reboot").

This file holds what applies to every flow and every change under `plans/`, then one reading list per role
(`plans/AGENTS.md`, "Flows and reading lists"). The details live in `plans/.agents/`; read them when your reading list
names them, in full.

## Making a product decision from the question alone

For every question, assume the maintainer knows Farhelm but remembers nothing about this change. Give them enough to
decide even if they jump straight to this item on a long page.

Start with a concrete example. What is someone trying to do? What do they click or type, what do they see next, and what
happens if they go ahead? Name the controls as they appear. If a warning matters, give the relevant words, where and
when they appear, whether they interrupt the user and exactly what confirms the action. Check the UI or its
implementation when the report leaves that unclear. Say what you couldn't establish.

Explain what people can still do, what they lose and how they could recover. For example, "Replace loses the link"
leaves the reader guessing whether the conversation is gone. Say that replacing deletes the old Farhelm session. You
can't use Restart on it again. The agent can still have the chat, but you may have to find its conversation ID yourself.
Explain unfamiliar terms where they come up. Drop invented labels and internal names.

Show how the same example plays out under each realistic choice, including leaving things alone. Separate current
behavior from the proposal. Make the tradeoff explicit before asking the question. Cut implementation history before
cutting context the maintainer needs to decide.

## Unattended means no questions

NOTE: Executors and the monitor run unattended. Nobody watches their conversation, so a question asked there is one
nobody answers, and the plan sits stalled until the maintainer happens to look at that terminal. A block is the only way
a question reaches the maintainer.

Picking, executing, draining (with or without monitoring), and every landing flow never ask the maintainer anything in
conversation. That is wider than direct questions: no harness question tool (Codex's `request_user_input` and the queued
questions it shows, Claude Code's `AskUserQuestion`), no approval or plan-mode prompt the model can choose to raise, no
"want me to also ...?" or "should I ...?" closing a turn, no menu of optional next steps, and no turn that ends waiting
for a confirmation `plans/AGENTS.md` and `plans/.agents/` do not call for. The rule holds whatever a plan's goal file
says or leaves unsaid (plans written before this section included), whatever a skill loaded during the plan suggests,
and whatever the harness's own defaults encourage.

Every fork goes one of two ways instead. A decision only the maintainer can make (the goal file's unattended fallback,
or a landing conflict that needs a design choice) is a block: write the question per
`plans/.agents/maintainer-writing.md`, "Writing for the maintainer", and run `queue block`, which puts it where the
landing monitor and the review flow find it. The monitor takes unresolved product decisions to the product council. It
acts on confident and tentative outcomes, leaves deadlocks blocked and notifies the maintainer. Separate required
authorizations still apply. The plan and its landed report preserve the question and the choice
(`plans/.agents/landing.md`, "Answering blocks"). Everything else is the agent's to decide: take the option that best
fits the plan, its Decisions and the specs, log it as a DECISION, and carry on. Things the maintainer should know,
optional extras, and genuine follow-ups are not questions either. They go into the report's "things you should know" and
"open questions and possible follow-ups" sections (or the monitor's landing notes), written as statements the maintainer
can act on during review. An optional idea is never a reason to stop, ask, or block.

The one question these flows ask in conversation is whether to carry on without notifications when the ntfy topic file
is missing (`plans/AGENTS.md`, "Notifications"), at the start of a flow, before any claim, while the maintainer who
started it is still there. Stopping and telling the maintainer something (a dirty working copy at the start, a drain's
closing summary) is a report, not a question, and reads as statements.

## Trivial fixes go in the work, not the report

When an executor or the landing monitor notices a small, obvious, unambiguous detail while working on or landing a plan
— something clearly right with no design tradeoff, cheap to change, and easy to verify — fix it in the plan's PRs right
then instead of leaving it as a leftover or "possible follow-up" in the report or landing notes.

Examples that belong in the PRs: adding a new test category or script to `.agents/validation.md` and
`.agents/run-all-tests.md`, wiring a missing `enforced_by` test reference or rule citation in a spec or guide the plan
touches, correcting a stale inline comment next to changed code, fixing a one-line glitch in a new test helper or probe
(such as a missing socket-reuse flag), updating GUI test goldens (`crates/gui/farhelm-gui/tests/goldens.txt` via a full
`scripts/check-gui-goldens.py --update`, on a boat when the slot has them, and `scripts/gui-goldens.py publish`, with
the `--captures` a boat run prints) after inspecting an intended change to rendered golden scenes, or folding in an
obvious, unambiguous cleanup a reviewer flagged as optional or `record only`. Writing a paragraph for the maintainer to
triage later on something that belongs in the PR is worse than fixing it.

This is not license to widen scope or cross fences. Keep these out of the fix:

- anything fenced off from code PRs: `plans/`, user-facing docs under `website/src/content/docs/` (except
  `custom-agent-contract.md`), `scripts/docs-shots/`, frozen material (`AGENTS.md`, "Frozen material"), and publishing
  README or docs screenshots (`scripts/publish-readme-hero.sh`, `scripts/publish-docs-shots.sh`). Desktop GUI test
  goldens (`scripts/gui-goldens.py publish` and `crates/gui/farhelm-gui/tests/goldens.txt`) are not fenced off; code PRs
  that intentionally change rendered golden scenes are expected to update them so `check-gui-goldens.py` stays green on
  main;
- any product-behavior change, any rule change that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules
  that need the maintainer"), or anything with a genuine design choice, tradeoff, or user-visible risk;
- non-trivial refactors, new features, or unrelated drive-by cleanups outside what the plan touches.

Verify the fix with whatever narrow check it calls for (`AGENTS.md`, "Tests and validation"). After a stack review,
follow `.agents/spec-compliance-review.md`, "Repeating a review" (purely local wording, comment, citation, and inventory
fixes close under Tier 0; a small code or test fix runs its narrow test and uses Tier 0 or Tier 1b as applicable). For
the landing monitor, a fix folded into the stack counts as a landing fix and is noted briefly in the landing notes; if
step 2 would otherwise have skipped its spec review on a clean bookkeeping-only rebase, apply the normal review-repeat
rule to the fix. Whenever you do leave an item as a leftover in the report or landing notes instead of fixing it,
include a brief explanation of why it is a leftover (`plans/.agents/maintainer-writing.md`, "Writing for the
maintainer").

## Layout

- `queue/INDEX.md` lists every plan, one physical line each, in queue order (oldest first, unless the maintainer placed
  a plan elsewhere), with its state. The file is excluded from dprint, so a line is never rewrapped. Queue order is a
  picking preference, not a sequence (see the NOTE in `plans/.agents/planning.md`, "Planning: "plan to implement
  <TODO items>"").
- `queue/<slug>.md` is one plan, named briefly after the work (`create-off-read-loop.md`, `font-size-shortcuts.md`),
  never a number or a date, and with no project prefix. Every `.md` file in `queue/` other than `INDEX.md` is a plan. A
  landed plan's file stays there until the maintainer approves the plan.
- `reports/<slug>.report.md` is the report a finished plan delivered, with a Landing section the monitor adds when it
  lands the plan.
- `REPORTS.md` lists every landed plan whose report the maintainer has not reviewed yet, one physical line each, oldest
  first. Like `INDEX.md`, it is excluded from dprint.

Every plan has a source that references it, so nobody plans or executes the same work twice: a TODO.md entry ends with
``Plan: `plans/queue/<slug>.md`.``, or a `TRIAGE_OUTCOMES.md` entry's Execution field reads
`` planned in `plans/queue/<slug>.md` ``. Having a plan does not move an entry between TODO.md buckets; in particular it
has nothing to do with the `Planned` bucket, which means something else (see TODO.md's own header).

Reserve the final ``Plan: `plans/queue/<slug>.md`.`` for the plan that will address that TODO. On a decision, follow-up
or retained remainder, use ``From plan `<slug>`.`` for provenance. Otherwise the picker skips new work as already
assigned. Check with `python3 -B scripts/todo-picker.py check` before planning and on the planning PR. Resolve dangling
references against the plan's history and any abandonment decision before offering the work again. Report unrelated
pre-existing dangling assignments and continue with unaffected work. Put references after any nested bullets.

An optional ``Effort: `efforts/<slug>.md`.`` immediately precedes the assignment. The plan keeps its own link through
review (`efforts/AGENTS.md`). Never treat later ideas in a brief as planned work.

## Follow-up TODO entries

When planning follow-ups from landed plans, default to the fewest focused plans of reasonable size. Apply this across
reports, including when planning previously captured follow-ups. Group small changes to the same component or workflow
so one spec review can cover the shared rules. Keep each request traceable to its source and give each TODO in the group
the same plan assignment. A plan can still split the work into separately reviewable PRs.

Check both the combined complexity and how much of the queue each plan would overlap. Split even within one component
when the work would be large or hard to review together. Split across areas when touching many unrelated parts would
block other work or keep getting the plan passed over. For example, several launcher permission fixes can share a plan.
A shared GUI crate alone is no reason to include download handling. Keep different efforts, held and pending work, and
incompatible prerequisites separate. Grouping and conflict checks decide how to batch or order plans, never how to solve
a problem: never distort a technical design to fit a bucket or dodge a queue conflict (`plans/.agents/planning.md`,
"Planning: "plan to implement <TODO items>"").

Every TODO.md entry that comes out of a plan goes in TODO.md's `## Plan follow-ups` bucket, and nowhere else. That
covers a TODO entry the maintainer asks for while reviewing a report, a leftover from a report or landing notes turned
into an entry, and work a plan's goal file says to defer into TODO.md, whatever bucket the work would otherwise seem to
belong in. The maintainer wants plan follow-ups kept apart from the rest of the work (2026-11-21; a subsection of
`## Near term` until 2026-11-23, when it became its own bucket), and moves an entry out of the bucket when they decide
it belongs elsewhere. A goal file or report written before then that says `### Plan follow-up` means this bucket. The
one exception is the landing monitor's record of the judgment calls it makes when it answers a block: those go in the
`## Plan decisions to revisit` bucket (`plans/.agents/landing.md`, "Answering blocks"), since they are decisions to
revisit rather than work to do.

## Editing rules

The rules that follow from `plans/.agents/queue.md`, "States, and the script that moves them":

- Never hand-edit a state, a `## Blocked` section, a `## Decisions` entry, a report, or `REPORTS.md`, and never force
  push main.
- Planning PRs are the only other writers of `plans/`. They may add plan files with new `[pending]` or `[held]` lines,
  reorder lines, reword a summary, and revise the file of a plan that is `pending`, `held` or `blocked`; nothing else,
  and in particular never `REPORTS.md`, a report, or a landed plan's file. Holding or unholding a plan already on main
  is a state change, made only by `queue hold` and `queue unhold`. `queue check --base main` enforces all of that before
  a planning PR lands.
- Code PRs never touch `plans/`.
- Code and spec plans never edit user-facing docs pages under `website/src/content/docs/` (except
  `custom-agent-contract.md` when the public custom-agent CLI contract changes) or screenshot specs under
  `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Leave an optional factual
  pointer note in `website/docs-notes.d/` only for non-obvious gotchas a docs writer could miss from the diff and
  `CONTRACT/`.
- `## Decisions` entries are part of the plan's goal: an entry wins over anything in the plan body it contradicts.

## Public-repo hygiene

Blocked sections, decisions, reports, landing notes and `REPORTS.md` land on main directly, with no PR review, in a
repository that is or may become public. Never put absolute paths, host names, user names, scratch directories, or raw
log excerpts in them. Name a plan's working log as its record (`plan/<slug>`), never by path. Report checks as redacted
commands and recorder run ids, per `.agents/test-evidence.md`. The script refuses text containing a home, temp or
`/private/` path or the host name, and names the line; rephrase and run it again. When that text is the maintainer's own
words, agree the rephrasing with them.

## Notifications

Notifications go through [ntfy.sh](https://ntfy.sh/), to a topic the maintainer keeps in `~/.farhelm-ntfy-topic` on the
machine the agents run on. Anyone who knows an ntfy.sh topic can read what is sent to it, so the topic name is the only
thing keeping these notifications private. That is why it never goes into the repository, a log, a report, or the
conversation: never read, print, quote or log that file, not even to check its contents. Assume it holds a correct topic
name.

A notification means one thing: progress may be stopped until the maintainer acts. Send one for that and nothing else;
never for something the maintainer did themselves (releasing a claim, stopping a flow), for a delivery or a landing that
went through, for an error that is still being retried, or for anything else that is only for their information.

An executor does not notify for anything it hands to the landing monitor through the queue (the maintainer's choice,
2026-11-10), whatever a plan's goal file says. A plan an executor blocks reaches the monitor, which answers it on the
maintainer's behalf or, when it leaves the block for the maintainer, notifies (`plans/.agents/landing.md`, "Answering
blocks"). So the maintainer is told about every block the monitor did not unblock, and about nothing it did. An executor
notifies only for a priority stall (including recovery after an interrupted `queue flag-stall`) or when it stops in a
way the monitor will not pick up: a claim given back because of an expired login or a full disk, or a drain that stops
monitoring (`plans/.agents/executing.md`, "Executing one plan", and `plans/.agents/watching.md`, "Drain and keep
monitoring"). The monitor notifies for a block it leaves for the maintainer, a landing it cannot finish, a problem that
stops it, and what it sees in `queue status` (`plans/.agents/landing.md`, "Landing: "monitor for complete plans", "land
the complete plans""). Each place in `plans/.agents/` that says to notify is such a condition.

When an executor's flow or the monitor starts, check that the file exists without reading it, with
`test -f ~/.farhelm-ntfy-topic`. If it does not, tell the maintainer the file name and ask whether to carry on without
notifications, and record the answer in the agent's own log so that a resume does not ask again. To send one, put the
message in a shell variable and let the shell read the topic:

```
curl -fsS -o /dev/null -H "Title: farhelm plans" --data-raw "$msg" "https://ntfy.sh/$(tr -d '[:space:]' < ~/.farhelm-ntfy-topic)"
```

The `-o /dev/null` matters: ntfy answers with JSON that names the topic. `--data-raw` rather than `-d` keeps a message
that starts with `@` from being read as the name of a local file to send. A message is one line in product terms that
names the plan's slug, and never report text, paths or log excerpts, because ntfy.sh is a third-party service. A send
that fails is recorded in the agent's log and does not stop the flow.

## Clean-main boundary

Every planning-system flow starts from a clean working copy of the latest `main`. Run `jj status` first. If it reports
changes, abort the flow and tell the maintainer which paths are dirty; do not stash, commit, claim a plan, or carry
those changes into a plan checkout. Once the status is clean, fetch `origin`, start an empty working copy from
`main@origin` with `jj new main@origin`, and verify clean status again before planning, picking, executing, draining,
reviewing, or landing plans.

For an executor (picking or draining), one thing comes before that check. Start with step 1 of
`plans/.agents/executing.md`, "Executing one plan", which settles any claim or close that an earlier run of this
executor left unfinished; a dirty working copy that belongs to such a claim is resumed or reset there, not reported.

For the landing monitor, after reading its log (`plans/.agents/landing.md`, "Starting and resuming"), a dirty working
copy found here belongs to the recorded landing (a rebase or a fix in progress): carry on with it when the landing
carries on, and reset it the way an executor's close does (`plans/.agents/close-reset.md`, "Clean-main boundary") when
the claim was cleared. Only a dirty working copy with no recorded claim aborts the start, as the clean-main boundary
says.

Whenever work on a plan ends, the executor ALWAYS returns to a clean working copy of the latest `main`, inside a drain
or not, and whether the plan delivered, blocked, or gave up its claim. Unlike the starting check, this one does not
abort on a dirty working copy: it cleans it up. The starting check is different because a working copy found dirty
before any plan runs may be the maintainer's own work or an interrupted executor's unpushed progress, and neither is the
executor's to throw away.

When closing a plan, settling a released claim, or resetting after a landing claim was cleared, read
`plans/.agents/close-reset.md` in full before running any reset: it has this section's full text, the exact reset
commands and the pruning of build leftovers. Fence: when the claim was released rather than given up, the reset is
narrower: `jj git fetch`, then `jj new main@origin` and `jj status`, with nothing abandoned and no bookmark touched.

## Sub-agents this file requires

Three checks in `plans/.agents/executing.md`, "Executing one plan", run as fresh-context, read-only native sub-agents of
the executing harness, on the executing session's own model, writing their findings to a file in the executor's scratch
directory: the resume check, and the cold reads of a Blocked question and of a report. Every plan needs them, so they
are exempt from a plan file's own rule against delegating its work, and they are not routed through galaxy-brain. The
monitor uses sub-agents the same way for its independent review of what is about to land and for the cold read of a
Blocked question it writes.

The spec-compliance review (`.agents/spec-compliance-review.md`) normally runs at all three stages, as a fresh-context,
read-only sub-agent on the calling session's own model (one per shard when the routing splits the rules into shards,
except for the scoped second look at landing per that file's "Choosing the landing review"), exempt and not routed
through galaxy-brain like the checks above: the planner runs it on every drafted plan (`plans/.agents/planning.md`, "The
spec-compliance review at planning"), the executor on the whole stack before delivery (`plans/.agents/executing.md`,
"Executing one plan", step 11), and the monitor on each plan after its careful rebase (`plans/.agents/landing.md`, "A
landing round", step 2, unless skipped on a clean bookkeeping-only rebase). `.agents/spec-compliance-review.md`,
"Repeating a review", defines when each pass is finished and whether follow-up fixes close locally, run as a scoped
`--since` delta review, or require a full rerun, including for older goal files that say "repeat as required". A plan's
goal file cannot waive the review or override that repeat rule. For the 59 outcomes recorded in #6855, the maintainer
deferred the executor's review to landing whenever execution follows the plan (`plans/.agents/executing.md`, "Executing
one plan"). A deferred review never qualifies for the clean-rebase skip. At landing use
`.agents/spec-compliance-review.md`, "Choosing the landing review", for the single-reader assignment, targeted
interaction checks, full reviews and sampled audits.

Before commissioning reviews, the planner, executor and landing monitor read `.agents/spec-review-measurement.md`.
Record every spec pass and the round's cross-plan review, including skips. Measurement never gates work.

The user-facing text review (`.agents/user-facing-text-review.md`) runs once at the very end of a plan whose stack adds
or changes any user-visible in-app wording (`plans/.agents/executing.md`, "Executing one plan", step 11, right after the
whole-stack spec-compliance review and before writing the report). Unlike the other sub-agents above, it is hard-coded
to `gemini-4-neon` at `high` effort via Antigravity (`scode-harness-shellout`, or native subagent when already in
Antigravity on `Gemini 4 Neon (High)`). It is exempt from a plan file's delegation ban and never routed through
galaxy-brain.

## Flows and reading lists

Each role in this section lists every file to read in full before its first action; a file that a listed file depends on
is listed too, or named as a phase file. Root `AGENTS.md` sections are already in context for an agent started at the
checkout root; read them from disk if your copy was truncated. When you delegate one of the sub-agents in
`plans/AGENTS.md`, "Sub-agents this file requires", the prompt names that sub-agent's reading list and tells it to read
every file on it in full first.

### Planner ("plan to implement <TODO items>", or anything like it)

Before the clean-main boundary's starting check, read these in full:

- `plans/.agents/planning.md`
- `plans/.agents/queue.md`
- `plans/.agents/outside-files.md`
- `plans/.agents/executing.md` (the goal file must match how an executor sets up, blocks and closes)
- `.agents/spec-compliance-review.md` (the mandatory review of every drafted plan, its "Repeating a review" rule, and
  what the goal file records from it)
- `releasing/.agents/changelog.md`, "Format" and "Plans' release notes", and `releasing/EDITORIAL_GUIDANCE.md` (every
  plan's release note question)
- `AGENTS.md`, "Talking to the user", "Agent scratch space", "TODO.md and FLAKES.md" and "Tests and validation" (root)
- `.agents/todo.md`
- the `scode-build-goal`, `jjstack` and `interactive-artifact` skills, as `plans/.agents/planning.md` uses them

Fence: the up-front questions use the `interactive-artifact` skill (`plans/.agents/planning.md`, "Asking the up-front
questions on a local page"), never in conversation. Never reuse a slug that has ever existed under `plans/`
(`queue check-slug` refuses one); the planning PR merges only once the maintainer approves it.

### Todo planning flow ("todo planning flow", "todo planning flow for <bucket>")

Before the clean-main boundary's starting check, read the planner's list in full, plus:

- `efforts/AGENTS.md`
- `scripts/todo-picker.py` (its header)

Fence: use the `interactive-artifact` skill for the picker, with its own port and tokenized URL; never stop a process
you did not start.

### Triage scheduling ("use the planning system to schedule these", "use the planning system to schedule these for execution")

Before the clean-main boundary's starting check, read the planner's list in full, plus:

- `review_feedback_queue/AGENTS.md` and the files its reading list for executing triage outcomes names, including
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes"
- the `TRIAGE_OUTCOMES.md` entries being scheduled

Fence: this flow runs only when the maintainer explicitly asks for the planning system; only outcomes whose Execution is
`pending` can be scheduled.

### Executor ("pick a plan to execute", "execute the next plan", "execute the next plan in order", "execute plan X", "use the planning system and pick one item to execute")

Before step 1 of `plans/.agents/executing.md`, "Executing one plan" (reading the executor log), read these in full:

- `plans/.agents/outside-files.md`
- `plans/.agents/queue.md`
- `plans/.agents/executing.md`
- `plans/.agents/close-reset.md`
- `plans/.agents/maintainer-writing.md`
- `AGENTS.md`, "Unattended runs", "Talking to the user", "Agent scratch space" and "Tests and validation" (root)
- `.agents/careful-rebase.md` (used only at step 6 when resuming a plan with open PRs; executors do not rebase mid-stack
  or before delivery)
- `.agents/validation.md`
- `.agents/test-evidence.md`
- `.agents/spec-compliance-review.md` (the review at step 11, its "Repeating a review" rule, and what a finding that
  needs the maintainer means)
- `.agents/user-facing-text-review.md` (the single final holistic wording review step 11 runs when the stack adds or
  changes user-visible in-app text)
- the `scode-build-goal` skill's "Placing the files" section, which `plans/.agents/outside-files.md` derives the
  watchdog status file's directory from

Phase files: at step 5, the plan file itself, read from the freshly fetched `main@origin` with its `## Decisions`, and
every file it names as binding; it is the goal that step 8 runs. Before writing or editing a PR's changelog fragment
(step 8): `releasing/.agents/changelog-fragments.md` and `releasing/EDITORIAL_GUIDANCE.md`. Before the plan's first slow
build or test, when the settings give this slot boats or the SSH test worker: `.agents/boat.md` or
`.agents/test-worker.md`.

Fence: before every push of a plan bookmark, confirm with `queue claim-check <slug> --claim <id>` that you still hold
the claim (step 9); stay on the step-6 base without rebasing onto `main@origin` mid-stack or before delivery (steps 6, 8
and 11); an executor never marks a PR ready and never merges.

### Drainer ("drain the plans", "drain the plans and keep monitoring")

Before step 1 of `plans/.agents/executing.md`, "Executing one plan", read the executor's list in full, plus:

- `plans/.agents/draining.md`
- `plans/.agents/watching.md` (for "and keep monitoring"; in Codex it uses the `skillette-codex-wake-on-exit` skill)

Re-read this list at every plan boundary (after each close, before the next pick); every other instruction file read
during the previous plan counts as unread from then on.

Fence: the waiting is done by `scripts/plans-watch.sh`, or by `cargo xtask records settings wait` while the maintainer's
settings pause the slot, never by polling; the executor's push fence holds for every plan.

### Landing monitor ("monitor for complete plans", "land the complete plans")

Before reading the monitor log, read these in full:

- `plans/.agents/outside-files.md`
- `plans/.agents/queue.md`
- `plans/.agents/landing.md`
- `plans/.agents/watching.md` and `plans/.agents/draining.md` (the monitor waits the way a monitoring executor does)
- `plans/.agents/executing.md` (the shared bookkeeping files its picking section lists, the cold read of step 10, and
  what an executor's claim means)
- `plans/.agents/close-reset.md`
- `plans/.agents/maintainer-writing.md`
- `AGENTS.md`, "Unattended runs", "Talking to the user", "Agent scratch space", "TODO.md and FLAKES.md" and "Tests and
  validation" (root)
- `.agents/todo.md`
- `.agents/careful-rebase.md`
- `.agents/validation.md`
- `.agents/test-evidence.md`
- `.agents/spec-compliance-review.md` (the review each plan gets after its careful rebase, and its "Repeating a review"
  rule)
- the `jjstack` skill

Phase files: before putting a block to the council, read `product-council/AGENTS.md`, `product-council/PRINCIPLES.md`
and `product-council/.agents/convening.md`. Before a round's first slow build or test, when the settings give this slot
boats or the SSH test worker: `.agents/boat.md` or `.agents/test-worker.md`.

Re-read this list at every round boundary; every other instruction file read during the previous round counts as unread
from then on.

Fence: a round's plans are fixed when it starts; land plans with `landing.py land`, and before a merge made any other
way confirm with `queue claim-check <slug> --claim <id>` that you still hold the claim; validation during a landing
never ends on a clock.

### Plan reviewer ("review the plans", "show blocked plans", "check for blocked plans")

Abandoning a plan happens inside this flow.

Before reading the monitor's status, read these in full:

- `plans/.agents/reviewing.md`
- `plans/.agents/queue.md`
- `plans/.agents/outside-files.md` (the monitor log's Status section)
- `plans/.agents/landing.md` and `plans/.agents/release-help.md` (what the flags `queue status` raises mean, and their
  remedies)
- `AGENTS.md`, "Talking to the user", "Agent scratch space" and "TODO.md and FLAKES.md" (root)
- `.agents/todo.md`
- `product-council/AGENTS.md`, `product-council/PRINCIPLES.md`, `product-council/.agents/convening.md` and
  `product-council/.agents/reviewing.md` (the council's opinion on landed plans with leftovers; not needed for blocked
  plans alone)
- the `jjstack` and `interactive-artifact` skills

Phase change: for substantive follow-ups, switch to the Planner reading list and flow in this session
(`plans/.agents/reviewing.md`, "Handling follow-ups in this session"). Approval of the report never authorizes merging
the planning PR.

Fence: do its work in a checkout of its own, never in an executor's or the monitor's (any session may run it, the
monitoring session included); an unselected report without a comment is left for later, never a follow-up or a
rejection; nobody acts on the council's opinion on its own or on feedback about it (only an explicit council-following
pick or written instruction on the plan's own picker adopts its recommendations).

### Expedite a plan ("expedite plan X", "unexpedite plan X")

Read `plans/.agents/queue.md` in full. Apply the clean-main boundary, run `queue expedite <slug>` or
`queue unexpedite <slug>` and verify with `queue status`. Only on the maintainer's request.

### Hold or unhold a plan ("hold plan X", "unhold plan X", "put X on hold", "take X off hold")

Before running `queue hold` or `queue unhold`, read these in full:

- `plans/.agents/release-help.md`
- `plans/.agents/queue.md`

Fence: only on the maintainer's request; never an executor's or the monitor's decision.

### Release plan ("release plan X")

Before running `queue release`, read these in full:

- `plans/.agents/release-help.md`
- `plans/.agents/queue.md`

Fence: only on the maintainer's request.

### Plan help ("plan help", "help on plans")

Before summarizing, read every file in `plans/.agents/` in full: `release-help.md`, `planning.md`, `queue.md`,
`outside-files.md`, `executing.md`, `close-reset.md`, `maintainer-writing.md`, `draining.md`, `watching.md`,
`landing.md` and `reviewing.md`.

Fence: change nothing.

### Resume check (sub-agent, `plans/.agents/executing.md`, "Executing one plan", step 7)

The prompt tells the sub-agent to read these in full before checking the "where this stands" entry:

- `AGENTS.md`, if its harness did not load it
- `plans/.agents/executing.md`, "Executing one plan" (step 7 says what the entry must cover)
- the plan file from `main@origin`, with its `## Decisions`
- the plan's working log, all of it
- the plan's open `plan/<slug>/*` PRs

Fence: read-only; findings go to a file in the executor's scratch directory.

### Cold read of a Blocked question or a report (sub-agent, `plans/.agents/executing.md`, "Executing one plan", steps 10 and 11, and `plans/.agents/landing.md`, "A landing round")

The prompt tells the sub-agent to read these in full before reading the text it checks:

- `AGENTS.md`, if its harness did not load it
- `plans/.agents/maintainer-writing.md`
- `plans/AGENTS.md`, "Public-repo hygiene"
- `AGENTS.md`, "Talking to the user"
- `.agents/test-evidence.md` (how checks are reported in public text)

Fence: read-only; the question is whether the maintainer could decide, or approve or ask for a follow-up, from the text
alone, whether every leftover says why it was left over and how someone would get into the situation, and whether it
breaks public-repo hygiene.

### Cross-plan review (sub-agent of the landing monitor, `plans/.agents/landing.md`, "A landing round")

The prompt tells the sub-agent to read these in full before reading the diffs:

- `AGENTS.md`, if its harness did not load it
- `plans/.agents/landing.md`, "A landing round" (the cross-plan instructions before step 1)
- This section and `scripts/plans-landing/README.md`, "Accounting for a cross-plan read"
- `.agents/careful-rebase.md`
- `.agents/spec-compliance-review.md`

**Discovery.** The monitor and independent reader each read the goals with Decisions and every net diff hunk (across
readers if divided), including tests, fixtures, specs and what main gained since each plan's base. Compare conflict
repairs with both inputs. Verify reads for truncation per `.agents/spec-compliance-review.md`, "Reading the rules".
Trace changed assumptions through unchanged callers and consumers. Check what renders the state, including screenshot
scenes. Can cancelling a sign-in clear a launch warning that should survive? Look beyond shared files and rule IDs.

**Judgment.** Only for this cross-plan check, use `scripts/spec-for --diff <base>..<head> --json` on each range as an
index. Search rule titles for related behavior and route missing consumers with `scripts/spec-for <paths>`. Check base
mappings, moves, deletions, manifest edits and changed-line triggers using the checkout at each range's head. For each
possible interaction read the full governing summaries and relevant rule details on both sides at the revisions in
question, including applicable legacy specs. Check the combined tip. Leave unrelated rules and index entries to plan
review. If scope or impact is unclear, read the affected shards' whole must-read sets and expand the details. If
uncertainty remains, report a gap.

**Checkpoint.** Keep notes in round scratch. For the independent read start a separate ledger with the inventory digest
and use the README's `done` lines. Close related hunks together once checked. Give the IDs, revisions, changed
assumptions, consumers, contracts and rules followed, disposition and why, in the ledger or a note it names. Keep open
questions separate. After compaction reload the governing instructions, inventory and notes. Reread the evidence for
open work. Completed judgments stand unless new evidence, a changed input or a dependency calls them into question.
Reopen those groups, including any that relied on them. Missing notes mean unfinished work.

**Reconcile.** Compare groups across the whole round, including dependencies discovered late and interactions of more
than two changes. Check every applicable pair in each shared path or rule group (J rows), using each plan's net gain on
main across its segments. Dismiss obvious noninteractions together with the reason. A shared reference alone requires no
additional spec reading. Include dependencies the inventory cannot see. Report coverage, findings, harmless overlaps and
gaps with the ledger. A ledger entry never excuses a clipped read.

Fence: read-only and independent; the monitor reconciles any disagreement.

### Spec-compliance review (sub-agent of the planner, the executor and the landing monitor, `.agents/spec-compliance-review.md`)

The prompt gives the inputs that file's "Inputs" section names and tells the sub-agent to read these in full before
reading what it checks:

- `AGENTS.md`, if its harness did not load it
- `.agents/spec-compliance-review.md`
- everything the `scripts/spec-for` command in the prompt lists as must-read, kept in full for the whole review (with
  shards, the command carries this reviewer's `--shard N`; `.agents/spec-compliance-review.md`, "Reading the rules" and
  "Fan-out over shards")

Fence: read-only; findings go to the file the caller names; it asks the maintainer nothing, and a finding that needs the
maintainer goes back to the calling flow (the planning questions page, or a block).

### User-facing text review (sub-agent of the executor, `plans/.agents/executing.md`, "Executing one plan", step 11)

The prompt gives the stack's git commit range (`<stack-base>..<stack-tip>`) and output scratch file, and tells the
reviewer to read these in full before reading the diff:

- `AGENTS.md`, if its harness did not load it
- `.agents/user-facing-text-review.md`
- `website/EDITORIAL_RULES.md`
- the `scode-voice` skill (when available in the harness)

Fence: hard-coded to `gemini-4-neon` (`high`) via Antigravity (never substitute another model); read-only; reviews
user-visible in-app wording only; runs once at step 11, never per-PR at step 8.

## Old section names

Plan files and reports written before this file was split cite its sections by their old names, and a landed plan can
come back to pending without its citations being updated. The old sections now live here:

| Old section                                                                           | Now in                                                                                              |
| ------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| Layout, Public-repo hygiene, Notifications, Sub-agents, Unattended means no questions | `plans/AGENTS.md`                                                                                   |
| States, and the script that moves them                                                | `plans/.agents/queue.md`; its editing rules in `plans/AGENTS.md`, "Editing rules"                   |
| Files outside the repository                                                          | `plans/.agents/outside-files.md`                                                                    |
| Clean-main boundary, Pruning build leftovers                                          | `plans/.agents/close-reset.md`; the starting check also in `plans/AGENTS.md`, "Clean-main boundary" |
| Choosing what to plan, Planning, Planning triage outcomes                             | `plans/.agents/planning.md`                                                                         |
| Picking, Executing one plan (same step numbers), Blocking                             | `plans/.agents/executing.md`                                                                        |
| Writing for the maintainer                                                            | `plans/.agents/maintainer-writing.md`                                                               |
| Draining                                                                              | `plans/.agents/draining.md`; its keep-monitoring part in `plans/.agents/watching.md`                |
| Reviewing the plans, abandoning                                                       | `plans/.agents/reviewing.md`                                                                        |
| Landing, Starting and resuming, A landing round, Waiting between rounds               | `plans/.agents/landing.md`                                                                          |
| Releasing, Help                                                                       | `plans/.agents/release-help.md`                                                                     |
