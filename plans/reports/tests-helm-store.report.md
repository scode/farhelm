## What this was about

Twelve findings from the whole-codebase review, all about tests of what Farhelm keeps in its database on your main
machine and what it does with containers and sandboxes: saved hosts, the remembered permission mode, importing a
configuration file, which container account belongs to which host entry, and cleaning up Tensorlake sandboxes. Nothing
changes in Farhelm. It did the right thing in every case, but the test meant to check it would have passed after a later
mistake. On 2026-12-24 you answered one question for many such findings: fix the tests that have an obvious repair and
guard real behavior, and drop the rest. These twelve are among the ones to fix.

## Things you should know

- **Mistakes the repaired tests now catch.** Farhelm makes none of these today. If a later change introduced one, a test
  would now fail:
  - You enter a Farhelm path or state folder for a host that is far too long, and the refusal repeats all of it.
  - The database accepts an SSH address on the entry for the machine Farhelm itself runs on.
  - You launch with custom permissions, and the next launch still suggests the permission mode you used before.
  - You change a host's address, and its sessions lose their groups or mutes. Or you remove the host, and they stay
    behind.
  - You remove a remote host while an import waits for your confirmation, and the import goes ahead anyway.
  - The import file changes after you confirmed it, and Farhelm unpacks the new one before it notices.
  - An import writes one setting's value into another, for example one "without asking" permission into another.
  - An old image or a helper container of Farhelm's is still in a container account (the user account on a machine under
    which Farhelm runs its containers), and Farhelm gives that account to another host entry, or moves the host entry to
    another account.
  - A container starts in another account, or on another machine, than the one its host entry holds.
  - A request to create a container gets no answer, and Farhelm sends a second one while the first may still be running.
  - Farhelm deletes a sandbox or a snapshot before it saves what it needs to finish the cleanup later. What is left then
    costs money until someone removes it by hand.
  - You delete a recipe while Tensorlake has not yet answered a request to create a sandbox, and the deletion does not
    wait for the answer.
- **What the import test covers.** It covers the ordinary SSH host entries, the checkout settings, your preferences and
  the two dates of a Tensorlake recipe. It leaves out a host's credential choices and tunnels, the name and icon of this
  machine's own entry, checkout overrides and custom agents, because those already have import tests of their own. The
  plan also chose not to compare everything an import carries, so saved templates and the contents of a recipe, for
  example, are not in it. An on-off setting that someone adds later to the parts it covers is checked without any work.
  Another kind of setting may make the test fail until someone gives it a test value.
- **One test was repaired that no finding named.** Farhelm uses one temporary sandbox to build a recipe's snapshot, and
  another to prepare that snapshot with Farhelm installed. Deleting the recipe has to wait for either one while
  Tensorlake has not yet answered the request to create it. The finding named only the test for the second. The test for
  the first had the same fault: it looked before the deletion had a chance to go ahead, so it would have passed even
  without the wait. It got the same repair.
- **Rules.** One rule now says something Farhelm has always done: launching with custom permissions clears the
  remembered permission mode (R-RMC2Y). The plan listed that sentence, and also that the rule about imports now names
  the new test. One change was not in the plan: the reading list for anyone who changes the database code now includes
  the rules of six more parts of Farhelm, such as the one on which permissions belong to which installation. The
  database code has to keep those rules, and the review against the rules asked for them. No promise changed. The list
  is now just under the size meant for one reviewer, so a later addition will probably make such reviews use two. I did
  nothing about that, because the review process splits the list by itself.

## Open questions and possible follow-ups

- **Should the rules promise that Farhelm waits before it repeats an unanswered container request?** When a request to
  create a container gets no answer, Farhelm refuses to send another for 15 minutes, because the first may still be
  running. After that, a retry may send it again if no container is found under that name. Without the wait, two
  requests for the same container could run at once. The review that reported this test found no way to trigger such an
  early retry in Farhelm today, so this is a second line of defense. The test now checks the refusal, but no rule states
  the wait in general. I left it out because the plan covers only the test, and a new promise is your decision. I
  recommend adding one sentence that states the 15-minute wait, not that a request is never repeated. The alternative is
  to leave it to the test alone.

## The PRs, one line each

- #6536: over-long host paths, the entry of Farhelm's own machine, the remembered permission mode after a custom launch,
  and groups and mutes when a host changes or goes; also the rule on the remembered permission mode and the longer
  reading list for database changes.
- #6537: an import after a host was removed, and an import file that is not the confirmed one.
- #6538: every imported setting arrives in its own place; also names the new test in the rule about imports.
- #6539: a container account stays with its host entry while an old image or a helper container is there.
- #6541: a container start in the wrong account or on the wrong machine, and a second request sent too soon after an
  unanswered one.
- #6543: cleanup is recorded before a sandbox or a snapshot is deleted.
- #6545: deleting a recipe waits for a sandbox that Tensorlake has not confirmed yet.

## Checks run, reused and skipped

Every test ran on Linux on a remote test machine, through the test recorder.

- `cargo nextest run` with the tests of the database, containers and Tensorlake: 630 passed (run
  ae0e1201-e649-4072-878e-e0f03c2f0d01).
- Every repaired or new test was tried against the mistakes it should catch, 33 in all, and failed as it should:
  - a refusal that repeats the path, or the state folder (runs 142215a0-b630-42fa-a5f0-65410f5ffbcf and
    2a827bfc-b4d8-44a8-9bbd-1fa6073800c7); an address on the entry of Farhelm's own machine (run
    5532b824-8849-4dc8-80a0-08305bbcce61); a custom launch that leaves the remembered mode, or stores a word of its own
    (runs 3992fe98-e19f-4d7a-ae67-393fc274dfcc and a7d4d91b-9a59-4dd8-989e-b8c8b2aeca79); a changed address that drops
    groups, or mutes, and a removed host that leaves its group (runs 4d6a8ee7-e632-4088-b003-06566720724b,
    37e3a7ce-b2e5-45ac-9130-93ac577e5bc0 and b68487c9-e709-4a66-935a-306537d7d373);
  - an import that only looks for added hosts (run 7b1a18f8-c0b5-4aa3-853f-41baff74c796); a file that is unpacked before
    it is checked (run e7f045e1-d687-4067-b1e8-88bc55cba76e); two swapped settings: a host's paths, its permissions, the
    checkout's switches, its two texts, two sound switches, the sidebar's width and the text size, a recipe's dates
    (runs deb6162f-8e44-433d-98f0-d6bcb68f33f5, 054efded-8df0-4f94-a5ef-c3fb3ced6189,
    ccff8299-292e-4270-ba89-98b8ff5a5db1, 5cb125e9-4ea4-425d-bc36-9324b4ed074e, 05e69aba-e9fa-4283-b99f-a1427f8a3998,
    853743e3-d7d4-4404-b9d1-1f26459e91ce and c5583fc3-73a1-4fe9-911b-7c7da3c2de24);
  - old images that do not count, the builder, and the preparing container (runs 69eb06ea-3c8e-4d10-bc76-964b75bbcf81,
    0b9c02f5-8d2a-47f5-8a49-e289d477724b and efd7f3c1-94d0-44a7-92b5-e589fda0b168); what is still there ignored for the
    entry itself, and for another entry (runs 12ae7e10-5927-4e92-bf80-9922a329d22c and
    8b89f267-f50f-4f79-b1a9-524c0c213f38); a start with any account, with the right machine only, and with the right
    account only (runs a9b4b93a-4408-4ef2-9fe8-27add67542d2, 6d5e35ce-9c36-4752-aa36-912f986f1b3d and
    c7cdfa6d-f263-4e81-893b-4a9fcd1e71a0); a second request right after an unanswered one (run
    000f692c-e92a-4805-8d5f-89a5d17bc1b1);
  - an old snapshot deleted before the new one is recorded (run 9c12862b-96c6-47b1-b1cb-891d558cec06); a sandbox ended
    before its record, and despite a failed record (runs 6ce81a80-325d-442a-9f0d-598c0d4a423e and
    09342e05-d3c4-4984-98da-3b7c7a47bd12); the same two for a build's sandbox (runs b5acf453-47ec-4988-83e8-5b6dec20cce9
    and 2da7eca2-2cdf-4c41-bb57-948f8a8bf139); a deletion that does not wait, for the preparation's sandbox and for the
    build's (runs 9eb93b62-5657-434e-8f1e-76efaca737d7 and 4b9c5b8d-acdd-4a35-a466-e9f3021294e4).
- `cargo clippy -p farhelm-helm --all-targets -- -D warnings`, the check of delays in tests
  (`scripts/check-test-sleeps.py`), the check of rules and their citations (`scripts/spec-for check`), and formatting:
  no findings. After the last test and Clippy runs, only the PR numbers in the triage archive changed.
- Reused: the runs of the mistakes for hosts, containers and the record of a cleanup, and for the first two import
  tests, come from an earlier version of the PRs. Afterwards only comments and the message of one failing check changed
  in those tests.
- Skipped: a run on a Mac, since this code is the same there. The rest of the crate's tests and the full test suite,
  since nothing Farhelm does changed. The comparison of the app's drawn screens with their reference pictures and the
  review of user-facing text, since no word or shape in the app changed.

## The review gate's outcome

- Each PR had an independent code review. None found a fault in Farhelm. The findings were small: comments, the message
  of one failing check, and how the import test finds its settings. All were taken.
- The review against Farhelm's written rules ran on the two PRs that edit rule files, #6536 and #6538. The second was
  clean. For the first it asked for the additions to the reading list mentioned above, one or more at a time, so four
  smaller reviews followed. The last of them was clean. The review of all seven PRs together was clean.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521); `tools-spec-lookup` (#6429 to #6431); `tests-end-to-end` (#6461 to #6467);
  `tests-supervisor-sessions` (#6468 to #6476); `tests-agent-requests` (#6483 to #6488); `voice-stops-and-sends` (#6477
  to #6482); `keyboards-type-their-letters` (#6497 to #6501); `terminal-scrolls-and-draws` (#6512 to #6520);
  `tests-real-agents` (#6489 to #6496); `tests-installer-and-app` (#6502 to #6506); `tests-host-setup` (#6522 to #6528);
  `tests-gui-hosts-and-settings` (#6507 to #6511); `tests-launcher-and-templates` (#6529 to #6535).

`replaced-key-keeps-sandboxes` meets this plan. It changes the Tensorlake cleanup that some of these tests check:
Farhelm now remembers which key each sandbox belongs to. I merged the two by hand (#6543). None of the other plans
changes what these tests check.

Main had also gained work since this plan was built, and I read it against this plan. One part met it:
`ssh-sign-in-completes` adds two parts of Farhelm to the reading list for the database code, which this plan extends
too. I joined the two lists by hand (#6536). `hosts-reconnect-with-reasons` adds to what Farhelm stores for a host,
which didn't conflict. The rest doesn't conflict either. Main had gained the twelve plans of the round before this one,
on what launches say, the message box, SSH sign-in, uninstalling, reconnecting, host settings, how the app starts, app
updates, the release tools and three sets of tests (#6301 to #6459, with gaps). Otherwise main gained only bookkeeping:
plans, and entries in the TODO.md list of decisions to revisit.

You merged #6675 yourself during this round, before this plan landed. It lets dictation apps on a Mac see that a text
field or a live terminal has the focus. The checks below that name earlier commits don't include it. I read it against
this plan, and nothing in it meets this plan's code or tests. Then I tested main with it and with the plans of this
round that had not landed yet, on the test worker (Linux on arm64):
`cargo nextest run --locked -p farhelm-gui -p farhelm-desktop -p farhelm-grid-model -p farhelm-input-mapping`; 6299
passed, and the 19 others are ignored by design (run 4c4974f2-7c41-4315-b0c5-70016b92ed09).
`cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings` passed. The same tests of the app
also passed on a Mac hosted by GitHub, 6301 with 19 ignored by design, and so did those of the window toolkit's Mac
part, which #6675 changes: 23 passed, and one is ignored because it needs someone logged in at the Mac (GitHub's run
51860283710).

Just before this plan, main also gained #6676. It corrects one test of a failed Update, which failed for the release
candidate 0.48.0-rc.13, and changes nothing in the product. It doesn't meet this plan either. I ran all tests of setting
up and updating hosts on main with it, `cargo nextest run --locked -p farhelm-helm --lib -E 'test(/^provisioning::/)'`,
on the test worker; 565 passed, and that selection leaves out the other 2051 (run 8d03acfb-5197-46df-8e77-bd60792b3f6b).

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. They found no
broken rule, no bug, and nothing that needs a decision from you. They looked at both hand merges. I changed nothing in
this plan apart from these merges. The landing made small fixes in other plans of the round. None touches this plan. No
words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- "The rules of six more parts of Farhelm" is four now, because main had added the other two.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's question still stands: whether a rule should promise that Farhelm waits 15 minutes before it repeats an
unanswered request for a container. It recommends one sentence. Nothing depends on it today.

From the landing's reviewers. I left it alone, because a plan like this one may not edit the page: **the docs page about
starting a session doesn't say that a launch with Custom permissions clears the remembered permission mode.** It names
only an agent's default as the exception. That was so before.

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
