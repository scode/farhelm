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
