# review_feedback_queue/ rules

This directory is the review feedback queue: findings from code reviews (agent or human) that are real enough to keep
but were not fixed in the review itself. One file per finding, plus an index.

This file holds the rules that apply to all work here, and a reading list for each flow; the procedures are in
`review_feedback_queue/.agents/`. Before acting in any flow named in `review_feedback_queue/AGENTS.md`, "Flows and
reading lists", read every file in its reading list in full. After a compaction or resume, re-read every file in your
role's reading list before your next action.

## Files

- `INDEX.md` lists every feedback file with a one-line description of the problem. It must always match the actual files
  in this directory. Updating it is part of every change here, not a follow-up.
- `<mnemonic-name>.md` is one piece of feedback, named briefly after the problem (`disconnect-race.md`,
  `stale-cache-on-rename.md`), never a number or a date.
- `FILTER.md` holds the filters that keep low-value findings from automated review of committed code out of the queue
  and out of triage. It is not a feedback file and is not listed in `INDEX.md`. Its rules decide only what is worth a
  human's triage time; they are not product or coding rules, and nothing outside this directory's recording and triage
  work should apply them.
- `TRAILING_REVIEW.md` records the last commit on `main` whose trailing review completed, with the latest run's
  completion record. It is review bookkeeping, not a feedback file, and is not listed in `INDEX.md`.
- `TRAILING_REVIEW_HISTORY.md` keeps earlier trailing reviews' completion records. It is on no reading list, is not a
  feedback file, and is not listed in `INDEX.md`.
- `.agents/` holds the procedures the reading lists name. It is not feedback and is not listed in `INDEX.md`.

## Lifecycle

Feedback leaves the queue the same way it arrived: explicitly. A change, commit, or PR that addresses an item must
remove the item's file (and its `INDEX.md` line) in the same commit, change, or PR — or narrow the file to what remains,
if it only partially addresses it. A fix that leaves its feedback item behind is incomplete.

`review_feedback_queue/.agents/triage.md` and `review_feedback_queue/.agents/execute-outcomes.md` define the separate
"triage review feedback" and "execute triage outcomes" steps. Triage records the user's decision in root
`TRIAGE_OUTCOMES.md` without changing the feedback file or index; a finding the spec or a recorded decision already
clearly settles gets `fix code` without a question (`review_feedback_queue/.agents/triage.md`, "Preparing each item").
Execution applies that decision and removes or narrows the item in its own draft PR. A `discard` outcome means only "not
worth the human's time at this time", not that the feedback is wrong; its execution removes the file and index entry
without a spec or code change. The outcome ledger lives outside this directory and is not a feedback file to add to
`INDEX.md`.

`TRIAGE_OUTCOMES.md` holds only the decisions whose feedback file is still queued. An entry graduates to root
`TRIAGE_OUTCOMES_ARCHIVE.md` (moved to its end, unchanged apart from its Execution field) in the same change that
removes its feedback file or narrows it to an undecided remainder: an executed outcome's PR, a discard's removal, or
triage's immediate removal of an already fixed, covered or filtered item. Until that change lands on main the entry
stays in `TRIAGE_OUTCOMES.md`, so a review or triage session still sees the decision while its fix is planned, in flight
or in review, and does not raise the same item again. The archive is the historical record and nothing more: no reading
list or coverage search includes it. Open it only to follow a citation into it, when the maintainer asks about a past
decision, or to search for earlier rulings on the subject of a question for the maintainer or the product council
(`review_feedback_queue/.agents/triage.md`, "Grouping items into questions"). Citations of `TRIAGE_OUTCOMES.md` written
before the archive existed (2026-11-09), by heading or by line number, may name entries that now live in the archive;
look them up there by heading.

Exception: when triage verifies that a finding is fully covered by behavior a rule of the module spec tree explicitly
accepts (`review_feedback_queue/.agents/triage.md`, "Preparing each item", says when a rule accepts it), an existing
`Planned` item in TODO.md, a plan in `plans/queue/` that has not landed and whose work fixes it, a known bug recorded in
root `BUGS.md`, a filter in `FILTER.md`, or out-of-scope user-facing docs staleness (`website/AGENTS.md`, "Regular
changes do not edit docs pages"), record the basis in the ledger and remove the feedback file and index entry
immediately. These items must not remain in the queue to be skipped repeatedly. Completing this queue cleanup does not
mean the planned implementation is complete. A filter match likewise says nothing about whether the behavior is
acceptable in code; it only means the finding is not worth triage.

## Priority buckets

Every queued finding also has a triage priority bucket, recorded in `review_feedback_queue/INDEX.md`:

- `highest`: security-impacting bugs or bugs that can lose user data, credentials, processes, or other user-owned work.
- `high`: bugs that materially degrade the user experience, either through severe rare failures or moderate common ones.
- `other`: everything else, including correctness, diagnostics, cleanup, and convenience issues without those impacts.

Some consequences look like `highest` but are not (maintainer, 2026-10-14). Losing something the user can recreate in a
moment, such as unsaved form input or the clipboard's contents, is not losing user-owned work. Harm confined to
maintainer tooling (tests, release procedures, the docs build) stays out of `highest` unless it is catastrophic. A
documentation error is `highest` only when the statement could lead a reader into a security or data-loss mistake.

Assign the bucket from the user-visible consequence, not from implementation difficulty or reviewer confidence. A rare
security or data-loss consequence remains `highest`; uncertainty about whether a consequence crosses that boundary must
be surfaced to the user before finalizing the bucket. In an unattended recording, the trailing code review included,
surfacing means recording the higher bucket and writing the uncertainty into the feedback file and the final report,
never a question that waits for an answer (`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default").
Keep the index grouped by bucket, with the highest bucket first, and preserve index order within each bucket. Explain
the chosen bucket when presenting an item for triage, and revisit it if the user supplies a different severity judgment.

A consequence counts toward the bucket only once its route is established (maintainer, 2026-10-22). When a finding's
`highest` consequence depends on a step nobody has shown to happen in shipped code (a missing source premise, an input
sequence no shipped control produces), or on a person misreading a display that is correct but stale, bucket it by what
is established, `high` or `other`, and say in the file what would move it to `highest`. Re-bucket it once that route is
shown. An established route keeps `highest` however rare its trigger. A destructive confirmation or warning is not a
display the user can be said to misread: what it says is the limit of what the user agreed to, so harm beyond it keeps
`highest` even when the text was stale. Rarity is still not a reason to lower a bucket; an unestablished route is. This
rule only places findings in the index: a finding that could be in `highest` is still never dropped on one agent's
judgment (`review_feedback_queue/.agents/recording.md`, "Before recording a finding").

## Triage and execution are separate

This is a persistent triage flow, not an execution flow. Once the session is working through review feedback, remain in
triage mode across turns until the user explicitly starts a separate execution step. Every short command or agreement —
including “fix this”, “fix code”, “update the spec”, “let’s do that”, “agreed”, and “yes” — is a triage decision to
record, not permission to edit code, specifications, TODO entries, or queue files. The human must not repeat that this
is “just triage” or otherwise police the boundary on every item.

Execution requires a separate, unmistakable command that names the action, such as “execute the recorded triage
outcomes”, “implement the approved fixes now”, or “start the execution phase”. Contextual agreement with a
recommendation never starts execution. When execution is explicitly started, apply only the recorded scope and stop for
the documented complexity or scope gate rather than silently expanding it.

## Flows and reading lists

Coverage sources, named in several lists here: the rules of the module spec tree and the gaps their own text accepts,
the `Planned` bucket of `TODO.md`, the plans in `plans/queue/` that have not landed, `BUGS.md`,
`review_feedback_queue/INDEX.md` and the queue files it lists, and `TRIAGE_OUTCOMES.md` (not
`TRIAGE_OUTCOMES_ARCHIVE.md`). These are searched for the finding at hand, with the matching sections read in full; they
are not read end to end. For the spec tree, run `scripts/spec-for` on the paths the finding names (and `--part <part>`
for the product promise it concerns), read the summaries it lists, and read the detail sections of the rules that bear
on the finding.

### Recording a finding ("record review feedback", "add this to the review queue", "queue this finding")

This also covers rejecting or dropping a finding, recording findings from any review (agent or human, of a change under
review or of committed code), and extending an existing queue item. Before writing, extending or dropping any finding,
read these in full:

- `review_feedback_queue/AGENTS.md`
- `review_feedback_queue/.agents/recording.md`
- `review_feedback_queue/INDEX.md`
- `review_feedback_queue/FILTER.md`
- the coverage sources, for each finding

A trailing review splits this reading: its coverage agent reads `INDEX.md`, `FILTER.md` and the coverage sources, and
the coordinating session works from that agent's answers (`review_feedback_queue/.agents/trailing-review.md`, "Coverage
check").

Fence: a finding that could be in the `highest` bucket is never dropped without an independent fresh-context agent
agreeing; `INDEX.md` changes in the same change as the feedback files.

### Commissioning an agent review that feeds the queue

Any agent review whose findings are meant for this queue, whatever its scope or size, including a review swarm whose
results will be recorded here. A trailing code review has its own reading list below, which replaces this one; this
section's fence applies to it too. Before writing the first reviewer's prompt or launching any reviewer, read these in
full:

- `review_feedback_queue/AGENTS.md`
- `review_feedback_queue/.agents/recording.md`
- `review_feedback_queue/INDEX.md`
- `review_feedback_queue/FILTER.md`
- `AGENTS.md`, "Agent scratch space" (root, already in context for agents started at the checkout root)

Phase files: on collecting the replies, the recording role's reading list in `review_feedback_queue/AGENTS.md`, "Flows
and reading lists" (the same files plus the coverage sources).

Fence: each reviewer gets the instructions in `review_feedback_queue/.agents/recording.md`, "Running an agent review
that feeds this queue", and the reviewer delegate prompt's reading list in `review_feedback_queue/AGENTS.md`, "Flows and
reading lists"; every proposed drop of a finding that could be in the `highest` bucket goes to the independent drop
check (`review_feedback_queue/.agents/recording.md`, "Independent drop check").

### Reviewer delegate prompt (the instructions each reviewer is given)

The commissioner's prompt to each reviewer carries the list in `review_feedback_queue/.agents/recording.md`, "Running an
agent review that feeds this queue", and tells the reviewer to read these in full before reading any code under review:

- `AGENTS.md`, in full, when the reviewer was not started at the checkout root (a delegate outside a checkout starts
  with nothing)
- `review_feedback_queue/AGENTS.md`, "Priority buckets" (for the suggested bucket)
- `review_feedback_queue/.agents/recording.md`, "What goes in a feedback file" (the template's fields)
- what `scripts/spec-for` lists as must-read for its assigned scope (the commissioner's prompt gives the command), and
  the detail sections of the rules that govern the behavior under review

The reviewer does not read `review_feedback_queue/INDEX.md` or the queue files, `review_feedback_queue/FILTER.md`,
`BUGS.md`, the `Planned` bucket of `TODO.md`, the plans in `plans/queue/` or `TRIAGE_OUTCOMES.md`; the commissioner
matches findings against them when recording.

Fence: the reviewer creates, modifies or deletes nothing in the checkout, returns findings in its final reply, and
spawns no nested helper agents.

### Trailing code review

Triggers: "perform trailing code review", or similar wording around "trailing code review". The reading is split by
phase, because the session coordinating the review carries whatever it reads through every later turn. Before fetching
`origin/main` to pin the review tip, read these in full:

- `review_feedback_queue/AGENTS.md`
- `review_feedback_queue/.agents/trailing-review.md`
- the `persistent-review` skill

Phase files:

- on judging the first ended reviewer turn, `review_feedback_queue/.agents/recording.md`;
- on preparing the review-result change, `review_feedback_queue/TRAILING_REVIEW.md`, the `jjstack` skill and
  `AGENTS.md`, "Conventional Commits" (root, already in context for agents started at the checkout root).

The coordinating session does not read `INDEX.md`, `FILTER.md` or the coverage sources itself. The coverage agent below
does.

Scope: landed product code, product tests, executable maintainer tooling and their behavior-bearing configuration, plus
the module spec tree's spec files and manifests. Repository workflow metadata, including plans and this queue, is
excluded as a review target. Apply `review_feedback_queue/.agents/trailing-review.md`, "Review scope", before assigning
groups; excluded material may still be necessary context or recording coverage.

Fence: the review runs unattended and stops only on a hard blocker; an uncertain bucket gets the higher one
(`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"); use `persistent-review` for the primary
review of the pinned range, and not for the independent drop check; the request authorizes recording findings and
updating the checkpoint only, not triage, fixes or execution; the checkpoint advances only after every commit is
inventoried, every in-scope change meets the skill's completion requirements and every finding is handled; the
review-result PR stays a draft and is never merged automatically. Trailing-review result and merge reports end with a
loud Markdown banner only when the review is incomplete or checkpoint handling is exceptional; an ordinary draft PR
awaiting merge needs no banner. Follow `review_feedback_queue/.agents/trailing-review.md`, "Closing status banner".

### Coverage agent of a trailing review (the instructions it is given)

The coordinating session's prompt carries what `review_feedback_queue/.agents/trailing-review.md`, "Coverage check",
says to give it, and tells the agent to read these in full before judging any finding:

- `AGENTS.md`, in full, when the agent was not started at the checkout root
- `review_feedback_queue/AGENTS.md`, "Priority buckets"
- `review_feedback_queue/.agents/recording.md`, "Before recording a finding"
- `review_feedback_queue/INDEX.md`
- `review_feedback_queue/FILTER.md`
- the coverage sources, for each finding

Fence: the agent only proposes; it creates, modifies or deletes nothing in the checkout, and it never serves as the
independent drop check for a finding it judged.

### Triage ("triage review feedback")

Before preparing the first item, read these in full:

- `review_feedback_queue/AGENTS.md`
- `review_feedback_queue/.agents/triage.md`
- `review_feedback_queue/INDEX.md`
- `TRIAGE_OUTCOMES.md`, if it exists
- the `Planned` bucket of `TODO.md`
- `review_feedback_queue/FILTER.md`
- `BUGS.md`
- the `interactive-artifact` skill
- `AGENTS.md`, "Talking to the user" (root, already in context for agents started at the checkout root)
- for each item: its feedback file, the code paths it names, and the rules that govern them (what `scripts/spec-for`
  lists as must-read for those paths, and the detail sections of the rules that bear on the item)

Phase files:

- on deciding that an item needs a focused reproduction or check, read `.agents/validation.md`,
  `.agents/test-evidence.md` and `.agents/narrow-tests.md` before running it;
- before grouping items into questions, read `product-council/AGENTS.md`, `product-council/PRINCIPLES.md` and
  `product-council/.agents/convening.md`, unless the maintainer asked for no council;
- before recording the maintainer's feedback on the council, read `product-council/.agents/reviewing.md`.

Triage is a persistent mode and can run across many turns, so keep a working log in the records, at
`farhelm/flows/triage/<checkout>/log.md` in the checkout's attended clone, where `<checkout>` is the checkout
directory's name. Before creating or writing it, read `.agents/agent-records.md`, "Attended flows' logs", which says how
to set up the clone, when to push, and what to do when either fails. It records the active mode (triage, or execution
once a command that names it has started it), this reading list, the step in progress, the questions with the items each
one covers, and the session's scratch directory. Each submission from the page goes in word for word and is pushed
before anything else is done with it. After any compaction or resume, read the log first. It is never committed to this
repository.

Fence: during triage, “fix this”, “fix code”, “update the spec”, “let’s do that”, “agreed” and “yes” are decisions to
record in `TRIAGE_OUTCOMES.md`, never permission to edit code, specifications, TODO entries or queue files; execution
needs a separate command that names it. Unless the maintainer asks otherwise, ask the fewest questions that settle every
item, each with the product council's opinion, on one `interactive-artifact` page and not in conversation
(`review_feedback_queue/.agents/triage.md`, "Starting triage"). Whatever the maintainer reads starts with what the user
does, what Farhelm does and what goes wrong, and gets to internals only after that, as far as the choice needs them
(`review_feedback_queue/.agents/triage.md`, "Product terms first"). The council only advises: neither its opinion nor
the maintainer's feedback on it decides an item.

### Executing triage outcomes ("execute triage outcomes", "execute the recorded triage outcomes", "implement the approved fixes now", "start the execution phase")

Before creating the first change, read these in full:

- `review_feedback_queue/AGENTS.md`
- `review_feedback_queue/.agents/execute-outcomes.md`
- `TRIAGE_OUTCOMES.md`
- `review_feedback_queue/INDEX.md`
- the `jjstack` skill
- `AGENTS.md`, "Tests and validation", "Changelog fragments" and "Conventional Commits" (root, already in context for
  agents started at the checkout root)
- `releasing/.agents/changelog-fragments.md` and `releasing/EDITORIAL_GUIDANCE.md`
- `.agents/validation.md`
- `.agents/test-evidence.md`
- for each outcome: its feedback file and the rules it concerns, found with `scripts/spec-for` as for triage
- `.agents/spec-compliance-review.md`, when an outcome is `fix spec` or `fix spec+code`

Phase files: on changing tests or their fixtures, read `.agents/test-authoring.md`; on a failing test, read
`.agents/narrow-tests.md`.

When execution starts in a session that kept a triage working log, record the change of mode and this reading list
there.

Fence: one draft PR per outcome in one linear stack; this flow never marks PRs ready, enables auto-merge, or merges;
outcomes marked `` planned in `plans/queue/<slug>.md` `` are executed only by running that plan; undecided items are not
triaged here.

### Scheduling outcomes through the planning system ("use the planning system to schedule these")

When the user explicitly asks for the planning system to schedule triage outcomes, read `plans/AGENTS.md` in full before
writing any plan. Fence: only outcomes whose Execution is `pending` can be scheduled.
