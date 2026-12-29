# Quit warning about a stranded Clone or Replace first message after dismissing its notice and deleting the original session: should Farhelm drop this or add recovery?

- Outcome: confident
- Reserved: yes, the user has no direct route back to a warned first message before quitting, and adding recovery would
  reverse the maintainer's 2026-12-28 review decision
- Asked by: triage of trailing-quit-warns-waiting-clone-message.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When you start Clone or Replace with on a session, write an initial prompt, submit it, and switch to other work, a
refused launch shows a notice offering Open launcher and Dismiss. If you click Dismiss and later delete the original
session, Farhelm still keeps that waiting first message. When you later choose Quit (or close the window, or Restart to
update), Farhelm warns that the launcher holds 1 first message and tells you to cancel and either use Open launcher on
the notice or reopen Clone or Replace with on the original session. Because both the notice and the original session are
gone, canceling leaves no direct way in Farhelm to retrieve that text (unless another failed launch later shows the
failure notice again and lets you reopen the launcher's queued messages).

The choices were:

- drop without changing code or Farhelm's written rules, matching the maintainer's 2026-12-28 review, and revisit only
  if real users report hitting it;
- add a recovery button in New session for stranded Clone/Replace first messages and update the Quit wording;
- document the limitation in Farhelm's written rules.

## As the user

I try to clone or replace a session with a careful first message, switch away, and get a failure notice. I dismiss the
notice, later delete the original session, and move on. When I eventually quit Farhelm, it warns that it still holds my
first message and tells me to cancel and reopen a notice or session that no longer exists. That would be annoying if I
had changed my mind and wanted the prompt back, though dismissing the failure and deleting the original usually means I
have already rewritten or abandoned it.

## Decision

Drop this without changing code or Farhelm's written rules, and revisit only if real users report getting stranded this
way.

What the user would still run into:

- After dismissing a failed Clone or Replace notice and deleting the original session, the Quit warning still reports
  the retained first message and gives directions the user cannot follow, leaving no direct way to recover the text
  before confirming Quit (unless another similar refusal brings a notice back). This is avoidable by adding a recovery
  button in New session and updating the Quit wording (or by restoring the failure notice when Quit is canceled), and
  small because reaching it requires dismissing the notice that offers the message back and deleting the original
  session before deciding at Quit that the text is still wanted.

Adding a recovery control in New session and rewriting the Quit warning was turned down because the maintainer already
reviewed and rejected that exact change on 2026-12-28 pending real user feedback, and no new facts have appeared since.
Documenting the gap in Farhelm's rules was turned down because a written note does not help anyone who runs into it.

## Why

Reaching this state requires writing a first message on Clone or Replace, switching away, having the launch refused,
explicitly dismissing the failure notice instead of clicking Open launcher, deleting the original session, and only at
Quit deciding the text is still needed. The Quit warning still prevents an unnoticed exit.

This is the exact scenario the maintainer reviewed on 2026-12-28
(`2026-12-28-launcher-draft-exit-warning-review-batch.md`, Q1), writing: "Not worth it. Until we get real feedback from
real users that this happens and is annoying, it's just not worth it." Building a recovery section in New session and
updating `desktop/quit.rs` and `launcher/entry.rs` costs ~100–180 lines plus another recovery surface to maintain, with
no user report or new evidence to reopen that call.

## Where the members differed

All three chose Option A (drop) in the first round, so there was no debate. B noted that if real users ever hit this,
restoring the existing Open launcher notice when the user cancels the Quit warning would be a smaller fix than adding a
permanent recovery section in New session. The best argument against dropping is that typed work can still be lost,
deleting the original session after a failed replacement is a natural step, and the Quit warning gives unusable
directions when it happens.

## Members' answers

### A, first answer

#### As the user

I clone a session with a careful first message, and the launch is refused. I dismiss the notice, delete the original and
move on. When I quit, Farhelm says it still holds my message and tells me to use a session that no longer exists. I'd be
annoyed. But I dismissed the failure and deleted the original, so usually I've already rewritten the message or given up
on it.

#### Decision

Drop it, as the maintainer decided for this same case. Revisit it if a real user reports it.

#### Why

On my own reading I'd like a Copy button in New session, and the council proposed exactly that. The maintainer reviewed
it and wrote: "Until we get real feedback from real users that this happens and is annoying, it's just not worth it."
The brief brings no user report and no new fact, so asking again adds nothing.

The cost is also real: 100 to 180 lines and another place to recover text, for something that takes a refusal, a
dismissal and a deletion. Documenting it as a limitation wouldn't help anyone who runs into it.

#### What the user would still run into

- After those steps, the quit warning gives directions I can't follow, and the message is lost when I quit. This is
  avoidable by offering Copy first message in New session and pointing the warning there. It is small, because I must
  first dismiss the notice that offers the message back and then delete the only other way to it.

#### Doubts

The loss is typed work, and deleting the original after a failed replacement is a natural step. If a report comes in,
the Copy button is the right fix.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I try to replace a session, get a failure notice while working elsewhere and dismiss it. Later I delete the old session.
At Quit, Farhelm tells me it still has my first message. I cancel because I want to copy it, then discover that neither
suggested route exists anymore.

That would be frustrating, particularly if I'd spent time writing the prompt. I'd expect Cancel to leave me with a way
to get it back.

#### Decision

Drop this finding for now. Keep the exit warning and revisit recovery if users report getting stranded this way.

#### Why

The problem is real. A definite refusal can leave a waiting form without a separate copy accessible from New session.
Dismissing its notice preserves the form, and deleting the original removes the normal way back.

The maintainer considered this exact sequence and declined the proposed recovery feature pending real feedback. I found
no additional route that makes it substantially more common or more damaging than the case already considered.

It takes a refusal after moving on, dismissal of the notice, deletion of the source before reopening the form, and a
subsequent desire to recover that prompt. The warning still prevents an unnoticed exit.

#### What the user would still run into

The warning can give unusable directions. Confirming Quit then loses the entire message. That could be substantial,
although the circumstances above make it unlikely in ordinary use.

A smaller remedy worth considering if it comes up would be to restore the existing Open launcher notice when the user
cancels an exit warning about a waiting form. That would also avoid adding a permanent recovery area to New session.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I click Clone or Replace with… on a session, write an initial prompt, submit it, and switch away. The launch fails, so a
notice appears offering Open launcher or Dismiss. I click Dismiss, and later I delete the original session. Later still,
I try to quit Farhelm (or restart to update). Farhelm warns that the launcher holds 1 first message and tells me to
cancel and reopen the notice or repeat Clone / Replace with… on the original session—neither of which exists anymore. If
I had decided I wanted that prompt back after dismissing its notice and deleting the source session, I would be stuck
with no direct way to retrieve it.

#### Decision

Drop this without changing code or the specification, and revisit only if real users report hitting it.

#### Why

This is the exact scenario the council sent up on 2026-12-28 (`2026-12-28-launcher-draft-exit-warning-review-batch.md`,
Q1), where the maintainer explicitly disagreed with adding ~100–180 lines of recovery UI in New session: "Not worth it.
Until we get real feedback from real users that this happens and is annoying, it's just not worth it." No new facts have
appeared since that review. Reaching this state requires writing an initial prompt on Clone/Replace, switching away,
having the launch fail, deliberately dismissing the failure notice instead of clicking Open launcher, deleting the
original session, and only later deciding at Quit that you still want that text.

#### What the user would still run into

- After dismissing a failed Clone/Replace notice and deleting the original session, Quit still warns about the retained
  first message and gives instructions that cannot reach it (unless another refusal of the same kind brings the notice
  back). Avoidable by adding recovery Copy buttons in New session and updating the Quit wording (~100–180 lines), which
  is not justified unless real users report encountering it.

#### Doubts

None.

Option: A Confidence: confident Limits: small
