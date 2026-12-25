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
