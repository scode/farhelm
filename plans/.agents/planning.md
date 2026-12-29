# Planning

How plans are written and put on the queue: the todo planning flow, plan to implement TODO items with its mandatory
spec-compliance review, and scheduling triage outcomes through the planning system. The planner reads it before the
clean-main starting check of any of these flows (`plans/AGENTS.md`, "Flows and reading lists").

> NOTE: In an unattended run (plan executor, landing monitor, delegate), an instruction here to ask, confirm with, or
> propose to the maintainer follows `AGENTS.md`, "Unattended runs".

## Choosing what to plan: "todo planning flow"

"Todo planning flow" lets the maintainer choose entries to plan on a page made with the `interactive-artifact` skill.
Load and follow that skill by name. By default it covers four buckets — Plan decisions to revisit (the calls made while
plans ran or landed), Immediate, Plan follow-ups and Near term — plus any unplanned TODO entries linked to an effort,
regardless of which bucket they live in (and, separately, open efforts that need reassessment). A request that names a
bucket ("todo planning flow for maybe later") covers that bucket alone. Each selectable entry appears as a short label
and a one-to-two sentence summary.

- Apply the clean-main boundary, then work from the latest `main@origin`, so the page shows TODO.md as it is now.
- Read `efforts/AGENTS.md` and run `python3 -B scripts/todo-picker.py efforts`. Its JSON output gives every effort's
  `state`, `unplanned_todos` (each with `bucket` and `key`), queued `plans`, `review_plans`, and `stale_todos`. Read
  each included effort's brief (`efforts/<slug>.md`) for its objective, why this work is next, or its reassessment
  questions. Surface stale references (including efforts in `check source`) separately and leave the affected work out
  of selection. If effort discovery fails, report it and use the skeletons for the covered buckets' ordinary work only.
  Leave malformed buckets out. Compare diagnostics before and after planning so a pre-existing issue in unrelated work
  doesn't prevent planning or hide a new problem.
- For each covered bucket (the four default buckets on the default flow, or the named bucket on a single-bucket flow),
  run `python3 -B scripts/todo-picker.py skeleton --bucket "<bucket>"` and save its output in your scratch directory
  (`AGENTS.md`, "Agent scratch space"). On the default flow, also run `skeleton --bucket "<bucket>"` for any other
  bucket appearing in any effort's `unplanned_todos` (regardless of whether the effort also has queued or in-review
  plans), and take only the listed effort-linked entries (matching their `key` in that skeleton) — do not pull unrelated
  unlinked entries from outside the four default buckets onto the page. Each skeleton lists every entry without a plan,
  in file order, and reports the skipped ones on stderr. Leave malformed buckets out and report them.
- Fill in each included entry's `label` (a few words) and `tldr` (what it is and, when the entry says so, why or the
  first step), in product terms per `AGENTS.md`, "Talking to the user". Leave the keys and their order alone.
- Recheck the covered buckets and effort links against `efforts` and the skeletons before showing the page. If TODO.md
  moved, rerun `efforts` and the skeletons and refresh the summaries. Use the skill's picker markup, with a stable id
  mapped to each entry's bucket and key (keys are unique only within a bucket), a "plan this" choice and a free-text
  field for instructions:
  - On the default page, use the sidebar below. Group all unplanned effort-linked TODO entries by effort (regardless of
    which bucket they live in), showing each effort's title, `efforts/<slug>.md` path, objective, any plans already
    queued or awaiting review, and why this work is next alongside its linked item(s), and noting each item's TODO.md
    bucket (and subsection, if any) so the maintainer sees where it lives. When an effort-linked entry also lives in one
    of the four default buckets, show it only under its effort group rather than twice on the page. Group the remaining
    ordinary unplanned entries from the four default buckets under their bucket's name, in TODO.md's order, and within a
    bucket under their TODO.md subsection headings when present, keeping entries directly under the bucket separate.
  - On the default page only, give each `reassess` effort its own panel with its reassessment questions and a free-text
    field to discuss next steps. Use separate IDs, no plan checkbox and no defaults for these. Text there starts a
    discussion only; agree and capture concrete TODO(s) before offering them for planning.
  - On a named single-bucket page ("todo planning flow for <bucket>"), omit the sidebar. Keep all unplanned entries in
    that bucket's TODO.md order (and subsection headings when present), showing the effort's title, path, objective and
    why this work is next alongside any linked entry. Do not include effort-linked entries from other buckets or the
    `reassess` panels.
  - Unless the maintainer asks otherwise, pre-check "plan this" for every unplanned entry in the Immediate bucket —
    including an effort-linked entry that lives in Immediate, even though it appears under its effort group on the
    default page. The maintainer can uncheck them before submitting.
- Write the body fragment as `page.html` in a private page directory inside your scratch directory, and follow the skill
  for serving it and waiting for submissions. Do not run the legacy picker server.
- When the maintainer submits, run "plan to implement" (`plans/.agents/planning.md`, "Planning: "plan to implement
  <TODO items>""), with its mandatory spec-compliance review, on exactly the selected entries, mapped back through the
  saved keys. A free-text instruction for an entry also selects it, as the old picker's comment box did; a question or
  request for elaboration is answered on the page before treating it as a planning request. The submission is the
  request, so do not ask for confirmation. Carry its instructions into planning and finish the picker using the skill's
  completion procedure before opening the planning questions page. The picker asks nothing about release notes; that
  question is on the planning questions page, one per plan.

### Sidebar for the default TODO picker

Put a persistent menu on the left and show one panel at a time on the right. Build the menu and panels from the same
groups, after filtering and assigning each TODO to exactly one group. Show **selected / total** on every row, including
`0/0`. The highlighted number tracks what Submit would select right now. Count a TODO once if “Plan this” is selected,
its instruction field has text, or both. The total stays fixed. Reassessment fields contribute to neither number.
Questions in instruction fields still need clarification before planning.

- **Buckets** lists the four covered buckets in file order, including empty ones. Count only ordinary entries. For an
  empty bucket, say there are no unplanned items outside efforts.
- **Efforts** lists each open effort by title. Count its eligible `unplanned_todos` across all buckets, even when
  `state` is `queued` or `review`. Show zero when only plans or a reassessment remain. Show the plans or questions in
  the panel. Neither counts as a TODO. Keep stale source warnings separate and omit this menu group if discovery failed.

Use this fragment in `page.html`, expanding the two example rows and panels to cover the groups above. Give each row its
own radio id, matching panel id and CSS counter (`picked1`, `picked2`, etc.). Include every counter in the board's
`counter-reset` and repeat the panel, visibility and badge rules for each row. Use generated ids and escape the labels.
Check just the first nonempty row initially (the first row if all counts are zero). Keep the radios outside the skill's
pickers. They only control visibility, so switching panels leaves every choice and instruction in place for one
submission. Above the menu, tell the maintainer that Submit covers all panels and how many Immediate items start
selected, including those under efforts. Explain the selected / total notation there too.

Keep the menu **after** the panels in the HTML. CSS counters see preceding items in document order, even when the grid
puts the menu on the left. Hide inactive panels with `visibility: hidden` and zero height. `display: none` would drop
their selections from the counts. The skill adds a textarea with a placeholder to each picker and sets `aria-pressed` on
its choices. Use `data-value="plan"` for every “Plan this” choice. Keep the placeholder nonempty so clearing the field
updates the count. CSS sees whitespace-only input as text, even though Submit trims it. Treat a blank instruction as
empty when reading the submission.

```html
<style>
  .todo-board { display: grid; grid-template-columns: 32% minmax(0, 1fr); gap: 1rem; align-items: start; }
  .todo-menu, .todo-board > section { max-height: 65dvh; overflow: auto; overflow-wrap: anywhere; }
  .todo-menu strong { display: block; padding: .65rem .5rem; font-size: .78rem; text-transform: uppercase; }
  .todo-menu label { display: flex; gap: .4rem; align-items: center; padding: .5rem; cursor: pointer; border-radius: .5rem; font-size: .9rem; line-height: 1.35; }
  .todo-menu input { flex-shrink: 0; accent-color: var(--accent); }
  .todo-menu label:hover { background: var(--surface-2); }
  .todo-menu label:has(:checked) { background: var(--accent-soft); font-weight: 600; }
  .todo-menu b { margin-left: auto; font-variant-numeric: tabular-nums; background: var(--surface); padding: 0 .35rem; border-radius: .4rem; }
  .todo-board h2 { margin: 0 0 .6rem; font-size: 1.25rem; }
  .todo-board [data-pick] { background: var(--surface); border: 1px solid var(--border); padding: 1rem; border-radius: .7rem; margin: .65rem .2rem .75rem 0; }
  .todo-board { counter-reset: picked1 picked2; }
  .todo-menu { grid-area: 1 / 1; }
  .todo-menu b { white-space: nowrap; }
  .todo-menu b::before { color: var(--accent); font-weight: 750; }
  .todo-board > section { grid-area: 1 / 2; visibility: hidden; height: 0; }
  .todo-board [data-pick]:has([data-value="plan"]):has([data-value="plan"][aria-pressed="true"], textarea:not(:placeholder-shown)) {
    counter-increment: var(--picked);
  }
  #panel1 { --picked: picked1; }
  .todo-board:has(#row1:checked) > #panel1 { visibility: visible; height: auto; }
  #row1 ~ b::before { content: counter(picked1); }
  #panel2 { --picked: picked2; }
  .todo-board:has(#row2:checked) > #panel2 { visibility: visible; height: auto; }
  #row2 ~ b::before { content: counter(picked2); }
  @media (max-width: 600px) {
    .todo-board { grid-template-columns: minmax(0, 1fr); }
    .todo-menu { max-height: 25dvh; }
    .todo-board > section { grid-area: 2 / 1; }
  }
</style>
<div class="todo-board">
  <section id="panel1">
    <h2>Near term</h2>
    <div data-pick="near-term-search" data-label="Search sessions">
      <strong>Search sessions</strong>
      <p>Find a session by its title.</p>
      <span data-value="plan">Plan this</span>
    </div>
  </section>
  <section id="panel2">
    <h2>Keyboard navigation</h2>
    <!-- Include the effort context here, then its TODOs or reassessment. -->
    <div data-pick="reassess-keyboard" data-label="Reassess keyboard navigation">
      Which actions still require a mouse?
    </div>
  </section>
  <div class="todo-menu" role="radiogroup" aria-label="Show TODOs">
    <strong>Buckets</strong>
    <label><input type="radio" name="view" id="row1" aria-controls="panel1" checked>Near term <b>/1</b></label>
    <strong>Efforts</strong>
    <label><input type="radio" name="view" id="row2" aria-controls="panel2">Keyboard navigation <b>/0</b></label>
  </div>
</div>
```

Before sharing, check the fragment locally without opening the one-use link. Each row opens exactly one panel. The
totals sum to the distinct eligible (bucket, key) pairs. Check the initial Immediate selections, toggling a choice,
adding and clearing text with and without a choice, and switching panels with selections in both.

## Planning: "plan to implement <TODO items>"

NOTE: Every plan gets the spec-compliance review before its up-front questions go to the maintainer, with no exception
for small, urgent or "obviously compliant" work (`plans/.agents/planning.md`, "The spec-compliance review at planning").
A plan that breaks a rule or quietly makes one false costs a paragraph to fix here and a rebuilt stack once an executor
has built it.

NOTE: Never let planning mechanics distort the technical solution. Plan size, grouping or bucketing, spec-review cost,
and avoiding queue conflicts with other plans are scheduling concerns, not design constraints — even when the maintainer
asked to batch, bucket, or scope plans a certain way. Choose the right technical design first (including protocol,
checkpoint, or cross-component changes per `AGENTS.md`, "Code rules"), never a hacky or suboptimal workaround to keep a
plan small, single-crate, or conflict-free. If the right solution crosses components or overlaps other queued work,
handle that at the scheduling layer — split the item out of a batch, order it with `(after x.md)`, or let it run
separately — instead of warping the design.

That request, or anything like it, starts the planning flow. Except for landed-plan follow-ups, each named TODO entry
gets its own plan, including when the request identifies entries in bulk ("all the items in the near term bucket"). When
some entries are very closely related, you may propose merging them into one plan, but planning each entry alone is the
default and merging needs the maintainer's agreement. A merged plan references every entry it covers, and each of those
entries references the plan.

Group landed-plan follow-ups by default per `plans/AGENTS.md`, "Follow-up TODO entries". This applies to effort work and
previously captured follow-ups too. No separate agreement to group them is needed. Show which requests each plan covers
in the planning review.

For a landed-plan review (`plans/.agents/reviewing.md`, "Handling follow-ups in this session"), the agreed follow-ups
are the selection. A new entry starts as draft text in scratch. Include it with its assignment in the planning PR so the
work enters TODO.md and the queue together. Apply the same checks and approval as for an existing entry.

Apply the clean-main boundary first, then work from the latest `main@origin`. Check the board per `plans/AGENTS.md`,
"Layout". An entry with a current `Plan:` assignment is skipped and reported, not planned again; a request to revise an
existing plan updates that plan's file in place, which is allowed only while the plan is `pending`, `held` or `blocked`.
Never reuse a slug that has ever existed under `plans/`: `queue check-slug <slug>` refuses one, because an old plan's
working log still exists as its record (`plans/.agents/outside-files.md`, "Files outside the repository") and a new plan
with that name would resume from it.

For linked TODO(s), read `efforts/AGENTS.md` and the effort brief before drafting or revising. Multiple plans for one
effort may be queued in the same planning sitting when confidence warrants it. Apply the grouping rules above within
each effort. Keep effort work separate from unrelated non-effort TODOs so the `## Effort` link stays clear. When
drafting, suggest adjusting the horizon if clearly settled work could be planned in the same sitting or if part of the
selection is still too uncertain. Give the spec reviewer the brief alongside the verbatim TODO(s). Carry the brief's
constraints, the relevant reassessment questions and the stopping point into the goal. The selected TODO(s) define the
scope; leave uncertain later work out. Add a `## Effort` section before `## Spec compliance` containing only the path
`efforts/<slug>.md` in backticks. Keep that section on revisions and keep each covered TODO's link when appending the
assignment.

For plans linked to an effort, put these instructions in the goal itself so an executor already waiting for work gets
them with the freshly fetched plan. For a research or investigation plan, tell the executor to record its findings and
open questions in a dedicated section of the linked brief in one of the plan's PRs and run
`python3 -B scripts/todo-picker.py check`. Identify the plan in that section so a follow-up can update it. For ordinary
code plans and for investigations where the maintainer opts out, explicitly tell the executor to leave the brief to plan
review.

In every linked plan's goal, tell the executor to leave `Status:`, direction, existing decisions, the
`## Review of <plan-slug>` section and any new TODOs to plan review. Have it reassess the effort in the delivery report,
explaining what it learned and recommending how much to take on next (or stopping).

For each plan, run `scode-build-goal` with the entry's text (and whatever the maintainer said about it) as the goal,
with these overrides on top of the skill's own rules:

- No-workhorse mode.
- Run the spec-compliance review on the drafted plan before asking the up-front questions (and again before the
  questions page if draft repairs require it under `.agents/spec-compliance-review.md`, "Repeating a review"), and again
  on the written goal file when the answers or any unreviewed change alter planned behavior, approved rule wording,
  steps or routing (`plans/.agents/planning.md`, "The spec-compliance review at planning").
- Ask the up-front questions using the `interactive-artifact` skill (`plans/.agents/planning.md`, "Asking the up-front
  questions on a local page"), never as a prose batch in conversation, a published snippet, or one question at a time
  through a question tool.
- When the entry changes the GUI (the web UI or the desktop app), default to mocking up the proposed change on that
  page, next to the questions it settles, rather than describing a layout in words. Settle the design on the mockup,
  then write what was agreed into the goal file in words: the executor cannot ask about it later, and the page lives
  outside the repository. Skip the mockup when the maintainer says to, or when the change has no visible design to
  decide.
- The goal file is `plans/queue/<slug>.md` in this checkout, not the parent-directory default.
- The goal file contains no absolute paths: the repository may become public, and the plan will likely be executed from
  a different checkout than the one that wrote it. Refer to the repository as "the checkout the executing session runs
  in" and to everything in it by repo-relative path. Paths outside the repository are stated as rules
  (`plans/.agents/outside-files.md`, "Files outside the repository"), and the executing session resolves them before it
  starts.
- The log is the plan's record, `plan/<slug>`, whose `log.md` the executing session finds with
  `cargo xtask records path plan/<slug>` after it claims the plan (`plans/.agents/outside-files.md`, "Files outside the
  repository"), stated in the goal file as that rule. Its existence keeps the goal self-resumeable the way the skill
  intends. The resource watchdog's status file is not part of the record: the goal file puts it at
  `farhelm-plan-<slug>-watchdog.json` in the parent directory of the executing checkout, never in the record's
  directory, whatever the skill's default of "next to the working log" would give.
- The delegation paragraph names the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", lists as exempt from
  the no-delegation demand, the spec-compliance review among them.
- The goal file has a `## Spec compliance` section, placed after the goal's own sections and before `## Release note`.
  It records the review's must-honor and must-change lists (with shards, every reviewer's lists joined into one pair,
  per `.agents/spec-compliance-review.md`, "Fan-out over shards"), with each must-change rule's ID, current text and
  planned new text (marking which changes were confirmed with the maintainer and which follow directly from the settled
  behavior), and the answers to the planning checklist of concerns. Each spec edit on the must-change list is an
  explicit step in the plan, in the PR whose code makes the old rule false. The section cites the execution-time review
  (`plans/.agents/executing.md`, "Executing one plan", step 11, once for the whole stack) and
  `.agents/spec-compliance-review.md`, "Repeating a review" — do not write a separate re-review loop policy into the
  goal file — and says that a rule change it does not list, if it needs the maintainer, is a block. Verified local text
  and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime checks.
- Stack and PRs: the stack's base is `main@origin`, or the plan's own open PRs when it resumes, never another plan's
  PRs; set up per `plans/.agents/executing.md`, "Executing one plan". Bookmarks are `plan/<slug>/<nn>-<short-name>`. PRs
  stay drafts; the executor never marks one ready and never merges. Within a run, a PR that needs correcting is
  restructured rather than corrected on top, and that applies to all of the plan's own open PRs, including ones an
  earlier run built.
- The plan never edits `plans/`: its state moves only through the script, as `plans/.agents/executing.md`, "Executing
  one plan", describes.
- Regular code and spec plans never include steps to edit user-facing docs pages under `website/src/content/docs/` or
  `scripts/docs-shots/`, even if a TODO entry casually mentions docs or spec-compliance notes a page will go stale
  (`website/AGENTS.md`, "Regular changes do not edit docs pages"); the sole docs-page exception is
  `custom-agent-contract.md` for public custom-agent CLI contract changes (plus `website/CONTRACT.md` `[[docs]]`
  mappings when product parts change). Where a change introduces a subtle gotcha or non-obvious nuance a docs refresh
  could miss from the diff and `CONTRACT/`, the plan may include an optional pointer note in `website/docs-notes.d/`
  (facts and pointers only, never draft copy).
- The goal file has a `## Release note` section holding the maintainer's answer to the plan's release note question
  (`plans/.agents/planning.md`, "Asking the up-front questions on a local page"), in exactly the form
  `releasing/.agents/changelog.md`, "Plans' release notes", gives: the entry, word for word as the maintainer settled
  it, or one of the two fixed answers, and nothing else: the release tooling reads the whole section body as the answer.
  There is exactly one such section: a revision replaces it rather than adding another. Place it after the goal's own
  sections. It is for the release that ships the work, not an instruction to the executor (`plans/.agents/executing.md`,
  "Executing one plan", step 8, says what the executor does with it). A request to revise the plan may revise this
  section too.
- A TODO plan's last code PR removes the TODO entries it covers. If the maintainer explicitly retains a remainder,
  replace its assignment with ``From plan `<slug>`.`` so the picker can offer the remainder, keeping its `Effort:` link
  if the remainder still belongs to the effort. Never pre-file new effort TODOs from the goal; decide follow-up work in
  review.
- The done criterion: every PR exists and has passed its review gate, and the latest `## Decisions` entry, if any, is
  satisfied. Delivering the report is the executor's closing step, not part of the goal.
- The unattended fallback blocks per `plans/.agents/executing.md`, "Executing one plan" (Blocking), and states the rule
  in `plans/AGENTS.md`, "Unattended means no questions", in the goal file's own words: the executor never asks the
  maintainer anything in conversation, not even an optional question or offer; a fork is decided and logged or it is a
  block; things to know and possible follow-ups go into the report.
- If the plan depends on another plan's work being on main first, the goal file says which, and so does its `INDEX.md`
  line.

Write each plan from the skill, these overrides, the files they name, and what the maintainer settled for it, never by
modelling it on the plans already in `plans/queue/`. A queued plan holds the rules as they stood when it was written,
and a planner that copies one carries a rule forward after the maintainer has dropped it: a commit message cold read
kept appearing in new plans after the standing instruction that asked for it was gone. Where the goal file needs a
convention an instruction file already states (commit message format, changelog fragments, validation), cite that file
and section instead of restating it, so the run follows the rule as it stands when the plan executes.

New plans go at the end of `INDEX.md` unless the maintainer places them elsewhere. A new line is `[pending]` unless the
maintainer asked for that plan to go on hold ("plan these but hold them", "plan X on hold", or a picker or
questions-page instruction saying so), in which case it is `[held]`: fully planned, never picked, and scheduled later
with "unhold plan X" (`plans/.agents/release-help.md`, "Holding: "hold plan X", "unhold plan X""). Say in the closing
summary which plans went on hold. Planning onto hold does not change how a plan is written. A plan held for long was
written against an older main; when what it relies on has changed, revise it in place, which a held plan allows.

NOTE: Queue order is not execution order. Several executors drain the queue at once, so any eligible plan may run at the
same time as any other, and a plan listed later can start, deliver and land before one listed earlier
(`plans/.agents/executing.md`, "Picking: "pick a plan to execute", "execute the next plan"", prefers the oldest eligible
plan, but skips it when it would conflict with unlanded work). Listing one plan below another orders nothing. The only
ordering between plans is `(after x.md)`, and that holds the dependent plan back until the monitor has landed `x.md`,
which waits on the maintainer only if `x.md` or its landing blocks. Use `(after x.md)` when separate, independently
landable plans need ordering (for example, when one plan introduces a shared type or policy that another builds on, or
does a broad rename the other would rebase across): waiting on `x.md` to land keeps each plan smaller and easier to
execute and review. Outside landed-plan follow-ups, reserve merging separate TODOs into one plan for tightly coupled
changes that do not make sense to land or review apart, and only with the maintainer's agreement. Do not split ordered
work into separate plans without `(after ...)` on the assumption that queue order runs them in sequence.

When every plan in the request is written, land them as one commit and one PR per the `jjstack` skill, on top of the
latest `main@origin`: the plan files, their `INDEX.md` lines, and the TODO.md references, all together. Validate with
`python3 -B scripts/todo-picker.py check`, `dprint check` on the changed files,
`python3 releasing/check-changelog.py plan-note` on every plan file the PR adds or revises (after `dprint fmt`, since it
reads the section as dprint left it), `queue check`, and `queue check --base main` after the final rebase. A `--base`
violation on a line or report the PR did not touch means main moved under the check (another executor claimed or
delivered): fetch, rebase, and run it again. Ask the maintainer to approve, and merge per `jjstack` once they do. If the
merge is refused because main moved, rebase, check again, and retry. A plan that only lives in a working copy does not
exist as far as an executor is concerned, because executors only read plans from main.

## The spec-compliance review at planning

NOTE: This review is mandatory for every plan, triage scheduling included, and it comes before the up-front questions.
The maintainer wants it prominent here above all: a problem caught in a plan costs a paragraph, and one caught during
execution costs a rebuilt stack. It checks the plan against the module spec tree and nothing else; the review gate the
goal file picks for its PRs still runs.

For each plan:

1. Find the rules before designing. Run `scripts/spec-for` on the paths the work will plausibly change, and
   `scripts/spec-for --part <part>` for each product part whose promises it can affect (`scripts/spec-for --map` lists
   the parts). Read the must-read lists in full and the detail sections of the rules the work touches, and design the
   plan within them.
2. Answer the planning checklist of concerns: the trigger rules in the root INTERNALS, which are the authority, and the
   path-independent concerns in `.agents/spec-compliance-review.md`, "Checks beyond the verdicts". For each "yes", name
   the contract you opened.
3. Draft the plan, then have a fresh-context sub-agent review the draft per `.agents/spec-compliance-review.md` (one per
   shard when the routing is split, each told whether it is the lead, as its "Fan-out over shards" says), with the
   planning inputs its "Inputs" section names: the TODO entry or triage outcome verbatim, the draft, and the
   maintainer's answers so far, but not your own view of compliance; the exact `scripts/spec-for` commands of step 1;
   `scripts/spec-for --map`; and `scripts/spec-for check --warnings` and `scripts/spec-for check --list-open-questions`.
   It writes its findings to a file in your scratch directory.
4. Act on every finding by its outcome tag. A "fix in this work" finding changes the draft: a violation designed out, a
   stale or missing rule's edit added as a step, a manifest fix for a rule that was not routed added as a step. A rule
   change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" (security-critical,
   fundamental product cross-cutting concern or approval-gated rule, or genuine product ambiguity where the right answer
   is not obvious from what is settled) becomes a question on the planning questions page (`plans/.agents/planning.md`,
   "Asking the up-front questions on a local page"); you never settle a security-critical or cross-cutting-principle
   change yourself. Do not ask for confirmation on routine spec edits that obviously reflect the TODO entry, settled
   answers, or reality — carry those directly on `## Spec compliance`'s must-change list instead. A finding you think is
   wrong is answered with evidence on the page or in your log, not dropped silently. Decide whether draft repairs
   require another pass before the up-front questions go out under `.agents/spec-compliance-review.md`, "Repeating a
   review" (rerun on incomplete coverage or when draft repairs change planned behavior, obligations, rule changes, steps
   or routing; do not rerun solely for wording polish).
5. Write the goal file's `## Spec compliance` section as the overrides in `plans/.agents/planning.md`, "Planning: "plan
   to implement <TODO items>"", describe.
6. When the maintainer's answers (or any unreviewed change since the last reviewed draft) changed what the plan builds
   (planned behavior, approved rule wording, a step added or dropped, or routing), run the review again on the written
   goal file, with the answers among its inputs, before the planning PR, and resolve any findings under
   `.agents/spec-compliance-review.md`, "Repeating a review". A new finding that needs the maintainer goes back on the
   page.

Say in the closing summary which plans change rules, noting which were confirmed with the maintainer and which followed
directly from the settled behavior.

## Asking the up-front questions on a local page

Every planning flow in this file asks its up-front questions using the `interactive-artifact` skill; load and follow it
by name. One page holds every open question for every plan in the request, so the maintainer can revisit and edit
answers. Apply `plans/AGENTS.md`, "Making a product decision from the question alone", to each question. A reader should
be able to choose from the example and its consequences before reading any quoted rules. Here's what it needs:

- One bordered box per plan, headed by the plan's name in product terms and its slug, with the heading kept in view
  while scrolling. A bare id prefix on each question does not tell the maintainer which plan it is about.
- Each question uses the skill's picker markup with a stable id, the recommended choice first and marked as such but not
  preselected, plus its free-text field. A question with neither a pick nor text stays open. Use the skill's Submit and
  wait mechanism to collect answers.
- Facts that are not questions (the delegation mode, where the plan files go) are stated on the page or in chat, not
  asked.
- Every rule change that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" (security-critical
  rules, fundamental product cross-cutting concerns or approval-gated rules, or genuine product ambiguity where the
  right answer is not obvious from what is settled) is a question in its plan's box: explain what the change means for
  someone using Farhelm and what real decision is on the table in plain words first, then quote the current text and
  proposed new text (with the rule's ID only as a searchable reference, never assuming the reader knows it), with a
  choice to approve it, to keep the rule (and drop or reshape the work that needed the change), and the free-text field
  for other wording. When the maintainer confirms wording on the page, the goal file records that text word for word.
  Skip questions for routine spec edits that obviously follow from the TODO entry, settled choices, or reality; list
  them in `## Spec compliance` without putting them on the page.
- Every plan's box carries a release note question, even when the plan has nothing else to ask; it is the maintainer's
  one chance to write the plan's highlight in the release notes before the release (`releasing/.agents/changelog.md`,
  "Plans' release notes", and "Highlights and the full list"). Show your proposed entry as page text, written for
  someone running Farhelm per `releasing/.agents/changelog.md`, "Format", and `releasing/EDITORIAL_GUIDANCE.md`, so the
  maintainer can comment on it or suggest edits. Below it goes a picker with three choices: use the entry as shown, "No
  release note needed", and "No release note now (ask during the release)". Say on the page that "No release note
  needed" means no highlight, and that the release agent still lists the work in the folded full list when it changed
  something for users. Mark "use the entry" recommended for work that clears the highlight bar in
  `releasing/EDITORIAL_GUIDANCE.md`, and "No release note needed" for anything else. Text in the picker's free-text
  field is the maintainer's own entry and replaces yours, unless it reads as a comment or a question, which you answer
  on the page. A suggested edit on your entry changes exactly what it suggests; apply it to the page and keep the
  question open until a pick or the maintainer's own text settles it. Write the settled answer into the goal file
  without polishing it: the maintainer's wording is reproduced exactly, here and at the release. A merged plan gets one
  question and one entry for all of its work.

Write the body fragment as `page.html` in a private directory inside your scratch directory (`AGENTS.md`, "Agent scratch
space"). Follow the skill for styling, serving, sharing the URL and any tunnel instructions, waiting for submissions,
status, replies and shutdown. Keep its chosen port and tokenized URL; do not substitute a shared address or the legacy
page server. If the skill is unavailable or its server fails, stop and report why.

After acting on a submission (research, follow-up questions), update the same page in place before waiting again: the
questions still open, any new follow-ups, and the settled answers shown read-only, so the maintainer can see what is
still needed. A comment asking a question or for elaboration is answered on the page, beside the question it was asked
on, using the skill's replies as well as any explanation beside the question. A plan whose questions are all settled
leaves the page entirely, its settled answers included; only plans with something still open stay on it. Submissions
include unchanged picks: apply only new or revised answers, and preserve settled decisions across rounds. Finish the
page using the skill's completion procedure when no questions remain.

## Planning triage outcomes: "use the planning system to schedule these"

Executing triage outcomes normally does not involve `plans/` at all: "execute triage outcomes", or turning them into a
goal with `scode-build-goal` directly, follows `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage
outcomes" and the skill as usual. This section applies only when the maintainer explicitly asks for the planning system,
for example "use the planning system to schedule these for execution".

Such a request makes one plan per outcome ("these" after a triage session means the outcomes decided in it; ask if it is
unclear which). Grouping outcomes that are extremely closely related into one plan is something to propose, and needs
the maintainer's agreement, as in the TODO flow. Each plan's goal is to execute its outcome per
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes" (one PR per outcome) and names the
outcome by its `TRIAGE_OUTCOMES.md` heading. Only outcomes whose Execution is `pending` can be scheduled; skip and
report the rest.

Plan them as in the TODO flow (`plans/.agents/planning.md`, "Planning: "plan to implement <TODO items>""), with the same
`scode-build-goal` overrides, except:

- The decisions are already recorded in `TRIAGE_OUTCOMES.md`, so the up-front questions cover only what the ledger
  leaves open for unattended execution, not the outcomes themselves, plus the release note question every plan gets and
  every rule change the spec-compliance review says needs the maintainer whose new wording the outcome's Decision does
  not already settle.
- There are no TODO entries to remove; the outcome's own PR records its execution in the ledger, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires.
- The planning PR carries the plan files, their `INDEX.md` lines, and the `` planned in `plans/queue/<slug>.md` ``
  Execution update for each scheduled outcome, in place of TODO references.
