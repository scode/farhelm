# Linux screen-reader focus request to a background session row that vanishes mid-redraw: should Farhelm still ignore the next Enter on an open confirmation?

- Outcome: tentative
- Reserved: yes, a racing Enter can confirm permanent deletion of trashed checkouts without the one-key guard
- Asked by: triage of trailing-queued-focus-request-whose-target.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

With a screen reader active on Linux (Wayland), if you open a destructive confirmation whose default focus is the
confirming button—such as Trash → Delete all, which permanently deletes trashed checkouts—Farhelm blocks screen-reader
focus requests aimed at controls behind the dialog and ignores the next key until the screen finishes updating, so an
immediate Enter meant for a background row cannot confirm the dialog. However, if the background session row disappears
from the list at the exact moment Farhelm is redrawing, the queued focus request names a control that no longer exists,
and Farhelm drops it before arming that one-key guard. An Enter pressed in that same fraction of a second reaches Delete
all instead of being ignored.

The choices were:

- keep the one-key safety guard active even when the requested screen-reader target disappeared mid-redraw;
- drop without changing code or Farhelm's written rules, deferring it to a future accessibility pass;
- document in Farhelm's written rules that a screen-reader focus request whose target just disappeared does not block
  the next key.

## As the user

I use a screen reader on Linux, open Trash, and choose Delete all. With the confirmation open, I ask my screen reader to
move to a session row behind it. That exact session disappears from the list while Farhelm is mid-redraw, and I press
Enter before the next screen update finishes—permanently deleting my trashed checkouts. That would be alarming if I had
not decided to confirm, though hitting a mid-redraw disappearance and pressing Enter inside a single screen update takes
an extraordinarily narrow coincidence.

## Decision

Recommendation: drop this without changing code or Farhelm's written rules, deferring it to a future accessibility pass.

What the user would still run into:

- On Linux with a screen reader active, if a background row targeted by a focus request vanishes mid-redraw while a
  default-confirm dialog such as Trash → Delete all is open, an Enter pressed before the next screen update is not
  ignored and confirms the deletion. This is avoidable by keeping the one-key guard active for vanished screen-reader
  targets too, and small because it requires a Linux screen reader, a default-confirm dialog, a mid-redraw target
  disappearance, and an Enter inside the fraction of a second before the next screen update—after which Enter confirms
  anyway.

Applying the guard to vanished targets was turned down because it schedules dedicated work strictly for Linux screen
readers to cover a split-second timing sliver, on checkouts already in the Trash where the user opened Delete all.
Documenting the gap in Farhelm's rules was turned down as unnecessary noise for a split-second edge case.

## Why

The existing guard (`retained_focus` in `focus.rs`, cleared by `settle_home` on the next frame) only blocks Enter until
the very next screen update finishes—a tiny fraction of a second. A screen-reader user who listens for feedback or
pauses normally before pressing Enter would already confirm the open dialog with or without this change, even when the
background row did not vanish. Single-checkout Delete also starts focused on Cancel, so only dialogs like Trash → Delete
all (`R-YNKQ8`), which the user just opened for already-trashed checkouts, default to confirming.

Closing that sub-frame sliver requires passing `Option<&FocusHandle>` into `a11y_focus_filter` in `focus.rs` and
patching vendored `vendor/gpui/src/window.rs` (plus its patch file under `vendor/patches/`) and adding a test (~15–25
lines), strictly for `handle_a11y_action`, which ordinary keyboard users never invoke. Under Principle 16 (defer
dedicated screen-reader work until a focused pass once Farhelm has a non-trivial user base) and Principle 8, this is not
worth a dedicated change now.

## Where the members differed

In Round 1, A and C chose Option B (drop) while B chose Option A (keep the guard active for vanished targets). Nobody
moved in Round 2, leaving a 2-to-1 tentative recommendation to drop.

A and C stressed that the guard lasts only a single frame—so a user pressing Enter at normal speed expecting to open the
background session would still hit Delete all even with the fix—and that patching vendored GPUI solely for a
screen-reader path conflicts with Principle 16. A noted that if accidental Enter on Delete all worries the maintainer,
starting Delete all on Cancel would protect everyone. B held Option A as the best argument against dropping: permanent
deletion is serious, opening the confirmation is not final consent, and whether the background row still exists should
not determine whether an inexpensive existing safety guard (~15–25 lines) applies.

## Members' answers

### A, first answer

#### As the user

I struggle to picture this. I use a screen reader, open the Trash, and choose Delete all. With the question open, I ask
my screen reader to go to a session behind it. That session disappears at that very moment, and I press Enter within the
same instant. My trashed checkouts are deleted, which is what I had just opened the question to do.

#### Decision

Drop it. The existing protection for screen-reader focus requests stays as it is.

#### Why

Permanent deletion deserves a careful look even when it's rare, so I checked what the fix would buy. The protection
lasts only until the screen next updates, a small fraction of a second. If I press Enter even slightly later, it goes to
the open question with or without this change. The fix therefore covers a sliver of time inside an already unlikely
coincidence.

The harm is also limited: these checkouts were already in the Trash, and I had asked to delete them. Deleting a single
checkout starts on Cancel, so a stray Enter there is harmless.

The maintainer supported inexpensive screen-reader fixes, but also asked not to schedule dedicated work for now. This
would need a change to a modified copy of the interface toolkit plus a test. It can wait for the planned accessibility
pass.

#### What the user would still run into

- In that exact coincidence, Enter confirms the deletion. This is avoidable by ignoring the next key when the requested
  item has vanished too. It is small, because it needs a screen reader, an item vanishing at that moment and an Enter
  before the next screen update.

#### Doubts

The fix is short and the loss is permanent, so someone could reasonably include it. Nobody has tested how screen readers
time these requests.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

I open Delete all in the Trash, then ask my screen reader to go to a session behind the question. That session vanishes
at that instant, and I press Enter before the screen updates. My trashed checkouts are deleted. I'd be upset, but I
can't see this happening to me at the speed I press keys.

#### Decision

Drop it. The existing protection for screen-reader focus requests stays as it is.

#### Why

The protection ends with the next screen update. If I listen for a response, or just take a normal moment before
pressing Enter, it has already expired and Enter confirms the deletion. That is true with the proposed fix too, and even
when the session hasn't vanished.

So the fix helps only when an item vanishes at the right moment and Enter follows almost instantly. I also opened this
question myself, and it covers only checkouts already in the Trash. Deleting a single checkout starts on Cancel.

That isn't worth another change to a modified copy of the interface toolkit. It can go into the planned accessibility
pass.

#### What the user would still run into

- In that exact coincidence, Enter confirms the deletion. This is avoidable by ignoring the next key when the requested
  item has vanished too. It is small, because it needs a screen reader, a vanishing item and an almost instant Enter.

#### Doubts

The change is short and the loss is permanent, so including it would be reasonable. Nobody has tested the timing with a
real screen reader.

#### What changed

Nothing. B's best argument is that whether the session still exists shouldn't decide whether I'm protected. As a matter
of consistency that's right. But the person B describes, who presses Enter expecting to open the session, would normally
press it after the protection has expired. The fix wouldn't save them. If that situation worries the maintainer, the
question to ask is whether Delete all should start on Cancel, which would protect everyone.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

I'm reviewing a permanent deletion and try to move back to a session with my screen reader. I press Enter expecting to
open it. If the session has disappeared, I expect nothing to happen, or to be told it's gone.

I would be horrified if that Enter permanently deleted my trashed checkouts instead. I hadn't decided to confirm.

#### Decision

Keep the existing protection against an immediate Enter when a requested focus target has disappeared. Leave the
confirmation open and allow a fresh key once focus has settled.

#### Why

The consequence is permanent deletion. Whether the background session still exists shouldn't determine whether the same
attempted focus move protects me.

The Linux accessibility request is queued independently of keyboard input. A redraw rebuilds the list of focus targets.
When a requested target is missing, the request currently returns before Farhelm can apply its normal protection against
activating the button that retained focus.

Let the existing focus check handle missing targets while a dialog or other layer confines focus. That keeps the
protection in one place and preserves ordinary keyboard confirmation. It requires no new delay or change to the initial
focus of Delete all.

This is a keyboard safety issue. Deferring dedicated screen-reader announcement work is consistent with fixing it.

#### What the user would still run into

Someone who actually intended to confirm immediately after an unsuccessful focus request may have to press Enter again.
Farhelm cannot distinguish that intention from an Enter aimed at the vanished control. The existing guard expires when
focus changes hands or the next frame settles.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### B, final answer

#### As the user

I'm considering permanently deleting my trashed checkouts. Before confirming, I try to return to a session using my
screen reader and press Enter. If that session disappears, I expect the attempted navigation to fail.

I'd be alarmed to discover that Enter instead deleted the checkouts. Opening the question was still a step before
committing to their deletion.

#### Decision

Apply the existing protection against an immediate Enter when the requested focus target has disappeared. Keep the
confirmation open and allow a fresh key once focus settles.

#### Why

The existing protection already addresses uncertainty about which control a key was intended for. A vanished target
creates precisely that uncertainty. Whether Farhelm can still find the requested control shouldn't determine whether it
protects the destructive answer.

The fix requires a small change to the vendored toolkit and the existing focus check. It introduces no new timer,
persistent state or confirmation step. It also protects other confirmations through the same mechanism.

Deferring dedicated screen-reader work makes sense. Preventing a keyboard action from permanently deleting work falls
within the separate safety concern the maintainer retained.

#### What the user would still run into

A user intending to confirm immediately after a failed focus request may need to press Enter again. Farhelm cannot
distinguish that intention from a key aimed at the vanished control.

Once focus settles, Enter again operates the visibly focused answer. Extending protection indefinitely would interfere
with ordinary keyboard confirmation.

#### Doubts

The timing is unusually narrow, and the frequency of such requests in actual screen-reader use is unknown.

#### What changed

I kept my recommendation. A and C make a strong case that the affected interval is tiny. But the existing guard already
defines that interval as worth protecting, and completing it is inexpensive. I also disagree that opening Delete all
establishes final consent to permanent deletion.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

I am using a screen reader on Linux Wayland. I open a destructive confirmation whose default focus is the confirming
button, such as Trash → Delete all. While that dialog is open, my screen reader asks to move focus to a session row
behind the dialog, and at the exact moment Farhelm is redrawing, that background session row disappears from the
list—and I immediately press Enter before the next frame settles, activating Delete all instead of having Enter ignored.
This requires a Linux screen reader, an open destructive dialog, a background row disappearing mid-redraw at the exact
instant of a focus request, and an immediate Enter within that same frame.

#### Decision

Drop this without changing code or the specification.

#### Why

Principle 16 explicitly directs us not to schedule dedicated screen-reader-only follow-ups until Farhelm has a
non-trivial user base, when screen-reader support will be improved in one focused pass. Unlike recurring
keyboard-navigation or visible-focus bugs, this affects only Linux screen-reader users and even then requires a narrow
four-way sub-frame timing race (open destructive dialog + background focus request + that exact row vanishing mid-redraw
before AccessKit publishes the new tree + immediate Enter before the next frame). Even though passing
`Option<&FocusHandle>` into `a11y_focus_filter` in `vendor/gpui/src/window.rs` and `focus.rs` is only ~15–25 lines plus
a vendored patch update and test, scheduling a dedicated change for a screen-reader-only sub-frame leftover conflicts
with Principles 8 and 16.

#### What the user would still run into

- A Linux screen-reader focus request whose background target disappears mid-redraw will not arm the one-key guard
  against an immediate racing Enter on an open confirmation dialog. Avoidable by passing unresolved accessibility focus
  targets to the focus filter while a modal layer is open (~15–25 lines plus vendored GPUI patch), but a typical
  user—and even a screen-reader user—would not plausibly hit this sub-frame race.

#### Doubts

Because the consequence is permanent deletion (Trash → Delete all) and the patch is tiny (~15–25 lines completing an
existing guard), a sensible reviewer could weigh Principle 9 over Principle 16 and pick Option A.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

I use a screen reader on Linux Wayland, open Trash, and choose Delete all. While that confirmation dialog is open, my
screen reader asks to move focus to a session row behind the dialog. At that exact millisecond—while Farhelm is
mid-redraw—that background session row disappears from the list, and I press Enter within the same single frame before
the screen settles, confirming Delete all instead of having Enter ignored. This requires a Linux screen reader, an open
destructive confirmation that defaults to confirming, a background row vanishing mid-redraw during the focus request,
and an Enter arriving inside that one-frame sliver.

#### Decision

Drop this without changing code or the specification.

#### Why

Member A's observation sharpens why this isn't worth a dedicated change: `retained_focus` in `focus.rs` only blocks
Enter until the very next frame settles, so any Enter pressed even a moment later already activates the open
confirmation with or without this fix. Closing this tiny sub-frame sliver requires scheduling a dedicated PR, patching
vendored `vendor/gpui/src/window.rs` (and maintaining its patch under `vendor/patches/`), and adding a test—for a code
path (`handle_a11y_action`) that only screen readers invoke. Under Principle 16 (defer dedicated screen-reader work
until a focused pass once Farhelm has a non-trivial user base) and Principle 8 (five stacked coincidences inside one
frame), dropping it now is the right call.

#### What the user would still run into

- A Linux screen-reader focus request whose background target disappears mid-redraw will not arm the one-frame guard
  against an immediate racing Enter on an open confirmation dialog. Avoidable by passing `Option<&FocusHandle>` to
  `a11y_focus_filter` (~15–25 lines plus vendored GPUI patch), but a typical user—and even a screen-reader user—would
  not plausibly hit this sub-frame race.

#### Doubts

Because the patch is tiny (~15–25 lines completing an existing guard) and involves permanent deletion of trashed
checkouts, a sensible reviewer could pick Option A.

#### What changed

Held Option B. Member B's strongest argument is that permanent deletion is serious and that this is a keyboard-safety
fix rather than a screen-reader announcement tweak. That did not change my mind for two reasons: first, ordinary
keyboard users can never reach `handle_a11y_action`—it is strictly a Linux screen-reader path, so scheduling a dedicated
PR and vendored GPUI patch conflicts with Principle 16; second, as the chair verified, `retained_focus` clears on the
very next frame, so the fix only covers a sub-frame (~16 ms) window inside an already four-way coincidence, on checkouts
the user already trashed and asked to delete.

Option: B Confidence: confident Limits: small

## Maintainer review

The maintainer agreed on 2026-12-28: "Yeah, until we declare screen readers and accessibility actually an important part
of the product, this is just completely wasted effort to deal with." In triage they chose "Drop without changes (defer
to future accessibility pass)". Member A's side remark that starting Trash → Delete all focused on Cancel would protect
all keyboard users was not taken up.
