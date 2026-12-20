# Efforts

Use an effort when the result of one step should inform whether to take another and what it should be. A single ordinary
plan can already land a stack of PRs. Use that when the whole job is settled.

## Capture

Keep one brief per effort at `efforts/<slug>.md`. Use a stable lowercase name with digits and hyphens allowed, starting
with a letter or digit. Start with `# <title>`, a blank line and one `Status: open` line. Write down the objective, why
it matters, constraints on every increment, a tentative direction and the question to reassess after the current step.
Keep significant findings and decisions with links to landed work. Keep the brief useful if work stops here.

Only the maintainer starts, changes direction, pauses, resumes or finishes an effort. Use `.agents/todo.md` for
freshness and publication. When asked for a step, link an existing TODO if it already covers the work. Otherwise capture
one independently useful TODO in the requested bucket. End it with ``Effort: `efforts/<slug>.md`.`` after any nested
bullets and before any `Plan:` assignment. Leave later ideas in the brief. An effort alone creates no obligation to
write a TODO. It never suppresses review feedback. Only the actual scope of a Planned item or unlanded plan counts for
that check.

## Reassessment

Run `python3 -B scripts/todo-picker.py efforts`. The TODO, plan and report say where work stands. Don't copy their state
into the brief. A queued plan retains the link after the code PR removes the TODO, through review and any follow-up on
that plan. Keep at most one current step per effort. Don't link an already assigned TODO without also revising its plan
through the planner. A change to a brief never revises an existing plan. The default todo planning flow
(`plans/.agents/planning.md`, "Choosing what to plan: "todo planning flow"") surfaces every unplanned effort-linked TODO
grouped by effort regardless of which bucket it sits in, and separately lists open efforts needing reassessment.

An open effort with no step needs reassessment. Read the brief, revisit the question against what's actually on main and
recommend one next step or stopping. Resume a paused effort by setting `Status: open`. To set `Status: paused` or
`Status: finished`, settle any outstanding TODO with the maintainer and end any plan through its normal review or
abandonment flow. During approval, record the decision before the report disappears, as described in
`plans/.agents/reviewing.md`, "Reviewing an effort". Keep the brief either way. Finishing can mean the remaining ideas
aren't worth doing. Never schedule or promote an idea automatically.

Run `python3 -B scripts/todo-picker.py check` on changes to links or briefs. Investigate a stale assignment before
reoffering the item. An unrelated, pre-existing dangling assignment awaiting its own source decision can be reported and
left alone. Recheck on latest main before landing to catch another session linking a second step.
