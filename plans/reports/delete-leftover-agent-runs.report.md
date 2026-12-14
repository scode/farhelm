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

### Landing

#### What else landed, and how it met this plan

Since this plan's stack was based, main gained two plans besides bookkeeping:

- config-export-import: Settings can export the helm's configuration to a file and import one. It added configuration
  import to the destructive-consent rule's list of confirmations.
- codex-profile-launches: Codex launches carry their settings in a per-session profile file, which the supervisor
  removes on a failed launch, a superseded Restart and Delete.

This plan was the only one in the round.

The rebase conflicted in one place: the destructive-consent paragraph that lists what a confirmation does not have to
name. Main had added configuration import to it and this plan its new exception for leftover agent runs; the landing
kept both. Everything else applied unchanged; a line-by-line comparison of each file's changes before and after the
rebase found no other difference.

The cross-plan review, the monitor's and an independent one, found no interaction. Delete removes a session's Codex
profile files only after its hosts have ended, so a leftover run that Delete now ends loses its profile file on the same
path an unconditional Delete always took. The reading of recorded hosts this plan changed looks only at host records,
never at the profile records.

#### Reviews at landing

The spec-compliance review ran on the rebased stack in three shards. One came back clean; the other two each asked for
one wording fix in this work.

The first fix touches the destructive-consent wording you confirmed. That wording describes the leftover runs Delete now
ends as "earlier or half-started runs". The plan as you approved it also ends a current run that no runtime holds any
more: a session whose agent terminal is gone while its agent still runs in a recorded host, which the user can no longer
attach to. The plan's acceptance criteria asked for exactly that case to stop refusing, and the executor's report names
it under "things you should know". The landing added "or a run whose runtime was lost" to the two places that wording
appears, and a sentence to the design-history entry that records your confirmation. If you would rather Delete refuse
over such a run, that is a follow-up.

The second fix corrected a sentence about a leftover host that does not answer. It said a terminal session's Restart
leaves every other launch's record to Delete. A Restart leaves only earlier launches' records to Delete and refuses over
a later one it cannot settle, which is what the cited rules say.

The landing also corrected two smaller things: a test comment that called a later launch "earlier", and the Antigravity
release-note fragment (see below).

Because the first fix changes a destructive-consent rule's text, the whole spec-compliance review ran again, in three
fresh shards, on the fixed stack. One shard came back clean and judged the added wording covered by the behavior you
approved. The other two each found one more place that needed the same alignment:

- The direct-agent internals described the runs Delete ends as runs "in another recorded host", which does not fit a
  current run that lost its runtime. The landing reworded it to match.
- The agent CLI's delete rule said that `farhelm agent delete` without `--stop-if-running` refuses whenever the
  session's main program is running. Agent delete goes through the same supervisor Delete as the app, so it now also
  ends verified leftover runs, including a current run whose runtime was lost, instead of refusing. The landing added
  that exception to the rule, citing the destructive-consent rule. It takes your approval of "Delete and Replace" to
  cover every Delete, not only the app's. If you meant the app alone, that is a follow-up: agent delete would need its
  own refusal again.

Those two edits went through a delta review, which found one more copy of the agent CLI's old wording: the CLI's own
module rule for delete without `--stop-if-running`. The landing aligned it the same way, and a second delta review over
that edit came back clean.

So: reviewed, then corrected, with the corrections verified by a full rerun and two delta reviews.

The reviews recorded points that need nothing now:

- The executor's report says a leftover host that does not answer is ended by "a Delete confirmed to stop the agent".
  The rules say otherwise: while the row shows an ended agent or a failed run, the app's Delete refuses until that host
  answers again, and only an unconditional Delete ends it. The Antigravity release-note fragment carried the same
  sentence; the landing removed it and left a note for the release curation.
- The review-feedback item about a direct agent whose launch confirmation failed
  (`trailing-adopted-unconfirmed-direct-agent-loses-host`) gives as its reason for a lower priority that Delete refused
  while that agent still ran. That refusal is gone, as the report says; triage should look at it again.
- The plan said to drop a recheck on the failed-run Delete whose warning covered every tab. The executor kept it, so
  that Delete still refuses over a leftover host it cannot read. All three shards judged that this follows the approved
  rule that unreadable hosts still refuse.
- The agent manual and the docs page on approving agent requests say in general terms that a delete without
  `--stop-if-running` refuses anything still running. They already left out background jobs left after the main program
  exits, and the reviews judged that general wording still acceptable.

Nothing else in the executor's report was made untrue by the landing.

#### Checks

Checks run now, on the plan's rebased stack before the landing's fixes:

- On the arm64 Linux test worker: `cargo clippy --workspace --all-targets` (clean); `cargo build -p farhelm --bins`; the
  supervisor's library tests and the farhelm binary's unit tests, through `python3 scripts/record-test-run.py`
  (`cargo nextest run --lib --bins -p farhelm-supervisor -p farhelm`, 855c998c: 2217 passed, 12 ignored by design); the
  end-to-end modules over Delete, restarts, direct agents and Codex profile cleanup (`host_terminals`, which the plan
  edits, `direct_agents`, `host_restarts`, `restart_with_resume`, `structured_launches`, `session_lifecycle` and
  `tab_lifecycle_edges`; de30093d: 178 passed; one test, `the_protocol_survives_a_login_zsh`, skipped itself at runtime
  because the worker has no zsh, and the plan does not touch it); and the `terminal_tabs` end-to-end module, which holds
  Delete's consent tests over open tabs (9ca14b3c: 16 passed, none skipped at runtime).
- Locally: `python3 -B scripts/spec-for check` (0 errors); `cargo fmt --check`; `dprint check` on the changed files;
  `python3 releasing/check-changelog.py format`; `python -B scripts/check-test-sleeps.py` (0 unexplained);
  `python3 scripts/check-agents-md.py`, since the plan edits the validation inventory.

Checks run now, after the fixes: `python3 -B scripts/spec-for check` (0 errors), `dprint check` on the edited files and
`python3 releasing/check-changelog.py format`.

Reused: nothing from before this round. The fixes after the runs above changed only spec text, design-history entries, a
changelog fragment and one test's doc comment, none of which changes what any test runs.

Skipped: the full test battery, because the change is confined to the supervisor's Delete guard and the runs above cover
every crate and end-to-end area it touches; the desktop app and browser suites, since nothing they show or send changed.
