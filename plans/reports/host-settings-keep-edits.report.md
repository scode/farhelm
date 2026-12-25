### What this was about

Twelve review findings about Host settings, the Hosts panel and the messages about a host that needs attention. Most
were messages that said something untrue or gave advice that can't work. In two, an action was refused without telling
you where you were looking. The other three were a missing unsaved dot, an old address sent again, and a button that
took a click too early. They were found by reading the code; nobody reported them.

- **Permission help.** With "Run farhelm commands without asking" on, the text under "Manage sessions on this host
  without asking" still said that agents must ask.
- **Unsaved address.** Closing Host settings asked about an unsaved address or alias, but the sidebar showed no unsaved
  dot for that section.
- **Address saved without a change.** Pressing Save on an SSH address you hadn't edited sent the old address again. That
  could undo an earlier change that was still waiting for the host. Now it closes the field and sends nothing.
- **Zero hosts.** If the list of hosts couldn't be read at startup, the heading said there were 0. Now it shows no
  number.
- **Two entries for one machine.** If a new address led back to the computer Farhelm runs on, the advice was to remove
  that computer, which has no Remove. For a sandbox or container, removing it would have deleted it. Now the advice is
  to remove the new entry or change its address.
- **Advice for sandboxes and containers.** When one reported a changed, missing or duplicate host ID, the advice named
  an SSH destination, saved credentials or tunnels, which it doesn't have. Now it names only what that kind of host has:
  Adopt, Retry, and **Delete sandbox** or **Delete container**.
- **First connection.** If a new host connected while its settings were open, Credentials and Tunnels said that the host
  had been replaced.
- **Discard on Credentials.** A Discard button that had only just appeared could take a click meant for something else.
- **Closing right after a switch.** If you closed Host settings right after changing a permission, Tailscale or the icon
  and the change was then refused, only a line in Hosts said so.
- **Uninstall during a launch.** If a session started launching while the uninstall question was open, confirming closed
  the question as if the uninstall had begun. Only a line in Hosts said otherwise.
- **Waking a host.** If a launch woke a suspended host that then needed an update, a sign-in or a decision about its
  identity, the launcher said to wait for it to reconnect.
- **Session on an unreachable host.** The card over it said that the session was still running there, even if it had
  ended or its sandbox was being deleted.

During triage you decided to fix all twelve: each message with the smallest correction that makes it true, and a refused
action reported where the user acted. The Discard fix follows your decision to go with the council on stray input. For
two entries that share a machine, your decision was about this computer. The plan added sandboxes and containers,
because removing one deletes it. On 2026-12-24 you also approved the new wording of five rules. All twelve are fixed,
with the limits below.

### Things you should know

- **Closing Host settings can now take a moment.** If a permission, Tailscale or icon change is still being saved, the
  dialog stays open and closes by itself once the change is saved. For Tailscale that can take several seconds. If
  something else is unsaved, the dialog asks about that first. Clicking or typing anything else cancels the close. If
  the change is refused, the dialog shows it and scrolls to the reason. Saving an address, a folder, credentials or
  tunnels works as before: the dialog stays and you close it again. Holding the dialog, rather than posting a notice,
  was the plan's choice.
- **I also changed messages of the helm, although the plan said that only the desktop app changes.** When Farhelm
  refuses to set up or update a host because another entry already holds the same machine, it gave the same wrong advice
  as the app. Those messages now follow what each kind of host can do. When a session action is refused for that reason,
  the message now sends the user to Hosts instead. As your triage decision asked, the plan changes the rule about two
  entries for one machine, and leaving these messages would have made the new rule untrue for them (R-JWFRY). Changing
  them was my decision.
- **Other helm messages still name an SSH destination for sandboxes and containers.** They do so when a session action,
  a setup or an update is refused because the host's ID changed or is missing. The plan left them alone because it read
  the finding as being about the app's own words. The review queue already had an item for the session actions
  (`helm-refusal-names-destination-of-environments.md`). I brought it up to date, so that it now covers all of these
  messages and nothing that is fixed.
- **In one case Hosts gives no advice.** If this computer turns out to be the same machine as a sandbox or container
  entry, there is nothing safe to suggest: this computer can't be removed, and removing the other one deletes it. Hosts
  names the other entry and says no more. The plan decided this.
- **The launcher says only that a woken host may need you.** One sentence covers every such state and points to Hosts,
  which has the advice for each. An older host may be updating by itself at that moment, and then trying again a little
  later is enough. The plan chose this.
- **The card over a session on a missing sandbox still says that Farhelm keeps trying to reconnect.** If a sandbox was
  deleted outside Farhelm, the advice to delete its host stays in the small print below. Someone who overlooks it may
  wait for a sandbox that won't come back. You had asked to move the advice up if that was cheap. The plan judged that
  it isn't: the app gets it only as free text, so moving it would need a change in the helm.
- **I narrowed one of the five wordings you approved.** The rule about a host that reports a different ID said that
  Hosts and the session card word the choice by kind of host. It now says that only of the advice under a host's row in
  Hosts and on that card, because the helm messages described above, some of which Hosts shows too, still differ
  (R-NEN0F). The app's own advice follows the wording you approved.
- **I changed rules beyond what the plan listed.** Two got new text, one that the plan changes got an extra sentence,
  and one only moved. Apart from the help of **Resume host** in the first bullet, none of this changes what the app does
  beyond the fixes above.
  - The card over a session on a suspended host promises that the session will continue only for one that was running,
    waiting or idle when last seen. For any other it says just that the host is suspended (R-HBM0E). The old rule
    promised it for every session. The help of **Resume host** made the same promise, so I changed that too. For a
    stopped container it now says only that the host starts again.
  - A launch that wakes a host which then needs you ends at once and points to Hosts (R-6J06Y). That it ends at once is
    not new, but the rule didn't say it.
  - The rule for two entries that share a machine now also says what the messages about setup and Update ask for once
    the other entry is gone (R-JWFRY). The plan listed the rule, but not this sentence.
  - The rule about what Farhelm says when this computer's own supervisor isn't running moved to another spec file, word
    for word, so that reviews of the session card's code see it too (R-PJQMQ).

### Open questions and possible follow-ups

Nothing here needs a decision from you now.

- **The app's own Settings may have the scrolling problem I fixed in Host settings.** If the page is taller than the
  window and a switch far up is refused after you press Close, the dialog scrolls to it, but moving the focus in the
  same moment can scroll it away again. You then don't see why the dialog stayed open. A reviewer found this in Host
  settings. The code of Settings has the same pattern, but I didn't try it there. I left it because Settings isn't part
  of this plan. It would be a small fix, and it is recorded only here.

### The PRs

- [#6415](https://github.com/scode/farhelm/pull/6415/changes): the permission help, the unsaved dot, the unedited
  address, the zero hosts and the advice for two entries that share a machine.
- [#6416](https://github.com/scode/farhelm/pull/6416/changes): words the advice for a changed, missing or duplicate host
  ID, and the help of **Adopt**, by kind of host.
- [#6417](https://github.com/scode/farhelm/pull/6417/changes): Credentials and Tunnels say that a host connected for the
  first time, not that it was replaced.
- [#6418](https://github.com/scode/farhelm/pull/6418/changes): Discard on Credentials acts only once it has been on
  screen.
- [#6420](https://github.com/scode/farhelm/pull/6420/changes): closing Host settings waits for a switch or the icon to
  be saved.
- [#6422](https://github.com/scode/farhelm/pull/6422/changes): a dialog says when a launch stops a confirmed uninstall.
- [#6424](https://github.com/scode/farhelm/pull/6424/changes): the launcher points to **Hosts** when a woken host needs
  you.
- [#6426](https://github.com/scode/farhelm/pull/6426/changes): the card over a session on an unreachable host claims
  only what is known.

### Checks

Run now, on a Linux test machine:

- The app's tests of Hosts, Host settings, the launcher, Settings, the session list and the session view, and the helm's
  tests of host setup, session refusals and host identity: 3,590 passed on the final code
  (`cargo nextest run -p farhelm-gui -p farhelm-helm` over that selection, run b945d24e-4441-4a01-a293-bd72f0fbc632).
- The lint check with warnings as errors on the final code: clean
  (`cargo clippy -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings`).
- Each PR also compiles without the ones above it, tests included
  (`cargo check -p farhelm-helm -p farhelm-gui --tests`). That ran before the wording review's four small corrections.

Run now, on the development machine:

- The desktop app's reference pictures: all match on the final code (`scripts/check-gui-goldens.py`, run
  e1b3d815-1662-4234-9d62-127f61df59ea). The cards over an unavailable session changed as intended. I looked at the new
  pictures and published them.
- The source checks for formatting, changelog fragments, test delays, instruction files and the spec tree: clean
  (`cargo fmt`, `releasing/check-changelog.py format`, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`,
  `scripts/spec-for check`).

Failed on the way: one test, a check of the scrolling after a refused close that I had extended to see whether a
reviewer's finding was real. It was, and I fixed it. A few earlier runs failed on mistakes in my own new tests, or did
not compile. All of that is covered by the final run.

Reused: nothing from before this plan.

Skipped:

- A real sandbox, container or remote host: none was used. The tests feed the app the host states that the helm would
  send.
- The end-to-end suite and the rest of the helm's tests: the tests above cover the changed behavior directly.

### Reviews

- Code review: one fresh reviewer per PR. All findings are fixed. The serious ones were in the last PR: some test code
  didn't compile, and the reference pictures hadn't been updated. The others included the scrolling problem named under
  Checks.
- Spec-compliance review: every PR was reviewed, then the whole stack. The findings were about messages that still
  contradicted a rule, mostly the helm's, and about rule text, tests and history entries that were missing. All are
  fixed. The review of the whole stack asked for one correction to a rule's wording, which I made. After that I changed
  only words: that one, the four from the wording review, and the PR numbers in the triage archive.
- Rules beyond what you approved: these are the ones named under "Things you should know". I judged that none had to go
  back to you, because they describe what the fixes you approved do, or what Farhelm already did.
- User-facing text review: six findings, four taken. Two make the new sentences clearer: the permission help, and the
  advice for a sandbox or container with a changed ID, which now says "choose Delete sandbox" and no longer calls that
  removing the host. The third corrects the advice after a first connection on Credentials, which still spoke of "the
  current host". The fourth is the help of **Resume host** for a stopped container. I left two. One asked for "will keep
  trying to reconnect", but the plan chose "keeps trying" so as not to promise anything. The other wanted to reword a
  helm refusal's opening, which is older and matches the messages around it.

### Landing

#### What else landed

Twelve plans landed together in this round.

- Before this one: `launch-answers-tell-the-truth` (#6322 to #6324, #6336, #6368 to #6371, #6391, #6392 and #6440);
  `direct-composer-keys` (#6301, #6316, #6320, #6325 and #6376); `ssh-sign-in-completes` (#6334, #6335 and #6345 to
  #6350); `host-uninstall-is-complete` (#6384 and #6386 to #6390); `hosts-reconnect-with-reasons` (#6404 to #6412).
- After it: `app-starts-and-explains` (#6419, #6421, #6423, #6425, #6427, #6428 and #6454); `app-updates-keep-choices`
  (#6397 to #6400); `tools-release-checks` (#6393 to #6396, #6401 to #6403, #6413 and #6414); `tests-restart-and-launch`
  (#6450 to #6453); `tests-protocol-and-hosts` (#6433 to #6439); `tests-supervisor-store` (#6455 to #6459).

Four of the other plans meet this one:

- `launch-answers-tell-the-truth` changes the launcher's messages too. This plan's sentence about a woken host and that
  plan's stand side by side.
- `ssh-sign-in-completes` checks which machine a setup or Update reached. I merged that with this plan's words for a
  refused setup or Update by hand (#6415), with both kept.
- `host-uninstall-is-complete` adds refusals to an uninstall. They appear in the same dialog as this plan's.
- `hosts-reconnect-with-reasons` changes the rule about a host that reports a different ID, as this plan does. I joined
  the two texts (#6416), as described below. It also adds the name of the Farhelm that manages a host. I fitted two of
  this plan's tests to that (#6424 and #6426).

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts: approval
dialogs (#6280, #6291, #6300, #6306, #6319 and #6321), actions on several sessions (#6308 to #6315, #6317 and #6318),
closing terminal tabs (#6337 to #6344), launch templates (#6292 to #6299), agents started through wrappers (#6358 to
#6367), session status and alerts (#6372 to #6375 and #6377 to #6383) and ready checkouts (#6326 to #6332). All else was
bookkeeping of plans and two decisions noted in TODO.md (#6460).

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no broken rule and no bug, and nothing that needs a decision from you. The
round's fixes in other plans had a second review; none of them touches this plan's own code. The landing changed none of
this plan's words on screen, so the wording review was not repeated.

#### What changed in the report

- The report describes how it narrowed the rule about a host that reports a different ID (R-NEN0F). That rule now also
  has the exception of `hosts-reconnect-with-reasons`: on another version, Farhelm asks only once the versions match. I
  shortened both texts to fit them together. The meaning is the same.
- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's follow-up about scrolling in the app's own Settings still stands, with the reason given in the report. It
is recorded only there. If you want it fixed, ask for a follow-up. The messages that still name an SSH destination for
sandboxes and containers stay in the review queue, as the report says.

From the landing's reviewers. I left both alone:

- **A refusal can name the wrong cause in a rare case.** If a host is removed from the list in the moment in which its
  own setup or Update is refused because another entry holds the same machine, the reason says that Farhelm couldn't
  read your list of hosts. I left it because the run fails either way and the host is gone.
- **Hosts can still advise removing an entry that is already gone.** If two entries shared a machine and the other one
  has been removed, an SSH host's advice still starts with "Remove the other host", although **Retry** is enough. A
  refused setup or Update already says so. I left it because the plan kept the app's words for this case.
- **One changed sentence has no test that fails without it.** It is the one about two entries for one machine in what a
  refused session action says. I left it because the sentence itself is right, and a test would only guard it against
  later changes.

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
