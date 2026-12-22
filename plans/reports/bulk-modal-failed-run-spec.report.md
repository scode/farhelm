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

### Landing

#### What else landed

This plan landed in the same round as the Trash focus fix (`trash-delete-focus-guard`, #5950), directly below it. Since
it branched, main had gained one other fix, for typing right after a voice prompt is sent (`terminal-voice-drain-guard`,
#5948). Neither touches the bulk questions or their rules.

The rebase had one conflict, in the archive of triage decisions. Every plan's entry was kept.

#### The landing's reviews

The spec review ran again on the rebased change and was clean. It confirmed that all three questions behave as the rules
now say, that your triage answer and the plan cover the change, and that nothing else landing in this round affects it.
The landing made no fixes to this plan.

The executor's report still stands.

#### Checks

Checks run now, on Linux, on the round's two plans together (commit abf6cd12). The landing's fix to the Trash dialog
came after them, and what was run again for it (commit 253f08ee) is listed below.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves at the same time
  on two boat sandboxes: 4866 passed in all (runs a0bd9de5-5db4-4c7d-a18d-d0f7eab682fa and
  8548458b-eb64-459c-a4a4-5305cdaf336c). The 4 other tests in the suite are ignored by design.
- `python3 scripts/check-gui-goldens.py` for every Trash scene: all still match their pictures (run
  ba82f79b-cac2-4ac1-85ca-63a028156ce1).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a third boat sandbox.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Run again after the landing's fix:

- The Trash tests, the new one included, with the same `cargo nextest` command and the filter `test(trash)`, on a boat
  sandbox: 68 passed (run d7e3e56c-3501-4c13-8539-183971db9193). With the fix taken out, the new test fails, as it
  should (run 1e911b1f-b21d-4734-842e-5e8ab39fa463).
- The workspace clippy command, formatting, the check for fixed sleeps in tests and `scripts/spec-for check`: passed.
- The Trash pictures, one of which shows the dialog after a host with an open question is removed: all still match (run
  161669d4-991a-4089-b5a0-3dbf7c33b2c1).
- Not run again: the rest of the suite, because the fix is one line that only matters when a Trash question disappears
  by itself.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The helm, supervisor and end-to-end tests, because the round's only code change is in the desktop app's Trash dialog.
- A macOS run, because the landing's checks run on Linux only. The Trash tests switch on the macOS click behavior
  directly.
- On-demand CI. Landing does not require it.
