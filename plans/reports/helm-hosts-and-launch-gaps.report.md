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
