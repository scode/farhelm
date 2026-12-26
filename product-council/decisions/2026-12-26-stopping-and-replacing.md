# When should ending or replacing work require confirmation?

- Outcome: tentative
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `replace-with-omits-conversation-loss.md`, `restart-replace-discards-sessions-unasked.md`,
  `repeated-restart-replace-deletes-refused-session.md`, `interrupted-sessions-deleted-without-question.md`,
  `stop-ends-working-agent-without-question.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When should ending or replacing work require confirmation? Earlier rules allow immediate tabless deletion and limit
Restart prompts to working agents. On Dec 24 you favored few exceptions to Skip confirmations.

## As the user

A retry can turn a refused restart into replacement. A batch can delete history or stop running work without asking.

## Decision

With confirmations enabled, ask once per batch for any replacements, all session deletions and stopping working agents
or live shells. Ask on individual actions too. Two members also want Stop to ask when the agent’s status is unknown.
Explain conversation loss before replacing. Skip confirmations still applies except for existing mandatory questions.
Even with Skip, retry a missing conversation and leave it out of the batch if still missing. Explicit Replace remains
available.

## Why

A retry should not turn into deletion. Extra prompts can slow routine cleanup. Honor normal Skip rules elsewhere, even
though that leaves some accidental loss possible.

## Where the members differed

One initially preferred fewer prompts. All ultimately favored consistent deletion questions and separate handling of
missing conversations. Two wanted to include unknown status. The maintainer's options were expanded after debate to
include Ask on every Delete and Protect retry as well.

## Members' answers

### A, first answer

#### As the user

My server rebooted. I mark ten interrupted sessions to bring them back.

- If I hit Delete, which is on the same bar, all ten go at once.
- If I press Restart/Replace, I expect my sessions back. I'd be upset to find three swapped for empty ones, or to lose
  one that Farhelm had just refused to resume.
- With Replace with, I'd want to know that the old conversation won't carry over.
- When I press Stop on a working agent, I mean it. A question there would mostly annoy me.

#### Decision

- Replace with says when a conversation will be lost.
- Restart/Replace asks once if it would replace anything, and lists which sessions restart and which are replaced. This
  covers a second press after a failed resume.
- Deleting interrupted sessions asks, from the row menu and the marked bar.
- Finished sessions still delete at once, and Stop stays immediate.
- Skip session confirmations still skips the new questions.

#### Why

In these cases Farhelm picks the outcome, or a reboot ended the session and not the user. An all-resumable batch still
runs without a question. This revises the maintainer's earlier choice that Restart/Replace runs immediately, which
didn't discuss this loss.

I wouldn't use option B's "resumable" test for Delete. Many normally finished sessions can also resume, so routine
cleanup would start asking.

Stop says what it ends, and Restart can often resume the conversation.

#### What the user would still run into

- A slipped Stop ends a running turn, build or shell command. Asking while the agent works would remove this.
- A slipped Delete on a finished session loses its output and attachments. Asking every time would remove it, at a daily
  cost.
- With confirmations skipped, a second Restart/Replace can still replace a refused session. Farhelm would have to
  remember that a conversation existed.

#### Doubts

Restart already asks about a working agent, so the maintainer may want Stop to match.

Option: other Confidence: unsure Limits: avoidable

### A, final answer

#### As the user

After a reboot I press Restart/Replace on ten sessions. Two fail because a disk isn't mounted. I mount it, press again
and expect them to resume, not to come back empty.

If I choose Replace on one session myself, I've said what I want.

If I press Stop by mistake during a long build, I'd want a warning.

#### Decision

- **Stop** and **Stop and suspend** ask for a working agent, an agent whose status is unknown, and any live shell. Idle
  or waiting agents stop at once.
- **Delete** asks for every session, finished ones included, from the header, row menu and marked bar. A batch asks
  once.
- **Replace with** says when Farhelm's link to the conversation will be lost.
- **Restart/Replace** asks once if it would replace anything, and lists what happens to each session.
- **Skip** still skips all of these, beyond today's exceptions.
- **Retrying a refused resume** checks for the conversation again. If it is still missing, the batch leaves that session
  out, even with Skip on.
- **An explicit Replace** on that session still works. It asks normally, and acts at once with Skip on.

#### Why

A shell can look quiet during a long build, and closing a shell tab already asks. For agents, asking only when needed
keeps the question from being clicked away unread.

The retry rule isn't a new exception to Skip. The user asked to restart, and Farhelm knows that a conversation existed.
An explicit Replace names the outcome.

#### What the user would still run into

- With Skip on, a batch replaces sessions that never had a resumable conversation, losing their output and attachments.
  Asking would prevent it, but the user turned questions off.
- A working agent misread as idle stops unasked. Asking for every live agent would prevent it, at a daily cost.
- An empty shell prompt still asks. Checking for a running command might avoid that.

#### Doubts

The added questions on Stop and finished sessions may be more than the maintainer wants.

#### What changed

I took C's point that an unknown status should ask, since Farhelm can't claim the agent is idle. Otherwise we now agree.
I still rate the limits `avoidable`, because lost output isn't small.

Option: other Confidence: unsure Limits: avoidable

### B, first answer

#### As the user

After a reboot I mark ten interrupted sessions and press Restart/Replace. Two fail because their conversations are
unavailable. I reconnect the disk and press the same button again. I’d expect another attempt to resume them. Getting
two empty sessions with familiar titles would be a nasty surprise.

I’d also expect Stop to warn me before ending a long-running task, especially when Restart already does.

#### Decision

Choose A, and apply the header’s Delete confirmation consistently to every session, including finished ones. Show which
sessions will start fresh before a batch runs, even with confirmations skipped, and let me retry finding a previously
missing conversation.

#### Why

An ended session can still hold valuable output and attachments. Whether it can resume is a poor dividing line for
protecting those. Replace with should explain that I lose Farhelm’s link to the conversation, without claiming the
agent’s own history is erased.

A missing conversation file can durably withdraw the resume offer. Rechecking the recorded conversation before
replacement would give a repaired setup a chance to work again.

Ask once per batch. For Stop and Stop and suspend, ask about working agents and live shells. A quiet shell can be
running a command. Respect Skip session confirmations and the existing mandatory exceptions.

#### What the user would still run into

Activity detection can mistake a busy agent for an idle one. Protecting against that would mean asking before every live
agent Stop. I’d accept the extra question for uncertain activity, but keep clearly idle agents quick to stop.

#### Doubts

A missed activity signal can still cost running work. I’m unsure whether avoiding repetitive questions justifies that
risk for Stop.

Option: other Confidence: unsure Limits: avoidable

### B, final answer

#### As the user

After a reboot, I reconnect a missing disk and retry Restart/Replace. I expect another attempt to recover my
conversations. If I want to abandon one and start fresh, I can choose Replace myself.

A finished session can still contain the only copy of output I need. A quiet shell might still be running a long build.

#### Decision

Ask before deleting any session, finished or interrupted, and before stopping a working agent or live shell, including
Stop and suspend. Ask once for a batch containing replacements and identify them. Replace with explains the lost
conversation link.

Honor Skip and existing mandatory questions. Retry a withdrawn Resume against the original conversation. If verification
fails, leave that session out of the batch and offer explicit Replace, even with Skip on.

#### Why

An explicit Replace expresses intent to start fresh. Retrying a failed recovery doesn’t. The distinction belongs in what
the batch can do, without another exception to Skip.

Preserve the evidence needed to retry a missing file. A temporary read error should keep Resume available. Pi and OMP
currently lose the recorded location on either failure.

A shell’s activity estimate cannot reliably distinguish a quiet command from an idle prompt. For agents, follow
Restart’s working-status rule.

#### What the user would still run into

An idle shell asks unnecessarily. A working agent misreported as idle can still lose work. Asking about every live agent
would prevent that at the cost of frequent prompts.

With Skip on, ordinary replacements proceed immediately. Show their targets before the press.

#### Doubts

The tradeoff around unreliable agent activity remains close.

#### What changed

A’s explicit distinction between retry and individual Replace settles that point for me. C’s proposed unknown-status
prompt is defensible, but Restart currently treats unknown as unconfirmed activity and proceeds immediately. I’d keep
those controls consistent.

Option: other Confidence: unsure Limits: avoidable

### C, first answer

#### As the user

After a host reboot, my sessions show as interrupted. I open "Replace with…" to change models and see no mention that my
resumable conversation will be discarded. Or I mark ten interrupted sessions to revive them: if I hit "Restart/Replace",
sessions that can't resume silently lose their scrollback and attachments; if one fails resume because a folder wasn't
mounted, retrying the same button silently deletes it; if I misclick "Delete" right beside it, all ten vanish unasked.
And if I misclick "Stop" on an agent mid-task—or "Stop and suspend" on a sandbox—my running turn and builds die
immediately, even though Restart and Suspend both ask.

#### Decision

Show conversation loss in "Replace with…" for ended sessions too. Ask once before bulk "Restart/Replace" replaces any
session (never silently replacing a session whose resume just failed), make row-menu and bulk Delete ask for ended
sessions just as the session header already does, and make Stop and Stop and suspend ask for working agents or live
shells—all respecting "Skip session confirmations" and existing mandatory guards.

#### Why

These behaviors contradict each other across adjacent controls: header Delete and plain Replace already ask for ended
sessions, and Restart and Suspend already ask for working agents. Unifying row/bulk Delete with header Delete
(`Asks::UnlessSkipped`) simplifies code and removes the "exited vs. interrupted" split. Bulk "Restart/Replace" already
has the confirmation modal (`bulk.rs`), and `stop::asks` already feeds single Stop, bulk Stop, and Stop and suspend
(`environment.rs`). Leaving a withdrawn-resume session out of unconfirmed bulk Replace (as `R-CH7N8` already does for
un-copyable sessions even when skipping confirmations) closes the retry trap cleanly.

#### What the user would still run into

- Stopping a live shell sitting at an empty prompt asks once unless confirmations are skipped (necessary: Farhelm cannot
  reliably tell an idle prompt from a quiet running build).
- Harnesses with weak activity detection can still be stopped while working (necessary, same as Restart).
- After restoring a missing conversation folder, a withdrawn resume still needs "Restart with…" unless Farhelm re-checks
  the stored path on retry (avoidable, rare).
- Deleting a single exited non-resumable session from the row menu adds one confirmation unless confirmations are
  skipped (avoidable, minor since header Delete already asks).

#### Doubts

Asking on Stop for every live shell and on row-menu Delete for exited non-resumable sessions adds a prompt for users who
keep confirmations on; a sensible maintainer could narrow Stop to working agents only or prefer Option B.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

After a host reboot, my sessions are interrupted. "Replace with…" never mentions losing my resumable conversation. If I
mark ten sessions and click "Restart/Replace", non-resumable ones silently lose scrollback and attachments; if one fails
resume because a disk wasn't mounted, mounting it and pressing "Restart/Replace" again should retry resuming—never
silently delete it. Misclicking "Delete" right beside it wipes all ten unasked, though Delete in the header asks. And
clicking "Stop" (or "Stop and suspend") on a working agent or live shell kills running work at once, even though Restart
and Suspend ask.

#### Decision

Warn about losing Farhelm's conversation link in "Replace with…" for ended sessions. Ask once before bulk
"Restart/Replace" replaces ordinary non-resumable sessions, and always retry a missing conversation file on the next
press—if it is still missing, leave that session out of the batch pointing to its own explicit Replace, even with
confirmations skipped. Make row-menu and bulk Delete match the header by asking for every ended session (finished or
interrupted). Make Stop and Stop and suspend ask for working or unknown-status agents and live shells, leaving clearly
idle agents immediate. Respect "Skip session confirmations" and existing mandatory guards everywhere else.

#### Why

All three members now converge here. Matching header Delete (`Asks::UnlessSkipped`) gives one predictable rule and
protects finished sessions' scrollback, attachments, and resume links while Skip remains the opt-out. Asking on Stop for
working/unknown agents and live shells—but not idle agents—matches Restart (`R-ZHVGQ`) and recognizes that a quiet shell
can hide a running build. Keeping saved locators (fixing Pi/OMP's `verify_report_only_resume`, which currently drops
`session_file` even on read errors) separates a retry from an explicit single Replace without adding a Skip override for
ordinary mixed batches.

#### What the user would still run into

- Stopping a live shell at an empty prompt asks once unless confirmations are skipped (necessary: Farhelm cannot
  distinguish an idle prompt from a quiet command).
- An agent on a harness with weak activity detection that reads Idle while working stops unasked (asking on every live
  agent would avoid this but cause the click-through fatigue `R-ZHVGQ` rejected; small for typical Claude/Codex users).
- Deleting a single finished session from its row menu adds one confirmation unless Skip is on (small; header Delete
  already asks).

#### Doubts

Adding prompts to Stop on live shells and row-menu Delete on finished sessions adds daily friction when confirmations
are on, so the maintainer may still prefer fewer prompts.

#### What changed

No substantive change—A, B, and I have now aligned on consistent Delete for finished and interrupted sessions,
busy/unknown agent and live-shell Stop, respecting Skip on ordinary batches, and keeping missing-file resumes retryable
(leaving still-missing ones out of bulk Replace to require explicit individual Replace even with Skip on). Verified
Pi/OMP's `verify_report_only_resume` also drops `session_file` on read errors and included fixing it. Held `unsure`
given the friction tradeoff.

Option: other Confidence: unsure Limits: small
