## What this was about

Thirteen findings in the review queue said that something a host does with your sessions could break without a test
noticing. In most cases a test claimed to check it and did not. You decided on 2026-12-24, for all such findings
together, to repair the tests with an obvious fix that guard real behavior and to drop the rest. These thirteen are
among those to repair, and all are done: existing tests were corrected, and three new ones added. Nothing in the app
changes: every behavior below already worked, and a named test now fails if it stops working.

- **Creating a session.** A retried or interrupted create leaves exactly one record of its checkout. A retry after an
  interrupted create continues from the stored session, and uses the first prompt and the extra instruction that the
  retry itself brings; the stored session holds neither. A request for a session with its own checkout is handled as
  one, not as an ordinary create. The stored form that lets a host recognize a repeated create is now also pinned for a
  create with a first prompt.
- **Restart.** A refused Restart with leaves the running agent alone: same process, same run. So does a Restart whose
  folder is gone, or whose path now leads to another folder. What the agent prints while it is being stopped is in the
  restarted terminal's history. An old session with a very long wrapper command can still be restarted.
- **How a session ended.** A program that ran and exited with code 126 or 127 shows Exited, not Error. An error left
  over from an earlier launch does not mark a later one. "Stopped by user" survives when the host records the exit while
  your Stop is still running.
- **Delete.** When the record of the agent's terminal, or of a shell tab's, cannot be read, Delete is refused and the
  session stays.
- **Uploads and downloads.** A file that is still being saved counts toward the eight uploads one connection may have. A
  cancelled download sends nothing more, even when it is granted more room.

## Things you should know

- **Each repaired test was seen to fail.** I broke the behavior it guards, watched the test fail, and restored the code.
  One break the plan named was not noticed, as the next point says.
- **The "Stopped by user" test does not notice every single fault.** Several protections keep that note, and the test
  sees only their combined result. The plan named one break: let a later exit overwrite the note. The test still passed
  with that, because the host does not write a recorded exit again, so nothing overwrote it. The test does fail for the
  way the note used to get lost: the exit is recorded without it while Stop is running, and Stop does not add it
  afterwards. An existing test checks each protection alone, and the repaired test's comment points to it.
- **That same test makes the overlap between Stop and the exit likely, not certain.** Forcing it would need a new hook
  in the app's code, which the plan rules out for this work. After its review the test looks more often, because the
  overlap lasts only tens of milliseconds.
- **The last-output test needed no new hook.** You had asked for that finding to be dropped if it did.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **One safety net for interrupted creates has no direct test.** If the stored session is missing when a create is
  retried, the host falls back to the request alone. The two repaired tests used to take that path by mistake. I left it
  untested, because the plan asked for the path real retries take: the host stores the session and the request together,
  so a missing session should not happen.
- **Agents that Farhelm integrates with directly have their own copy of the folder checks.** The new test of a missing
  or moved folder covers agents that run in a terminal only. If those checks moved behind the stop, a refused Restart
  could end such an agent's work. I left that copy out, because no finding asked for it, and I did not check whether
  another test would notice.
- **The time limit on waiting for the last output has no test.** Restart waits at most five seconds for the stopped
  agent's last output. After that it goes on, and the restarted terminal keeps only what had arrived. The new test
  covers the wait, not what happens at the limit. I left that out, because your decision asked only for the wait.

## The PRs

- [#6468](https://github.com/scode/farhelm/pull/6468/changes): one record per checkout, the long wrapper, the stored
  form of a create with a first prompt, and checkout creates handled as such.
- [#6469](https://github.com/scode/farhelm/pull/6469/changes): retries of an interrupted create.
- [#6470](https://github.com/scode/farhelm/pull/6470/changes): exit codes 126 and 127, leftover errors, and "Stopped by
  user".
- [#6471](https://github.com/scode/farhelm/pull/6471/changes): a refused Restart with.
- [#6472](https://github.com/scode/farhelm/pull/6472/changes): Restart into a missing or moved folder.
- [#6473](https://github.com/scode/farhelm/pull/6473/changes): a cancelled download.
- [#6474](https://github.com/scode/farhelm/pull/6474/changes): the upload limit during a save.
- [#6475](https://github.com/scode/farhelm/pull/6475/changes): Delete with an unreadable record.
- [#6476](https://github.com/scode/farhelm/pull/6476/changes): the last output before a Restart.

## Checks run, reused and skipped

Run on the finished code, and passed:

- The supervisor's own tests that this plan repairs or adds, and those that share a changed helper: 13 passed,
  `cargo nextest run -p farhelm-supervisor --lib` on those tests (recorder runs `42fd7e3b-86d7-44b8-8d88-cf931b561a2f`
  and `fcc4107a-61ff-465f-b441-307a9eb72613`).
- All the end-to-end tests it touches: 11 passed, `cargo nextest run -p farhelm --test e2e` on those tests (recorder run
  `271b7284-e2e3-4975-915f-02cf531655d5`). Afterwards only the wrapping of a rule's summary, a commit message and links
  in the triage archive changed.
- `cargo clippy -p farhelm-supervisor -p farhelm --all-targets -- -D warnings`, `cargo fmt --all --check`,
  `scripts/check-test-sleeps.py` and `scripts/spec-for check`: no errors.

The deliberate breaks are recorder runs too; their ids are in the plan's working log (`plan/tests-supervisor-sessions`).
The tests that changed in substance after their code review (#6470, #6471, #6472, #6474 and #6476) were broken and seen
to fail again. #6468, #6469 and #6472 got one more small change each after their last breaks (an added assertion, or how
the test's folder is written), and I did not repeat the breaks for those.

One run failed without a deliberate break (recorder run `5f02c816-9993-4121-bd63-434852335067`): the first version of
the last-output test did not compile.

Skipped:

- The rest of the test suites, the installer and provisioning: no code that ships changed.

## The review gate's outcome

- **Code review** (a fresh Opus reviewer at high effort for each PR): no finding was rated as a must-fix, and the
  smaller ones are fixed or settled. The ones that mattered:
  - The tests of a refused Restart could have missed an agent stopped a moment earlier, because the session list can lag
    behind. They now also check that the process itself is alive.
  - The upload test failed only by running out of time when its behavior was broken. It now fails at once, with a
    message that names the problem.
  - The last-output test would have passed if Restart always waited its full five seconds. It now fails, which I
    checked.
- **Spec-compliance review**, for each of the three PRs that edit a rule file and for the whole stack: reviewed, then
  corrected locally. The one finding to fix was a summary line about reading the history before a Restart (`R-E956A`).
  It left out that the agent's exit must have been recorded, which the rule's detail and the code already require. No
  rule's meaning changes, and nothing needed a decision from you. The plan's list of rule files did not name two edits:
  that line, and adding the new folder test to the tests listed for starting in the session's folder (`R-VFWW4`).
- **The review of on-screen wording was skipped,** because no wording inside the app changed.
