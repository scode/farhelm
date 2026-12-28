# Can I visit Sessions or an approval without risking my answer?

- Outcome: confident
- Reserved: yes, broadens the approved shortcut scope and protects unsent answers
- Asked by: landed-plan review of safe-approval-return
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Can I visit Sessions or an approval without risking my answer?

## As the user

After an approval, focus can land on the frame around the agent’s question. The session-list shortcut does nothing
there. Returning to Stop turn instead can put you one Enter away from losing a typed answer.

## Decision

**Change — let the Sessions shortcut work across the session (confident).** Today Command+B or Ctrl+Shift+B can fail on
the question frame, write-in box, transcript or header. Allow it throughout the session unless a dialog, menu, approval
or text composition holds the keyboard. Restore the same answer field or safe frame when still relevant, avoiding
Submit. Other buttons needn’t regain focus, and a withdrawn question can’t be restored.

**Change — skip Stop turn after an approval (confident).** Today Enter on return can stop the turn and withdraw a
question containing your unsent answer. Return somewhere safe even when the question is minimized. Deliberately stopping
still takes effect without confirmation, after you navigate back.

## Why

The same shortcut should work a Tab away. Remembering just the question origin prevents an unexpected submission. Even
delayed withdrawal can erase writing.

## Where the members differed

B and C joined A on broader coverage. A and C accepted B’s concern about returning to Submit. The three ‘other’ answers
agree. C initially excluded Stop because loss comes later. All favored the extra navigation over accidental loss.

## Members' answers

### Q3: A, first answer

#### As the user

I've typed an answer to an agent, visited an approval and come back. I press the shortcut to check another session and
nothing happens. I can't tell why, because I'm plainly still in my session.

I'd hit the same dead key more often without any approval: after tabbing to the conversation to scroll it, to Skip, or
to a button in the session's header.

#### Decision

Make the shortcut work from anywhere in the open session, including the frame around a question. Coming back puts me in
the main place to type. If I was writing an answer, that is the answer field, with my text intact.

#### Why

The frame is one instance of a wider gap. The shortcut works from everywhere in the sidebar, but in the session only
from the exact spot where typing normally goes. No user could guess that difference.

It should be a small fix to do now. Farhelm already marks the whole session area, as it does the sidebar, so the
shortcut can check that mark. This could replace the special check for where a built-in agent put the keyboard. Approval
cards are drawn outside that area, so they would still keep the keyboard, as would dialogs and unfinished text
composition.

A question can offer choices and a text box together. Returning must then choose the text box if I was writing there,
because keys typed on the choices could change my selection. Farhelm already remembers this for approvals.

The written rule says "from the displayed session home" and needs updating.

#### What the user would still run into

I return to the main typing place, not the exact button I left. Nothing fundamental requires that. Remembering the
button would remove it, but could put Enter back on Skip or Decline. A typical user wouldn't mind.

#### Doubts

The maintainer confirmed the narrower wording today, so they should see this change to it.

Option: other Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I'm partway through answering an agent and want to check another session. The shortcut works from some spots and does
nothing from others: the frame around the question, a text box under choices, Skip, the conversation I tabbed to for
scrolling, or a header button. To me these are all "in my session". When I come back, I don't want my next key to submit
or change my answer.

#### Decision

Let the shortcut leave from any control in the open session. Coming back works like this:

- **From the frame around the question:** back to that frame.
- **From a text box I was writing in:** back to that box.
- **From another question button, with something written:** the frame, where Enter is harmless.
- **From anywhere else, or if that question is gone:** the usual place to type.

Dialogs, approval cards and unfinished text composition still keep the keyboard.

#### Why

Fixing only the frame leaves the same dead key a Tab away. The sidebar already works from every control, and Farhelm
marks the whole session area in the same way, so leaving is a simple check.

Returning needs a little more: remember the spot for one round trip and use it only if it's still on screen. The usual
place can be Submit on a review, or the choices on a mixed question, where typing could change a selection. This is
small enough to do now. The written rule needs updating.

#### What the user would still run into

Leaving from a header button or the conversation brings me back to the usual typing place, not that exact spot.
Remembering every spot would remove this, but returning to typing is what the shortcut is for. Small.

#### Doubts

The maintainer approved narrower wording today and should see this change.

#### What changed

B and the chair's check showed that my return to the "main place to type" could land on Submit. I now return to the safe
spot. I still think B and C leave too many dead spots.

Option: other Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I’ve started answering an agent’s question, dealt with an approval, and decided to check another session before
finishing. The focus ring is around the question. My usual shortcut to the session list does nothing.

I might reasonably conclude that I have to finish the question first. On the review screen there might not even be an
answer field to move into.

#### Decision

Make Command+B or Ctrl+Shift+B work from the question’s neutral frame. Coming back to the same question should restore
that safe position, with my answers intact and Enter still harmless.

#### Why

Farhelm put me there to protect my writing. That shouldn’t cost me the normal way out of the session.

The shortcut currently recognizes the usual destination inside the question. That can be a text box, the question body
or, on an ordinary review, Submit. Simply accepting the frame as another starting point would leave the return trip
unsafe.

This looks like a modest follow-up worth doing now. Remember the neutral origin for this round trip only, and use it
only if the same question is still there. Cover both filling in an answer and reviewing one. Keep ordinary returns from
the list unchanged.

#### What the user would still run into

If the agent withdraws the question while I’m away, the shortcut can’t return to it. It should take me to the current
session view without activating anything. An agent that has withdrawn a request can no longer accept an answer to it.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I’m writing an answer under a list of choices, or I’ve returned from an approval to the frame around the question. My
usual shortcut to Sessions does nothing. If I do get to the list and back, I expect to continue writing or remain safely
on the frame. I don’t expect Enter to become Submit.

#### Decision

Make the shortcut work throughout the displayed session, including its header, transcript, question controls and
write-in fields. Restore the same neutral frame or answer field when returning to the same question. Otherwise return to
the session’s usual working area, avoiding destructive controls.

#### Why

A session-wide shortcut is easier to understand than one whose availability depends on which part of the session holds
focus. Dialogs, menus, approvals and text composition should retain their existing protections.

The existing session boundary can handle departure. Returning safely costs more because the usual destination can be the
choices instead of the write-in field, or Submit on Review. Remember those exceptional origins only for the relevant
round trip and discard them if the question or step changes. I’d do this modest follow-up now.

#### What the user would still run into

Returning from a header or action button won’t restore that exact button. Remembering every button could remove that
inconvenience but would complicate safe returns for little benefit.

#### Doubts

The maintainer approved narrower wording. This expansion deserves their attention.

#### What changed

A convinced me that the same apparent failure occurs across the session. C identified the write-in gap. I disagree that
returning to the ordinary destination is sufficient when it can change what typing or Enter does.

Option: other Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I'm answering an agent's question, have typed part of my reply, and Tabbed to Decline or Skip when I handle an approval
card. Leaving the card puts focus on the safe frame around the question so Enter won't erase or submit my text. Before
touching anything else, I press Command+B (or Ctrl+Shift+B on Linux) to check my session list, and nothing happens.
Similarly, if the question has both choices and an "Other" write-in box and I'm typing in that box, the shortcut also
does nothing — even though it works in a text-only question's box.

#### Decision

Make the session-list shortcut work from the question's neutral frame (and from a choice question's write-in box) while
keeping typed answers intact and approval-card returns safe. Fix it now in one tiny change.

#### Why

A user has no reason to expect a sidebar shortcut to go dead because Farhelm parked focus on the question's frame for
safety, or because a text box sits under choices. The fix is tiny and adds no state:
`DirectAgentView::forwarded_home_focused` (`direct_agent/view.rs`) only checks the single `dock_focus_target` handle, so
it misses both `dock.frame` and `dock.input` on mixed choice-and-text steps. Recognizing both there (~5–10 lines plus
one or two tests) lets the shortcut leave cleanly while keeping `dock.frame` as the approval-card return stop and
leaving typed text untouched. Returning from the list goes to the question's normal home with the answer preserved. Cost
is trivial, so fix now rather than opening a separate plan.

#### What the user would still run into

- Returning from the session list with the shortcut lands on the question's normal focus spot (the answer field,
  choices, or Review's Submit) rather than back on the neutral frame or write-in box, with your text kept. Avoiding that
  requires remembering where inside the question you left from. Small, since returning from the sidebar is deliberate
  and the focus ring shows where you landed.
- From footer buttons like Decline or Next, the shortcut still does nothing, matching header buttons. Small.

#### Doubts

Hitting the neutral frame and immediately pressing Command+B is rare, so leaving it (Option A) would be defensible if
only the frame mattered, but the fix is tiny and closes the write-in box gap in the same check.

Option: B Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I've typed an answer to an agent, handled an approval, and landed on the safe frame around the question. I press
Command+B (or Ctrl+Shift+B on Linux) to check my session list, and nothing happens. I hit the same dead shortcut if I'm
typing in a choice question's "Other" box, scrolling the conversation, or focused on a session header button — even
though the shortcut works from anywhere in the sidebar. When I do return to the question, I don't want my text lost, a
stray Enter to submit my review, or typing to flip a choice.

#### Decision

Make the session-list shortcut leave from anywhere in the open session pane (matching the sidebar), while still yielding
to approvals, dialogs, menus, and text composition. Returning to the same open question restores the neutral frame if
you left from it or a discarding button, restores a choice question's write-in box if you were typing there, and
otherwise returns to the session's normal home with your text intact. Fix now in one small change, with the updated rule
shown to the maintainer.

#### Why

A user has no mental model of why a sidebar shortcut works from the sidebar's divider and version readout
(`SESSIONS_CONTEXT`) yet fails from parts of the session pane. Checking `SESSION_PANE_CONTEXT` — which already excludes
overlay approval cards, while `keyboard_held_elsewhere` blocks modals, menus, and composition — replaces the brittle
`forwarded_home_focused` plumbing and fixes the frame, write-in box, transcript, and header together. On return, Member
B is right that falling back to `dock_focus_target` lands on Submit during ordinary Review, and Member A is right that
landing on choices after leaving a write-in box lets typing change selections. Storing a tiny per-`Dock` return hint
(extending existing `return_to_text` to also cover `dock.frame`) keeps both safe and automatically resets if the
question closes or changes. Cost is small (~30–40 lines plus tests), so fix now, flagging the `R-59R82` wording
expansion for maintainer sign-off.

#### What the user would still run into

- Leaving from a non-question button (like a header button or transcript) returns to the main typing spot rather than
  that exact button. Remembering arbitrary buttons would avoid this but adds state and risks returning to risky buttons;
  small.
- If the agent withdraws the question while you're in the sidebar, returning lands on the session's normal home instead.
  Necessary, since the question is gone.

#### Doubts

Widening `R-59R82` from "displayed session home" to the open session pane changes a rule confirmed today, so the
maintainer should approve that wording change.

#### What changed

Moved from Option B to `other`, combining A's and B's insights. A showed `SESSION_PANE_CONTEXT` solves the whole
session-pane asymmetry while simplifying code; B caught that returning from `dock.frame` to `dock_focus_target` puts
focus on Submit on ordinary Review, and A caught returning to choices from a write-in box. Extending `Dock`'s existing
`return_to_text` hint covers both safely with minimal state.

Option: other Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I've half-written an answer, then tabbed to Stop turn while deciding whether to stop the agent. An approval takes me
away. When I come back, I press Enter, thinking I'm in my answer. The turn stops, the question is withdrawn and my
answer is gone. On Skip or Decline I'd now be protected. I wouldn't understand why Stop is different.

#### Decision

Give Stop turn the same protection while a typed answer is waiting. Coming back from an approval should land on the
neutral frame around the question. Everything else can stay as it landed.

#### Why

The plan left Stop out because the answer disappears only once the agent withdraws the question. To the user that is
still one Enter and a lost answer, plus an interrupted turn. The maintainer already chose to protect writing at the cost
of an extra Tab.

The cost is small: mark the button as discarding when there is typed text, make sure the return lands on the question's
frame, and add one test. It fits with the Q3 follow-up. Stop should behave as it does now when nothing is typed, and a
deliberate Stop should always work.

I'd skip the optional Restart with test, because nearby cases are covered.

#### What the user would still run into

- Cancelling can take another Tab after an approval. This follows from the maintainer's choice, since Enter can't both
  cancel and be safe. Few people would mind.
- In Add host, a sign-in question arriving just after an approval needs a Tab or click to reach. Moving the keyboard
  automatically would remove that, but could redirect a key already being pressed. It's uncommon and loses nothing.

#### Doubts

Someone who deliberately moved to Stop may want to return there. I think losing an answer is worse than one more Tab.

Option: B Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I've typed an answer, moved to Stop turn, and then an approval takes me away. When I return, I press Enter without
looking closely. The agent stops, its question goes away and so does my answer. It makes no difference to me that the
answer stayed editable for a moment first.

#### Decision

Yes, returning from an approval should avoid Stop turn while a typed answer is waiting. With the question open, return
to the frame around it. With it minimized, return to the Answer button, where Enter only reopens it. Stop turn otherwise
works as it does now, with no new confirmation.

#### Why

Stopping the turn withdraws the question by design. The button's own help says so, and what I typed isn't kept. That is
the same loss the maintainer chose to prevent on Skip, Decline and Cancel, plus an interrupted turn.

The cost is modest, and it belongs with the Q3 follow-up. Stop turn sits outside the question's frame, so marking it as
discarding isn't enough. The return also has to be pointed at the right place. Test the open and minimized cases, and
check that Enter sends no stop.

#### What the user would still run into

- Someone who did want to stop must navigate back to the button. The maintainer already accepted that cost to protect
  writing.
- In Add host, a sign-in question that arrives just after an approval needs a Tab or click. Moving the keyboard
  automatically could redirect a key already being pressed. This is uncommon and loses nothing.

#### Doubts

Someone who chose Stop deliberately may expect to return to it. I think losing the answer is worse.

#### What changed

The decision is the same. B's point about minimized questions made me add where to land in that case. C's argument that
Stop doesn't erase text itself doesn't persuade me, because a successful stop leads to the same loss.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I’ve typed a detailed answer to an agent, moved to Stop turn, then visited an approval. When I come back, one Enter can
stop the agent and make my unfinished answer disappear along with its question.

I’d care just as much about losing that answer as losing a credential. Whether the question disappears immediately or a
moment later makes little difference to me.

#### Decision

Extend the protection to Stop turn when stopping would withdraw a question with unsent writing. Keep deliberately
stopping the turn available without adding a confirmation.

#### Why

The landing report excludes Stop turn because the answer remains editable until the agent withdraws the question. But
withdrawal is the specified consequence of successfully stopping the turn. Farhelm then drops the saved answer, and the
transcript contains nothing I typed.

Stop turn remains an ordinary eligible return button. That leaves a real route to losing work despite the protection on
Skip, Decline and Cancel.

I’d make this a focused follow-up now. The cost is modest. The question already tracks writing and has a neutral
destination. The extra work is making that protection cover the separate Stop turn button, including when the question
is minimized, and checking that Enter sends no stop after a return.

#### What the user would still run into

Someone who deliberately wanted to stop or cancel after visiting an approval may have to navigate back to that button.
Remembering the original button and requiring a special second press could save navigation, but would make Enter less
predictable. The extra navigation is small and matches the maintainer’s decision.

#### Doubts

None. The delay before withdrawal doesn’t change what a successful stop does.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I’ve written an answer and moved to Stop turn when I visit an approval. I come back and press Enter. The agent stops,
its question disappears, and my answer goes with it. The brief interval when I could still edit it wouldn’t help me.

#### Decision

Avoid returning to Stop turn while stopping would withdraw a question containing unsent writing. Return somewhere Enter
is harmless, including when the question is minimized. Keep deliberate stopping available.

#### Why

A successful Stop withdraws the question. Farhelm then removes the saved draft, and the transcript excludes the unsent
answer. One unintended Enter can therefore lose writing and interrupt the agent.

The existing protection already identifies typed answers. Extend it to Stop turn and provide a safe return when the
question’s frame is hidden. Check both open and minimized questions. This is a modest follow-up worth doing alongside
Q3.

#### What the user would still run into

Someone who intended to stop may need to navigate back to the button. A special confirmation could avoid that navigation
but would interrupt deliberate stops. The extra navigation is a small, accepted tradeoff.

#### Doubts

None.

#### What changed

A independently identified the same loss. C’s distinction between immediate erasure and later withdrawal accurately
describes the sequence, but it doesn’t change the consequence of a successful stop. The user has no dependable
opportunity to recover the answer. I would protect it.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I'm typing a credential, writing feedback, renaming a session, editing a template, or filling out New session when an
approval card interrupts me. Whether I press Escape on the card or it disappears on its own, focus skips Cancel, Back,
Close, folder-browse rows, and any other button that would immediately erase what I wrote, landing instead in a safe
field or a visibly ringed neutral spot where Enter neither submits nor discards my draft. Deliberate Cancel still works,
and clicking Close in New session now dismisses command results or Save as template one step at a time just like Escape.

#### Decision

No other work beyond Q3's shortcut fix.

#### Why

The three landed PRs cover immediate-discard exits across questions, SSH sign-in, Rename, Feedback, Settings, Host
settings, Add host, the launcher (including Browse rows), and Templates, with neutral stops where fields submit on Enter
and lightweight registration checks on the previously untested Discard controls. Landing also closed nested-editor
precedence and Add host's arriving sign-in focus edge. The report's remaining notes don't justify follow-up: `Stop turn`
leaves typed answers editable rather than erasing them immediately; the omitted `Restart with` clear-prefill test
duplicates paths already covered by Reset and model/effort tests; and the three Clippy warnings are pre-existing and
unrelated.

#### What the user would still run into

- Intentionally cancelling after an approval detour takes an extra Tab back to Cancel. This is necessary: Farhelm cannot
  tell a deliberate Enter from a stray one meant for the approval card.
- Deliberately pressing Cancel in editors without a leave prompt (such as Credentials, Feedback, or Rename) still
  discards immediately, as decided separately. Small, since the press is intentional.
- Pressing `Stop turn` during a question can still lead the agent to withdraw the question later. Marking it destructive
  would avoid that; small, since it doesn't erase text itself.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I've typed an answer to an agent's question, tabbed to Stop turn while deciding whether to interrupt it, and then
handled an approval card. When I leave the card, focus lands back on Stop turn. One stray Enter stops the turn, causes
the agent to withdraw the question, and erases the answer I wrote — the same loss I'm already protected from on Skip,
Decline, and Cancel.

#### Decision

Treat Stop turn as a discarding control for approval-card returns whenever an agent question holds unsaved typing
(whether open or minimized), landing focus on a safe neutral stop where Enter neither stops the turn nor submits or
erases the draft. Keep deliberate Stop turn working without a new confirmation. Fix now alongside Q3; leave everything
else as landed.

#### Why

Member A and Member B are right that the delay between clicking Stop turn and the agent withdrawing the question makes
no difference to the user: Stop turn's own tooltip promises to "Stop the agent's turn and withdraw its questions," so
one stray Enter loses the typed answer and interrupts the turn. Inspecting `question_dock.rs` and `focus.rs` reveals one
important wiring detail: `STOP_TURN_ID` sits on the activity line outside `dock.frame` and remains visible when the
question is minimized. Simply marking it `.discards(true)` wouldn't match `dock.frame`'s `group.contains` check and
would fall through to `resting_place` — landing on Submit, a submitting answer field, or an unblocked prompt editor.
Routing its card-return fallback to `dock.frame` when open (or a neutral stop on the controls strip when minimized) is
still small and clean alongside Q3. Skip the redundant `Restart with` test.

#### What the user would still run into

- Deliberately stopping a turn or cancelling after an approval takes an extra Tab back to that button. Necessary,
  because Farhelm cannot distinguish a stray Enter from a deliberate one.
- Deliberate Cancel in editors without a leave prompt still discards immediately, and an Add host sign-in prompt
  arriving right after an approval takes a Tab to enter. Both are small and settled.

#### Doubts

None.

#### What changed

Changed from Option A to Option B. A and B rightly challenged the report's implementation-level "not immediate"
exclusion: to the user, Stop turn withdraws the question and destroys the draft on one stray Enter. Checking
`question_dock.rs` and `focus.rs` also showed `STOP_TURN_ID` lives outside `dock.frame` (and survives minimization), so
the fix needs explicit neutral-stop routing in both states.

Option: B Confidence: confident Limits: small
