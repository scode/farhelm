### What this was about

Farhelm has a set of checks that run the agents installed on your machine and see whether Farhelm still works with them.
You start them on request, and each case ends in PASSED, COULD NOT RUN or FAILED. Earlier code reviews found twelve weak
spots in them: a check could type into a question the agent was asking you, reach your own Codex folder, excuse a real
failure, or pass without having proved what it said. A thirteenth finding was about a rule in the specification that
named a test proving nothing.

In triage you chose to fix what gives a wrong result, touches your own settings or gets stuck, and to fix the tests with
an obvious repair that guard real behavior. You also decided that this plan would not run the checks against your
installed agents, and that you would ask for such a run later.

Nothing changes in the app, so there is no release note.

### Things you should know

- **No changed check has been run against a real agent yet.** Ordinary tests cover the parts that can be tested without
  one. Your next live run is the first to show that the rest works, above all these:
  - Claude's question about running without permission checks is recognized the way it appears on screen. If Claude
    draws its opening banner before the question, a check could take Claude for ready, look for the question just before
    it appears, and then type into it. That is the problem this plan set out to fix, so for Claude the fix is unproven
    until a live run.
  - Codex starts in its private folder, and trusts a folder, under the new launches.
  - The model menus of Codex and Claude open on a single Enter.
  - Every agent comes to rest within the three minutes a check now waits for it.

  If one of the last three turns out wrong, the check reports FAILED without a fault in Farhelm.
- **What the checks do differently:**
  - While Codex asks about a retiring model, or Claude asks whether to accept running without permission checks, a check
    that sees the question types nothing. It reports COULD NOT RUN and names the question. If the agent had already
    completed a turn in that case, it reports FAILED.
  - The two Codex checks that use a private folder keep using it even when your shell startup files set another one.
  - A refusal for a missing login or used-up usage counts as FAILED once the same case has completed a turn.
  - Four checks wait for the agent to finish its turn before they press Stop.
  - The permission check says "confirmed" only for a YOLO mode that the agent's own screen shows. Where Farhelm can read
    an agent's mode from its screen, a launch whose screen shows the wrong one fails. For a Guarded launch the check
    reports only "not YOLO", because that is all the screen proves. A mode Farhelm can't read from the screen is
    reported as not confirmed and passes if the agent accepted the launch. For Goose, whose screen is not known to show
    its mode, the check also reads the chosen mode from the running process and fails if it is missing.
  - The Antigravity (Farhelm) check requires the mode menu Farhelm reads, not the outdated list it ignores, and says
    which step hung.
  - The basic Grok check fails when Farhelm would refuse to restart a session with the installed Grok Build.
- **A new agent mode can no longer be left out of the permission check unnoticed.** An ordinary test fails when Farhelm
  offers a mode that no live check launches. An agent's default mode is exempt.
- **A live run can take longer.** The waits before Stop can add up to nine minutes to a case. The time limits grew with
  them. The longest, for the check in which Pi and OMP move between conversations, went from 52 to 62 minutes. A normal
  wait ends as soon as the agent is at rest.
- **Three additions to the plan.** The plan named two places that excused a refusal after a completed turn. Four more
  checks did the same, in the cases that start a second session (reasoning effort, instructions, permission modes and
  Goose's named conversations), so I fixed them too. The checks also look for a question from Codex or Claude right
  before every typed prompt, not only while the agent starts, because it can appear late. And the main Restart check,
  which already waited for the agent to finish, now also waits until the agent's "esc to interrupt" hint is gone, as the
  new waits do: Muse can look idle to Farhelm while it still shows that hint.
- **One rule in the specification changed, as you approved.** The rule for OMP's approval modes no longer names the test
  that proved nothing. Its text is the same, and two real tests still back it. Separately, the end-to-end tests now
  declare that they depend on the rules for Antigravity (Farhelm), so that whoever changes how Farhelm reads its modes
  is pointed to the live check.

### Open questions and possible follow-ups

- **One Goose check still deletes a session right after its reply.** The check that Goose finds a named conversation
  again deletes the session and later reopens the conversation. If Goose were still ending its turn at that moment, the
  check could fail without a fault in Farhelm. I left it because the finding you settled was about Stop, not Delete, and
  two more waits would raise that check's time limit again, from 30 to about 37 minutes. It matters only if that check
  starts failing now and then.

### The PRs

Together they settle all thirteen findings. The live run you ask for later still has to prove the parts named above.

- [#6489](https://github.com/scode/farhelm/pull/6489/changes): no typing into a question that Codex or Claude asks you.
- [#6490](https://github.com/scode/farhelm/pull/6490/changes): Codex's private folder, its trust check, and opening the
  model menus.
- [#6491](https://github.com/scode/farhelm/pull/6491/changes): a refusal after a completed turn is a failure.
- [#6492](https://github.com/scode/farhelm/pull/6492/changes): wait for the end of the turn before Stop, with longer
  time limits.
- [#6493](https://github.com/scode/farhelm/pull/6493/changes): what the permission check may call confirmed, and the
  test for unlisted modes.
- [#6494](https://github.com/scode/farhelm/pull/6494/changes): Antigravity (Farhelm)'s mode menu and its time limit.
- [#6495](https://github.com/scode/farhelm/pull/6495/changes): Farhelm's own Grok version check in the live check.
- [#6496](https://github.com/scode/farhelm/pull/6496/changes): OMP's unused test helper and the rule that named it.

### Checks

Run now, on Linux:

- `cargo nextest run --locked -p farhelm --test e2e`, limited to the ordinary tests of the live checks and the launch
  tests with stand-in agents: 153 passed. Run `08ca9b66-70ef-46c1-8b68-35bd8b3c3054`. Only a comment, the dependency
  declaration above and links in the triage records changed afterwards.
- `cargo nextest run --locked -p farhelm -p farhelm-helm --test e2e --lib`, limited to the tests above and the helm's
  tests of OMP launches, on a slightly earlier version: 226 passed. Run `e28961c9-f67c-4017-b991-dce2c6f48cb3`. Nothing
  in the helm changed afterwards.
- 19 deliberate mistakes in the changed code, one switched on at a time, on that earlier version: each made the test
  meant for it fail. The functions they were put into have not changed since. None is in a commit. Each was a recorded
  run of its own; the results are in the plan's working log (`plan/tests-real-agents`).
- `python3 -B scripts/test-run-harness-drift.py` (the tests of the script that starts the live checks): 35 passed. Run
  `bedcb814-c3f1-40b7-b142-5141fd168241`.
- `cargo clippy --tests -- -D warnings` for the three crates touched, on the finished stack; the lower PRs also compile
  and lint by themselves. `cargo fmt --check`, the check for unexplained waits in tests
  (`scripts/check-test-sleeps.py`), the rule-tree check (`scripts/spec-for check`) and the instruction-file check
  (`scripts/check-agents-md.py`): clean.

Reused: nothing from before this plan.

Skipped:

- The live checks themselves, as you decided.
- The other end-to-end, app and installer suites. No shipped code changed. The one addition outside the tests, a way for
  a test to ask Farhelm's own Grok version check, is compiled only into test builds.
- macOS: the live checks and the end-to-end tests changed here run only on Linux. In the helm, only a comment changed.
- The review of user-facing text, because none in the app changed.

### Review outcome

- **Code review, one independent reviewer per PR:** no serious finding. The reviewers found five medium and sixteen
  smaller problems, and two follow-up reviews of my fixes found five more small ones. All are fixed in the PR they
  belong to, except the Goose check described above.
- **Review against the written rules:** the whole stack was reviewed. The one thing to fix was the missing dependency
  declaration described above. A second review of that change was clean. The only rule edited is the one you approved.
