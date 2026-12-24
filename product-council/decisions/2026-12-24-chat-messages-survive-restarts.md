# In Farhelm's chat view, should typed messages and past conversations survive restarts and reconnects?

- Outcome: tentative
- Reserved: no
- Asked by: triage of the review feedback queue's highest-priority findings, 2026-12-24
- Commit: c755f4a1f0471669c576790a45e0dabbacaa4531
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

This is about Farhelm's own chat view of an agent. There you can press Up in the message box to step back through
earlier messages, as in a terminal. The day before, Farhelm's maintainer had decided that messages an agent never read
before it exited must be available there too. Eight neighboring cases still lose typed text or the conversation. For
example:

- You are writing a long message, press Up to reuse an older one and send that. Pressing Up again would bring your draft
  back, but if you open another session first, the draft is gone.
- You send a message to a stuck agent and restart it. The message looks sent, but no agent got it.
- You send messages, clear the conversation, and the connection drops. Farhelm says that one message may be lost, but
  not the others.
- A restart fails, and the old conversation disappears.

The likeliest is the first, which needs only ordinary keys. Most of the others need bad timing or a rare failure.

The choices were to leave them all (A), to fix the four about typed text (B), or to fix all eight (C).

## As the user

I'm halfway through a long message, resend a short older one, and look at another session. When I return, my long
message is gone. That is an ordinary afternoon, and I would be angry. If a restart fails, I expect the old conversation
to still be there.

## Decision

Recommended: fix all eight, and also keep unfinished drafts when the app closes.

- Messages that reached the agent's host are kept there. Drafts, and messages that never reached the host, are kept on
  your computer.
- When Farhelm can't tell whether messages arrived, it says how many, and you can bring each back with Up. It never
  resends them by itself.
- A failed restart keeps the old conversation.

It is a recommendation, not a decision, because one of the council's three members is unsure about keeping drafts after
the app closes. If that part turns out to be a lot of work, the eight fixes shouldn't wait for it.

What you would still run into:

- Farhelm can't always know whether an agent read a message. This is unavoidable, so it says so.
- A full disk can prevent saving. This is unavoidable too.
- A draft doesn't appear on another computer. Keeping drafts on the host would avoid that, but few people move in the
  middle of a draft, so it is small.

## Why

Your text shouldn't vanish because of where it happened to be. The first case comes up in ordinary use, and the rest
share its cause closely enough to belong in the plan already approved for unread messages.

Drafts matter because restarting to update is routine, and half-typed text in a terminal session already survives it.
Keeping them needs private storage on your computer, which nobody has estimated. The eight fixes are roughly 900 lines.

## Where the members differed

All three wanted the eight fixes from the start. A and B wanted drafts to survive closing the app, and C first accepted
losing them. In the debate C came round, because terminal sessions already keep such text. A became unsure after finding
an existing rule that unsaved edits are lost when the app's connection resets, and wants a person to decide that part.
Two members chose "other" and one chose C, but all three decided the same thing, so the chair counted them as agreed.

The best argument against keeping drafts is that none of the eight cases is about closing the app.

## Members' answers

### A, first answer

#### As the user

I'm halfway through a long message, press Up to resend a short older one, then check another session. When I return, my
long message is gone. That is an ordinary afternoon, and I'd be angry.

The other cases need bad timing, but I'd feel the same: I typed it, so Farhelm should have it or tell me what happened.
If a restart fails, I expect the old conversation to still be there.

#### Decision

Do C, and go one step further on drafts. An unfinished draft, in the box or set aside under Up, stays with its session
along with its attachments. It survives switching sessions and also closing the app.

For the full-disk case, do only what comes with the failed-restart fix. Build no extra recovery for a broken disk.

#### Why

Yesterday the maintainer rejected "gone if you switch sessions or close the app" for unread messages. Fixing drafts only
for switching would recreate that limit next door. Today even an ordinary draft in the box is lost when the app closes,
while text typed into an agent's terminal stays on the host.

The message cases are small fixes that belong in the plan already approved. The last three are rare, and alone I might
skip them. But a failed restart shouldn't destroy the only visible history, and refusing a doubtful bulk Replace is the
safer default.

#### What the user would still run into

- For a stuck agent, Farhelm can only say that a message may not have arrived. Nobody can know whether the agent read
  it.
- If the disk is full, Farhelm may be unable to save anything. That is fundamental.

#### Doubts

Nobody has estimated the cost of keeping drafts after the app closes. If it proves large, ship C first and track that
part. Planning must also decide where text lives while the host is unreachable.

Option: other Confidence: confident Limits: necessary

### A, final answer

#### As the user

I set a long draft aside with Up, visit another session, and return to find it gone. Or Farhelm offers "Restart to
update", promising that sessions keep running. I click it, and my half-written message disappears. Both are ordinary
days, and in both I'd feel Farhelm lost my work.

#### Decision

Fix all eight cases as C describes, and also keep unfinished drafts when the app closes or reconnects.

- **On the host:** every message the host received, with what is known about its delivery.
- **On my computer:** drafts, and messages that never reached the host. They come back after reopening.
- **Never resent automatically.**

A session stuck after a full disk should work again once there is space.

#### Why

The eight share one theme: my text or conversation shouldn't vanish because of where it happened to be. Text belongs to
the host once received, and to the app until then.

Going further than the eight is worthwhile because updating is routine and a long prompt is real work. If it proves
costly, the eight fixes shouldn't wait for it.

#### What the user would still run into

- Farhelm can't always know whether an agent read a message. Necessary, so it should say so.
- A full disk can prevent saving. Necessary.
- A draft doesn't appear on another computer. Avoidable by storing drafts on the host, but few people move mid-draft.

#### Doubts

An existing rule says that unsaved edits are lost when the app's connection resets, and that "the user redoes what was
lost". Keeping drafts would need an exception, and the maintainer may prefer the simple rule. I'm confident about the
eight fixes and unsure only about this addition.

#### What changed

I overstated yesterday's precedent, which covered only messages the host had accepted. I also found the rule above. I
still want drafts kept, but a person should decide that part. B's split between computer and host is clearer than what I
had. C is right that the full-disk case must not leave a session stuck.

Option: C Confidence: unsure Limits: small

### B, first answer

#### As the user

I write a long follow-up, remember an earlier instruction I want to repeat first, press Up and send it. I check another
session while I wait. Coming back, I expect Up to find my draft.

If the agent gets stuck, I restart it precisely because I want to continue the conversation. I need to know which
instructions it received before I decide what to repeat.

#### Decision

Cover all eight cases. Preserve unfinished drafts across switches and reopening, make every uncertain message
recoverable with Up, and keep the previous conversation through failed restarts. Skip a bulk replacement whenever
Farhelm cannot establish that there's nothing to resume.

#### Why

Yesterday's decision applies equally to messages leaving the queue, being taken back, or awaiting confirmation. An
instruction displayed as sent can still be waiting to reach the agent.

Keep unsent drafts privately on the desktop. The host should retain submitted work and its delivery status across
reconnects and restarts. Settle the old connection's input before deciding what the new connection should show. Never
automatically resend uncertain work.

Preserve the old conversation before retiring its host. This also gives a failed restart a way back when saving fails.
The healthy-disk assumption is reasonable, but it doesn't justify subsequently destroying a readable copy.

#### What the user would still run into

An agent can receive an instruction without confirming that it acted. Farhelm should distinguish uncertainty from
confirmed failure and count every affected message. A full disk can prevent saving until space is available. Explain
that and let me retry. Deliberately clearing a conversation still discards waiting messages as advertised.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### B, final answer

#### As the user

I start a detailed prompt, remember something else I need the agent to do first, and send an older message with Up. I
expect to find my draft when I return, including after closing Farhelm for the evening.

I'd be especially surprised if pressing Send just before quitting made my message less recoverable than leaving it
unfinished.

#### Decision

Fix all eight cases and preserve unfinished drafts, set-aside drafts and unconfirmed sends across closing and reopening
Farhelm. Keep the old conversation through failed restarts and refuse a bulk replacement when Farhelm cannot establish
whether the session can resume.

#### Why

Yesterday's decision establishes where accepted messages belong. It doesn't settle drafts. The separate reason to
preserve drafts is that closing Farhelm is an ordinary way to leave ongoing work.

Keep drafts and unconfirmed sends privately on the desktop. The host owns accepted messages and their delivery status.
Reconcile the two on reconnect, count every unresolved message, preserve available attachments and never automatically
resend uncertain work.

A failed restart should leave the previous conversation recoverable. That also addresses the persistent refusal after a
failed save without promising continued operation on a full disk.

#### What the user would still run into

Farhelm cannot always establish whether an agent read a message. It should say so. A full disk can prevent saving, and
the user needs to know when that happens. Unsent drafts remain on the machine where they were written.

#### Doubts

The additional cost of private local recovery hasn't been estimated.

#### What changed

The chair clarified that yesterday's ruling concerned accepted messages only. I still favor preserving local drafts
independently. C identified the important intermediate case of a message leaving the editor before the host receives it.

Option: other Confidence: confident Limits: necessary

### C, first answer

#### As the user

I'm chatting with an agent in Farhelm's chat view. I pause a long draft to press Up and send a quick command, check
another session, and come back—my draft is gone. Or I send messages to a stuck agent, take one back with Escape, or run
`/clear` before a drop, and my words vanish, look delivered when they weren't, or run twice after reconnecting. Worse, a
failed restart can wipe my visible history, wedge the session permanently, or let bulk Replace drop a resumable session.

#### Decision

Fix all eight cases alongside yesterday's host-held recovery work. Every message the host received whose fate is
unclear—including unwritten prompts and retractions interrupted by Restart—stays on the host for Up recall and is
counted in notices. Unfinished drafts set aside by Up and messages cut off before reaching the host survive switching
sessions and reconnects. Reconnects close the old link before snapshotting, failed restarts keep the old conversation
without wedging the session, and bulk Replace refuses sessions with unsaved conversations.

#### Why

Typed prompts and conversations are user work (principles 1, 5, 9), and yesterday's maintainer review rejected brittle
UI-only limits (principle 13). Option B leaves four real defects whose fixes are modest:

- Reattach snapshotting before removing the old attachment (`handlers.rs`) is ~40–80 lines to prevent duplicate runs and
  vanished retractions.
- Failed restart losing the old host's transcript or leaving a closed handle wedged (`direct_agents.rs`) shares one
  ~150–250 line fix and matches what terminal Restart already does—today a transient full disk permanently wedges the
  session with a false "try again shortly" even after space is freed.
- Bulk Replace dropping an unsaved conversation (~80–130 lines) doesn't even need a crash—an ordinary failed Delete
  skips `commit_direct_conversation`.

#### What the user would still run into

- Quitting or crashing the desktop app still loses purely local text that never reached the host: unfinished/set-aside
  drafts and messages cut off before leaving the app. Removing this requires persisting local per-session drafts/history
  to disk in the app; losing user-written text is avoidable.
- A host whose disk stays full still refuses new writes until space is freed, and a host process killed externally
  before checkpointing loses unsaved state (both necessary).

#### Doubts

If the maintainer wants drafts to remain strictly in-memory across app restarts, Option C still stands with that limit
accepted.

Option: C Confidence: confident Limits: avoidable

### C, final answer

#### As the user

I'm halfway through a long prompt in Farhelm's chat view, press Up to resend a short command, check another session, or
restart Farhelm for an update—and my long draft vanishes, even though half-typed prompts in a terminal session survive
closing Farhelm. Similarly, if an agent gets stuck, restarts fail, or the connection drops, I expect Farhelm to preserve
my messages and conversation—or tell me honestly what may not have arrived—without duplicating sends or wedging the
session.

#### Decision

Do C, and also keep unfinished drafts (in the box or set aside under Up, with their attachments) and messages cut off
before reaching the host privately on the desktop so they survive both switching sessions and closing the app.
Everything the host received—queued or unwritten prompts, interrupted retractions, transcripts, and unsaved
conversations—stays on the host. Reconnects close the old connection before taking stock, failed restarts preserve the
old conversation without wedging the session, and bulk Replace refuses sessions with unsaved conversations.

#### Why

Putting submitted work on the host and unsent drafts privately on the desktop follows principle 13 ("information belongs
with the part responsible for it"): the desktop can keep drafts while a host is offline without streaming keystrokes,
and matches what terminal sessions already preserve across app restarts.

All eight findings belong in the plan approved yesterday. Closing the old attachment before snapshotting (`handlers.rs`)
is ~40–80 lines to stop duplicate runs and lost retractions; preserving the previous host's transcript on failed restart
(`direct_agents.rs`) shares one ~150–250 line fix and prevents a transient full disk from wedging the session even after
space is freed; and committing/keeping unsaved conversations before Delete or replay loss (~80–130 lines) stops bulk
Replace from dropping resumable sessions.

#### What the user would still run into

- For a stuck agent, Farhelm can only warn that a message may not have been read (necessary: unread state is
  unknowable).
- A persistently full disk still refuses new writes until space is freed, and an externally killed host loses unsaved
  state (necessary).

#### Doubts

Persisting desktop drafts adds work beyond C's ~900-line estimate; if it proves unexpectedly large, C can ship first and
desktop draft persistence right after.

#### What changed

Moved from `Option: C` with `Limits: avoidable` to `Option: other` with `Limits: necessary`. Member A's comparison with
terminal sessions—where half-typed text already survives closing the app—and Member B's clean desktop-vs-host ownership
split convinced me that persisting local drafts and client-only cut-off messages on the desktop is worth its cost rather
than leaving an avoidable loss.

Option: other Confidence: confident Limits: necessary

## Maintainer review

> I agree, although this also has a reasonably strong caveat around complexity. Definitely a good basic principle, but
> rare circumstances that are very high complexity burden to actually fix and that don't matter too much would be
> acceptable as exceptions. As a principle, I completely agree here.

In triage the maintainer chose to fix all eight, and did not choose the separate option that also keeps drafts after the
app closes.
