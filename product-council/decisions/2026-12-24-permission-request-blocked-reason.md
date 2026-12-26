# What is left to do after explaining why a permission request can't be answered?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of permission-request-blocked-reason
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-26)

## The question

Permission requests in Antigravity (Farhelm) sessions now dim their answer buttons during their 0.4-second safety pause
and whenever another window, menu, or dialog holds focus, and show "Answer the approval above first" while a Farhelm
approval dialog is open. Three questions came out of reviewing what landed:

1. **Question forms still look ready when they are not.** Open Antigravity question forms have the same 0.4-second
   safety pause and are also blocked under an approval dialog, yet their Submit, Decline, and Cancel question buttons
   still look bright and silently ignore clicks. Leave them alone, plan a small follow-up, or fix now?
2. **Whether the 0.4-second dimmed pause feels sluggish.** Nobody has felt the dim-to-ready transition in a running app.
   Leave it alone until real use shows whether it feels sluggish, or soften the dimming now?
3. **Anything else in the report.** Does anything else in this plan's report or landing notes need action?

## As the user

1. I finish answering an agent's question form and click Submit while an approval dialog is open at the top of Farhelm,
   or right after moving to the review screen. The button looks bright and ready, yet clicking it does nothing and
   nothing explains why.
2. A permission request appears dimmed for 0.4 seconds before brightening. The pause is the same length as before, and
   seeing when my click or key will count feels more honest than pressing a bright button that ignores me.
3. The permission bar tells the truth in normal situations; the older bug where a host-refused permission answer leaves
   buttons stuck dimmed until switching sessions is annoying, though it predates this change.

## Decision

1. **Question forms looking ready when blocked (confident): plan a small follow-up** so open question forms dim Submit,
   Decline, and Cancel question whenever they cannot act, brighten automatically once the 0.4-second pause ends, and
   explain "Answer the approval above first" while an approval dialog is waiting—while keeping option picking, step
   navigation, and Minimize responsive. A small plan was chosen over an immediate patch because question forms must keep
   working navigation hints and validation messages clear of the new explanation without shifting layout. An unrelated
   session's approval dialog still blocks submission until answered (avoidable, already settled for permission requests,
   small).
2. **0.4-second dimmed pause feel (confident): leave it as-is** and revisit only if daily use feels sluggish. Softening
   the dimming before anyone has lived with it risks making unavailable buttons look ready again, and Farhelm's own
   approval dialogs already dim for 0.7 seconds. Some safety pause is necessary so stray keys cannot approve a command.
3. **Anything else (confident): do nothing else for this plan.** Keep the pre-existing bug where a host-refused answer
   locks the permission bar dimmed in its existing high-priority backlog entry rather than duplicating it here. When
   disconnected—or right after clicking an answer while waiting for the host's reply—under an open approval dialog,
   naming only the approval dialog (avoidable, small) and leaving an individual button looking ready when it is scrolled
   partly out of view or when a buggy agent gave two choices the same internal name (avoidable, small) remain
   acceptable.

## Why

- On Q1, `question_dock.rs` already computes `dock_ready` for `Submit`, `Decline`, and `Cancel question`, yet
  `act_button_with` only dims them while sending or disconnected and never schedules the `ticker::after(ASK_GUARD, ...)`
  wake-up redraw.
- On Q2, the pause duration did not change and nothing shifts layout when the buttons brighten; real daily use will show
  better than guesswork whether repeated dimming feels distracting.
- On Q3, `review_feedback_queue/refused-permission-answer-locks-ask-bar.md` already holds the full high-priority
  diagnosis for the pre-existing refused-answer lockup, which this change neither caused nor worsened.

## Where the members differed

- **Q1 and Q2:** All three members agreed from the start to plan a small follow-up for question forms and to leave the
  0.4-second dimming alone until real use shows whether it feels sluggish.
- **Q3:** Member B initially chose Option B to follow up on the pre-existing refused-answer lockup; in round 2 B joined
  A and C on Option A so the bug stays tracked in its single existing high-priority review-queue entry without
  duplicating ownership.

## Members' answers

### Q1: A, first answer

#### As the user

The agent asks me a question. I pick an option, and as I go to press Submit an approval dialog about another session
opens at the top. Submit still looks bright, so I click it. Nothing happens. I press Enter, and again nothing. I'd think
the form was broken. Permission requests now explain themselves in this situation, so the form's silence would look like
a bug.

The 0.4-second pause matters less here. I normally need longer than that to read a question.

#### Decision

Question forms should follow the same rule as permission requests. While an answer can't be sent, Submit, Decline and
"Cancel question" are dimmed. Under an approval dialog, the form also says "Answer the approval above first". Choosing
options, typing, moving between questions and minimizing keep working.

#### Why

A button that looks ready and does nothing is a silent failure, and an approval dialog can stay up for minutes. The
maintainer already agreed to this fix for permission requests, so this applies the same standard to its twin.

I checked the code. All three buttons ignore clicks in these moments, not just Submit as the brief says. The form has
one check for whether an answer may go out, but its buttons don't use it for their look. The wording exists already.

It should be a small plan, not a rushed PR. The form must redraw when the pause ends, nothing may move, and the hint
line also names keys that still work, such as Escape.

#### What the user would still run into

An unrelated session's dialog still holds up the form until it's answered. The maintainer decided that on purpose, for
safety. The brief dimming comes from the same safety pause.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I finish answering a series of questions, reach the review screen and immediately press Enter. Nothing happens. I check
whether I missed a required answer. Another time, a Farhelm approval appears above the form while I'm filling it in. I
can still change my answers, so I have no reason to suspect that Submit has stopped working.

I'd want to see which actions are available and what I'm waiting for.

#### Decision

Plan a small follow-up. Dim Submit, Decline and Cancel question whenever they cannot work, and explain when a Farhelm
approval needs answering first. Keep editing, navigation and Minimize available whenever they work.

#### Why

The pause starts again when the review screen appears. That's precisely when someone who has already considered their
answers might submit quickly. The problem extends beyond the first appearance of a question.

The maintainer agreed to the same treatment for permission requests. Forms already check whether they can accept an
answer. Use that check for their appearance too, including a redraw when the pause ends. Keep the explanation consistent
across the form, hover help and screen readers, without displacing validation errors.

An ignored press leaves the answers intact and sends nothing. That makes a planned follow-up proportionate.

#### What the user would still run into

An approval from another session can still block submission. Removing that restriction would require revisiting the
maintainer's decision about which approvals can safely coexist. Someone filling out a form can generally finish editing
while they wait.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I'm answering an agent's question form in an Antigravity session when a Farhelm approval dialog opens at the top of the
window. I finish picking my answer and click Submit (or Decline, or Cancel question). The button looks bright and ready,
and hovering over it says it will send my answer, yet clicking does nothing. The same silent failure happens if I click
Submit during the brief 0.4-second safety pause right after the form or its review screen appears. Permission requests
right above the prompt box already dim their buttons and explain "Answer the approval above first"; I expect the
question form's buttons to be just as honest.

#### Decision

Plan a small follow-up so an open question form dims all three send-or-dismiss buttons—Submit, Decline, and Cancel
question—whenever they cannot act yet, brightens them automatically once the 0.4-second pause ends, and explains "Answer
the approval above first" while an approval dialog is waiting.

#### Why

Showing bright buttons that silently ignore clicks contradicts what is on screen and repeats the exact problem just
fixed for permission requests (principles 4, 5, 12). Checking `question_dock.rs` shows `Submit`, `Decline`, and
`Cancel question` all share the `dock_ready` guard (0.4-second pause, active window, no open approval dialog or covering
dialog/menu), yet `act_button_with` only marks them busy while sending or disconnected, and `follow_dock` never
schedules the `ticker::after(ASK_GUARD, ...)` wake-up needed to undim them. Unlike permission requests, picking options
and navigating steps still work while an approval dialog is open, so a planned follow-up (B over C) is right to settle
where the explanation sits without hiding working navigation hints or shifting buttons, and to update the form's rules
and golden tests cleanly.

#### What the user would still run into

- Pressing Enter or clicking during the 0.4-second pause still sends nothing (necessary: the guard prevents accidental
  irreversible submission).
- An unrelated session's approval dialog still blocks submitting this form until answered or expired (avoidable, already
  settled for permission requests; small since answering or denying takes a moment).
- If disconnected while an approval dialog is open, the explanation names only one reason (avoidable; small since the
  reconnect card covers the view).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

A permission request appears. I read what the agent wants to run, which takes a second or more. By then the buttons are
bright. If I'm very quick, I see them dimmed for a moment and know why my key didn't count. I might notice a small
fade-in on each request, but I doubt I'd call it slow.

#### Decision

Leave it as it is. Change it only if someone finds it sluggish in daily use.

#### Why

The wait is no longer than before. It's now visible, which is the honest version: before, a fast key or click was
ignored with no sign.

Softening the dimming now would be tuning by guesswork. It would also weaken the signal, because buttons that are only
slightly dim look ready. Farhelm's own approval dialogs already dim their buttons through a longer pause of 0.7 seconds,
so the look is familiar.

If it does turn out to bother people, changing the strength of the dimming later is a small job, and nothing is lost by
waiting.

#### What the user would still run into

Each new request is dimmed for 0.4 seconds, and again after coming back from another window or closing a menu. Some
pause is fundamental: Farhelm can't tell a key meant for the request from one already on its way when it appeared.

#### Doubts

Nobody has tried it in the running app. Someone answering dozens of requests an hour might find the repeated change of
brightness distracting. Ordinary use will show that better than another plan would.

Option: A Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I switch to a session that's waiting for permission. I can read the command immediately. By the time I've decided
whether to allow it, I'd usually expect the buttons to be ready. For a familiar command I might decide faster,
particularly if I've just dismissed another approval.

I'd rather see when my key will work than have to guess whether Farhelm heard it.

#### Decision

Keep the current dimming. Revisit it if ordinary use makes the transition feel distracting or slow.

#### Why

The wait already existed. Making it visible gives a fast keyboard user information they previously lacked. Softer
dimming risks making a button that ignores input look almost ready.

The report establishes that the buttons and editor stay put and that the ready appearance returns automatically. It
cannot establish how the transition feels. That's a good reason to pay attention during ordinary use, but there's no
evidence yet that the current contrast is a problem.

Farhelm's own approval dialogs already have a similar, longer pause. A consistent visual signal for the same restriction
is useful.

#### What the user would still run into

A very quick `y` can still become prompt text, which must be deleted before the plain answer keys work again. The
maintainer deliberately kept ordinary typing available. Avoiding that surprise would mean swallowing potential typing or
changing how permission shortcuts work. The visible pause makes the mistake easier to understand and avoid.

#### Doubts

Repeated requests might make the change in brightness more conspicuous than a single request suggests. That's the
specific thing I'd watch for.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

An Antigravity agent asks permission to run a command. The request bar appears with dimmed buttons, and 0.4 seconds
later they brighten to show I can click or press a key. That brief pause is roughly how long it takes my eyes to glance
at the command, and knowing when clicks will actually register feels better than clicking a bright button that ignores
me. Still, I haven't lived with it over dozens of real turns to know whether that dim-to-ready flash ever feels
sluggish.

#### Decision

Leave the 0.4-second dimmed pause as it is and revisit only if real daily use feels sluggish.

#### Why

The pause duration itself did not change, and nothing moves when the buttons brighten. Farhelm's own approval dialogs
already dim their buttons through a longer 0.7-second pause without causing trouble. Softening the dimming before anyone
has experienced it in real use risks making the unavailable state too subtle to distinguish from ready, reintroducing
the misleading appearance we just fixed, or spending effort on a polish issue that may not exist. Past council precedent
on visual transitions prefers observing real use first and tweaking only if it actually distracts.

#### What the user would still run into

- Every new permission request, and every return from another window or dialog, briefly appears dimmed for 0.4 seconds
  before brightening. The safety pause itself is necessary to prevent accidental approval; showing it with full dimming
  on first arrival is avoidable (it could be softened or omitted on first arrival, at the cost of hiding that early
  clicks are ignored). Any perceived sluggishness is small and easy to revisit after real use.

#### Doubts

If rapid back-to-back permission requests in live sessions make the 0.4-second flash feel laggy, softening the
initial-arrival dim will be a simple follow-up.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I use permission requests as usual. They dim when I can't answer and tell me when a dialog is in the way. Beyond the
first two questions, I'd rarely notice anything else from this change.

One bad case is possible. I answer, the host refuses the answer, and the request stays dead until I switch to another
session and back. That would annoy me a lot, but this change didn't cause it.

#### Decision

Nothing else needs to happen because of this change. The dead request after a refused answer should be fixed through the
review queue, where it is already recorded as high priority.

#### Why

I went through the report's remaining points:

- **Refused answer:** the queue entry is thorough and already proposes a fix. The buttons were dimmed in that case
  before this change too. A second follow-up would duplicate it.
- **The line names only one reason:** if the connection is also lost, it still says to answer the approval first. That
  needs two unlikely things at once, and the advice is still a correct first step.
- **Single buttons that look ready but aren't:** this happens when a button is partly scrolled out of view, or when the
  agent gives two answers the same internal name. The other answers still work.
- **"Approval" or "approval dialog":** the maintainer chose the shorter text, and it's clear with the dialog in view.

#### What the user would still run into

The incomplete reason and the partly hidden button. Neither is fundamental, but both are rare and harmless. Removing
them would take extra wording and a separate look for single buttons. The refused answer is a separate, recorded
problem.

#### Doubts

It isn't known how often a host refuses an answer. If it's common, that queue entry deserves to move up.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

Permission requests now look answerable only when they are, and tell me when a dialog is in the way. One bad case is
left. The host refuses my answer, I get a warning, and the request stays dead until I switch sessions and come back. I'd
be stuck, and I'd want that fixed. I wouldn't care which list it's fixed from.

#### Decision

Nothing further is needed because of this change. The dead request after a refused answer should be fixed from its
existing high-priority entry in the review queue, not through a second follow-up.

#### Why

B is right that the problem is serious, and we all want it fixed. But the entry already describes the cause, a fix, and
the case where the refusal itself never arrives. A follow-up here would do the same work under a second name.

This change didn't cause the problem or make it worse. The buttons were already dead and dimmed. Now the line of keys is
blank too, which is more honest than naming keys that do nothing.

#### What the user would still run into

- With a lost connection as well, the line under a dialog names only the dialog. A more exact line would remove this,
  but it's rare and the advice is still a correct first step.
- A button partly scrolled out of view still looks ready. Dimming single buttons would fix it, and so does scrolling.
- The refused answer remains until its own entry is worked on.

#### Doubts

Nobody knows how often a host refuses an answer. If it turns out to be common, the entry should move up.

#### What changed

Nothing. B's best argument is how bad the stuck request is, and I agree. But B also says to use the existing entry, so
our difference is only about bookkeeping.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I click Allow. Farhelm tells me the agent isn't reading its input. I wait for it to catch up, but the request stays
dimmed indefinitely. I wouldn't think to switch sessions and come back to make the buttons work again. I'd be stuck
wondering whether the agent received my answer.

#### Decision

Follow through on the existing report about refused permission answers. Plan a fix that tells me when my answer failed
and lets me retry safely once the request can be answered again. No further change to the new dimming or approval
explanation is needed.

#### Why

A request that can remain unusable indefinitely matters more than the wording during two overlapping waits. The current
code still treats a refusal of a permission answer as a general warning. The request can therefore stay marked as
awaiting a response even after the host recovers.

This already has a high-priority review entry, `refused-permission-answer-locks-ask-bar.md`. Use that entry. The fix
needs to identify the failed attempt and handle a missing refusal safely, as a blind retry could repeat an answer.

“Answer the approval above first” remains sensible when another obstacle also exists. It identifies the action available
now without promising that it will resolve everything.

#### What the user would still run into

An answer partly outside the visible area still needs scrolling into view. A malformed request with indistinguishable
choices can still show unusable buttons. Explaining those individually would take additional work. The first has a
visible remedy and the second requires malformed agent output. Neither warrants holding up the retry fix.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I answer a permission request, the host refuses my answer, and the buttons stay dimmed even after the agent catches up.
I'd want to try again without having to discover that switching sessions can bring the buttons back to life.

Otherwise, the new dimming and explanation tell me what I need to know.

#### Decision

Nothing else needs to happen under this plan. Keep the refused-answer problem in its existing high-priority review entry
and fix it through that work.

#### Why

The refused-answer problem is real and warrants a fix. The existing review entry already identifies why the request
stays locked, why a general warning cannot safely unlock it, and why a missing refusal needs handling too. This change
introduces no additional obstacle to recovery.

The remaining report items are minor. When an approval overlaps a connection problem, answering the approval is still a
sensible first step. The shorter wording the maintainer chose is clear. Menus and dialogs share the same check for
whether the request can accept input.

#### What the user would still run into

Until the existing bug is fixed, a refused answer can leave a request stuck. That remains important independently.

Partly visible options and ambiguous choices supplied by a faulty agent can look usable individually. Explaining those
would require distinguishing unavailable buttons within an otherwise usable request. Scrolling usually solves the first,
and the second requires malformed choices from the agent.

#### Doubts

None.

#### What changed

I changed to A. The others correctly distinguished the need to fix an existing bug from the need to commission
additional work because of this plan. My earlier recommendation would have sent the same problem through two routes.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

With permission requests now dimmed whenever they cannot accept an answer and clearly explaining when an approval dialog
is in the way, the bar tells the truth in every normal situation I hit. Aside from question forms (Q1) and watching how
the 0.4-second transition feels live (Q2), nothing left in this change gets in my way.

#### Decision

Do nothing else for `permission-request-blocked-reason` beyond Q1 and Q2.

#### Why

The report's remaining notes do not justify extra work:

- Keeping the maintainer's confirmed shorter text ("Answer the approval above first") over "Answer the approval dialog
  above first" fits on one line even at 320 px, and the adjusted rule summary accurately reflects that dimmed buttons
  still show their key labels.
- Naming only the approval dialog if the connection drops or an answer is already in flight at the same instant requires
  two rare conditions together (principle 8); disconnecting already shows the reconnect card, and an in-flight answer
  normally resolves in milliseconds.
- The lack of a dedicated menu test is not a user-facing gap because menus and dialogs go through the same
  `focus_layer_open` check.
- The older bug where a host-refused permission answer leaves the bar locked dimmed until reattach is pre-existing and
  already tracked as high priority in `review_feedback_queue/refused-permission-answer-locks-ask-bar.md`.

#### What the user would still run into

- If disconnected or mid-answer while an approval dialog is open, the bar still says "Answer the approval above first"
  (avoidable by checking connection/sending first; small and rare).
- An option scrolled partly out of view, or two options sharing an internal ID from a buggy agent, still look ready
  while ignoring clicks (avoidable with per-button dimming; small, and scrolling brings the first into view).
- A host-refused answer can still leave the bar dimmed until reattach (pre-existing, tracked separately).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

Permission requests now dim whenever they cannot accept an answer and tell me clearly when an approval dialog is in the
way. Aside from question forms (Q1) and seeing how the 0.4-second pause feels in daily use (Q2), nothing left in this
change gets in my way. If the host ever refuses my permission answer and leaves the bar dead until I switch sessions and
back, that would be very frustrating—but it is an older bug that this change did not cause or make worse.

#### Decision

Do nothing else for `permission-request-blocked-reason` beyond Q1 and Q2, and let the pre-existing refused-answer lockup
be handled through its existing high-priority review-queue entry.

#### Why

Member B is right that a stuck permission bar after a host refusal is a real bug worth fixing, not a minor quirk. The
reason to choose A over B is scope and tracking: before this change, `ask_bar` already dimmed the buttons whenever
`self.answering` was set, so a refused answer already locked the bar indefinitely (and hiding the dead key hints
actually made it slightly less misleading). `review_feedback_queue/refused-permission-answer-locks-ask-bar.md` already
records the full diagnosis and fix path as high priority alongside other serious queue items. Opening a second follow-up
from this landed-plan review only duplicates tracking and bypasses normal queue prioritization. The remaining report
items (two simultaneous blocking reasons, shorter confirmed wording, menu check sharing `focus_layer_open`, and single
clipped or duplicate-ID buttons) do not warrant extra work.

#### What the user would still run into

- If disconnected or mid-answer while an approval dialog is open, the bar names only the approval dialog (avoidable;
  small and rare, since disconnecting shows the reconnect card and in-flight answers normally settle immediately).
- A partly scrolled-out option or two options sharing an internal ID from a buggy agent still look ready while ignoring
  clicks (avoidable with per-button dimming; small).
- A host-refused answer can still leave the bar locked dimmed until reattach (pre-existing, tracked separately in the
  review queue).

#### Doubts

None.

#### What changed

Nothing changed my vote. Member B's best argument is that the refused-answer lockup is severe enough to act on; I agree
it should be fixed, but because this plan neither introduced nor worsened it and a detailed high-priority review-queue
entry already owns it, creating a duplicate follow-up here is the wrong mechanism.

Option: A Confidence: confident Limits: small

## Maintainer review

Agreed on 2026-12-26 with no reason given.
