# Triage review feedback

This file is the triage procedure: starting a triage session, preparing each queued item, grouping the undecided ones
into the fewest questions that settle them, getting the product council's opinion on those questions, asking the
maintainer, and recording each item's outcome in `TRIAGE_OUTCOMES.md`. The priority buckets and the boundary between
triage and execution are in `review_feedback_queue/AGENTS.md` and govern everything here. It belongs to the "Triage"
reading list in `review_feedback_queue/AGENTS.md`.

> NOTE: In an unattended run (plan executor, landing monitor, delegate), an instruction here to ask, confirm with, or
> propose to the maintainer follows `AGENTS.md`, "Unattended runs".

## Starting triage

"Triage review feedback" means decide what happens to every item, WITH the user. It does not authorize fixes or PRs for
them. Read `review_feedback_queue/AGENTS.md`, the index, root `TRIAGE_OUTCOMES.md` if it exists, and the `Planned`
bucket in `TODO.md`. Take the items the user names (a bucket or a topic, say), otherwise the whole index, and skip items
with a recorded decision unless asked to revisit them.

The default is to ask the fewest questions that settle all of those items, with the product council's opinion beside
each question (maintainer, 2026-12-24). In order:

1. Prepare every item, which settles some of them without a question ("Preparing each item" in this file).
2. Group the rest into questions ("Grouping items into questions"), word them for someone who knows the product and not
   the code, and have that checked ("Product terms first").
3. Put the questions to the council and correct them where it shows a flaw ("The council's opinion").
4. Ask on one page ("Presenting items on one page", "Asking for a decision").
5. Save the answers, then record an outcome for each item ("Recording the outcome") and the feedback on the council.

The maintainer can ask for something else: one question per item, no council, or the conversation instead of a page.
Each of those changes only the part it names.

## Preparing each item

Complete these steps for every item before grouping any of them into questions. Read-only sub-agents can check items in
parallel, but the assessment is yours: look at the evidence behind a surprising or decisive claim yourself.

1. Understand the feedback. Read the whole feedback file, trace the relevant current code paths, and read the rules that
   govern them: what `scripts/spec-for` lists as must-read for those paths, and the detail sections of the rules that
   bear on the finding. Identify the claimed behavior, the conditions that trigger it, and the consequence.
2. Verify whether the feedback is correct; do not take the reviewer's claim as established fact. Check its premises
   against the current code and specs, including guards or lifecycle rules that could invalidate it. Use a focused
   reproduction or check when code inspection cannot settle the claim, following the verification rules in `AGENTS.md`,
   "Tests and validation", `.agents/validation.md` and `.agents/test-evidence.md`. Distinguish a current problem from
   one that only existed at the reviewed commit. If verification is blocked or inconclusive, say exactly what remains
   unverified and why; do not present it as confirmed.
3. Write down the assessment for the user, with the evidence and any uncertainty: confirmed, partly correct, incorrect,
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
with more than one reasonable shape is not clearly settled; it goes into a question as usual. Record the Assessment with
the rule or decision quoted and where it lives; a Decision saying the outcome was recorded under this rule without
asking; and Completion criteria that include a size gate of about 100 lines of diff (code, tests and docs, not counting
`TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), over which execution blocks and brings the item back
to the user. The feedback file stays and Execution starts `pending`, as for any decided item: this rule changes who
decides, not when the fix is made. List these items with their basis on the page, alongside the covered ones; the user
can revise any of them.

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
is covered, the uncovered part goes into a question. List the items settled this way on the page too, with their basis,
but don't ask about them. When preparation leaves nothing to ask, there is no page: report all of these in conversation.

## Product terms first

This covers everything the maintainer reads during triage: the page, replies on it, and messages in conversation,
progress reports included. The council's brief follows it too, because its wording ends up on the page. Assume the
maintainer uses Farhelm and knows its main parts (the desktop app, the helm, the supervisor, hosts, sessions,
sandboxes), and has read neither the feedback nor the code.

Describe each problem in this order:

1. **What you do**: where the user is in the app and what they click or type, with the names they see on screen (the
   button, the dialog, what it asks).
2. **What Farhelm does**: what happens next, as the user sees it.
3. **What goes wrong**: what the user loses or is surprised by, and what has to coincide for it to happen.
4. **How sure we are**: confirmed or not, how it was checked (by reading the code or by reproducing it), and what is
   still unverified.

Only then go into how it works inside, and only as far as the choice depends on it. Introduce any internal part by what
it does. Function and type names, internal flags, buffer or schema numbers, private state names and rule IDs stay out of
titles, questions, options and those four parts. A rule ID or a filename can follow as a reference. If a problem has no
visible effect on the user, say so, name the part of Farhelm it is in, and explain what that part is for.

A title names the situation, not the principle behind it. On 2026-12-28 a question about three different features was
built around the principle they shared, whether a click or the moment an item's turn comes decides. The maintainer
rejected it: "This is unreadable nonsense. You have to give more context. What are we even talking about? What is
confirmed work? What user-facing flow are we talking about?" Split into one question per situation, all three were
answered at once. One of them was titled "Replacing several sessions: should a terminal tab that opens late be closed
too?"

Before the questions go to the council, have a sub-agent that knows nothing about the work read only their text, with
the options but without collapsed parts or references. Ask it, for each question, what the user is doing, what goes
wrong, whether that is confirmed, and what each option would change for the user. Where it can't say or has to guess,
rewrite and ask a new one. Do the same for any question you add or substantially reword later, before the maintainer
sees it.

## Grouping items into questions

Look for items that put the user in the same kind of situation and raise the same choice there, and ask about it once.
Aim for the fewest questions that settle every undecided item. Two limits:

- Items belong together only when one answer, with its reason, really applies to all of them, and when one description
  of what the user is doing and what goes wrong fits them all ("Product terms first"). Sharing a subsystem, a bucket or
  an abstract principle is not enough. If you can only say what they have in common in abstract terms, ask separately,
  even though that means more questions.
- Every undecided item is in exactly one question, by name. Never drop one, or fold it in unmentioned, to get the number
  down.

Each option says which outcome every item in the question would get. Besides treating them all alike, offer in-between
options that treat some differently wherever a sensible person might draw a line (fix the ones that ordinary use runs
into, leave the ones that need unlucky timing), and always "leave for later". Work out your recommendation and its
reason.

For each question, search for what the maintainer has already ruled on the same subject: `TRIAGE_OUTCOMES.md`,
`TRIAGE_OUTCOMES_ARCHIVE.md` (search it by subject, don't read it through), and the maintainer reviews in
`product-council/decisions/`. A ruling that clearly settles an item takes it out of the question ("Preparing each item"
says when). Otherwise it goes in the question and in the council's brief. If an option would reverse a ruling, say so.

## The council's opinion

Every question comes with the product council's opinion, even when there is only one question. The council only advises.
Every question goes to the maintainer whatever the council's outcome, and nothing the council says decides an item.

Put the drafted questions to the council before you finish the page, following `product-council/.agents/convening.md`:
related questions share a brief, and separate briefs run at the same time. Tell the maintainer that the page waits for
it. The brief has the same options the maintainer will get, except "leave for later", and leaves out your recommendation
as that file requires. "Asked by" is `triage of <which findings>`.

Then go over your questions again:

- If the council shows that a fact or an option is wrong, check it yourself and correct it.
- If it wants something none of the options offers, and that is reasonable, add it as an option with its cost. The
  maintainer can only pick what is there.
- If it just disagrees with your recommendation, leave both standing and let the maintainer judge.

Write one decision record per question. If you changed the options after the council answered, the record says so.

When the council stops because a model is missing (`product-council/AGENTS.md`, "A missing model stops the council"),
tell the maintainer which one and how it failed. Relaunch it if you can fix the cause; otherwise serve the page without
it, because the questions don't depend on the council. A question the council didn't finish says that there is no
opinion and why, and has no picker for one. Never make up an opinion or show single members' answers as the council's.
If the council can run again while such a question is still open, add its opinion then.

A question you add later, or whose options change so much that the council's answer no longer fits, goes to the council
before it goes on the page. Answering the maintainer or clarifying a question's wording doesn't need another round.

When triage ends, also when it is cut short, record what the maintainer thought of the council's opinions per
`product-council/.agents/reviewing.md`, "Recording the review", then go through its "Improving the principles and the
process". Only feedback about the council counts as a review; picking the option the council preferred doesn't. In a
reviewed record, also say what the maintainer chose in triage and which of the council's suggestions that left out. Land
all the records, the unreviewed ones included, in one PR of their own (`product-council/AGENTS.md`, "The log"), never
together with `TRIAGE_OUTCOMES.md`.

## Presenting items on one page

Ask on one page using the `interactive-artifact` skill; load and follow it by name. When the questions and the council's
opinions are ready, write one page holding every question, serve it, and give the maintainer its URL. Ask in
conversation only when the maintainer explicitly asks for the conversation instead of a page; "ask me" is not that
request (maintainer, 2026-10-26). In conversation, ask one question at a time, with the council's opinion in the same
message as the question, never afterwards. Do not publish the page as a snippet or anywhere else unless the maintainer
asks.

Write the body fragment as `page.html` in a private directory inside your scratch directory (`AGENTS.md`, "Agent scratch
space"). Follow the skill for styling, serving, sharing the URL and any tunnel instructions, waiting for submissions,
status, replies and shutdown. Use its chosen port and tokenized URL. If the skill is unavailable or its server fails,
stop and report why. Finish the page using the skill's completion procedure when no undecided items remain or the
maintainer ends triage.

Order the questions by the highest bucket among their items, then by index order, and list the items settled without a
question after them, collapsed. Word everything as "Product terms first" in this file says. Each question has, in this
order:

1. A short title that names the user's situation, the number of items it settles, and their buckets.
2. What you do, what Farhelm does, what goes wrong and how sure we are, with concrete examples from the items; then any
   earlier ruling of the maintainer's on it.
3. Your recommendation with its reason, then the decision question as a picker with one choice per option. Each choice
   has a short label, the outcome it gives each item (`discard`, `fix spec`, `fix code`, `fix spec+code` or `other`; by
   item number where they differ), and a line on what it would change and roughly how much work it is. The recommended
   option comes first and is marked, "leave for later" comes last, and a free-text field follows, in which the
   maintainer can name exceptions by number. Nothing is preselected.
4. Its items, numbered and each collapsed under a plain-language title. Inside: whatever of the four parts the question
   hasn't said about this case, then the assessment with its evidence and what remains unverified, the bucket and why,
   and the feedback filename. Number items through the whole page and never renumber them, so that a number means one
   item.
5. The council's opinion, marked as changing nothing: its outcome (confident, tentative or deadlocked), what it would
   pick, why, where the members differed, and what it would add beyond the options. Then a picker of its own with Agree,
   Partly, Disagree and Skip, and a free-text field.

For a question about a single item, parts 2 and 4 are one. Use the feedback filename as the stable picker id there, a
short name of its own for a question about several items, and `council:<that id>` for the council's picker. Use the
skill's picker markup, and its Submit and wait mechanism to collect answers; the skill preserves picks and text across
page updates.

When a submission arrives, first save it in the triage working log and push the log (`review_feedback_queue/AGENTS.md`,
"Flows and reading lists"): the maintainer's words exactly as written, and for each pick the question, the full text of
the option and the items it covers. The page and your notes are in `/tmp` and may be lost. Then act on each question:

- a pick is the maintainer's decision for every item in the question, recorded as "Recording the outcome" in this file
  describes. It covers exactly what the option says. A comment alongside it is their rationale and scope, preserved in
  the Decision field in their words, and an instruction in it (a spec principle to add, a wider rule to apply) becomes
  part of the completion criteria. An item they name as an exception gets the outcome they give it, or stays undecided
  if they give none;
- a comment without a pick is a question or a proposal: answer it on the page, beside the question it was asked on, so
  the maintainer reads the answer where they will pick (a request for elaboration asked through the page is answered
  there, not only in conversation; the maintainer set this on 2026-10-22), and record nothing for those items until the
  maintainer decides, except for an item whose outcome the comment states outright;
- "leave for later", or neither a pick nor a comment, leaves the items undecided in the queue. It is never a `discard`;
- a `council:` pick, and anything written in its box, is feedback on the council. It never decides an item, and agreeing
  with the council doesn't adopt something it suggested beyond the picked option. If the text also seems to ask for
  something, ask on the page whether it is meant as an instruction. Skip and no answer both mean not reviewed, never
  agreement.

Comments and suggestions anchored to an item or a question follow the same rules as the question's free-text field, and
ones anchored to the council's opinion the same rules as its box; a proposed wording change alone does not choose an
outcome. Use the skill's replies to answer and clarify on the page. The submission is the decision, so do not ask the
maintainer to confirm picks before recording them. Then update the same page in place before waiting again: undecided
items stay in their question, answers and follow-up questions are added, and decided items leave the page. Unchanged
picks must not record duplicate outcomes. These submissions authorize triage decisions only; execution still needs the
separate command in `review_feedback_queue/AGENTS.md`, "Triage and execution are separate".

## Asking for a decision

Word the question, its items and its options as "Product terms first" in this file says.

Recommend an option with its reason, and record nothing until the user decides. A recommendation is not a decision;
unresolved items stay undecided. The outcomes an option can give an item are:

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

After each decision, create or update root `TRIAGE_OUTCOMES.md`. Every item gets its own entry, also when one question
settled many: execution takes items one at a time, so each entry has to make sense without the others or the page. Use
one heading per feedback filename, spelled exactly as it appears in `review_feedback_queue/`, with these fields:

- Outcome: one of the five values in `review_feedback_queue/.agents/triage.md`, "Asking for a decision".
- Assessment: the correctness verdict, supporting evidence, and any unverified claims or limitations, separate from the
  user's chosen outcome.
- Decision: the user's rationale and agreed scope; preserve their meaning rather than substituting the recommendation.
  For a shared question, quote it, say how many items it settled, and give the option chosen, the date, and what the
  option means for this item. For spec changes, include the underlying principle and the rule IDs it changes (or the
  module or product part a new rule goes in); for `other`, include the negotiated action.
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
