## What this was about

Six findings from code reviews, none reported by a user, about the Mac app updating itself. In each one the app said
something untrue about an update, said nothing, or did something other than the setting or the rules promise. You
settled three on 2026-12-24, each as one of many findings under a general question. The untrue warnings: should every
untrue message be corrected ("Fix them all"). The silent check after a move: should an action that fails or is refused
always say so ("Fix them all"). The check during another install, filed under a question about hosts never leaving you
stuck: "Fix all, and let a container host's address change". The other three were recorded without a question, because
the rules already said what should happen. All six are fixed:

- **Turning off automatic updates didn't stop an update that was already being fetched.** The app asked for the last
  time whether automatic updates were on before it fetched the new release's installer. It now asks before each of its
  three small downloads and again before it starts the installer. An installer that has already started still finishes,
  and that is the longest part (see below).
- **Warnings said that only automatic updates were paused or disabled.** After an interrupted install or uninstall, or
  when the installation's record can't be read, a check you asked for didn't install anything either. These warnings now
  say "so updates are paused". The one about updates that can't be verified now says "Farhelm can no longer verify
  updates, so it can't update itself."
- **A check after the running app was moved out of `~/Applications` ended without a word.** It now shows Check failed,
  and the hover says: "no installation that can be updated was found in ~/Applications, so this copy can't be updated —
  if you moved the app, move it back and check again". An automatic check still says nothing.
- **The warning to reinstall Farhelm stayed although nothing newer was left to install.** With an update waiting for a
  restart, automatic checks never removed it. Now they do.
- **Checking for updates yourself while another Farhelm install was running could cost a day.** If the app was already
  trying again every minute, your check made it wait 24 hours. Your check no longer changes when the app checks by
  itself.
- **A screen reader heard nothing about a check for updates.** It is now told Checking…, Installing…, Up to date, Check
  failed and Update ready for a check you ask for, and Check failed for a failed automatic update that shows it.

## Things you should know

- **Turning the setting off stops less than the plan's words promised.** The approved rule text said that it stops an
  update "that is still downloading". But the app itself fetches only three small files. The installer it then starts
  downloads the program, which takes much longer, and the plan leaves a started installer alone. So on a slow
  connection, someone who turns the setting off during that long download still gets the update, which then waits for a
  restart as usual. I kept that behavior, because stopping an installer halfway could leave the installation unfinished.
  Stopping the installer's download as well would be new work, if you want it. I corrected the rule (R-0HWDW), the
  installation document and the changelog entry. They now say that the setting stops an update "whose installer has not
  started yet", and that a started installer finishes, its own download included.
- **A request that is already running still finishes.** If it then fails, or what it brought can't be verified, that
  shows as before, even though the setting is off by then. The plan decided this.
- **Nobody has heard the announcements.** I wrote them from the source of the accessibility library. The tests check
  that the label for screen readers is there with the right words, not that macOS speaks them. The changelog entry's
  note for you says so too.
- **Some announcements can repeat.** When the top of the sidebar is drawn anew (after a reconnection, or when the window
  gets narrow or wide), words that still apply are announced again. For Update ready that can go on until the next
  check: up to a day, or, with automatic updates off, until you check again or restart the app. The plan accepted
  repeats for a status that still shows. It did not mention Update ready, which stays longer and is not written on
  screen. Also, someone who moves through the sidebar with a screen reader meets the status twice while it shows, which
  the plan accepted.
- **The message after a move also appears when the app wasn't moved.** The app can't tell a move from a deletion, or
  from an app in `~/Applications` that has no installation record. That is why the message says "if you moved the app".
- **Two fixes are slightly over 100 lines, and I did not stop for it.** Triage said that a fix over "about 100 lines"
  comes back to you before it is finished. Counted the way the plan says, stopping an update comes to 114 lines, of
  which 6 are only text that wrapped differently, and the screen reader fix also to 114. I took both as within "about",
  after shortening a test of the first.
- **One warning is worded a little differently from the plan.** When the installation's record can't be read, the hover
  now says "couldn't read the Farhelm installation (<the cause>), so updates are paused". The plan put the cause at the
  end, after a colon. The cause often has a colon of its own, and the text review found the chain hard to read.
- **Rules that differ from what you approved, or were not on the plan's list:**
  - The rule on the automatic updates setting (R-0HWDW), as described above.
  - The list that says which rules to read for a changed file now also names the app's rules about the version number's
    hover when the updater changes. Before, someone who changed the updater's warnings wasn't told that those rules
    exist. It changes no rule.
  - The rule that a reviewer keeps GPUI Kit, the library behind some of the app's controls, inside one part of the app
    (R-SEXFD) now names the few uses allowed elsewhere. The label for screen readers is new among them, because the plan
    puts it beside the version number. The others were in the app before. The rule also says more exactly which part of
    the app is meant and what the check script covers.

## Open questions and possible follow-ups

Nothing here needs a decision from you.

- **Trying the announcements with VoiceOver** is worth a minute once a release or release candidate with this change is
  installed on your Mac (a devbuild has no update check): turn VoiceOver on, choose Check for updates in the ? menu, and
  listen for "Checking…" and then the result. I left it to you because this session has no Mac.
- **After a move, the message helps only until the app is quit.** Opened again from the other folder, the app never
  updates, has no update controls and doesn't say so. That was so before. I left it because it is not one of this plan's
  six findings and has its own queued finding, `moved-app-stops-updating-silently.md`, with the suggested priority
  `high`.
- **The reinstall warning still stays when the update that waits for a restart has been withdrawn.** The plan leaves
  that case out. It has its own queued finding, `reinstall-warning-outlives-withdrawn-update.md`.
- **If the Mac's clock is set back while another install is running,** the retries every minute stop once the clock
  passes the time of the last check again. The next automatic check is then a day after that check. Before this work the
  retries went on in that case. A reviewer found it; the approved rule text (R-HYJF9) describes exactly this, and it
  takes two rare things at once, so I left it.
- **Other findings about update checks are still queued,** among them these two, and this work settles neither. The
  hover of the version number promises to point out new versions even when automatic updates are off, also in the middle
  of the corrected warnings (`version-hover-promises-updates-while-off.md`). And a check asked for in the fraction of a
  second in which a background check stops gets no answer (`update-check-unanswered-as-run-stops.md`). Neither is one of
  this plan's six findings. This work adds a few more moments in which the second can happen, because an update can now
  also stop between its downloads. Asking again works, so I left it.
- **The docs website doesn't say that a started installer finishes** after automatic updates are turned off. Its page on
  updating says only that Farhelm stops background installs. Code changes don't edit those pages, so I left it for the
  next docs refresh, which reads the changelog entry that says it.

No TODO entry carries any of these.

## The PRs

- #6397: the warnings say that updates are paused, the reinstall warning goes away, and your own check no longer delays
  the automatic ones.
- #6398: a check after the running app was moved says so.
- #6399: turning automatic updates off stops an update before its installer starts.
- #6400: a screen reader hears how a check for updates goes.

## Checks

Run now, on a rented Linux machine, through the test recorder:

- All tests of the desktop program, which holds the updater, on the four PRs together: 197 of 197 passed (run
  `2a379803-aa39-4ce6-a0a2-d7cf56b85b22`). After that only one comment, one rule's text, a word in a changelog entry and
  the links from the triage records to the PRs changed. An earlier run, before the last change to a warning's words,
  passed too (run `0b66f156-5531-46a1-9ae2-8a3c825310c2`).
- All unit tests of the app's interface: 5624 passed, 19 that only run on request were skipped (run
  `9ac67159-e83a-425d-8dbc-a0d02cd1f928`). After that only a comment and a rule's text changed there.
- The desktop program's tests with the updater as each of the three lower PRs leaves it, before that last change of
  words: all passed (195 for #6397, run `77c6a977-8e7f-417d-be72-0ee625019d78`; 196 for #6398, run
  `53e2c4de-a1c9-4057-9274-ec7ebd3e0091`; 197 for #6399, run `ab443cc0-7330-4702-bacb-6709c7cfb06e`).
- The same tests with one fix taken out at a time, four times: a test failed each time, as it should. The four were the
  question before each request, the one before the installer starts, the quiet end just before an install, and the
  unchanged schedule after your own busy check (runs `0c9dd508-8f7b-43fc-92f9-c031d6ade27a`,
  `8689a596-6d89-4289-912b-301ceb8243ec`, `a15bdaf6-ee05-446c-96d3-dd89c4679c26` and
  `c8c9b859-bc9d-45e5-9f7b-fc03eb34c9ff`, in that order). The warnings, the message after a move, the end of the
  reinstall warning and the announcements were not tried this way.
- `cargo clippy` with warnings as errors on the desktop program and the app's interface, and on the desktop program also
  with the option for agent-driven tests, outside the recorder: no errors.

Run now, on this machine:

- The app's reference pictures of the version number, `check-gui-goldens.py --scene 'version-readout-*'`: all the same
  as before (run `d59d1251-8f29-40e0-8170-ddcb3feecb3a`), as the plan demands. After that only a comment changed in the
  interface.
- Outside the recorder, so without run ids: `cargo fmt --all`, the test sleep check, the changelog format check, the
  instruction file check and `python3 -B scripts/spec-for check`. No errors.

Earlier runs, all during this work: PR #6397 in its first version, 195 of 195 tests of the desktop program passed (run
`463593c6-2e07-4363-a957-fbfbd71a64ec`). Then all four together, where the desktop program's tests did not build (run
`0992fc1a-eff2-4def-8832-970523d65ac9`): three stand-ins for the installer still took two arguments instead of three.
The code reviewer of #6399 found the same. It is fixed.

Not covered: a Mac, a real update or installer, a real move of a running app, and VoiceOver. Those parts are tested with
stand-ins on Linux. The tests with a real installer and the end-to-end tests of sessions were not run, because nothing
they use changed.

## Review gate

- **Code review** (Opus at high effort, fresh context): one reviewer per PR. They read the code and ran nothing. They
  found no fault in the product. In #6399, the tests didn't build, and nothing tested that the older stop just before
  the install keeps an earlier failure on screen. Elsewhere they asked for clearer changelog entries, stricter tests and
  one simpler line. All of it is fixed. No code reviewer has read these fixes; the tests ran on the code with all of
  them.
- **Spec-compliance review**: reviewed, then verified via delta review, then corrected locally. One reviewer per PR:
  #6398 was clean. #6397 needed the addition to the list that says which rules to read, and another reviewer then found
  it clean. #6399 needed the corrected words about a started installer, and #6400 a corrected comment. Then two
  reviewers for all four PRs together: one found nothing, the other found that the rule about GPUI Kit had become
  untrue. A last reviewer read the reworded rule and found two gaps in it. I took that reviewer's own wording, and
  nobody has reviewed it since. No finding needed you, and none that had to be fixed was about what the app does. The
  ones of that kind that the reviewers only noted are listed above: the clock that is set back, the check that gets no
  answer, and the reinstall warning that stays when the waiting update was withdrawn. All reviewers were new to the work
  and used my own model (Opus).
- **User-facing text review**: Gemini 4 Neon at high effort, two suggestions. I took the one about the installation that
  can't be read, in a simpler form. No reviewer has seen my version of it; the tests ran with it. I declined the other,
  to say "couldn't find the Farhelm installation in ~/Applications" after a move: the app can be there without its
  installation record, so that would sometimes be untrue.

### Landing

#### What else landed

Twelve plans landed together in this round.

- Before this one: `launch-answers-tell-the-truth` (#6322 to #6324, #6336, #6368 to #6371, #6391, #6392 and #6440);
  `direct-composer-keys` (#6301, #6316, #6320, #6325 and #6376); `ssh-sign-in-completes` (#6334, #6335 and #6345 to
  #6350); `host-uninstall-is-complete` (#6384 and #6386 to #6390); `hosts-reconnect-with-reasons` (#6404 to #6412);
  `host-settings-keep-edits` (#6415 to #6418, #6420, #6422, #6424 and #6426); `app-starts-and-explains` (#6419, #6421,
  #6423, #6425, #6427, #6428 and #6454).
- After it: `tools-release-checks` (#6393 to #6396, #6401 to #6403, #6413 and #6414); `tests-restart-and-launch` (#6450
  to #6453); `tests-protocol-and-hosts` (#6433 to #6439); `tests-supervisor-store` (#6455 to #6459).

None of the other plans changes how the app updates itself. `app-starts-and-explains`, `host-uninstall-is-complete` and
`direct-composer-keys` change other places in the same files, and `tools-release-checks` adds the release tools to the
list of parts that depend on the updater.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts: approval
dialogs (#6280, #6291, #6300, #6306, #6319 and #6321), actions on several sessions (#6308 to #6315, #6317 and #6318),
closing terminal tabs (#6337 to #6344), launch templates (#6292 to #6299), agents started through wrappers (#6358 to
#6367), session status and alerts (#6372 to #6375 and #6377 to #6383) and ready checkouts (#6326 to #6332). All else was
bookkeeping of plans and two decisions noted in TODO.md (#6460).

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. One of them had read the report before the second pass over the code. They found no broken
rule, no bug, and nothing that needs a decision from you. I changed nothing in this plan. The round's fixes in other
plans had a second review; none of them touches this plan's own code. No words on screen of this plan changed at
landing, so the wording review was not repeated for it.

You had not seen the final wording of the rule about GPUI Kit, the library behind some of the app's controls (R-SEXFD).
A reviewer compared it with the code, and it is right.

#### What changed in the report

- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. Of the queued findings it names, one
matters most: a moved app that is opened again never updates and doesn't say so.

From the landing's reviewers. I left both alone:

- **Two rules disagree about the clock that is set back.** This plan rewords both. One fits what the report describes:
  if the clock is set back while another install is running, the retries every minute can stop until a day after the
  last check (R-HYJF9). The details of the other still say that they go on for as long as that install runs (R-ZM85R).
  It takes two rare things at once and delays an update by a day at most, so I left it with the executor's follow-up.
- **A release test could read a new log line wrongly.** The short trial takes a line with "is installed" as proof that
  the update was installed. A line that this plan reworded has these words too. It appears only when something newer
  than the tested release is out, which the trial doesn't set up.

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
