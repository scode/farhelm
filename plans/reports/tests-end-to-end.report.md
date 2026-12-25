# Tests: whole-system runs

## What this was about

Farhelm has tests that start a real supervisor, real terminals and scripted agents. The test review found that several
of them would keep passing if the thing they are named after broke. For example, the tests that Stop and Delete end an
agent's child processes used children that the operating system ends by itself once the agent's terminal goes away. They
would have passed even if Farhelm had ended only the agent. Another finding was about recorded test runs, which keep
detailed evidence for a limited number of tests. Some tests used up a place even when they passed, so the evidence of a
real failure could be left out.

During triage you decided on 2026-12-24 to fix the tests with an obvious repair that guard real behavior, to fix test
helpers that give a wrong result or get stuck, and to correct every rule that no longer says what is true. This plan
covers thirteen of those findings. Nothing changes for someone using Farhelm: only tests, their documentation, the lists
of tests in five internal rules, and one removed rule about tests changed.

Each of these mistakes now makes a test fail. I made each one on purpose in a scratch copy and saw the test fail:

- The log of an upload that Farhelm aborted loses its details, or a log line contains the uploaded data.
- A request made in another session's name reaches the helm before it is refused.
- After a network relay is cancelled, its channel number is accepted again for a terminal or a file, although data of
  the old relay may still be on its way.
- What is typed into a tab also arrives at the agent.
- Delete leaves a terminal's host process running when a tab opens or closes at the same moment.
- A window that lost its session to another window still types into the terminal, answers the agent's permission request
  or changes the terminal's size.
- Stop or Delete ends the agent and leaves its child processes running.
- A login shell that fails before the agent starts is later shown as something else, or loses its explanation.
- Farhelm labels an agent's processes and a tab's processes differently. Stop spares one of the session's processes
  because it also carries a tab label from another Farhelm, one that this Farhelm was started in.
- A new tab's shell inherits the label that marks a process as the agent's.

The plan also removed a scripted fake agent that acted out a whole chain of agent requests, and the rule that described
tests using it. Nothing had run it since the browser interface was removed. The triage outcome chose this under your
decision to correct every wrong rule. The alternative was a new end-to-end test that drives the script, which is more
work. So the steps have tests of their own, but no test runs the whole chain.

## Things you should know

- **No fault in the product turned up.** Every repaired test passes on the current code.
- **The evidence problem was mostly fixed already.** Another plan (#6165) had corrected six of the seven places before
  this one started. I kept its solution instead of the one this plan proposed, and fixed the seventh, in a test that
  kills a helm that owns a network tunnel. In a full run of the supervisor's and the helm's unit tests, two passing
  tests still leave evidence behind. Neither is the fault this plan was about: one test panics on purpose, and the
  recording of the other, a test of the helm's database, was marked incomplete. I didn't look into why, because it is
  outside this plan.
- **I went a little further in the two tests that race Delete against a tab.** They always sent the tab's request first,
  and it nearly always won, so they rarely saw what happens to a request that comes too late. One round now gives Delete
  a head start. With only the change the plan described, the test that closes a tab still missed a leftover process.
- **As the plan chose, the end-to-end tests of a window that lost its session stay, but promise less.** Farhelm's own
  client stops sending by itself, so those tests pass with or without the supervisor's check. Their documentation now
  says so. New tests send the late input directly and fail if the supervisor's check is removed.
- **The window size test can miss the mistake in rare timing.** Sizes that arrive together are merged, so a wrongly
  accepted one could disappear behind the right one. It can't fail wrongly because of this. The plan accepted that
  rather than add a hook to the product.
- **Five rules name better tests now, and a sixth was removed.** What Farhelm must do is the same. The plan listed two
  of the five:
  - A window that lost its session controls neither input nor size (R-0BN45). It names the new size test, as planned,
    and I added the typing test and an entry that says which code the rule applies to.
  - A new launch removes labels inherited from an outer Farhelm (R-17VA6), as planned.
  - Reviewers pointed out three more that could name a repaired or new test, and I added those: the supervisor refuses a
    request made in another session's name (R-N9EVV), a window that lost its session can't answer the agent's permission
    request (R-HCKBW), and a tab's shell starts without the agent's labels (R-KEMQY).

  The removed rule, also listed in the plan, described tests using the removed fake agent (R-1W173).

## Open questions and possible follow-ups

No decision is needed. Three small things are left:

- **A queued plan changes one of the same lists of tests.** `tests-supervisor-stops` replaces the tests named by the
  rule about a tab's shell (R-KEMQY), and was written before I added one. Whoever executes it has to keep my addition,
  or the rule loses that test again. I left the plan as it is because code changes may not edit plans.
- **Another plan still lists the removed rule.** `tests-restart-and-launch`, which was finished and waiting to land when
  I wrote this, names R-1W173 among the rules it must keep. If this plan lands first, that rule no longer exists. The
  other two rules on the same line still apply, so nothing is lost. I left it for the same reason.
- **Two rules may not be shown to someone who changes the code they cover.** They say that reconnecting replays the
  terminal (R-RSRBF) and that at least 10,000 lines of scrollback are kept (R-KXZG3). The supervisor's code that sends a
  window its screen and history doesn't declare them, so a later change there might not be checked against them. Two
  reviewers noticed this, and neither traced it fully. It is older than this plan and outside it, so I left it. The
  queued plan `rules-reach-their-code` doesn't mention these two rules, and the gap isn't recorded anywhere else.

## The PRs

All are of type `test`, so none has a changelog entry.

- [#6461](https://github.com/scode/farhelm/pull/6461/changes): stops one helm test from using up a place for evidence.
- [#6462](https://github.com/scode/farhelm/pull/6462/changes): the tests for uploads, requests in another session's
  name, relay channels, typing in a tab, and Delete racing a tab.
- [#6463](https://github.com/scode/farhelm/pull/6463/changes): typing and answers from a window that lost its session.
- [#6464](https://github.com/scode/farhelm/pull/6464/changes): window size changes from such a window.
- [#6465](https://github.com/scode/farhelm/pull/6465/changes): child processes, the failed login shell, and the label in
  a new tab's shell.
- [#6466](https://github.com/scode/farhelm/pull/6466/changes): a process that carries both its agent's label and a
  foreign tab's label.
- [#6467](https://github.com/scode/farhelm/pull/6467/changes): removes the unused fake agent and its rule.

## Checks

Run on a rented Linux machine, all on the finished code except where noted:

- The changed tests, all tests around opening and closing tabs, and the tests of the fake agents: 83 of 83 passed
  (`cargo nextest run --locked -p farhelm -p farhelm-supervisor -p farhelm-helm -p farhelm-fixtures` with a filter for
  those tests, run `c06c2db9-7c1c-4202-a6e1-98a5df4cb0af`). After that run only rule texts, comments, links and PR texts
  changed.
- The supervisor's and the helm's complete unit tests: 4,959 of 4,959 passed, and 14 more were skipped
  (`cargo nextest run --locked --no-fail-fast -p farhelm-supervisor -p farhelm-helm --lib`, run
  `3b818c3a-8e60-4621-af05-9b91c748dd08`). This run also counted the tests that leave evidence behind. It ran before the
  last review corrections, which changed only test code, comments and rule texts.
- The deliberate mistakes above, in five groups, each with the tests that should notice. I didn't keep the ids of these
  runs. Two of the groups ran before the last review corrections, which changed how those tests prepare, not what they
  require. Two tests did not fail at first. One was the closing-tab race described above. In the other case my mistake
  had no effect, because the product guards the stored error twice; with both guards removed, the test fails.
- Lints for the four changed packages, and a type check of each PR on its own.
- Locally: formatting, the check for unexplained waits in tests, and the checks for rule files, agent instructions and
  changelog entries.

Reused: nothing.

Skipped: the complete end-to-end suite, because no product code changed and every changed test and shared helper was
run; the desktop app, website and installer tests, because nothing they cover changed.

## Review outcome

Each PR was reviewed by a fresh reviewer for correctness, design and test quality. They found no error in what the tests
check. Their findings were corrected: an unused field that would have failed the lints in the third PR, two races that
didn't first show that they could see the processes they look for, and several comments that claimed too much.

The review against Farhelm's written rules ran on the three PRs whose rule changes were planned (#6464, #6465 and
#6467), and then on the whole stack. The whole-stack review found nothing violated and asked for two comments to be
corrected. After those corrections and the added test names, a second review of just the changes came back clean.
Nothing needed your decision.

The review of user-facing texts was skipped, because no text in the app changed.
