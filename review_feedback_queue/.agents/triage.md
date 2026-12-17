# Triage review feedback

This file is the triage procedure: starting a triage session, preparing each queued item, asking the user for an
outcome, and recording it in `TRIAGE_OUTCOMES.md`. The priority buckets and the boundary between triage and execution
are in `review_feedback_queue/AGENTS.md` and govern everything here. It belongs to the "Triage" reading list in
`review_feedback_queue/AGENTS.md`.

> NOTE: In an unattended run (plan executor, landing monitor, delegate), an instruction here to ask, confirm with, or
> propose to the maintainer follows `AGENTS.md`, "Unattended runs".

## Starting triage

"Triage review feedback" means decide what to do with individual items, WITH the user. It does not authorize fixes or PR
creation. Read `review_feedback_queue/AGENTS.md`, the index, root `TRIAGE_OUTCOMES.md` if it exists, and the `Planned`
bucket in `TODO.md`. Work through items in index order unless the user chooses another order, skipping items with a
recorded decision unless asked to revisit them.

## Preparing each item

For each item, complete these steps before asking the user for an outcome:

1. Understand the feedback. Read the whole feedback file, trace the relevant current code paths, and read the rules that
   govern them: what `scripts/spec-for` lists as must-read for those paths, and the detail sections of the rules that
   bear on the finding. Identify the claimed behavior, the conditions that trigger it, and the consequence.
2. Verify whether the feedback is correct; do not take the reviewer's claim as established fact. Check its premises
   against the current code and specs, including guards or lifecycle rules that could invalidate it. Use a focused
   reproduction or check when code inspection cannot settle the claim, following the verification rules in `AGENTS.md`,
   "Tests and validation", `.agents/validation.md` and `.agents/test-evidence.md`. Distinguish a current problem from
   one that only existed at the reviewed commit. If verification is blocked or inconclusive, say exactly what remains
   unverified and why; do not present it as confirmed.
3. State the assessment to the user, with the evidence and any uncertainty: confirmed, partly correct, incorrect,
   already addressed, or unresolved. Keep correctness separate from whether the issue is worth addressing.

When verification shows a finding is already fixed on main, do not ask the user for an outcome: record it as `discard`
with the comment "already fixed" and the fixing commit or PR, remove its feedback file and index entry immediately, mark
execution complete, and move on. `discard` is used because it carries no judgment about the finding.

When verification shows a finding is clearly settled, do not ask the user for an outcome either: record `fix code` and
move on. The maintainer chose this on 2026-10-19, so that a finding whose answer is already written down does not cost
them a question. A finding is clearly settled only when all of these hold:

- a rule of the module spec tree (its summary line or detail section), or a decision the maintainer recorded in
  `TRIAGE_OUTCOMES.md`, states the required behavior in so many words, and the rule carries no `open-question:` line on
  that point;
- the code on current main contradicts it, as triage confirmed by reading the code or running a check, not as the
  reviewer claimed;
- the fix follows directly from that text: it needs no design choice, changes no spec rule, and overturns no deliberate
  choice in the code (a bound its comment explains, say).

A finding that rests on a reading of the spec rather than its words, on a premise triage could not verify, or on a fix
with more than one reasonable shape is not clearly settled; prepare and present it as usual. Record the Assessment with
the rule or decision quoted and where it lives; a Decision saying the outcome was recorded under this rule without
asking; and Completion criteria that include a size gate of about 100 lines of diff (code, tests and docs, not counting
`TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), over which execution blocks and brings the item back
to the user. The feedback file stays and Execution starts `pending`, as for any decided item: this rule changes who
decides, not when the fix is made. Briefly report these items with their basis alongside the covered ones; the user can
revise any of them.

Before presenting an item for a decision, check whether its behavior is explicitly accepted by a current rule of the
module spec tree (an accepted gap, or an exception the rule states), its fix is already covered by an item in TODO.md's
`Planned` bucket or by a plan in `plans/queue/` that has not landed, it is a known bug root `BUGS.md` already records as
one we have decided to live with, it matches a review-only filter in `review_feedback_queue/FILTER.md`, or it only
reports stale user-facing docs prose under `website/src/content/docs/` (except `custom-agent-contract.md`) or
`scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"; dedicated docs refreshes handle
that). A rule accepts a behavior only when its own text says that behavior is accepted and why (an accepted gap it
states, or an exception it names). A rule that only describes the behavior does not accept it, and neither does an
"(accepted …)" label on a summary line whose detail section does not say so: the migration to the module spec tree added
some such labels where the old spec only described the behavior. A queued plan counts when its stated work (its
acceptance criteria, not its subject area) removes the finding's cause; such a plan does not know about the queue item,
so nothing else would ever remove it (maintainer, 2026-10-22). Verify the actual trigger, consequence, and scope against
that acceptance, planned work, known bug, filter, or docs-scope rule; sharing a subsystem or keyword is not enough. If
fully covered or out of scope, skip renewed discussion and record `other` with the exact rule ID, planned item or plan,
`BUGS.md` entry, filter, or `website/AGENTS.md`, "Regular changes do not edit docs pages", as the reason. Remove the
feedback file and its index entry immediately, and record execution as complete for that queue cleanup; do not leave the
item to be skipped again in later sessions. Already planned means acknowledged work, not an implemented fix. Do not
implement it, broaden its scope, or create another TODO merely because the same issue appears in feedback. If only part
is covered, bring the uncovered part to the user. Briefly report skipped items and their basis, then continue to the
next undecided item. This is an exception to the per-item decision question in
`review_feedback_queue/.agents/triage.md`, "Asking for a decision".

## Presenting items on one page

By default, triage undecided items on one page using the `interactive-artifact` skill; load and follow it by name.
Prepare every item first ("Preparing each item" in this file, including the immediate removal of covered, filtered and
already-fixed items), then write one page holding every item still undecided, serve it, and give the maintainer its URL.
Walk through items in conversation only when the maintainer explicitly asks for the conversation instead of a page. A
request to be asked, or to be asked as few questions as possible ("ask me", "ask me the smallest number of questions
that settle them"), is not that request: those questions go on the page (maintainer, 2026-10-26). Do not publish the
page as a snippet or anywhere else unless the maintainer asks.

Write the body fragment as `page.html` in a private directory inside your scratch directory (`AGENTS.md`, "Agent scratch
space"). Follow the skill for styling, serving, sharing the URL and any tunnel instructions, waiting for submissions,
status, replies and shutdown. Use its chosen port and tokenized URL. If the skill is unavailable or its server fails,
stop and report why. Finish the page using the skill's completion procedure when no undecided items remain or the
maintainer ends triage.

The page groups items by topic and keeps index order within a group. Write every group introduction, item summary,
assessment, recommendation, question, and option at the level described in "Asking for a decision" in this file: assume
the maintainer knows Farhelm's user-facing surfaces and overall architecture, and do not drop unintroduced internal
details, code symbols, or rule IDs into the prose. Each item says, in this order, what goes in a conversation under
"Asking for a decision" in this file: its number, bucket and feedback filename; a short plain-language title; what the
feature is; what goes wrong for the user; the assessment with its evidence and what remains unverified; the bucket and
why; and the recommendation with its reason. Then comes the decision question, with one picker choice per plausible
outcome. Use the feedback filename as the stable picker id. Each choice has a short label, its outcome value (`discard`,
`fix spec`, `fix code`, `fix spec+code`, `other`), and a line on what it would change and roughly how much work it is.
The recommended option comes first and is marked, a "leave for later" option comes last, and a free-text comment field
follows, using the skill's picker markup. Nothing is preselected. When the maintainer asks for the fewest questions, one
shared question may settle several items: it carries each item's context as above, its picker id joins those items'
filenames, and each choice names the outcome it gives each item. Use the skill's Submit and wait mechanism to collect
answers; the skill preserves picks and text across page updates.

Act on each submission item by item:

- a pick is the maintainer's decision, recorded as "Recording the outcome" in this file describes; a comment alongside
  it is their rationale and scope, preserved in the Decision field in their words, and an instruction in it (a spec
  principle to add, a wider rule to apply) becomes part of the completion criteria;
- a comment without a pick is a question or a proposal: answer it on the page, beside the question it was asked on, so
  the maintainer reads the answer where they will pick (a request for elaboration asked through the page is answered
  there, not only in conversation; the maintainer set this on 2026-10-22), and record nothing for that item until the
  maintainer decides;
- "leave for later", or neither a pick nor a comment, leaves the item undecided in the queue. It is never a `discard`.

Comments and suggestions anchored to an item follow the same rules as its free-text field; a proposed wording change
alone does not choose an outcome. Use the skill's replies to answer and clarify on the page. The submission is the
decision, so do not ask the maintainer to confirm picks before recording them. Then update the same page in place before
waiting again: items still undecided stay, answers and follow-up questions are added, and decided items leave the page.
Unchanged picks must not record duplicate outcomes. These submissions authorize triage decisions only; execution still
needs the separate command in `review_feedback_queue/AGENTS.md`, "Triage and execution are separate".

## Asking for a decision

Assume the maintainer knows Farhelm's user-facing surfaces and overall architecture (the desktop app, the helm, the
supervisor, hosts, sessions, sandboxes, and so on), and has read neither the feedback nor the relevant code. Do not
express items, questions, or options through incidental low-level details — function or type names, internal flags,
schema or buffer numbers, rule IDs, or private state-machine names — and do not refer to anything beyond those
high-level surfaces and architectural parts without introducing it first.

Begin every item with plain-language context for the thing under discussion: name the user-facing feature or operation
before describing any internal details. If the finding does not map cleanly to a user-facing feature, name the
high-level architectural part of Farhelm instead (for example, the helm's host connection tracking, the supervisor's
session lifecycle, or the host registry) and explain its role. Then state the reported bug explicitly in user-facing
terms: what goes wrong, under what trigger, and what the user observes or loses. Only after that context and bug
statement, name the feedback filename and assess the finding's correctness with its expected versus actual behavior and
practical consequence. Give enough context to understand the assessment without opening the file or knowing internal
symbols. Prefer the user's visible behavior and the architectural tradeoff throughout. Do not lead with terms such as
“proven”, “unproven”, “refinement”, or other storage and implementation labels; translate them into what the user sees
first, and introduce a lower-level detail only when it is genuinely needed to support the assessment or distinguish two
choices.

Then recommend an outcome with its reason and ask the user to decide before recording an outcome or moving to the next
item. A recommendation is not a decision; unresolved items stay undecided. The outcomes are:

- `discard`: not worth the human's time at this time. This says nothing about the item's validity, severity, or merit.
  Drop it from the queue without remedial action; do not turn it into a spec exception, code fix, or TODO.
- `fix spec`: clarify the underlying principle in the rule that governs the behavior (found with `scripts/spec-for`), or
  in a new rule in the module or product part it belongs to, so similar feedback is suppressed for the right reason, not
  by blacklisting a particular finding. For example, an agreed target of roughly 100 sessions can make million-session
  scalability concerns out of scope. That example is not itself a new product requirement.
- `fix code`: the feedback is legitimate; address the problem within the existing specification.
- `fix spec+code`: make both the agreed specification change and the corresponding code change.
- `other`: negotiate a concrete custom outcome with the user, including what to do with the queue item.

## Recording the outcome

After each decision, create or update root `TRIAGE_OUTCOMES.md`. Use one heading per feedback filename, spelled exactly
as it appears in `review_feedback_queue/`, with these fields:

- Outcome: one of the five values in `review_feedback_queue/.agents/triage.md`, "Asking for a decision".
- Assessment: the correctness verdict, supporting evidence, and any unverified claims or limitations, separate from the
  user's chosen outcome.
- Decision: the user's rationale and agreed scope; preserve their meaning rather than substituting the recommendation.
  For spec changes, include the underlying principle and the rule IDs it changes (or the module or product part a new
  rule goes in); for `other`, include the negotiated action.
- Completion criteria: what execution must accomplish, including any deliberately retained part of the feedback.
- Execution: `pending` initially; later `in progress`, `blocked` with the reason, or `complete`, with the stable jj
  change ID, bookmark, and PR URL as they become available. `` planned in `plans/queue/<slug>.md` `` means the outcome
  was scheduled through `plans/` (see `plans/AGENTS.md`) and is executed only by running that plan.

Keep previous decisions and execution records; do not overwrite the file on a new triage session. An entry leaves
`TRIAGE_OUTCOMES.md` only by graduating to `TRIAGE_OUTCOMES_ARCHIVE.md` when its feedback file leaves the queue
(`review_feedback_queue/AGENTS.md`, "Lifecycle"). An item triage removes immediately (already fixed, covered, or
filtered) has nothing left open, so write its entry straight to the end of the archive. If the user revises a decision,
retain the prior decision and note what supersedes it. Do not create entries for undecided items. Triaged items are no
longer awaiting a triage decision, but their feedback files and index entries stay until execution, including for
`discard`. This preserves the input for the separate execution step and its per-item PR. The automatic spec-covered or
already-planned cleanup in `review_feedback_queue/.agents/triage.md`, "Preparing each item", is the exception: those
queue items are removed during triage itself.
