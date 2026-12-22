### What this was about

In an Antigravity (ACP) session, the agent asks for approval before it runs something, and Farhelm shows what it wants
to do beside **Allow**. When Farhelm doesn't know the details of what is being asked about, it must turn the request
down instead of showing it.

There was a case where it showed the wrong details. A session could be left running by an early v0.47.0 prerelease and
picked up by a newer version. Farhelm gives each command the agent runs an internal name. If the agent in such a session
had already used that same name for one of its own commands, a request about that command showed the details of a
different, newer one. You could then allow something you never saw. It takes an unusual coincidence, or an agent doing
it on purpose.

The same mistake let a tampered saved session go past the limit on how much detail Farhelm keeps for running commands.
That costs memory and has no other effect.

Triage recorded this as a code fix without asking you, because the rules already say what should happen (R-2G0T3,
R-AE47K). Farhelm now looks up the details for an approval by the command's own entry, not by a name two commands can
share.

### Things you should know

- The change is about 250 lines (153 added, 96 removed), and the plan said to stop and ask past about 100. The plan was
  blocked on that. The landing monitor answered for you: land it at this size, because it adds no new mechanism, the
  code itself gets shorter, and most of the added lines are the two tests triage asked for.
- No stable release left sessions in the state that shows the wrong details. Only v0.47.0 prereleases did.
- A saved session in which two commands share a name can still be picked up. Refusing it would cut you off from a
  session that is already running. In a session where that happens, a request about the older command is turned down
  until the agent reports that command's details again in full.
- In such a session, the two commands still share one expandable entry in the conversation, so their output can appear
  together there. Approval requests are no longer affected. This was left alone because the rules already accept it for
  sessions from those early prereleases (R-5B6V2), and the plan covered only approvals.
- Nothing else about approvals changes, and no rule changes its meaning. Two rules now also name the new tests.
- The changelog fragment is marked as having nothing for users, because no stable release had sessions like this. That
  matches the plan's "No release note needed".

### Open questions and possible follow-ups

- None.

### PRs

- [#5958](https://github.com/scode/farhelm/pull/5958/changes): the fix and its two tests. It also removes the review
  finding from the queue and archives its triage record.

### Checks

- Run on the final version, all passing: `scripts/spec-for check`, `scripts/check-agents-md.py`,
  `scripts/todo-picker.py check`, `releasing/check-changelog.py format` and `cargo fmt --all -- --check`.
- Reused from before the plan was blocked. Since then main gained only a desktop app terminal fix, with its rule and
  changelog text, and planning and review records. This PR's code is the same byte for byte.
  - All 305 tests of the part that runs these sessions pass (run `876a14ac-8cae-426c-a4d8-8633ee29c721`). After that
    run, only one code comment changed.
  - Both new tests fail against the old code, as they should (run `cc1cf6a1-dbba-4c13-be67-796bf2a9b4c0`).
  - `cargo clippy` with warnings as errors, and `scripts/check-test-sleeps.py`.
- Skipped: the supervisor's other tests, and every desktop app, helm, browser and installer test, because only the ACP
  driver in the supervisor changed.

### Review gate

- Code review (opus, high): no findings in the code or tests.
- Spec-compliance review: came back clean, with one optional suggestion for the wording of a comment, which was taken
  (reviewed, then corrected locally). Later changes only added the PR link and moved the PR onto current main.
- User-facing text review: skipped, because no text in the app changed.
