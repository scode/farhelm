### What this was about

This plan comes from the TODO entry "Test schema 107 migration on the combined upgraded Claude-login host record", a
follow-up you asked for after the work that stopped Farhelm storing and delivering subscription logins (#5218, #5221).

Up to v0.46.0, the helm could put your Claude subscription login on a Tensorlake host. Since #5221, which is on main but
not yet in any release, it no longer does. #5221 also added a database upgrade (schema 107) that runs when a helm from
the next release first starts. The upgrade forgets every subscription login the helm stored. It also edits what the helm
remembers about each host it delivered credentials to (its delivery record: which credentials it last put on the host,
and which one-time setup steps it already did there). For a host that last got a subscription login, the upgrade erases
that "last delivered" mark, so the next connection removes the login from the host.

A delivery record also carries a second, unrelated mark: whether Farhelm has already run its one-time cleanup of the
Claude settings that older versions wrote into Claude's user settings file. A v0.46.0-era helm runs that cleanup before
it records a Claude login delivery, so the records of hosts that got a subscription login from it hold both "settings
already cleaned up" and "subscription login delivered". The existing upgrade tests only planted records whose cleanup
mark still showed the old settings in place (holding a subscription value, from before the cleanup ran), so nothing
checked the combination these hosts hold. Had the upgrade erased the cleanup mark along with the "last delivered" mark,
the cleanup would run again on settings that by now belong to you.

This plan adds one test for that record. It plants the record as a v0.46.0-era helm leaves it, runs the upgrade by
reopening the database, and checks two things. The stored record keeps "settings already cleaned up" and loses only the
"last delivered" mark. The helm's own delivery code then reads the record back with every other host detail unchanged.
No production code changed.

### Things you should know

- The upgrade already handles this record correctly; the test confirms it and found no bug. Since the upgrade has not
  shipped yet, this covers what v0.46.0 hosts will go through when they move to the next release.
- The spec tree keeps a map of which rules each part of the code is subject to, and reviews use it to decide which rules
  to check a change against. The credential-delivery code was missing from the map's entry for the product spec on
  sessions and restarts. That spec holds rule R-AHMF8, which limits which agent configuration edits Farhelm may make on
  its own. Delivery makes some of those edits: on each host made from a recipe, it adds the first-run setting Claude
  needs to skip its introductory setup, and it runs the one-time settings cleanup. This plan's PR adds the missing map
  entry, so future reviews of the delivery code check it against R-AHMF8. No rule text changed.

### Open questions and possible follow-ups

No open questions. Possible follow-ups:

- On main, `cargo clippy -p farhelm-helm --all-targets -- -D warnings` fails on an unused function in the helm that
  saves ntfy notification settings. That code is outside this plan, so it was left alone; removing or using the function
  would make the lint pass again.
- Two optional spec touch-ups, left alone because the plan asked for no spec edits beyond what the review required. Two
  rules could list the new test among the checks that enforce them: R-Q15H7, which keeps the one-time settings cleanup
  from repeating, and R-VRQS8, which has subscription logins removed from hosts after the upgrade. And the
  credential-delivery spec's introduction, which lists the product specs its code serves, could now name the sessions
  and restarts one too. That introduction is prose, not a rule.

### PRs

- #5232 `test: cover schema 107 on a cleaned-up Claude subscription host`: the new test, the missing map entry, and the
  TODO entry removed.

### Checks

Run now:

- `cargo nextest run -p farhelm-helm --lib -E 'test(/schema_107_/)'` through the recorder, run
  a109fd40-35ef-41b5-a25f-3cf7ff6f730b: 3 passed (the new test and both existing schema 107 tests). The later changes
  were test comment wording, formatting and the map entry, plus a rebase onto a main that changed nothing in the helm
  crate (only TODO.md needed a merge), so the run still covers the PR's final state.
- `python -B scripts/check-test-sleeps.py` with its isolated interpreter: no unannotated delays.
- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p farhelm-helm --all-targets -- -D warnings`: fails only on the unused ntfy function already on main
  (see follow-ups). `cargo clippy -p farhelm-helm --all-targets -- -D warnings -A dead_code`: clean.
- `python3 -B scripts/spec-for check`: 0 errors.
- `dprint check` on `TODO.md` and the edited spec file: clean.

Skipped: the wider helm and workspace suites, since the change adds one test and a map entry and touches no production
code.

### Review gate

- Independent code review (Opus 5.5, high effort, with the test-authoring checklist): one low finding. The test's
  explanation overstated how and how often the older helm cleaned up the settings. It was checked against that helm's
  code and the rule it follows, then reworded.
- Spec-compliance review of the whole PR: the first run's only finding was the missing map entry described above. The
  run after the fix came back clean, with no rule broken and no rule edit needed. It confirmed that the entry is
  accurate, and that the test stays inside the delivery code, the only code allowed to read delivery records (R-FZTH7).
  Its two optional suggestions are under follow-ups.
