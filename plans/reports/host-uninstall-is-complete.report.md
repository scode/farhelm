# Uninstalling tells the truth and says what stays

## What this was about

Uninstalling Farhelm, from the computer you sit at (`farhelm uninstall`) or from a remote host (the host's menu in the
app), could say something untrue, give advice that can't work, or leave something behind without a word. Ten review
findings described such cases:

- **"Uninstall is incomplete" although nothing had been removed.** A refusal before the first removal step said so.
- **"Opening Farhelm starts it again" when the app was half gone.** The advice came after a removal that failed partway.
- **A second background service that didn't stop.** The refusal didn't say that the first one had already stopped.
- **A command that couldn't be pasted** when the path has accents: the `lsof` line that shows which program still uses
  Farhelm.
- **Kept data folders that weren't named.**
- **Advice to rerun an installer that refuses Linux.**
- **Hooks left in Grok and Antigravity.** If you let Farhelm set up its hooks in those agents, they stayed after an
  uninstall and kept calling a program that was gone. Nothing said where they are.
- **Errors in an agent's terminal** while Farhelm on a Mac was being uninstalled or replaced.
- **The wrong background service.** If a host's account also ran a second Farhelm, started by hand, and the app was
  connected to that one, uninstall could stop the host's own service without having checked its sessions, and leave the
  other one running from deleted files. This was found by reading the code, not by seeing it happen.
- **Tunnels that stayed open.** After uninstalling a host, the local ports of its tunnels stayed open on your computer.

On 2026-12-24 you decided to fix eight of them; for the messages, with the smallest correction that makes each one true.
The other two (the `lsof` command and the second service that didn't stop) were recorded without asking you, because
existing rules already required the behavior. You approved the new wording of the four rules about what uninstall keeps,
when uninstalling a host is refused, and its tunnels. The other rule texts follow from those decisions. One of them
wasn't in the plan: the rule for a Mac that is only a host (R-MD97T), changed together with its advice. You also
accepted that uninstall doesn't mention a Grok hook file in a custom Grok folder that only Farhelm's service knew about.
All ten findings are settled.

## Things you should know

- **Hook files are named, not deleted.** Another Farhelm on the same account may have written them. The message says
  which file or folder to delete.
- **Uninstalling a host now refuses when its service uses another data folder than the Farhelm the app is connected to,
  or when Farhelm can't tell.** The message names the data folders it knows and points to Remove, which takes the host
  off the list and changes nothing on it. A service file somebody wrote by hand without a data folder is refused too.
  Farhelm's own service files always name one.
- **One narrow gap stays, as you approved.** If the app is connected to a Farhelm started by hand, and the host's own
  service is just failing to start because that one already uses its data folder, the two can't be told apart for a
  moment. Uninstall can then go ahead and leave the Farhelm started by hand running from deleted files.
- **No uninstall of a real host was tried as a whole, Mac or Linux.** On a Mac, reading the service's data folder was
  checked for real: the landing monitor ran this plan's check script, which reads the folder of a throwaway background
  job, on two of GitHub's hosted Macs, macOS 15.8.3 and 26.7.3, and it passed on both. On Linux, the tests use a
  stand-in for the service manager.
- **This plan stopped once with two questions,** that Mac check and the review of on-screen wording. The landing monitor
  answered both on your behalf by running them, so nothing was waived.
- **On a Mac that is only a host,** `farhelm uninstall` in a session now points to the host's menu in the app. This case
  was added to one of the findings after you had decided it, and is settled with it.
- **On a Mac, agent hooks are silent while Farhelm is being removed or replaced, but not afterwards.** Once Farhelm is
  gone, an agent that is still running can still show an error, because the program its hooks call no longer exists. An
  existing installation gets the change with its next update. Antigravity still gets the empty answer it expects. Other
  commands still say why they didn't run.
- **Checkout folders and other custom data locations are still not named.** The preview says that custom locations stay
  untouched.

## Open questions and possible follow-ups

None of these needs an answer now.

- **The question the app asks before it sets up the Grok and Antigravity hooks** says that they quietly do nothing
  outside Farhelm. That stops being true once Farhelm is uninstalled. Left over because it was added to the finding
  after your decision, and there are two ways to fix it: say in the question that the hooks need Farhelm and should be
  deleted with it, or make the hooks end quietly when Farhelm is gone. It stays in the review feedback queue.
- **Advice in a sandbox or container host.** If `farhelm uninstall` is run there, its advice names the host's menu, and
  that menu has no Uninstall for these hosts. Left over because the plan prescribes this wording, and a sandbox or
  container is normally deleted as a whole rather than uninstalled.
- **Three older refusals of `farhelm uninstall` on a Mac** say that nothing was removed, but not to fix the problem and
  run uninstall again: when the app can't be opened, when the installation can't be checked again after you confirmed,
  and when the record of a background service can't be read. Left over because they were so before this plan, none of
  the ten findings is about them, and new wording would have needed another wording review.
- **Docs pages.** The pages about uninstalling don't name the data folders and hook files, and the page about tunnels
  doesn't say that removing or uninstalling a host closes them. Left over because plans don't edit docs pages. Notes for
  the next docs refresh are in place.

## The PRs

- [#6384](https://github.com/scode/farhelm/pull/6384/changes): a stopped or failed uninstall says what really happened.
- [#6386](https://github.com/scode/farhelm/pull/6386/changes): the printed commands, the kept folders and the Linux
  advice are usable.
- [#6387](https://github.com/scode/farhelm/pull/6387/changes): both uninstalls name the agent hooks they leave.
- [#6388](https://github.com/scode/farhelm/pull/6388/changes): agent hooks stay quiet while a Mac installation is
  replaced.
- [#6389](https://github.com/scode/farhelm/pull/6389/changes): a host is uninstalled only when its service is the
  connected one.
- [#6390](https://github.com/scode/farhelm/pull/6390/changes): uninstalling a host closes its tunnels.

## Checks run, reused and skipped

Run at the finished stack, and passed:

- The helm's tests of setup, uninstall, hosts, tunnels, configuration and environments,
  `cargo nextest run -p farhelm-helm --lib` with a filter on those names: 1074 passed (recorder run
  `f86f5d2d-9c23-4fc1-841c-0b532529d018`).
- The tests of `farhelm uninstall` and of the Mac forwarder in `cargo nextest run -p farhelm --bins`: 62 passed
  (`f732d8c0-c2ee-46ec-9eb3-0c81a27a9968`), and again with Rust backtraces on, as in CI
  (`a6c630d6-7433-400d-a253-2cf52e3e23b3`). The forwarder's process tests, `--test version_lock_forwarder`: 6 passed
  (`502cdf20-efcc-4195-8ecf-58305c39d783`).
- The installer's test script, `scripts/test-install-sh.sh`: 579 checks passed (`65dccbba-602c-440c-8b37-c884b6d50605`).
- `cargo clippy` with warnings as errors for the command line, protocol, supervisor and helm crates, `cargo fmt`,
  `scripts/check-test-sleeps.py`, `scripts/check-crate-layering.py`, `scripts/check-agents-md.py`,
  `scripts/spec-for check` and the release notes' format check.

Run just before that and reused, because the finished stack differs from what they covered only in three code comments,
and passed:

- The protocol tests, at commit `70ae343b` (423 passed, `5e374001-8ac1-4872-83b5-9c0d72251163`). One more is skipped by
  design: it doesn't test anything, but rewrites sample files when asked.
- The supervisor's tests of its agents, at the same commit (150, `5ea40fcf-d7bb-423c-92ea-8f128624f9c0`).
- The app's tests of its uninstall dialog, at the same commit (15, `49c22461-2905-4cc3-8ada-a99926ff743b`).
- A render of all the app's reference pictures, at commit `63a5e4b9`, before the list of pictures was updated with the
  two new ones (`212c77dd-dfb9-4e2b-ab55-60359242c3f5`). Only the uninstall question changed, light and dark, and only
  in the reworded sentence. The two new pictures are published.

Before the wording changes, parts of each fix were also switched off, 23 in all, to see its tests fail. All of them did.

Skipped:

- `scripts/test-uninstall.py`, which runs a real uninstall in a throwaway home folder, because it needs a Mac.
- The test against a real remote Mac (`remote_macos_setup_update_crash_recovery_and_uninstall`), which needs a Mac
  handed to it. It now also checks the reading of the data folder.
- The app's other tests and the browser tests, because no code of the app's window changed, only one sentence it shows.

## Review gate's outcome

- The code reviews (a fresh Opus reviewer at high effort for each PR) found two things a user could have noticed, and
  both are fixed. When the second of two background services didn't stop, the new sentence told you to open Farhelm to
  start the first one again, which usually reaches the other one; it now names the data folder. And the release note
  about agent hooks promised silence for longer than the change gives it. One more finding is the advice for sandboxes
  and containers above. The rest were about tests, comments and wording, and were taken.
- The spec-compliance reviews of the PRs found two pieces of advice that didn't work, and both are fixed: one refusal
  didn't say how to go on, and the advice on a Mac that is only a host sent you to a menu entry that is refused while
  that Mac also has Farhelm.app. Otherwise they asked for small corrections of rule texts, of a comment and of which
  rules apply to which module. Where that brought in new rules, a second review of the change was clean. A review of the
  whole stack was clean. It ran before the stack was moved to a newer main and before the wording changes below, which
  got a review of their own. No finding needed a decision from you.
- The review of on-screen wording was run by the landing monitor on `gemini-4-neon` at high effort, because Antigravity
  is signed out where I work. It made 15 findings, mostly about chained half-sentences, and all were taken, two of them
  with a change. The message after an uninstall now says "There was no data folder in the standard locations", not that
  none exists, because on a Mac uninstalling can itself create an empty one. And the refusal shown when Farhelm can't
  tell which data folder the service uses doesn't advise waiting a moment, because for a service file that names no
  folder waiting never helps.
- A fresh reviewer then read that wording change. It found a test that would have failed where Rust backtraces are
  switched on, as in CI, and a reference picture of the app that still had an old sentence. Both are fixed. A second
  spec-compliance review, of this change and the rules it brought in, was clean. After it I corrected three comments.

### Landing

#### What else landed

Twelve plans landed together in this round.

- Before this one: `launch-answers-tell-the-truth` (#6322 to #6324, #6336, #6368 to #6371, #6391, #6392 and #6440);
  `direct-composer-keys` (#6301, #6316, #6320, #6325 and #6376); `ssh-sign-in-completes` (#6334, #6335 and #6345 to
  #6350).
- After it: `hosts-reconnect-with-reasons` (#6404 to #6412); `host-settings-keep-edits` (#6415 to #6418, #6420, #6422,
  #6424 and #6426); `app-starts-and-explains` (#6419, #6421, #6423, #6425, #6427, #6428 and #6454);
  `app-updates-keep-choices` (#6397 to #6400); `tools-release-checks` (#6393 to #6396, #6401 to #6403, #6413 and #6414);
  `tests-restart-and-launch` (#6450 to #6453); `tests-protocol-and-hosts` (#6433 to #6439); `tests-supervisor-store`
  (#6455 to #6459).

Two of the other plans meet this one:

- `ssh-sign-in-completes` checks a Tailscale machine before it works on it. Uninstall uses that check together with this
  plan's own check of the background service.
- `host-settings-keep-edits` changes the uninstall dialog: if a session started launching while the question was open, a
  confirmed uninstall now says so in a dialog. That and this plan's refusals stand side by side.

Main had also gained work since this plan was built, and I read it against this plan. One part comes close: with the
work on session status, uninstalling a host is refused while Farhelm hasn't finished checking whether every agent there
has ended, and the message says to wait a moment and try again (#6378). That refusal and this plan's are both there. The
rest doesn't conflict with this plan: approval dialogs (#6280, #6291, #6300, #6306, #6319 and #6321), actions on several
sessions (#6308 to #6315, #6317 and #6318), closing terminal tabs (#6337 to #6344), launch templates (#6292 to #6299),
agents started through wrappers (#6358 to #6367) and ready checkouts (#6326 to #6332), and the other changes to session
status and alerts (#6372 to #6375, #6377 and #6379 to #6383). All else was bookkeeping of plans and two decisions noted
in TODO.md (#6460).

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no broken rule, no bug, and nothing that needs a decision from you. I changed
nothing in this plan, apart from merging lists that both sides had added to. The round's fixes in other plans had a
second review; none of them touches this plan's own code. The landing changed none of this plan's words on screen, so
the wording review was not repeated.

#### What changed in the report

- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. Two of the landing's reviewers pointed out
one limit that the report doesn't mention:

- **On a Mac, Farhelm reads the service's data folder from the output of a system tool (`launchctl print`) whose layout
  Apple doesn't document.** If a later macOS changes it, every uninstall of a connected Mac is refused, and **Remove**
  still works. It was read correctly on macOS 15.8.3 and 26.7.3. I left it because a refusal is the safe side and
  nothing is wrong today.

The landing's reviewers added no other leftover.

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
