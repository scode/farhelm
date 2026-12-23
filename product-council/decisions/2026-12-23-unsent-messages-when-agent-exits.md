# When an agent exits before reading several of your messages, should you be able to get them back?

- Outcome: confident
- Reserved: no
- Asked by: a trial of the council on items from the review feedback queue
- Commit: 32f827515721b35331ff86b77d134e89d9588974
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: partly (2026-12-23)

## The question

You are chatting with an agent in Farhelm's own chat view (not in a terminal) and send several messages while it is
busy. The agent exits before it reads them. After you restart it, pressing Up to recall earlier messages brings none of
them back.

What Farhelm tells you depends on how far each message got. For messages still being sent, it names only the first, cut
to two lines, and says nothing about the others. Messages already waiting in the agent's queue each get their own
warning, but that quotes only the start of the message.

The choices were to bring the messages back, to only say how many were lost, or to leave it alone.

## As the user

I send three follow-ups while the agent works, one of them a long paragraph, and the agent crashes. I don't know or care
how far each message got. I wrote three messages and the agent read none of them. After restarting, I press Up and
expect all three, in full, so I can decide which to send again.

## Decision

After a restart, Up brings back the full text of every message the agent never read. Farhelm also says how many the
agent never read, and whether any attachments need adding again. It never resends anything by itself.

There is a limit: the messages may be gone if you switch to another session or close the app before recalling them. The
council accepted that for now.

## Why

Typed messages are the user's work, and a warning that quotes the start of one doesn't give it back. Knowing how many
were lost helps, but recovering the text is what saves the work, so only adding a count was rejected.

The cost is modest. Farhelm already does this when a run is replaced instead of ending, so messages still being sent can
use the same path. Queued messages take more care. The chat view has their full text until the exit, but messages also
leave the queue because they were delivered, taken back or cleared on purpose, and only those lost to the exit should be
kept. Keeping them after you switch sessions or close the app would mean storing the text somewhere more permanent. All
three members named that limit and were willing to live with it, but none of them looked closely at how often people
switch sessions after a crash.

## Where the members differed

All three wanted the messages back from the start, but they first meant different ones. A included messages waiting in
the queue. B and C thought the individual warnings were enough for those. The chair confirmed that Up loses queued
messages too, and both changed their answer: people mostly send follow-ups while the agent is busy, so the queued ones
are the common case.

The best argument against the wider decision is that queued messages take more work and are not lost silently.

## Members' answers

### A, first answer

#### As the user

I'm chatting with an agent and fire off three follow-ups, one of them a long paragraph. The agent crashes. I see a note
quoting the start of one message, so I assume that's all I lost. I restart, press Up to get my text back, and nothing is
there. I would be annoyed: I typed it, Farhelm accepted it, and it has no copy. I want every message back under Up and
an honest count.

#### Decision

After a restart, Up should bring back the text of every message the agent never received. The note should say how many
didn't go.

#### Why

Losing typed work is worse than a vague note, so B fixes the smaller half. Farhelm already does this when a run is
replaced, so A reuses a familiar pattern.

The brief mixes two groups of messages:

- **Still on their way:** not yet acknowledged by the host. This is the group the queue item describes. It is usually a
  brief window, longer around a reconnect.
- **Queued:** accepted by the host and waiting for a busy agent. This is the more ordinary case. Each one already gets
  its own warning, but it quotes only the first 60 characters, and from the code Up loses these too.

Fixing only the first group would leave the common case broken, so the decision covers both. The first group is a small
change. The second needs the chat view to keep the text when the host drops the queue.

#### Doubts

I read this from code and didn't run it. The history lives in the open view, so switching sessions before restarting
could still lose it. If the queued half proves costly, do the first group now and track the other. Attachments won't
come back, and the note should say so.

Option: A Confidence: confident

### A, final answer

#### As the user

I send three follow-ups while the agent is busy, and it crashes. I don't know or care which ones the host had accepted
and which were still on their way. I wrote three messages and the agent read none of them. After restarting, I press Up
and expect all three, in full. Getting back only the ones that hadn't reached the host would look random.

#### Decision

This covers both groups: messages still on their way, and messages accepted and queued behind a busy agent. After an
exit, Up brings back the full text of every one. The note counts those still on their way, and each queued message keeps
its own warning. Nothing is resent automatically.

#### Why

The queued group is the ordinary case, because people send follow-ups while the agent is busy. The other group is
usually a brief window. Fixing only that one would leave the situation in the question mostly unsolved.

The queued messages' warnings do say they weren't delivered, but each quotes only the first 60 characters, so a long
message is still lost.

The cost is modest. The chat view holds the full text of queued messages until the exit, and Up offers them until then.
It needs to keep them when the exit drops them.

#### Doubts

This works only if the chat view was open when the agent exited, and it can be lost by leaving the session or closing
the app. Full recovery would mean the host keeping the text, which I wouldn't require here. Attachments don't come back,
and the app should say so.

#### What changed

My position is the same, but I've now stated what the note counts. B and C are right that queued messages aren't dropped
silently. But a warning isn't a copy, and their own reason, recovering typed work, applies equally to that group.

Option: A Confidence: confident

### B, first answer

#### As the user

I send the agent a description of a bug, follow up with the steps to reproduce it, then remember an important constraint
and send that too. The agent exits. Farhelm tells me the first message didn't go. I have no idea what happened to the
other two.

After restarting, I press Up expecting to find what I wrote. Having to reconstruct all three messages is frustrating,
especially if I spent time getting the details right. I want to review them and decide which to send again.

#### Decision

Keep the full text of every unsent message in the history Up recalls after restart. Show how many didn't go, identify
the first, and mention any attachments the user needs to add again. Never resend automatically.

#### Why

Counting the messages alone tells me how much work I lost. Recovering the text saves that work and leaves me in control
of what the restarted agent receives.

The affected window is narrower than the question suggests. Messages the host has already acknowledged as queued get
individual warnings. The loss here concerns messages still showing as sending when the agent exits.

Farhelm already handles those messages sensibly when another run replaces the old one. Applying the same recovery
behavior on exit is a modest extension of something users can already do.

#### Doubts

The existing prompt history lives in the chat view. This wouldn't guarantee recovery after closing the app or leaving
and reopening the session. I'd accept that limitation for this change.

Option: A Confidence: confident

### B, final answer

#### As the user

I send three follow-ups while the agent is busy. Two say they're queued and the third still says it's sending when the
agent exits. I get warnings about the messages, but some of them were long enough that I can't reconstruct them from the
previews.

After restarting, I want to press Up and recover all three. Whether a message had reached the front of the queue makes
no difference to how much work went into writing it.

#### Decision

Keep the full text of every message that didn't reach the agent, both those still sending and those already queued.
After Restart, Up should recall them all. Say how many were lost from the queue and how many attachments need adding
again. Never resend automatically.

#### Why

The ordinary case of sending follow-ups to a busy agent deserves the same protection as the brief interval before a
message is acknowledged. A warning that quotes a fragment helps me identify the message but doesn't recover my work.

Keeping both groups takes more care. Queued messages can disappear because they were delivered, withdrawn or
deliberately cleared. Farhelm should retain those dropped on exit without treating every disappearance as a failed
delivery.

#### Doubts

The existing history is temporary. I would accept that limitation here, provided recovery works through an agent restart
in the same open view.

#### What changed

Member A identified a gap I overlooked. I treated individual warnings as adequate handling of queued messages. The chair
confirmed that Up loses those messages too. That changes my recommendation to cover both groups explicitly.

Option: A Confidence: confident

### C, first answer

#### As the user

I'm chatting with a direct agent that is busy or on a sluggish connection. I send two or three follow-up messages so I
don't forget them, and the agent exits or loses its session before taking them. Today Farhelm shows a short note quoting
only the first two lines of the first message; the rest of that message and all the later messages vanish without
mention. When I restart the agent and press Up to resend what I wrote, none of them are there. Losing prompts I spent
time writing is frustrating, and hiding that later messages were dropped makes it worse. I want Farhelm to tell me how
many messages didn't go and let me recall every one of them with Up once I restart.

#### Decision

Keep all unsent waiting messages in the prompt history so pressing Up after restarting recalls them, and have the note
state how many messages were not sent.

#### Why

Losing composed text is lost user work (principles 1 and 9), and dropping messages past the first without mention fails
silently (principle 5). Even with one waiting message, clamping it to two lines with no copy in Up history loses longer
prompts.

The complexity cost is negative: `bind_run` in `direct_agent/view.rs` already pushes `restore` and every unsettled
`in_flight` prompt into `self.cleared` and counts them with `More` when a run is replaced. Making `drop_unsendable` use
that same path removes a special-case divergence in `Unsent::Dropped` and `R-A70GF` (principle 12). Messages the
supervisor already queued are already warned individually; this closes the client-side gap. Note that `TODO.md` already
flags putting the count before the quoted prompt so two-line clamping cannot hide it.

#### Doubts

The view's prompt history (`self.cleared`) is not persisted if the user switches away after returning or restarts the
app, and placing the count after a long first prompt would still clip it unless the wording puts the count first.

Option: A Confidence: confident

### C, final answer

#### As the user

I'm chatting with a busy direct agent and send two or three follow-up messages so I don't forget them. Then the agent
exits or loses its session before taking them. Whether Farhelm already queued them on the host or was still sending them
over the wire makes no difference to me—I typed them, sent them, and the agent never got them. Today, messages still
being sent lose everything past two lines of the first one, and messages already queued get only short truncated
warnings. When I restart the agent and press Up to resend what I wrote, none of them come back. I want an honest count
of what didn't go and every unsent message's full text waiting under Up after I restart.

#### Decision

Keep the full text of every unsent waiting message—both messages still being sent and messages already accepted and
queued behind a busy agent—in the history that Up recalls after a restart. Tell the user how many messages didn't go
(and note any attachments that won't come back).

#### Why

Losing composed prompts is lost user work (principles 1 and 9), and hiding messages past the first fails silently
(principle 5). Users never distinguish in-flight from host-queued prompts, and host-queued prompts are the common case.

For in-flight prompts, `drop_unsendable` (`direct_agent/view.rs`) can reuse `bind_run`'s `self.cleared` + `More` path,
reducing special-casing (principle 12). For host-queued prompts, the view already holds their full text in
`self.transcript.held()` right before exit/failure clears it; pushing those dropped entries into `self.cleared` while
keeping their per-prompt transcript warnings closes the real-world gap cheaply.

#### Doubts

The view's prompt history (`self.cleared`) is not persisted if the user leaves and reopens the session or restarts the
app, and prompts dropped while no viewer was attached won't have full text in a client that never saw them.

#### What changed

Member A caught a real blind spot in my first answer: I treated host-queued prompts as handled because each gets a
transcript warning, missing that those warnings truncate the text and that clearing `held` on exit wipes them from Up
history. Expanding the decision to cover both groups fixes the common user case.

Option: A Confidence: confident

## Maintainer review

The maintainer agreed with getting the messages back and rejected the limit:

> Yes to getting the messages back. No to the limit because of the reasons we just discussed.

Those reasons, from earlier in the review:

> I partly agree because the user experience in question is better than what it is without the fix. The only reason we
> should have that "limit" is if there is some real fundamental reason it has to be that way. My concern here is that
> this is a perfect example where, left unattended, the council would confidently say, "Go ahead and do this fix," and
> we didn't get to the root cause of the issue. We just added a bunch of weird UX friction where something doesn't work
> in one case but it works in the other. The only reason is some arbitrary, seemingly off the top of my head, ridiculous
> decision to keep the stuff around in the UI instead of the actual supervisor associated with the session. This would
> be an example where, if I wasn't here, we would go off and build questionable, weird behavior and complexity, and
> suddenly have a bunch of state in the UI that shouldn't be there. In some sense, this is actually kind of a failure
> case for the council.

What the review brought out: messages waiting in the agent's queue are held by Farhelm's background service on the host,
which throws them away when the agent dies. The council's fix would have relied on the open chat view to remember them,
and Farhelm normally discards that view when you switch to another session. This review led to the principle "Fix the
cause, not the place where it shows" and to the rule that an avoidable limit keeps a decision from being confident.
