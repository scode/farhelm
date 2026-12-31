# When is it safe to type after Replace?

- Outcome: tentative
- Reserved: yes, draft loss and changing the agreed unlock rule
- Asked by: landed-plan review of replace-readonly-prompt-box
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should cancelling Replace restore typing history? After a timeout, should another action unlock the draft?

## As the user

I confirm Replace. Twenty seconds later I’m told it may still finish. I pin the session and the warning disappears. I
can type again, but a late success deletes the old session and my new text.

## Decision

Undo after cancellation or refusal (confident). Leave as landed — no follow-up. The draft stays copyable and prompt
history survives. Earlier typing edits still can’t be undone. Avoiding this occasional loss of Undo would require
changing how the shared editor blocks edits.

Replace timeout (tentative). Change — Pin or another action can unlock a draft that a late Replace still deletes. Use
the queued finding to keep the warning and a copyable, read-only draft until the replacement is resolved or the app
resets. Revisit the previous decision allowing another operation to unlock it. A missing reply could leave editing
locked. Reset can still forget the risk.

## Why

The current draft is worth protecting even at the cost of earlier edits. A separate record of the outstanding Replace
would keep an unrelated row message from unlocking the editor. Another action can fail without cancelling Replace.

## Where the members differed

Everyone accepted losing Undo. C joined A and B on a follow-up after checking Pin. A and B would wait for proof even
after Restart. C favored successful Restart as an escape. A would also refuse overlapping replacements. B wanted
independent progress reports in case a notice goes missing.

## Members' answers

### Q3: A, first answer

#### As the user

I have a half-written message and press Replace. Then I cancel at the YOLO question, or the host refuses. My message is
back and editable, which is what I care about. If I had deleted a paragraph just before pressing Replace, I might now
press Undo and find it does nothing. That would be irritating, but it takes an unlucky sequence.

#### Decision

Leave it as landed. A cancelled or failed Replace gives back your draft, attachments and prompt history, but Undo starts
fresh.

#### Why

The lock prevents a much worse outcome, which is writing a new message that disappears with the old session. Undo
matters only when Replace doesn't go through and you also want to reverse an earlier edit.

The cause is the same as in Q1. The text library erases history when a field becomes read-only. Replace has a second
cause too: if a paste may still be arriving, Farhelm resets the text to block it, which also clears Undo. Keeping Undo
would therefore need both a library change and a new way to cancel pastes. That is delicate work in the editor people
use most, for a small gain.

A planned investigation (C) would add little, because the cause and the cost are already known.

#### What the user would still run into

- After a cancelled or failed Replace, Undo can't restore something deleted before it. Nothing fundamental requires
  this. Removing it takes the two changes above. A typical user would seldom hit it, since it needs an unwanted
  deletion, then Replace, then a cancel or failure.

#### Doubts

The maintainer's 2026-12-23 acceptance was about saves, not Replace, so I'm extending it. The review queue already holds
this issue (`replace-clears-undo.md`), and this decision should settle it.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I’ve shortened a long prompt, then decided to replace the session. When Farhelm asks about YOLO, I cancel and go back to
writing. The draft is still there, but Undo won’t bring back the paragraph I cut. I’d prefer to resume exactly where I
left off.

#### Decision

Keep the existing read-only behavior through Replace and its YOLO question. Restore editing with the surviving draft and
prompt history when replacement fails or is cancelled.

#### Why

The important protection is that I cannot write something new into a session that may disappear. I can still select and
copy what I wrote.

Losing typing history matters less often here than during ordinary editing. I must have confirmed replacing the session
despite its draft warning, then backed out at the subsequent question or encountered a failure, and still need an
earlier version of that draft. Cancelling the original confirmation doesn’t have this cost.

The shared editor clears history when locked. Preserving it safely would require a different locking mechanism,
including handling delayed paste and composition. I wouldn’t add that machinery for these cases.

#### What the user would still run into

Earlier unsent wording may be irrecoverable even though the current draft survives. Prompt history doesn’t necessarily
contain it. A shared temporary editing lock that retains Undo and Redo would remove this limitation while the editor
remains open. Keeping history across a recreated editor would require additional state.

#### Doubts

I’d revisit this together with Q1 if the shared editor acquires a straightforward way to preserve history while locked.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I have a draft in a chat session's prompt box and decide to Replace the session. After I confirm Replace, the prompt box
turns read-only so I can't accidentally type new text into a chat about to disappear, while still letting me select and
copy my draft. If Replace then fails—or if Farhelm asks to confirm YOLO mode and I click Cancel—editing unlocks
immediately with my draft, attachments, and prompt history intact. Only if I then press Undo expecting to reverse a text
edit I made before confirming Replace do I find that Undo does nothing.

#### Decision

Leave the landed behavior as it is. Keep the draft, attachments, and prompt history intact through a cancelled or failed
Replace, and accept that typing Undo and Redo history is cleared while the prompt box is read-only.

#### Why

The prompt box turns read-only only after the user has already confirmed Replace (including any unsent-draft warning),
and the entire draft and prompt history survive if Replace fails or is cancelled. Hitting this takes wanting Undo for an
edit made before confirming Replace after cancelling the YOLO question or hitting a host failure.

Preserving Undo while blocking every edit—including OS input-method commits, Edit menu actions, and Undo itself—cannot
be done cleanly in `TextInputState` alone: `gpui-base 1.1.0` unconditionally wipes its private `UndoManager` inside
`set_readonly(true)` and checks `is_editable()` directly in its `EntityInputHandler`. Keeping history would require
patching and maintaining a fork of `gpui-base` or replacing Kit's edit-blocking and undo stack. That complexity is out
of proportion to the rare inconvenience and matches the maintainer's 2026-12-23 decision accepting this Kit limit for
read-only saves (`R-QDXYX`).

#### What the user would still run into

Typing Undo and Redo history from before confirming Replace is cleared if Replace fails or the user cancels the waiting
YOLO question. Nothing fundamental requires this—patching the underlying text-input library to suspend rather than clear
undo history on read-only, or owning undo in Farhelm, would remove it. A typical user will rarely be bothered, because
the full draft and prompt history survive and the lock begins only after confirming Replace.

#### Doubts

If someone deleted a paragraph right before confirming Replace, then cancelled at the YOLO question and pressed Undo to
bring it back, that deleted text is gone. Confirming Replace first makes this rare enough that patching the text-input
library is still not justified.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I replace a chat on a slow host. After 20 seconds the prompt box says Replace may still finish and stays locked. While
waiting, I pin that session. The note disappears and the box unlocks, so I assume Replace gave up and write a long
message. Then the host catches up, and the old chat vanishes with my message. I'd be angry, because Farhelm had just
told me it was safe to type.

#### Decision

Plan one small follow-up. After a timeout, pinning, moving or renaming the session must not unlock the prompt box or
remove its note while Replace can still finish.

#### Why

The lock exists to prevent exactly this loss, and an unrelated click removes it. I confirmed the cause in the code.
After a timeout, the lock depends on the session's waiting message, and starting any new action on that session deletes
the message. The report mentions that another operation ends the lock, but not that writing can then be lost.

The follow-up should track the unfinished Replace separately from the message. It doesn't need draft recovery or
storage. The tradeoff is that Farhelm sometimes never learns the outcome, and today the next action is what frees the
box. A deliberate Stop, Restart or Delete should therefore still end the wait.

It isn't urgent enough for an immediate correction. It needs a slow host, another action on the same session, new
writing and a late success. The review queue already holds it (`pin-unlocks-replace-draft.md`), so no second entry is
needed.

#### What the user would still run into

- Until the follow-up lands, the loss above remains possible. It is avoidable but takes an unusual sequence.
- If the outcome never arrives, the box stays locked until a deliberate action or an app restart. That is necessary,
  because Farhelm can't know whether the chat will survive.
- Undo starts fresh after a cancelled or failed Replace, as in Q3. It is small.

#### Doubts

A sensible person could call this too rare to fix. I don't know how often Replace takes over 20 seconds, and I read this
path rather than running it.

Option: C Confidence: unsure Limits: small

### Q4: A, final answer

#### As the user

I replace a chat on a slow host. After 20 seconds, Farhelm says Replace may still finish and keeps the prompt box
locked. I mute the session, or I get impatient and press Restart. The note disappears and the box unlocks, so I start
writing. Then the old Replace finishes and deletes the chat, including what I wrote. Pressing Restart was deliberate,
but I never agreed to lose the new message. I'd want the box to stay locked until Farhelm knows whether the chat
survives.

#### Decision

Plan one focused follow-up. After a timeout, no other action on the session unlocks the prompt box or removes its note.
Only the result of that Replace, or an app reset, does. Until then, Farhelm refuses a second Replace of the same session
and says why. Stop, Restart, Delete and housekeeping still work, and no outcome query is needed.

#### Why

Stop and Restart don't cancel the earlier Replace. In the code, its permission to delete the old session is fixed when
you confirm it, and it normally still holds after a Restart.

Deliberate actions are also poor exits. If the host isn't answering, Restart will probably time out too. If the host
answers or its connection drops, Farhelm already reports a late failure or shows the session gone. The gap I found is a
failure notice that Farhelm couldn't save. That is too rare to justify a query, and reopening the app clears the lock.

Refusing a second Replace keeps one unfinished attempt per session, so its result is unambiguous. It also prevents most
of the duplicates described in `repeated-slow-replace-starts-two-agents.md`. This rule is simpler than deciding which
actions count as deliberate.

The cost is remembering the unfinished Replace separately from the session's latest message, using the existing checks
for late results. `pin-unlocks-replace-draft.md` can carry the work.

#### What the user would still run into

- While the host's answer is unknown, the box stays locked, though the draft can be copied. This is necessary, because
  nobody knows whether the chat will survive.
- If the failure notice can't be saved, the lock lasts until an app reset. Delivering the result separately, as Rename
  already does, would avoid that. It is small, because it needs a storage failure during a slow Replace.
- A reset forgets the unfinished Replace, so the box unlocks while deletion is still possible. Avoiding that means
  tracking Replace across reconnects. It is small, because it needs a slow Replace, a reset, new writing and a late
  success.
- Until the follow-up lands, the original loss remains possible. This decision removes it.

#### Doubts

I read these paths and ran nothing. I don't know how often Replace takes over 20 seconds, so leaving this alone is
defensible if it almost never does. The maintainer confirmed that another operation ends the lock, so they should
approve this change.

#### What changed

I no longer think Stop, Restart or a second Replace should end the lock. B argued that they don't show the earlier
Replace is over, and the code supports that. I had kept them as a way out of a stuck lock, but they help little when the
host is silent and are unsafe when it is merely slow.

I differ from B on investigating Rename's reporting method now. Late failures already arrive as notices, so I'd add that
only if lost notices turn out to matter.

C is right that a stickier lock hurts more if a notice is lost. That takes a storage failure, and an app reset clears
it.

Option: C Confidence: unsure Limits: small

### Q4: B, first answer

#### As the user

Replace times out. Farhelm tells me it might still finish and keeps my prompt read-only. I mute that session while I
work elsewhere. When I return, the warning has disappeared and I can type again. I’d take that as evidence that the
replacement is over. I could lose everything I write next.

#### Decision

Schedule a focused follow-up to keep the prompt locked across unrelated actions on the same session while a timed-out
Replace can still remove it. Keep other sessions usable.

#### Why

The later change to dismissible errors correctly keeps the lock when I dismiss the waiting line. But starting another
operation on that session, including Mute or Mark unread, clears the underlying record that holds the lock. The helm
continues Replace independently. Changing notification preferences tells us nothing about whether the old session will
survive.

The maintainer approved ending the hold on another operation. I’d revisit that explicit choice because ordinary
housekeeping can expose new writing to exactly the loss this change was meant to prevent.

The cost is tracking outstanding replacement separately from the latest row message, and deciding how repeated attempts
and missing late results settle. That deserves its own review.

#### What the user would still run into

A host that hasn’t answered can leave the draft copyable but unavailable for editing. The uncertainty is unavoidable. A
missing final report could prolong the lock unnecessarily, and resetting the app can lose its knowledge of outstanding
work. Resolving those cases reliably would require retaining and querying the replacement’s outcome across reconnects.

#### Doubts

The frequency is unclear, and a prolonged lock without a dependable way to establish the outcome could itself become
disruptive.

Option: C Confidence: unsure Limits: avoidable

### Q4: B, final answer

#### As the user

Replace times out. I try Restart instead, but that fails too. The prompt box becomes editable again. I’d reasonably
assume I can continue the conversation. If the original Replace then finishes and takes my new writing with it, Farhelm
has misled me.

I also wouldn’t want to restart the app just because Farhelm missed a notification that Replace failed.

#### Decision

Plan a focused follow-up. Neither housekeeping nor starting Stop, Restart, Delete or another Replace should lift the
original protection. Restore editing when Farhelm establishes that no outstanding Replace can remove the chat, retaining
the existing app-reset exception.

#### Why

A deliberate action expresses what I want next. It says nothing about whether the earlier request stopped. Even a
refused Restart currently clears the protection.

Keep outstanding replacements separate from the row message. Have the helm report outstanding work through its existing
updates, independently of whether a late notification was saved. That avoids a separate query or durable outcome
history. Coordinate with the existing duplicate-Replace finding so one attempt finishing cannot unlock another’s draft.

This costs more than exempting housekeeping actions, but removes the distinction users cannot reasonably infer.

#### What the user would still run into

An unanswered request can keep editing locked. The uncertainty is genuine, and the draft remains copyable. An app reset
can still forget the outstanding request. Carrying that protection across resets would require restoring knowledge of
outstanding work when reconnecting. I’d leave that separate.

#### Doubts

The additional reporting may prove disproportionate to the frequency of these timeouts.

#### What changed

A and C make a good case for an escape from a lost notification. I’d address that by reporting outstanding work
independently. Their proposed deliberate actions can themselves fail immediately, leaving precisely the same risk as
Pin. I no longer think a separate outcome query is needed.

Option: C Confidence: unsure Limits: small

### Q4: C, first answer

#### As the user

I confirm Replace on a chat session, and the prompt box immediately becomes read-only with a calm status note above it
explaining why—whether Replace is running, timed out after 20 seconds, or waiting on a YOLO confirmation. I can still
select and copy my draft, work in other sessions, or click Cancel beside the box to abort a waiting YOLO question and
resume editing right away. Dictation stops safely without losing recorded speech, attachments stay visible and locked,
and newly failed messages are still caught before a YOLO answer proceeds.

#### Decision

Do no further work. The landed changes cover running, timed-out, and YOLO-waiting Replace cleanly, and the remaining
quirks are too minor for a follow-up.

#### Why

Both PRs (`#7253`, `#7258`), the landing fix keeping Enter working on an already-open agent question, and the later
change keeping a dismissed timeout line locked (`#7375`) deliver the maintainer's decision without adding draft-revision
machinery.

The remaining quirks are minor and not worth complicating shared code: typing Undo clearing is the accepted Kit limit
from Q3; pasting plain text while an unengaged agent question sits over the read-only box minimizes that question back
to the Answer button (clipboard text and the question both survive, and one click reopens it); and pressing Escape on
the row or header YOLO question while a permanent host setting saves can leave keyboard help visible, a pre-existing
shared inline-question quirk lasting only for that brief write. Docs guides belong in dedicated docs refreshes, and the
specification already records the updated behavior.

#### What the user would still run into

- Typing Undo is cleared on cancel or failure (avoidable as in Q3, small).
- After a 20-second host timeout, the box stays read-only until Replace settles, another action replaces it, or the
  session resets (avoidable by unlocking early at the risk of silently losing new text if Replace finishes late; keeping
  the lock was confirmed, small).
- Pasting text while an unengaged agent question covers the read-only box minimizes the question to its Answer button
  (avoidable by not marking the editor busy before reading the clipboard while read-only, small—nothing is lost).
- Pressing Escape on a row or header YOLO question during a brief host save can leave keyboard help visible (avoidable
  in shared inline-question handling, small).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I replace a chat on a slow host. After 20 seconds, Farhelm says Replace may still finish and keeps the prompt box
read-only. While waiting, I pin, mute, rename, mark it unread, or open a terminal tab. The warning vanishes and the box
unlocks, so I assume Replace gave up and write a new message—only for the slow host to finish and silently wipe it.

#### Decision

Plan a focused follow-up using the existing queued finding, with no new helm query. Keep the prompt box read-only across
everyday actions (pinning, muting, marking read or unread, moving, renaming, opening a terminal tab) and failed
lifecycle actions; unlock only on a late result, reset, retried Replace settling, or successful Restart.

#### Why

All those everyday actions—including opening a terminal tab (`Work::TabOpen`)—share `OpKey::session(key)` and clear
`Operations::failures`, unlocking the box while the helm still runs Replace independently. Tracking timed-out Replace
separately from the row-message slot fixes the cause (`pin-unlocks-replace-draft.md`).

A `late_rename`-style channel extension or query isn't justified: the helm already reports late success via row removal
and late failure via `retain_late_report`, failing to notify only if its database cannot save the notice. Starting or
failing Stop, Delete, or Restart proves nothing and shouldn't unlock editing (successful Stop or Delete already closes
or removes the chat). Letting a retried Replace take over and a successful Restart clear the wait provides a clean exit
without protocol complexity.

#### What the user would still run into

- Staying read-only while the host hasn't answered is necessary. If a late failure notice is lost, editing resumes via
  Restart, retrying Replace, or resetting (avoidable only with cross-reconnect tracking, small).
- An earlier Replace could still finish late after Restart or a second Replace (avoidable by refusing overlapping
  Replaces on the helm, tracked separately in `repeated-slow-replace-starts-two-agents.md`; small).
- Q3 Undo, paste-minimized questions, and Escape keyboard help remain (small).

#### Doubts

The maintainer approved superseding on another operation during planning, and >20-second Replaces may be rare enough
that leaving it alone is reasonable.

#### What changed

Same verdict (`C`, `unsure`, `small`), with a tighter scope bridging A and B. I added opening a terminal tab to the
kept-locked list (from A), agreed with B that starting or failing Stop or Delete must not unlock the box, kept retried
Replace and successful Restart as exits, and ruled out adding a `late_rename`-style helm query.

Option: C Confidence: unsure Limits: small
