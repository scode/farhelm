# Should an agent Stop approval card keep its open-tabs warning visible while scrolled?

- Outcome: confident
- Reserved: yes, the user can approve closing a newly opened shell tab without seeing the zero-tab safeguard disappear
- Asked by: triage of trailing-stop-card-drop-zero-tab.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When an agent asks to stop another session, Farhelm opens an approval card headed "Stop a session's agent and close its
terminal tabs". When no terminal tabs are open, the top of the card shows zero open terminal tabs and promises that
Farhelm will not stop anything in that session unless it can verify that no terminal tabs are open.

If you scroll down inside the card to read the "Always allow" explanations near the bottom, those top lines scroll out
of view. If a terminal tab opens in that session while you are reading (for example from a slow "New terminal" request
earlier), Farhelm updates the count above the scroll fold and removes the zero-tab safeguard, keeps your scroll position
at the bottom where the visible text looks unchanged, pauses the answer buttons for 700 milliseconds, and then
re-enables Allow and Always allow. You can click Allow believing the zero-tab safeguard still applies, and Farhelm stops
the session and closes the new shell tab.

The choices were:

- pin a compact live tab-closing summary directly above the Deny, Allow, and Always allow buttons (scrolling it into
  view if the window is too short to pin it);
- keep the current layout, but scroll the card back to the top whenever the zero-tab safeguard changes;
- accept this in Farhelm's written rules, relying on the brief button pause and pinned heading;
- do nothing.

## As the user

I read at the top of the card that zero terminal tabs are open and Farhelm won't stop anything if a tab is open. I
scroll down to see what "Always allow" would permit in the future, then decide to allow just this once. Meanwhile, a
shell I opened earlier finishes appearing. The buttons dim briefly and come back, with nothing visibly changed where I
am looking. I click Allow believing my terminals are protected, and my new shell closes. I expect the current
tab-closing warning to stay visible right beside the buttons.

## Decision

Keep a compact, live tab-closing summary pinned directly above the Deny, Allow, and Always allow buttons on agent Stop
approval cards. The summary shows the current open-tab status—distinguishing a verified zero (where the safeguard
applies) from open tabs (where Stop closes all open tabs) or an unavailable count—and scrolls into view if the window is
too short to keep it pinned beside the answers.

What remains:

- In an unusually short window, the pinned summary and answer buttons cannot both fit without scrolling, so you still
  have to scroll to see both (or the summary may be partly cut off beside the buttons). This is necessary (not
  avoidable) because screen height is finite.
- Pinning the summary leaves slightly less vertical space for the rest of the card's text. This is avoidable only by
  unpinning the summary, and it is small.

Scrolling the card back to the top on change was turned down because it interrupts someone reading the "Always allow"
notes, still leaves the count hidden once they scroll back down, and does not help during ordinary scrolling without a
late tab. Accepting the current behavior in Farhelm's written rules was turned down because a brief button pause with no
visible change does not tell the user that the zero-tab promise disappeared.

## Why

Approving a destructive action depends on seeing its current consequences when you click. Even though the pinned heading
mentions closing terminal tabs, the explicit zero-tab promise gives the user good reason to believe their shells are
safe; letting that promise disappear above the scroll fold defeats it. Pinning the summary beside the answers also helps
with ordinary scrolling (no unlucky timing needed), and matches the maintainer's 2026-12-28 ruling on keeping Replace
terminal-closing warnings in view (`2026-12-28-replace-warnings-in-view.md`).

In `crates/gui/farhelm-gui/src/approvals/card.rs`, `MoreBelow` and `answer_bar` are already measured and pinned together
as one fixed bottom block, so adding a single live summary line there takes roughly 60 to 100 lines without
destabilizing card layout.

## Where the members differed

All three chose Option A confidently in the first round, so there was no debate. Member A suggested moving the tab line
rather than duplicating it; Member B added that the summary should distinguish a current count, a last-known count, and
an unavailable count, state that Stop closes all open tabs when nonzero, and require the changed consequence to appear
before accepting approval in very short windows. The best argument against is that nobody has measured how often this
card actually scrolls at ordinary window sizes.

## Members' answers

### A, first answer

#### As the user

An agent asks to stop another session. I scroll down the card to read what Always allow means. A terminal opens in that
session, and the line saying Farhelm won't stop anything if tabs are open disappears above what I can see. The buttons
grey out briefly and come back. The heading still says Stop closes terminal tabs, so I'm not entirely misled, but I'd
rely on the promise I had read. I'd want the tab count beside the buttons.

#### Decision

Keep one short live line directly above the answer buttons, saying either that no terminal tabs are open and Farhelm
will check again, or how many tabs will close. Move that information there rather than showing it twice.

#### Why

The maintainer agreed on 2026-12-28 that a warning about closing terminals stays in view while the user answers. This is
the same situation.

It also helps without unlucky timing: anyone who scrolls to the bottom sees the count as they answer. Scrolling the card
back to the top would interrupt someone who is reading, and wouldn't help them once they scroll down again.

The card already has a fixed area above its buttons. In a very short window the whole card scrolls and the buttons come
after all the text, so a line attached to them stays next to them. No extra scrolling behavior is needed.

#### What the user would still run into

- In a very short window, the line may be partly cut off while the buttons show. This is necessary, because there isn't
  room.
- The card has slightly less space for its other text. This is small.

#### Doubts

Nobody has measured how often this card scrolls at ordinary window sizes. It may be uncommon.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I read that Farhelm won't stop anything if a terminal is open. I scroll down to find out what Always allow would let the
agent do in future. I decide to allow this request just once. Meanwhile, a shell I opened earlier has finally appeared.

I'd be alarmed to discover that reading the explanation let the terms of this particular request change out of sight.

#### Decision

Keep the current tab count and what Stop will do to those tabs beside the answers. If the window is too short, bring the
changed warning into view.

#### Why

The heading already mentions closing tabs, but the specific promise about zero tabs gives me good reason to believe mine
are safe. A brief pause without a visible explanation doesn't tell me that promise has gone away.

Pinning the summary lets me finish reading without losing my place. It also works when I return to the card after
working elsewhere. Keep the existing pause and protection against clicks begun before the change.

The summary should distinguish a current count, a last-known count and an unavailable count. Only a displayed zero gets
the safeguard. Keep the explanation that Always allow can cover subsequent requests even if this Stop is refused.

#### What the user would still run into

A very short window may require scrolling between the warning and the answers. There may genuinely be insufficient room
for both. Show the changed consequence before accepting approval.

A nonzero count isn't a promise to close exactly that many tabs. Say that Stop closes **all** open tabs.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

An agent asks to stop a session. At the top of the approval card, I see `open terminal tabs: 0` and Farhelm's promise
not to stop anything unless zero tabs remain. I scroll down to read the **Always allow** notes near the bottom. While
the top is scrolled out of sight, a delayed shell tab opens. The safeguard disappears above the fold, the buttons pause
briefly, and when they return I click **Allow** believing no tabs can close—killing my new shell. I expect the
tab-closing status to stay visible right where I click.

#### Decision

Keep a compact, live tab-closing summary pinned directly above **Deny / Allow / Always allow** on Stop approval cards,
showing the current tab count and whether Stop will close tabs, and scroll it into view if the window is too short to
pin it.

#### Why

Approving a destructive action depends on seeing its current consequences when you click. Pinning the summary beside the
answer buttons solves both the late-tab race and ordinary scrolling without yanking the user's scroll position away from
what they are reading (which Option B would do). It also matches the maintainer's ruling on keeping Replace warnings in
view beside answers.

In `approvals/card.rs`, `MoreBelow` and `answer_bar` are already measured and pinned together as one bottom block, so
adding a compact live line there (~60–100 lines) fits cleanly without destabilizing card layout.

#### What the user would still run into

In an unusually short window where even the pinned summary and answer buttons cannot fit together without scrolling, you
still have to scroll to see both. This is necessary because of finite screen height.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary
