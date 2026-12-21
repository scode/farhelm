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

### Landing

#### What else landed

This plan was the only one in its round. Since its change was based, main gained only this plan's own queue bookkeeping
(its report delivery and the start of this landing), so nothing could interact with it. The rebase left the change
exactly as delivered.

#### The edits under plans/

The change edits two of the planning system's instruction files, `plans/.agents/planning.md` and
`plans/.agents/executing.md`. Plans may not normally touch `plans/`; the plan file records your one-off approval for
these two files, and the landing confirmed the change touches nothing else under `plans/`.

#### The landing's spec review

Skipped. The executor's whole-change spec review at delivery was clean, this was the only plan in the round, main gained
only plan-queue bookkeeping since the change was based, and the rebase changed nothing in the change itself. Those are
the four conditions under which the landing may skip its own review.

#### Fixes the landing made

None.

#### Checks

Checks run now, on the rebased change on the latest main (the tree that merged):

- `dprint check TODO.md efforts/AGENTS.md plans/.agents/executing.md plans/.agents/planning.md`
- `python3 scripts/check-agents-md.py` (no errors; one pre-existing warning, unrelated to this change, about a heading
  cited from the triage archive)
- `python3 -B scripts/todo-picker.py check`
- `git diff --check` on the change
- `python3 -B scripts/spec-for check` (no errors)

After the merge, the landing monitor confirmed that main matches the tested tree outside the plan queue's own files.

Reused: none. The rebase left the change byte-for-byte the same, but these checks are cheap, so the landing ran them
again.

Skipped: every runtime test, because the change touches only agent instructions and the TODO list, with no code,
generated file or executable example. On-demand CI was not run; landing does not require it.
