# Efforts

Use an effort when planning the whole job upfront would go stale because earlier work will reveal things that shape
later steps. A single ordinary plan can already land a stack of PRs; use that when the whole job is settled.

## Horizon and confidence

Do not restrict an effort to one TODO item or one plan at a time. The boundary is confidence, not a count:

- Don't plan further ahead than we are confident will produce an appropriate plan that stays current once earlier work
  lands. Leave genuinely uncertain later work in the brief until earlier results inform it.
- Don't force clear work into separate planning sittings either. Every separate sitting costs real human time spent
  waiting synchronously while agents draft and review plans and answer questions.

For follow-ups from landed plans in the same effort, group related work by default per `plans/AGENTS.md`, "Follow-up
TODO entries". The confidence boundary still applies. Leave uncertain later steps in the brief.

For other effort work, planning several clear TODOs as separate plans in one sitting avoids extra synchronous waits
without creating long, conflated multi-PR plans that clog execution and make review harder. Where pieces of work are
clearly separable and can land independently (or cleanly with `(after ...)`), prefer separate plans planned together
rather than squishing them into one big plan.

When capturing, planning, reassessing or reviewing an effort, suggest how much to take on in the next planning sitting
based on that confidence — whether that is several linked TODOs planned together as separate plans (independent in
parallel or ordered with `(after ...)`), or a single step when uncertainty is high — and explain what is settled versus
what still depends on seeing earlier work land.

## Capture

Keep one brief per effort at `efforts/<slug>.md`. Use a stable lowercase name with digits and hyphens allowed, starting
with a letter or digit. Start with `# <title>`, a blank line and one `Status: open` line. Write down the objective, why
it matters, constraints across increments, a tentative direction and the open questions to reassess as work lands. Keep
significant findings and decisions with links to landed work. Keep the brief useful if work stops here.

Only the maintainer starts, changes direction, pauses, resumes or finishes an effort. Use `.agents/todo.md` for
freshness and publication. When asked to queue up work for an effort, link existing TODOs that already cover it or
capture independently useful TODO(s) in the requested bucket(s) — sized to how far ahead we are confident planning. End
each with ``Effort: `efforts/<slug>.md`.`` after any nested bullets and before any `Plan:` assignment. Leave uncertain
later ideas in the brief. An effort alone creates no obligation to write a TODO. It never suppresses review feedback.
Only the actual scope of a Planned item or unlanded plan counts for that check.

By default, research and investigation plans record findings and open questions in a dedicated section of the brief in
their PR (`plans/.agents/planning.md`, "Planning: "plan to implement <TODO items>"") while plan review keeps control of
`Status:`, direction changes, `## Review of <plan-slug>` and new TODOs.

## Reassessment

Run `python3 -B scripts/todo-picker.py efforts`. The TODOs, plans and reports say where work stands. Don't copy their
state into the brief. A queued plan retains the link after its last code PR removes its TODO(s), through review and any
follow-up on that plan. An effort may have multiple linked TODOs and plans in flight at once when confidence warrants
it. Don't link an already assigned TODO without also revising its plan through the planner. A change to a brief never
revises an existing plan. The default todo planning flow (`plans/.agents/planning.md`, "Choosing what to plan: "todo
planning flow"") surfaces every unplanned effort-linked TODO grouped by effort regardless of which bucket it sits in,
and separately lists open efforts needing reassessment.

An open effort with no linked TODOs, queued plans or reports awaiting review needs reassessment. Read the brief, revisit
its open questions against what's actually on main, and recommend how much to plan ahead next (with your confidence
reasoning) or stopping. Resume a paused effort by setting `Status: open`. To set `Status: paused` or `Status: finished`,
settle any outstanding TODOs with the maintainer and end any queued plans through their normal review or abandonment
flow. During approval, record the decision before the report disappears, as described in `plans/.agents/reviewing.md`,
"Reviewing an effort". Keep the brief either way. Finishing can mean the remaining ideas aren't worth doing. Never
schedule or promote an idea automatically.

Run `python3 -B scripts/todo-picker.py check` on changes to links or briefs. Investigate a stale assignment before
reoffering the item. An unrelated, pre-existing dangling assignment awaiting its own source decision can be reported and
left alone. Recheck on the latest main before landing capture or review PRs to catch a concurrent change (such as
pausing or finishing an effort while another session links a TODO to it) that would otherwise break board discovery.
