### What this was about

Earlier code reviews found eleven places where Farhelm's tests could not notice a break: the test passed whether or not
the thing it names worked, or there was no test. They concern the messages between Farhelm's parts and the small
programs that keep a terminal or an agent alive while Farhelm restarts (its hosts). Nobody using Farhelm saw a problem.
The risk was a later change breaking one of these things unnoticed: an agent receiving a long message with parts
swapped, an agent running without approvals because an earlier choice survived switching agents, or a helper process
left running after its session ended. You accepted all eleven findings as "fix code" in triage.

The plan repaired the tests or added the missing ones. No shipped code changed, so there is nothing new to see in the
app and no release note.

### Things you should know

- **Every checked behavior was already right.** No repaired or new test failed on today's code.
- **Every new or repaired test was shown to fail.** I put 49 deliberate mistakes into the product code or the test's own
  program, one at a time, at least one for each test, and each was caught by the test meant for it. None of them is in a
  commit. One more went unnoticed because I had put it in code that ordinary terminal pictures never pass through; moved
  to code they do pass through, it was caught.
- **What a later mistake would now trip over:**
  - Parts of a long message to an agent repeated, skipped or swapped.
  - A reconnecting Farhelm being given a fresh allowance of unread input for a stuck agent, which would let the host's
    memory grow without end.
  - A helper process missed when an agent's host is stopped, or someone else's process hit because the agent had already
    exited.
  - A host that waits forever on a connection that stopped reading.
  - The terminal host accepting one byte too many or too few. It outlives every release, so what it accepts today binds
    later versions.
  - Missing checks on who owns a host when two parts of Farhelm connect.
  - You pick YOLO for Codex, switch to Goose, Pi or OpenCode (which run YOLO by default) and back to Codex, and Codex
    still has YOLO. It should be back at its own default, Guarded, as the launcher's rule already says.
  - A request to open a kind of terminal this version does not know, answered with the agent's terminal instead of an
    error.
  - A list of file types to open that is too long being saved anyway.
  - Typed text that never reaches the program. The old test took the terminal's own repetition of the typed text for the
    program's answer.
  - A terminal picture restored wrongly after emoji with a text or picture selector, or Korean letters that join up.
- **Four small departures from the plan's wording,** each because the planned version would have missed something:
  - The emoji test also sends the bare emoji. The terminal ignores a selector unless a bare emoji comes just before it,
    so the planned lone selectors would almost never have done anything.
  - The shared-allowance test also closes the second connection, because closed connections go through a check of their
    own.
  - An owner ID that is too long is tried as well as one that is too short.
  - The typing test now fails if it cannot turn the terminal's echo off, instead of quietly passing on the echo again.

### Open questions and possible follow-ups

No open questions. One possible follow-up: the setting for the file types to open with Cmd-click has three limits (512
bytes in all, 32 types, 24 bytes per type) that no written rule states. Past one of them, the setting is not saved and
the field says which limit was exceeded. All three are tested; two of them only since this plan. I left the rule alone
because the limits are older than this plan, which was to change no rule's wording. Adding one sentence to that
setting's rule (R-BTDV3) would close it.

### The PRs

Together they settle all eleven findings: three in the first, three in the sixth, one in each of the others.

- [#6433](https://github.com/scode/farhelm/pull/6433/changes): five tests of typing, long messages and giving up on a
  stalled connection.
- [#6434](https://github.com/scode/farhelm/pull/6434/changes): a new connection shares the agent's input allowance.
- [#6435](https://github.com/scode/farhelm/pull/6435/changes): who is hung up when an agent's host ends.
- [#6436](https://github.com/scode/farhelm/pull/6436/changes): the terminal host's size limits, each at its edge and one
  past it.
- [#6437](https://github.com/scode/farhelm/pull/6437/changes): bad ownership details in the greeting between Farhelm's
  parts.
- [#6438](https://github.com/scode/farhelm/pull/6438/changes): unknown terminal kinds, the limits on file types to open,
  and YOLO not coming back.
- [#6439](https://github.com/scode/farhelm/pull/6439/changes): emoji selectors and joining Korean letters in the random
  snapshot tests.

### Checks

Run now, on Linux. After these runs only comments, PR texts and triage links changed:

- `cargo nextest run --locked -p agent-host -p terminal-host -p farhelm-terminal-emulator` (both hosts and the terminal
  emulator, whole): 358 passed, 22 skipped. The skipped ones run only by hand: long runs, measurements and tools that
  write test files. The two in the third item are among them. Run `3b817399-d8c5-489d-8bc6-0dbeb5c61a26`.
- `cargo nextest run --locked -p farhelm-proto --lib` (the messages between Farhelm's parts, and the shared launcher
  rules, so the YOLO test is here): 425 passed, 1 skipped. Run `c00edcc9-6297-4ab2-82c5-dda2e140c9fe`.
- The two large random snapshot tests, normally skipped, with `--release --run-ignored ignored-only`, because the longer
  input lists change every random sequence: both passed. Run `41a6d0cd-4997-40a4-ac00-5ee8c0289de6`.
- `cargo clippy --all-targets -- -D warnings` on the four crates, `cargo fmt --check`, the check for unexplained waits
  in tests, the rule-tree check and the instruction-file check: clean. The first five PRs also build and lint by
  themselves, for the parts they change; for the last two, the runs above already cover the code as they leave it.

The deliberate mistakes ran separately, one recorded run of the named tests each; their results are in the plan's
working log (`plan/tests-protocol-and-hosts`). Most were tried before the reviewers' fixes, which made some tests
stricter and otherwise changed only wording. Every check those fixes added had its own mistake tried afterwards.

Reused: nothing.

Skipped:

- macOS: not run. The changed host tests also run there in CI, but CI runs only on request, and the changes use nothing
  specific to Linux.
- The app, helm and installer suites, because no shipped code changed and none of their tests did.
- The review of user-facing text, because none changed.

### Review outcome

- **Code review, one independent reviewer per PR:** no serious finding. Eleven small ones and one medium one, all fixed
  in the PR they belong to. The medium one was the bare emoji above; the others were gaps in what a test tried, unclear
  failure messages, and comments or PR texts that claimed too much.
- **Review against the written rules:** the whole stack and, separately, the three PRs that add a test's name to a rule
  were reviewed clean. Three wording fixes suggested as optional were then made locally, in two test comments and one PR
  text. The three rules only list one more test each; no rule changed its meaning.

### Landing

#### What else landed

Twelve plans landed together in this round.

- Before this one: `launch-answers-tell-the-truth` (#6322 to #6324, #6336, #6368 to #6371, #6391, #6392 and #6440);
  `direct-composer-keys` (#6301, #6316, #6320, #6325 and #6376); `ssh-sign-in-completes` (#6334, #6335 and #6345 to
  #6350); `host-uninstall-is-complete` (#6384 and #6386 to #6390); `hosts-reconnect-with-reasons` (#6404 to #6412);
  `host-settings-keep-edits` (#6415 to #6418, #6420, #6422, #6424 and #6426); `app-starts-and-explains` (#6419, #6421,
  #6423, #6425, #6427, #6428 and #6454); `app-updates-keep-choices` (#6397 to #6400); `tools-release-checks` (#6393 to
  #6396, #6401 to #6403, #6413 and #6414); `tests-restart-and-launch` (#6450 to #6453).
- After it: `tests-supervisor-store` (#6455 to #6459).

`hosts-reconnect-with-reasons` meets this plan. It changes how the first message between Farhelm and a host is read. If
the two are on different versions, Farhelm still refuses the connection, but details about the host's owner that it
can't read no longer hide the version as the reason. This plan's new tests use the same version on both sides, where
such details are still the reason for refusing. None of the other ten changes what this plan's tests check.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts: launch
templates (#6292 to #6299), agents started through wrappers (#6358 to #6367), session status and alerts (#6372 to #6375
and #6377 to #6383) and ready checkouts (#6326 to #6332). All else was bookkeeping of plans and two decisions noted in
TODO.md (#6460).

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no broken rule and no bug, and nothing that needs a decision from you. I
corrected one comment that `hosts-reconnect-with-reasons` had made untrue (#6437).

Three more reviewers then read the fixes of the whole round without having seen the first reviews. They found one gap,
in a fix to `launch-answers-tell-the-truth`. I closed it, and one more reviewer read that and found nothing. One test
changed after that, without another review. The notes of `ssh-sign-in-completes` describe it. The landing changed no
words on screen in this plan, so the wording review was not repeated for it.

#### What changed in the report

- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's follow-up about the three limits still stands, with the reason given in the report. The landing's
reviewers added none.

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
