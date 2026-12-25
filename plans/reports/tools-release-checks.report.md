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
