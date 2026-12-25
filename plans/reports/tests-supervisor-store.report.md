### What this was about

Earlier code reviews found fifteen weak spots around what a host saves about its sessions and which conversation Restart
brings back. Fourteen were tests that kept passing when the thing they name was broken. The fifteenth was a saved word
that Farhelm could write but not read back. Nobody using Farhelm saw a problem. The risk was a later change breaking one
of these things unnoticed: Restart bringing back the wrong conversation, a warning from an earlier run appearing on the
new one, or an update losing a session's command. In triage you chose to fix the tests with an obvious repair that guard
real behavior, and to tidy the unreadable word.

Nothing changes in the app, so there is no release note.

### Things you should know

- **Every behavior the repaired tests check was already right.** None of them failed on today's code. The only defect
  was the unreadable word, described below.
- **Every repaired test was shown to fail.** I put 35 deliberate mistakes into the product code, one switched on at a
  time, and each made the test meant for it fail. None of them is in a commit.
- **What a later mistake would now trip over:**
  - An OMP session offering to resume a conversation whose saved file is missing, broken or another agent's.
  - A Codex session offering to resume a conversation saved in a form this version of Farhelm doesn't know.
  - A report from OMP accepted although Farhelm's add-on file for OMP is missing.
  - A second Codex, started inside the first, taking the session over right after `/clear`.
  - Restart refusing because the Codex file holds another conversation, but the offer to resume staying.
  - After a Restart, a late message from the previous run replacing the saved conversation, or adding or refreshing a
    notification.
  - A container or sandbox being closed for good while a session in it is still starting, or the closing not being
    saved.
  - A wrong ending recorded for a session: 12 of the 36 combinations of a session's state and what happens to it were
    missing from the test's table.
  - An update of a host's database losing the limits on who owns the host or on how a failed launch is marked, or losing
    a session's command.
  - The size limit on a host's record of its ready checkouts (copies of a repository prepared ahead, so that new
    sessions start sooner) disappearing. Without it, cleanup would act on an oversized record instead of refusing it.
- **One line of shipped code changed.** Farhelm saves that an environment is closed, and that already worked. What it
  could not read back was the refusal of a new session with "sealed" (the environment is closed) as the saved reason. It
  never saves that refusal today, so the line has no effect until something does.
- **One test is gone.** It claimed to check that Restart keeps a changed Grok permission, but only compared two commands
  it had built itself. Other tests cover the two halves of the promise: the resume command for each Grok permission, and
  Restart with a changed permission, which all agents share and which is tested with Claude. No test runs both halves
  with Grok, and the deleted one didn't either. The plan chose deletion for that reason.
- **One addition to the plan.** The test of a Codex file that holds another conversation also checks the wording of
  Restart's refusal. Otherwise a refusal for a different reason would have looked the same to it.

### Open questions and possible follow-ups

None.

### The PRs

Together they settle all fifteen findings.

- [#6455](https://github.com/scode/farhelm/pull/6455/changes): four tests of when a session may offer to resume. One of
  them, the Grok test, is deleted.
- [#6456](https://github.com/scode/farhelm/pull/6456/changes): a second Codex during `/clear`, and the offer going away
  when the file holds another conversation.
- [#6457](https://github.com/scode/farhelm/pull/6457/changes): late writes from an earlier run, and closing an
  environment for good.
- [#6458](https://github.com/scode/farhelm/pull/6458/changes): how endings are recorded, what an updated database keeps,
  and the word "sealed".
- [#6459](https://github.com/scode/farhelm/pull/6459/changes): the size limit on the record of ready checkouts.

### Checks

Run now, on Linux. After these runs only one test comment and triage links changed:

- `cargo nextest run --locked -p farhelm-supervisor --lib` (the host's supervisor, its whole library): 2,471 passed, 12
  skipped. Of those, eight run only by hand (six measurements and two that write test files), and four are helpers that
  other tests start themselves. Run `9364165f-11f9-4d8c-8b83-acaf2e926cc8`.
- `cargo nextest run --locked -p farhelm -E 'test(/codex_identity::/)'` (end-to-end tests of which Codex conversation a
  session holds, with a stand-in for Codex): 5 passed. Run `3efbbab3-7305-4357-83ab-f936fbd1d9fd`.
- `cargo clippy --locked -p farhelm-supervisor -p farhelm --all-targets -- -D warnings`, `cargo fmt --check`, the check
  for unexplained waits in tests (`scripts/check-test-sleeps.py`), the rule-tree check (`scripts/spec-for check`) and
  the instruction-file check (`scripts/check-agents-md.py`): clean. The first, third and fourth PR also lint by
  themselves; the other two are each the only one to touch their file.

The deliberate mistakes ran separately, one recorded run each. Their results are in the plan's working log
(`plan/tests-supervisor-store`).

Reused: nothing.

Skipped:

- The other end-to-end suites and the app, helm and installer suites. The one shipped line is read only from a saved row
  that nothing writes, and none of those suites' tests changed.
- macOS: not run. The changes use nothing specific to either system, so the Linux run is enough evidence.
- The review of user-facing text, because none changed.

### Review outcome

- **Code review, one independent reviewer per PR:** no serious finding. One small gap, the refusal's wording above, and
  eight remarks on comments. All are fixed in the PR they belong to.
- **Review against the written rules:** the whole stack was reviewed clean. One wording fix suggested as optional was
  then made locally, in a test comment. No written rule changed.

### Landing

#### What else landed

Twelve plans landed together in this round.

- Before this one: `launch-answers-tell-the-truth` (#6322 to #6324, #6336, #6368 to #6371, #6391, #6392 and #6440);
  `direct-composer-keys` (#6301, #6316, #6320, #6325 and #6376); `ssh-sign-in-completes` (#6334, #6335 and #6345 to
  #6350); `host-uninstall-is-complete` (#6384 and #6386 to #6390); `hosts-reconnect-with-reasons` (#6404 to #6412);
  `host-settings-keep-edits` (#6415 to #6418, #6420, #6422, #6424 and #6426); `app-starts-and-explains` (#6419, #6421,
  #6423, #6425, #6427, #6428 and #6454); `app-updates-keep-choices` (#6397 to #6400); `tools-release-checks` (#6393 to
  #6396, #6401 to #6403, #6413 and #6414); `tests-restart-and-launch` (#6450 to #6453); `tests-protocol-and-hosts`
  (#6433 to #6439).

None of the other plans changes what this plan's tests check. `hosts-reconnect-with-reasons` also changes the code with
which a host opens its database and refuses a connection. No plan of the round adds a new state of a session or a new
kind of refusal, so the lists of all cases in these tests are still complete.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts: ready
checkouts (#6326 to #6332) and when a notification was sent (#6383). All else was bookkeeping of plans and two decisions
noted in TODO.md (#6460).

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no broken rule, no bug, and nothing that needs a decision from you. I changed
nothing in this plan. The round's fixes in other plans had a second review, except the last, a change to one test of
`ssh-sign-in-completes`, whose notes say how I checked it. None of them touches this plan's own code. The landing
changed no words on screen in this plan, so the wording review was not repeated for it.

#### What changed in the report

- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor left nothing open, and the landing's reviewers added nothing.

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
