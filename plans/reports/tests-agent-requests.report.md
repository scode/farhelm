## What this was about

Eleven findings from the whole-codebase review, all about tests of what Farhelm does when an agent asks for something
with a `farhelm` command: list machines or templates, copy or stop a session, or start one in a new container. Nothing
changes in the app. Farhelm did the right thing in every case, but a later mistake would have passed the tests. On
2026-12-24 you answered one question for many such findings: fix the tests that have an obvious repair and guard real
behavior, and drop the rest. These eleven are among the ones to fix.

## Things you should know

- **What the tests now catch that they missed before:**
  - An agent that lists your machines is told it runs on the wrong one. The test only ever asked from the helm's own
    machine, so always marking that one looked right.
  - An agent inside a sandbox or container gets to edit one of your saved templates, which later start sessions on your
    other machines.
  - The list of templates an agent sees leaves out the quick-launch mark or the number key, or shows them on the wrong
    template.
  - An agent asks to copy a session in a sandbox or container that has a GitHub repository, and the approval card does
    not show that repository.
  - An agent on an ordinary machine starts a session in a sandbox or container that was made for another session,
    through a saved template that names it.
  - On a machine that asks before YOLO launches, a copy whose recorded choices look careful but whose command skips the
    permission checks is let through. The old example counted as YOLO by its choices alone, so its command was never
    looked at.
  - You allow an agent's Stop after the target machine has reconnected, and the old Allow still stops the session.
  - The asking agent's machine loses its connection right after you allow something, and Farhelm does it anyway.
  - You allow a launch in a new container, it succeeds, and the agent does not get the ID of the new session.
  - You allow an agent's launch of a Tensorlake sandbox with automatic creation off, and it is refused because the
    charges were not confirmed. Your Allow counts as that confirmation.
- **Two checks are gone.** Two tests claimed to show that a launch does not change the remembered choice about trusting
  folders. They looked at an old stored value that nothing reads or writes any more, so they could never fail. Trust now
  comes from switches in Settings that no launch changes, so there was nothing to check instead.
- **One small change inside the app's code, with no effect on any answer.** The commands that an agent in a sandbox or
  container may not use were a list of exceptions, and a new command that nobody added to it would have been let through
  silently. Now the code does not build until someone decides for each new command.
- **Pausing an approved action, in tests only.** To test the lost connection, a pause that a few tests of approved
  actions already used now also stops an action before Farhelm checks that the asking machine is still connected. It is
  not part of the app you run.
- **Rules.** No promise changed. Farhelm's written rules now name the new tests, one sentence about that test-only pause
  was corrected, and three modules' lists of what they use or are bound by were completed.

## Open questions and possible follow-ups

- **The copy itself is not tested with a repository.** The test checks the repository on the approval card, not in the
  launch that follows. A mistake that shows the repository on the card but starts the copy without it would still pass.
  Your triage asked for the second part only if it was easy. It is not: the stand-in for the machine would first have to
  answer a preview of the checkout, which it cannot do yet.
- **The Tensorlake test stops early.** It shows that your Allow is enough to start the launch, not that the sandbox
  comes up, because the test's Tensorlake account is offline. Creating the sandbox is Tensorlake's own code, which an
  older test covers for a launch you start yourself. Starting the session and giving its ID to the agent is shared with
  containers, and the new container test covers that. The plan left out a full Tensorlake launch by an agent because it
  would mostly repeat those two tests and need more test setup.
- **Nothing tests that an agent stops waiting after thirty minutes.** When a launch in a new sandbox or container takes
  longer than that, the agent is told that it is still being set up and carries on. The same answer is already tested
  for the other case that gives it, when you delete or replace the asking session during the launch. Only the time limit
  itself has no test. Your triage did not ask for one, so the plan left it out.
- **One rule's summary says more than the app does.** An agent on an ordinary machine may ask to change how a machine is
  shown in Farhelm, and you always get a card for it. That includes the machine the agent runs on and the one Farhelm's
  helm runs on. For those two the app refuses removal, not such a change. The summary of one internal rule (R-GPVEN)
  reads as if edits of them were refused as well. The product rule (R-H806G) names only removal, so I recommend
  correcting the summary and leaving the app as it is. It was left alone because it is older than this plan, which does
  not touch that rule, and because it says what agents may do, which is yours to confirm.

## The PRs, one line each

- #6483: which machine is marked, template edits from a sandbox, quick-launch marks, the copy's repository, and
  templates that name another session's sandbox.
- #6484: the copy whose command skips the permission checks.
- #6485: the two checks that could never fail.
- #6486: a Stop whose target reconnected.
- #6487: an approved action whose asking machine is gone.
- #6488: an agent's launch that succeeds, and the Tensorlake confirmation.

## Checks run, reused and skipped

Every test ran on Linux on a remote test machine, through the test recorder.

- `cargo nextest run` with the changed tests: 5 of 5 for the first PR (run 061abed4-47b7-453e-a797-1d0c1c523019). For
  the other five PRs, together with the tests that use the pause and the tests of failed and successful container
  launches, 40 of 40 (run 95723985-9a6c-484c-a5a3-cd1dbb6f543f).
- Every new or repaired test was tried against the mistake it should catch, and failed as it should:
  - first machine always marked, and last machine always marked (runs 25fcff71-3a2b-4b37-9875-894552074605 and
    715f10f1-9970-4fb2-88bd-c64ed55c750b); template edit let through (run 93005f3c-416a-4198-8420-780f21b14ebc);
  - quick-launch mark missing or on the other template (runs 37ea364b-bd8d-4367-8398-a3175d7e6ecb and
    865a76e2-9961-41f1-a9cd-4c9012c243de); number key missing or on the other template (runs
    ea3577a3-e2f5-4186-a197-e2d2ca4df15b and da065911-715d-460b-87f8-8b8000d2b7ea);
  - no repository on the card (run 1a6ce3aa-9879-4d8c-8c65-7eeaf7a4c5ee); another session's sandbox accepted as a
    template's machine (run 51b42360-f32d-47a6-be87-f1bf3b37b7c0);
  - command not compared with the choices (run f95574ec-216a-42c1-ab16-bbae2c573b91);
  - Stop that ignores a reconnect, broken in two places (runs e6590ea7-74b9-4cab-bdfb-993abff08a63 and
    c8805d46-41bf-4df4-90a6-8424180fd320); asking machine not checked again (run 5f699aea-6911-46d4-8991-636421f30b52);
  - session ID under the wrong machine (run 2f139d9d-fc6c-4b39-baee-5f673c2838a7); Allow not counted as the confirmation
    of charges (run 7db41f0a-8231-4b36-ad9a-e69b43e509a9).
- Clippy on the helm with all its tests, the check of delays in tests, the check of rules and their citations, and
  formatting: no findings. After the last test and Clippy runs, only one comment, one module's list of rules, and the PR
  numbers in the triage archive changed.
- Skipped: the rest of the helm's tests and the full test suite. The only change to the app's code is the list of
  refused commands, and the test of that list ran. The other changes are in tests, and those tests ran. The end-to-end
  tests, since only the description of one changed. The GUI and the website, since neither changed. The review of
  user-facing text, since no such text changed.

## The review gate's outcome

- Each PR had an independent code review. None found a fault in the app. The findings were about the tests, their
  descriptions, the lists of tests in the rule files, or which PR a change belongs in, and all were fixed.
- The review against Farhelm's written rules ran on the four PRs that edit rule files, then on all six together. Each
  time it asked for one completion of a module's list, first of what the module uses and then of the rules it is bound
  by. Both were made. A last, smaller review of the second one was clean. The review also noticed one older mismatch in
  the rules, listed under the open questions.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521); `tools-spec-lookup` (#6429 to #6431); `tests-end-to-end` (#6461 to #6467);
  `tests-supervisor-sessions` (#6468 to #6476).
- After it: `voice-stops-and-sends` (#6477 to #6482); `keyboards-type-their-letters` (#6497 to #6501);
  `terminal-scrolls-and-draws` (#6512 to #6520); `tests-real-agents` (#6489 to #6496); `tests-installer-and-app` (#6502
  to #6506); `tests-host-setup` (#6522 to #6528); `tests-gui-hosts-and-settings` (#6507 to #6511);
  `tests-launcher-and-templates` (#6529 to #6535); `tests-helm-store` (#6536 to #6539, #6541, #6543 and #6545).

`host-commands-do-not-wait` meets this plan. It changes what a Stop leaves behind in the list of sessions. The refusal
that this plan's test checks is the same.

`replaced-key-keeps-sandboxes` meets it too. It changes what an agent is told when a launch in a new sandbox or
container fails and Farhelm can't remove what the launch left behind. The answers that this plan's tests check are the
same. None of the other plans changes how agents' requests are answered.

Main had also gained work since this plan was built, and I read it against this plan. One part comes close:
`launch-answers-tell-the-truth` words anew what a launch without an answer says. This plan's tests check other answers.
The rest doesn't conflict. Main had gained the twelve plans of the round before this one, on what launches say, the
message box, SSH sign-in, uninstalling, reconnecting, host settings, how the app starts, app updates, the release tools
and three sets of tests (#6301 to #6459, with gaps). Otherwise main gained only bookkeeping: plans, and entries in the
TODO.md list of decisions to revisit.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. They found no
broken rule, no bug, and nothing new that needs a decision from you. I changed nothing in this plan apart from
bookkeeping where both sides had added entries. The landing made small fixes in other plans of the round. None touches
this plan. No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- "Three modules' lists of what they use or are bound by were completed": the plan had listed one of the three. The
  other two are additions, and so is one more test named by a rule. The reviewers checked them, and no promise changed.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. One needs you. An agent may ask to change
how a machine is shown in Farhelm, and you always get a card for it. The summary of an internal rule (R-GPVEN) reads as
if Farhelm refused that for two machines: the one the agent runs on and the one Farhelm's helm runs on. The app refuses
only to remove those two. The executor recommends correcting the summary and leaving the app as it is. It left that
because it is older than this plan and says what agents may do, which is yours to confirm. One of the landing's
reviewers checked it against the code and agrees. The reviewers added no other follow-up.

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
