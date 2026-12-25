### What this was about

Farhelm has a set of checks that run the agents installed on your machine and see whether Farhelm still works with them.
You start them on request, and each case ends in PASSED, COULD NOT RUN or FAILED. Earlier code reviews found twelve weak
spots in them: a check could type into a question the agent was asking you, reach your own Codex folder, excuse a real
failure, or pass without having proved what it said. A thirteenth finding was about a rule in the specification that
named a test proving nothing.

In triage you chose to fix what gives a wrong result, touches your own settings or gets stuck, and to fix the tests with
an obvious repair that guard real behavior. You also decided that this plan would not run the checks against your
installed agents, and that you would ask for such a run later.

Nothing changes in the app, so there is no release note.

### Things you should know

- **No changed check has been run against a real agent yet.** Ordinary tests cover the parts that can be tested without
  one. Your next live run is the first to show that the rest works, above all these:
  - Claude's question about running without permission checks is recognized the way it appears on screen. If Claude
    draws its opening banner before the question, a check could take Claude for ready, look for the question just before
    it appears, and then type into it. That is the problem this plan set out to fix, so for Claude the fix is unproven
    until a live run.
  - Codex starts in its private folder, and trusts a folder, under the new launches.
  - The model menus of Codex and Claude open on a single Enter.
  - Every agent comes to rest within the three minutes a check now waits for it.

  If one of the last three turns out wrong, the check reports FAILED without a fault in Farhelm.
- **What the checks do differently:**
  - While Codex asks about a retiring model, or Claude asks whether to accept running without permission checks, a check
    that sees the question types nothing. It reports COULD NOT RUN and names the question. If the agent had already
    completed a turn in that case, it reports FAILED.
  - The two Codex checks that use a private folder keep using it even when your shell startup files set another one.
  - A refusal for a missing login or used-up usage counts as FAILED once the same case has completed a turn.
  - Four checks wait for the agent to finish its turn before they press Stop.
  - The permission check says "confirmed" only for a YOLO mode that the agent's own screen shows. Where Farhelm can read
    an agent's mode from its screen, a launch whose screen shows the wrong one fails. For a Guarded launch the check
    reports only "not YOLO", because that is all the screen proves. A mode Farhelm can't read from the screen is
    reported as not confirmed and passes if the agent accepted the launch. For Goose, whose screen is not known to show
    its mode, the check also reads the chosen mode from the running process and fails if it is missing.
  - The Antigravity (Farhelm) check requires the mode menu Farhelm reads, not the outdated list it ignores, and says
    which step hung.
  - The basic Grok check fails when Farhelm would refuse to restart a session with the installed Grok Build.
- **A new agent mode can no longer be left out of the permission check unnoticed.** An ordinary test fails when Farhelm
  offers a mode that no live check launches. An agent's default mode is exempt.
- **A live run can take longer.** The waits before Stop can add up to nine minutes to a case. The time limits grew with
  them. The longest, for the check in which Pi and OMP move between conversations, went from 52 to 62 minutes. A normal
  wait ends as soon as the agent is at rest.
- **Three additions to the plan.** The plan named two places that excused a refusal after a completed turn. Four more
  checks did the same, in the cases that start a second session (reasoning effort, instructions, permission modes and
  Goose's named conversations), so I fixed them too. The checks also look for a question from Codex or Claude right
  before every typed prompt, not only while the agent starts, because it can appear late. And the main Restart check,
  which already waited for the agent to finish, now also waits until the agent's "esc to interrupt" hint is gone, as the
  new waits do: Muse can look idle to Farhelm while it still shows that hint.
- **One rule in the specification changed, as you approved.** The rule for OMP's approval modes no longer names the test
  that proved nothing. Its text is the same, and two real tests still back it. Separately, the end-to-end tests now
  declare that they depend on the rules for Antigravity (Farhelm), so that whoever changes how Farhelm reads its modes
  is pointed to the live check.

### Open questions and possible follow-ups

- **One Goose check still deletes a session right after its reply.** The check that Goose finds a named conversation
  again deletes the session and later reopens the conversation. If Goose were still ending its turn at that moment, the
  check could fail without a fault in Farhelm. I left it because the finding you settled was about Stop, not Delete, and
  two more waits would raise that check's time limit again, from 30 to about 37 minutes. It matters only if that check
  starts failing now and then.

### The PRs

Together they settle all thirteen findings. The live run you ask for later still has to prove the parts named above.

- [#6489](https://github.com/scode/farhelm/pull/6489/changes): no typing into a question that Codex or Claude asks you.
- [#6490](https://github.com/scode/farhelm/pull/6490/changes): Codex's private folder, its trust check, and opening the
  model menus.
- [#6491](https://github.com/scode/farhelm/pull/6491/changes): a refusal after a completed turn is a failure.
- [#6492](https://github.com/scode/farhelm/pull/6492/changes): wait for the end of the turn before Stop, with longer
  time limits.
- [#6493](https://github.com/scode/farhelm/pull/6493/changes): what the permission check may call confirmed, and the
  test for unlisted modes.
- [#6494](https://github.com/scode/farhelm/pull/6494/changes): Antigravity (Farhelm)'s mode menu and its time limit.
- [#6495](https://github.com/scode/farhelm/pull/6495/changes): Farhelm's own Grok version check in the live check.
- [#6496](https://github.com/scode/farhelm/pull/6496/changes): OMP's unused test helper and the rule that named it.

### Checks

Run now, on Linux:

- `cargo nextest run --locked -p farhelm --test e2e`, limited to the ordinary tests of the live checks and the launch
  tests with stand-in agents: 153 passed. Run `08ca9b66-70ef-46c1-8b68-35bd8b3c3054`. Only a comment, the dependency
  declaration above and links in the triage records changed afterwards.
- `cargo nextest run --locked -p farhelm -p farhelm-helm --test e2e --lib`, limited to the tests above and the helm's
  tests of OMP launches, on a slightly earlier version: 226 passed. Run `e28961c9-f67c-4017-b991-dce2c6f48cb3`. Nothing
  in the helm changed afterwards.
- 19 deliberate mistakes in the changed code, one switched on at a time, on that earlier version: each made the test
  meant for it fail. The functions they were put into have not changed since. None is in a commit. Each was a recorded
  run of its own; the results are in the plan's working log (`plan/tests-real-agents`).
- `python3 -B scripts/test-run-harness-drift.py` (the tests of the script that starts the live checks): 35 passed. Run
  `bedcb814-c3f1-40b7-b142-5141fd168241`.
- `cargo clippy --tests -- -D warnings` for the three crates touched, on the finished stack; the lower PRs also compile
  and lint by themselves. `cargo fmt --check`, the check for unexplained waits in tests
  (`scripts/check-test-sleeps.py`), the rule-tree check (`scripts/spec-for check`) and the instruction-file check
  (`scripts/check-agents-md.py`): clean.

Reused: nothing from before this plan.

Skipped:

- The live checks themselves, as you decided.
- The other end-to-end, app and installer suites. No shipped code changed. The one addition outside the tests, a way for
  a test to ask Farhelm's own Grok version check, is compiled only into test builds.
- macOS: the live checks and the end-to-end tests changed here run only on Linux. In the helm, only a comment changed.
- The review of user-facing text, because none in the app changed.

### Review outcome

- **Code review, one independent reviewer per PR:** no serious finding. The reviewers found five medium and sixteen
  smaller problems, and two follow-up reviews of my fixes found five more small ones. All are fixed in the PR they
  belong to, except the Goose check described above.
- **Review against the written rules:** the whole stack was reviewed. The one thing to fix was the missing dependency
  declaration described above. A second review of that change was clean. The only rule edited is the one you approved.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521); `tools-spec-lookup` (#6429 to #6431); `tests-end-to-end` (#6461 to #6467);
  `tests-supervisor-sessions` (#6468 to #6476); `tests-agent-requests` (#6483 to #6488); `voice-stops-and-sends` (#6477
  to #6482); `keyboards-type-their-letters` (#6497 to #6501); `terminal-scrolls-and-draws` (#6512 to #6520).
- After it: `tests-installer-and-app` (#6502 to #6506); `tests-host-setup` (#6522 to #6528);
  `tests-gui-hosts-and-settings` (#6507 to #6511); `tests-launcher-and-templates` (#6529 to #6535); `tests-helm-store`
  (#6536 to #6539, #6541, #6543 and #6545).

None of the other plans changes these checks.

Main had also gained work since this plan was built, and I read it against this plan. One part comes close:
`app-starts-and-explains` changes how a host starts agents, for example with a UTF-8 language on a Mac. This plan's
checks don't depend on it. The rest doesn't conflict. Main had gained the twelve plans of the round before this one, on
what launches say, the message box, SSH sign-in, uninstalling, reconnecting, host settings, how the app starts, app
updates, the release tools and three sets of tests (#6301 to #6459, with gaps). Otherwise main gained only bookkeeping:
plans, and entries in the TODO.md list of decisions to revisit.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. They found no
broken rule, no bug, and nothing that needs a decision from you. I completed one comment about which checks wait for the
end of a turn before Stop. It left out one Goose check, the one that restarts a session with Farhelm's hooks off, which
has a wait of its own (#6492). Three more reviewers, who had not seen the first reviews, read the fixes of the whole
round. They found two mistakes, both in fixes of other plans, which I corrected. No words on screen changed at landing,
so the wording review was not repeated.

#### What changed in the report

- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's follow-up still stands: one Goose check deletes its session right after the reply and could fail without
a fault in Farhelm. The executor left it because the finding you settled was about Stop, not Delete, and because more
waiting would raise that check's time limit from 30 to about 37 minutes. It matters only if that check starts failing
now and then. The changed checks are also still unproven against real agents, as you decided. The landing's reviewers
added none.

#### Checks

Checks run now, on the fifteen plans of this round together. What lands is the content of commit 4c05e318. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe. They change
tests, comments, a note for developers about key mapping, the text of two rules and six open review findings, and
nothing that the product does.

On the test worker (Linux on arm64):

- On commit 4c05e318: the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`; 2615 passed, and 2 are
  ignored by design (run f1775559-e625-4229-a3fd-d70027a0a030). The corrected test of leftover Tensorlake machines also
  passed by itself (run 5b8bd20e-d721-4c7b-ac16-da474a0d2bc9).
  `cargo clippy --locked -p farhelm-helm -p farhelm-gui --all-targets -- -D warnings` passed.
- On commit fa623a29, which differs from 4c05e318 only in comments, open review findings and one test of the helm:
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed. So did all unit tests of the desktop app,
  `cargo nextest run --locked -p farhelm-gui --lib`; 5929 passed, and the 19 others are ignored by design (run
  8d54142b-2b49-4050-add9-f85bd370827b). The tests around most of the fixes outside the app passed as well, 69 of 69
  (run fe7de3b8-4094-4bf4-aad7-bbdaab9b0e78). That selection was meant to include the corrected test of leftover
  Tensorlake machines and missed it, which the reviewers noticed. The run above covers it.
- On commit abd4010b, before the last fixes: the app's unit tests; 5928 passed and one failed, with 19 ignored by design
  (run 15f9c514-993c-48c5-b190-efffb6f9f57c). That is the test about the two forms for the Tensorlake key, which the
  notes of `host-commands-do-not-wait` explain. I corrected the test, and it passed in the later run above.
- Also on abd4010b: the unit tests of the supervisor (the part of Farhelm on each host) and of the code they share; 3101
  passed, and 13 are ignored by design (run c9e4076b-f8b1-496a-b3e9-f9abf2a34b05).
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed. These results still count: in this code the later
  fixes change only comments and one test, which is among the 69 above.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit 6cf66b85,
  before the last fixes: of 49 steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  930e6a37-426f-478c-98d8-21c19a566307). Every step of the second passed (run 89721dee-3135-40e3-afb5-490033be0b37).

On a rented cloud machine (Linux on x86_64), before the last fixes. The end-to-end tests and "all other test programs"
ran on commit abd4010b, the first run of the helm's tests on an earlier state, and the rest on commit 6cf66b85. The
later changes to what these runs cover are only to tests, comments, documentation and the text of rules, so the results
still count:

- All end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 665 passed, and the 114
  others are ignored by design or left out by that selection (run 3a6d1425-0b54-4c78-9c19-f4fa3df2d106). One of the 665
  checked nothing, because it needs zsh and the machine had none.
- That container test, `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`, passed
  (run ac2c4a0b-6d89-4c39-80a2-6c381dededa1).
- All other test programs, among them those of the two small programs that keep agents and terminals running:
  `cargo nextest run --locked --workspace` without the end-to-end tests, the app, the desktop program and the unit tests
  of the helm, the supervisor and the shared code; 1022 passed, and the 52 others are ignored by design or left out on
  purpose, as said (run 9dd0e115-a568-4c9e-a873-576dc650aa62).
- The desktop program around the app, `cargo nextest run --locked -p farhelm-desktop`, 202 of 202 (run
  f9f9302f-2336-42a2-ac0e-4f47045efaf4), and its lints, with and without the feature that lets agents drive it.
- The tests of the outside code that Farhelm carries with changes of its own, the terminal emulator and the window
  toolkit, all passed (runs 5276e7bb-2607-428a-97b1-7e89c7a7b397, 12da6ab7-e0be-4829-8941-8e73a54a9bfc,
  44ab9b1c-b477-479f-b281-d4c85f56224b, fa96bc3b-8c0d-4d92-904f-32766f8a9d44 and f0e668ad-14f6-462a-99ef-de90eb2a3cc6).
- While I fitted the plans to main, a first run of 121 of the helm's tests had one failure (run
  7e196384-fb7f-48c0-92fd-9a652d6562ff). I had written the wrong word into a test that I adapted. It is fixed, and
  passed in the later run of the helm's tests.

On a Mac hosted by GitHub, started for this landing because several plans change code that only a Mac runs:

- On commit fa623a29, which differs from 4c05e318 only in comments, open review findings and one test of the helm: the
  tests of the app, of the desktop program around it, of the terminal's text model and of the key mapping,
  `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`; 6299
  passed, and the 19 others are ignored by design. The tests of the window toolkit's Mac part,
  `cargo test --locked -p gpui_platform_macos --lib`; 23 passed, and one is ignored because it needs someone logged in
  at the Mac. Both are in GitHub's run 51847653919.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit 2c911ec3, before the last fixes.
  Nothing differs from the plans' own new pictures (run cd2b2ffd-cffa-4c0f-a31d-d451bafd135c). The fixes don't change
  how anything is drawn.
- These passed on 4c05e318: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- The tests of the project's own tools that this round changes: the rule lookup, `python3 scripts/test-spec-for.py`, 234
  passed (run 5fb5f8a9-7ad5-444b-879b-f7ff37f0dbad); the runner of the checks with real agents,
  `python3 scripts/test-run-harness-drift.py`, 35 passed (run 2050201d-a661-4018-a8bb-c44d6ce62c49); and
  `python3 scripts/test-gui-agent.py`.
- `dprint check` (Markdown formatting) on the changed files names only files that main already had unformatted.

Skipped:

- Trying the changes by hand on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account and a Mac that can be restarted, for the plans about them. Tests imitate the first.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.
