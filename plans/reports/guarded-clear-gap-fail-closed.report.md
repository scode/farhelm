### What this was about

In a session started in guarded mode, the agent has to ask before it acts. For Antigravity (ACP), the agent Farhelm runs
directly rather than in a terminal, `/clear` opens a new conversation and then puts that conversation into a mode that
asks. If some of the agent's output was lost between those two steps, Farhelm trusted the last mode the agent had
reported and sent the prompts waiting for the new conversation. The lost output could have said that the switch was
refused, or that the agent had left that mode. A prompt could then run without approvals in a session the user had
started as guarded.

At triage you decided that the session should fail in this case, as it already did when output was lost while it
started.

It is rare: it needs more output than Farhelm keeps, or a single answer over 4 MiB, in the moment `/clear` takes to
finish. No real agent is known to have hit it.

### Things you should know

- **What the user sees now.** The session takes no more prompts, drops each waiting prompt with a warning, and shows
  this error: "Some of the agent's output was lost while the new conversation was being set up, so Farhelm could not
  confirm that it is in guarded mode. No prompts will be sent." The user can go on with Replace, or with Restart where
  the session offers it. The error does not mention either, because Restart is not offered for every session.
- **Other failures during `/clear` get a better warning too.** A prompt dropped because `/clear` failed used to say "the
  agent's session failed to start", which was wrong for a session already running. It now says "the new conversation
  could not be set up". A session that really fails to start keeps the old text.
- **What did not change.** If the output is lost before the agent opens the new conversation, the old one goes on with a
  warning. Sessions that are not in guarded mode also go on with a warning, as before.
- **The plan was blocked once.** The required wording review could not run where the plan was first built. The landing
  monitor ran it elsewhere, on the required model, and answered the block. Both wording changes above come from that
  review.
- **Two product rules changed**, both in the way you confirmed at triage: what lost output does to a `/clear` (R-BWGME),
  and when a guarded session must fail (R-3CZP5).
- **The PR adds a changelog entry**, although the plan called for no release note, because every fix needs one.

### Open questions and possible follow-ups

- **One narrow way to miss a mode change remains.** After the new conversation is confirmed to be guarded, `/clear` sets
  the model and effort again. If output is lost before that request has reached the agent, `/clear` goes on, and a
  report that the agent had left guarded mode could be in what was lost. Prompts would then be sent unless the agent
  repeats its mode in a later answer. This was so before the plan. It is left because the current rule explicitly lets
  `/clear` go on there, and changing that is your decision. Failing the session in that case too would close it, at the
  cost of also failing sessions where nothing had gone wrong.
- **One similar warning still blames the start.** If the agent asks for permission after `/clear` has failed, the
  request is cancelled with a warning that says "after its session failed to start". It is left because it was not one
  of the two texts the wording review covered, and changing it would have needed another review. It is a small wording
  fix.

### The PRs

- #5964: a guarded `/clear` that loses output after opening the new conversation fails the session. Draft, one PR in
  all.

### Checks

Run on the final version:

- The 398 tests of the directly run agent, through the test recorder: all pass (run
  `83ac120d-b505-4906-a384-146925c5f76c`). They cover lost output both while the guarded switch is pending and while the
  model is being set, and both dropped-prompt warnings.
- Lint, formatting, the test-delay check, the changelog format check and the spec tree check: all pass.

Run earlier, on the version before the two wording changes: the old behavior was put back on purpose, and four of the
ten tests selected for that failed, as they should (run `9186b413`; the plan's log kept only this short form of the id).
It was not repeated, because the wording changes do not touch that decision.

Skipped: tests with a real agent, which cannot be made to lose output at the right moment, and desktop app tests, since
the app's code did not change.

Main moved while the plan was blocked. It gained only desktop table layout work, review-queue notes and plan
bookkeeping, so the PR was moved onto it without conflicts.

### Review outcomes

- **Code review:** nothing that had to be fixed. Two documentation points were fixed; the third is the first follow-up
  above.
- **Check against the product rules:** reviewed clean, then corrected locally. After it, two test references and the two
  wording changes were added. No rule changed after the review.
- **Wording review:** run by the landing monitor on the whole PR as it was before the two wording changes. It had two
  findings, the error's text and the dropped-prompt warning, and both were taken. It was not run again, as the answer to
  the block allowed.
