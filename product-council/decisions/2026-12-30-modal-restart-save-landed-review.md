# Should Undo survive saving Restart setup?

- Outcome: confident
- Reserved: yes, earlier edits become unrecoverable
- Asked by: landed-plan review of modal-restart-save
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-30

## The question

When a launch asks about setting up Restart, should the launcher retain typing history during the save? Does anything
else need changing?

## As the user

I edit a launch command and choose Set up and launch. If saving fails I can still copy the command, but I can’t undo my
last edit.

## Decision

Typing history (confident). Leave as landed — no follow-up. Saving Restart setup still clears typing Undo and Redo, even
on failure. The draft and selection survive. Losing earlier edits is avoidable but uncommon.

Other setup behavior (confident). Leave as landed — no follow-up. Saving still blocks editing. Minor focus and
announcement issues during that short wait don’t justify separate work.

## Why

The current text matters more than earlier edits during an occasional setup. Preserving history needs another way to
freeze fields safely even during composition or a delayed paste.

## Where the members differed

All three preferred the current lock. The best case for changing it is recovering text erased just before a failed save.

## Members' answers

### Q1: A, first answer

#### As the user

I've typed a prompt in the launcher, and Farhelm asks about setting up Restart. I press Don't ask again, the question
goes away, and I keep writing. My text, cursor and selection are still there. I'd notice only if I then pressed Undo to
reverse an edit made before that answer, and nothing happened. It would annoy me briefly. The question comes up about
once per agent, not every launch.

#### Decision

Leave it as landed. Everything you wrote survives the save, but Undo reaches back only to the moment the save began.

#### Why

Losing the text would matter, and it isn't lost. After Set up and launch, the form normally goes away, so the limit
shows only after Don't ask again, a failed save or a launch that couldn't continue.

The maintainer accepted this limit for fields being saved on 2026-12-23, "rather than overriding GPUI Kit to keep it".
This is the same limit reached through a different save, though here it affects fields that aren't being saved
themselves.

The text library erases history whenever a field becomes read-only. I found no option to prevent that. Farhelm uses this
library unmodified, so B means maintaining a patched copy or building a second lock around typing, paste and input
methods. A mistake there could change a draft you had already confirmed.

#### What the user would still run into

- Undo and Redo can't reach edits made before the save, in any launcher field. Nothing fundamental requires this.
  Removing it takes a library option that keeps history while locked. A typical user would rarely need Undo across this
  one-time answer.

#### Doubts

If the library adds such an option, Farhelm should use it everywhere. The review queue already holds this issue
(`trailing-saving-restart-preference-clears-text.md`), so this decision should settle that entry too.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I’ve edited my first message, then chosen Don’t ask again on the conversation tracking question. I change my mind about
a paragraph I deleted and press Undo. Nothing happens. I’d expect changing a preference to leave my writing alone,
including what I can undo.

#### Decision

Keep the current behavior. Preserve the draft, selection and Copy during saving, and pause the separate permission Undo
countdown.

#### Why

The surprise is real, particularly because Don’t ask again leaves me in the same form. But the question appears only for
Grok and Antigravity’s terminal integration, and either successful preference save normally prevents it appearing again.
I’d also need an earlier edit I wanted back after answering.

The shared editor deliberately clears both histories when made read-only. The maintainer previously accepted that
limitation for saves. Preserving history here would require another way to prevent edits, including text committed by an
input method before the screen redraws. That’s considerable complexity for an occasional benefit.

#### What the user would still run into

Undo and Redo cannot recover earlier edits in any launcher field, including hidden ones, after either save starts. That
includes a refused save. Recovering a deleted passage may mean rewriting it. Nothing fundamental requires this, but
removing it would require shared editor support for a temporary lock that retains history.

#### Doubts

I’d reconsider if the editor gains that capability without Farhelm having to implement its own editing restrictions.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I'm setting up a new session in the launcher and editing a prompt or other fields when Farhelm asks about Restart setup.
I choose "Don't ask again" (so my draft stays open), or I choose "Set up and launch" and the save fails, leaving the
question open with an error. All of my text, selection, and Copy still work, and I can keep editing—but if I immediately
press Undo expecting to reverse an edit I made before answering the question, nothing happens.

#### Decision

Leave the landed behavior as it is. Keep the draft text, selection, and Copy intact during Restart setup saves, and
accept that typing Undo and Redo history is cleared when the fields turn read-only.

#### Why

Most users will never notice this: "Set up and launch" closes the launcher on success, "Don't ask again" is a one-time
preference per agent, and save failures are rare. Even when the draft stays open, nothing on screen is lost—only prior
Undo steps from before the user answered the question.

Preserving Undo while still blocking every edit—including OS input-method composition, which bypasses outer key
handlers—is not a small change in `TextInputState`. In `gpui-base 1.1.0`, `set_readonly(true)` unconditionally clears
its private `UndoManager` with no option to retain it, and its OS `EntityInputHandler` rejects commits by checking
`is_editable()`. Keeping Undo would require patching and maintaining a fork of `gpui-base` or rebuilding edit blocking
and undo outside Kit. The maintainer already accepted this exact Kit limitation for read-only saves across Farhelm
(`R-QDXYX`, 2026-12-23), and keeping one consistent behavior avoids fragile editor overrides.

#### What the user would still run into

Typing Undo and Redo history from before the save is cleared after "Don't ask again" or a failed save, including on
hidden fields. Nothing fundamental requires this—patching the underlying text-input library to suspend rather than clear
undo history when read-only, or owning undo in Farhelm, would remove it. A typical user will rarely hit or mind this,
since the draft itself stays intact and the trigger is a one-time dismissal or a failed save followed by pre-save Undo.

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

Agreed without giving a reason.

### Q2: A, first answer

#### As the user

I answer the Restart setup question. The form holds still for a moment, then launches, returns to my draft, or tells me
why the save failed. That is what I'd expect, and I can't think of an ordinary next step that goes wrong.

#### Decision

No other work. The launcher does what was asked.

#### Why

The maintainer asked for a completely modal save, and this delivers it. The permission Undo countdown pauses and resumes
with its remaining time.

I looked at the known leftovers, and none justifies a follow-up:

- Building an image still works during the save. It changes no draft and starts no session.
- A half-typed model name can lose its highlighted match if the question is answered through a screen reader's press
  action. The report says mouse and keyboard can't reach this state, and dedicated screen-reader work is deferred.
- A permission warning can linger if the pointer was resting on it when the launch began and the launch was then
  refused. That needs several coincidences, and the review traced the cause to before this change.
- One test could miss a premature answer after a template finishes. That is a test gap, not a known fault.

#### What the user would still run into

- Typing Undo stops at the save, as covered in Q1. It is avoidable but small.
- On a Mac, the keyboard may move from a dropdown to a nearby control during the save. Avoiding this means changing
  shared controls used by other dialogs. It is brief and visible, so few people would be bothered.
- The lingering permission warning is avoidable by clearing its remembered hover state. It is too unlikely to bother a
  typical user.

#### Doubts

The Mac focus behavior was assessed by reading code, not by running it.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I choose Set up and launch and expect one session to start with the choices I just made. If the setting can’t be saved,
I want to see why and decide whether to retry or launch without it. I don’t want the permission warning to expire while
I’m waiting.

#### Decision

No further work beyond the decision in Q1. Keep both preference saves modal and retain the existing checks before
launching.

#### Why

The current behavior matches the maintainer’s request. Saving holds the form immediately, including keyboard shortcuts.
A failure appears on the question before another attempt can replace it. A successful save continues the launch only
when the destination and permissions still match what was shown.

An earlier template operation has to finish first. That is easier to understand than deciding which of two overlapping
choices wins. Building a missing image can still start independently, but it neither edits the draft nor launches a
session.

#### What the user would still run into

Some agent choices and tabs look available while briefly ignoring input. On a Mac, focus can move away from a dropdown
during saving. Removing those discrepancies would require controls that show the temporary restriction while retaining
focus.

An unusual combination of screen-reader activation and a partly entered model name can lose the suggestion highlight
while retaining the typed text. Preserving or explicitly resolving that highlight would address it. Neither issue
warrants further work now.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

In the launcher, I choose "Set up and launch" or "Don't ask again" on the Restart setup question. While the preference
saves, the launcher stays still: I can't edit the draft, switch agents, apply templates, close the dialog, or start
another launch, and any permission-warning Undo countdown pauses with its remaining time. On success, "Set up and
launch" launches once and "Don't ask again" returns me to my draft. On failure, I see the error on the question and can
Cancel or retry.

#### Decision

Do no further work. The landed change makes Restart setup saves modal as requested, and the remaining rough edges are
too minor to justify more changes.

#### Why

The landed change (`#7176`) removes the concurrent-edit races cleanly and matches the maintainer's guidance to make this
save modal rather than tracking a vanished question. Later work (`#7391`, `#7397`) also kept its wording and refusal
behavior aligned.

The remaining caveats do not justify follow-ups: typing Undo clearing is the accepted Kit behavior covered in Q1; agent
chips and tabs keep their usual appearance while ignoring clicks during the brief save so focus returns reliably when
the question closes; on macOS, a focused dropdown becoming disabled during a mouse-clicked save can move focus to a
nearby launcher control, which would require changing shared dropdowns across every dialog for a rare, benign shift; and
a sandbox recipe's Build button staying clickable changes no draft and starts no session. The half-typed model highlight
edge case is reachable only via a screen-reader press action, which we defer rather than scheduling dedicated
screen-reader work.

#### What the user would still run into

- Typing Undo is cleared across the save (avoidable as in Q1, small).
- Agent chips and tabs don't dim during the brief save, and a sandbox recipe's Build button stays clickable (avoidable
  with extra busy states, small—chips ignore clicks and Build touches no draft).
- On macOS, a mouse-clicked save while a dropdown holds focus can move focus to a nearby control (avoidable by changing
  shared dropdown focus handling, small).
- A screen-reader press action with a highlighted model match can drop the highlight (avoidable, small—unreachable by
  mouse or keyboard).

#### Doubts

None.

Option: A Confidence: confident Limits: small
