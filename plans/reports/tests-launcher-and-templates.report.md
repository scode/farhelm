### What this was about

This plan settles twelve findings from code reviews. One is about the app. After a quick launch, Farhelm opens a dialog
with the new session's name selected, so that you can type a better one over it. If an agent or a command renamed the
session while that dialog was open, the field took over the new title but the selection was lost. What you typed was
then added to the title instead of replacing it. In triage you decided that what you see and choose must stay as it is,
so this is fixed.

The other eleven were about tests in the launcher, the templates and the app's shared parts. Some tests could not fail
when the behavior they guard broke, and some behavior had no test or picture. You decided to repair the ones that guard
real behavior with an obvious fix, and to build no new test machinery.

### Things you should know

- **The suggested name stays selected.** When a new title arrives and the whole old one was selected, the whole new one
  is selected. Typing `fix` and pressing Enter then names the session `fix`. If you had already moved the caret, the new
  title is shown but not selected, and what you type is added to it. The ordinary Rename dialog is unchanged.
- **Nothing else in the app changes.** I added a short changelog entry for the naming dialog, as every fix gets one. The
  plan asked for no further release note.
- **The repaired tests can fail now.** I put 22 deliberate mistakes into the code, one at a time, and each made the test
  meant for it fail. They cover:
  - a checkbox that reacts while it is unavailable;
  - wrong bindings for the Delete, Rename and quick switcher shortcuts;
  - a refused template shortcut that changes something anyway, and a second quick-launch press that starts a second
    preparation;
  - a checkout hint shown for an ordinary folder in Replace with;
  - the wrong message for an invalid wrapper prefix in a template;
  - the check for broken pop-ups no longer running after a simulated key press;
  - the `neon` search picking the wrong Antigravity;
  - a launch on a sleeping host that keeps answering that it is busy, which should give up after one minute but never
    does, or measures that minute wrongly.
- **Eight pictures changed or are new.** Four now show the Experimental badge on the highlighted row. Four are new, a
  light and a dark one each of the Custom permission flags block and of the sidebar divider with its keyboard focus
  ring. No other picture changed, and all are in the private picture storage.
- **One picture less of the badge at rest.** In the wide launcher the Experimental recent setup is now shown
  highlighted, so no picture there shows its normal amber badge any more. The plan asked for exactly this picture, and
  the narrow launcher's picture still shows an amber badge on a recent setup.
- **The rules changed as planned, with two small additions.** The rule for the naming dialog says what happens when a
  new title arrives. One rule about pop-ups moved, word for word, to the file where people who change that code are
  pointed. Five rules name the new tests. The additions: the naming dialog's rule also names a test for the case where
  you moved the caret, and the rule file of the launcher's search code now lists the existing rule about which
  Antigravity a model name picks.

### Open questions and possible follow-ups

- **Text still being composed can be lost.** If you type a name with an input method (for Japanese or Chinese, say) and
  the session is renamed before you confirm the characters, the new title replaces them. This was so before and also
  happens in the ordinary Rename dialog. I left it because the fix belongs in the text field code that all these fields
  share, which this plan ruled out changing.
- **The picture comparison page can't be built at the moment.** `scripts/test-gui-screenshot-batch.py` fails the same
  way on main without this work: 102 scenes that other work added, mostly of the direct agent view, are missing from the
  list of scenes. Until they are added, the script that builds the page for comparing pictures
  (`scripts/gui-screenshot-batch.py`) refuses to run. The ordinary picture check is not affected. The two scenes added
  here are in the list. I left the rest because each needs a written title and has nothing to do with this plan. It
  needs a task of its own.

### The PRs

- [#6529](https://github.com/scode/farhelm/pull/6529/changes): keep the suggested name selected when the title changes.
- [#6530](https://github.com/scode/farhelm/pull/6530/changes): three template tests: refused shortcuts, a second press,
  and the message shown when a template's wrapper prefix is invalid.
- [#6531](https://github.com/scode/farhelm/pull/6531/changes): the `neon` search, and Replace with for an ordinary
  folder.
- [#6532](https://github.com/scode/farhelm/pull/6532/changes): the unavailable checkbox, the shortcut tests, and the
  check for broken pop-ups that tests run after each simulated key press, with the moved rule.
- [#6533](https://github.com/scode/farhelm/pull/6533/changes): the one-minute limit on a busy host.
- [#6534](https://github.com/scode/farhelm/pull/6534/changes): pictures of the Experimental badge on a highlighted row.
- [#6535](https://github.com/scode/farhelm/pull/6535/changes): pictures of the flags block and the divider's focus ring.

### Checks

Run now, on Linux:

- `cargo nextest run --locked -p farhelm-gui --lib` (the app's whole library suite): 5748 passed, 19 skipped because
  they are marked to run only on request. Run `1dbd0a41-e315-4625-8d62-170fee9ac418`. This run was before the fixes that
  followed the code review. Those changed only tests, comments and picture scenes, so I ran only the affected modules
  again (next item).
- The same command limited to the modules those changes touch: 847 passed. Run `7a463c7b-7623-414e-8ac6-5df87b0a6053`.
- The 22 deliberate mistakes, each a recorded run of its own; the results are in the plan's working log
  (`plan/tests-launcher-and-templates`). The ones for the tests I changed after the code review were repeated. None is
  in a commit.
- `python3 scripts/check-gui-goldens.py --update` (all pictures drawn again) on the finished scenes: only the eight
  pictures named above differ. Run `c931ab24-f9fe-4500-ab85-f265197a1340`.
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings` on the finished stack: clean. Each PR by itself also lints
  clean; after that run only a comment, one line in a rule file's header and links in the triage records changed.
- `python3 -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`,
  `python3 releasing/check-changelog.py format` and `python3 scripts/check-agents-md.py`: no errors.
- `python3 -B scripts/test-gui-screenshot-batch.py`: 46 of 47 passed. The one failure is the same on main without this
  work (see the follow-ups).

Reused: nothing from before this plan.

Skipped:

- macOS. The one change to the app does nothing specific to a platform, and the pictures are kept for Linux only.
- The end-to-end, installer and other suites. The one behavior that changed is inside the naming dialog, which the app's
  library suite covers.
- The review of user-facing text, because no wording in the app changed.

### Review outcome

- **Code review, one independent reviewer per PR:** no bug in the changes. The reviewers found one medium problem (a
  test's description no longer said why its setup matters) and several small ones, all in tests, comments and
  descriptions. All are fixed in the PR they belong to. The one thing they noticed in the app is the input method gap
  described above. The fixes had no second code review; I ran the affected tests and deliberate mistakes again.
- **Review against the written rules:** the four PRs that edit a rule file and the whole stack were reviewed. The review
  of #6531 asked for two small fixes: the rule file of the launcher's search code now lists the rule about which
  Antigravity a model name picks, so that whoever changes the search is pointed to it (it was missing before this plan),
  and one test comment now names its rules instead of repeating them. A second review of those fixes was clean, and so
  were the others. No rule change needs your approval beyond what the plan lists.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521); `tools-spec-lookup` (#6429 to #6431); `tests-end-to-end` (#6461 to #6467);
  `tests-supervisor-sessions` (#6468 to #6476); `tests-agent-requests` (#6483 to #6488); `voice-stops-and-sends` (#6477
  to #6482); `keyboards-type-their-letters` (#6497 to #6501); `terminal-scrolls-and-draws` (#6512 to #6520);
  `tests-real-agents` (#6489 to #6496); `tests-installer-and-app` (#6502 to #6506); `tests-host-setup` (#6522 to #6528);
  `tests-gui-hosts-and-settings` (#6507 to #6511).
- After it: `tests-helm-store` (#6536 to #6539, #6541, #6543 and #6545).

None of the other plans changes how the launcher or templates behave in what this plan tests.
`keyboards-type-their-letters` adds a test and corrects comments about accent keys in template shortcuts on a Mac. It
and `terminal-scrolls-and-draws` also change code around one of the tests of shortcuts, and that test still checks the
right thing.

Main had also gained work since this plan was built, and I read it against this plan. One part met it:
`host-settings-keep-edits` adds a test about waking a host where this plan adds two. I kept all three (#6533). The rest
doesn't conflict, although `launch-answers-tell-the-truth` changed much of the launcher. Main had gained the twelve
plans of the round before this one, on what launches say, the message box, SSH sign-in, uninstalling, reconnecting, host
settings, how the app starts, app updates, the release tools and three sets of tests (#6301 to #6459, with gaps).
Otherwise main gained only bookkeeping: plans, and entries in the TODO.md list of decisions to revisit.

You merged #6675 yourself during this round, before this plan landed. It lets dictation apps on a Mac see that a text
field or a live terminal has the focus. The checks below that name earlier commits don't include it. I read it against
this plan, and nothing in it meets this plan's code or tests. Then I tested main with it and with the plans of this
round that had not landed yet, on the test worker (Linux on arm64):
`cargo nextest run --locked -p farhelm-gui -p farhelm-desktop -p farhelm-grid-model -p farhelm-input-mapping`; 6299
passed, and the 19 others are ignored by design (run 4c4974f2-7c41-4315-b0c5-70016b92ed09).
`cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings` passed. The same tests are running
on a Mac hosted by GitHub (run 51860283710). The note of `tests-helm-store`, the last plan of this round, gives their
result.

While this plan's PRs were merging, between #6532 and #6533, main also gained #6676. It corrects one test of a failed
Update, which failed for the release candidate 0.48.0-rc.13, and changes nothing in the product. It doesn't meet this
plan either. I ran all tests of setting up and updating hosts on main with it,
`cargo nextest run --locked -p farhelm-helm --lib -E 'test(/^provisioning::/)'`, on the test worker; 565 passed, and
that selection leaves out the other 2051 (run 8d03acfb-5197-46df-8e77-bd60792b3f6b).

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. They found no
broken rule, no bug, and nothing that needs a decision from you. I changed nothing in this plan apart from bookkeeping
where both sides had added entries. The landing made small fixes in other plans of the round. None touches this plan. No
words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- "102 scenes that other work added" is 103 now, because main added one more.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's two follow-ups still stand, with the reasons given in the report. Neither is recorded anywhere else, so
ask for a follow-up if you want either one fixed. The first is that text you are still composing with an input method is
lost when the session is renamed meanwhile. The landing's reviewers add that this goes against a rule (R-W077Z). The
second is that the page for comparing pictures can't be built. The landing's reviewers added none.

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
