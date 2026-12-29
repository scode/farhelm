# How far should Farhelm go to avoid losing a saved queued Codex message rejected right as you quit?

- Outcome: tentative
- Reserved: yes, a saved queued message can be permanently lost on Quit or Restart to update without warning
- Asked by: triage of trailing-quit-lose-saved-queued-prompt.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: partly 2026-12-28

## The question

In a built-in Codex chat session, you queue a message while the agent is busy (or send a mid-turn follow-up held while
the agent waits on a permission prompt or question form) and wait until it is saved on the host. Your prompt box is now
empty. Normally, Farhelm warns before quitting if quitting would lose the only copy of an unconfirmed or returned
message, and skips the warning for messages saved in the host's queue. If you quit (`Cmd+Q` or closing the window) or
click **Restart to update** right as the turn ends and Codex rejects or expires that saved message, the host removes it
from the queue and drops its text, expecting your still-connected desktop app to restore it from memory. Quitting after
the app saw the message leave the queue (before the refusal arrives), or after the host rejected it (before that update
reaches the app), exits without warning and permanently loses the message text.

The choices given to the council were:

- close both windows by having the host keep rejected text until the desktop app confirms receipt (or move it to the
  host's undelivered history if the app disconnects first) and having the app warn on Quit while a dispatched queued
  message is unsettled;
- close only the window after the desktop app saw the message leave the queue (warning on Quit until Codex confirms or
  returns it), and accept the narrower window while the refusal is still in transit in Farhelm's written rules;
- accept both windows in Farhelm's written rules;
- drop the finding without code or rule changes.

During the debate, two members converged on a fifth approach not listed in the brief: keep rejected or expired saved
messages in the host's existing undelivered history even while the sending app is still connected, while continuing to
return them to the open prompt box as usual.

## As the user

While Codex is busy, I type a detailed follow-up, queue it, see that it is saved on the host, and quit Farhelm for the
evening (or click **Restart to update**). If I had quit a second earlier, the host would have kept my message under
**Up** when I reopened Farhelm; if I had quit a second later, Farhelm would have warned me before quitting. Quitting
right as Codex rejects or expires the message exits silently and loses what I wrote.

## Decision

Recommendation (2 of 3 members): keep rejected or expired saved messages in the session's existing undelivered history
on the host even when the sending window is still connected, while still returning them to the open prompt box and
avoiding duplicate **Up** entries for the same message. Never resend them automatically, and do not add Quit warnings
while a safely saved queued message is merely being dispatched.

Limits:

- Rejected messages occupy space in the existing bounded undelivered history (which `/clear` clears, and which evicts
  older entries with a warning if filled). This is avoidable only by adding unbounded storage or a new retention policy,
  and is small because it matches existing undelivered-message behavior.
- Quitting before the live return arrives means any attached files have to be re-attached after reopening, since the
  host keeps only the message text. This is avoidable only by storing attachments on the host for undelivered messages,
  and is small because it matches existing host recovery.
- Without a receipt confirmation from the desktop app, a rejected message that returns to the prompt box and is then
  edited and sent could still remain in the host's undelivered history until `/clear` (and trigger a warning after a
  Restart). This is avoidable only by adding the confirmation exchange this proposal skips, and the majority treated it
  as small while one member saw it as a real cost in ordinary use.

The fuller receipt-acknowledgement design was turned down as too much extra host-to-app coordination and saved state for
a rare timing sliver. Warning on Quit whenever a saved queued message leaves the queue was turned down because quitting
before Codex rejects the message already keeps it on the host, so the warning would mostly be a false alarm during
normal deliveries while still missing rejections in transit. Accepting both windows in Farhelm's written rules was
turned down by the majority because the host already has a place to keep rejected text.

## Why

Once the host accepts a queued message, the user expects it either to run or to stay recoverable under **Up**. When the
sending app disconnected before rejection, the host already writes the full prompt text into `self.undelivered`
(`crates/farhelm-supervisor/src/direct_agent/runtime.rs:2595-2615`); it drops the text only when the sending attachment
still looks connected, recording a textless `PromptState::Refused` ID instead. That makes the actual loss window
narrower than the brief implied: it only happens when rejection occurs while the attachment is still alive and the user
quits before the refusal reaches the app (normally a fraction of a second, though longer on a dying connection).

Reusing `self.undelivered` regardless of attachment state closes both timing windows without a protocol bump, new
checkpoint fields, or false-alarm Quit warnings (making `outbox.rs:90` `needs_local_copy()` warn on every `QueueUpdated`
removal would misfire during ordinary successful dispatches). The tradeoff is extra coordination between live editor
return (`outbox.rs`) and `self.undelivered` (`runtime.rs`) so open windows do not get duplicate **Up** entries,
redundant transcript warnings, or stale undelivered entries after a user fixes and resends a returned prompt.

## Where the members differed

Round 1 split three ways: A chose Option C (accept both windows in the specification, citing the sub-second exposure and
the maintainer's earlier rejection of heavy machinery for rare timing edge cases), C chose Option B (desktop-only Quit
warning for Window 1), and B proposed `other` (reuse the host's existing `undelivered` history even when connected). In
Round 2, C moved from Option B to B's `other` proposal after A showed Option B would produce false alarms during normal
dispatches; A stayed confident on Option C, arguing that B's proposal either leaves already-returned messages lingering
in `undelivered` until `/clear` or needs the acknowledgement step it tried to avoid, and that the timing window is too
rare for either. Correction to the script's tally: `product-council.ts` never treats `other` as agreement and reported
`no majority`, but B and C explicitly converged on the same proposal, making this a 2–1 tentative majority. The best
argument against the recommendation is A's: the exposure is normally a fraction of a second, and keeping connected
rejections in `undelivered` risks stale undelivered entries in ordinary use unless extra cleanup machinery is added.

## Members' answers

### A, first answer

#### As the user

I queued a follow-up, saw that it was saved, and quit. Normally it is delivered, or it's waiting under Up when I return.
To lose it, Codex has to reject it and I have to quit in nearly the same moment. I'd be annoyed to lose a long message,
but I can't picture doing this except by freak timing.

#### Decision

Leave it as it is, and say in Farhelm's written rules that a message rejected at the very moment you quit can be lost.

#### Why

The exposure is smaller than the brief suggests. If I quit before Codex rejects the message, the host sees that my app
is gone and keeps the full text for me under Up. That covers most of Window 1. The loss needs the rejection to have
happened already while the news is still on its way to my app, which is normally a fraction of a second.

So B adds a quit warning that would usually be a false alarm, because the message was safe or about to be delivered. A
closes the gap properly, but needs the host and app to confirm receipt to each other. You called similar work on
messages returned just before a reboot "too much complexity" for "an extreme edge case".

#### What the user would still run into

One queued message can vanish without a warning. Nothing fundamental requires this. Removing it means A: the host keeps
the text until the app confirms it has it. It takes a rejection, which is uncommon, plus a quit within moments, so a
typical user wouldn't meet it.

#### Doubts

On a dying network connection, the host may believe for longer that my app is still there, which widens the gap. It
would still need a rejection and a quit in that time. I read this in the code and didn't run it.

Option: C Confidence: confident Limits: small

### A, final answer

#### As the user

I queue a follow-up, see that it's saved, and quit. Almost always it is delivered, or it waits under Up when I return. I
lose it only if Codex rejects it and I quit before that news reaches my screen. I'd be annoyed, but it takes freak
timing.

#### Decision

Leave it as it is, and say in Farhelm's written rules that a message rejected at the very moment you quit can be lost.

#### Why

If I quit before Codex rejects the message, the host already keeps the full text. So the loss is limited to the time a
rejection takes to reach my app, normally a fraction of a second.

- **C's quit warning** mostly covers a period that is already safe. While Codex is still deciding, quitting loses
  nothing, so the warning would usually be a false alarm.
- **B's proposal** puts the text in the right place, but has a cost in ordinary use. Messages on the undelivered list
  stay there until `/clear`, and Farhelm can warn about them again after a Restart. Suppose a rejected message returns
  to my prompt box, I fix it, and I send it successfully. Farhelm would still list the original as undelivered. Avoiding
  that means telling the host that I got it back, which is the confirmation step B hoped to avoid.

#### What the user would still run into

One queued message can vanish without a warning. Nothing fundamental requires this. Removing it takes B's proposal plus
a way to clear returned messages from the list. A typical user wouldn't meet it.

#### Doubts

On a dying connection, the host may take longer to notice that my app is gone, which widens the gap.

#### What changed

My choice didn't, although B's proposal is better than the listed A. If you want this closed, build B's version with
that extra step. I still think it's too much for this case, especially after you called similar work on returned
messages "too much complexity" for "an extreme edge case".

Option: C Confidence: confident Limits: small

### B, first answer

#### As the user

I queue a detailed follow-up while Codex works, see it waiting, and quit for the evening. Tomorrow I expect either to
see what Codex did with it or to get the message back.

I'd be particularly frustrated if closing Farhelm a little earlier would have saved my writing.

#### Decision

Keep rejected or expired messages that the host already accepted in the session's existing undelivered history,
regardless of whether the sending app is connected. Give them back to the open editor as usual and make them available
through Up after reopening, without resending.

Warn on Quit or Restart to update whenever the desktop really holds the only recoverable copy.

#### Why

A saved message has already passed into the session's care. Having a window connected at the instant of rejection is
poor evidence that someone has received their writing back.

The host already keeps the full message when the sender disconnected before rejection. Use that same recovery path for a
connected sender, retaining the immediate return to the editor and avoiding duplicate history entries by message ID.

This closes both timing gaps without requiring a new acknowledgement exchange or warning everyone who quits while a
safely saved message is being dispatched. It respects the maintainer's distinction between submitted messages and
private unfinished drafts.

#### What the user would still run into

Rejected messages would occupy space in the existing bounded history. A successful `/clear` removes that history, and
enough accumulated failures can push older messages out with a warning. Removing those limits would require more storage
and a different retention policy. I'd keep them.

#### Doubts

The live return and saved history currently settle messages differently. Coordinating them needs care, especially when a
newer draft occupies the editor.

Option: other Confidence: confident Limits: small

### B, final answer

#### As the user

I queue detailed instructions for Codex to follow after its current task, see them saved, and quit for the evening.
Tomorrow I expect either to see what Codex did with them or to get my instructions back.

I don't want a discard warning every time Codex happens to be taking a queued message.

#### Decision

Keep rejected or expired messages that the host accepted in its existing undelivered history, even when the sending app
is connected. Return them to the open editor as usual and make them recoverable through Up after reopening. Never resend
automatically.

#### Why

A correctly narrows the exposure. Once the host knows I've disconnected, it already saves the rejected text. The failure
occurs when it assumes that a connected app will receive the refusal and keep my words.

That existing recovery path is precisely why I'd fix this. Keeping the rejected message there regardless of connection
state removes the timing dependency without introducing a receipt acknowledgement.

B would warn during ordinary dispatches that will succeed, while still missing some actual losses. C accepts losing a
potentially substantial message despite an existing place to keep it.

The live editor return must still work. Coordinate it with the history entry by message ID so the same submission
doesn't appear twice or overwrite a newer draft.

#### What the user would still run into

Rejected messages would consume bounded history space. Accumulating enough failures could evict older entries with a
warning. Avoiding that would require additional retention machinery. The existing limits are reasonable.

#### Doubts

The live return and host history currently settle messages differently. Preserving both behaviors needs care.

#### What changed

A persuaded me that the exposure is shorter than the brief suggests. That strengthens the case against adding quit
warnings or a new acknowledgement protocol. It doesn't outweigh the benefit of reusing existing recovery.

Option: other Confidence: confident Limits: small

### C, first answer

#### As the user

While Codex is busy, I type a detailed follow-up and queue it, see it saved on the host, and leave it to run when the
current turn finishes. Right as the turn ends—and Codex takes or rejects my queued message—I quit Farhelm or click
**Restart to update**. If I quit earlier, the host keeps my message for **Up** recall; if I quit slightly later, Farhelm
warns me before quitting. Quitting right in the middle shouldn't quietly drop what I wrote.

#### Decision

In the desktop app, warn on Quit and **Restart to update** as soon as a saved queued message leaves the host's queue
until Codex confirms or returns it. Accept the narrower pre-update host-transit window in the specification.

#### Why

Closing Window 1 in the desktop app (~40–60 lines) is simple and reuses state the outbox already keeps in memory
(`awaiting_acceptance` retains Codex queued entries until echo or refusal). It aligns dispatched queued prompts with
direct sends and closes the multi-second window while Codex processes a dispatched turn/steer RPC, with zero protocol or
host changes.

Closing Window 2 (Option A, ~120–220 lines plus protocol and checkpoint changes) requires a two-phase
refusal-acknowledgement protocol and checkpointed refused text on the host solely for quitting in the exact sub-second
window between the host rejecting a prompt and the queue update arriving over the wire. Per Principle 9 and the
maintainer's recent rulings against heavy machinery for rare timing edge cases, that complexity isn't justified.

#### What the user would still run into

Quitting in the sub-second window after the host drops an expired or rejected queued prompt and before the queue update
reaches the app still loses that message without warning. Option A's host-app acknowledgement protocol would prevent
this, so it is avoidable, but hitting that exact transit sliver on Quit is rare enough that a typical user wouldn't
plausibly run into it.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

While Codex is busy, I type a detailed follow-up and queue it, see it saved on the host, and quit Farhelm or click
**Restart to update**. Tomorrow I expect either to see Codex act on it or to recover what I wrote with **Up**. Losing
the message simply because Codex happened to reject or expire it right as I quit—when quitting a second earlier would
have saved it—would feel broken.

#### Decision

Keep rejected or expired saved messages in the session's existing undelivered history on the host even when the sending
window is still connected, while still returning the message to the open editor as usual and deduplicating by message
ID. Do not add false-alarm Quit warnings for safely saved messages being dispatched.

#### Why

Once the host accepts a queued prompt, it owns that writing. Dropping the prompt's text on the host purely because a
viewer's channel appears open at that instant (`runtime.rs:2598-2615`) is the root cause of both Window 1 and Window 2.

Reusing the host's existing `undelivered` list—the exact path already taken when the sender disconnected a moment
earlier—closes both windows with zero protocol or checkpoint format changes and avoids Option A's two-phase
acknowledgement machinery. Coordinating live editor return with `undelivered` by message ID avoids duplicate **Up**
entries and keeps immediate editor recovery (with local attachments) when the app stays open, while avoiding Option B's
false-alarm Quit warnings during ordinary queued dispatches.

#### What the user would still run into

Rejected prompts occupy space in the existing bounded undelivered history (cleared on `/clear`, with an eviction warning
if ever filled), and quitting before the live return arrives means re-attaching any files after reopening (matching
existing host undelivered recovery). Removing those limits would require unbounded storage or host-side attachment
retention; both are small and already accepted.

#### Doubts

Coordinating live editor return (quietly placing the prompt back in an empty editor with an inline refusal note) with
the host's `undelivered` list (which normally emits a transcript warning) requires care in `runtime.rs` and `outbox.rs`
so open viewers don't get redundant warnings.

#### What changed

Changed from Option B to Member B's `other`. Member A's critique of Option B was right: warning on Quit whenever a saved
prompt leaves `QueueUpdated` produces false alarms during ordinary dispatches (where quitting before rejection already
preserves the prompt on the host) while leaving Window 2 open. Member B's `other` solves the root cause using existing
host storage, closing both windows without Option A's protocol churn.

Option: other Confidence: confident Limits: small

## Maintainer review

> Just not worth fixing. It's an extreme edge case. Impact isn't that huge. It's fine. I'm just dropping this instead.

After the council answered, the triage page added the council-proposed simpler option (keeping rejected or expired saved
messages in the host's existing undelivered history even when connected) alongside the original choices. The maintainer
marked `partly` on the council's output and chose "Drop without changes" in triage, leaving out both B and C's
recommended host fix and A's specification update.
