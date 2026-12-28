# Where should the keyboard go after you dismiss an approval card’s warning?

- Outcome: confident
- Reserved: yes, focus can cause irreversible loss of a recording or writing
- Asked by: landed-plan review of card-dialog-safe-focus-return
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

Where should the keyboard go after you dismiss an approval card’s warning?

## As the user

On Mac, leave focus on Discard for a kept recording, click Tunnel and open on a card, then dismiss the warning. Enter
can now erase the recording. The same detour can leave Cancel selected in a credential editor.

## Decision

**Change — skip recording Discard (confident).** Today closing a dialog opened from a card can put you one Enter away
from deleting a kept recording. Return to a safe control or the session instead. You’ll need to move back deliberately
to discard.

**Change — protect writing in editors too (confident).** Closing a card’s dialog can return to Cancel where Enter
immediately erases writing. Return to a harmless field or neutral spot. Moving back to Cancel costs another step but
avoids accidental loss. Keep existing protection in confirmations and menus.

## Why

You should get the same protection whether you leave a card directly or via its warning. Reuse the safe destinations the
forms already provide.

## Where the members differed

All agreed from the start. B included editors in the recording fix. The extra navigation is the cost of keeping Enter
safe.

## Members' answers

### Q4: A, first answer

#### As the user

I have a kept recording and I've tabbed to Discard, still deciding. An agent's link request appears. I click Tunnel and
open, read the warning and cancel it. The keyboard is back on Discard, and an Enter meant for something else permanently
deletes several minutes of dictation. I'd much rather press Tab again.

#### Decision

After any dialog opened from an approval card closes, the keyboard shouldn't return to a button that immediately throws
away something I made. For a recording it goes to the session's terminal or chat instead. If I was on a harmless
control, it returns there as it does today.

#### Why

Leaving the card itself with Escape already skips this same Discard button, and a test covers it. Going through the
warning doesn't, a difference no user could guess. The maintainer agreed on 2026-12-28 to skip such controls on direct
returns, and this is the same risk by another route.

It should be rare. The tunnel warning is Mac-only and stops appearing once tunnels are allowed, and the user must
already be on Discard. Add host opened from a card can lead to the same place. But the recording can't be recovered, and
the fix is cheap.

Discard is already marked as destructive, and the code that finds a safe place exists. The change is one extra condition
when the dialog closes, plus a few tests. Keyboard users should still return to a card that's still showing. Do it now
as one small fix, together with Q5.

#### What the user would still run into

- If I really meant to discard, I have to go back to the button. That's necessary, because Farhelm can't tell a
  deliberate Enter from a stray one.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I've kept a recording because the microphone disconnected. I reach Discard with the keyboard, then click an agent's
tunnel request to see what it wants. I dismiss the warning and press Enter. My recording disappears permanently. I
wouldn't expect dealing with an unrelated request to leave me one keystroke from losing it.

#### Decision

Fix this now. Whenever a dialog opened from an approval card closes, skip controls that immediately discard work,
including on the ordinary session page and in editors.

#### Why

The recording deserves the same protection whether I visit the card with the keyboard or click its warning. The
maintainer already agreed to that principle for direct returns from approvals.

The recording bar and notice already identify Discard as destructive. The shared focus code already knows how to skip it
and preserve a harmless prior control such as Continue. The exception currently depends on whether the exposed surface
contains a confirmation or menu.

Extend the shared rule while preserving safe prior focus, surviving card controls and newer user input. Add a recording
test using the actual warning, dismissal and expiry, including a fresh Enter after redraw. This is a small, focused
change to the return policy and its tests.

#### What the user would still run into

Someone intending to discard the recording may have to navigate back to Discard. Restoring that shortcut would restore
the accidental deletion risk. A neutral place on the recording bar could shorten the trip if needed, but this
interruption requires leaving Discard to handle a separate approval first.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I have a kept voice recording I don't want to lose, and keyboard focus happens to be on its Discard button. An agent's
link approval card is on screen; I click Tunnel and open, look at the tunnel warning, and dismiss it with Escape or
Cancel. Focus jumps straight back onto Discard—unlike leaving the card directly, which safely moves focus back to the
terminal—and a stray Enter permanently deletes my recording without asking.

#### Decision

Skip destructive and work-discarding controls on ordinary page returns whenever a dialog opened from an approval card
closes, sending focus to a safe fallback such as the terminal, even though reaching Discard again takes another Tab. Fix
this now together with Q5 in one small change.

#### Why

A kept recording is user work, and losing it silently to a stray Enter is never small. Direct card visits already
protect `voice-discard` and `voice-notice-discard-*` (`session_pane/tests.rs`), and those buttons already carry
`.discards(true)`. The only reason clicking a card's tunnel warning (or Add host) bypasses that protection is
`layers.rs`'s `requires_safe_return`, which limits `ReturnTo::Safe` to confirmations, menus, and inline prompts.

`focus.rs`'s `card_return_target` already implements safe page returns: safe prior controls (like Continue or Send) keep
focus, while destructive controls skip to an inline editor's fallback or home (the terminal). Changing `layers.rs` so
`from_card` uses `ReturnTo::Safe` whenever `!bottom.opener_on_card` (keeping keyboard-from-card returns to a surviving
card intact) fixes this and direct-agent page questions in a few lines plus focused GUI tests.

#### What the user would still run into

- If I genuinely meant to discard the recording after dismissing the card's warning, I have to Tab back to Discard or
  click it. This is necessary because Farhelm cannot tell a deliberate Enter from a stray one after returning from a
  card dialog.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

Over a Delete question this now does what I want: I land on Cancel, and I can still choose Delete.

But suppose I've pasted a new token into Settings and tabbed to Cancel when a link request appears. I click Tunnel and
open, then dismiss the warning. I'm back on Cancel, where Enter erases the token without asking. Some services show a
token only once. A long feedback message could go the same way.

#### Decision

Extend the protection to forms where a button would immediately erase what I've typed. Dismissing a card's dialog should
put me in a field or neutral spot where Enter neither sends nor erases anything.

#### Why

The landed change protects confirmations and menus only. I read the current code, and an ordinary dialog such as
Settings still returns to whatever had the keyboard before.

A later change (#7161 to #7163) solved this for leaving the card directly. Each form now marks its risky buttons and
names a safe place to land. Closing a card's dialog doesn't use that yet.

It's the same condition as Q4, applied to dialogs as well as the page, so do them as one fix. The added cost is a couple
of tests, for example the credential editor and feedback. Nothing else about the Delete case needs work.

#### What the user would still run into

- Someone who meant to cancel has to move back to Cancel. That's necessary, for the same reason as in Q4.
- The shortcuts guide still says Escape always returns to where you were. That's small, and the next docs refresh can
  correct it.

#### Doubts

I found the form case by reading the code and didn't see it happen. If Q4's fix is written to cover dialogs too, nothing
separate remains here.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I'm about to delete a session when an agent asks to open a link through a tunnel. I inspect the warning and dismiss it.
I want my original question to stay open, with no chance that the next Enter accidentally deletes the session. If I
still want Delete, I can select it again.

#### Decision

Keep the confirmation and menu behavior as landed. Beyond Q4, the only follow-up I'd make is a small clarification in
the keyboard shortcuts guide at its next refresh.

#### Why

The current behavior preserves the underlying task and restores a harmless prior control when possible. The existing
checks cover mouse and keyboard entry, expiry, cancellation, completed consent saves, disappearing controls and a card
that remains visible. They also check where a fresh Enter goes.

The guide currently says Escape returns focus where it was. A short qualification that Farhelm skips destructive choices
when returning from an approval would explain the difference. No separate implementation work or additional delay after
dismissal is warranted.

#### What the user would still run into

If Delete previously held focus, I need another deliberate selection. Enter on Cancel can dismiss the original question,
so I may have to reopen it. A neutral focus stop could avoid that dismissal, but it would add navigation and another
unfamiliar resting place to confirmations. Cancel is a predictable choice, and reopening the question loses no work.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I'm pasting a one-time token in Settings' credential editor or drafting feedback, and focus is on Cancel or Discard. An
approval card appears above the dialog. I click Tunnel and open, then dismiss the tunnel warning (or let it expire, or
finish saving consent). Because Settings and Feedback aren't confirmation dialogs or menus, focus returns straight to
Cancel or Discard—completely bypassing the edit protections Farhelm just added for leaving approval cards—and one stray
Enter wipes out my token or draft.

#### Decision

Extend the same safe-return rule from confirmations, menus, and Q4's page controls to all ordinary dialogs underneath an
approval card's dialog (such as Settings, Credentials, Feedback, Launcher, Templates, Rename, Host settings, and
Sign-in). Bundle this with Q4 in one small change, and note the shortcuts guide for the next docs refresh.

#### Why

Approval cards stay clickable over every ordinary dialog, and Tunnel and open raises its warning above all of them.
Because `layers.rs` gates `ReturnTo::Safe` on `requires_safe_return` (`question_or_menu` or `inline_questions`), every
ordinary editor dialog is left unprotected when returning from a card's warning—even though commit `a98cf36c8` already
marked their discarding exits and registered neutral `card_fallback` targets specifically for `card_return_target`.

Using `ReturnTo::Safe` in `layers.rs` whenever `bottom.from_card && (!bottom.opener_on_card || requires_safe_return)`
fixes both Q4 (ordinary page returns) and Q5 (ordinary dialogs) with the exact same one-line condition: safe prior
controls still regain focus, keyboard returns to a surviving card still work, and destructive or draft-dropping buttons
always fall back to the editor's neutral target. Cost is very low—the same small PR as Q4, updating
`R-DK175`/`R-EN4P4`/`R-60DWB` and adding regression tests for an editor dialog under a card's tunnel warning.

#### What the user would still run into

- Deliberately returning to Discard, Cancel, or Delete after dismissing a card's warning takes extra navigation
  (necessary, as Farhelm cannot tell a deliberate Enter from a stray one).
- The shortcuts docs guide won't mention the exception until the next docs refresh (avoidable by editing docs now,
  small).

#### Doubts

None.

Option: B Confidence: confident Limits: small

## Maintainer review

No reason given.
