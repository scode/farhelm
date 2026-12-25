## What this was about

Fifteen findings in the review queue about setting up, updating and uninstalling hosts. One was a fault in the app.
Thirteen were tests that would have kept passing if the protection they are named after had broken. One was a
measurement on a real Mac that could fail although nothing was wrong. All fifteen are done.

**The fault.** You ask Farhelm to set up or update a Linux host, and it inspects the host and shows you a plan. By the
time you confirm, the host's address may lead to another machine. If Farhelm already runs there, a setup adds that host
as it is, unless another Farhelm controls it, and an Update compares its identity with the recorded one. If it doesn't,
only Macs were inspected again, so on Linux the old plan went ahead: files could land in the wrong folders, or a program
be installed that can't run there. On 2026-12-24 you decided to fix all findings about adding, updating, removing and
resuming hosts.

Now the check covers Linux too. If the host has another processor type, home folder or folder for the supervisor's
startup file, the run fails before it changes anything and says so: "This host no longer matches what setup checked. It
may be another machine, or its user, folders, system or processor changed. Choose Re-run from this host's menu to try
again." An Update says the same about what Update checked, and names Update instead of Re-run. If the host no longer
meets the requirements for setup, the run fails with that reason.

**The tests.** You decided to repair the ones with an obvious fix that guard real behavior and, for your own tools, to
fix what gives a wrong result. Nothing in the app changes for these. Except for the reboot measurement, a test now fails
if one of them stops working:

- **Setup and Update.** Confirming Take over while adding a host makes the next connection ask for control, once. An
  Update planned before a sandbox was suspended is refused. Each step reaches the screen when it changes. A command that
  runs too long or prints too much is stopped together with what it started in the background. On a real remote machine,
  an Update that skips copying the program fails the test.
- **Uninstall.** It is refused when the machine reports another Farhelm installation than the recorded one. For a
  Tailscale host whose supervisor has already stopped, it is refused when the name leads to another machine.
- **Downloads.** Leftovers of an interrupted download are removed at the next use, also when another platform's files
  are fetched. Checksum and saved control files have size limits, and a saved download that can't be read is fetched
  again. The clean-up of old temporary install files leaves links, and files that have a second name, alone.
- **Macs.** Losing any setting of the supervisor's startup configuration fails a test. The reboot measurement, a tool
  for a real Mac, no longer risks failing just because its time window reached its normal end.
- **The tests' own safety net,** which removes the background services of a failed test, is now what cleans up in its
  own test.

## Things you should know

- **The new check is not an identity check.** Another machine with the same processor type and the same folders passes,
  and gets Farhelm installed. An Update then fails at the end if it knew the host's identity; a first setup can't tell.
  On 2026-12-24 you decided two related findings. For Tailscale hosts you chose a fix: since
  [#6347](https://github.com/scode/farhelm/pull/6347/changes) landed, a setup or an Update there stays on one machine.
  For an Update of any other host where Farhelm doesn't answer, you accepted that it acts on whatever machine the
  address reaches. The plan `rules-hosts-and-app`, not built yet, will write that into the rules.
- **The two messages also changed for Macs.** They used to end in "Start setup again" and "Start Update again", which no
  control is called. The host is in the list by then, so they now name the commands in its menu.
- **Each repaired test except the Mac reboot measurement was seen to fail.** I broke the behavior it guards, watched the
  test fail, and restored the code.
- **The Mac reboot measurement was only read and compiled;** see the follow-ups. When it runs, it can now take up to 30
  seconds longer than its window.
- **The test on a real remote machine is opt-in,** so ordinary test runs don't notice when it breaks. I ran it against a
  CentOS container over SSH, and it passed on the final code. On an earlier build, before I moved the work onto the
  newer `main`, it failed when I made Update skip the copy and the install. It stops at the first of the two, so the
  install half was not seen to fail by itself.
- **One of the size limits can't be tested alone.** A saved checksum file that is too large is also refused by its
  signature check, with or without the limit. The test shows only that the file is fetched again, and says so. Removing
  the limit for either of the other saved files, or either limit for a download, fails a test.
- **One test covers more than the plan asked for.** The plan assumed that an existing test already covered a folder
  sitting where a saved download belongs. It didn't, so I added that case. Without the code that clears such a folder,
  adding a host would keep failing.

## Open questions and possible follow-ups

Nothing here blocks approval, and all fifteen findings are settled.

- **A first setup over ordinary SSH can still go to another machine** that has the same processor type and folders, if
  SSH accepts it. SSH's own check of the host key normally stops that. I left it, because the fix agreed for this
  finding compares the processor and folders, and a machine where no Farhelm answers gives no identity to compare.
  Recognizing the machine itself would need a new kind of check, which is outside this plan.
- **The Mac reboot measurement has not been run since the change.** It needs a Mac that can be restarted, which this run
  did not have. The next person to use it will see whether the change works.

## The PRs

- [#6522](https://github.com/scode/farhelm/pull/6522/changes): the check of a Linux host at confirmation. The only one
  that changes the app.
- [#6523](https://github.com/scode/farhelm/pull/6523/changes): downloads, size limits and clean-up of temporary files.
- [#6524](https://github.com/scode/farhelm/pull/6524/changes): Uninstall when another installation answers.
- [#6525](https://github.com/scode/farhelm/pull/6525/changes): Uninstall of a Tailscale host that isn't connected.
- [#6526](https://github.com/scode/farhelm/pull/6526/changes): Take over, an older Update plan, and step progress.
- [#6527](https://github.com/scode/farhelm/pull/6527/changes): stopped commands, the tests' safety net, and the real
  remote machine.
- [#6528](https://github.com/scode/farhelm/pull/6528/changes): the Mac startup configuration and the reboot measurement.

## Checks run, reused and skipped

The plan was built, stopped for the wording review, and was then moved onto the newer `main`, where other plans had
changed the same setup and Update code. Run after that move and the new wording, and passed:

- All provisioning tests: 569 passed, `cargo nextest run -p farhelm-helm --lib -E 'test(provisioning)'` (recorder run
  `ca82032f-2e79-4f3e-a58f-a07de86c544e`). One of them skips itself, because it needs SSH to the same machine without a
  password. Only one comment changed afterwards.
- Setup, Update and Uninstall on a real remote machine: `scripts/test-provision-centos.sh`, against a CentOS container
  over SSH (recorder run `aba55ef6-349b-43ee-aa29-28795aad59e7`).
- `cargo clippy -p farhelm-helm --all-targets --locked -- -D warnings`, and `cargo check` of each PR by itself.
- `cargo fmt --all --check`, `scripts/check-test-sleeps.py`, `scripts/spec-for check` and the changelog check.

**The deliberate breaks.** After the move I repeated seven, where other plans had changed the setup, Update and
Uninstall code around them, and all were caught. The check at confirmation and the Uninstall of a Tailscale host that
isn't connected are in recorder run `3a6e43b8-60ab-4ba2-ad11-d22de8cfd820`. Take over being asked for, Uninstall with
another installation, an older Update plan and step progress are in `2bf3ef40-e8cf-4d06-a07d-b5355c13b356`, and Take
over being asked for only once is in `6b337522-575e-4572-bb77-c5d204f30ce9`.

The others are from before the move and were not repeated. Other plans changed neither those tests nor the code they
protect, with one exception: how files are copied to a remote machine changed a little, so there the proof that the test
notices a skipped copy is from the older code only. After the last of those earlier breaks, a few tests got clearer
comments or failure messages. The run ids are in the plan's working log (`plan/tests-host-setup`).

**Failures without a deliberate break.** Before the move, one full run failed (`c895f8e6-d47c-4325-93d3-0efc28a245a2`)
over three mistakes in new test code. After it, one run did not compile (`4cb7f9fa-9ba3-433e-aba4-28e200c07e4f`),
because another plan had renamed something that a new test uses. All are corrected. Two attempts ended before any test
ran, because the test runner was not found (`6c9c5027-3bab-438b-929c-7bf7142f777a` and
`646d88aa-4a5a-4e6d-b5a0-ae193e41a403`).

Skipped: the other test suites and the installer, because the only change to the app is the check at confirmation.

## The review gate's outcome

- **Code review** (a fresh Opus reviewer at high effort for each PR): no must-fix finding, and everything else it raised
  is fixed. The ones that mattered:
  - The first changelog entry could be read as if the new check recognized a different machine. It now says that it does
    not.
  - The folder case above.
  - The test of the safety net could not see a leftover registration of the service. It now does, and I saw it fail.
  - These reviews came before the move onto the newer `main` and the new wording, and were not repeated. Since then,
    only the two messages, the tests that quote them, comments, the changelog entry and one renamed name in a test
    changed. In one place the check and another plan's new code were both added, and I kept both.
- **Spec-compliance review,** for the two PRs that edit a rule file and for the whole stack: reviewed clean, then two
  outdated sentences in the review queue and a missing rule reference in a test comment were corrected locally. After
  the move onto the newer `main`, the whole stack was reviewed again from scratch: clean. One overstated code comment
  and the renamed name in a test were corrected locally afterwards. Two rules changed as the plan had approved: the
  check at confirmation applies to every host, not only Macs (`R-4G4QQ`), and compares the startup file's folder too,
  when no supervisor answers (`R-1NQV8`).
- **The review of on-screen wording:** the agent that lands the plans ran it, on the model the rules prescribe, because
  that model's tool was signed out where this plan ran. It made two findings, one for each message, and both are taken:
  the messages now name the real menu commands and say what may have changed. I shortened its suggested sentences, which
  the answer allowed, and checked in the app's code that the commands are in the host's menu when such a run has failed.
  The changelog entry follows the new wording.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521); `tools-spec-lookup` (#6429 to #6431); `tests-end-to-end` (#6461 to #6467);
  `tests-supervisor-sessions` (#6468 to #6476); `tests-agent-requests` (#6483 to #6488); `voice-stops-and-sends` (#6477
  to #6482); `keyboards-type-their-letters` (#6497 to #6501); `terminal-scrolls-and-draws` (#6512 to #6520);
  `tests-real-agents` (#6489 to #6496); `tests-installer-and-app` (#6502 to #6506).
- After it: `tests-gui-hosts-and-settings` (#6507 to #6511); `tests-launcher-and-templates` (#6529 to #6535);
  `tests-helm-store` (#6536 to #6539, #6541, #6543 and #6545).

`replaced-key-keeps-sandboxes` and `host-commands-do-not-wait` change code next to this plan's, about deleting a host.
They also change other parts of setup and Update. The first changes how a Tensorlake host is set up and what a failed
setup there advises. The second lets the check before a setup, an Update or an Uninstall run beside other actions, and
lets Update all check at most four hosts at a time. This plan's new check comes later, once you have confirmed, so
neither changes it.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts. This plan
was built on most of the round before. Since then main had gained the last two PRs of `app-starts-and-explains` (#6428
and #6454), app updates (#6397 to #6400), the release tools (#6393 to #6396, #6401 to #6403, #6413 and #6414) and three
sets of tests (#6433 to #6439, #6450 to #6453 and #6455 to #6459). Otherwise it gained only bookkeeping.

You merged #6675 yourself while this plan's PRs were merging, between #6524 and #6525. It lets dictation apps on a Mac
see that a text field or a live terminal has the focus. The checks below that name earlier commits don't include it. I
read it against this plan, and nothing in it meets this plan's code or tests. Then I tested main with it and with the
plans of this round that had not landed yet, on the test worker (Linux on arm64):
`cargo nextest run --locked -p farhelm-gui -p farhelm-desktop -p farhelm-grid-model -p farhelm-input-mapping`; 6299
passed, and the 19 others are ignored by design (run 4c4974f2-7c41-4315-b0c5-70016b92ed09).
`cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings` passed. The same tests are running
on a Mac hosted by GitHub (run 51860283710). The note of `tests-helm-store`, the last plan of this round, gives their
result.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. They found no
broken rule, no bug, and nothing that needs a decision from you. I changed nothing in this plan apart from bookkeeping
where both sides had added entries. The landing made small fixes in other plans of the round. None touches this plan. No
words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- "After the move onto the newer `main`" and "the final code" are about an earlier move, by the executor. The test on a
  real remote machine was not repeated after the landing's rebase, which changed nothing in this plan's own code.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. The Mac reboot measurement has not been run
at landing either, because it needs a Mac that can be restarted. The landing's reviewers added one small point. I left
it alone, because the release rewrites these drafts: one sentence in the draft changelog entry about the new check is
garbled ("as it already stopped for Macs").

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
