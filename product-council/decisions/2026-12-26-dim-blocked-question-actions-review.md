# Follow-ups after dimming blocked question-form buttons and explaining waiting approvals

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of dim-blocked-question-actions
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree (2026-12-27)

## The question

Recent changes updated open Antigravity question forms so that "Submit", "Decline", and "Cancel question" appear dimmed
whenever they cannot act — during the 0.4-second safety pause after the form opens or becomes actionable again (such as
regaining focus or after a blocking dialog closes), while the window is inactive or covered by a menu or popup, while a
Farhelm approval dialog (for example, an agent asking to control another session) is waiting, while sending, or while
disconnected — and brighten automatically once the 0.4-second pause finishes. While those buttons are blocked, the
footer's keyboard-shortcut hint goes blank while keeping its space so buttons never shift. When a waiting approval
dialog holds back a connected form that is not currently sending an answer, the form shows "Answer the approval above
first" in its footer, in button hover help, and at the end of each blocked button's spoken name, while keeping editing,
option picking, step navigation, validation errors, and "Minimize" responsive. Two follow-up questions came out of
reviewing this change:

1. **Screen readers speaking the blocking reason twice on each button:** Because Farhelm's standard buttons always pass
   hover help to screen readers as a separate spoken description alongside the button's spoken name, a screen reader
   focusing a blocked "Submit", "Decline", or "Cancel question" button reads "Answer the approval above first" twice in
   a row — once at the end of the button's name and immediately again as its description. Blocked permission-request
   cards (where an agent asks to run a tool or command while a Farhelm approval waits above them) already repeat the
   same phrase twice on their buttons. Should Farhelm leave this as it is, fix Farhelm's standard button behavior in a
   small follow-up so a button omits its spoken description when its spoken name already contains the complete hover
   help text (fixing question forms, permission requests, and future blocked buttons in one place), or set it aside for
   later review?
2. **Anything else needed after dimming blocked question-form buttons:** Beyond that repeated screen-reader speech, does
   anything else in this change need a fix, follow-up, or decision?

## As the user

1. I use a screen reader while a Farhelm approval dialog is waiting above an open question form. As I move focus across
   "Submit", "Decline", and "Cancel question", I hear "Answer the approval above first" twice back-to-back on every
   button — six repetitions across the three buttons. Hearing the explanation once per button tells me what to do;
   hearing it doubled on every blocked button is noisy and makes navigating the form harder.
2. I am working through a question form when another agent triggers a Farhelm approval dialog. "Submit", "Decline", and
   "Cancel question" dim and the footer tells me to answer the approval first, without shifting the buttons or hiding
   any validation error I need to fix. I can keep typing, choosing options, moving between steps, or clicking
   "Minimize". Once I handle the approval, the buttons brighten on their own after the brief 0.4-second safety pause.
   While an answer is being sent or the connection is down, the approval advice stays out of the way.

## Decision

1. **Screen readers speaking the blocking reason twice on each button — confident:** Fix Farhelm's standard button
   behavior in a small follow-up so a button does not pass its hover help as a spoken description when its spoken name
   already contains that full hover help text, while keeping the blocking reason in the spoken name and keeping the
   visible footer and hover help unchanged. Leaving the repetition as it is was turned down because screen-reader users
   hit it every time an approval waits over a form or permission request, and fixing it once for all standard buttons is
   inexpensive and prevents future blocked buttons from repeating the same mistake. Moving the reason out of the spoken
   name into the description alone was also turned down because some screen-reader settings skip descriptions, and the
   reason why a button is blocked matters more than avoiding overlap.
   - _Limits:_ Moving to another blocked button still reads the blocking reason once on that button (necessary and
     helpful, because a user can land on any button first). Different screen readers still control their own phrasing
     and cadence for button names, disabled states, and descriptions (necessary, because Farhelm can only supply clean
     spoken names and descriptions).
2. **Anything else needed — confident:** Nothing else needs to happen beyond item 1. Narrowing the approval block so an
   approval for a different session would not hold up an unrelated question form was turned down because the broader
   safety rule — preventing a stray key press from answering the wrong thing — was already chosen, and users can still
   edit the form while resolving the approval.
   - _Limits:_ A press during the 0.4-second safety pause does nothing (necessary to prevent accidental irreversible
     submissions, and dimming makes the brief wait visible). An approval dialog for an unrelated session still blocks
     submitting the form until answered (avoidable, already chosen for safety; small, because editing stays open and the
     form says what to do). On earlier steps of a multi-step form, the footer's keyboard-shortcut hint goes blank during
     the 0.4-second pause or when another menu or popup covers the window even though navigation keys still work
     (avoidable, already chosen for consistency with permission requests; small).

## Why

1. The maintainer previously noted (`2026-12-24-keyboard-and-screen-readers.md`) that while screen-reader support is
   more best-effort than keyboard orientation, inexpensive fixes are worth doing. Here the root cause is a small bug in
   `crates/gui/farhelm-gui/src/components/button.rs`: `Button::busy` instructs callers
   (`question_dock.rs::act_button_with`, `view.rs::ask_bar`) to put the blocking reason in both hover help and
   `Button::accessible_name`, yet `Button::render` unconditionally passes `describe = true` to `with_hover_help`
   (`components/mod.rs`). `MenuItem` (`components/menu_item.rs`) already deduplicates overlapping spoken names and hover
   help via `spoken_description`. Doing the same in `Button` — matching only when the spoken name already includes the
   complete hover help text (so a distinct tooltip like `"Open the agent's question"` on `"Answer"` is never dropped) —
   fixes question forms, permission requests, and any future blocked buttons in one place at very low cost.
2. Reviewing `21e1cac88` (#6748) and `plans/reports/dim-blocked-question-actions.report.md` confirms the landed behavior
   matches `R-N40W8` and the maintainer's 2026-12-26 choices: button dimming and action acceptance derive from the same
   `AnswerGuard` shared between permission requests and question forms, pre-presentation callbacks disarm on cover,
   approval-card arrival and clearance are handled in `follow_store`, the form redraws automatically when the 0.4-second
   guard clears, approval text stays hidden while sending or disconnected, validation errors keep their place without
   layout shift, and the stale review-queue entry was removed on landing.

## Where the members differed

- **Q3:** All three members agreed unanimously and confidently on Option B in round 1; no debate was needed.
- **Q4:** All three members agreed unanimously and confidently on Option A in round 1; no debate was needed.

## Members' answers

### Q3: A, first answer

#### As the user

I use a screen reader. A Farhelm approval is waiting, and I move through the question form's buttons. I hear "Submit:
Answer the approval above first", then "Answer the approval above first" again. The next two buttons do the same, so I
sit through one sentence six times. I understand it, but it's tedious, and it happens every time an approval is waiting.

#### Decision

Say it once. When a button's spoken name already contains its hover help, Farhelm doesn't read the help again. This
covers question forms, permission requests and any later button built the same way.

#### Why

The maintainer described screen reader support as best effort, but worth fixing when it isn't costly. This isn't costly.
The shared button already passes a yes-or-no setting for whether its help is also given as a spoken description, and
today that setting is always "yes". It can be "no" when the name already contains the same words. Hover help on screen
doesn't change.

Fixing it in the shared button is better than changing the two callers, because the next blocked button would repeat the
problem.

The reason should stay in the name and not only in the description. Some screen reader settings skip descriptions, and
the reason matters more than the repetition.

#### What the user would still run into

None.

#### Doubts

Nobody has listened to this with a real screen reader. Some may already drop the repeat, in which case the fix changes
nothing for those users and does no harm. The comparison should require the full help text to be in the name, so a
description that adds something is never dropped.

Option: B Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I move through the form with a screen reader to find out why I can't send my answers. Hearing “Answer the approval above
first” tells me what to do. Hearing it twice on Submit, twice on Decline and twice on Cancel question makes it harder to
find my way around the form.

#### Decision

Give screen readers the explanation once per button. Keep it in the button's spoken name and keep the visible footer and
hover help.

#### Why

Someone who relies on spoken feedback encounters this every time the two requests coincide. Farhelm already knows what
it wants to say.

The shared button supplies the explanation in both the accessible name and description. Both question forms and
permission requests do this. The shared control can omit the description when the name already includes the complete
help text, while preserving distinct help elsewhere. I'd use an exact match or a complete, separately appended
explanation, so an accidental overlap in wording doesn't suppress useful information.

That fits the maintainer's preference for inexpensive screen-reader improvements.

#### What the user would still run into

Moving to another blocked button repeats the reason once. That's useful because someone can arrive at any of those
buttons first.

#### Doubts

The code establishes that Farhelm supplies the text twice. Whether it's spoken twice depends on the screen reader and
its settings. Removing the redundant description is worthwhile either way.

Option: B Confidence: confident Limits: none

### Q3: C, first answer

#### As the user

I use a screen reader with Farhelm. While an approval dialog is waiting at the top of the window, I move focus through
the dimmed Submit, Decline, and Cancel question buttons on an open question form (or the answer buttons on a permission
request). On every single button, my screen reader reads "Answer the approval above first" twice back-to-back—once at
the end of the button's name and immediately again as its description. Hearing the exact same sentence repeated on every
blocked button is noisy and tiring.

#### Decision

Fix Farhelm's shared button control in a small follow-up so a button omits its spoken description when its spoken name
already includes that text, removing the repetition on both question-form buttons and permission-request buttons at
once.

#### Why

The maintainer already agreed that cheap screen-reader fixes are worth doing, and this is a classic shared-control bug.
`Button::busy`'s own contract instructs callers to put the blocking reason in `Button::accessible_name` alongside the
hover help, yet `Button::render` unconditionally passes `describe = true` to `with_hover_help`. `MenuItem`
(`components/menu_item.rs`) already deduplicates overlapping spoken names and hover help via `spoken_description`.
Applying a name-contains-help check in `Button` (taking care not to suppress helpful tooltips when `accessible_name`
only strips a symbol, such as `"Answer"` for `"Answer →"` with tooltip `"Open the agent's question"`) fixes question
forms, permission requests, and any future blocked buttons in one place at very low cost.

#### What the user would still run into

Different screen readers still choose their own phrasing and cadence for button names, disabled states, and
descriptions. That is necessary because Farhelm can only supply clean accessibility properties, not control each
reader's speech rules.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

I finish a form while an approval is waiting. The three buttons are dim and the form tells me to answer the approval
first. I can keep editing. Once I answer the approval, the buttons brighten by themselves after a moment. When I reach
the review step, they're dim very briefly and then ready. That all makes sense.

If I switch to another window, the buttons dim there too. I wouldn't wonder why, since I'm not using that window.

#### Decision

Nothing else needs to happen beyond the repeated speech in Q3.

#### Why

I read the change. The buttons' look now comes from the same check that decides whether a press counts, so the two can't
disagree. The form redraws itself when the pause ends. The explanation takes the place of the key hints, so nothing
moves under the pointer and validation errors stay visible.

While an answer is being sent or the connection is down, the approval advice stays hidden. That's right, because
answering the approval wouldn't help then. The queue entry describing the old problem was removed.

#### What the user would still run into

- **An approval for an unrelated session still holds up my form.** The maintainer already chose this for safety, so that
  a key press can't answer the wrong thing. It isn't technically necessary, but I can finish editing meanwhile and the
  form says what to do.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I'm halfway through a form when another agent asks for approval. I want to finish typing while I think about that
request. When I deal with it, I want to see when Submit will work again without having to click around. If I already
made a mistake in the form, I still need to see what's wrong.

#### Decision

Apart from Q3, keep the behavior as landed. I found no other follow-up needed for the dimming or approval explanation.

#### Why

The buttons now reflect the same conditions that determine whether an answer can go out. The form and permission request
share the pause and automatic redraw. An approval arriving before the form actually appears cancels the pending start of
that pause.

The change also preserves useful distinctions. I can edit and navigate while an approval waits. If the connection is
down or my answer is already on its way, the form keeps the relevant status visible. Validation errors retain their
place, and the buttons don't move when the explanation appears.

#### What the user would still run into

A press during the short pause does nothing. Some protection against a stray press is necessary, and the dimming makes
the wait apparent.

An approval from another session still blocks submission even when it doesn't cover the form. Removing that restriction
would require deciding which approvals can safely coexist with an answer. The maintainer already chose the broader
restriction. Usually I can settle the approval promptly and keep editing meanwhile.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

When an Antigravity question form appears or sits behind a waiting approval dialog, Submit, Decline, and Cancel question
are dimmed while they cannot act, and they brighten on their own once the 0.4-second safety pause finishes. While an
approval dialog is open, the footer, tooltips, and spoken button names tell me to answer the approval first without
shifting buttons or hiding validation errors, and I can still pick options, type, switch steps, or click Minimize. While
an answer is sending or the connection drops, the approval message stays out of the way and editing locks as expected.
Beyond Q3, everything behaves honestly.

#### Decision

Do nothing else for this change beyond Q3.

#### Why

Checking the landed change (`21e1cac88`) shows `AnswerGuard` is cleanly shared between permission requests and question
forms, disarming pre-presentation callbacks on cover (preventing stale tab scrolls or stray timers), disarming on
approval-card arrival and clearance in `follow_store`, and keeping open-form reference screenshots past the 0.4-second
guard. The stale review-queue entry was also cleaned up on landing. Blanking footer key hints whenever `!dock_ready` and
suppressing the approval text while sending or disconnected both match the maintainer's explicit 2026-12-26 decisions.

#### What the user would still run into

- On non-final steps of a multi-step form, the footer key hint goes blank during the 0.4-second pause or when another
  menu covers the window even though navigation keys still work (avoidable, explicitly chosen by the maintainer for
  consistency with permission requests; small).
- An approval dialog for another session still blocks submitting this form until answered (avoidable, already settled
  for safety; small).
- The 0.4-second pause itself is necessary to prevent accidental irreversible submissions.

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

Disagreed with scheduling screen-reader follow-ups. In the maintainer's words: "There are various other plans that have
a bunch of screen reader stuff. It's just not worth it. Until we have some non-trivial amount of users, we are not going
to prioritize screen readers. If this changes in the future, we will do an improvement in one fell swoop, but as of now,
screen reader stuff is very low priority and is not worth scheduling dedicated plans or follow-up items for."
