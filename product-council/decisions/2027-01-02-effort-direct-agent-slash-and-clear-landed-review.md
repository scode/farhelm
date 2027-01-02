# Is the effort to make chat queuing, stopping and clearing predictable finished?

- Outcome: confident
- Reserved: yes, only the maintainer starts, changes direction, pauses, resumes or finishes an effort
- Asked by: landed-plan review of effort:direct-agent-slash-and-clear
- Commit: 6420e3380dc5e332cb38dd032173d9ab965b3683
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

In December, sending messages, stopping the agent and starting a fresh conversation kept breaking in new ways, because
Farhelm guessed what had become of a message, what a slash command meant and what a Stop was aimed at. The maintainer
started an effort with five steps to end that. All five have landed.

Should the effort end here, stay open with nothing scheduled, or be reconsidered because open reports on these topics
remain?

## As the user

You send, stop and clear all day. You want messages to go where you sent them, Stop to stop what you see and `/clear`
never to eat what you wrote. Whether the effort is open changes nothing on your screen.

## Decision

**Confident, as advice to the maintainer. Finish the effort.** The remaining reports stay in the review queue and are
decided one by one. Reopen it if Farhelm starts misreading messages, commands or stops as a pattern again.

- _Limits:_ None that follow from finishing. Two open reports deserve early triage either way, because ordinary use
  reaches them: typing `/c` and Enter runs `/clear` at once, and after a `/clear` nothing names the old conversation or
  says how to get back to it. Keeping the effort open was turned down because it only keeps asking for a next step.
  Another redesign was turned down because the remaining reports don't share one cause.

## Why

The old guessing code is gone. The host records what became of each message, the menu remembers what was picked and a
stop names its target. The written rule for the slash menu has grown from about 1,000 to about 1,800 words, test
references included, mostly because features such as `/compact` and permission choices were added. The members sampled
the open reports and didn't sort all of them.

## Where the members differed

All three recommended finishing from the start. A first counted the two reports named above as a limit that matters. In
the debate all three agreed that they exist today and can be scheduled either way, so they stand beside this decision.
The best argument against finishing: several reports about Escape or permission choices could turn out to share a cause.

## Members' answers

### A, first answer

#### As the user

I send, stop and clear all day. I want messages to go where I sent them, Stop to stop what I see, and `/clear` never to
eat anything I wrote. I don't care whether an effort is open. I care whether these things still surprise me.

#### Decision

Finish the effort. Handle the remaining reports one by one through normal triage, and reopen it only if messages,
commands or stops start being misread again.

#### Why

The effort had a clear aim: stop guessing what became of a message, what a command meant and what a Stop was aimed at.
All five steps landed. The reviews of the message and menu steps recorded that the old guessing was gone, and this last
plan's failures were ordinary setup and recovery bugs.

I read about ten of the open reports. They are mostly lost or damaged output, missing warnings, misleading wording and
menu defaults. Another redesign wouldn't fix those as a group.

The slash menu rule has grown back to about 1,800 words. That's worth watching, but the growth I saw comes from added
features such as `/compact`, permission choices and scrolling help. Keeping the effort open wouldn't shorten it.

#### What the user would still run into

Two open reports deserve early triage, because ordinary use reaches them:

- Typing `/c` and Enter runs `/clear` at once (`bare-slash-enter-runs-clear.md`).
- After `/clear`, nothing names the old conversation or says how to return to it (`clear-leaves-no-way-back.md`).

Together, one hasty Enter can seem to lose an hour's conversation. Nothing fundamental requires either. The first needs
a stricter default in the menu, the second a line with a way back. Both are small separate fixes, and finishing the
effort doesn't delay them.

#### Doubts

I sampled the open reports and didn't sort them all. A cluster that still comes from guessing could be among the rest.

Option: B Confidence: confident Limits: avoidable

### A, final answer

#### As the user

I send, stop and clear all day. I want messages to go where I sent them, Stop to stop what I see, and `/clear` never to
eat what I wrote. Whether the maintainer keeps an effort open changes nothing on my screen.

#### Decision

I recommend that the maintainer finish the effort. The remaining reports go through normal triage, and the effort can be
reopened if Farhelm starts misreading messages, commands or stops again as a pattern.

#### Why

The aim was to stop guessing what became of a message, what a command meant and what a Stop was aimed at. All five steps
landed. B and C each searched for the old guessing code and found its job taken over by recorded facts.

The slash menu rule grew again, but mostly because features were added, such as `/compact` and permission choices. B
found a few cases that still involve inference. They are separate problems, and another redesign of the whole area
wouldn't be the way to fix them.

An open effort with nothing queued only keeps asking for a next step.

#### What the user would still run into

Nothing that follows from finishing. It changes no behavior and removes no report.

Beside it, two open reports deserve early triage. Typing `/c` and Enter runs `/clear` at once, and afterwards nothing
names the old conversation or offers a way back. Together they can make an hour's conversation seem lost. Both can be
fixed separately, whether the effort is open or finished.

#### Doubts

Nobody sorted all the open reports. If the ones about Escape or permission choices turn out to share a cause, a new,
narrower effort would fit better than keeping this one open.

#### What changed

My recommendation stands, but I no longer count the `/c` and way-back problems as a limit of it. They exist today, stay
in the queue and can be scheduled either way, so they stand beside this decision. I still think they matter to ordinary
users, which is a reason to triage them early and not a reason to keep the effort open.

Option: B Confidence: confident Limits: none

### B, first answer

#### As the user

I send a follow-up, change my mind, press Escape and start a fresh conversation. I care that the right message comes
back, the right work stops and the next instruction goes to the right chat. Whether the maintainer keeps an effort open
has no direct effect on me.

#### Decision

I recommend that the maintainer finish the effort. Keep the outstanding reports in review and reopen the effort if they
establish another shared design problem.

#### Why

The original reassessment checks largely hold. I searched for the old message-tracking machinery named in the plan. Its
former responsibilities now sit with the host's per-message record and the desktop outbox. The menu records what was
picked, and stops name their targets.

The menu rule has grown to 1,597 words before test references, 1,810 including them. It exceeds the original target, but
much of the growth describes new behavior for compaction, permissions, and setting changes.

There are still genuine mistakes involving inference. A late permission command can move a highlight because the menu
retains its position. Claude can interrupt background work before picking up the intended prompt. The latter involves
Claude's conversation-wide interrupt and deserves attention in its own review. Neither establishes that replacing the
shared queue or draft design again would help.

#### What the user would still run into

Closing the effort changes no behavior and removes no reports. The remaining wrong-target and misleading-feedback cases
still need individual judgments. A recurring failure across agents would justify reopening the effort.

#### Doubts

Several Escape reports concern losing track of outstanding stop requests. If reviewing them together reveals that
Farhelm again needs to infer which work stopped, I'd reconsider.

Option: B Confidence: confident Limits: none

### B, final answer

#### As the user

I want to send a follow-up, take it back with Escape, and start fresh without losing anything I meant to keep. I could
also easily type `/c` intending to compact the conversation and accidentally clear it. Finding no obvious way back would
be upsetting.

#### Decision

I recommend that the maintainer finish the effort. Keep the accidental-clear and recovery reports available for separate
triage.

#### Why

The five planned steps have landed. The host records what happened to individual messages, the editor remembers which
command was picked, and stop requests identify their targets.

The menu rule has grown beyond its original length target, but much of that growth covers added features, including
compaction and permission changes. The remaining reports include genuine targeting problems, particularly Claude
interrupting unrelated work before picking up a prompt. They don't yet establish a common failure requiring another
redesign.

The accidental-clear reports concern which command should be highlighted by default and how to recover a previous
conversation. Both deserve attention. Neither requires keeping this effort open to address it.

#### What the user would still run into

None attributable to finishing the effort. The accidental-clear and recovery problems remain independently avoidable.
Farhelm could require a more specific prefix before highlighting Clear and expose the previous conversation's identity
where recovery is supported. Both reports stay eligible for scheduling either way.

#### Doubts

A recurring pattern of wrong-target stops or misinterpreted commands would justify reopening the effort.

#### What changed

Member A identified a convincing ordinary-use problem. I agree about its importance. Finishing the effort neither
accepts that behavior nor removes the reports seeking to change it, so I would assess those limits when deciding the
reports themselves.

Option: B Confidence: confident Limits: none

### C, first answer

#### As the user

Sending messages, queuing follow-ups, stopping work with Escape, and starting fresh with `/clear` now follow clear,
predictable rules instead of silently discarding waiting messages or guessing what a draft or stop meant. The remaining
annoyances in the queue feel like ordinary individual bugs or standalone design questions rather than one broken
foundation.

#### Decision

I recommend that the maintainer finish this effort here.

#### Why

All five planned steps settled on 2026-12-24 have landed, and both reassessment checks from
`efforts/direct-agent-slash-and-clear.md` point to closing it:

- The old message-fate and slash-menu guesswork is gone: none of the removed symbols from `keep-typed-messages`
  (`Retracting`, `Restore`, `InFlight::before_clear`, `EscTarget::Sending`, `settle_stale`, etc.) or old slash-menu
  latches remain in the code.
- `R-51AQN` grew from under 1,000 words to 1,595 prose words (1,802 including test references) because new features were
  added to the slash menu—`/compact`, live `/permission` switching, command hover help and wrapping, model/effort status
  pills, the footer countdown, and scrolled-up refusal notes—not because gesture whack-a-mole returned.
- Sampling the open queue reports confirms they are isolated local bugs (several from the newer live `/permission`
  disclosures, like `filtered-clear-stale-row.md` and `clear-receipt-stale-command.md`) or standalone product questions
  (like `bare-slash-enter-runs-clear.md` and `up-copies-queued-prompt-instead.md`), not structural state-guessing
  failures.

Closing the effort stops it from surfacing empty during TODO planning while keeping every open report in normal triage,
and it can be reopened if a structural pattern returns.

#### What the user would still run into

Open local bugs and UX rough edges around `/clear`, the slash menu, and Escape remain until triaged individually,
without an active effort grouping them together. This is avoidable by keeping the effort open or triaging them as a
batch, and small because every report stays in the queue and can be scheduled on its own merits.

#### Doubts

Several recent bugs clustered around live `/permission` interactions in `slash.rs`; if triage shows those are
multiplying rather than isolated, reopening a focused slash-menu cleanup later would make sense.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

Sending messages, queuing follow-ups, stopping work with Escape, and starting fresh with `/clear` now follow clear,
predictable rules instead of guessing what a draft or stop meant. Whether Farhelm's maintainers keep an internal effort
open does not affect what I see; what matters is whether the remaining annoyances get triaged and fixed.

#### Decision

I recommend that the maintainer finish this effort here and handle the remaining reports through normal triage.

#### Why

All five steps settled on 2026-12-24 have landed, and both reassessment checks pass: the old message-tracking and
slash-menu guessing code is gone, `R-51AQN` grew to 1,595 prose words (1,802 with test references) from new features
like `/compact`, live `/permission` choices, tooltips, status pills, and footer counts rather than returning guesswork,
and the open queue reports are ordinary isolated bugs or standalone UX choices.

The two user-facing issues Member A highlighted—typing `/c` and Enter running `/clear` immediately
(`bare-slash-enter-runs-clear.md`) and `/clear` leaving no hint of how to return to the old conversation
(`clear-leaves-no-way-back.md`)—stand beside this decision rather than following from it. Both already sit in
`review_feedback_queue/` waiting for triage, neither is caused by hidden state-guessing, and finishing the effort
neither hides nor delays them. Keeping an empty effort open only creates recurring noise during TODO planning, and it
can be reopened if triage uncovers a new shared pattern.

#### What the user would still run into

None from finishing the effort itself. Unresolved open reports—including `/c` + Enter and returning to a cleared
conversation—stand beside this decision in the review queue, unchanged whether the effort is closed or left open.

#### Doubts

Clusters of local bugs around newer live `/permission` interactions or Escape stop-tracking could justify a focused
cleanup if triage shows they share a root cause.

#### What changed

I held Option B and updated `Limits` from `small` to `none` after Member B's observation and the chair's clarification.
Open UX issues like `/c` + Enter and `clear-leaves-no-way-back.md` stand beside closing the effort rather than resulting
from it, so Member A's `avoidable` limit does not belong on this decision.

Option: B Confidence: confident Limits: none
