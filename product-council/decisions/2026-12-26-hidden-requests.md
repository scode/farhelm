# How should Farhelm reveal information needed to answer a question?

- Outcome: confident
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `agent-waiting-on-you-not-announced.md`, `dialogs-hide-that-more-follows.md`,
  `permission-request-cut-off-unmarked.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-26

## The question

How should Farhelm reveal information needed to answer a question? On Dec 24 you chose “Always show it or say so” for
approval cards and “Fix them all” for accessibility gaps.

## As the user

An agent can need a reply without announcing it. A visible answer button can sit beneath a request whose important lines
are off screen.

## Decision

Announce new requests and forms once without moving focus. Mark hidden content in all scrolling dialogs and permission
requests, including for screen readers. Allow answers without forced scrolling.

## Why

A cue shows there is more to read. Scrolling cannot establish that anyone read it. Real screen reader speech remains
untested.

## Where the members differed

All three agreed immediately. One would also count the environments affected in the title.

## Members' answers

### A, first answer

#### As the user

An agent asks to run a long script. I see twelve lines and the answer buttons, and nothing says there are thirty more. I
allow it believing I read it all. In a bulk delete, the list stops cleanly at the edge of the box and I miss two
sandboxes. In Settings at the normal window size, I never learn that more options lie below. With a screen reader, I
wait for an agent that is waiting for me.

I would care most about permissions and deletions, but I'd want the same sign everywhere.

#### Decision

Farhelm announces each new permission request or question once, without moving the keyboard. Every dialog and request
with hidden content says so, and says how much where that makes sense. The title of a bulk delete that removes whole
environments also says how many.

#### Why

You already ruled that agreeing to something you weren't shown is "a false agreement", and Farhelm's own approval cards
now show "N more lines". Agent permission requests are the same situation.

B would leave Settings unmarked, although it overflows at the default window size. One shared mark for all dialogs is
simpler than deciding which ones count as consent. You called screen reading best effort but worth fixing when cheap,
and this is cheap.

#### What the user would still run into

- I can still answer without scrolling. That is necessary: Farhelm can't know what I read, and your earlier ruling was
  never to hold Allow back.
- Announcements may sound clumsy, because nobody has tried them with a screen reader. Trying one would remove this. It's
  small, since the request is at least spoken.

#### Doubts

Several requests arriving together could be chatty.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I send a message and wait for the agent to finish. If I use a screen reader, I could sit there indefinitely while the
agent waits for me. I want to hear that it needs an answer and what it's asking.

When I read a command before allowing it, I want to know whether I've reached the end. The same goes for the list of
sessions I'm about to delete. A neat last line followed by answer buttons looks like the end.

#### Decision

Announce each new permission request and question form once, without moving focus. Show when there's more to read in
every scrolling dialog and request, and make that information available to screen readers too.

#### Why

The visible answer buttons make a partly visible question particularly easy to mistake for a complete one. The
maintainer already chose to disclose hidden content on approval cards without requiring everyone to scroll through it.

The same convention belongs in Settings and elsewhere. People looking for an option can reasonably conclude it doesn't
exist when the list looks complete. The shared dialog frame makes this a relatively inexpensive standard to apply.

Keep the arrival announcement independent of ordinary progress updates. A waiting request should remain discoverable
after the announcement, including when returning to the session.

#### What the user would still run into

Long content still takes scrolling because screen space is finite. Someone can still approve without reading everything.
Requiring a scroll would slow down familiar approvals without establishing that anyone read them.

#### Doubts

Actual screen reader speech and the frequency of overflow at ordinary window sizes haven't been established. Neither
changes what Farhelm should communicate.

Option: A\
Confidence: confident\
Limits: necessary

### C, first answer

#### As the user

If I use a screen reader in an open agent chat, I send a prompt and wait. The agent asks for permission or opens a
question, but no sound plays and nothing is spoken, so we wait on each other—or I start typing and trigger an answer I
never heard.

In a scrollable dialog like Settings or a bulk deletion warning, or in a long agent permission request, text cuts
cleanly between lines with no scrollbar or cue. It looks complete, so I miss options in Settings or approve a command or
deletion whose real consequence sits below the fold. I want Farhelm to tell me when a request arrives without stealing
focus, and to always show when more text lies out of view.

#### Decision

Announce every arriving agent permission request and question form once politely to screen readers without moving focus,
and show a clear overflow cue whenever text extends below the visible edge in any scrolling dialog, scrolling box, or
agent permission request.

#### Why

Approving a command or bulk deletion while part of it is hidden unmarked is a false agreement—the exact rule the
maintainer set on Dec 24 for approval cards. Likewise, leaving a screen reader user in silence when the open agent waits
violates the Dec 24 decision to fix affordable accessibility gaps.

Option A is also simpler than Option B: `DialogFrame` and `ScrollBox` are shared components, and Farhelm already has
`more_mark` (for line counts in `ask_bar`) and `overflow_cue` (a right-edge thumb for scrolling boxes), plus
`ACTIVITY_SAID_ID`'s polite live announcer. Fixing the shared containers covers confirmations, Settings (which already
overflows at default window height), and every future dialog without special-casing consent.

#### What the user would still run into

- Long requests and dialogs still require scrolling, and a hurried user can still approve past an overflow cue
  (necessary for finite windows; avoiding it by forcing scrolling was rejected on Dec 24; small).
- Live screen-reader speech has not been run on VoiceOver or Orca, so platform announcement quirks may remain until
  tested (avoidable by testing with a screen reader; small for typical users).

#### Doubts

Consecutive requests with identical titles must still announce as distinct arrivals, which needs keying on request
identity rather than static status text.

Option: A Confidence: confident Limits: small

## Maintainer review

> Screen reader support is best effort, and in the context of these code review items, we don't bother fixing unless it
> is absolutely trivial. The suggested path here includes non-trivial changes.

In triage the maintainer chose to drop all three reports. Neither the screen reader changes nor the proposed notice
about hidden text was adopted.
