# Release tests report what really happened, and three smaller tool fixes

## What this was about

Nineteen problems from the review queue, all found by reading the code: twelve in the tools that test a release on
disposable Mac and Linux machines, six in other tools, and one wrong claim in a drawing. Except for the drawing, nothing
a Farhelm user sees changes.

On 2026-12-24 you decided to fix the tool problems that give a wrong result, touch your own settings or get stuck, and
to drop the rest. For tests that can't catch what they claim to, you decided to fix the ones with an obvious repair that
guard real behavior. For the drawing you decided to drop Cursor. All nineteen are fixed as decided.

As a reminder, a release can be tested in three ways: with the short trial, with the full test that an operator drives
through Skydive, or with the same full test run by an agent inside the test Mac. They use machines in pairs, mostly one
Mac and one Linux machine. P0 checks come first and matter most, P1 and P2 are lesser checks, and bonus checks come
last.

**A release test could blame a working release:**

- The trial starts the old app with a test source for updates, and looked only once for the log line that confirms it.
  The app can take 30 seconds to write it. The trial now reads the log for up to 60 seconds.
- One and the same app process could look like two, because its start time was read in two ways. Now there is one.
- A bonus upgrade check looked at the local supervisor while it could still be upgrading. It now waits.
- In the Skydive test, the bonus check of a release's special instructions compared the test Mac's answer with a file
  you might have edited meanwhile. It now compares with the text the test Mac was given.

**A release test could miss a problem, or hide what stopped it:**

- In the Skydive test, a window that didn't react to double-clicks on its title bar could end as "could not run". It is
  now a failure, once all its measurements were taken.
- In the Skydive test, the test Mac checks that the app restarts only when it should. The machine that collects the
  results repeats that check, but skipped most steps. It now follows the app through all of them. This is a second line
  of defense: the test Mac's own check already covered every step.
- Before the Skydive test removes the remote host, it now stops if a session's conversation was not captured. Until now
  it removed the host first and only then found that it had nothing to compare.
- The progress table now says right away what stopped a failed pair, not only after the pair is deleted.

**A release test could get stuck or give up too much:**

- When starting a trial failed before the test Mac ran anything, the pair could neither be used nor stopped. If nothing
  had been sent yet, you can now ask for the trial again. If the copy itself failed, `trial collect` records every check
  as could not run, and you can stop the pair.
- In the Skydive test, a tool error in a P1 or P2 check ended the whole pair. It now costs that check and, in P1, the
  later checks that build on it. A login or permission prompt still ends the pair in every tier, and so does a tool
  error in a P0 or bonus check.
- Stopping the machine pool with Ctrl-C left it recorded as running. It is now recorded as failed.
- When the second machine had died, starting a pair still opened the graphical Mac, which takes your screen, before it
  noticed. It now stops before that.

**Other tools:**

- The TODO picker misread four kinds of input. For example, it could offer an entry that already had a plan, or lose a
  plan's link to its larger effort. It now reads them correctly or refuses them with a reason.
- The review page's test did not try two kinds of misspelled fields, although it was meant to. It now does.
- Renewing a lease on test sandboxes could succeed when all of them were gone. It is now refused.

**The drawing:** "Any agent", on the project page and the docs Overview page, now reads "Built-in integration for Claude
Code, Codex, Pi, and more (depth varies by agent), plus any custom command."

## Things you should know

- **None of the release test changes has run against a real Mac or in a real release test.** The plan rules out virtual
  machines and release commands. The next release test is their first real use.
- **The Skydive operator gets one changed instruction.** They now mark every double-click, also one without effect, and
  go on. The old instruction was to stop there, so the measurements that show a broken zoom were never taken. The plan
  did not foresee this, but without it the new zoom rule would never have been reached. At most one lost double-click is
  excused, and only if the others show the window enlarging and coming back. If the test tool itself loses two, a
  working release is reported as failed. The plan's outline would have excused that. I made it stricter, as your
  decision asks, because two lost clicks can also mean that part of the title bar doesn't zoom.
- **An action that the test Mac began and never finished blocks the pair.** In the Skydive test, it blocks all further
  checks on that pair and its ordinary cleanup, in every tier, because nobody knows what the action still does. You can
  still discard the pair. Before, the pair-wide stop covered this. P1 and P2 tool errors no longer cause that stop, so
  the case needed a rule of its own.
- **When the local supervisor really stays on the old version in a bonus upgrade, the report says less than before.**
  The check ends as "could not run" after a timeout and the pair stops there, unless the operator reports a failure. The
  message doesn't say that the supervisor's version was the problem. Look at that version yourself when you see this
  timeout. The plan asked for exactly this wait, and the same wait already works this way elsewhere, so I kept it.
- **The headers of three spec files changed, but no rule.** They now declare that the release tools read the app's and
  the supervisor's databases, and that they depend on formats and names owned elsewhere, such as the Mac app's layout,
  the Linux service and the announcement feed. They also name two promises that a release decides: which hosts can be
  set up, and which announcements ship. A change to any of these will then point to the release tools. The plan named
  only the databases. The spec review found the rest.
- One repair is outside the list: a test of the release tools failed on machines where new files are writable by the
  group. Its setup is fixed.

## Open questions and possible follow-ups

- **In the test run by an agent inside the Mac, a tool error in a P2 check still ends the pair,** while in the Skydive
  test it no longer does. Left over because your decision and the plan are about the Skydive test, and an existing test
  demands the stop. I recommend leaving it unless it costs you a release test.
- **That same test can still report a title bar that ignores double-clicks as "could not run",** because its
  measurements are checked only when the agent claims a pass. A release with a broken title bar could end that way, so
  look at the window check yourself when it does. Left over because judging measurements without a claimed pass is
  something the plan does not describe. I recommend adding it if you use that test for releases, and leaving it if you
  mostly use Skydive.

## The PRs

- [#6393](https://github.com/scode/farhelm/pull/6393/changes): the TODO picker reads plan and effort links as they are
  written, and the review page's test covers misspelled fields.
- [#6394](https://github.com/scode/farhelm/pull/6394/changes): a lease whose sandboxes are all gone can't be renewed.
- [#6395](https://github.com/scode/farhelm/pull/6395/changes): the release trial waits for the update line, bonus
  upgrades wait for the supervisor, and the app's start time is read one way.
- [#6396](https://github.com/scode/farhelm/pull/6396/changes): a trial that failed to start no longer leaves its pair
  stuck.
- [#6401](https://github.com/scode/farhelm/pull/6401/changes): the interrupted pool, the dead second machine, the zoom
  rule and the progress table.
- [#6402](https://github.com/scode/farhelm/pull/6402/changes): a tool error in a lesser Skydive check no longer ends the
  pair.
- [#6403](https://github.com/scode/farhelm/pull/6403/changes): the special instructions check, the stop before the
  remote host is removed, and the headers of the three spec files.
- [#6413](https://github.com/scode/farhelm/pull/6413/changes): collecting the results follows the app's process.
- [#6414](https://github.com/scode/farhelm/pull/6414/changes): the drawing.

## Checks run, reused and skipped

Run on the finished stack, and passed. Afterwards only the headers of the three spec files, one sentence of a guide,
commit messages and the links in the triage archive changed:

- All tests of the release test tools, 527 passed: `python3 -B -m unittest discover -s releasing/mac-vm-test`, split
  into one recorded run per test file and run six at a time, because one run takes over six minutes. The two largest are
  recorder runs `f03f8021-e56b-40c6-8668-cd6a740f3887` and `7f7c5461-12ca-42c1-8acb-cd91ae71fd33`. The other run ids are
  in the plan's working log (`plan/tools-release-checks`).
- The TODO picker's tests, `python3 -B scripts/test-todo-picker.py`, 22 passed (recorder run
  `2a27f340-8935-46cc-8d18-507d007919d3`).
- The review page's tests, `python3 -B scripts/plans-landing/test-landing.py`, 30 passed (recorder run
  `bc7fc364-15d1-4846-aaff-eb38796d50ad`).
- The sandbox tool's tests, `deno test -A scripts/boat/boat-tests.ts`, 24 passed (recorder run
  `b4e29c07-dacc-4c44-9778-0c3f0c5e43e4`).
- `scripts/spec-for check` and `scripts/check-agents-md.py`: no errors, on the final version.
- The script that draws the introduction's pictures. It changed only the light and the dark version of this drawing, and
  I looked at both.

The new tests of the TODO picker and of all six release test PRs (#6395, #6396, #6401, #6402, #6403 and #6413) were also
run against the tools without their change, to see them fail. They did. The two new checks in the review page's test
can't fail that way, because the tool already refused those fields. The lease test was not tried: it calls a function
that this plan adds.

One run failed (recorder run `6d7e104c-0bf5-44f4-a8b3-811022858e74`): the test whose setup is repaired, as described
above. It failed the same way without this plan's changes. The id of that second run was not kept.

Skipped:

- Anything on a virtual machine or a real sandbox, as said above.
- The tests of Farhelm itself, the installer and provisioning, because none of their code changed.

## Review gate's outcome

- **Code review** (a fresh Opus reviewer at high effort for each PR): all findings are settled. The ones that mattered:
  - The zoom rule could not be reached, because the operator was told to stop first, and it would have excused two lost
    double-clicks. Both fixed.
  - An unfinished action would no longer have blocked the live feedback message and ordinary cleanup. Fixed as described
    above.
  - The guide said that both kinds of full test treat a P2 tool error alike. It now names the difference.
  - One low finding was kept as it is: the timeout that doesn't name the versions, described above. The rest were small
    and taken.
- **Spec-compliance review**, once for all nine PRs together: reviewed once in full, then only the corrections were
  checked again until nothing was left to fix (reviewed, then verified via delta review). The code and the rules agree,
  and nothing needed a decision from you. The only findings to fix were dependencies that the release tools had never
  declared, described above. All of them are older than this plan.
- **The review of on-screen wording was skipped,** because no wording inside the app changed. The drawing's words are
  the ones you approved.

### Landing

#### What else landed

Twelve plans landed together in this round.

- Before this one: `launch-answers-tell-the-truth` (#6322 to #6324, #6336, #6368 to #6371, #6391, #6392 and #6440);
  `direct-composer-keys` (#6301, #6316, #6320, #6325 and #6376); `ssh-sign-in-completes` (#6334, #6335 and #6345 to
  #6350); `host-uninstall-is-complete` (#6384 and #6386 to #6390); `hosts-reconnect-with-reasons` (#6404 to #6412);
  `host-settings-keep-edits` (#6415 to #6418, #6420, #6422, #6424 and #6426); `app-starts-and-explains` (#6419, #6421,
  #6423, #6425, #6427, #6428 and #6454); `app-updates-keep-choices` (#6397 to #6400).
- After it: `tests-restart-and-launch` (#6450 to #6453); `tests-protocol-and-hosts` (#6433 to #6439);
  `tests-supervisor-store` (#6455 to #6459).

None of the other plans changes the release tools. `app-updates-keep-choices` changes how the app updates, but not the
log lines that these tools look for. One other line that it rewords now also fits what the short trial takes as proof
that the update was installed. That line appears only when something newer than the tested release is out, which the
trial doesn't set up, so I left it. The notes of `app-updates-keep-choices` list it as a leftover.
`host-uninstall-is-complete` changes what a Mac answers to agents' hooks, which the tools don't use.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts: approval
dialogs (#6280, #6291, #6300, #6306, #6319 and #6321), actions on several sessions (#6308 to #6315, #6317 and #6318),
closing terminal tabs (#6337 to #6344), launch templates (#6292 to #6299), agents started through wrappers (#6358 to
#6367), session status and alerts (#6372 to #6375 and #6377 to #6383) and ready checkouts (#6326 to #6332). All else was
bookkeeping of plans and two decisions noted in TODO.md (#6460).

#### The landing's review

One reviewer checked this plan against the written rules and read its code and tests for bugs, without running them.
Nothing needs a decision from you. The reviewer found one gap, which I fixed (#6401):

- **The progress table still said "Not yet run" in one case.** When the test Mac begins an action and never finishes it,
  all further checks on that pair are blocked. The table now says "Could not run" and gives as the reason that an action
  was left unfinished. It doesn't say which one. A new test case covers it.

Three more reviewers then read the fixes of the whole round without having seen the first reviews. They found one gap,
in a fix to `launch-answers-tell-the-truth`. I closed it, and one more reviewer read that and found nothing. One test
changed after that. The notes of `ssh-sign-in-completes` describe it. This plan changes no words in the app, so it
needed no wording review at landing either.

#### What changed in the report

- "The progress table now says right away what stopped a failed pair" was not true for that case. Now it is.
- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's two follow-ups about the test run by an agent inside the Mac still stand, with the reasons given in the
report. The landing's reviewer added no leftover of their own.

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
