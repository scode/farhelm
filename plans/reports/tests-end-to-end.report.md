# Tests: whole-system runs

## What this was about

Farhelm has tests that start a real supervisor, real terminals and scripted agents. The test review found that several
of them would keep passing if the thing they are named after broke. For example, the tests that Stop and Delete end an
agent's child processes used children that the operating system ends by itself once the agent's terminal goes away. They
would have passed even if Farhelm had ended only the agent. Another finding was about recorded test runs, which keep
detailed evidence for a limited number of tests. Some tests used up a place even when they passed, so the evidence of a
real failure could be left out.

During triage you decided on 2026-12-24 to fix the tests with an obvious repair that guard real behavior, to fix test
helpers that give a wrong result or get stuck, and to correct every rule that no longer says what is true. This plan
covers thirteen of those findings. Nothing changes for someone using Farhelm: only tests, their documentation, the lists
of tests in five internal rules, and one removed rule about tests changed.

Each of these mistakes now makes a test fail. I made each one on purpose in a scratch copy and saw the test fail:

- The log of an upload that Farhelm aborted loses its details, or a log line contains the uploaded data.
- A request made in another session's name reaches the helm before it is refused.
- After a network relay is cancelled, its channel number is accepted again for a terminal or a file, although data of
  the old relay may still be on its way.
- What is typed into a tab also arrives at the agent.
- Delete leaves a terminal's host process running when a tab opens or closes at the same moment.
- A window that lost its session to another window still types into the terminal, answers the agent's permission request
  or changes the terminal's size.
- Stop or Delete ends the agent and leaves its child processes running.
- A login shell that fails before the agent starts is later shown as something else, or loses its explanation.
- Farhelm labels an agent's processes and a tab's processes differently. Stop spares one of the session's processes
  because it also carries a tab label from another Farhelm, one that this Farhelm was started in.
- A new tab's shell inherits the label that marks a process as the agent's.

The plan also removed a scripted fake agent that acted out a whole chain of agent requests, and the rule that described
tests using it. Nothing had run it since the browser interface was removed. The triage outcome chose this under your
decision to correct every wrong rule. The alternative was a new end-to-end test that drives the script, which is more
work. So the steps have tests of their own, but no test runs the whole chain.

## Things you should know

- **No fault in the product turned up.** Every repaired test passes on the current code.
- **The evidence problem was mostly fixed already.** Another plan (#6165) had corrected six of the seven places before
  this one started. I kept its solution instead of the one this plan proposed, and fixed the seventh, in a test that
  kills a helm that owns a network tunnel. In a full run of the supervisor's and the helm's unit tests, two passing
  tests still leave evidence behind. Neither is the fault this plan was about: one test panics on purpose, and the
  recording of the other, a test of the helm's database, was marked incomplete. I didn't look into why, because it is
  outside this plan.
- **I went a little further in the two tests that race Delete against a tab.** They always sent the tab's request first,
  and it nearly always won, so they rarely saw what happens to a request that comes too late. One round now gives Delete
  a head start. With only the change the plan described, the test that closes a tab still missed a leftover process.
- **As the plan chose, the end-to-end tests of a window that lost its session stay, but promise less.** Farhelm's own
  client stops sending by itself, so those tests pass with or without the supervisor's check. Their documentation now
  says so. New tests send the late input directly and fail if the supervisor's check is removed.
- **The window size test can miss the mistake in rare timing.** Sizes that arrive together are merged, so a wrongly
  accepted one could disappear behind the right one. It can't fail wrongly because of this. The plan accepted that
  rather than add a hook to the product.
- **Five rules name better tests now, and a sixth was removed.** What Farhelm must do is the same. The plan listed two
  of the five:
  - A window that lost its session controls neither input nor size (R-0BN45). It names the new size test, as planned,
    and I added the typing test and an entry that says which code the rule applies to.
  - A new launch removes labels inherited from an outer Farhelm (R-17VA6), as planned.
  - Reviewers pointed out three more that could name a repaired or new test, and I added those: the supervisor refuses a
    request made in another session's name (R-N9EVV), a window that lost its session can't answer the agent's permission
    request (R-HCKBW), and a tab's shell starts without the agent's labels (R-KEMQY).

  The removed rule, also listed in the plan, described tests using the removed fake agent (R-1W173).

## Open questions and possible follow-ups

No decision is needed. Three small things are left:

- **A queued plan changes one of the same lists of tests.** `tests-supervisor-stops` replaces the tests named by the
  rule about a tab's shell (R-KEMQY), and was written before I added one. Whoever executes it has to keep my addition,
  or the rule loses that test again. I left the plan as it is because code changes may not edit plans.
- **Another plan still lists the removed rule.** `tests-restart-and-launch`, which was finished and waiting to land when
  I wrote this, names R-1W173 among the rules it must keep. If this plan lands first, that rule no longer exists. The
  other two rules on the same line still apply, so nothing is lost. I left it for the same reason.
- **Two rules may not be shown to someone who changes the code they cover.** They say that reconnecting replays the
  terminal (R-RSRBF) and that at least 10,000 lines of scrollback are kept (R-KXZG3). The supervisor's code that sends a
  window its screen and history doesn't declare them, so a later change there might not be checked against them. Two
  reviewers noticed this, and neither traced it fully. It is older than this plan and outside it, so I left it. The
  queued plan `rules-reach-their-code` doesn't mention these two rules, and the gap isn't recorded anywhere else.

## The PRs

All are of type `test`, so none has a changelog entry.

- [#6461](https://github.com/scode/farhelm/pull/6461/changes): stops one helm test from using up a place for evidence.
- [#6462](https://github.com/scode/farhelm/pull/6462/changes): the tests for uploads, requests in another session's
  name, relay channels, typing in a tab, and Delete racing a tab.
- [#6463](https://github.com/scode/farhelm/pull/6463/changes): typing and answers from a window that lost its session.
- [#6464](https://github.com/scode/farhelm/pull/6464/changes): window size changes from such a window.
- [#6465](https://github.com/scode/farhelm/pull/6465/changes): child processes, the failed login shell, and the label in
  a new tab's shell.
- [#6466](https://github.com/scode/farhelm/pull/6466/changes): a process that carries both its agent's label and a
  foreign tab's label.
- [#6467](https://github.com/scode/farhelm/pull/6467/changes): removes the unused fake agent and its rule.

## Checks

Run on a rented Linux machine, all on the finished code except where noted:

- The changed tests, all tests around opening and closing tabs, and the tests of the fake agents: 83 of 83 passed
  (`cargo nextest run --locked -p farhelm -p farhelm-supervisor -p farhelm-helm -p farhelm-fixtures` with a filter for
  those tests, run `c06c2db9-7c1c-4202-a6e1-98a5df4cb0af`). After that run only rule texts, comments, links and PR texts
  changed.
- The supervisor's and the helm's complete unit tests: 4,959 of 4,959 passed, and 14 more were skipped
  (`cargo nextest run --locked --no-fail-fast -p farhelm-supervisor -p farhelm-helm --lib`, run
  `3b818c3a-8e60-4621-af05-9b91c748dd08`). This run also counted the tests that leave evidence behind. It ran before the
  last review corrections, which changed only test code, comments and rule texts.
- The deliberate mistakes above, in five groups, each with the tests that should notice. I didn't keep the ids of these
  runs. Two of the groups ran before the last review corrections, which changed how those tests prepare, not what they
  require. Two tests did not fail at first. One was the closing-tab race described above. In the other case my mistake
  had no effect, because the product guards the stored error twice; with both guards removed, the test fails.
- Lints for the four changed packages, and a type check of each PR on its own.
- Locally: formatting, the check for unexplained waits in tests, and the checks for rule files, agent instructions and
  changelog entries.

Reused: nothing.

Skipped: the complete end-to-end suite, because no product code changed and every changed test and shared helper was
run; the desktop app, website and installer tests, because nothing they cover changed.

## Review outcome

Each PR was reviewed by a fresh reviewer for correctness, design and test quality. They found no error in what the tests
check. Their findings were corrected: an unused field that would have failed the lints in the third PR, two races that
didn't first show that they could see the processes they look for, and several comments that claimed too much.

The review against Farhelm's written rules ran on the three PRs whose rule changes were planned (#6464, #6465 and
#6467), and then on the whole stack. The whole-stack review found nothing violated and asked for two comments to be
corrected. After those corrections and the added test names, a second review of just the changes came back clean.
Nothing needed your decision.

The review of user-facing texts was skipped, because no text in the app changed.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521); `tools-spec-lookup` (#6429 to #6431).
- After it: `tests-supervisor-sessions` (#6468 to #6476); `tests-agent-requests` (#6483 to #6488);
  `voice-stops-and-sends` (#6477 to #6482); `keyboards-type-their-letters` (#6497 to #6501);
  `terminal-scrolls-and-draws` (#6512 to #6520); `tests-real-agents` (#6489 to #6496); `tests-installer-and-app` (#6502
  to #6506); `tests-host-setup` (#6522 to #6528); `tests-gui-hosts-and-settings` (#6507 to #6511);
  `tests-launcher-and-templates` (#6529 to #6535); `tests-helm-store` (#6536 to #6539, #6541, #6543 and #6545).

Two of the other plans meet this one:

- `host-commands-do-not-wait` changes how a host takes in the pieces of an upload. This plan's upload tests expect what
  it does now.
- `tests-supervisor-sessions` changes tests next to these. They check other things.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts. Main had
gained agents started through wrappers (#6364 to #6367), session status and alerts (#6372 to #6375 and #6377 to #6383),
ready checkouts (#6326 to #6332) and the twelve plans of the round before this one, on what launches say, the message
box, SSH sign-in, uninstalling, reconnecting, host settings, how the app starts, app updates, the release tools and
three sets of tests (#6301 to #6459, with gaps). Otherwise main gained only bookkeeping: plans, and entries in the
TODO.md list of decisions to revisit.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. They found no
broken rule, no bug, and nothing that needs a decision from you. I changed nothing in this plan apart from bookkeeping
where both sides had added entries. The landing made small fixes in other plans of the round. None touches this plan. No
words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- "Another plan still lists the removed rule" is settled. `tests-restart-and-launch` landed in the round before this
  one.
- "Two rules may not be shown to someone who changes the code they cover" now holds for one of them. Main has since tied
  the rule that reconnecting replays the terminal (R-RSRBF) to the code that does it (#6408). The rule about 10,000
  lines of scrollback (R-KXZG3) is still not tied to it.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

Two of the executor's follow-ups still stand:

- Whoever executes `tests-supervisor-stops` has to keep the test that this plan added to the rule about a tab's shell
  (R-KEMQY). The executor left it because code changes may not edit plans. I didn't change that plan either, because a
  landing may not edit plans.
- Someone who changes the code that sends a window its history may not be shown the rule about 10,000 lines of
  scrollback (R-KXZG3). The executor left it because it is older than this plan and outside it. I left it for the same
  reason.

The landing's reviewers added none.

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
