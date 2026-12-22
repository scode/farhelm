### What this was about

When you mark several sessions and choose Stop, Delete, or Stop and suspend, Farhelm asks one question that lists them
all. The question stays live: if a listed session changes while you read, the question rewords itself, and Confirm waits
until the new wording is on screen.

A review found a case where you can't see that anything changed. Say one of the marked sessions is an Antigravity (ACP)
agent showing an error. While the question is open, someone restarts that session from the command line or another
window, and it fails again with the same error. The question looks exactly the same, but if you press Confirm a moment
later, it stops or deletes the new run rather than the one you were looking at. The consent rules read as if that could
not happen.

In triage you chose to keep these questions live and to write this down as an accepted gap. This plan does only that.
Farhelm behaves exactly as before.

### Things you should know

- The gap covers all three questions: Stop, Delete, and Stop and suspend. Your triage answer said "bulk modals". The
  plan named the three, and they are the only bulk questions that end a particular failed run.
- A click that lands in the instant before the updated question is on screen still does nothing, even when the question
  reads the same.
- The gap needs the same error text twice. If the new run fails with a different error, or is running again, the
  question shows that.
- The questions for a single session don't have this gap. They keep the run they were opened for and refuse a newer one.
- Three rules changed. The rule for bulk questions (R-G7ACS) and the session list's own rule (R-5939G) describe the gap.
  The general rule that a confirmation covers only what you were shown (R-MSEN9) names it as an exception, next to the
  similar one for Replace with, which landed on 2026-12-22 in
  [#5945](https://github.com/scode/farhelm/pull/5945/changes). Each rule's one-line summary uses the plan's text word
  for word.
- The reason given in the rules comes from your triage answer and the plan: open bulk questions reword themselves the
  same way for every change. I added no other.
- There is no changelog entry, because nothing changes for someone running Farhelm.

### Open questions and possible follow-ups

- None.

### PRs

- [#5952](https://github.com/scode/farhelm/pull/5952/changes): the three rules and their history. It also removes the
  review finding from the queue and archives its triage record.

### Checks

- Run, all passing: `scripts/spec-for check`, `scripts/check-agents-md.py`, `scripts/todo-picker.py check` and
  `releasing/check-changelog.py format`. `dprint check` passes for every file this PR edits except the triage archive,
  which has older entries that main already has unformatted. Those are frozen, so I left them.
- Reused: none.
- Skipped: every app, helm, supervisor, browser and installer test, because only rule text changed. The behavior the
  rules now describe already has tests, for bulk Delete and for Stop and suspend. Bulk Stop has none of its own, but it
  runs the same code as bulk Delete here, so I added no test to a plan that changes only rules.

### Review gate

- Code review (opus, high): no defects. One small finding, fixed: the history credited your triage answer with naming
  the three questions, when the plan did.
- Spec-compliance review: reviewed clean at the final wording. Only the archived triage record changed afterwards, to
  add the PR link.
- User-facing text review: skipped, because no text in the app changed.
