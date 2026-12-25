# Signing in to a host over SSH completes

## What this was about

Farhelm signs in to remote hosts with your own SSH. Ten review findings described cases where that sign-in, or the work
right after it, failed without need, acted on the wrong machine or said something unhelpful:

- **Tailscale's browser check was hidden.** Tailscale can ask you to confirm an SSH connection in the browser. It sends
  a link and waits. Farhelm showed nothing, and the sign-in timed out.
- **A jump host failed with some shells.** When your shell's startup file replaced `PATH`, every sign-in through a jump
  host failed.
- **A late answer didn't count.** A password typed just before the question's two minutes ended left SSH no time to
  finish. SSH now gets at least its ordinary time after an answer: 20 seconds for sessions, 15 for setup.
- **Two sign-ins to one machine.** The second one gave up with an internal message about a deadline. It still gives up,
  but now says that another sign-in hasn't finished and, if its prompt is still open, to finish or cancel that first.
- **A failed setup sign-in hid the reason.** It left out part of what SSH printed, and why a login that succeeded left
  no usable connection.
- **SSH config blocks made for a tunnel** (`SessionType none`, `StdinNull yes` or `ForkAfterAuthentication yes`) kept
  the host from connecting.
- **Setup and Update could switch machines.** With Tailscale, every step looked the host's name up again. If the name
  moved, part of the work went to another machine.
- **A new host with its own alias was refused** when its address was the same as another host's alias. A new host
  without an alias of its own is still refused then, but now before Farhelm contacts the machine.
- **Errors named the SSH address** of a host that has an alias, in the app and to agents. Farhelm's sentences about a
  version mismatch and about a container's host now use the alias. SSH's own words can still show the address, and so
  can the error that lists the machines a Tailscale name matches.
- **A stopped upload lost its reason.** When a container host's SSH session limit stopped an upload and then its cleanup
  too, the message no longer named the limit. Another change had already fixed this; here it only gets its test.

On 2026-12-24 you decided that adding, updating, removing and resuming a host never leave you stuck, that failures are
explained where you are looking, and that Farhelm doesn't act on a machine it did not check. You also decided to show
the Tailscale link and say that the host sent it, and to accept that SSH's own words can show an address. You approved
the new texts of the six rules that needed it. Two of them gained a few sentences since; see "Things you should know".

All ten findings are settled.

The work was finished once before and then stopped, because the required review of on-screen wording couldn't run on the
machine it was built on. The landing monitor answered that on your behalf: it ran the review itself and handed over six
findings. This round applied them and moved the PRs onto main as of 2026-12-25.

## Things you should know

- **The browser check.** The sign-in dialog shows the whole link with **Open link** and **Cancel**, and waits up to two
  minutes. Farhelm can't see when you approve the link, so the extra time after a late answer doesn't apply here: an
  approval in the last seconds can still be cut off, and the host then waits until you press **Sign in**. Farhelm can't
  tell a connection check from another Tailscale link, such as one that adds a device to your network. So the dialog
  says that the host sent the link, and to approve it only if Tailscale asks about this SSH connection.
- **It wasn't tried against a real Tailscale check.** The tests use Tailscale's wording as known from public reports.
  Farhelm looks only for an address at `login.tailscale.com` in a finished line. If Tailscale sent the link without
  ending the line, the dialog wouldn't open and the sign-in would time out as before.
- **At least two kinds of check still time out as before.** One is a check from a self-hosted Tailscale control server,
  whose links are at another address; the approved rule accepts that. The other, which wasn't tried, is probably a check
  that a jump host itself asks for: SSH may throw away what the connection to the jump host prints, and then Farhelm
  never sees the link.
- **Several links share one time limit.** If the host sends another link, the dialog shows the new one, with what is
  left of the first one's two minutes. Otherwise a host that keeps sending links could hold the sign-in open for good.
- **Sign-in ignores `LogLevel` in your SSH config.** Farhelm always signs in at `INFO`, because a quieter level would
  hide Tailscale's link. So a `DEBUG` there no longer has an effect on sign-in, and with `ERROR`, more of SSH's own
  lines compete for the two that an error shows. Nothing changes for Farhelm's other SSH commands: most follow your
  config, and those for containers and for building sandboxes already set their own level.
- **Changing the address of a host with containers shows the check too.** That feature reached main while this plan
  waited. It signs in the same way, so it gets the link, the new messages and, after an answer, the extra time without
  code of its own.
- **Farhelm now needs OpenSSH 8.7 or newer on the computer it runs on** to connect to remote hosts. Every system Farhelm
  supports has it.
- **A Tailscale host that changed after Farhelm checked it and before the work started** is refused before anything is
  changed on it. That covers its address, its SSH keys and the network path, so a changed path alone is also refused.
  The message says to choose **Re-run** or **Update**. A host you were adding stays in the list.
- **The connection for sessions still finds the machine for itself.** Farhelm uses one SSH connection for setup and
  Update and another for sessions, and it checks the second one at the end of the work. If it reached another machine
  than setup or Update used, the run fails and says to check the host's destination in Host settings and choose
  **Retry**. The host stays connected to the machine it reached, as the approved rule says. On a first setup, Farhelm
  has then also recorded that machine as this host. So once you correct the destination, it asks whether to adopt the
  right machine as a new installation.
- **The app gives up on a setup sign-in after 165 seconds instead of 150** if the helm never says how it ended.
  Otherwise it could have given up just before a late answer succeeded.
- **An alias change** reaches an error that is already shown for a host only with the next connection attempt.
- **Two rule texts say more than the ones you approved.** The rule about sign-in questions now also says that a further
  Tailscale link gets only what is left of the first one's two minutes (R-REZPK). The rule about aliases lists more
  places that already showed the address: the expanded rail, the header of a host's actions menu, and the dialogs for
  removing a host or refusing that. It also says that an error already shown keeps the old name until the next attempt
  (R-SD8RV). The spec-compliance review found that neither addition weakens what you approved. Smaller rules behind
  these changed too, without needing your approval.

## Open questions and possible follow-ups

None of these needs an answer now.

- **Slow sign-ins at the end of setup or Update.** The last step waits 30 seconds for Farhelm on the host to answer. A
  rule says that this time starts once sign-in has finished, but it starts when the sign-in question closes. If SSH is
  slow after your answer, less of it is left, and the run can fail although the host is fine (R-SWJ9D). Left over
  because it was so before this plan, and none of the ten findings is about it.
- **A setup that finds Farhelm already running on a Tailscale host** doesn't check that the connection for sessions
  reached the same machine. If the name moved in between, setup still ends as completed. Usually the host itself then
  shows that it reached another installation, because setup recorded which one it found, and asks whether to adopt it.
  But if the Farhelm it found speaks another protocol version or reports no identity, nothing was recorded, and the host
  can end up on the other machine without a word. Nothing is installed on either. The rule you approved doesn't mention
  this exception (R-HG9BC). Left over because the plan covers only work that changes the machine.
- **The advice about the sessions connection gets an old ending.** Every failed step of a setup or Update starts with a
  step number and ends with "rerun provisioning to continue", which names no button. So the new sentence that says to
  choose **Retry** is followed by those words. Left over because those added words are older than this plan, apply to
  all such failures, and already have their own entry in the review feedback queue
  (`failed-setup-text-doubled-and-coded.md`).
- **One older message names a container host by a number.** If deleting a recipe can't clean up its images on a
  container host, the error names that host by Farhelm's internal number, not by its name or alias. Left over because it
  is older than this plan, shows no address, and the host may no longer be in the list then, so it needs its own small
  decision about what to say.
- **Docs pages.** Two pages list what SSH can ask during sign-in and don't have Tailscale's browser check. Both also say
  that an alias replaces the address everywhere except in the host's details. Left over because plans don't edit docs
  pages; the next docs refresh should.

## The PRs

- [#6334](https://github.com/scode/farhelm/pull/6334/changes): a failed or waiting sign-in says why, and a late answer
  gets time to work.
- [#6335](https://github.com/scode/farhelm/pull/6335/changes): hosts with SSH config made for a tunnel connect.
- [#6345](https://github.com/scode/farhelm/pull/6345/changes): jump hosts work whatever the shell does to `PATH`.
- [#6346](https://github.com/scode/farhelm/pull/6346/changes): Tailscale's browser check is shown.
- [#6347](https://github.com/scode/farhelm/pull/6347/changes): setup and Update stay on the Tailscale machine that was
  checked.
- [#6348](https://github.com/scode/farhelm/pull/6348/changes): a new host with its own alias can be added.
- [#6349](https://github.com/scode/farhelm/pull/6349/changes): Farhelm's own errors name a host by its alias.
- [#6350](https://github.com/scode/farhelm/pull/6350/changes): a test that a failed upload still names the session
  limit.

## Checks run, reused and skipped

Run in this round, on top of main as of 2026-12-25. The app's tests and the reference pictures ran before the last small
changes, the others on the PRs as they are now:

- The helm's unit tests, `cargo nextest run -p farhelm-helm --lib`: 2514 passed, 2 skipped (recorder run
  `74f869cf-8a6f-4b42-bece-690568b62960`). The two skipped ones need a real remote Mac. An earlier run this round
  (`bee6ac2e-e292-4a36-ab9b-b0e6c1a7efeb`) didn't compile: a test that had reached main meanwhile used a function this
  plan changed. That is fixed in #6349.
- Three of those tests need a built Farhelm program. The machine they ran on had none, so they returned at once without
  testing anything, although they count as passed above. They were run again with one, and passed
  (`657f08e1-77f2-4f0f-b479-58151d8a8adf`). One sets up and updates a host over real SSH to the same machine while a
  session keeps running, one does so without SSH, and one stops a running terminal at uninstall.
- The desktop app's tests of sign-in and hosts, `cargo nextest run -p farhelm-gui` with a filter on those two names: 497
  passed (`2607e62e-a653-477b-9469-d4f1936a1ea8`). After it and the picture check below, only a test, two release notes
  and one message changed: the one about another unfinished SSH sign-in, which now says "to the same machine". No
  picture shows that message.
- `cargo clippy` with warnings as errors for the command line, protocol, helm and app crates, `cargo fmt`,
  `scripts/check-test-sleeps.py`, `scripts/spec-for check` and `releasing/check-changelog.py format`: all clean.
- All reference pictures of the app compared, `scripts/check-gui-goldens.py`, not run through the recorder: every one
  matches. The only new pictures are the two, light and dark, of the dialog with the browser-check link, which were
  looked at when they were added.

Reused from before the move: parts of each PR's fix were switched off, to see its tests fail. Every one of those tests
failed, as it should (`28f495f3-ec50-4c8e-8171-3f0f0eba8e6c` and `17cfa506-c76d-4e0e-8c5d-6f2557ee8ed6` are the last of
these runs). The move changed neither those fixes nor their tests, apart from the reworded sentences.

Skipped:

- A sign-in to a real Tailscale host that wants a browser check, and a setup over real Tailscale. The plan asked for
  tests with stand-ins for `ssh` and Tailscale, and a real check needs a network set up to ask for one.
- Trying the dialog by hand on a Mac. The tests press the real buttons and keys in the app's own test window.
- The check that sets up and updates a CentOS container over real SSH (`scripts/test-provision-centos.sh`). The setup
  test over real SSH named above runs the same code of this plan. What the CentOS check adds is a host with another
  Linux distribution, which nothing here depends on. It is one of the release checks, so it runs before the next
  release.
- The desktop app's end-to-end run (`scripts/gui-e2e-smoke.py`), which presses **Update**, **Re-run** and **Uninstall**
  on stand-in hosts. This plan changes nothing about those buttons, only messages and one more kind of sign-in question,
  which the app's own tests cover.
- The installer tests, because the plan doesn't touch the installer.

## Review gate's outcome

- The code reviews (a fresh Opus reviewer at high effort for each PR) found four things a user could have noticed, and
  all are fixed. The app could give up on a setup sign-in just before the helm had its result. A host that keeps sending
  links could have held a sign-in open for good. When the machine reached by the sessions connection refused it, the
  message blamed the machine that had been checked. And the release note of the alias fix claimed more than it does for
  containers. The other findings were about tests, comments and wording. All were taken. The fixes were tested, but not
  sent through another code review.
- One more such review looked at what the move to the newer main changed. It found the test that didn't compile and a
  release note that still described an old message. Both are fixed.
- The spec-compliance review of the whole stack was run again after the move and the rewording, and found nothing to
  correct. After it, only that test, that message and the two release notes changed. They were checked without another
  review. The earlier reviews of single PRs had asked for small corrections of rule texts and of which rules apply to
  which module; all were made. No finding needed a decision from you.
- The review of on-screen wording was run by the landing monitor on `gemini-4-neon` at high effort, over all eight PRs
  as they were before the move. All six findings were taken: the message about another unfinished sign-in, the two about
  a Tailscale host that changed before setup or Update, the one about the connection for sessions, the start of the
  error when Tailscale access can't be prepared, and the one about a character in the path of Farhelm's state folder
  that SSH can't handle. One differs from the suggested words: the message about another sign-in says "to the same
  machine" instead of "to this host", because that sign-in can belong to another entry in the list. The review wasn't
  run again for that, since the answer had set this condition.

### Landing

#### What else landed

Twelve plans landed together in this round.

- Before this one: `launch-answers-tell-the-truth` (#6322 to #6324, #6336, #6368 to #6371, #6391, #6392 and #6440);
  `direct-composer-keys` (#6301, #6316, #6320, #6325 and #6376).
- After it: `host-uninstall-is-complete` (#6384 and #6386 to #6390); `hosts-reconnect-with-reasons` (#6404 to #6412);
  `host-settings-keep-edits` (#6415 to #6418, #6420, #6422, #6424 and #6426); `app-starts-and-explains` (#6419, #6421,
  #6423, #6425, #6427, #6428 and #6454); `app-updates-keep-choices` (#6397 to #6400); `tools-release-checks` (#6393 to
  #6396, #6401 to #6403, #6413 and #6414); `tests-restart-and-launch` (#6450 to #6453); `tests-protocol-and-hosts`
  (#6433 to #6439); `tests-supervisor-store` (#6455 to #6459).

Three of the other plans meet this one:

- `hosts-reconnect-with-reasons` changes the advice for a host on another version. The advice now names the host by its
  alias, as this plan wants, and also names the other Farhelm that manages it (#6412). It also connects a second time to
  a host that is too old to know a new option. The check of which machine answered covers that connection too.
- `host-settings-keep-edits` words the refusals of setup and Update by kind of host. I merged that with this plan's
  check of the machine by hand (#6415), with both kept.
- `host-uninstall-is-complete` checks which background service it removes. It uses the machine that was checked, as this
  plan's setup and Update do.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts: the chat
view and its messages (#6246, #6248, #6252, #6269, #6271, #6275, #6278 and #6279), approval dialogs (#6280, #6291,
#6300, #6306, #6319 and #6321), actions on several sessions (#6308 to #6315, #6317 and #6318), closing terminal tabs
(#6337 to #6344), launch templates (#6292 to #6299), agents started through wrappers (#6358 to #6367), session status
and alerts (#6372 to #6375 and #6377 to #6383), ready checkouts (#6326 to #6332) and a record of a flaky test (#6385).
All else was bookkeeping of plans and two decisions noted in TODO.md (#6460).

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found one place where the code didn't do what the rule you approved says. The report
names it as a follow-up:

- **A setup that finds Farhelm already running on a Tailscale host** didn't check that the connection for sessions
  reached the same machine. If the name moved in between, setup could end as completed while the host was connected to a
  machine that nobody had checked. The rule has no such exception, so I fixed the code instead of asking you for one
  (#6347). Such a setup now waits for that connection and compares the machine. A new test fails without the fix.

One of the plan's own tests could fail by chance, and did once in the landing's runs. It is the test that setup and
Update stay on the machine that was checked. Saving a new host makes Farhelm connect to it again. In the test, the
pretended installation could be over before that connection was, and the run then took it for the one it was waiting
for. The test now lets that connection finish first (#6347). I checked this by repeating the test, not with another
review; the numbers are under Checks.

Three more reviewers then read the fixes of the whole round without having seen the first reviews. They found one gap,
in a fix to `launch-answers-tell-the-truth`. I closed it, and one more reviewer read that and found nothing. The test
above changed after that. The advice for a host on another version now joins this plan's words with those of
`hosts-reconnect-with-reasons`, so I had the wording review look at it. It suggested rewriting all of the advice, for
example "Update Farhelm on" instead of "update the farhelm binary on", and separate sentences instead of semicolons. I
left it as it is: these words are mostly older than both plans, and other messages take the advice up in the middle of a
sentence, so changing it is work of its own.

#### What changed in the report

- The follow-up "A setup that finds Farhelm already running on a Tailscale host" is settled, as described above. This
  has a price: such a setup used to end as completed at once. Now it fails when the connection for sessions needs a
  sign-in first, or doesn't come up within 30 seconds, as a setup that installs Farhelm already did. Nothing on the host
  has changed then. If the message says that a sign-in is needed, choose **Sign in** first, then **Re-run**. The failure
  for a sign-in has no test of its own on this path. I left that because the check is the same one that a setup that
  installs Farhelm uses.
- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's other follow-ups still stand, with the reasons given in the report.

From the landing. I left these alone:

- **What made that test fail could happen in the app too, but hardly will.** An installation would have to be over
  within the few milliseconds in which Farhelm connects to the host again. Setup would then end as completed on a
  connection to the right machine, without checking the next one. It was so before, and a real installation takes
  seconds.
- **A failed run could name the wrong reason.** If the connection is made again in the instant in which setup or Update
  looks at it, the run could say that it reached another machine when it had failed for a different reason. It would
  have failed either way. Nobody has seen it, so I left it.
- **A failed setup of a new host can later turn into a completed one without the check.** If Farhelm looks at that host
  again and finds itself running there, it marks the failed setup as completed, and doesn't compare the machine. I left
  it because it is older than this plan and happens outside the setup run.
- **Two rules could say a little more.** The one about a new host without an alias doesn't name this computer's own name
  in its short form, only in its details (R-NDRWS). I left it because you approved that wording and the details are
  right. The one about a sign-in question that opens at startup speaks of an answer field, which Tailscale's link
  doesn't have (R-2A0B1). I left it because the security-key notice already had the same gap before this plan, and
  another rule says correctly that such a notice starts on Cancel (R-DJG9G).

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
