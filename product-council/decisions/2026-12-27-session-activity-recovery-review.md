# What should Farhelm say when it can't recover a conversation?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of session-activity-and-status-follow-ups
- Commit: 6538416ef0b89502edf936ce2c7de65270986b5d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-27)

## The question

How should Farhelm explain a failed recovery? Does the session list need any more changes after the fixes to Restart and
activity times?

## As the user

I restart a chat and read “it holds no checkpoint.” Should I update Farhelm? Would deleting the session cost me my
history? When Restart works, I want to see which sessions have new replies without an old conversation sounding like
one.

## Decision

1. Confident. Fix the messages now. Say whether Farhelm found no saved conversation, couldn't read it or needs an
   update. Explain the effect of deleting before suggesting it. Farhelm may know nothing about other copies. Leave
   technical details in logs. A details view would save a trip to the logs but rarely change what to do.
2. Confident. Keep activity tracking as landed. An agent's first work can look exactly like startup. A pause or
   reconnect can also make startup count as work. A fast finish can stay read, a running turn's age can lag, and an old
   answer may look new once after updating. More frequent checks or finer timestamps would narrow some timing gaps. The
   benefit is small, and the old records can't tell us which answers you saw.

## Why

The chat view already explains these failures plainly. Other actions can use the same distinctions without quoting one
action's error inside another. For agents Farhelm watches through the screen, more sampling alone can't reliably
distinguish startup from work.

## Where the members differed

All agreed from the start. A emphasized explaining deletion, B checking bulk actions and C retaining update advice. The
strongest case for keeping the diagnostics on screen is troubleshooting. The members preferred showing what users can
act on. B would mention the sound exception at the next docs refresh. C saw no need to list every exception.

## Members' answers

### Q1: A, first answer

#### As the user

My Antigravity (Farhelm) chat won't come back, so I press Restart or Stop. I'm told the agent process "cannot be used
(it holds no checkpoint)". I don't know what a checkpoint is or whether my conversation is gone, yet the message tells
me to delete the session. I want to know what's wrong, what I can do, and what I lose if I delete.

#### Decision

Rewrite these messages now. Stop, Restart and Delete give the plain explanation the chat view already gives for the same
problem, such as "Farhelm found no saved conversation for this session". Where Restart advises deleting, it also says
what happens to the conversation. The technical reason goes to the log.

#### Why

- This text comes just before someone deletes a conversation, so it has to be understood.
- The chat view already has a plain sentence for every one of these causes and deliberately leaves the diagnostic out.
  Only the action refusals still quote it, so this reuses existing wording and C's separate design isn't needed.
- Another Restart error already explains that deleting removes the history shown in Farhelm, while the agent's own copy
  normally stays on disk. That can be reused too.
- You already agreed to correct misleading messages everywhere.

#### What the user would still run into

- A damaged or missing saved conversation still can't be shown. This is necessary, because the data isn't readable.
- The exact technical cause is only in the log. That is small, since it doesn't change what I can do. Removing the limit
  would take a details view.

#### Doubts

I didn't trace every place where one error ends up inside another. Tests that expect the old phrases need changing.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I restart a conversation I want to carry on with and get an error saying “it holds no checkpoint.” I don't know whether
my conversation is gone, whether updating Farhelm would help, or whether deleting the session would destroy my remaining
chance of recovering it.

#### Decision

Rewrite the shared explanations now. Say what Farhelm couldn't recover, what it left alone, and which recovery options
actually apply. Keep technical diagnostics in the logs.

#### Why

This is precisely when I'd read an error carefully. Understanding the difference between a missing saved conversation,
an incompatible version and a temporary connection failure affects what I'd do next.

Farhelm already distinguishes these causes. Opening a chat even gives plain explanations for several of them. Stop,
Restart and Delete can use the same distinctions while keeping their own consequences and advice. Check bulk actions
too.

There's little reason to build another error-handling system. Keep the technical detail available for diagnosis and give
each action one coherent explanation. Preserve the existing distinctions about when updating helps and when Delete is
available.

#### What the user would still run into

Farhelm may genuinely be unable to establish whether the agent retains a usable copy of the conversation. It should
explain what it knows about its own saved history without declaring every copy lost. That uncertainty is necessary.

#### Doubts

I couldn't establish how often these failures occur. The existing plain explanations make the cost of improving the
remaining ones modest enough that frequency wouldn't change my decision.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I try to restart, stop, delete, or open a shell tab beside a chat session whose saved conversation cannot be read.
Instead of telling me plainly whether my conversation is missing, damaged, or from a newer Farhelm—and what I can
do—Farhelm shows jargon like “it holds no checkpoint”, “this build cannot read tag version 2”, or a whole Restart
sentence tucked inside parentheses in the middle of another error. When a conversation fails to recover, I read the
error closely to learn whether my work is gone or recoverable. I want plain language that states the problem and next
step without internal terms or nested sentences.

#### Decision

Rewrite these shared recovery and identity failure reasons in plain language now, check every message that embeds them,
and clearly tell the user when updating Farhelm is the fix.

#### Why

Users judge reliability by how clearly Farhelm explains failures. The chat view (`unserved_link`) already maps every
`Stopped` cause to plain English, whereas `stopped_direct_refusal`, `agent_host_tag_refusal`, `NO_CHECKPOINT`, and
`agent_tag_problem` still leak internal phrases—and `agent_host_tag_refusal` drops the newer-version update hint during
Delete. Likewise, `Ended::replay_failed` puts a capitalized Restart sentence (`conversation_read_error`) into
`Link::Unavailable.reason`, which New Tab (`service/core.rs`) embeds in parentheses. Rewriting these shared sources,
checking all callers (including `checkpoint::Unreadable` quotes), and keeping exact version/parser details in logs fixes
the problem cleanly at low cost. A separate plan (C) is unnecessary because `Stopped` and `Ended::Lost` already separate
causes from diagnostics.

#### What the user would still run into

- Low-level details like exact tag version numbers or decode errors stay in logs instead of on screen. Nothing
  fundamental requires hiding them—an expandable technical-details view could show them—but typical users only need the
  plain cause and recovery action.
- Separate startup and queue-limit wording (such as “the terminal host did not start” and `EVENT_QUEUE_LIMIT`) remains
  tracked under its own open item.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I restart an old conversation. It keeps its age, stays read and makes no sound until there is new work. A command I type
right after resizing counts as activity. That is what I'd expect, and I can't think of an ordinary situation here that
still needs work.

#### Decision

Leave it as landed.

#### Why

The five original complaints are fixed, and the landing review fixed one more case. The rest are limits you accepted,
one-time upgrade effects, or start-error wording that is already tracked. The report found no new problem that deserves
its own plan. The website doesn't yet mention that Restart is silent, which the next docs refresh can pick up.

#### What the user would still run into

- An agent watched only through its screen can start working by itself right after a Restart and finish without a sound
  or unread mark. This is necessary, because its startup output and real work look the same.
- An old answer can turn unread once after updating. This is small, because it happens once and errs towards showing me
  something.
- When one turn follows another without a pause, the age in the list can lag until the next periodic update. This is
  small, because it corrects itself.
- A finish in the same second as marking the session read can stay read. This is small, because I was looking at the
  session at that moment.

#### Doubts

It was tested with stand-ins, not real agents. I relied on the reports for the behavior and didn't trace that code.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I restart several sessions before getting back to work. I want to pick out the ones that actually have something new for
me. Reloading yesterday's conversation shouldn't earn it an unread dot or a completion sound. If I immediately send a
prompt and switch away, I want to know when the answer arrives.

#### Decision

Leave the activity and status behavior as landed. Include the Restart sound exception in the next routine refresh of the
session list guide.

#### Why

The changes cover the important distinctions. A queued prompt hasn't started work yet. A dispatched prompt has. A quick
answer can now become unread without waiting for the periodic activity update. An agent that died while disconnected
retains its last known work time.

The remaining gaps offer little benefit for the complexity of removing them. More precise timestamps would improve one
narrow timing case. Reliable recognition of work during startup would require better information from some agents.

#### What the user would still run into

- Work that looks exactly like startup can go unnoticed until the first idle reading or user input. Farhelm lacks
  evidence to distinguish it.
- A startup pause, a service restart, an older host or a missed refresh can produce misleading activity or a chime.
  Persisting and communicating more startup history would narrow these gaps.
- A finish in the same second as marking read, or between terminal samples, can stay read. Finer timestamps and sampling
  would help.
- An old answer can turn unread once after upgrading. The earlier version didn't record enough information to establish
  whether I saw it.

These are narrow timing or upgrade cases. The avoidable ones aren't worth expanding the machinery for.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

When I type right after opening or resizing a terminal, the session list updates its activity time immediately.
Restarting a session keeps its old age and read state and stays quiet until real new work happens. Sending a prompt
updates the session's age at once, quick answers still mark the session unread, and an agent that died while the host's
Farhelm service was away keeps its last real work time. The session list now behaves the way I expect.

#### Decision

Leave the session activity and status work as landed, aside from the separate message-wording fixes in Q1 and Q4.

#### Why

All five planned fixes landed, along with the landing fix so a queued prompt dispatched after a withdrawn permission
request also dates the turn. Every remaining behavior edge case—screen-watched agents resuming work before their first
idle reading, three quiet samples during startup, a service restart mid-startup, missing the settling window between
refreshes, and a one-time unread dot after updating—was already weighed and accepted. The other untracked leftovers (a
newline inside an executable's filename, the session list guide not noting the Restart silence exception, and no manual
test with a real agent) do not warrant another fix or plan: one is an unrealistic setup, docs should stay plain without
listing every exception, and automated tests already cover the behavior.

#### What the user would still run into

- Screen-watched agents that start working on their own right after a Restart can miss an activity update, unread dot,
  and chime until they go idle or you type. This is necessary: Farhelm only sees screen redraws for those agents and
  cannot tell self-started work from startup.
- Minor timing limits stay: splitting an already-running turn waits up to a minute to refresh the age while it stays
  active, a finish in the same second as marking read stays read, an old quick answer can turn unread once after
  updating, and the session list guide omits the Restart exception. Nothing fundamental requires all of these, but each
  is minor and accepted.

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

Agreed. No reason given.
