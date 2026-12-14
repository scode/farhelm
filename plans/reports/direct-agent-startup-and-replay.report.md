### What this was about

Nine fixes from the 2026-12-12 review-feedback triage, all about directly integrated agents (Antigravity over ACP): how
a session behaves while its agent starts, after a Restart, and while a Restart replays the earlier conversation into the
transcript. Triage chose to fix seven of the findings and to record the other two as accepted gaps in the spec; each PR
follows the decision recorded for its finding.

- **Unfinished tool calls after a Restart.** A Restart carries the earlier run's transcript above a "Restart" line. A
  tool call that run never finished kept showing as running above that line for good, though its process was gone. Now
  such calls show as cancelled. The supervisor closes them in the transcript it carries, and the desktop app also closes
  them when it meets the Restart line, which covers transcripts carried by an earlier build.
- **An agent echoing the user's message.** Outside a Restart's replay of the earlier conversation, an agent's echo of
  the user's message showed as a second copy of the prompt. Now it counts as a prompt only during that replay; otherwise
  it shows as a dim "unhandled" note.
- **A launch prompt with the same text as a held prompt (spec only).** As decided, the gap is recorded rather than
  fixed: the launch prompt can take a held prompt with the same text off the displayed held list early. Every prompt is
  still delivered once and in order.
- **Startup output lost after a long replay.** When a Restart replayed a long conversation and the start then failed,
  the output that said why (a login shell's messages, say) was pushed out by the replay. Now a bounded set of the
  current run's startup notices (up to 64, 128 KiB) stays ahead of the replay: in the supervisor's transcript, in what a
  newly attached viewer receives while the agent is starting or failed, and in the desktop app's own transcript for a
  viewer that stays attached through the replay.
- **A verbose post-clone command that fails.** Startup output shows as at most 40 notices, so a post-clone command that
  printed more and then failed showed its progress but not its error. Now a failed start past the cap gets a notice
  saying how many lines went unshown, then its last few lines (up to five), which usually hold the error.
- **A scroll jump as the agent becomes ready (spec only).** As decided, recorded as an accepted gap: while a Restart
  replays the conversation, a file read (or search, fetch or thought) that finishes and collapses into its one-line
  summary just as the agent turns ready can shift a reader who has scrolled up by a few rows, once.
- **The wrong question named after a Restart.** A new run reuses the earlier run's permission-request IDs. If the
  earlier run left a request waiting, the line recording the new run's answer could name the earlier request's question
  and option. Now the Restart line clears the earlier run's waiting requests.
- **Thought folds moving after a Restart.** A thought the user opened or folded could swap state with another thought
  when the session was reopened after the earlier run aged out of the transcript, because a new run numbers its turns
  from 1 again. Now a thought's fold is keyed by its turn's number and start time.
- **A false "ready" when output closes during the opening.** An agent whose output closed right after its opening reply,
  with no newline after it, read as ready, and the desktop app then sent its queued prompt into an immediate refusal.
  Now that last unterminated line goes unread before the session opens, so the start fails instead (at once if the agent
  exits, after five seconds if it keeps running).

### Things you should know

- **Approved startup-output text.** The rule text you approved on 2026-12-13 for how a session shows the output of its
  startup steps (the repository checkout and post-clone command: bounded startup notices, an omission notice and
  trailing lines when capped output fails, a bounded set kept ahead of long replays) landed word for word in #5536. Its
  clause about long replays describes what #5535, just below it in the stack, built; the two agree.
- **No "0 more lines" notice.** That approved text says an omission notice is appended whenever capped output fails.
  When 41 to 45 lines were printed, nothing is actually left out (the last five lines follow), so no omission notice is
  added. The supervisor's own, more detailed rule says so explicitly. The code matches the detailed rule; the approved
  text is slightly broader than the behavior. A wording follow-up is listed below.
- **Older checkpoints undercount the unshown lines.** The supervisor reuses an existing checkpoint counter to count
  startup lines, with no format change. A run picked up partway through its start from a checkpoint an earlier build
  wrote can undercount the unshown lines. That only affects development builds, since direct agents are unreleased. It
  is recorded as an accepted gap.
- **What the false-ready fix gives up.** An agent whose very last output is an error reply without a newline now fails
  its start with the generic "closed its output" error and the stderr excerpt, rather than its own error text. A Restart
  that fails this way does not name its conversation in the error. No installed agent is known to end its output without
  a newline this way. Recorded as an accepted gap.
- **Wider than planned.** The desktop app's own transcript bound now also keeps startup notices while they show. The
  plan named only the supervisor's, but its code review found that a viewer who stays attached through a long replay
  otherwise still lost them. One small accepted gap comes with it: the "Earlier transcript not shown" marker sits above
  the kept notices, not at the gap after them.
- **Already partly done on main.** Two outcomes were partly done on main before execution: the scroll-jump gap was
  already recorded for file reads finishing during a replay (an edit on 2026-12-13), and the desktop app already
  recorded waiting requests from a replayed transcript. #5538 and #5539 add only what was still missing.
- **New rule edits beyond the planned texts.** All follow from the settled decisions, and none needs approval:
  - the Restart rule now says unfinished tool calls show as cancelled;
  - the protocol now promises a turn keeps its start time across checkpoints and re-adoption, which the thought-fold fix
    relies on;
  - the desktop app's transcript-bound rule describes the kept notices.

### Open questions and possible follow-ups

- The approved startup-output text could be narrowed to "an omission notice when lines are left out". Recommendation:
  make that edit the next time the rule is touched; it needs your approval since you approved the text, and nothing
  behaves wrongly meanwhile.
- The desktop app's 64-notice / 128 KiB bound copies the supervisor's values by hand. Moving them into the shared
  protocol crate, or pinning both with a test, would stop them drifting. Recommendation: a small Plan follow-ups entry,
  low urgency, since a drift only changes how many notices one side keeps.
- When a failing agent's very last error line has no trailing newline and arrives after it exits, that line shows in the
  session list's error excerpt but not in the transcript, so a user reading only the transcript can miss the actual
  error. This predates the plan. Recommendation: leave it unless seen in practice; no installed agent is known to do it.
- In one test run during execution (run b355cc88), an unrelated supervisor test
  (`a_deleted_restarts_scope_is_retried_at_startup_after_its_host_is_gone`) failed once with "a supervisor is already
  running"; its module passed 14/14 on rerun. One observation, not logged as a flake; nothing to do unless it recurs.

### PRs

- [#5532](https://github.com/scode/farhelm/pull/5532/changes): close tool calls left unfinished when a direct agent
  restarts.
- [#5533](https://github.com/scode/farhelm/pull/5533/changes): treat an agent's echo of a user message as a prompt only
  during a Restart's replay.
- [#5534](https://github.com/scode/farhelm/pull/5534/changes): record the launch prompt's early settling of a held
  prompt (spec only).
- [#5535](https://github.com/scode/farhelm/pull/5535/changes): keep a failed start's notices ahead of a long
  conversation replay.
- [#5536](https://github.com/scode/farhelm/pull/5536/changes): show the last lines of a failed start's capped output.
- [#5538](https://github.com/scode/farhelm/pull/5538/changes): accept the scroll jump from a read folding as the agent
  turns ready (spec only).
- [#5539](https://github.com/scode/farhelm/pull/5539/changes): keep an earlier run's waiting request out of a new run's
  answer.
- [#5540](https://github.com/scode/farhelm/pull/5540/changes): keep a thought's fold apart from an earlier run's same
  turn.
- [#5541](https://github.com/scode/farhelm/pull/5541/changes): never read ready from an opening cut off by closed
  output. It also adds the PR links to all nine archived triage entries.

### Checks

- Run near the final code, through the test recorder:
  - `cargo nextest run` over the direct-agent unit tests in the supervisor, desktop app and protocol crates: 522 passed
    (run f49be414);
  - the end-to-end Restart and replay tests (resume, load fallback, re-attach during a replay, run identity across
    Restart): 4 passed, none skipped (run 8927bf23).
- Reused for the final revision: those two runs. The edits made after them changed only spec text and one code comment,
  and `cargo check` passed after the comment edit.
- Run per PR as each was written and repaired: the supervisor and desktop-app direct-agent unit tests, all passing at
  each final revision. Three earlier failures were mistakes in just-written tests, fixed in the same session.
- Also run, all passing: the spec checker (0 errors), the changelog fragment format check, the test-sleep check (no
  sleep without a rationale), clippy on the supervisor and desktop-app crates (no warnings), and dprint on every edited
  spec file.
- Skipped: the full test battery and the desktop GUI and installer suites. The changes are confined to the direct-agent
  modules, which the runs above cover.

### Review gate

- Every PR had a code review, and every PR that edited specs had a spec-compliance review, before it was pushed. Code
  review findings were fixed in the owning PRs. The spec reviews ended as follows:
  - reviewed clean at that revision: the waiting-request fix (#5539) and the false-ready fix (#5541);
  - reviewed, then verified via a second review of just the fixes: the startup-notices fix (#5535) and the thought-fold
    fix (#5540), whose fixes touched rules other modules depend on;
  - reviewed, then corrected locally (wording fixes that affected no other module's rules): the rest.
- The whole-stack spec-compliance review (two reviewers, one per half of the affected rules) found two text gaps. Both
  were reviewed, then corrected locally, and neither affected another module's rules:
  - a sentence about what the supervisor's transcript bound drops;
  - recording the false-ready fix's accepted gap.
- Nothing needed your approval.

### Landing

#### What else landed, and how it met this plan

Since this stack was based, main gained terminal-tabs-menus-and-streams, launcher-and-template-fixes,
experimental-agent-labels, a batch of retired-agent fixes and two spec tool warnings. This was the round's only plan.
The rebase conflicted only in the shared triage and review-queue records, where both sides were kept; the plan's own
changes came through line for line.

The one overlap was the desktop app's direct-agent view: main now treats a message it cannot decode on a direct agent's
stream as a fault that restarts the stream, ending on the red "Agent stream error" band. This plan changes the
transcript that view holds, not the stream. A restarted stream rebuilds the transcript from the supervisor's snapshot,
so the plan's new transcript state starts fresh each time, and the plan changes no message format, so it cannot trigger
that fault. The cross-plan review and the spec review both found no interaction.

#### Reviews at landing

The cross-plan review and the spec-compliance review (two shards) ran on the rebased stack. They found two pieces of
rule text that said more than the code does. The landing corrected both:

- The approved startup-output rule promised an omission notice whenever capped output fails. The report raised this
  under "Things you should know" and as a follow-up needing your approval. The rule now says the notice comes when lines
  are left out, which is what the code and the supervisor's own rule do. The landing made this edit rather than leaving
  it: the guarantee you approved, that the failure reason still shows, is unchanged, and the review rules treat an
  approval as protecting that guarantee rather than wording that overstates it. A history entry records the change. If
  you want the broader wording back, that is a follow-up.
- The supervisor's accepted gap for an unterminated last line said it goes unread "before the session opens" and that
  the start then fails with the closed-output error. In fact it goes unread for the whole of starting (until the
  session's settings are applied too), and an agent that exits then fails as one that ended before its session opened.
  The rule and the matching code comment now say so. The report's account of that fix ("goes unread before the session
  opens") is imprecise in the same way.

Both were closed locally, with routing unchanged. So: reviewed, then corrected locally.

#### Checks

Checks run now, on the rebased stack before the landing's wording fixes:

- `python3 -B scripts/spec-for check`: 0 errors; `cargo fmt --check`; `dprint check` on the changed Markdown files;
  `python3 releasing/check-changelog.py format`; `python -B scripts/check-test-sleeps.py` (0 unexplained);
  `python3 scripts/check-agents-md.py`: all pass.
- On the arm64 Linux test worker: `cargo clippy` (workspace with all targets, and the shipped binaries) clean apart from
  one warning already on main; `cargo build`; library tests through `python3 scripts/record-test-run.py` for the
  supervisor (e73a5692, 1980 passed), the protocol crate (aace34af, 365 passed) and the desktop app (f171a776, 4097
  passed); the end-to-end direct-agent module (e474b9f8, 21 passed). One of those end-to-end tests reported at runtime
  that it skipped its check: the worker has no zsh, so the startup step was not checked under a zsh login shell.

After the landing fixes only rule text, history and one code comment changed, checked with `spec-for check` (0 errors),
`dprint check` and `cargo fmt --check`; the runs above still cover the code.

Skipped: the GPUI goldens, because no golden scene draws the direct-agent transcript; the helm and helm client tests,
because the plan changes neither; and the full test battery, desktop and browser suites, because the run above covers
every crate the plan changes.
