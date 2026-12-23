## What this was about

Three independent small gaps, which you kept together when you narrowed this plan on 2026-12-22:

1. **Host states.** Farhelm refuses to set up or update a host that is stopped, being deleted, owned by another Farhelm
   and so on. A state added later would have been allowed without anyone deciding that. Nothing was wrong for users yet.
2. **Custom flags with a bare `--`.** Agents read every word after `--` as plain text. Farhelm put its own options after
   your Custom flags, so with a `--` in them Claude, Codex, Muse and OMP got Farhelm's options as prompt text. Farhelm
   lost track of the conversation and Restart didn't resume it. Codex also lost its effort, trust and API endpoint
   settings, and ran with whatever Codex was set up with on the host.
3. **Checkout Trash.** Emptying a sandbox's checkout Trash didn't count as activity. The sandbox could be suspended for
   being idle in the middle of it, and the window then said that the answer was lost.

What changed:

1. Adding a host state now breaks the build until someone decides about setup and about Update. A lint keeps anyone from
   covering a new state with a catch-all. Every state that exists today behaves as before.
2. For all six agents that offer Custom (Claude, Codex, Muse, OMP, Grok Build and Antigravity (TUI)), Farhelm's own
   options and the choice of conversation now go before the `--`, on a fresh start, a named conversation and Restart.
   Your words after it stay last, unchanged. Only an initial prompt still comes after them (see the open questions).
   Flags without a bare `--` give the same command as before.
3. A request to empty the Trash counts as activity until the host answers or the request fails, also after the window
   was told that the host timed out.

## Things you should know

- **New Codex sessions with `--` in Custom flags can change endpoint.** Where an API endpoint and credential are
  selected for them in Farhelm, they now use those. Before, they used the host's own Codex setup. The changelog says so.
- **Folder trust now takes effect in new Codex and Muse sessions with `--`.** Before, the agent read the option as text.
  It is the choice already made in Farhelm, so no folder is trusted that you didn't choose to trust.
- **Existing sessions with `--` aren't repaired**, as you accepted on 2026-12-22. Restart stays unavailable where
  Farhelm never learned the conversation. In a few cases Farhelm knows the conversation and offers Restart, but the
  agent still doesn't resume it, and Farhelm doesn't say so. Grok Build and recent Antigravity (TUI) sessions resume as
  before. Existing sessions keep their saved command, and so do copies: plain Replace, `farhelm agent clone` and
  `farhelm spawn --inherit-agent`. A new session, Clone, Replace with, or Restart with after a changed setting or an
  entered conversation ID gets the fix.
- **The spec edits go further than the plan listed.** Twelve more rules promised that every session resumes, or listed
  the accepted exceptions without these older sessions: mostly the rules on Restart and on tracking conversations, and
  some on Codex and Muse. The spec reviews found them, and execution added the exception to each, relying on your
  acceptance. No behavior changed with it, and the spec history records why. About a dozen more general statements, for
  example that Restart is greyed out when a session can't resume, still don't mention the older sessions. Execution left
  those alone, because the main rules state the exception. I recommend no follow-up.
- **Emptying the Trash counts as activity until the host answers, not until the files are gone.** The host answers once
  the folders are moved aside, and removes them after that. If the sandbox is suspended an idle interval later, the
  removal continues after Resume. The plan left this out on purpose.
- **A host that stays connected but never answers a Trash request keeps its sandbox awake** until the request fails.
  This follows from counting until the host answers, which the plan asked for.
- The TODO entry behind this plan is gone, as the plan asked. Its fourth part, limits on importing a configuration file
  and refusing impossible host IDs, is carried by two other plans: `config-bundle-unpack-oom-cap` has landed, and
  `config-bundle-snapshot-cap-invariants` was in progress when this report was written.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **An initial prompt together with words after `--` still doesn't arrive cleanly.** Farhelm adds the prompt at the very
  end, after your words. Antigravity (TUI) then gets its whole prompt option as text instead of a prompt. The other
  agents get your words, another `--` and the prompt as separate pieces of text. What each agent makes of that wasn't
  tried. This was so before, and the plan put it out of scope. I recommend leaving it until someone runs into it: I
  expect the combination to be rare, and fixing it needs a change in how the host starts agents.
- **No live run shows an agent accepting the new order.** The tests check the exact commands Farhelm composes, and the
  plan ruled out live-agent runs. Antigravity (TUI) has a live case with `--`, adapted to the new order, which the next
  run of the real agent tests will exercise. The other five have none, and the plan left adding them out of scope. A
  finding about the missing Grok Build case is already in the review queue
  (`trailing-grok-drift-omits-delimited-custom`). I recommend widening it to Claude, Codex, Muse and OMP when it is
  picked up.

## The PRs

- [#5995](https://github.com/scode/farhelm/pull/5995/changes): a new host state must be decided for setup and Update
  before Farhelm builds.
- [#6005](https://github.com/scode/farhelm/pull/6005/changes): Farhelm's options go before a bare `--` in Custom flags.
- [#6006](https://github.com/scode/farhelm/pull/6006/changes): emptying the checkout Trash holds off idle suspend.

## Checks

Run now, each on the PR it belongs to:

- Host states: a temporary extra state made all three checks (is the host up, does another Farhelm own it, is its
  identity settled) fail to build, and with catch-alls added the lint reported all three. The helm's provisioning tests
  passed (488, run `3f02c744-bf3c-40b9-a79c-2f17f41ae4a5`). Only comments changed afterwards.
- Custom flags: the helm's launch, folder trust and YOLO tests passed (70, run `2e0decb6-b62d-47cf-8bc8-1e039fc1e3a0`),
  as did the supervisor's test of restart commands (run `c35991bb-5553-4198-8a75-bb60c4b6f3db`) and two offline tests of
  the live-agent harness (run `a1173761-be2f-4b14-aaf5-c57bcc32ee6d`). Six deliberately broken versions of the code each
  failed tests meant to catch them.
- Trash: the Trash and idle suspend tests passed (15, run `2e051fe3-6dd1-4e63-9448-d58a8dd6c883`). Three deliberately
  broken versions (no hold, a hold that ends with the window's timeout, a hold that never ends) each failed the extended
  test.
- `cargo clippy` with warnings as errors on the changed crates, `cargo fmt --check`, the test sleep check, the changelog
  format check, `python3 scripts/check-agents-md.py` (one warning that was there before) and
  `python3 -B scripts/spec-for check`: no errors.
- `dprint check` complains only about the frozen triage archive, as it did before.

Reused: nothing from outside this plan.

Skipped:

- The rest of the helm, supervisor and end-to-end tests: the changes are confined to the host state checks, how agent
  commands are composed and the Trash request, and the tests of those ran.
- The desktop app's tests: none of its code changed.
- Live-agent runs: the plan ruled them out, as said above.

## Review gate

- Code review: a fresh Opus reviewer at high effort for each PR found no behavior bug. All findings but one were fixed:
  three docstrings in the first PR, five low ones in the second (a test that could pass for the wrong reason, comments,
  the changelog's structure) and three wordings in the third. The exception is a style nit in the first PR, whose
  suggested form the lints refuse.
- Spec-compliance review: fresh reviewers read the second PR and then the whole stack. The second PR's reviews asked for
  the exceptions described above. The final review of the whole stack found nothing for you to decide and one wrong
  sentence. It said that no older session with `--` can resume. Grok Build sessions can, and so can Antigravity (TUI)
  sessions saved after Farhelm began putting its conversation option before the `--` (#5021). It was corrected locally
  with the reviewer's own wording and checked, without another review.
- User-facing text review: one new error message and three reworded ones, in two passes. Nothing else in the app's
  wording changed. They are the errors that `farhelm agent clone` and `farhelm spawn --inherit-agent` print when Farhelm
  can't change the folder trust in a session's saved command. The fix itself needed two of them, and execution reworded
  the other two along with them because they appear in the same place. The second pass had two suggestions, which were
  taken as proposed.

### Landing

#### What else landed

This plan was one of seven that landed together, in this order: remote localhost links on the Mac
(`non-strict-loopback-mac-refusal`, #6009), permission requests after lost agent output (`acp-gap-stale-tool-actions`,
#6002), ended sessions whose agent process Farhelm refused for good (`exited-unusable-direct-agent-unknown`, #6008),
sandbox size on approval cards (`agent-launch-env-card-size-prepare`, #5993), warnings about old agent settings
(`clear-withheld-credentials`, #6003), three small gaps around hosts and launches (`helm-hosts-and-launch-gaps`, #5995,
#6005 and #6006), and choices and processes lost with an agent's background process (`direct-agent-host-loss`, #6001,
#6004 and #6010).

Nothing that reached main after this plan was built changes host states, Custom flags or the checkout Trash in a way
that conflicts with this plan, and none of the round's other plans does. The rebase left the code as it was.

#### The landing's review

Four reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs. Three more
reviewers checked how the seven plans and the recent changes on main work together: one for the desktop app, one for the
helm, and one for the supervisor and the protocol. They found nothing to fix here.

The executor's report still stands, with two exceptions. Its test runs were made before the rebase. The suites under
Checks ran on the rebased code. The executor's runs with parts of the change deliberately broken were not repeated. It
also says that `config-bundle-snapshot-cap-invariants` was in progress. That plan stopped once because its required
wording review couldn't run on the executor's machine. The landing monitor has since run the review and answered the
block, and an executor has taken the plan up again. It hadn't landed when I wrote this.

#### Leftover

Both are open points in the executor's report.

- **An initial prompt together with words after `--` in Custom flags still doesn't arrive cleanly.** It was so before. I
  left it for the executor's reason: the plan put it out of scope, and fixing it needs a change in how the host starts
  agents.
- **No live run has shown an agent accepting the new order of options.** I left it because the plan ruled out live agent
  runs, which cost paid turns. The next run of the real agent tests covers it for Antigravity (TUI). I agree with the
  executor that the finding about Grok Build's missing test should be widened to Claude, Codex, Muse and OMP when it is
  picked up.

#### Checks

Checks run now, on Linux, on the round's seven plans together. The code that landed is the same as in commit 62b530b1.
The commits on main have other IDs, and main also gained two small changes meanwhile, to the agents' records tool and to
planning documents, which do not touch this code. Part of the checks ran just before the landing's own fixes, on commit
4bc0c3a6. After that commit only one fix changed code, the one for a refused process after a failed Delete. It is in the
supervisor alone, and the supervisor's checks were run again with it. The other fixes changed comments and the wording
of rules.

On the version that landed:

- The supervisor library suite, `cargo nextest run --locked -p farhelm-supervisor --lib`, on a boat sandbox: 2209
  passed, and the 12 others are ignored by design (run 275b660b-6e70-4450-92a2-8341ac1ad429).
- The new test for that fix, run once with the fix taken out, on a boat sandbox: it fails as it should, because the
  session shows as ended again (run 419b34e1-d746-4ae9-b55d-0189bca9647b).
- `cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings` passed, on a boat sandbox.
- End-to-end tests with real helm and supervisor processes, on a boat sandbox:
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(MODULES)::/)'` with the modules `direct_agents`,
  `session_lifecycle`, `agent_relay`, `host_connection`, `host_restarts`, `structured_launches`, `restart_with_resume`
  and `merged_hosts`: 181 passed (run 5ee15e6d-8fb7-487a-ad3a-c23aca4c575e). One of them printed `SKIPPED`: the sandbox
  has no zsh, so the connection to a remote host whose login shell is zsh was not checked.
- `cargo fmt --all --check` and `python3 -B scripts/spec-for check` passed.

Just before the landing's fixes:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 5008 passed in all (runs ecd32f7d-f47d-4847-9e57-d02107f4eb88 and 416d6dd9-a42b-47ce-9fbb-2d1c46abc87a).
  The 4 other tests in the suite are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2349 passed, and the 2
  others are ignored by design (run dcfe23fa-5454-418d-a8f4-cc5f630a4bf1).
- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2600 passed, and the 13 others are ignored by design (run 4e2df822-29eb-42b3-9d6c-a86323fa18ce).
- The tests of the terminal model and of the command that starts a session from another one,
  `cargo nextest run --locked -p farhelm-grid-model -p farhelm --lib --test links --test model --test paths --test fixtures --test spawn_cli`,
  on a boat sandbox: 156 passed (run 5b9f07d0-bfe3-4339-bd99-939cbdc7a994).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py`, which compares every scene of the app with its reference picture: all match
  (run 17da28bc-7ed9-4fed-ad6f-291e9dbfdac9).
- `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py` passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only an older entry in the archive of triage
decisions. That file's older records are not edited, so it was left alone.

Reused: no executor run is counted here as a pass of the landed code. The executors' runs with parts of a change
deliberately broken were not repeated. They show that the new tests notice the problems, on the code before the rebase.

Skipped:

- The other end-to-end tests, the smoke test that drives the real app, and the installer and provisioning tests. The
  library suites and the end-to-end tests above cover the code this round changes.
- A Mac. The landing has none, so the change to remote localhost links ran only in its unit tests.
- Live agents, which cost paid turns.
- On-demand CI. Landing does not require it.
