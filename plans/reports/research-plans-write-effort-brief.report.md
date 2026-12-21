### What this was about

Research findings could stay in a delivery report until someone updated the effort brief at review. Now a research or
investigation plan linked to an effort puts its findings and open questions in a dedicated section of that brief in its
PR by default. The section identifies the plan so a follow-up can update it.

### Things you should know

The goal explicitly leaves the brief alone for ordinary code plans and for investigations where you opt out. Every
linked plan still reports what it learned and recommends how far to proceed or when to stop. Plan review keeps the
status, direction, decisions, approval record and new TODOs.

The landing check will flag changes under `plans/`. The one-off exception covers only `plans/.agents/planning.md` and
`plans/.agents/executing.md`. The general restriction stays in place.

### Open questions and possible follow-ups

None pending. Review still records what was learned and can point to the detailed findings. The plan explicitly kept the
approval procedure unchanged.

### The PRs

- [#5854 Record research findings in effort briefs by default](https://github.com/scode/farhelm/pull/5854/changes)

### Checks run, reused and skipped

At 95b38fab, `dprint check` on all four files, `python3 scripts/check-agents-md.py`,
`python3 -B scripts/todo-picker.py check` and `git diff --check` passed. The instruction checker reported one warning
about an unrelated archived heading citation. No checks reused. Skipped runtime tests because only internal instructions
and the completed TODO changed.

### Review gate

Opus 5.5 high reviewed the change. I clarified what each goal must say and how to find a plan's section across
follow-ups and multi-PR stacks. The whole-stack spec review was clean at 95b38fab. No in-app wording changed, so the
user-facing text review did not apply.
