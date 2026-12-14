### What this was about

Deleting a session (or replacing one, which deletes the original) could be refused because an earlier run of the
session's agent was still alive somewhere the user could no longer see or reach: a run a Restart could not end, a launch
that never finished starting, or a terminal agent of an earlier launch. The app only ever shows the latest run, so after
the user confirmed "the agent has ended" or agreed to stop the failed run on screen, Delete refused over a run they had
never been shown, and told them to Restart first. When Restart was not available, the session could not be deleted from
the app at all.

You decided (TODO entry "Let Delete stop leftover earlier agent runs", confirmed with the wording on the planning page)
that such leftover runs are ended with the session, the way leftover background jobs already are, while every refusal
that protects the run on screen, open tabs, and hosts Farhelm cannot verify stays.

What the plan did: Delete and Replace now end a verified leftover agent run in a host the supervisor is no longer
attached to (no runtime holds it), for both direct (ACP) agents and terminal agents, instead of refusing over it. The
confirmation still guards the run the user saw: a Delete whose warning named a different failed run is refused, and open
tabs still refuse. A leftover host that does not answer usefully still refuses a guarded Delete, because nobody can tell
whether a run lives there; only a Delete confirmed to stop the agent ends it. The product rules for destructive consent
were updated with the wording you approved, and the module specs that described the old refusal were brought in line.

### Things you should know

- One departure from the plan's mechanism, with the same product result. A change merged after planning (#5548) altered
  how Delete passes along what the user agreed to, so following the plan literally would have let a Delete of a failed
  run, confirmed with every tab covered, stop an agent in a leftover host Farhelm could not read, against the approved
  rule that such hosts still refuse. That Delete therefore still refuses over an unreadable leftover host. Both reviews
  judged this correct.
- The known gap that a non-answering leftover host keeps a session undeletable from the app (until it answers again, or
  a Delete confirmed to stop the agent ends it) is kept and now stated for terminal hosts as well as direct agents; only
  the "restart first" part of it went away.
- The change also covers a run that is not "earlier" in the strict sense: if a session's current run is still alive in a
  recorded host but no runtime holds it (for example after a supervisor restart that could not reattach), the app's
  "agent has ended" Delete now ends it rather than refusing. The plan's acceptance criteria required exactly this for
  terminal agents, and the same now holds for direct agents. The user cannot see or reach such a run either way.

### Open questions and possible follow-ups

- The review-feedback item about a direct agent whose launch confirmation failed
  (`trailing-adopted-unconfirmed-direct- agent-loses-host`) argued it was not top priority because Delete refused while
  that agent still ran. That refusal is gone: in one scenario (a failed Stop followed by a supervisor restart), the row
  shows the agent as exited and an "agent has ended" Delete now ends the still-running agent. The item's priority should
  be revisited at triage.
- Pre-existing, unchanged here: a failed-run Delete whose warning covered every tab goes ahead and closes a tab whose
  host it cannot read, rather than refusing, while the approved wording says unreadable recorded hosts still refuse. The
  rule's own "a warning that covers all tabs still covers them" mostly reconciles the two; tightening the wording would
  be your call, since it is a destructive-consent rule.
- Possible test: one that pins the current-run-without-runtime case above for a direct agent, so the behavior is
  explicit rather than a by-product.

### PRs

- #5586 (https://github.com/scode/farhelm/pull/5586/changes): Delete and Replace end leftover agent runs instead of
  refusing; specs, changelog fragment and TODO entry updated.

### Checks

Run now:

- `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`: clean. `cargo check -p farhelm --tests`: compiles
  (`clippy -p farhelm` was not used as the gate because of an unrelated dead-code warning already on main).
- Recorder run 6e5ff1dc-5948-4f17-8189-05ee4e73385b, supervisor unit tests for Delete (direct agents, host terminals,
  session hosts, teardown, handlers): 288 passed.
- Recorder run 1f00903a-5f12-446d-87cf-dc58a21a12fd, end-to-end host terminal tests: 13 passed, none skipped.
- Recorder run 642295b1-f977-4c0a-9b6d-6848b58bbcbf: a deliberate mutation (removing the unreadable-host refusal on the
  failed-run path) failed the stopped-host test as expected; the code was restored.
- Recorder run c2c40589-bfeb-4c93-bade-bb1521a9dc0a, after the review fixes (a stricter "agent was reaped" assertion):
  20 earlier-run tests passed.
- `scripts/spec-for check`: no errors from the change. Test-sleep checker: clean. `releasing/check-changelog.py format`:
  ok. `scripts/check-agents-md.py`: 0 errors.

Reused: the end-to-end run above covers the final candidate; later edits touched only comments, spec text and one unit
test assertion, which run c2c40589 covered.

Skipped: the full test suites, as the change is confined to Delete's guard and the narrow runs exercise every changed
path.

### Review gate

- Code review (independent, fresh context): four findings. Two fixed (a stale module comment, and an assertion that
  could pass vacuously if the process table could not be read). One is the triage follow-up above; one is the
  pre-existing failed-run wording question above. It judged the departure correct.
- Spec-compliance review (three shards, covering the PR and the whole stack): reviewed, then corrected locally. Fixes:
  the known-gap paragraph now names terminal hosts too, wording that said the ended run "was never on screen" now says
  no runtime holds it (true also of the current-run case), and a validation inventory line describing the old refusal
  was updated. The fixes brought no further spec rules into the review's scope. Nothing needed your approval beyond the
  wording you already confirmed.
