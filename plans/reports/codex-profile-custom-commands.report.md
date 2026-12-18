### What this was about

Since v0.47.0, a custom command declared as a Codex session failed to launch when it ran Codex by its full path or
through a runner such as `npx`, and the login shell had no plain `codex` on its `PATH`. Before launching, Farhelm asked
plain `codex` where Codex's configuration folder is, so it could write the session's profile there (conversation hooks
and any custom API endpoint). With no plain `codex` to ask, the session ended in an error before the command ever ran.
That was one TODO entry, found while reviewing the v0.47.0 Codex profile work.

The second TODO entry asked you to revisit a call the landing monitor had made on your behalf on 2026-12-13: two kinds
of Codex launch silently run without that profile. One is a wrapper that runs Codex in a container or sandbox with its
own folder; the other is a custom command that sets `CODEX_HOME` inline.

On 2026-12-17 you decided to stop asking for custom commands and write their profile straight into the login shell's
`CODEX_HOME` (or `~/.codex` when it is unset). You also decided to accept and document the silent gaps, including the
new one this creates, and approved the rule changes that follow.

The plan did exactly that. A custom command declared as Codex now skips the question, and its profile goes into the
login shell's Codex folder. A folder that cannot be written there still fails the launch visibly, before the command
runs. Structured Codex launches (the ones Farhelm composes itself from the launcher's fields, with or without a wrapper
prefix) still ask their own program and still fail visibly when it does not answer. The Codex, session-creation, restart
and agent-integration rules were updated to match, and the decision is recorded in the spec history. Both TODO entries
(the launch failure and the revisit) are removed.

### Things you should know

- New accepted gap, as decided. A custom command that ends up using a different Codex folder now runs without Farhelm's
  conversation hooks and custom endpoint. That covers a `codex` wrapper script on `PATH` that moves `CODEX_HOME`, an
  inline `CODEX_HOME=`, or a runner that uses its own folder. Farhelm cannot tell at launch; the first sign may be the
  notice that the session's conversation hook has not reported. Custom commands never got Guarded's settings, effort or
  folder trust through the profile, so only hooks and the endpoint are at stake.
- A custom command whose program does not exist now ends as an ordinary exit (the shell's "command not found", exit
  code 127) instead of a Farhelm error before launch.
- The Codex docs page still says that every launch's Codex is asked, and that custom commands ask plain `codex` on
  `PATH`. Per the docs rule this plan did not edit it; a pointer note for the next docs refresh is in the docs notes
  folder.
- The spec history entry recording your decision cites ten rules: the six you approved, plus four that were reworded
  only to say the same thing from other angles. Those four add no behavior beyond the six. They say that a custom
  command with a missing program ends as an ordinary exit while an unwritable folder still fails the launch. They also
  say that a custom command's profile file goes into the login shell's Codex folder without asking, that a profile with
  no folder check takes its folder from the login shell alone, and that only structured launches carry the internal
  description of how to ask. Because the entry cites them, they now count as confirmed by your decision too.
- The new end-to-end test simulates "no plain `codex` on `PATH`" with a stand-in `codex` placed first on the login
  `PATH` that fails like a missing program. A real `codex` may be installed on the test machine and cannot be removed
  from `PATH` portably. The test first checks that the stand-in is what the shell finds, so it cannot pass vacuously.

### Open questions and possible follow-ups

- A docs refresh should update the Codex page's description of the folder check and its custom-command caveat (see the
  docs note).
- No action needed: the spec review noted two older gaps in the internal tooling that decides which rules a reviewer is
  shown. Tests that cite product rules from outside their own module raise warnings, and two internal Codex rules are
  not shown for the file that implements them. Neither affects the product or this change. I am not proposing a
  follow-up.

### PRs

- #5684: stop probing the Codex home for custom-command launches (the code, tests, spec updates, changelog fragment and
  docs note).

### Checks

Run now, on the final commit:

- `cargo nextest run` (via the recorder) for the folder-check, Codex profile and refusal unit tests: run 90f002b1, 9
  passed.
- `cargo fmt` and `releasing/check-changelog.py format` (ok).

Reused, from the spec-reviewed commit. Since then only the changelog fragment, the docs note and the wording of the
folder-check failure message changed. No test pins that message, and none of these checks reads the other two:

- `cargo nextest run` (via the recorder) for the end-to-end tests: run 2d6f68f7, 12 passed. These were the new test, the
  five structured Codex profile and folder-check tests, the hooks-disabled-by-kind test and the five Codex identity
  tests. They ran on an earlier snapshot, before the code review's fixes, which changed only the new test and rule
  wording. The new test alone then ran again on the spec-reviewed commit: run 6bb15cf2, passed.
- `cargo nextest run` (via the recorder) for the home-probe, Codex profile and launch-profile unit tests: run e57d4140,
  44 passed, on that same earlier snapshot. The later fixes did not touch those tests or the code under them.
- `cargo clippy -p farhelm-supervisor -p farhelm --tests` (clean apart from one existing warning in the helm crate),
  `scripts/check-test-sleeps.py` (0 delays without a rationale) and `scripts/spec-for check` (0 errors), on the
  spec-reviewed commit.

Skipped:

- The Codex prompt-relay end-to-end test whose assertion was updated is ignored on `main` (prompts to running sessions
  are disabled), so it was only compiled.
- The wider end-to-end and desktop suites were not run, because the change is confined to the supervisor's Codex launch
  path covered above.

### Review gate

- Code review (gpt-6.3-astra, medium) found three issues, all fixed before the spec review. The medium one: the new
  test's "no plain `codex`" premise could pass vacuously, and it now checks the stand-in is what the shell finds. Two
  low ones: one assertion was too broad, and one session-creation rule overstated when the folder error applies; both
  were tightened.
- Spec-compliance review: reviewed clean, every part of it complete, with nothing to fix. It was one review covering
  both the PR and the whole stack. Afterwards I acted on two optional notes from it: the changelog fragment no longer
  claims there is no warning at all, and the docs note describes the docs page accurately. Neither touches a spec, code
  or routing.
- User-facing text review: one wording fix applied. The message shown when a structured Codex launch's folder check
  fails now says "Check that any wrapper prefix and the `codex` program pass `app-server --listen stdio://` through to
  Codex and let it answer." The old wording spoke of "the session's agent wrapper": that assumed every launch has a
  wrapper, and the launcher calls the field "Wrapper prefix". That was a text-only change, so the spec review was not
  repeated.
