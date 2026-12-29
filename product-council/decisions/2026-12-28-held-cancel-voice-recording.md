# Holding Cancel on a voice recording across an instant microphone-switch swap: should Farhelm fix it or drop it?

- Outcome: confident
- Reserved: yes, newly dictated speech can be discarded if Cancel stays held across an instant recording switch
- Asked by: triage of trailing-held-cancel-discards-resumed-speech.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

When a microphone fails during voice dictation, Farhelm keeps the interrupted recording in the saved-recording bar above
a session's input. Picking a different microphone there automatically resumes that recording once the new microphone
choice finishes saving. If, while that preference is still saving, the user starts another recording and holds the mouse
button down on Cancel (or Send), and the active microphone fails in the exact same screen update that the saved
microphone choice finishes, Farhelm reopens the earlier recording on the same live recording bar without the Cancel and
Send buttons ever disappearing. Because those buttons are not tied to a single recording attempt, a mouse button kept
held across the swap still acts on the newly reopened recording—discarding any new speech dictated while holding Cancel
once the button is released, or sending the reopened recording unasked if Send was held.

The choices were:

- drop without changing code or Farhelm's written rules (matching the 2026-12-28 decision on the sibling Send case);
- tie live Cancel and Send buttons to each individual recording attempt so a held press can never act on a replacement
  recording;
- accept the behavior in Farhelm's written rules.

## As the user

I struggle to picture this happening in real use. My microphone fails, I pick another from the saved-recording bar, and
before that choice even finishes saving I start another recording and press and hold the mouse button down on Cancel. In
the single screen update before anything redraws, the microphone fails again at the exact instant the preference
finishes saving, reopening my earlier recording in place. I then keep holding Cancel down while dictating new words into
the reopened recording and finally release the mouse over Cancel, throwing away the words I just added. Someone holding
Cancel is about to throw a recording away, not dictate new sentences into it.

## Decision

Drop this without changing code or Farhelm's written rules.

What the user would still run into:

- In that exact sequence inside a single screen update, releasing a held Cancel press discards any new speech added
  after the earlier recording reopened (the earlier saved audio remains), and releasing a held Send press sends the
  reopened recording unasked. This is avoidable by tying the live Cancel and Send buttons to each individual recording
  attempt, and small because it requires a second microphone failure and a preference save completing inside one screen
  update plus the user continuing to dictate while holding Cancel down.

Tying the live buttons to each recording attempt was turned down because it adds extra tracking for a contrived sequence
nobody would plausibly hit, and the maintainer had already discarded the matching Send case of the exact same mechanism
on 2026-12-28. Writing an exception into Farhelm's rules was turned down as noise nobody needs to read.

## Why

Losing new speech here requires stacking four unlikely events in one screen update and then continuing to speak while
holding the mouse down on Cancel, and the original saved recording still survives. On 2026-12-28 the maintainer
discarded the matching Send swap (`trailing-delayed-cancel-new-recording.md`, #7199), which is slightly worse because it
sends audio unasked without requiring dictation during a held press. Nothing new here justifies reopening that call.

Wiring per-recording button identities in `voice/overlay.rs` and `voice/controller.rs` is modest (~25–40 lines plus
tests) and matches how the saved-recording bar already works, so it would be sensible cleanup if someone is already
editing those buttons, but it is not worth scheduling on its own.

## Where the members differed

All three chose Option A (drop) in the first round, so there was no debate. The best argument against dropping is that
the fix is small (~25–40 lines) and mirrors the saved-recording bar, and B noted that once the held press carries across
the single-frame swap it survives later redraws, so the amount of newly spoken text at risk is not bounded to a fraction
of a second.

## Members' answers

### A, first answer

#### As the user

I can't come up with a realistic situation. My microphone fails, I pick another, and I start recording again before that
choice is saved. I then hold the mouse down on Cancel, the microphone fails again at the same instant the choice is
saved, and I keep dictating with the button still down. Someone holding Cancel is about to throw the recording away, not
add to it.

#### Decision

Drop it. Leave Cancel and Send as they are.

#### Why

It needs several unlikely events in one screen update, and then speech while holding Cancel. The earlier saved audio
survives, so only words spoken during that hold are lost.

The maintainer chose to discard the matching Send case, which has the same cause. That case is slightly worse, since it
sends something unasked, and nothing here is new enough to reopen it.

The fix is small, and the saved-recording bar already works that way. If someone is changing these buttons anyway,
giving each recording its own is sensible. It isn't worth scheduling. Writing the case into the specification would only
add an exception nobody needs to read.

#### What the user would still run into

- In that exact sequence, letting go of Cancel loses the words just added, or letting go of Send sends the reopened
  recording. This is avoidable by tying the buttons to each recording. It is small, because it takes a second microphone
  failure within one screen update plus dictating while holding the button.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

My headset cuts out. I choose another microphone, try to record again and decide to cancel. I'd expect releasing Cancel
to end the recording I pressed it on. I certainly wouldn't expect Send to submit an earlier recording instead.

I struggle to picture myself continuing to dictate anything substantial while deliberately holding down Cancel, then
releasing it over that same button.

#### Decision

Leave the live recording controls alone for now. Reconsider if an ordinary microphone change turns out to reproduce this
problem.

#### Why

The original saved speech survives Cancel. Losing additional speech requires starting another recording before the
microphone preference saves, having that recording fail just as the save finishes, having no intervening redraw that
removes the buttons, and continuing to talk with Cancel held.

The held press can survive subsequent redraws, so the amount lost isn't inherently limited to a fraction of a second.
The unusual part is continuing to dictate under those circumstances.

The maintainer already considered the same handoff sending the wrong recording, which requires less unusual behavior,
and declined further work. The additional Cancel consequence doesn't persuade me to reverse that decision.

#### What the user would still run into

A held press can send the reopened recording or discard everything added since it reopened. Both are avoidable. Give
each recording attempt its own button identity and check that identity when the action fires, including a release before
redraw. A continued recording needs a new identity even when its saved audio is the same.

The combination of timing and user behavior makes this unlikely to affect ordinary use.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I have an interrupted voice recording waiting in the bar above a session, and I pick a different microphone there so it
will resume. While that microphone preference is still saving, I also start a new recording and press and hold the mouse
button down on Cancel. Somehow, in the single frame before the screen redraws, my new recording's microphone fails right
as the saved preference finishes and reopens the earlier recording in place. Then I keep holding the mouse button down
on Cancel while speaking new words into the reopened recording, and finally release over Cancel, discarding those new
words. I cannot picture myself—or any real user—holding the mouse button down on Cancel while dictating new sentences
across a one-frame microphone failure and preference-save race.

#### Decision

Drop this without changing code or the specification.

#### Why

There is no realistic user scenario here. Losing newly spoken audio requires four unlikely coincidences at
once—including deliberately holding the mouse down on Cancel while continuing to dictate new speech—and the earlier
saved recording is never lost. The maintainer already discarded this exact single-frame live-bar swap on 2026-12-28
(`trailing-delayed-cancel-new-recording.md`, #7199). Adding ~25–40 lines of capture-generation ID plumbing in
`voice/overlay.rs` and `voice/controller.rs` to guard a contrived variant of a discarded race goes directly against
Principle 8 ("leave it" for rare leftovers unless real users would plausibly hit them).

#### What the user would still run into

- A mouse press held on Cancel or Send across a zero-redraw live-recording swap would still act on the replacement
  recording. Avoidable by binding live pill buttons to a per-capture ID (~25–40 lines), but a typical user would not
  plausibly hit this sequence.

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer agreed on 2026-12-28: "Minimally serious consequences, extremely unlikely and rare, not worth it." In
triage they chose "Drop without changes (consistent with your 2026-12-28 decision on Send)". A's side note about giving
live buttons per-recording identities if someone is editing them anyway and B's note to reconsider if an ordinary
microphone change ever reproduces this did not schedule any follow-up work.
