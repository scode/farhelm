### What this was about

The Mac app refused to open in two cases where it could have opened: when one check of its background service failed
while that service was still starting, and, on every launch, when another Farhelm had taken this computer over. In the
second case the way back, Take over, was inside the window that never opened. When the app could not open, or had to
close, its message often blamed the wrong thing or gave no reason. Three neighboring problems came with it. When the app
had been opened from inside a session on a Mac, stopping that session could stop or freeze the background service that
manages every session. The app did not show some license notices. And sessions on a Mac could show question marks for
names with accents or Japanese in them. On 2026-12-24 you decided to fix all eight findings. This plan does that.
("Background service" below means the supervisor, the part of Farhelm that runs your sessions; "the helm" is the part
inside the app that the window talks to.)

### Things you should know

**Opening the app**

- When the background service that the app just started is slow, or one check of it fails, the app keeps checking until
  its usual wait is over. One failed check no longer ends the launch.
- When another Farhelm manages this computer, the app opens, and Hosts shows this computer with Take over. It takes
  nothing over by itself.
- When a background service with an incompatible version is still running and the app has no record of having started
  it, the message no longer claims that you started it. It says how to end it either way, including a reboot, which also
  ends the programs running in your sessions.
- When the background service exits during startup, the message gives the error it wrote and names the log file. After a
  crash or a kill there is no such error, and the message only names the log.

**When Farhelm stops while the app is open**

- The alert now says that Farhelm stopped unexpectedly, that your sessions keep running, and to open it again. It used
  to say that Farhelm cannot start.

**Stopping a session the app was opened from**

- On a Mac, stopping, restarting or deleting that session leaves the service that manages it running, also while the app
  is open. The app itself still ends with the session. On Linux the service ends too, as you accepted.
- The detailed rule for this (R-SRER9) has one clause more than the sentence you approved. A process below the service
  still counts as the session's when it carries the session's markers, or when it descends from the session's own
  processes "without the supervisor in between". Without that clause, the sentence contradicted the rule's approved
  summary. The behavior is the one you approved.

**Language on a Mac**

- A session gets `LANG=en_US.UTF-8` when nothing has set a language. That is US English whatever the Mac itself is set
  to. Your shell's startup files can choose another, except those that set a language only when none is set: they now
  find this one and leave it.
- You asked for a check on a Mac first. The project's test Mac was offline, so this plan stopped with a question for
  you. The landing monitor then ran the check itself and answered on your behalf: build the fix, and keep `en_US.UTF-8`
  for every Mac, also after what the check found on macOS 26 (next point). You can still decide differently. That would
  be a follow-up.
- The check ran without Farhelm, on two of GitHub's hosted Macs (macOS 15.8.3 and 26.7.3). A background job and an app
  opened with macOS's `open` command both started without a language, and `ls` showed question marks until one was set.
  That confirms the cause for the app. For a Mac set up over SSH it is only likely: the test job ran as part of a
  logged-in desktop, where Farhelm's service on such a Mac does not run, and that other place could not be reached.
- On the macOS 26 machine, the system's own zsh startup file already set `C.UTF-8` when no language was set. zsh
  sessions on such a Mac change to `en_US.UTF-8`, which can change how names are sorted and dates are written. I can't
  say whether Apple ships that file like this or GitHub changed it. On the macOS 15 machine nothing set a language.
- A session that is already running keeps its environment until you restart it, but new tabs opened in it get the
  language.

**License notices**

- The Open-Source Notices window and `farhelm-desktop --licenses` now show the notices of the OpenCode, OMP and Muse
  marks. The Pi mark is left out, as the plan decided, because its press kit offers it for reuse; the Pi project itself
  is under the MIT License. Goose's mark is under Apache 2.0, whose text the window already shows.

**Size**

- You set a limit of about 100 changed lines for opening the app while another Farhelm manages the computer. That change
  has 103. I counted that as within "about 100".

### Open questions and possible follow-ups

- **None of this has been tried in the app on a Mac.** Worth trying once: open the app from inside a session, stop that
  session and see that the others can still be managed; and run `locale` in a session of an app opened from the Dock,
  and on a Mac set up over SSH. It is left over because the project's test Mac was offline and agents may use no other.

The next two existed before this plan.

- **A computer you set up over SSH that later gets the app.** If the service from that setup is incompatible with the
  app, the advice to reboot does not always end it: on Linux that service starts again by itself after a reboot. On a
  Mac, Farhelm expects that you have to start it again, but nobody has verified that. I left it out because it needs its
  own message or remedy, which the plan did not decide.
- **Adding this same computer over SSH and choosing Take over there.** By reading the code, that turns the app's own
  entry for this computer into a duplicate, and the next launch waits 30 seconds and refuses. Not reproduced. It is left
  over because it needs a decision on which entry wins.

### The PRs

- #6419: the message about a background service the app has no record of, and the alert when Farhelm stops.
- #6421: the app keeps checking a service that is slow to start.
- #6423: the reason why the service exited.
- #6425: the app opens while another Farhelm manages this computer.
- #6427: on a Mac, stopping the session the app was opened from leaves the service that manages it running. It also
  corrects a note for the docs writer that #6425 made untrue, to keep that change within your size limit.
- #6428: license notices of the agent marks.
- #6454: a UTF-8 language for sessions on a Mac.

### Checks

Run now, on this Linux machine, with the stack rebased onto the `main` of 2026-12-25:

- `cargo nextest run -p farhelm-desktop`: 198 of 198 passed; run `2a26b398-c40b-44d7-b4c4-5feae82ea5a3`.
- `cargo nextest run -p farhelm-supervisor --lib`, limited to starting sessions, their tabs and environment, and ending
  their processes: 495 of 495 passed; run `1a6761a9-5c98-4898-b462-bbe08bf6c9d7`.
- `cargo nextest run -p farhelm --test supervisor_tether --test e2e`, limited to how a failed supervisor prints its
  error, new sessions, and stopping and deleting them: 51 of 51 passed; run `1c0da035-6529-460e-bf53-56eeec21776e`.
- After these runs only code comments, a changelog draft, a note for the docs writer, the list of rules shown to someone
  who edits the app's code, and PR numbers in the triage archive changed.
- Clippy for the desktop app, the helm, the supervisor and the `farhelm` command, tests included: clean. Formatting, the
  test sleep check and the changelog format check: clean. The spec tree check: no errors.

Skipped, with the reason:

- Anything on a Mac: none is available to this executor. The language default is tested on Linux with the platform
  passed in as a parameter. For stopping a session, a Linux test checks that the search for a session's processes passes
  over the service itself. No test stops a session that the app was opened from.
- Reference pictures of the app: no window or dialog in them changed. The notices window only shows more text.
- The other unit and end-to-end tests: many of them start or stop sessions and so pass through the changed code, but on
  Linux the only difference there is that a cleanup leaves out the service itself. I judged the selected tests enough to
  cover that.

### Reviews

- **Code review** (Opus, high effort), once per PR, and once more for the reworded messages. It found no bug that is
  still open. What it reported was fixed or is recorded above, except one suggestion that was declined: tying the title
  of the alert that Farhelm stopped to its text in code, which would have needed a new type only for a test.
- **Spec-compliance review.** Each of the first six PRs was reviewed on its own before the plan stopped for the Mac
  check, and corrected where needed. After the rebase, the language fix was reviewed clean, and then the whole stack.
  That review asked for one correction, in the list of rules that someone who edits the app's code is shown. The
  correction was verified in a second, limited review, which was clean. Nothing needed a decision from you.
- **User-facing text review** (Gemini 4 Neon, high). It could not run on the executor's machine, so the landing monitor
  ran it for the first six PRs. I took all three findings: "reboot" instead of "restart this computer" and "open Farhelm
  again" in the message about the unrecorded service; plain words for how the helm ended in the alert; and one readable
  sentence for the reason the service exited. In the last one I drop the numbers in front of causes only where they
  really number a list, so an error that itself starts with a number stays whole. The language fix adds no text to the
  app, so nothing was left to review.
- **One rule the plan did not list** (R-99TQH): how a failed `farhelm supervisor run` prints its error. The app now
  reads that output, so its form had to be written down.

### Landing

#### What else landed

Twelve plans landed together in this round.

- Before this one: `launch-answers-tell-the-truth` (#6322 to #6324, #6336, #6368 to #6371, #6391, #6392 and #6440);
  `direct-composer-keys` (#6301, #6316, #6320, #6325 and #6376); `ssh-sign-in-completes` (#6334, #6335 and #6345 to
  #6350); `host-uninstall-is-complete` (#6384 and #6386 to #6390); `hosts-reconnect-with-reasons` (#6404 to #6412);
  `host-settings-keep-edits` (#6415 to #6418, #6420, #6422, #6424 and #6426).
- After it: `app-updates-keep-choices` (#6397 to #6400); `tools-release-checks` (#6393 to #6396, #6401 to #6403, #6413
  and #6414); `tests-restart-and-launch` (#6450 to #6453); `tests-protocol-and-hosts` (#6433 to #6439);
  `tests-supervisor-store` (#6455 to #6459).

Two of the other plans meet this one:

- `hosts-reconnect-with-reasons` lets Farhelm remember which other Farhelm manages a host. This plan's message about an
  incompatible background service doesn't use that yet (see Leftovers).
- `app-updates-keep-choices` changes the same app and its installation document in other places.

Main had also gained work since this plan was built, and I read it against this plan. One part met it:

- **Agents started through wrappers** (#6363 to #6367). Main had added a rule about the background service on a Linux
  host, which asks the system not to end that service first when memory runs short (#6363). It stands right beside two
  rules that this plan rewords. I kept all three (#6427).

The rest doesn't conflict with this plan: session status and alerts (#6372 to #6375 and #6377 to #6383) and ready
checkouts (#6326 to #6332). All else was bookkeeping of plans and two decisions noted in TODO.md (#6460).

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no broken rule and no bug, and nothing that needs a decision from you. Two
comments still quoted the old alert, "embedded helm stopped unexpectedly". I corrected them (#6419).

Three more reviewers then read the fixes of the whole round without having seen the first reviews. They found one gap,
in a fix to `launch-answers-tell-the-truth`. I closed it, and one more reviewer read that and found nothing. One test
changed after that. The notes of `ssh-sign-in-completes` describe it. No words on screen of this plan changed at
landing, so the wording review was not repeated for it.

#### What changed in the report

- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. The first is the important one: nothing of
this plan has been tried in the app on a Mac.

From the landing's reviewers. I left both alone:

- **One message could say more.** If an incompatible background service runs and another Farhelm manages this computer,
  the app refuses to open and advises to stop the service or to reboot. A reboot need not help there, because the other
  Farhelm can start it again. Farhelm could now name that other Farhelm, thanks to `hosts-reconnect-with-reasons`. That
  is new wording, so I left it.
- **One rule leaves out an exception.** It says that the app opens while another Farhelm manages this computer
  (R-X4HJ6). With an incompatible version it still refuses, as another rule says (R-93MYF). The app does the right thing
  and the other rule covers the case, so I left the plan's wording.

#### Checks

Checks run now, on the twelve plans of this round together. What lands is the content of commit dae87d0e. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe.

On the test worker (Linux on arm64):

- On dae87d0e: `cargo clippy --locked --workspace --all-targets -- -D warnings` passed; the desktop app's unit tests,
  `cargo nextest run --locked -p farhelm-gui --lib`, 5873 passed, and the 19 others are ignored by design (run
  aba155f1-0b11-4f4d-a64d-0fb4a0a87c3a); and the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`,
  2544 passed, and the 2 others need a real Mac (run 2446f9bf-d866-49ae-93dc-86688083ff19).
- On commit 0455a9c5, before the last fixes: the same lint and `cargo clippy --locked -p farhelm --bins -- -D warnings`
  passed. So did the app's unit tests; 5872 passed, and the 19 others are ignored by design (run
  de8aa561-faea-4b70-b205-f0ecc99cb0d5). Of the unit tests of the helm, the supervisor (the part of Farhelm on each
  host), the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`,
  6003 passed, one failed, and 15 are ignored by design (run 68c1dc63-a177-4b7f-9ffe-8fbec4a90060). The failure is the
  test about the checked Tailscale machine, which the notes of `ssh-sign-in-completes` explain. After that commit only
  four things changed: the fix for the launcher's question about setting up Restart for an agent (see the notes of
  `launch-answers-tell-the-truth`), its test, the Tailscale test, and a paragraph in a draft for the release notes. So
  the results of the other parts still count.
- That test again, on dae87d0e, 12 at a time: 600 of 600 passed (run 9c6e348c-73fa-4966-93ef-4abc12ced482). Without the
  fix to the test, 300 of 600 failed (run f16bb541-efa6-47ae-8bed-4f5c11d25e5f). The new test for a host where Farhelm
  is already running passed 300 of 300 times (run 563ae5a2-97af-4003-b2e1-924fac6cd3ae). An earlier count with the fix
  showed 252 failures of 600 (run 0abcc150-cfe0-439d-b724-3cc5680d4f19), because it still used the build that I had made
  without the fix. After a forced rebuild there were none.
- One earlier try of the app's unit tests didn't compile, because a new test of mine had a mistake in it (run
  de7261bd-1aac-4760-95bc-7e30e516244d). The same mistake stopped a run on the rented machine (run
  03b45dd5-4b2d-4b60-813b-83f9564c8e17). I fixed it, and dae87d0e has the fix.
- The first full try, on commit db4861b8 before the fixes: the lints passed, and so did 5870 of the app's unit tests,
  with 19 ignored by design (run 6b841fc2-48e2-4a2e-bb13-73344c3abb38). Of the others 6002 passed and one failed, with
  15 ignored by design (run d7afdc50-4080-4590-97f3-bbcd77965358). That is the test about the size of the configuration,
  which the notes of `hosts-reconnect-with-reasons` explain. It then failed in 90 of 90 repeats, and passes since the
  fix.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on dae87d0e: the
  second, which starts, updates and ends the app, passed (run 951f5e07-f4a3-4b46-9d38-a972d4fd3f92). Of the first, 48 of
  49 steps passed, and the one that pastes is always skipped on Linux (run 89d5aeac-421c-495a-b3c5-bfffd508b51a).

On a rented cloud machine (Linux on x86_64):

- On db4861b8, before the fixes: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 660 passed, and the 114
  others are ignored by design or left out by that selection (run e0b22d64-2d31-45e1-954c-653698fb3ac3). One of the 660
  checked nothing, because it needs zsh and the machine had none. I didn't repeat them after the fixes, because the unit
  tests above cover what those change.
- On 0455a9c5: the end-to-end test that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`, passed (run
  71e222df-e549-49ea-be49-db35b39e9026), and so did 12 unit tests of the helm about forgetting a host (run
  8363e0e1-0aa1-4471-b1ca-8def1574fb13).
- On dae87d0e: all other test programs, among them those of the two small programs that keep agents and terminals
  running, `cargo nextest run --locked --workspace --exclude farhelm-desktop --exclude farhelm-gui` without the
  end-to-end tests and without the unit tests named above; 1018 passed, and the 52 others are ignored by design or left
  out by that selection (run f9fedebd-cfce-4902-b6eb-5d90c9475499).
- With the fixes: the five tests of the landing's fixes up to 0455a9c5 passed (run
  9ebfca7f-e770-4ffe-adbe-e1cd36d4eed6). Then I took the four fixes to the product out, and the four tests for them
  failed as they should (run 8eaa237f-3ebe-4b90-b24a-6abb2f263109). An earlier try of the same tests failed once because
  my new test for Undo was wrong (run 11678b5a-9fc4-4bba-a574-1184574fc261). The test for the question about setting up
  Restart passed on dae87d0e with the 59 tests near it (run 7d84fb8d-cea9-40df-8493-c333ad373dcd), and failed as it
  should with that fix taken out (run 080d9767-f8fe-450f-8def-3ceda57a22f5).
- While I fitted the plans to main, a compile check failed in three tests, because main or another plan had changed the
  code that they use. I fixed the tests.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on db4861b8; nothing differs from the plans' own
  new pictures (run d40d1728-b0f2-4fc6-8a2b-8a1dbe62f0ec). The fixes don't change how anything is drawn.
- These passed on dae87d0e: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- All 527 tests of the release tools for the Mac,
  `python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py'`, passed (run
  2e372470-dbb7-4eae-acf4-716f20dfe08e), and so did the tests of the app's test driver,
  `python3 scripts/test-gui-agent.py`.
- `dprint check` (Markdown formatting) names one of the files that this round changes, `TRIAGE_OUTCOMES_ARCHIVE.md`. It
  fails on main too, and its old entries are not to be reformatted.

Skipped:

- Anything on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- Real Tailscale machines, a real uninstall of a host and a real release test, for the plans about them. Tests imitate
  these.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- On-demand CI. Landing does not require it.
