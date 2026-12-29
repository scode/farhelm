# Should reboot recovery remember a chat's waiting queue as soon as it appears on screen during reconnect?

- Outcome: confident
- Reserved: yes, waiting queued messages whose host copy was lost in a reboot can be lost
- Asked by: triage of trailing-reboot-during-catch-up-loses.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

You open or return to a built-in chat session on a remote host that already has messages waiting in its queue (for
example, queued before you relaunched Farhelm or while you were looking at another session). While the chat is loading
on reconnect, the host sends the full list of waiting messages and Farhelm shows them on screen, and then the host sends
the rest of the session's undelivered-message records. Today, Farhelm waits until that entire reconnect load finishes
before saving the waiting queue for reboot recovery. If the host reboots in the gap between showing the waiting queue
and finishing the rest of the load, the interrupted-session recovery card omits the messages you just saw (showing
nothing or an older queue from earlier), leaving no **Copy** button for messages whose host copy was lost in the reboot.

The choices were:

- save the waiting queue for reboot recovery as soon as it arrives and appears on screen (including an empty queue), and
  still remove any already-returned messages once the rest of the load finishes;
- accept this reconnect window in Farhelm's written rules;
- drop the finding without code or rule changes.

## As the user

I open a chat on a remote host and see my waiting queued messages appear on screen. Moments later the host reboots.
Farhelm shows the interrupted-session recovery card so I can copy messages lost in the reboot, yet the waiting messages
I just saw are missing from the card — or it offers an older queue from earlier instead.

## Decision

Save the complete waiting queue for reboot recovery as soon as it arrives and displays on screen during reconnect
(including when the arriving queue is empty, so stale entries are cleared), showing delivery as uncertain on reboot and
still removing any message from the recovery card once the rest of the reconnect load confirms it was already returned
earlier.

Limits:

- If the host reboots before the waiting queue reaches the app, Farhelm cannot show those messages on the recovery card.
  This is necessary because the app never received them.
- If the host reboots after the waiting queue arrives but before the remaining undelivered-message records arrive, the
  recovery card may offer an extra **Copy** button for a message that had already been returned earlier. This is
  necessary given what the app has received before the reboot (avoiding it requires waiting for the rest of the load,
  which causes the loss being fixed), and it is small because copying is a deliberate action and the card already says
  delivery is uncertain.
- The recovery copy lives only in desktop memory while Farhelm stays open and must be used before Restart or Replace.
  Avoiding that would require saving recovery copies to disk, which the maintainer previously declined; it is small here
  because it matches existing reboot recovery.

Accepting the gap in Farhelm's written rules or dropping it was turned down because the complete waiting queue is
already in hand and visible on screen, so closing the window is a tiny change that prevents losing user-written text.

## Why

The maintainer already ruled on December 26 that the last known waiting messages stay copyable in desktop memory after a
host reboot. What the user just saw waiting on screen should match what the recovery card offers. Recording an empty
arriving queue matters too, so obsolete instructions from an earlier visit are not offered again.

On the implementation side, the reconnect snapshot already delivers the waiting queue whole
(`crates/farhelm-supervisor/src/service/direct_stream.rs:233-247`) and displays it right away; deferring
`remember_queue` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4103-4105, 4247-4251`) until the remaining
undelivered-message records finish adds an unnecessary loss window. Calling it as soon as the queue arrives and pruning
already-returned IDs when the rest of the load completes takes ~15–25 lines plus a test, with no new storage, UI, or
protocol changes.

## Where the members differed

All three members chose Option A with confidence in the first round, so there was no debate. Member B explicitly noted
that an empty arriving queue should also be recorded right away to clear stale recovery entries, and Member A noted that
if the fix turned out to need more than that tiny move and a test, it would not be worth doing. The best argument
against is that the reconnect window is normally very brief, so dropping the finding would also be defensible if the fix
were not so cheap.

## Members' answers

### A, first answer

#### As the user

I come back to a chat on a remote machine and see my three waiting messages. At that moment the machine reboots. The
card for the interrupted session should offer the messages I just saw. If it shows nothing, or an older list, I'd be
puzzled and might have to rewrite them. This is very unlikely, because loading normally takes a moment.

#### Decision

Once waiting messages have appeared on screen, Farhelm remembers them for a reboot. It no longer waits for the rest of
the chat to load.

#### Why

You already chose to keep the last known waiting messages available after a reboot. What I last saw should be what I can
copy.

I would normally leave something this rare alone, and you recently turned down keeping _returned_ messages across a
reboot as too complex. This is different. It adds no new list, storage or screen. The complete list has already arrived,
and Farhelm only has to remember it a step earlier, using the same code. The current delay guards against an incomplete
list, but the list of waiting messages always arrives whole.

If it turned out to need more than that small move and a test, I'd leave it.

#### What the user would still run into

- If the reboot comes before the list arrives, those messages can't be shown. This is necessary, because the app never
  received them.
- The card might offer a message that had already been returned to me. Avoiding that means waiting for the rest of the
  load, which is the problem being fixed. An extra Copy button does no harm, and the card already says that delivery is
  uncertain.

#### Doubts

Dropping it would also be defensible, given how short the moment is. The tiny cost decides it for me.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I reopen Farhelm, see my queued instructions in the chat, and then the remote machine reboots. The interruption card
says nothing about them, or offers me yesterday's queue instead.

I'd want to copy the messages I just saw. I understand that Farhelm might no longer know whether Codex received them.

#### Decision

Remember the complete waiting queue as soon as it arrives, including an empty queue. Offer its text for copying after a
reboot, mark delivery unknown, and remove messages known to have been returned.

#### Why

The waiting list arrives complete before the remaining delivery records. Farhelm already uses that list for display. It
has enough information at that point to remember what I saw, even though it needs the remaining records to settle
individual submissions.

This is a small correction to the existing recovery behavior. The maintainer declined additional machinery for retaining
returned messages on December 28. That decision makes sense here too. There's no need for another list, a new storage
policy or recovery beyond the existing interruption card.

An empty queue matters just as much. Offering obsolete instructions could lead me to submit something twice.

#### What the user would still run into

If the connection breaks before all the records arrive, the card could offer a message already returned elsewhere.
Establishing that would require information the app hasn't received. Copying remains a deliberate action.

The existing recovery copy lasts only while the app stays open and must be used before Restart or Replace. Extending it
would require the additional retention behavior the maintainer recently declined.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I open a chat on a remote host that has messages waiting in its queue. The chat reconnects and shows my waiting messages
on screen, and then the host reboots moments later. Farhelm shows the interrupted-session recovery card so I can copy
messages whose host copy was lost—yet the waiting messages I literally just saw on screen are missing from the card. I
expect any waiting queue Farhelm already received and showed me to stay copyable after the reboot.

#### Decision

Save the waiting queue for reboot recovery as soon as it arrives and appears on screen during reconnect, then still
prune any already-returned message IDs once the rest of the reconnect load finishes.

#### Why

The reconnect snapshot already delivers the complete waiting queue and displays it immediately; deferring
`remember_queue` until the remaining undelivered-message records arrive creates an unnecessary window that loses
user-written text the app already has in hand.

This upholds Principle 4, Principle 9, and the maintainer's prior reboot-recovery ruling at tiny cost (~15–25 lines plus
a test) with no protocol changes or extra storage. If a reboot cuts off the connection before pruning finishes, the
worst case is an extra Copy button for an already-returned message rather than silent loss of new waiting prompts.

#### What the user would still run into

If the host reboots before the reconnect snapshot reaches the app, Farhelm cannot show waiting messages it never
received; if the host reboots after the snapshot arrives but before the undelivered-message list arrives, Farhelm cannot
know whether a message was already returned and may show an extra Copy button. Both are necessary because the host
rebooted before sending that information to the app.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

## Maintainer review

> Only because it sounds like the fix is really simple. Otherwise, it would not have been worth it.

The maintainer agreed and chose "Save the waiting queue for reboot recovery as soon as it arrives" in triage, matching
the council's recommendation (and echoing Member A's caveat that it is only worth doing while the change stays tiny).
Member B's explicit note to also record an empty arriving queue to clear stale entries was not separately named in the
chosen option.
