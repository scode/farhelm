# Should Restart re-check a recovered disconnected Codex chat for new work after verifying its conversation?

- Outcome: tentative
- Reserved: yes, newly started background work can be stopped without asking
- Asked by: triage of trailing-recovered-chat-restart-stop-newly.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After an interrupted Restart or restoring an older database backup while a newer agent run is still alive on the host, a
built-in Codex chat session can lose its live connection to Farhelm and show no live status even though its agent
process is still running. When a connected chat is restarted, Farhelm checks activity again right before stopping; when
recovering a disconnected chat like this, Farhelm connects to the surviving agent once, reads its activity up to that
moment, sees no active work, disconnects, and spends up to several seconds verifying the saved Codex conversation on
disk. Once verification finishes, it stops the agent without checking again. If the agent started background work during
those seconds, Farhelm stops it without asking or reconnecting the chat.

The choices were:

- re-check the surviving agent immediately before stopping, and if work appeared, refuse Restart with an explanation and
  reconnect the chat;
- accept checking once before conversation verification in Farhelm's written rules;
- drop the finding without code or rule changes.

## As the user

My Codex chat lost its connection after a failed Restart, so it shows no live status even though the agent is still
running on the host. I click **Restart** to get the chat back. Farhelm checks the agent once, sees it is not working,
spends a couple of seconds checking the saved conversation on disk, and restarts it. If the agent happened to start or
report background work during those few seconds with nobody connected to it, Restart stops that work without asking.

## Decision

Recommendation: keep the single activity check before verifying the conversation for a recovered disconnected chat, and
update Farhelm's written rules to state that it does not check again after verification. Connected chats keep their
final check.

Limit: if a disconnected Codex agent that showed no active work spontaneously starts background work — or first reports
work that was already running — during the few seconds of conversation verification, Restart stops it without asking.
This limit is avoidable, since a second check right before stopping would cover most of that window. All three members
treated it as small because hitting it requires an uncommon recovery state plus activity appearing within seconds with
nobody connected, though the outcome is tentative because one member stayed unsure whether real Codex sessions can
report pre-existing work late in that window.

Re-checking right before stopping was turned down because it still cannot close the gap after the second check, while
adding another connection step that can fail just when the user is trying to recover a disconnected chat.

## Why

Nobody can send new prompts or approve permissions to a disconnected chat during conversation verification. The members
reasoned that the most realistic way for a recovered Codex chat to start new workers during verification — an active
main agent running while only a subagent waits for permission — would already be caught on the first check once the
companion subagent-wait question is fixed (note: the maintainer later declined that fix in triage, which leaves that
trigger open as well). Beyond that, only unsolicited turns or delayed worker reports could appear in those seconds, and
neither has been verified in a live Codex session in this state.

Adding a second probe-and-reconnect path in `crates/farhelm-supervisor/src/service/core/direct_agents.rs` and
`direct_agent/runtime.rs` takes ~80–130 lines in delicate recovery code and introduces another point where reconnecting
to a surviving process can fail and block recovery. Updating the written rules (`R-2AHS7`, `R-BB0YW`, `R-BQ832`) takes
~10 lines and keeps them accurate unless real usage turns up a live trigger.

## Where the members differed

All three members picked Option B in Round 1, with A and C confident and B unsure because no live Codex run established
whether an unattached agent can spontaneously start work or emit delayed worker reports during verification. Round 2
moved nobody: A and C stayed confident in Option B (arguing that the combined odds during a detached recovery are tiny
and a second check adds failure modes without eliminating the race), while B stayed unsure on Option B because a delayed
report could uncover work that had already been running for some time, not just a few seconds of fresh work. The best
argument against is B's exact doubt: without a live Codex test, delayed worker reports are not ruled out, and stopping
already-running work unasked would matter more than losing a few seconds.

## Members' answers

### A, first answer

#### As the user

A chat has lost its connection after a failed Restart, so I click Restart again. I want it back. I can't picture
noticing that an agent nobody was talking to began something in those few seconds. If it did, I had just asked for a
restart anyway.

#### Decision

Leave it as it is. Farhelm checks the disconnected agent once for work, asks if it finds any, and otherwise restarts.
Farhelm's written rules should say that it doesn't check again a few seconds later.

#### Why

This needs a chat Farhelm lost track of, an agent still running behind it, and that agent starting work by itself within
seconds. Nobody can send it anything in that time, because no chat is connected. The brief found no evidence that Codex
does this.

The first check already catches an agent that is working, and Q25 makes that check more accurate. A second connection,
another reading and another refusal path would add complexity to recovery code that is already hard to follow.

The rule needs a short correction, because it currently promises that work started after the click is noticed, including
in a recovered chat.

#### What the user would still run into

Work the agent starts by itself in those seconds is stopped without a question. Nothing fundamental requires this.
Removing it takes a second check just before the stop. A typical user wouldn't meet it, and at most a few seconds of
work is lost.

#### Doubts

Codex can continue by itself when it has a saved goal. Such an agent would normally be working at the first check, and
Farhelm asks about goals separately. If real use shows agents often waking up in this window, add the second check.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

My chat lost its connection after a failed Restart, so I click Restart again to get it back. If the agent is visibly
busy, I want to be asked. I can't picture an ordinary moment where it begins something new in those few seconds with
nobody connected to it.

#### Decision

Leave it as it is. Farhelm checks the disconnected agent once, asks if it finds work, and otherwise restarts. Its
written rules should say that it doesn't check again a few seconds later.

#### Why

Q25 fixes the realistic case, where the main agent is already busy at the first check. What remains needs a failed
recovery, an agent that looks idle, and work starting by itself within seconds.

A second check would shorten that gap without closing it, because work could still start right after it. It would also
add another point where a recovery can fail, just when I'm trying to get my chat back.

#### What the user would still run into

Work that starts by itself in those seconds is stopped without a question. Nothing fundamental requires this. Removing
most of it takes the second check. A typical user wouldn't meet it, and would lose at most a few seconds of work.

#### Doubts

Nobody has tested whether a live Codex does this. If agents turn out to wake up often while disconnected, add the second
check.

#### What changed

Nothing. B's uncertainty is fair, but it doesn't change my view. Codex can start turns by itself, for example when it
has a saved goal. Even so, that would have to happen in this short gap during an uncommon recovery, and what's lost
would only just have begun. I'd make the same choice if we knew it was possible, so I don't think the missing test makes
the outcome tentative.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

After an interrupted restart, my chat looks disconnected. I click Restart to get back to work. If Farhelm discovers that
Codex is still working, I'd want it to reconnect me and let me decide whether to interrupt it.

I can't think of an ordinary way I'd start more work in that disconnected chat while Farhelm checks it.

#### Decision

After fixing Q25, keep the single activity check for a recovered chat that nobody can send input to. Document when that
check happens and retain the final check for connected chats.

#### Why

The strongest example in the original finding has an active main agent that can start another worker. Q25 protects that
agent at the first check.

The remaining case requires an interrupted recovery, an apparently idle or blocked agent, and new evidence of work
arriving during conversation verification. The recovery read sends no input. Farhelm does support unsolicited Codex
turns and late reports identifying workers, so I wouldn't rule out a change in activity altogether.

A second read would narrow the interval but couldn't prevent independent work beginning immediately afterwards. It also
introduces another point where reconnecting to a surviving process can fail and prevent recovery.

I'd keep the existing behavior unless there's evidence of a practical trigger beyond Q25.

#### What the user would still run into

Work first reported during verification could be stopped without warning. Checking again immediately before stopping
would reduce that risk. The combination of recovery circumstances and timing makes it unlikely in ordinary use, although
an interrupted task could matter considerably.

#### Doubts

I couldn't establish whether a real Codex agent in this state can independently begin work, or how often delayed reports
would change the answer. Evidence of either happening in practice would favor A.

Option: B Confidence: unsure Limits: small

### B, final answer

#### As the user

After an interrupted restart, my chat looks disconnected. I click Restart to get back to work. If Farhelm discovers that
Codex is still working, I'd want it to reconnect me before interrupting the task.

I can't think of an ordinary way I'd start more work in that disconnected chat while Farhelm checks it.

#### Decision

With Q25 fixed, keep the single activity check for a recovered chat that nobody can send input to. Document when that
check happens.

#### Why

Q25 removes the demonstrated route to this problem. The first check will catch a working main agent even when its child
needs permission.

The remaining case requires an unusual recovery situation and new evidence of work arriving during conversation
verification. Farhelm supports unsolicited Codex turns and delayed reports identifying workers. Whether either can
change the answer in these particular circumstances remains unclear.

A second check introduces another opportunity for a connection failure to prevent recovery. I'd need stronger evidence
of the remaining problem to justify that complexity.

#### What the user would still run into

Work first reported during verification could be stopped without warning. Checking again immediately before stopping
would reduce that risk. A typical user is unlikely to encounter this combination of recovery circumstances and timing.

#### Doubts

I couldn't establish whether real Codex sessions can make this transition while disconnected. That uncertainty matters
because a late report could identify work that has already been running for some time.

#### What changed

I retain B and the tentative confidence. A's argument about losing only seconds of work assumes the work began when it
was reported. Neither the code nor the other answers establish that.

Option: B Confidence: unsure Limits: small

### C, first answer

#### As the user

After an interrupted Restart or restoring an older database backup, a Codex chat shows no live status even though its
agent process is still running on the host. I click **Restart**. Farhelm checks the surviving agent, sees it isn't
working, spends a couple seconds verifying the saved conversation on disk, and restarts it. Because nobody is connected
to send new prompts or approve permissions during those seconds, I wouldn't expect the idle agent to suddenly start new
work on its own right then.

#### Decision

Keep checking the surviving agent once before verifying the conversation, and document this in Farhelm's specification.

#### Why

With Q25 fixed, any active main turn or background work already running when I click **Restart** is caught on the first
check and reconnects the chat. For anything to go wrong after that requires three rare conditions together: a detached
surviving agent with no live connection, clicking Restart, and an idle or blocked agent with no connected client
spontaneously starting new work on its own during those few seconds—which hasn't even been shown to happen in Codex.

Option A adds ~80–130 lines of extra probe-and-reconnect lifecycle after conversation verification for an unverified
theoretical race. Updating the specification (~10 lines) matches Principle 8 and keeps the written rules honest.

#### What the user would still run into

If an unattached, idle or blocked Codex agent can spontaneously start background work during the few seconds of
conversation verification, Restart would stop it without asking. Nothing fundamental prevents re-checking right before
stopping (Option A), so this is avoidable, but a typical user wouldn't plausibly hit it.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

After an interrupted Restart or restoring an older database backup, a Codex chat shows no live status even though its
agent process is still running on the host. I click **Restart** to get back to work. Farhelm checks the surviving agent,
sees it isn't working, spends a couple seconds verifying the saved conversation on disk, and restarts it. Because nobody
is connected to send input or approve permissions during those seconds, I wouldn't expect an idle agent to suddenly
start work on its own right then.

#### Decision

Keep checking the surviving agent once before verifying the conversation, and document this in Farhelm's specification.

#### Why

With Q25 fixed, any active main turn or background work already running when I click **Restart** is caught on the first
check and reconnects the chat. Even allowing that Codex supports unsolicited turns or delayed worker reports, hitting a
loss still requires three rare things together: a detached surviving agent with no live connection, clicking Restart,
and new work or a late report appearing during those exact few seconds with no client talking to the agent.

As Member B notes, a second check (Option A) still cannot prevent work starting the moment after that check, yet adds
~80–130 lines and another recovery connection path that can fail. Updating the specification (~10 lines) keeps the rules
honest without extra recovery complexity unless real use ever surfaces this trigger.

#### What the user would still run into

Work that a detached, idle or blocked Codex agent starts or reports during those few seconds of conversation
verification would be stopped without asking. Nothing fundamental prevents re-checking right before stopping (Option A),
so this is avoidable, but a typical user wouldn't plausibly run into it.

#### Doubts

None. If real usage ever shows detached Codex agents waking up during verification, adding the second check later is
straightforward.

#### What changed

Nothing changed; I remain confident in Option B. Member B's concern—that no live Codex run ruled out unsolicited turns
or late worker reports—is a fair factual gap, but my decision doesn't depend on proving Codex can never emit one. Even
if possible, the combined odds during a detached recovery are tiny, and a second probe adds failure modes without
eliminating the race entirely.

Option: B Confidence: confident Limits: small
