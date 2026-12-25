## What this was about

Thirteen findings in the review queue said that something a host does with your sessions could break without a test
noticing. In most cases a test claimed to check it and did not. You decided on 2026-12-24, for all such findings
together, to repair the tests with an obvious fix that guard real behavior and to drop the rest. These thirteen are
among those to repair, and all are done: existing tests were corrected, and three new ones added. Nothing in the app
changes: every behavior below already worked, and a named test now fails if it stops working.

- **Creating a session.** A retried or interrupted create leaves exactly one record of its checkout. A retry after an
  interrupted create continues from the stored session, and uses the first prompt and the extra instruction that the
  retry itself brings; the stored session holds neither. A request for a session with its own checkout is handled as
  one, not as an ordinary create. The stored form that lets a host recognize a repeated create is now also pinned for a
  create with a first prompt.
- **Restart.** A refused Restart with leaves the running agent alone: same process, same run. So does a Restart whose
  folder is gone, or whose path now leads to another folder. What the agent prints while it is being stopped is in the
  restarted terminal's history. An old session with a very long wrapper command can still be restarted.
- **How a session ended.** A program that ran and exited with code 126 or 127 shows Exited, not Error. An error left
  over from an earlier launch does not mark a later one. "Stopped by user" survives when the host records the exit while
  your Stop is still running.
- **Delete.** When the record of the agent's terminal, or of a shell tab's, cannot be read, Delete is refused and the
  session stays.
- **Uploads and downloads.** A file that is still being saved counts toward the eight uploads one connection may have. A
  cancelled download sends nothing more, even when it is granted more room.

## Things you should know

- **Each repaired test was seen to fail.** I broke the behavior it guards, watched the test fail, and restored the code.
  One break the plan named was not noticed, as the next point says.
- **The "Stopped by user" test does not notice every single fault.** Several protections keep that note, and the test
  sees only their combined result. The plan named one break: let a later exit overwrite the note. The test still passed
  with that, because the host does not write a recorded exit again, so nothing overwrote it. The test does fail for the
  way the note used to get lost: the exit is recorded without it while Stop is running, and Stop does not add it
  afterwards. An existing test checks each protection alone, and the repaired test's comment points to it.
- **That same test makes the overlap between Stop and the exit likely, not certain.** Forcing it would need a new hook
  in the app's code, which the plan rules out for this work. After its review the test looks more often, because the
  overlap lasts only tens of milliseconds.
- **The last-output test needed no new hook.** You had asked for that finding to be dropped if it did.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **One safety net for interrupted creates has no direct test.** If the stored session is missing when a create is
  retried, the host falls back to the request alone. The two repaired tests used to take that path by mistake. I left it
  untested, because the plan asked for the path real retries take: the host stores the session and the request together,
  so a missing session should not happen.
- **Agents that Farhelm integrates with directly have their own copy of the folder checks.** The new test of a missing
  or moved folder covers agents that run in a terminal only. If those checks moved behind the stop, a refused Restart
  could end such an agent's work. I left that copy out, because no finding asked for it, and I did not check whether
  another test would notice.
- **The time limit on waiting for the last output has no test.** Restart waits at most five seconds for the stopped
  agent's last output. After that it goes on, and the restarted terminal keeps only what had arrived. The new test
  covers the wait, not what happens at the limit. I left that out, because your decision asked only for the wait.

## The PRs

- [#6468](https://github.com/scode/farhelm/pull/6468/changes): one record per checkout, the long wrapper, the stored
  form of a create with a first prompt, and checkout creates handled as such.
- [#6469](https://github.com/scode/farhelm/pull/6469/changes): retries of an interrupted create.
- [#6470](https://github.com/scode/farhelm/pull/6470/changes): exit codes 126 and 127, leftover errors, and "Stopped by
  user".
- [#6471](https://github.com/scode/farhelm/pull/6471/changes): a refused Restart with.
- [#6472](https://github.com/scode/farhelm/pull/6472/changes): Restart into a missing or moved folder.
- [#6473](https://github.com/scode/farhelm/pull/6473/changes): a cancelled download.
- [#6474](https://github.com/scode/farhelm/pull/6474/changes): the upload limit during a save.
- [#6475](https://github.com/scode/farhelm/pull/6475/changes): Delete with an unreadable record.
- [#6476](https://github.com/scode/farhelm/pull/6476/changes): the last output before a Restart.

## Checks run, reused and skipped

Run on the finished code, and passed:

- The supervisor's own tests that this plan repairs or adds, and those that share a changed helper: 13 passed,
  `cargo nextest run -p farhelm-supervisor --lib` on those tests (recorder runs `42fd7e3b-86d7-44b8-8d88-cf931b561a2f`
  and `fcc4107a-61ff-465f-b441-307a9eb72613`).
- All the end-to-end tests it touches: 11 passed, `cargo nextest run -p farhelm --test e2e` on those tests (recorder run
  `271b7284-e2e3-4975-915f-02cf531655d5`). Afterwards only the wrapping of a rule's summary, a commit message and links
  in the triage archive changed.
- `cargo clippy -p farhelm-supervisor -p farhelm --all-targets -- -D warnings`, `cargo fmt --all --check`,
  `scripts/check-test-sleeps.py` and `scripts/spec-for check`: no errors.

The deliberate breaks are recorder runs too; their ids are in the plan's working log (`plan/tests-supervisor-sessions`).
The tests that changed in substance after their code review (#6470, #6471, #6472, #6474 and #6476) were broken and seen
to fail again. #6468, #6469 and #6472 got one more small change each after their last breaks (an added assertion, or how
the test's folder is written), and I did not repeat the breaks for those.

One run failed without a deliberate break (recorder run `5f02c816-9993-4121-bd63-434852335067`): the first version of
the last-output test did not compile.

Skipped:

- The rest of the test suites, the installer and provisioning: no code that ships changed.

## The review gate's outcome

- **Code review** (a fresh Opus reviewer at high effort for each PR): no finding was rated as a must-fix, and the
  smaller ones are fixed or settled. The ones that mattered:
  - The tests of a refused Restart could have missed an agent stopped a moment earlier, because the session list can lag
    behind. They now also check that the process itself is alive.
  - The upload test failed only by running out of time when its behavior was broken. It now fails at once, with a
    message that names the problem.
  - The last-output test would have passed if Restart always waited its full five seconds. It now fails, which I
    checked.
- **Spec-compliance review**, for each of the three PRs that edit a rule file and for the whole stack: reviewed, then
  corrected locally. The one finding to fix was a summary line about reading the history before a Restart (`R-E956A`).
  It left out that the agent's exit must have been recorded, which the rule's detail and the code already require. No
  rule's meaning changes, and nothing needed a decision from you. The plan's list of rule files did not name two edits:
  that line, and adding the new folder test to the tests listed for starting in the session's folder (`R-VFWW4`).
- **The review of on-screen wording was skipped,** because no wording inside the app changed.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521); `tools-spec-lookup` (#6429 to #6431); `tests-end-to-end` (#6461 to #6467).
- After it: `tests-agent-requests` (#6483 to #6488); `voice-stops-and-sends` (#6477 to #6482);
  `keyboards-type-their-letters` (#6497 to #6501); `terminal-scrolls-and-draws` (#6512 to #6520); `tests-real-agents`
  (#6489 to #6496); `tests-installer-and-app` (#6502 to #6506); `tests-host-setup` (#6522 to #6528);
  `tests-gui-hosts-and-settings` (#6507 to #6511); `tests-launcher-and-templates` (#6529 to #6535); `tests-helm-store`
  (#6536 to #6539, #6541, #6543 and #6545).

Two of the other plans meet this one:

- `host-commands-do-not-wait` changes how a host takes in the pieces of an upload, and how a stopped session is listed.
  This plan's tests of uploads and of "Stopped by user" still check the right thing.
- `tests-end-to-end` changes tests next to these. They check other things.

Main had also gained work since this plan was built, and I read it against this plan. One part comes close: with ready
checkouts, a repeated create now keeps a session that shows signs of having run (#6331). This plan's test of a repeated
create uses a session without such signs, so it still takes the path it is about. The rest doesn't conflict. Main had
gained ready checkouts (#6331 and #6332) and the twelve plans of the round before this one, on what launches say, the
message box, SSH sign-in, uninstalling, reconnecting, host settings, how the app starts, app updates, the release tools
and three sets of tests (#6301 to #6459, with gaps). Otherwise main gained only bookkeeping: plans, and entries in the
TODO.md list of decisions to revisit.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. They found no
broken rule, no bug, and nothing that needs a decision from you. I changed nothing in this plan apart from bookkeeping
where both sides had added entries. The landing made small fixes in other plans of the round. None touches this plan. No
words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report.

One limit that the report doesn't name, from the landing's reviewers: the test of a stopped agent's last output can fail
without a fault in Farhelm on a machine that stands still for about four seconds. Its failure message gives the time, so
you can tell. I left it, because the time is what the test measures.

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
