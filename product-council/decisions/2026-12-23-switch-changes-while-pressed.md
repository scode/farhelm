# If a permission switch changes while you are clicking it, what should the click do?

- Outcome: confident
- Reserved: no
- Asked by: a trial of the council on items from the review feedback queue
- Commit: 32f827515721b35331ff86b77d134e89d9588974
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-23)

## The question

Settings has on/off switches for what agents may do without asking you. A click on one has two halves: the mouse button
goes down, then comes back up about a tenth of a second later. Farhelm flips the switch when the button comes up. The
problem is what happens if the switch changes by itself in between:

1. The permission is off. You click it, and the switch shows on while Farhelm saves the change.
2. You change your mind right away and click again to turn it off. The button goes down while the switch still shows on.
3. At that moment the save from step 1 fails, so Farhelm puts the switch back to off by itself.
4. The button comes up. Farhelm sees a switch that is off, takes your click to mean "turn it on", and turns it on.

You clicked to turn the permission off, and it ended up on. This is an ordinary click with very unlucky timing.

The choices were to ignore the click when the switch has changed, or to leave it alone.

## As the user

I see the switch go off, which is what I wanted, so I leave Settings. I may not notice that letting go of the button
turned it back on until an agent does something I thought I had forbidden. This would almost never happen to me, but if
it did, I would be unpleasantly surprised.

## Decision

If the switch changed by itself in the middle of your click, Farhelm ignores that click. You see the current setting and
can click again. This applies to every switch in Settings that saves immediately.

## Why

A click meant to remove a permission should never grant one. You can turn the switch off again, but that doesn't undo
what an agent did in the meantime.

The timing is very unlikely, and that alone would be a reason to leave it. The fix is worth doing because it is small.
All of these switches are drawn by one shared piece of code that already keeps track of what was on screen, and
Farhelm's permission prompts already ignore a click when what was under it has changed. If the fix turns out to need
more than that one place, the case for it gets much weaker.

## Where the members differed

All three chose this from the start, but A was unsure. A's case for leaving it was that the coincidence is tiny, the
switch visibly shows on, and one click fixes it. A became confident after B pointed out that the user has just seen the
switch go off, so they have a reason to stop looking.

The maintainer has accepted two similar gaps before. The members thought neither covers this. One is about clicks made
before the screen updates, and here it has updated. The other needs the result to be trivially undone, and an agent's
actions may not be.

## Members' answers

### A, first answer

#### As the user

I click a switch to stop agents doing something without asking. A click lasts about a tenth of a second, and the setting
would have to change by itself within it. The likeliest way is that I turned it on, changed my mind immediately, and the
first save failed as I clicked again. I would probably never meet this. If I did, I would see the switch on and click
again. Still, a click meant to remove a permission should never grant one.

#### Decision

If the switch changed while the button was down, letting go does nothing. The user sees the current value and can click
again.

#### Why

Clicks should act on what was on screen, and doing nothing is the safer outcome when the two disagree. That matters more
here than for most controls, because these switches let agents act unasked, and one allows creating billed sandboxes.

On rarity alone I would leave it. What tips it is that one shared helper draws all these switches. It already remembers
which value was shown, so it only needs to remember it at press and compare at release. That is one contained change
with one test, and the permission bar already works this way.

#### Doubts

The case for B is strong. It takes a coincidence inside one click, the result is visible, and one click undoes it. The
maintainer has already accepted sub-second early input and stale controls whose result is trivially undone. If the fix
grows beyond the shared helper, I would choose B.

Option: A Confidence: unsure

### A, final answer

#### As the user

I turn a permission on, reconsider, and click to turn it off just as the first change fails. I see it go off, which is
what I wanted, and I leave settings. Letting go of the button actually turned it back on. I may not notice until an
agent does something I thought I had forbidden.

#### Decision

If the switch changed while the button was down, letting go does nothing. This applies to every settings switch that
saves immediately.

#### Why

A click meant to remove a permission should never grant one. The timing is very unlikely, so this is worth doing only
because the fix is small: one shared helper draws all these switches, and it already tracks which value was shown.

The two accepted gaps don't settle it. The first covers input before the screen updates, but here the screen has updated
and the click is given the opposite meaning. The second relies on the result being trivially undone. Flipping the switch
back is trivial, but undoing what an agent did in the meantime may not be.

#### Doubts

It remains a rare coincidence, so the fix should stay inside the shared helper. An unrelated redraw during a click must
not cancel it.

#### What changed

I'm now confident. B's argument moved me: the user has just seen the switch go off, so they have a reason to stop
looking, and switching the permission off later doesn't undo what an agent did with it. I had leaned too much on the
result being visible. I still think C goes too far in calling this a real boundary failure. The small fix is what
justifies it.

Option: A Confidence: confident

### B, first answer

#### As the user

I turn on permission for agents to manage sessions without asking, then immediately reconsider and click to turn it off.
While I'm pressing the switch, the first change fails and the switch returns to off. I release the button and leave
settings.

I would be quite surprised to discover later that an agent could stop or delete another session without asking me. I
might never notice the switch turning back on, especially since I just saw it turn off.

#### Decision

Ignore the release if the switch changed underneath the press. Apply that rule consistently to settings switches that
save immediately.

#### Why

I decided which change to make when I pressed the switch. If it has already reached the state I wanted, there's nothing
left for my click to accomplish.

The argument for leaving this alone is that the timing is unusual and the result is visible and easy to reverse. But
revoking a permission doesn't undo anything an agent did while it had that permission. Even if no agent acts
immediately, the permission can remain on indefinitely.

Farhelm already checks that a mouse press and release refer to the same choice when answering an agent's permission
request. The settings switches share a helper, so there's a natural place to establish the same expectation across them.
An unrelated redraw shouldn't cancel a valid click.

#### Doubts

None.

Option: A Confidence: confident

### B, final answer

#### As the user

I click to revoke permission for agents to manage sessions without asking. The switch goes off while I'm pressing it, so
I move on as soon as I release the button.

If releasing turned it back on, I might miss that entirely. I could discover it much later when an agent stops or
deletes another session without asking me.

#### Decision

Ignore the release if the switch changed while the mouse button was down. Apply this consistently to settings switches
that save immediately.

#### Why

The coincidence is unlikely, and someone watching the switch closely could correct it immediately. But a permission can
remain granted long after the click. An agent doesn't need to act within that fraction of a second for the mistake to
matter.

The maintainer's accepted exceptions make sense for actions a user can readily undo. Here switching the permission off
again cannot undo an action already taken under it. The other exception concerns input arriving before the screen
updates. In this case the screen has updated and Farhelm interprets the original press as its opposite.

One shared helper covers all five uses, and the permission bar already demonstrates how to associate a release with the
original press. That makes the cost proportionate.

#### Doubts

The change should preserve keyboard and accessibility activation and leave ordinary clicks unaffected by unrelated
redraws.

#### What changed

Member A's strongest argument is that the result is visible and readily corrected. I still favor fixing it because the
risk lasts until someone notices, and the consequences can outlive the permission itself.

Option: A Confidence: confident

### C, first answer

#### As the user

I open a host's settings—or Tensorlake settings—to turn off a switch that lets agents act without asking or create
billed cloud sandboxes without asking. I see it is on and press the mouse button down to turn it off. Before I let go,
the switch flips off on its own because a slow earlier save came back refused or another window changed it. When I
release the button, Farhelm flips it back on—granting the permission I just tried to remove. Even though it shows "on"
afterwards, if I click quickly and move on or close settings, I may never notice until an agent uses that permission. If
a switch changes under my mouse button, releasing should do nothing so I can see the new state and decide again.

#### Decision

If a settings or permission switch changes while the mouse button is held down, releasing the button should do nothing
instead of toggling the new value.

#### Why

A click should act on what the user saw (principle 4) and default to the safer outcome (principle 6). Even though a
state change during a single mouse press is rare—mostly when a user double-taps a slow/refused toggle or holds the
button while reading—silently turning a permission or billed-creation opt-out back on is a real boundary failure, not a
harmless glitch (principle 9).

The fix is tiny and solves the whole pattern at once (principles 8 and 12): every instant-save switch in Settings and
host settings already goes through `presented_switch` (`settings/configured.rs`), and the direct-agent ask bar
(`option_pressed`/`option_clicked`) already uses this exact press-matches-release check in GPUI. Keyboard presses
already act on key-down, so this closes the one remaining half.

#### Doubts

The implementation must verify that assistive-technology activation and automated test clicks still work (the `Checkbox`
helper notes they arrive as pointer press plus release, so capturing on mouse-down should preserve them, but it should
be tested).

Option: A Confidence: confident

### C, final answer

#### As the user

I open host or app settings to turn off a switch that lets agents act without asking or create billed cloud sandboxes
without asking. Seeing it on, I press the mouse button to turn it off. Before I let go—for example, because a slow
earlier save came back refused, or another window changed it—the switch flips off on its own. Letting go flips it right
back on, granting the very permission I clicked to remove. Even though it shows "on" afterwards, if I click quickly or
close settings after seeing it flip off, I can easily miss that an agent now has that permission. Releasing after the
switch changed under my button should do nothing.

#### Decision

If an instant-save settings or permission switch changes while the mouse button is held down, releasing the button
should do nothing so the user sees the current value and decides again.

#### Why

Clicks must act on what was on screen (principle 4) and default to the safer outcome (principle 6). Unlike the accepted
sub-second early-input gap (`R-5NHH8`), the screen already updated here and the press is inverted into the opposite
intent. Unlike trivially undone stale controls (`R-NX2GG`), granting an unasked-action or billed-creation switch cannot
undo work an agent starts before you notice—which is why Farhelm already built `presented_switch`
(`settings/configured.rs`) to guard keyboard presses on these exact switches.

On rarity alone, an invasive fix wouldn't be worth it. Here, all five immediate-save switch sites share
`presented_switch` over our own `Checkbox` component, and `direct_agent/view.rs` already uses the same
press-matches-release check. Closing the mouse half in one shared helper is tiny and consistent (principles 8, 9, 12).

#### Doubts

Assistive-technology and automated clicks must be tested so capturing at mouse-down doesn't break them. As Member A
notes, if the fix unexpectedly sprawled beyond the shared helper and `Checkbox`, leaving it (B) would become more
appealing.

#### What changed

Nothing changed my vote or confidence. Member A's case for B rests on rarity and `R-NX2GG`/`R-5NHH8`, but these switches
already reject that exemption for keyboard input (that's why `presented_switch` exists), and fixing the one shared
helper is simple enough to meet principle 8's bar.

Option: A Confidence: confident

## Maintainer review

> I agree because this is the sensible behavior from a user's perspective. The user should not be asked to understand or
> expect, or be on the lookout for, any kind of race of this kind. The only reason not to implement the decision that
> the council decided would be if it is exceedingly complex. Otherwise, the council's decision is the only obvious,
> reasonable answer from a user's perspective here.

The maintainer could not follow the first description of this problem, which spoke of "holding the mouse button". "The
question" above was rewritten during the review.
