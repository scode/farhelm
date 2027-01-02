# Reviewing

Reviewing landed plans and answering blocked ones, including abandoning a plan. The plan reviewer reads it before
reading the monitor's status (`plans/AGENTS.md`, "Flows and reading lists").

> NOTE: In an unattended run (plan executor, landing monitor, delegate), an instruction here to ask, confirm with, or
> propose to the maintainer follows `AGENTS.md`, "Unattended runs".

## Keeping the review across compaction and reboot

A batch can outlast the context window several times over. Before starting a landed-plan review, create a private
directory (mode 0700) under `$(git rev-parse --absolute-git-dir)/landed-reviews/<uuid>/` in the persistent checkout. Use
that checkout even if you do the work in a disposable clone. If the checkout itself is temporary, use a private
directory under `${XDG_STATE_HOME:-$HOME/.local/state}/farhelm/landed-reviews/` on persistent storage. Keep the path in
the session handoff. This is the review's scratch directory for material results, including council runs. Never commit
or push this working state.

Keep a short `log.md` there identifying the review, checkout, starting commit, reports, reading list and next step. Save
material results as you go, including partial work. Index them by plan or effort in the log or a file it names. Keep the
summaries, evidence behind open questions, effort recommendations, council briefs, debate prompts, every member's full
answers each round, draft decisions, review findings, page inputs, submissions and follow-up dispositions. Use this
directory for the council runs and a separate private subdirectory for the served page. Keep the URL token out of the
log. Disposable copies of the source tree can stay in scratch. Only the finished council records and other normal review
deliverables go through the repository workflows below.

Record work in progress before launching it and the result as it finishes. Before a queue or PR action, save the
instruction authorizing it. Record the outcome and identifiers afterwards. On resume, find this review by its checkout,
commit and reports, read its log first, then reload the governing instructions and the files for the unfinished work.
Check running jobs, saved answers, submissions and current queue and PR state before retrying anything. Reuse completed
work for unchanged inputs. Rebuild missing or stale results. Keep the files until the review and its follow-ups no
longer need them, then remove this review's private directory.

## Reviewing the plans: "review the plans"

NOTE: This is review after the fact. By the time a plan reaches this flow its work is already on main; approving it ends
its tracking, and it does not gate anything. The one exception is a blocked plan, which waits for an answer.

Do its work in a checkout of its own, never in an executor's or the monitor's checkout. A temporary one is fine; it goes
in your scratch directory (`AGENTS.md`, "Agent scratch space"), not beside the other checkouts, and you delete it when
the review ends. Any session may run it, the monitoring session included. It starts with the monitor's status, then
works through every landed plan in `REPORTS.md`, oldest first, then every `[blocked]` plan in queue order. "Show blocked
plans" and "check for blocked plans" are the same flow limited to blocked plans, still starting with the monitor's
status.

The monitor's status is one line, taken from the `## Status` section of the monitor's log, the `landing` record
(`plans/.agents/outside-files.md`, "Files outside the repository"): when it last checked, or when and why it stopped.
Never read it with the records tool, which is the unattended flows' own. On the host the monitor runs on, read `log.md`
in `farhelm/landing/` in the landing slot's clone as a plain file (no git there: `.agents/agent-records.md`, "Reading
records"); that is the live copy. Anywhere else, read the same file in a clone of `agent-records` of your own after a
fetch, which is the copy as of the monitor's last push, and there you may ask git when it was pushed. Report the line
(and, for a pushed copy, when it was pushed) without judging from its age whether the monitor is alive: keeping it
running is the maintainer's job, done out of band. A missing log means no monitor has run, and nothing is landing. Add
any flags `queue status` raises.

By default, review the landed plans on one page using the `interactive-artifact` skill; load and follow it by name. Do
not publish the page as a snippet or anywhere else unless the maintainer asks.

Assume every report and Landing section was written by whatever agent or model ran the work and is likely opaque,
compressed, or full of internal mumbo jumbo. The agent running the review flow is presumed to be strong at speaking to
humans. Do not echo or lightly paraphrase unclear report text: investigate what the report is actually talking about
(read the plan file, the linked PR diffs, the rules `scripts/spec-for` lists for them, or the touched code whenever a
summary, leftover, or decision point is unclear) until you genuinely understand it, then restate it as clearly as
possible (`AGENTS.md`, "Talking to the user"). Start from user-facing, high-level terms — what someone using Farhelm
sees, does, or risks, and what real choice is on the table — and introduce technical details only as needed to make the
concrete consequence or tradeoff clear. Never lead with internal mechanics (slot pools, internal flags, lock names),
spec-wording framing ("how should we word this rule?"), or opaque spec rule IDs (`R-XXXXX`) as if the maintainer knows
them. For any behavior gap or caveat that needs a decision, open with the user-visible guarantee and the exact
circumstance where it does not hold (for example: "X is not an absolute guarantee: under circumstance Y, the user sees
Z. Is that acceptable?"); put spec wording or internal mechanics last or leave them out, and include a rule ID only as a
parenthetical searchable reference if useful. Apply `plans/AGENTS.md`, "Making a product decision from the question
alone", to each whole item, including FYIs, effort choices, council advice and clarifications on the page or in a
walkthrough.

Before sharing the page, have a fresh read-only sub-agent check the text the maintainer actually sees. Give it this
section's reading test and only the visible text for each item, with its heading and options. Exclude collapsed reports,
code and your background notes. Have it read each question without relying on other items, and each plan without the
council's answer first. Include every decision and recommendation, even in a large batch. One reader can cover many
items. Save its findings in the local review directory.

Ask the reader to describe how the user gets into the situation, what the user does, what appears where, what happens
next, what could be lost or recovered and what each choice changes. For each council bullet, ask it to say from that
bullet alone whether following it requests any work and exactly what. Have it flag every assumption it had to supply. If
it can only repeat the question or has to guess, verify the facts, rewrite the item and have a fresh reader check the
revision. The council record's separate cold read cannot catch missing context in the page summary. When the maintainer
asks for clarification, fix the item itself, check the other items for the same omission and keep the picker IDs stable.

The page holds every report in `REPORTS.md`, oldest first, cut down to what the maintainer can act on; they made this
concise form the default on 2026-10-23. Multi-plan pages open with an "At a glance" summary table linking to each plan
with Clean / FYI / Decision badges so the maintainer can spot what needs attention immediately. Effort-linked plans are
grouped up front under an effort section headed with the effort title, a link to `efforts/<slug>.md`, the landed plan(s)
in that effort, and an optional queue-status line. Only an open question about the effort gets a decision section
(`effort:<effort-slug>` picker). Standalone plans stay at top level. Multiple landed plans from the same effort sit
together under that single effort section in oldest-first order, and top-level sections (effort groups and standalone
plans) appear in the order of their oldest plan in `REPORTS.md`. Each report gets, in this order: its attention
badge(s), PRs, and summary line; one or two sentences on what was done, in plain product terms; then any
`decision_needed` items separated into a warning callout and any minor FYI leftovers in a short list (clean plans omit
leftover filler). Look for real gaps, known wrong behavior and risky untested paths with a concrete consequence. Filter
a report's "Open questions" and Landing notes independently. Reserve "Decision needed:" for a choice specific to that
report that existing decisions and plans leave open and the maintainer might plausibly answer differently from the
default. Drop routine spec-wording alignments (such as tightening a summary line to match already-approved detail and
code) and negligible accepted-gap housekeeping unless a genuinely noticeable user-facing guarantee is at stake. Keep
each item concise — one or two clear sentences when that is enough, or as much concrete user-facing context as a
decision needs so the maintainer can actually understand and act on it without opening the report. For every leftover
shown on the page or in a one-at-a-time walkthrough, identify immediately who left it (the executor or the landing
monitor) and include their brief explanation of why it was left over (for example, out of scope, ambiguous tradeoff,
fenced off, or pre-existing). Keep that provenance and reason intact when summarizing; if an older report omitted the
reason, say so rather than guessing. For every leftover about something that can go wrong, say how someone would get
into that situation, and leave it out when there is no real way there (`plans/.agents/maintainer-writing.md`, "Writing
for the maintainer"). Reports can miss this, so check the code yourself before putting the item on the page or asking
the council about it. Leave out checks that ran, a database schema version bump on its own, changelog and release
bookkeeping, documentation polish or stale user-facing docs pages (handled by dedicated docs refreshes,
`website/AGENTS.md`, "Regular changes do not edit docs pages"), stale comments, test hygiene, screenshot refreshes, what
the landing already fixed, flakes already recorded, caveats that are design choices the maintainer already made, and
notes that something was not tried on a real Mac or in the real desktop app, unless the untried case is particular or
risky. A leftover that a later commit verifiably resolved may say so beside it. Then the full report, collapsed; then a
picker with an "Approve" choice — and, when the plan has an available council opinion, two more choices ("Approve and
follow the council's recommendation" and "Go with the council's opinion where they are confident") — plus a free-text
field; then, unless the plan is clean, the product council's opinion, with a picker of its own ("The council's opinion"
below). Use the plan's slug as its stable picker id. The summary and the leftovers are the session's own clarified
restatement of what the report and its Landing section raise (verified against the code or diffs whenever the report is
unclear), never unrelated new review findings. The skill's Submit and wait mechanism collects the choices, comments and
suggestions.

For each effort that has one or more landed plans on the page, read `efforts/AGENTS.md` and the linked brief, and check
`python3 -B scripts/todo-picker.py efforts` for anything already captured or queued for that effort. Review the reports
against main, earlier decisions and the work already scheduled. Always reassess the effort. Ask only when the
maintainer's answer would change what happens next. Apply the same test to the page and a walkthrough.

- Keep a follow-up that makes sense from one report with that report, even when the work belongs to an effort. Say who
  raised it, what the approved change left out and what additional behavior is proposed. For example, if creating a
  session now keeps matching filters, ask about extending that behavior to quick-switcher picks there. A plan
  instruction or an adopted recommendation settles that scope once. Keep the effort link when planning it.
- Reserve an effort question for a separate choice about the broader work, such as which of two directions to pursue
  next after several experiments, changing an agreed sequence in light of new evidence, or ending the effort. Name the
  reports or findings behind it and explain why deciding the individual plans leaves this choice open. Compare against
  doing nothing. If the next step is already agreed, scheduled or waiting for results, omit the question. Reaffirming a
  decision, recording progress or offering a generic opportunity to change course never counts.
- Pass one entry per linked effort in `--efforts`. For a settled effort pass only `status` with the existing direction
  or what is pending. Keep the heading, link and plan reviews. Omit the effort picker, effort-level council opinion and
  rating. Otherwise supply a `recommendation`, optional `status`, and `choices` as described in
  `scripts/plans-landing/README.md`. Size new work to the confidence horizon and group related follow-ups. Name concrete
  new TODOs in `proposed_todos`.
- Offer only meaningful alternatives, always including an explicit **Leave as is** button first (`leave-as-is`) so the
  maintainer never feels forced into a choice with side effects. Write the consequence inside each button (leaving the
  picker unselected has the same no-side-effect behavior as **Leave as is**). Name the change, what you’ll do on
  submission, what waits for separate approval and what existing work is unaffected. For Reconsider name the question to
  discuss and what waits. For Pause or Finish name the outstanding work to settle and what changes afterwards (setting
  `Status: paused` only takes the effort out of the default todo planning flow's open/reassessment list until resumed;
  it does not pause or cancel queued plans). No effort choice approves a report, authorizes landing a new plan or
  implicitly stops queued work. Never describe already scheduled work as a result of clicking Continue.

Have the cold reader explain why each effort question is still open after the plan choices, and how each option differs
from **Leave as is**. Move misplaced questions back to their plans and remove redundant ones. If a clarification changes
where a question belongs, preserve earlier answers. Never require another approval for a report already decided.

Write the body fragment as `page.html` in the private page directory above.
`scripts/plans-landing/landing.py review-page` builds it from your summaries, written as JSON
(`scripts/plans-landing/README.md` gives the shape), and the reports in your checkout, escaping all report text. Use
`--note` to explain the default in one line. Trivial fixes land directly. Other work goes to a planning PR for approval
here. Write "held" to park a new plan or "TODO only" to skip planning. Follow the skill for styling, serving, sharing
the URL and any tunnel instructions, waiting for submissions, status, replies and shutdown. Use its chosen port and
tokenized URL. If the skill is unavailable or its server fails, stop and report why.

Act on each submission:

- for a linked plan, apply "Reviewing an effort" below before any approval, including batch approval;
- `approve` ("Approve") approves the plan (`queue approve`, as the approve item in this section says;
  `scripts/plans-landing/landing.py approve` runs it for several plans in a row from a plain git clone) without acting
  on the council's opinion;
- `approve-follow-council` ("Approve and follow the council's recommendation") approves the plan and carries out the
  council's recommendations for it, including tentative recommendations (deadlocked items have no single recommendation
  to carry out; leave them untouched or ask unless the maintainer says otherwise). Anything written in the plan's text
  box can adjust or exempt items;
- `approve-follow-council-confident` ("Go with the council's opinion where they are confident") approves the plan and
  carries out only the items whose council outcome is `confident`, leaving `tentative` and `deadlocked` items untouched
  (unless the plan's text box says otherwise);
- a comment with an instruction is that instruction, whether or not an approve choice is selected: a follow-up, a
  TODO.md entry (in the bucket `plans/AGENTS.md`, "Follow-up TODO entries", names, unless the maintainer names another),
  a spec or review-queue edit, a question to answer, or anything else it asks for;
- a `council:` pick, and anything written in its box, is feedback on the council ("The council's opinion" below). It is
  never an approval, an instruction or an effort decision;
- an unselected report without a comment means the maintainer did not get to it. Leave it for later. It is never a
  follow-up or a rejection.

Comments and suggestions anchored to a report count as comments on that report; a suggested edit alone is not an
approval. Reply on the page where clarification or an answer is needed. After recording decisions, remove handled
reports and update the same page before waiting again; unchanged picks must not repeat queue actions. Finish the page
using the skill's completion procedure when the review ends or no reports remain.

### Handling follow-ups in this session

Start on each requested follow-up as soon as the submission arrives, while the maintainer still has the context. Apply
this to written instructions, recommendations adopted on the plan picker and agreed effort work. A council
recommendation to "fix now" doesn't make the fix trivial. A question alone calls for an answer. On partial submissions
keep listening for revisions and follow the deferrals in "Reviewing an effort" for linked plans.

Before approval removes a report, keep the request, relevant findings, agreed scope, plan slug and landed PRs in the
local review directory. Track each item's disposition and PR across submissions. Check for existing work on main and in
open PRs so the same fix raised by two reports or repeated in a later submission gets done once. Only approve a report
when asked.

- **Trivial fixes.** Correct an obvious spec mismatch with already settled behavior, a typo or an equally unambiguous
  one-liner immediately. Check the governing rules first. A short diff that could change a guarantee, violate a rule or
  require a product choice goes through planning. No TODO or plan for a direct fix.
- **Substantive work.** The request is also a request to plan it now. Consider the agreed work across reports together
  before drafting. Group it per `plans/AGENTS.md`, "Follow-up TODO entries", without a separate grouping approval. On
  partial submissions start investigating immediately and revisit the groups as answers arrive. Never add work from an
  unanswered report. Run the full planner flow in this session (`plans/AGENTS.md`, "Flows and reading lists", Planner),
  including its reading list and clean-main boundary. Use a separate clean checkout in scratch if review work occupies
  this one. Draft the TODO text from the request and use it as the planner's input even when it isn't on main yet. Reuse
  a matching unassigned TODO. Skip work already scheduled. Take these items straight to drafting, spec review and the
  planner's questions page, including release notes. Don't send the maintainer through TODO selection or ask them to
  start another session.

  Open the normal planning PR with the new TODOs in Plan follow-ups unless directed otherwise, their assignments, plan
  files and queue entries together. Include the effort links where applicable. Default each new plan to `[pending]`, or
  use `[held]` in that same PR when requested. Show the PR and intended states and wait for explicit approval of that
  PR. Approving the landed report or adopting council advice does not approve the planning PR. After approval, recheck
  and merge per the planner flow. Verify the assignments and queue on fresh main. A pending plan may already have been
  picked up.
- **Explicit exceptions.** Honor a request to capture only a TODO, defer planning or send the original plan back for
  another round. Only that last choice uses `queue follow-up` as described below. It keeps the report, so resolve any
  conflicting approval first. Asking to hold a new plan still gets full planning.

For direct fixes and review bookkeeping (including brief updates, requested review-queue edits and TODO-only captures),
open separate `jjstack` PRs and merge promptly once the applicable checks pass. Keep these independent of the planning
PR so nothing lands a plan early or holds a trivial fix for planning. Leave a PR in draft for a failing check,
ambiguity, unsettled rule wording, unexpected conflict or a request to review it first. Report what landed, what awaits
approval and what remains open.

### Walking through reports and blocks

The one-at-a-time walkthrough in this section is used when the maintainer asks for it. Blocked plans are still presented
one at a time in conversation, because each needs an answer.

When walking through a landed plan one at a time, check first whether it belongs to an effort (`## Effort`). If it does,
announce the effort up front — its title, a link to `efforts/<slug>.md`, and which landed plan(s) awaiting review belong
to it — before walking through the plan's details. When multiple landed plans awaiting review belong to the same effort,
group them together under that effort in oldest-first order (ordering effort groups and standalone plans by their oldest
plan in `REPORTS.md`), walk through each plan and its approval decision, and then ask any remaining effort question
once. Start each plan with plain-language context (`AGENTS.md`, "Talking to the user"): what the work was about, in
product terms. Then walk the maintainer through the report rather than pasting it: what landed, the things they should
know, the open questions and possible follow-ups, anything the Landing section adds (what it landed alongside, fixes
made while landing), and a link to the full report on GitHub,
`https://github.com/<OWNER/NAME>/blob/main/plans/reports/<slug>.report.md`. Then ask for a decision:

- approve: `queue approve`, which removes the plan's `REPORTS.md` line, its plan file and its report. The work stays on
  main; only its tracking ends.
- requested follow-up work: apply "Handling follow-ups in this session" above. For an effort-linked plan, record the
  brief update per "Reviewing an effort" before approving.
- explicitly send this same plan back for another round: write the maintainer's words verbatim (plus any agreed
  restatement) to a file and run `queue follow-up --decision <file>`, which puts the plan back at the top of `INDEX.md`
  as `[pending]` with the follow-up in its Decisions. Its report stays, for the next round's "since the last review"
  section. Plans that ran after it no longer wait on it (`plans/.agents/queue.md`, "States, and the script that moves
  them"). To park this same plan on return, add `--hold` to that command.
- leave it for later, which changes nothing.

For each blocked plan, start with the same context, then present the Blocked question, and ask for a decision:

- answer: the maintainer's words verbatim (plus any agreed restatement) to `queue answer --decision <file>`, which moves
  the question and the answer into Decisions and puts the plan back to `[pending]`. When the maintainer also wants it
  parked, add `--hold`, which puts it on hold in the same commit. A plan whose question opens "Blocked while on hold"
  goes back on hold either way; say so, and that "unhold plan X" schedules it;
- abandon (the abandoning paragraph at the end of this section);
- leave it for later.

A plan the monitor blocked while landing may already have some of its PRs on main; its question says which. Answering
sends it back to an executor, which builds on what landed.

Record each decision as it is made, so executors can pick up answered and followed-up plans while the review goes on.
End by summarizing what was approved, sent back and answered.

Abandoning a plan: only a plan still in `INDEX.md` can be abandoned (pending, held, blocked, or complete; a claimed one
is released first). Close its open PRs, then run `queue abandon`. If other plans run after it, ask the maintainer
whether they block (`--dependents block`, which gives each one a Blocked question about it; a held one stays on hold
through the question and its answer) or drop the dependency (`--dependents drop-dep`). Ask what happens to the plan's
source (the TODO entry goes back to unplanned, or the triage outcome's Execution back to `pending`, or something else),
and land that as its own PR per `jjstack`. Abandoning leaves whatever already reached main in place, so for a plan with
merged PRs, ask whether a revert is wanted. A landed plan cannot be abandoned: its work is on main, and undoing it is a
follow-up. Before abandonment note any effort link and what already landed. In the source PR preserve that link if
returning the step to unplanned, or settle the brief with the maintainer if dropping it. A follow-up may have no TODO
left. Verify the result with `python3 -B scripts/todo-picker.py check`.

## The council's opinion

Every plan with leftovers and every open effort question comes with what the product council would have said about it
(`product-council/AGENTS.md`). The maintainer asked for this on 2026-12-23 to see how the council does on real plans and
to tell it where it's wrong. The council never acts on its own, however confident it is, and its opinion never changes
what the page says about a plan, what you recommend, or which leftovers count as decisions. Nothing in the
`council:<slug>` feedback picker approves or instructs anything either. Only the maintainer's explicit choice on the
plan's own picker (`approve-follow-council` or `approve-follow-council-confident`), or a written instruction in the
plan's box, authorizes adopting the council's recommendations.

Finish your own summaries, leftovers and effort recommendations first. Then put these questions to the council,
following `product-council/.agents/convening.md`, with your clone's `main` as the commit:

- for each plan with leftovers, one question per leftover on the page, FYIs and called-for decisions alike: what should
  happen with it? Usual options are leaving it for good, fixing it now, and planning it as a follow-up;
- for each of those plans, one more: now that this has landed, does anything else need to happen? This is where the
  council can bring up something in the report that you left out;
- for each open effort question, which of the proposed next steps to take. Skip settled efforts.

Skip the council for a clean plan, one with no called-for decisions and no FYIs. The maintainer doesn't want it asked
when there is nothing to decide. If that leaves no questions at all, `council.json` is `{}`.

Otherwise tell the maintainer that the page waits for the council. A brief covers one plan, or a few small ones, up to
eight questions. Run at most six briefs at a time by default. Point members at the plan, its report and its commits on
main (their copy has no remote). The reports contain the executor's and the monitor's recommendations, so say in the
brief that those are one agent's view, and leave your own out.

Write one record per plan you asked about and one per effort, with `draft` and all of its questions, in your clone.
"Asked by" is `landed-plan review of <slug>`. Then write `council.json` for `landing.py review-page`
(`scripts/plans-landing/README.md` gives the shape). The page has the same reader as the rest of it, so say each opinion
plainly and start with what the user would get. If the council disagrees with something you wrote, leave both. If it
shows that you got a fact wrong, check it yourself and correct the fact.

On every review page and in every walkthrough, start each council bullet with what following it would do. Put this in
the visible heading or the first words of the opinion. Confidence answers a different question.

- **Leave as landed — no follow-up.** Use this only when accepting the recommendation requires no further work.
- **Change —** say what happens today and what would happen instead. If some behavior stays the same, separate it from
  the change. For example, “Change — Today a returned message drops out of the waiting list and can disappear on reboot.
  Let the user copy it after reboot too. Farhelm still won’t resend it automatically.”
- **Follow-up —** name the work even when the app stays as landed, such as correcting a guide, adding tests,
  investigating a risk or closing a TODO. Say explicitly that the app stays the same when that is settled.
- **No agreement —** spell out the alternatives and say that neither council approval picks one.

Check each bullet against what landed and any later fixes. “Keep” alone can mean either preserving existing behavior or
building a way to retain something. Split independent recommendations, preserving their confidence. For effort advice
say explicitly whether it adds work, waits for existing work, or changes direction. Never infer a request from a
feedback rating.

When the council stops because a model is missing, tell the maintainer which one and how it failed, and go on with the
review. Give the plans it didn't finish an `unavailable` entry with the reason.

The picker offers agree, partly, disagree and skip. Skip and blank both mean not reviewed, never agreement, even when
the maintainer wrote something in the box. When something written in a council box also asks for work to be done, ask on
the page whether it is meant as an instruction before doing it. In a one-at-a-time walkthrough, give the council's
opinion after the maintainer has decided on the plan, and ask what they think of it.

When the review ends, record their answers per `product-council/.agents/reviewing.md`, "Recording the review", and land
all the records in one PR (`product-council/AGENTS.md`, "The log"), including the ones they didn't get to. Do this
before you delete your clone, and also when the review is cut short. Then go through that file's "Improving the
principles and the process". A plan that comes back for review after a follow-up gets a new record.

## Reviewing an effort

Approval ends tracking for an individual plan. When needed, the `effort:<effort-slug>` picker at the end of its section
decides what to do with the larger effort as a whole. Neither choice implies the other: approving some plans while
holding another back with a question works cleanly whether `effort:<effort-slug>` is left blank or answered. Read the
plan text fields, the effort text field, and anchored comments first. Answer questions and resolve conflicting
instructions before acting. An effort choice alone leaves unapproved reports open. Keep the answer on the page and
record any settled direction and agreed wording in the brief against the reviewed plan slug(s) and landed PRs, leaving
the effort open until every plan in it is resolved. When reopening review for remaining plans in that effort, show that
settled decision as status and carry it forward unless revised or withdrawn. A missing picker or a blank one on a fresh
page doesn't withdraw it.

On a partial submission, answer questions and prepare changes but leave both plan and effort pickers on the page. Defer
approval (including batch approval), follow-up, brief changes and successor capture until the pass closes. Reconcile
plan and effort answers then, including unchanged earlier picks and withdrawals. The maintainer may have reached only
some pickers when sending a partial answer.

- **Leave as is** (or leaving `effort:<effort-slug>` unselected with no settled effort decision) leaves the effort open
  with no side effects — no status change, no discussion, and no new TODOs or plans — leaving any already-queued or
  captured work untouched (and leaving an effort with nothing in flight open for reassessment later).
- **Continue** means plan the named new work once for the effort. Settle any unclear scope first.
- **Reconsider** means revisit the approach with the maintainer. Record the new direction or outstanding questions.
  Leave the effort open with no new TODOs unless the maintainer also settles and requests them (and settle any
  already-linked TODOs or queued plans that no longer fit).
- **Pause** and **Finish** set the brief's status to `paused` or `finished` once any remaining linked TODOs are settled
  and every plan in the effort (including any plan held back with a question or sent for follow-up) is ended through
  review or abandonment. Retain the findings either way. Setting `Status: paused` removes the effort from the default
  todo planning flow's open/reassessment list until resumed (`Status: open`); it does not pause or cancel queued plans.

Apply "Handling follow-ups in this session" to corrections too. If the maintainer explicitly sends the same plan back,
keep its effort link and don't duplicate the correction as a successor TODO. If a prior review already recorded a pause
or finish in preparation for approval, restore `Status: open` before sending the plan back. Preserve findings from this
round before another report replaces them.

For approval, use the review's normal follow-up PR rules above:

1. Before `queue approve` deletes a report and plan, land a brief update under `## Review of <plan-slug>` (the literal
   plan slug without backticks) for each approved plan. The batch approval helper checks for this heading (and when
   multiple plans from one effort are approved together, each gets its own heading before approval, sharing the effort's
   single decision). Record PR links, what was learned, the decision and any agreed next TODO wording and bucket(s). Set
   the agreed status here if pausing or finishing and no other linked TODOs, queued plans, or unapproved reports remain.
   Any plan awaiting review still takes precedence over a recorded pause or finish until approval. Keep new linked TODOs
   with their plans in the planning PR unless the maintainer requested capture only. Run
   `python3 -B scripts/todo-picker.py check` on each PR.
2. Refresh main and confirm the same report still awaits review. Approve it, handling a lost race or ambiguous result
   per `plans/.agents/queue.md`. If it went back for a follow-up, reconcile the brief and any newly captured TODOs.

On interruption check main, open planning PRs, queue history and the brief before repeating any action. Resume agreed
planning even if approval already removed the report. Never infer permission to continue from an executor's
recommendation.
