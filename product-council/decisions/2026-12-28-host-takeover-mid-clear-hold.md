# Should taking over a host mid-/clear return held messages as unsent drafts instead of auto-sending them later?

- Outcome: confident
- Reserved: no
- Asked by: triage of trailing-completed-replacement-clear-receive-held.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

In a built-in chat session on a remote SSH host, you run `/clear`, type a follow-up message meant for the new
conversation, and press Enter while Farhelm waits for the agent to open it. Before that clear finishes, another Farhelm
installation takes over the host; there, your original `/clear` may fail or be cancelled and another `/clear` may
succeed, or you may simply keep working in the new conversation there. Later, you click **Take over** in your original
window to bring the host back. Today, when the first window reconnects and sees the conversation count went up by one
with no clear pending, it assumes its own `/clear` just finished and automatically sends the held message (or attaches
it to a still-pending replacement clear from the other installation). Your old message is sent without asking into a
conversation that another installation started or already worked in.

The choices were:

- return any `/clear`-held messages as unsent drafts whenever another installation takes over the host;
- accept this in Farhelm's written rules;
- track a durable ID for each `/clear` across host and app so held messages auto-send only if your exact `/clear`
  succeeded;
- drop the finding without code or rule changes.

## As the user

On my laptop I run `/clear`, send my first message for the new conversation, and close the lid before it opens. At my
desk I take the host over and work in that session (or start a fresh conversation there). Later I open the laptop and
click **Take over**. Without asking, the laptop fires off the stale message I typed before switching machines into
whatever conversation is active now.

## Decision

Whenever another Farhelm installation takes over a host, return any locally held `/clear` messages as unsent drafts
across all affected sessions (including ones not currently on screen), preserving any newer draft in the prompt box
(falling back to **Up** history when needed) and keeping automatic sending intact across ordinary network disconnects.

Limit: if your original `/clear` actually succeeded during a brief takeover in which nothing else happened, taking the
host back leaves your held message in the prompt box (or **Up** history) so you press Enter once more instead of it
auto-sending. This limit is avoidable (tracking a durable ID per `/clear` across host and app, or checking whether the
conversation was used in the meantime, would preserve auto-send) and is small — arguably preferable after a deliberate
ownership change, since reviewing a pre-takeover message before sending is safer than being surprised by an automatic
send.

Tracking durable `/clear` IDs across the host and app was turned down because it adds extra host-to-app coordination and
saved state just to save a single press of Enter after a takeover, and would still auto-send stale instructions when
your own `/clear` succeeded and you later worked in that conversation on the other machine. Accepting the behavior in
the written rules was turned down because a deliberate takeover is a real break in work and the safer fix is small.

## Why

Taking over a host transfers control to another machine where the user may start a different conversation or carry on
working in the cleared one. Automatically sending instructions queued before that transfer can steer an active
conversation unexpectedly or tell an agent to redo or undo recent work. Unlike a transient network drop, a takeover is a
deliberate break (`INTERNALS.md` `R-PKF9T` distinguishes host takeover from multi-helm sharing) where returning the
draft to the user is what most people expect.

On the implementation side, the desktop app already distinguishes `OwnedElsewhere` from ordinary disconnects
(`crates/gui/farhelm-gui/src/session_pane/unavailable.rs:365-375`) and already has a cut-off return path for held drafts
(`direct_agent/outbox.rs`, `drafts.rs`, `view.rs`). Connecting those two is GUI-only (~30–50 lines), requires no host or
protocol changes, and keeps Quit/Replace draft protections intact. Option C's durable clear IDs would take ~150–250
lines plus protocol and checkpoint bumps.

## Where the members differed

In Round 1, B and C chose Option A while A chose Option B (viewing the brief's double-takeover-with-failed-clear
sequence as too contrived and worrying about slightly degrading the case where your own `/clear` succeeded). In Round 2,
A moved from B to A after B's point about working elsewhere led A to check the simpler case: even when your own `/clear`
succeeds during a takeover (such as closing a laptop lid and continuing on a desktop), returning later still fires the
old message into the middle of that work. All three ended confident on Option A. The best argument against is A's
original concern: it adds takeover-specific handling to already dense outbox logic and requires an extra Enter press
after a brief takeover where nothing changed.

## Members' answers

### A, first answer

#### As the user

I can't come up with a realistic situation. I'd have to type `/clear` and a message, take the host over from another
computer within seconds, have that clear fail, clear again there, then return to the first computer with its window
still open. My message would then go into a fresh, empty conversation, which is roughly where I wanted it. I'd see it
there and could stop it.

#### Decision

Leave it as it is, and note in Farhelm's written rules that after a host changes hands twice, a held message can go into
a new conversation opened by the other computer.

#### Why

It takes several unlikely steps in a row, and the result is mild. Nothing is lost, and the message still starts a new
conversation.

A is small, but it adds a special case for takeovers to code that already has many. It also makes the more likely
outcome slightly worse: if my own clear worked during a brief takeover, my message would come back instead of being
sent. C is far too much for this.

Farhelm's design rules already say not to justify choices by what happens when several installations act on one host.
One sentence keeps reviews from raising this again.

#### What the user would still run into

A held message can be sent into a conversation started from another computer. Nothing fundamental requires this.
Removing it takes A. A typical user would never meet it, and would barely be bothered.

#### Doubts

If someone else had taken over the host, my message would land in their conversation. Two people trading one host within
one `/clear` is even harder to picture.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

On my laptop I run `/clear`, send the first message for the new conversation, and close the lid before it opens. At my
desk I take the host over. The clear did work, so I carry on in that new conversation for an hour. Later I open the
laptop and take the host back. My old message suddenly goes out into the middle of that work. I'd be startled, and the
agent might redo or undo something.

#### Decision

When another Farhelm takes over the host, messages still held for a `/clear` come back to me as unsent. They return to
the prompt box, or go under Up if I've already started writing something else. I decide whether to send them.

#### Why

My message was meant to be the first in a fresh conversation. After I've worked elsewhere, Farhelm can't know that it
still fits. Taking over a host is a deliberate break, unlike a dropped connection, where sending automatically is still
right.

The app already knows when another Farhelm has taken over, and it already has a way to return held messages. This
connects the two and needs no change on the host. Tracking each clear separately (C) costs far more and wouldn't help
here, because the clear in my example is my own.

It should also cover chats that aren't on screen at the time.

#### What the user would still run into

After a brief takeover in which nothing happened, I have to press Enter once more. Farhelm could avoid that only by
finding out whether the conversation was used in the meantime. That isn't worth building, and few people would mind.

#### Doubts

I followed this in the code but didn't run it.

#### What changed

I moved from B to A. I had judged only the brief's scenario, which needs a failed clear and then a second one. B's point
about returning after working elsewhere made me check the simpler case, where my own clear succeeds. The old message is
sent automatically there too, and closing a laptop at the wrong moment is enough to cause it.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I start a fresh conversation and immediately send instructions for it. Before it opens, I move the host to another
computer, change what I'm doing there, then bring it back.

I wouldn't expect my first computer to inject those old instructions into the conversation I started elsewhere. They
might even tell the agent to undo work I've since decided to keep.

#### Decision

When another installation takes over, return every message still held locally for `/clear` as unsent. Explain why,
preserve any newer draft, and let me decide whether to send the returned messages after taking the host back.

#### Why

Transferring control of the host is a meaningful break in my work. An ordinary network interruption isn't. Preserve
automatic sending through the latter.

The conversation count establishes that one fresh conversation opened. It cannot establish whose request opened it. The
app can already recognize another owner, and the messages in question haven't left the original app.

Apply the rule to all affected sessions, including ones I switched away from, and to messages ready to send but still
held locally. Leave messages already submitted to the host alone.

Tracking the identity of every clear across reconnections would preserve automatic sending in more cases. I don't think
the convenience warrants that machinery for a deliberate change of ownership.

#### What the user would still run into

If my original clear succeeded during the takeover, I'll have to send the message again myself. Avoiding that would
require identifying the successful request across installations. Even then, I might prefer to review the instructions
after working elsewhere.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### B, final answer

#### As the user

I start a fresh conversation and submit instructions while it opens. I then move the host to another computer, work
there, and eventually take it back.

I'd be surprised if returning to my first computer caused it to send instructions I'd written before moving the host.
Even if the conversation is fresh, my plans may have changed in the meantime.

#### Decision

When another installation takes over, return messages still held locally for `/clear` as unsent. Explain why and
preserve any newer draft. Keep automatic sending through ordinary connection interruptions.

#### Why

Taking over a host is a deliberate transfer of control. It gives the new owner the opportunity to change the
conversation and continue working. Returning control later doesn't establish that the original instructions still belong
there.

The app already recognizes this transfer and knows how to return held messages. Apply that behavior to every affected
session, including those out of view.

I wouldn't introduce durable clear identities. The benefit would be saving a second press of Enter in an unusual
situation where reviewing the message is reasonable anyway.

#### What the user would still run into

If my original clear succeeded during a brief takeover, I'll have to send the message myself. Tracking the successful
clear across installations could restore automatic sending. The inconvenience is small following a deliberate transfer
of the host.

#### Doubts

None.

#### What changed

A makes a convincing case that the exact sequence is unusual. But the replacement conversation needn't still be empty
when I return, and stopping an agent after it receives instructions might be too late. The existing ownership
distinction makes the safer behavior inexpensive. The rule against designing for simultaneous owners explicitly
distinguishes a takeover.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I run `/clear` in a chat on a remote host, type my first message for the new conversation, and press Enter while
`/clear` is still finishing. Before it finishes, another Farhelm installation takes over that host, so this window shows
the host as managed elsewhere. Later I come back and click **Take over**. I would not expect this window to silently
fire off a message I typed before the takeover into whatever conversation is there now—I'd want my text back in the
prompt box so I can check the chat and press Enter myself.

#### Decision

Whenever another Farhelm installation takes over a host, return any `/clear`-held messages as unsent drafts instead of
holding them to auto-send after a later take-back.

#### Why

Returning held messages on takeover is both safer and matches what the user expects after host ownership changed hands.
Even if the original `/clear` happened to succeed during a brief takeover, reviewing the conversation and pressing Enter
once is much better than being ambushed by an automatic send—and it cleanly prevents sending into a replacement
conversation from another installation.

The fix is small (~30–50 lines), purely in the desktop app, and reuses the existing cut-off return path (keeping
Quit/Replace warnings intact) without adding Option C's ~150–250 lines of durable clear IDs and protocol/checkpoint
changes.

#### What the user would still run into

If your original `/clear` actually succeeded while another Farhelm briefly owned the host, taking the host back leaves
your held message in the prompt box (or **Up** history) so you press Enter again instead of it auto-sending. Tracking
durable clear IDs (Option C) would avoid this, so it is avoidable, but pressing Enter once after a host takeover is
minor and arguably preferable.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

I run `/clear` in a chat on a remote host, type my first message for the new conversation, and press Enter while
`/clear` is still finishing. Before it finishes, another Farhelm installation takes over that host, so this window shows
the host as managed elsewhere. Later I come back and click **Take over**. I would not expect clicking **Take over** to
silently fire off a message I wrote before ownership changed into whatever conversation exists now—I'd want my text back
in the prompt box so I can check the chat and press Enter myself.

#### Decision

Whenever another Farhelm installation takes over a host, return any locally held `/clear` messages as unsent drafts
instead of auto-sending them after a later take-back, while preserving normal auto-sending across ordinary network
disconnects.

#### Why

Taking over a host is an explicit transfer of control (`R-PKF9T` distinguishes it from multi-helm sharing), not a
transient network blip. Returning locally held drafts when `OwnedElsewhere` occurs stops stale instructions from firing
into a replacement conversation started elsewhere, and even when the original `/clear` happened to succeed during a
brief takeover, reviewing the chat and pressing Enter once is safer and less surprising than an automatic send triggered
by **Take over**.

The desktop app already distinguishes `OwnedElsewhere` from ordinary disconnects (`unavailable.rs:365-375`), so
returning held drafts reuses the existing cut-off return path (~30–50 lines, GUI-only, preserving newer drafts and
Quit/Replace warnings) without Option C's protocol and checkpoint changes.

#### What the user would still run into

If your original `/clear` actually succeeded while another Farhelm briefly owned the host, taking the host back leaves
your held message in the prompt box (or **Up** history) so you press Enter again instead of it auto-sending. Tracking
durable clear IDs (Option C) would avoid this, so it is avoidable, but pressing Enter once after a host takeover is
minor and arguably preferable.

#### Doubts

None.

#### What changed

Nothing changed; I remain confident in Option A. Member A's best argument—that returning the draft slightly degrades the
case where your own `/clear` succeeded during a brief takeover—cuts the other way for me: after another installation
took over the host, silently auto-sending a pre-takeover message when I click **Take over** is surprising, whereas
pressing Enter once is trivial and safe.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer agreed and gave no reason on the council picker. In triage they chose "Return /clear-held messages as
unsent drafts whenever another installation takes over" and added this condition:

> If this turns out significantly more complicated during implementation, the plan should simply stop, and as a
> follow-up item, inform that it was not taken because of complexity.

Member B's suggestion to display an explanation alongside returning the draft was not separately named in the chosen
option.
