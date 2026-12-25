### What this was about

This plan fixed two small mistakes in the Trash dialog and repaired tests of the hosts and settings pages. It settles
twelve findings from code and test reviews. In triage on 2026-12-24 you decided to correct every message that is untrue,
and to fix the tests that have an obvious repair and guard real behavior. That covers eleven of them. The twelfth, the
question that stayed open, was recorded without asking you, because an existing product rule already required the fix.

The two mistakes in Trash:

- **A question that began with "Also".** When Trash held only entries that Farhelm couldn't check, "Delete all" asked
  "Also try to delete 2 unchecked entries on …", with nothing before it. It now begins "Try to delete". When a sentence
  about checked checkouts comes first, it still says "Also try to delete". Both forms now end with a question mark
  instead of a period, like the question about checked checkouts above them.
- **A question that stayed open for nothing.** You press the "Delete all" for all hosts, and before you answer, another
  window or client removes everything the question names. The question stayed open. It kept each checkout's own Delete
  unavailable, and the first attempt to close Trash only closed the question. By reading the code, confirming it also
  left a false message that the checkouts could not be deleted. It now closes by itself. A question about one host
  already did so once that host's trash was empty.

The other ten findings were tests that would have missed a mistake. The app itself behaved correctly in all ten. These
mistakes now make a test fail:

- You close Add host while Farhelm is still checking, with "Set up new hosts without asking" or "Create Tensorlake
  sandboxes without asking" on, and Farhelm installs on the machine or creates a paid sandbox anyway.
- Closing Add host also stops the check of a machine, so that a machine already running Farhelm is no longer added.
- Wrong help under "Run farhelm commands without asking".
- Wrong words or color in Hosts, or the wrong cause on session rows, for a host that waits for a sign-in, needs one or
  is managed by another Farhelm.
- An amber key that is missing from a host that waits for or needs a sign-in, or that shows on a host that doesn't.
- A switch for the folder-trust hints of Muse and Antigravity, or for Antigravity's hook reminder, that saves or shows
  another switch's choice.
- An ntfy form that can still be changed while it saves, or whose main switch still works while it sends a test.
- A Build button that works although Farhelm's SSH key can't be read.

### Things you should know

- **When the question stays open.** It closes only when Farhelm's current lists show nothing it named. A host that was
  removed from Farhelm counts as gone, although its trash may still hold the checkouts, because they can't be deleted
  from here any more. While a host it names is being read, can't be read or isn't connected, it stays. It also stays
  while something it named is still listed, even as being removed. Closing this way deletes nothing.
- **Size of that fix.** The triage entry says to stop and ask you if it goes over about 100 lines. It has 108 changed
  lines, 96 added and 12 removed, with its tests. The agent that built it read that as about 100. The agent that lands
  the plans confirmed that on your behalf on 2026-12-25, when it answered this plan's blocked question.
- **Two more tests.** Two neighboring tests of Add host looked at a dialog that was already closed, so they could not
  fail. They had the same mistake as one of the findings, and they are fixed too.
- **Switches.** Three of the eighteen switches had no test of what they save, and now have one. The plan chose not to
  fold all eighteen into one test, which the triage allowed, because the others are tested where they are used. The cost
  is that a switch added later gets no such test unless someone remembers to write it.

### Open questions and possible follow-ups

No open questions. Three possible follow-ups came out of the wording review. They are about older words in the "Delete
all" question that this plan didn't touch. They are left over because you decided on the smallest change for each
message, and because the agent that lands the plans, answering this plan's blocked question on your behalf, said to
leave them alone. No queued plan covers them.

- **The hover help of "Delete permanently" can promise too much.** It always says "Permanently delete these folders.
  Uncommitted or unpushed work in them will be lost." When Trash holds only entries that Farhelm couldn't check, that is
  not certain: Farhelm deletes only what it can verify, and the rest stays on disk. The text of the question itself says
  this correctly. The help also says "these folders" when there is only one. This is the one of the three most worth
  fixing.
- **One unchecked entry is called "these".** The question about a single unchecked entry goes on with "Farhelm will
  delete any of these it can verify", and "in them".
- **One checked checkout is called "them".** The question about a single trashed checkout goes on with "Work in them
  that was never committed or pushed is lost permanently".

The rule reviews also suggested one more test reference for each of three rules. The amber key's rule now has it, in
#6510, although the plan doesn't list that one. The other two are left over: the rule about the "Manage sessions on this
host without asking" switch (R-4WE27) and the one about the sessions of an unreachable host (R-MYHGM). They are in rule
files that this plan doesn't otherwise change, and touching those calls for another rule review. The tests exist and run
either way.

### The PRs

- [#6507](https://github.com/scode/farhelm/pull/6507/changes): the question no longer begins with "Also", and it ends
  with a question mark.
- [#6508](https://github.com/scode/farhelm/pull/6508/changes): the question closes once everything it names is gone.
- [#6509](https://github.com/scode/farhelm/pull/6509/changes): tests of closing Add host and of the permission help.
- [#6510](https://github.com/scode/farhelm/pull/6510/changes): tests of hosts that wait for a sign-in, need one or are
  managed by another Farhelm.
- [#6511](https://github.com/scode/farhelm/pull/6511/changes): tests of the switches, the ntfy form and the unreadable
  SSH key.

### Checks

- The stack now sits on main at `8b8b4e40`. Main has changed since, also in the sign-in code and in test files that
  these PRs edit. The landing takes that in.
- Run after that move: the 1750 desktop app tests of Trash, hosts, the session list, settings and sign-in, with
  `cargo nextest run -p farhelm-gui`, all passed, run `f81d2a06-4028-49bf-997a-37d94356b3a6`. These include the tests
  that quote the changed question. Only one rule's list of tests changed after it.
- Run after that move: `cargo clippy -p farhelm-gui --all-targets`, clean, and a type check of each PR on its own with
  its tests. The checks of formatting, test delays, rules and changelog drafts are clean too.
- Reused, from before that move: the 18 new or changed tests with the code they guard broken on purpose, in several
  sets. Each test failed at least once, as it should. Runs `d8c66af0-34dc-464d-859e-9bab81c82c38`,
  `5ecd4ddc-1a7c-4e00-bc22-a80fb548a576`, `bdfbab9a-d1cf-42f3-be3d-daf2fda12d18`, `ab21365f-4f6c-479d-a55e-96dd614271d6`
  and `d4b02696-4b5d-4ffc-9d16-287fb82a9de4`. One more set, `18c9b8ef-b592-42bf-bf56-88d491623bfb`, broke the wrong code
  and doesn't count. The agent that built the stack made these runs while it was working on it, on main at `7e724eb1`,
  and its log doesn't name the exact revision of each. They still apply: main changed neither those tests nor the code
  they guard up to `8b8b4e40`. The question marks came later and changed one of the 18 tests, but only in the words it
  expects.
- One earlier run of the affected tests had two failures. They were the two neighboring tests above, once their helper
  no longer accepted a closed dialog. Both pass since the fix.
- Skipped: the rest of the test suites, because nothing outside the desktop app changed. The app was not started by
  hand, because tests that draw the real dialog cover both Trash changes. No reference pictures were compared, because
  none shows a question about unchecked entries.

### Reviews

- Code review of each PR: eleven small findings in four PRs, all taken. None was a mistake in how the app behaves.
- Review against the product's rules, of the three PRs that touch a rule file and of the whole stack: one untrue
  sentence in a test's description, corrected without another review because only text changed. No rule's text changed.
  Four rules now name more tests that check them. The review ran before the stack moved onto main at `8b8b4e40`, before
  the question marks and before the added reference for the amber key. It was not repeated. Up to that commit, main had
  changed nothing in Trash, hosts, settings, the session list or sign-in: it had gained changes to the session launcher,
  templates, quick launches and how a failed launch is reported. The question marks change no rule, and the added
  reference names an existing test.
- Wording review: run by the agent that lands the plans, because the reviewer's tool was signed out where this plan was
  built. It covered the whole stack and made four findings. The one about the sentence this plan changes was taken: it
  is the question mark above. The other three are the possible follow-ups above.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521); `tools-spec-lookup` (#6429 to #6431); `tests-end-to-end` (#6461 to #6467);
  `tests-supervisor-sessions` (#6468 to #6476); `tests-agent-requests` (#6483 to #6488); `voice-stops-and-sends` (#6477
  to #6482); `keyboards-type-their-letters` (#6497 to #6501); `terminal-scrolls-and-draws` (#6512 to #6520);
  `tests-real-agents` (#6489 to #6496); `tests-installer-and-app` (#6502 to #6506); `tests-host-setup` (#6522 to #6528).
- After it: `tests-launcher-and-templates` (#6529 to #6535); `tests-helm-store` (#6536 to #6539, #6541, #6543 and
  #6545).

`host-commands-do-not-wait` meets this plan. It lets the check of a new host run beside other actions. This plan's tests
of closing Add host allow for that. None of the other plans changes Trash.

Main had also gained work since this plan was built, and I read it against this plan. One part met it:
`host-settings-keep-edits` rewrites the help of the permission switches and its test. I merged that test with this
plan's by hand (#6509), with what both check kept. The rest doesn't conflict. Main had gained the twelve plans of the
round before this one, on what launches say, the message box, SSH sign-in, uninstalling, reconnecting, host settings,
how the app starts, app updates, the release tools and three sets of tests (#6301 to #6459, with gaps). This plan was
built on most of `launch-answers-tell-the-truth`; only #6391 and #6392 of it are newer. Otherwise main gained only
bookkeeping: plans, and entries in the TODO.md list of decisions to revisit.

You merged #6675 yourself during this round, before this plan landed. It lets dictation apps on a Mac see that a text
field or a live terminal has the focus. The checks below that name earlier commits don't include it. I read it against
this plan, and nothing in it meets this plan's code or tests. Then I tested main with it and with the plans of this
round that had not landed yet, on the test worker (Linux on arm64):
`cargo nextest run --locked -p farhelm-gui -p farhelm-desktop -p farhelm-grid-model -p farhelm-input-mapping`; 6299
passed, and the 19 others are ignored by design (run 4c4974f2-7c41-4315-b0c5-70016b92ed09).
`cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings` passed. The same tests are running
on a Mac hosted by GitHub (run 51860283710). The note of `tests-helm-store`, the last plan of this round, gives their
result.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. They found no
broken rule, no bug, and nothing that needs a decision from you. I corrected one comment in the merged test (#6509).
Three more reviewers, who had not seen the first reviews, read the fixes of the whole round. They found two mistakes,
both in fixes of other plans, which I corrected. No words on screen changed at landing, so the wording review was not
repeated.

#### What changed in the report

- "The other two are left over": only one is. Main has since named the test in the rule about the "Manage sessions on
  this host without asking" switch (R-4WE27). The rule about the sessions of an unreachable host (R-MYHGM) still lacks
  its test reference.
- "The stack now sits on main at `8b8b4e40`" is no longer so.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's three follow-ups about older words in the "Delete all" question still stand, with the reasons given in
the report. The landing's reviewers added none.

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
