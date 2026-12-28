# What happens to messages returned just before a reboot?

- Outcome: tentative
- Reserved: yes, unresolved messages can be lost
- Asked by: landed-plan review of recover-waiting
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-28

## The question

Should the open app keep messages returned by a shutting-down host? Should recovery continue after Restart?

## As the user

I queue a follow-up, the host reboots, and I restart several interrupted sessions together without opening each recovery
card.

## Decision

**Returned messages (confident)** Keep returned text alongside waiting messages in the open app. Show delivery status
and attachment counts. Never resend automatically. Keep Quit and Replace warnings. This cannot recover messages the app
never saw or restore attachments.

**After Restart (tentative)** Keep unresolved copies in a visible Copy and Dismiss list across single, bulk and
customized restarts. Keep them out of Up history. Retire them on dismissal or successful conversation clearing. Warn
before bounded storage drops writing. Delivery may stay unknown and eviction can still cost work.

## Why

The advice to copy before restarting does nothing for someone who restarts in bulk. Separate recovery avoids submitting
twice. Desktop memory cannot establish what the host delivered.

## Where the members differed

All wanted returned text kept despite different scheduling choices. B spotted bulk loss. A and C changed their minds
about retention, and A withdrew Up history because it invites resending. B stressed the avoidable risk at the memory
limit.

## Members' answers

### Q4: A, first answer

#### As the user

I've queued three follow-ups for a busy agent on a remote machine, and then I reboot that machine normally. Farhelm
stays open. I expect the interrupted session to show my three messages with Copy, since that is what this feature is
for. Instead the card may show nothing, because the host handed the messages back just before it went down. A power cut
would have kept them. I'd never guess why.

#### Decision

Keep returned messages too, until the user quits. After a reboot, the session's card shows them with Copy, marked "not
delivered" or "may have been delivered". Quit and Replace warn about them.

#### Why

The maintainer's choice already covers this: "Let you copy drafts and failed messages, mark uncertain delivery." A
normal reboot is the ordinary kind, so the feature shouldn't depend on an abrupt one.

The app has the text and then removes it from its reboot copy when the host returns the message. The correction is to
remember the last returned list beside the last waiting list, in memory. Both follow the host's updates, so `/clear` or
a new run still empties them.

The cost is moderate: one more remembered list, the card, the shared loss check and tests. The card must also show them
if the host recorded the agent as exited rather than interrupted. No disk storage, host change or resend is needed.

#### What the user would still run into

- Delivery can be unknowable. This is necessary.
- Files must be attached again. Few would mind after a reboot.
- A crash still loses the text. Disk storage would fix that, but the maintainer explicitly accepted this loss, so I'm
  not counting it as new.

#### Doubts

I read the code but didn't watch a real reboot. How often the return reaches the app before the connection drops is
unknown.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I queue a detailed follow-up while an agent is busy. The host reboots for maintenance. I leave Farhelm open and come
back expecting to copy my message. Whether the agent stopped a second before the host went down or at the same time
shouldn't decide whether I get my writing back.

#### Decision

Keep messages the host reports as undelivered or uncertain available for copying after a reboot, alongside messages last
seen waiting. Preserve what Farhelm knows about delivery and never resend automatically.

#### Why

An orderly shutdown can currently give the app better information and leave me worse off. A returned message disappears
from the waiting list, then the host's record of the return can disappear during reboot.

The app already receives the returned text, message identity, delivery assessment and attachment information. Retain a
bounded copy in desktop memory alongside the waiting messages. Reconcile the two by message identity, including when
updates arrive in different orders. Two deliberately identical messages remain two messages.

Honor successful clears, take-backs and subsequent authoritative delivery information. Include the remaining local
copies in Quit and Replace protection. This needs coordinated work on recovery, recall and the interrupted-session
display, but no new disk storage or automatic delivery mechanism.

#### What the user would still run into

The app cannot recover text it never received if the host also lost it. Delivery can remain unknowable. Files may need
attaching again. Preserving messages across app exit would require storage the maintainer explicitly declined, and a
crash can still lose them.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I have a busy direct-agent chat on a remote host and queue two follow-up prompts. Then the host does an ordinary,
orderly reboot (such as `sudo reboot` or a VM restart). Moments before the machine goes down, the agent exits and the
host returns my waiting prompts—which clears the waiting list—and then the machine finishes rebooting and loses its own
record of those returned prompts. When Farhelm shows the interrupted session card, there is nothing for me to copy. That
breaks the promise of keeping waiting prompts across a reboot on the most common kind of reboot.

#### Decision

Fix this now: while the app stays open, keep returned undelivered messages in memory alongside the waiting queue so the
interrupted card still lets you copy them (and names their file counts) after an orderly reboot.

#### Why

Users expect an orderly reboot to preserve at least as much as a sudden power cut; losing queued prompts specifically on
a clean reboot feels broken. The intended behavior—in-memory copyable recovery until quit, no disk storage, no automatic
resend—is already settled. The fix is small and desktop-only: `LastQueue` in `drafts.rs` keeps the last observed
`transcript.undelivered()` alongside `messages` (preserving waiting text if the host omitted it, carrying `uncertain` so
confirmed non-delivery stays distinct from unknown delivery, and deduplicating anything already put back into the unsent
editor draft), `card.rs` renders them on the interrupted card, and `PromptDrafts::recovery` includes them in
Quit/Replace warnings. No host or protocol changes are needed.

#### What the user would still run into

- Delivery of messages last seen waiting can still be unknown after a reboot (necessary: the host lost state).
- A prompt returned earlier in a long run that you manually retyped and sent could still appear on the card after a
  later reboot until `/clear` or Restart; avoiding that would need a dismiss control or text matching, which is small
  and harmless.
- Quitting or crashing still clears in-memory copies (already accepted by the maintainer's in-memory choice).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

A host reboots while I have messages waiting. The session's card lists them, says Farhelm can't tell whether they
arrived, and lets me copy each one before I restart. That's honest, and it's enough to carry on.

#### Decision

Nothing else needs doing beyond Q4.

#### Why

The report's other leftovers are settled or harmless:

- **Replace with confirmations off:** it could drop these messages without asking. The later quit and replace work fixed
  that, and I confirmed it in the current code.
- **Docs:** the page on what survives a reboot now says an open app keeps the last queue it saw.
- **Older messages after a second reboot:** this needs a restart from another copy of the app, then another reboot
  before this one opens the chat. The card says these are the messages Farhelm "last saw", which stays true.

Not resending is right, because the agent may already have acted on a message.

#### What the user would still run into

- The list can be out of date if the agent took a message while I was looking at another session. The card says delivery
  is unknown. Following every chat in the background would narrow this, at a constant cost for little gain.
- The two-reboot case above can show old messages. Nothing fundamental requires it, but it is rare and nothing is lost.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

After a reboot I restart six sessions at once. When I open one, I want to see that three of my messages from before the
reboot may not have arrived. I want to read them, copy what I still need and dismiss the rest. I don't want to discover
them by pressing Up, or send an old one by pressing Up and Enter out of habit.

#### Decision

A restarted chat shows a small list above the prompt box: the messages from before the reboot, whether each may have
been delivered, and how many files to add again. Each has Copy, and the list has Dismiss. They are not added to Up, and
nothing is sent.

#### Why

A separate list is easy to find and can't be sent by accident. Under Up, these messages would look like any other entry,
with no sign that they may already have been delivered. Dismiss also gives the Quit and Replace warnings a clear end.

The recovery card already draws this list, so the restarted chat can reuse it. It works the same after every kind of
Restart, and belongs with Q4.

- **They stay** until I dismiss them, a successful `/clear` removes them, or the host shows what happened to them. A
  refused `/clear` leaves them.
- **No silent eviction:** apply the limits Farhelm already uses for undelivered messages, 128 messages or 1 MiB. If the
  oldest must go, the list says how many went.

#### What the user would still run into

- I only see the list when I open that chat. Quit still warns if I never do. A sidebar mark would help, but few would
  need it.
- Going past the limit loses the oldest messages. A queue holds at most 16, so it would take many ignored reboots, and
  the list says so.
- Another copy of the app may know more than this one. This is rare.

#### Doubts

None.

#### What changed

I withdraw Up history. B's and C's separate copies are better, because an Up entry can't carry its own warning and is
one keypress from being sent. I also added a notice for anything dropped.

Option: C Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

After a host reboot I mark several interrupted sessions and restart them together. Later I open one to finish the
follow-up I queued yesterday. I never saw its recovery card, and now there's nothing to copy. I expected Restart to
bring my work back.

#### Decision

Keep the recovered messages available in the same session after Restart, including Restart with and bulk restarts. Let
me copy or dismiss them without sending anything.

#### Why

The card's instruction to copy first works only if I visit that card. A batch containing only restarts can run
immediately. The new run's empty queue then replaces the old observation.

Keep the unresolved recovery copies separate from the new run's queue. Reuse the existing message recovery experience
where possible, retaining their original delivery warnings and file counts. A normal restart shouldn't require another
question or a trip through the clipboard.

This belongs with Q4's follow-up. It requires distinguishing earlier recovery copies from current messages, reconciling
any matching host records, and respecting deliberate clears. It also avoids presenting old messages as belonging to a
later run after another desktop restarted the session.

Two reported gaps are already addressed on current main. Replace protects recovery text despite Skip, and both
referenced documentation pages explain the open app's recovery feature.

#### What the user would still run into

Another desktop may have received information this one never saw. Without surviving host evidence, the app can only
identify its own last observation and say delivery is uncertain. It should label older copies accordingly.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I restart several interrupted sessions together. When I return to one, I want to see the follow-ups that might have
disappeared. One asked the agent to publish something. I'd want to check whether it already happened before putting
those words anywhere near Enter.

#### Decision

Show a compact, keyboard-accessible recovery notice in the restarted chat, with a count and an expandable list offering
Copy and Dismiss for each message. Keep these messages out of ordinary Up history unless the user deliberately puts them
into the editor.

#### Why

Up history is familiar, but selecting an earlier prompt and pressing Enter is also a familiar way to repeat work.
Delivery uncertainty should remain visible when deciding whether to reuse the text.

Keep the recovery list separate from the live queue across every kind of Restart. Preserve delivery information and file
counts. Copy leaves the original available. Dismiss removes it. A successful `/clear` retires the old conversation's
copies. A refused clear leaves them intact.

Reuse the existing recovery controls and Quit and Replace protections. Keep bounded storage, surface pressure before
reaching the limit, and let users resolve older copies. If unavoidable eviction occurs, retain a conspicuous notice
identifying the loss and count. Never silently overwrite earlier recovery messages with a new queue.

#### What the user would still run into

Delivery can remain unknown. Copying requires a separate dismissal. A sufficiently large backlog of unresolved messages
could still exceed the memory limit and lose writing. Preventing that entirely requires unbounded retention, persistent
storage or restricting further work.

#### Doubts

None.

#### What changed

A's Up proposal is economical, but it makes potentially consequential repeat submissions too easy. C's separate controls
preserve the distinction between recovering text and deciding to send it. I've made discoverability and eviction
behavior explicit.

Option: C Confidence: confident Limits: avoidable

### Q5: C, first answer

#### As the user

Once orderly reboots keep returned messages copyable (Q4), an open Farhelm window lets me copy my waiting prompts after
a host reboot, tells me how many files to attach again, warns me before replacing a session or quitting would discard
them even when session confirmations are off, and never resends them behind my back. The docs now match this behavior
too. I do not run into any other problem here.

#### Decision

Leave everything else from this change as it stands; no further work is needed beyond Q4.

#### Why

Checking current main shows that two of the report's other leftovers are already resolved: `quit-drafts` (#7028) added
the Replace warning for recovery-only waiting messages even with Skip session confirmations on
(`drafts.rs::replacement_loss`), and both website docs pages (`what-survives-what.md` and `stop-restart-resume.mdx`)
already note that an open app keeps the last seen queue after a reboot. The only remaining item—seeing older messages if
you restart the chat from a second copy of Farhelm and then reboot the host again before the first copy opens that
chat—is rare, never loses data or resends, and already describes itself accurately ("Farhelm last saw…").

#### What the user would still run into

If two copies of Farhelm are open, restarting from the second copy followed by another host reboot before opening the
chat in the first copy shows the earlier observation. Nothing fundamental prevents carrying a run ID on interrupted
session listings to clear it, so it is avoidable, but a typical user will rarely hit it and the wording stays truthful.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

My remote host reboots overnight. In the morning I mark six interrupted sessions and click Restart/Replace to bring them
back at once, never opening their recovery cards. When I later open one of those chats—even after sending a quick
check-in message, or if the restart failed—I want to see the follow-ups I had queued before the reboot, know whether
they might already have gone through, see how many files to attach again, and copy or clear them deliberately without
risking an accidental resend.

#### Decision

Plan a follow-up (with Q4) that keeps unresolved pre-reboot waiting and returned messages in a separate, visible
Copy-and-Dismiss recovery strip inside the session across individual, Restart-with, and bulk restarts—never in `Up`
history.

#### Why

Separate Copy and Dismiss beats Member A's `Up` history on all three user risks:

- **Finding them:** `Up` history hides messages as soon as the initial editor note retires on the next send, and is
  unreachable if a Restart fails and leaves the chat closed with no editor (`R-ZW3YM`). A dedicated recovery strip
  (reusing the interrupted card's existing list UI) stays visible until handled.
- **No accidental resends:** `Up` puts uncertain-delivery prompts one `Enter` away from resending without per-entry
  delivery status or file counts. Copy forces deliberate paste and review.
- **No silent eviction:** Normal prompting never pushes pre-reboot copies off a history stack. Keep them in desktop
  memory separate from the live queue; reconcile settled IDs if known; clear them on explicit Dismiss, successful
  `/clear` (not a refused clear), Replace/Delete, or quit/UI reset; keep Quit/Replace warnings active until resolved;
  and if repeated reboots ever hit a memory bound, show an explicit overflow notice instead of evicting silently.

#### What the user would still run into

- Delivery of prompts last seen waiting remains uncertain after a reboot, and another Farhelm copy's actions remain
  unseen (necessary without host persistence).
- Copied messages stay visible and trigger Quit/Replace warnings until you click Dismiss or run `/clear` (small).

#### Doubts

None.

#### What changed

Held Option C and explicitly rejected Member A's `Up`-history alternative: `Up` hides copies after a send, fails when no
editor exists, and invites accidental resends of uncertain prompts, whereas reusing the card's Copy list with Dismiss
avoids all three.

Option: C Confidence: confident Limits: small

## Maintainer review

This is just not worth it, the return messages bit. Too much complexity. It's an extreme edge case. Let's not bother.
