# Follow-ups after requiring a fresh click on confirmation questions

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of questions-need-a-fresh-click
- Commit: b13e90639aa833865f2b3c8af45a1d47fcafc23c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Double-clicking Launch, Delete session, Delete recipe, or a shell tab's close button (when confirmations are skipped)
can no longer accept a newly opened warning or close a second tab; releasing a held click after a question's words or a
settings switch changed underneath is ignored; and pressing Enter or Space on an out-of-view question button inside a
scrolling page or sidebar scrolls it into view first. Three follow-up questions came out of reviewing what landed:

1. **Double-click guard on agent permission requests:** Farhelm's own questions ignore the second click of a
   double-click, but agent permission requests rely only on a 0.4-second pause—shorter than macOS's default 0.5-second
   double-click interval (and slower accessibility settings). Should the double-click guard also cover agent permission
   requests (and agent form Submit, Decline, and Cancel buttons and approval cards)?
2. **Out-of-view Enter guard on standalone confirmation dialogs:** Questions inside scrolling pages require a confirming
   button to be visible before Enter or Space accepts it, whereas standalone dialogs do not have that check when the
   whole dialog scrolls. Should standalone dialogs get the same guard?
3. **Anything else needed now that this has landed:** Does anything else in what landed need a follow-up or fix?

## As the user

1. I double-click something in a chat (or double-click Next on an agent form) just as an agent permission request, form
   Submit button, or approval card appears under my pointer. If my second click lands 0.45 seconds later—still a normal
   double-click on a Mac—I would be alarmed if Farhelm approved a command or submitted an unread answer.
2. I open a standalone confirmation dialog (such as deleting sessions or removing a host) in a very short tiled window
   on Linux, or with a long wrapped title in the header, so the Confirm button scrolls below the bottom of the dialog.
   Pressing Enter while Confirm is off-screen should bring it into view first, just as it does in Trash.
3. Beyond those two items (and two follow-ups already fixed separately: refusing Enter when only a tiny edge of a button
   is visible, and preventing double-clicking a tab close button from opening two copies of the close question),
   clicking and confirming questions behaves predictably.

## Decision

1. **Double-click guard on agent requests — confident:** Fix this now as a direct follow-up so the second and later
   clicks of a double-click never answer an agent permission request, never press Submit, Decline, or Cancel on an agent
   form, and never answer an agent approval card—keeping the existing timed pauses and keeping form navigation buttons
   (Next, Back, Skip) fast.
   - _Limits:_ Deliberately clicking the same spot twice within the OS double-click interval (for example on two
     consecutive requests) ignores the second click and requires one more click; a click slower than the OS double-click
     interval still counts (both necessary: indistinguishable from an accidental double-click or a deliberate click
     respectively).
2. **Out-of-view Enter guard on standalone dialogs — tentative:** Recommend planning a small follow-up to give
   standalone confirmation dialogs the same out-of-view Enter and Space guard as in-page questions, including when Enter
   is pressed on the dialog itself while Confirm is scrolled out of view.
   - _Limits:_ A hidden confirming button will require one press to scroll into view and a second press to confirm
     (necessary: refusing blind confirmation is the point of the guard).
3. **Anything else — tentative:** Recommend no further work beyond items 1 and 2, leaving the sidebar session-row
   confirmation for replacing a session in unattended (YOLO) mode on its partial-visibility check and leaving
   outside-click dismissal of small pop-up confirmations anchored to buttons as it is.
   - _Limits:_ A confirmation anchored to a sidebar session row still accepts Enter when only part of its button is
     visible (avoidable by adding whole-button visibility tracking to the sidebar list; small because completely hidden
     buttons are blocked, focus starts on Cancel, and the maintainer explicitly accepted this difference). A second
     click beside a small pop-up confirmation closes it safely without answering (avoidable; small).

## Why

1. Approving an agent command or granting lasting permission is the highest-stakes click in Farhelm, and macOS's default
   500 ms double-click interval already exceeds `ASK_GUARD` (400 ms), while slower accessibility settings also exceed
   approval cards' 700 ms pause. No design work remains: `Button::first_click_only(true)` already exists from `#6120`,
   and enabling it in `direct_agent/view.rs` (`ask_bar`), `direct_agent/view/question_dock.rs` (`act_button_with`,
   excluding navigation buttons), and `approvals/card.rs` (`answer_button`) is a tiny, self-contained direct follow-up.
2. In `crates/gui/farhelm-gui/src/components/dialog.rs:501`, `DialogFrame`'s header uses `.flex_shrink_0()` with no
   max-height cap, so a long wrapped title/summary or a short Linux tiling window can make the whole dialog scroll and
   hide the footer buttons. Because `Prompt` already implements `in_view`, `note_in_view`, and `holds_back` and
   `DialogFrame` wraps the card in `focus::scroll_region`, extending the guard to `Shown::Centered` and `ask_inner`'s
   `main_action` is modest and makes confirmation safety consistent across presentations.
3. The two main leftovers from this report (`trailing-scrollable-question-drawn-bounds-clipping` and
   `second-press-on-tab-close-stacks-question`) already landed later on main (`#6593`, `#6337`). Reopening `#6593`'s
   deliberate sidebar partial-visibility exception for `SessionList::reveal_answer` adds complexity without a new
   hazard.

## Where the members differed

- **Q4:** All three agreed from round 1 on applying the double-click guard to agent permission requests, agent form
  Submit/Decline/Cancel, and approval cards; A initially preferred planning it (B) while B and C preferred fixing it
  directly (C). In round 2, A moved to C since every design detail is settled and the change only flips an existing
  button switch.
- **Q5:** In round 1, A chose Option A (ordinary windows keep dialog buttons visible), while B (unsure) and C chose
  Option B (plan a follow-up). In round 2, B became confident on Option B after verifying `DialogFrame`'s uncapped
  `.flex_shrink_0()` header, while A stayed on Option A—the best argument against B being that fixed session-question
  titles stay short and pushing buttons out of view takes either a ~250 px window or a multi-hundred-character host
  name.
- **Q6:** In round 1, A chose A, C chose C only to cover agent forms and approval cards, and B (unsure) chose B to
  revisit the sidebar row YOLO partial-visibility exception. In round 2, C moved to A once forms and approval cards were
  bundled into Q4, while B stayed unsure on B—the best argument against A being that the same pending YOLO question can
  move between a sidebar row and the open session while keeping its focused answer, changing what counts as consent
  depending on where it sits.

## Members' answers

### Q4: A, first answer

#### As the user

I double-click something in a chat, and a permission request appears under my pointer between the clicks. My second
click allows a command I never read. I'd be alarmed, and I'd never guess that it depended on a few hundredths of a
second.

It would be rare at normal settings. If I've set a slower double-click, the gap is much wider.

#### Decision

Plan a small follow-up: the second click of a double-click never answers an agent's request. Cover permission requests,
the buttons that submit or decline an agent's question form, and Farhelm's own approval cards.

#### Why

The maintainer already agreed that the second click of a double-click never answers a question. An agent's permission
request is the question where that matters most, and it's odd that it has the weaker protection.

It is rare, but the harm is an unread approval, possibly a standing one. The fix is also very simple: the shared button
already has this behavior as a switch, and these buttons don't turn it on. The existing pause stays, since it also
covers keys and single clicks already on their way.

Farhelm's approval cards wait 0.7 seconds, partly to absorb double-clicks, but a slower system setting outlasts that
too. One standard is better than three. It isn't urgent enough to skip planning.

#### What the user would still run into

- **Two quick deliberate clicks on successive requests may need another click.** This is necessary, because they look
  the same as a double-click.
- **A second click slower than my system's double-click setting still counts.** This is necessary, because it looks
  deliberate.

#### Doubts

Back and Next in question forms must keep accepting quick clicks, so the guard belongs only on buttons that send an
answer.

Option: B Confidence: confident Limits: necessary

### Q4: A, final answer

#### As the user

I double-click something in a chat, and a permission request appears under my pointer between the clicks. The second
click allows a command I never read. I'd be alarmed, and "you double-clicked slightly too slowly" would be no comfort.

#### Decision

Fix it now. The second click of a double-click never answers an agent's request. That covers permission requests,
Submit, Decline and Cancel on an agent's question form, and Farhelm's approval cards. The existing pauses stay.

#### Why

An unread approval is among the worst things a stray click can do, and a Mac's default double-click interval is longer
than the current pause. The maintainer already settled the principle for Farhelm's own questions.

Nothing is left to plan. All three of us agree on the behavior and on which buttons get it, and the shared button
already has the switch. The work is a few lines, tests, and the matching change to the written rules.

Back, Next and Skip in forms keep accepting quick clicks. C's example of double-clicking Next and hitting Submit is
covered, because Submit gets the guard.

#### What the user would still run into

- **Two quick deliberate clicks on successive requests may need another click.** This is necessary, because they look
  the same as a double-click.
- **A second click slower than my system's double-click setting still counts.** This is necessary, because it looks
  deliberate.

#### Doubts

None.

#### What changed

I moved from B to C. I had said that it wasn't urgent enough to skip planning. But planning is useful when something is
undecided, and nothing is. Waiting would only leave a known way to approve something unread.

Option: C Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I double-click something in a conversation just as the agent asks permission to run a command. The second click lands on
Allow.

I'd be alarmed to discover that Farhelm treated that as my approval. I'd be especially unhappy if I'd adjusted my Mac's
double-click speed because I need more time between clicks.

#### Decision

Fix this now. Ignore the second and subsequent clicks of a double-click on agent permission answers, keeping the
existing pause. Apply the same rule to irreversible answers on agent forms and approval cards.

#### Why

The maintainer already agreed that the second half of a double-click should never answer a question. An agent asking
permission is one of the strongest reasons for that rule.

The pause and the double-click check serve different purposes. The pause catches a click already on its way when the
request appears. The double-click check recognizes that two presses belong to the same gesture, however slowly the
platform allows them to arrive.

Farhelm already has a reusable button check that stops the later press before it takes focus. The agent's permission
buttons currently check timing, visibility and whether the press began on the same request, but omit that check. Agent
forms and the separate approval cards have similar timing protections.

#### What the user would still run into

Someone deliberately answering two successive requests quickly in the same spot might have to click again. The platform
reports that gesture exactly like an accidental double-click. Separate clicks and fresh keyboard answers should continue
to work under the existing pauses.

#### Doubts

None. Even a relatively uncommon accidental approval justifies this small change.

Option: C Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I double-click an answer just as another permission request replaces it. The second click approves a command I haven't
read. I'd be particularly frustrated if this happened because I'd configured my Mac to recognize slower double-clicks.

#### Decision

Fix this now. Ignore later clicks of a double-click on agent permission answers, form Submit, Decline and Cancel, and
approval-card answers. Keep the existing pauses and ordinary form navigation.

#### Why

An unintended approval can authorize an action immediately or grant lasting permission. The maintainer has already
agreed that a double-click should never answer a new question.

The existing pauses protect against single clicks already on their way and against premature keyboard answers. They
cannot cover every double-click interval. The shared button already provides the additional protection, including
preventing an ignored press from moving keyboard focus.

The affected buttons are identifiable, the desired behavior is settled, and no new timing policy or interaction state is
needed. That makes this suitable for a direct follow-up with focused tests.

#### What the user would still run into

Someone deliberately answering consecutive requests in the same spot within the double-click interval may need another
click. A second click outside that interval can still answer. Farhelm cannot reliably distinguish either gesture from
its opposite intention.

#### Doubts

None.

#### What changed

A's argument for planning rests on the low frequency of the accident. I still favor fixing it directly because the
consequence is serious and the existing mechanism makes the scope unusually clear. C's distinction between irreversible
answers and ordinary form navigation is worth preserving.

Option: C Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I'm in a chat session with an agent and double-click something near the bottom of the pane, or double-click an answer on
one permission request when a second request replaces it in the same spot. If my second click arrives 0.45 seconds after
the first—still a normal double-click under macOS's default 0.5-second interval, or any slower double-click setting—the
0.4-second pause has just ended and my stray second click approves an agent command I never meant to click.

#### Decision

Fix this now as a direct follow-up so the second click of a double-click never answers an agent permission request, even
when it arrives after the 0.4-second pause.

#### Why

Approving an agent command—or clicking "Allow always"—is one of the highest-stakes actions in Farhelm, and macOS's
default double-click interval (500 ms) is longer than `ASK_GUARD` (400 ms). Farhelm's own confirmation questions already
reject later clicks of a double-click, so leaving agent permission requests open to slow double-clicks is an arbitrary
gap in the same safety rule.

The fix is trivial and uses the mechanism that just landed: `ask_bar` in `direct_agent/view.rs` already builds each
option with `Button::new(...)`, so adding `.first_click_only(true)` (and ignoring `click_count > 1` in `option_pressed`)
takes a couple of lines, requires no new state, and also stops a stray double-click from moving focus onto an option
button on Linux.

#### What the user would still run into

- Deliberately clicking the exact same spot twice inside the OS double-click interval (for example, answering two
  consecutive requests 0.45 seconds apart without moving the pointer) ignores the second click and requires one more
  click. Necessary: Farhelm cannot distinguish that from an accidental slow double-click.
- A second click slower than the OS double-click interval still counts. Necessary: it is indistinguishable from an
  intentional fresh click.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q4: C, final answer

#### As the user

I'm in a chat session and double-click near the bottom of the pane—or double-click Next/Review on an agent form, or an
answer on one request—just as an agent permission request, form Submit button, or approval card appears under my
pointer. If my second click lands at 0.45 seconds (still inside macOS's default 0.5-second double-click interval, or
wider under accessibility settings), the 0.4-second pause has already ended and my stray second click approves an agent
command or submits an unread answer.

#### Decision

Fix this now as a direct follow-up so the second and later clicks of a double-click never answer an agent permission
request, never press Submit, Decline, or Cancel on an agent form, and never answer an agent approval card—keeping the
existing timed pauses and keeping form navigation buttons like Next and Back fast.

#### Why

All three council members agree on the exact behavior and scope: the maintainer's rule ("the second half of a
double-click never answers a question") matters most on agent permissions and irreversible answers, and `ASK_GUARD` (400
ms) is shorter than macOS's default double-click window (500 ms), while slower accessibility settings can also beat
approval cards' 700 ms pause.

Fixing it directly (Option C) beats queueing a separate plan (Option B) because there is zero design ambiguity left:
`Button::first_click_only(true)` just landed, and enabling it in `direct_agent/view.rs` (`ask_bar`),
`direct_agent/view/question_dock.rs` (`act_button_with`, leaving `go` buttons untouched), and `approvals/card.rs`
(`answer_button`)—plus rejecting `click_count > 1` in `option_pressed`/`act_pressed`—is a tiny, self-contained direct
follow-up.

#### What the user would still run into

- Deliberately clicking the same spot twice inside the OS double-click interval (such as answering two back-to-back
  requests 0.45 seconds apart without moving the pointer) ignores the second click and takes one more click. Necessary:
  indistinguishable from an accidental double-click.
- A second click slower than the OS double-click interval still counts. Necessary: indistinguishable from a deliberate
  click.

#### Doubts

None.

#### What changed

Held Option C, `confident`, and `Limits: necessary`, and expanded the Decision to explicitly bundle agent form
Submit/Decline/Cancel buttons and approval card answer buttons alongside agent permission requests (matching Members A
and B on scope). Member A's case for Option B is that this isn't urgent enough to skip planning, but since every design
detail is already settled and the change only flips an existing button guard in three places, a direct follow-up avoids
unnecessary planning overhead on a high-stakes approval gap.

Option: C Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I open a delete question in its own dialog, and the window is so short that even the title and buttons don't fit. I move
to Delete, scroll it out of sight, and press Enter. I can't picture doing this in real work. Farhelm doesn't let me make
the window that short, and moving to a button scrolls it into view.

#### Decision

Leave it. Dialog questions keep their buttons on screen at every window size Farhelm supports.

#### Why

The brief makes this sound more common than it is. A window shorter than the dialog isn't enough, because the text in
the middle shrinks and scrolls first while the buttons stay put. The buttons can move only when the title, about three
lines of text and the buttons no longer fit together. That normally takes a window far shorter than Farhelm's 560-pixel
minimum.

The questions inside pages were different. Their buttons could scroll away in an ordinary window, so they deserved the
guard.

Adding it here would be modest work, but it would add another condition to every confirmation for a situation users can
hardly reach.

#### What the user would still run into

- **In a window forced below the minimum, Enter could confirm a button I had scrolled away from.** Some Linux tiling
  desktops may ignore the minimum. This isn't fundamental: removing it means extending the in-page check to dialogs. A
  typical user wouldn't meet it, because it takes an extremely short window, a chosen answer, and scrolling away from it
  before pressing Enter.

#### Doubts

I worked this out from the layout code and didn't measure every dialog. One with an unusually tall title or many wrapped
buttons could need more height. If any dialog's buttons can leave view at 720 by 560, I'd switch to B.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I'd have to open a delete or removal question, select its confirming button, scroll that button out of sight, and press
Enter. In an ordinary Farhelm window the buttons don't scroll away, so I can't do this. In a sliver of a window I might,
but I couldn't get real work done there anyway.

#### Decision

Leave it. Dialog questions already keep their buttons on screen in windows people can use.

#### Why

It's true that the header has no height limit, so I checked what goes in it. Questions about stopping, deleting or
replacing a session have short, fixed titles. The session's name is in the part that scrolls, so a long one can't push
the buttons away.

Host questions do put the host's name in the title. An existing test uses a name of about 140 characters in a 900 by 600
window, and both buttons stay visible. By my estimate, it would take several hundred characters to push them out at the
minimum window size.

With ordinary text, a tiled window would have to be roughly 250 pixels tall or less, well under half the minimum. Being
merely "below 560" isn't enough.

The fix is modest but not free. It adds a condition to every confirmation, including Enter pressed on the dialog itself,
and in a very short window it must not make confirming by keyboard impossible.

#### What the user would still run into

- **In an extremely short window, or with an absurdly long host name, Enter could confirm a button I scrolled away
  from.** This is avoidable by extending the in-page check to dialogs. It is small, because it also takes selecting the
  answer and then scrolling away from it.

#### Doubts

The 250 pixels and the name length are my estimates from the layout, not measurements. A real dialog that overflows at
720 by 560 would change my answer to B.

#### What changed

The layout fact made me check the titles, and that strengthened my view. The best opposing argument is that equal
consequences deserve equal protection. I'd agree if users could reach this, but B couldn't find a realistic case either.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I'm reviewing a confirmation in a small window. I scroll back to read the warning, leaving the selected answer somewhere
below the visible area. I press Enter expecting to get back to the choice.

I'd be surprised if that committed me to an action whose button I couldn't see. I can't readily picture this happening
with an ordinary short confirmation in Farhelm's normal window sizes.

#### Decision

Plan a follow-up to make Enter or Space reveal a hidden confirming answer before accepting it in standalone dialogs too.
Keep Escape available to cancel.

#### Why

The same consequence deserves the same protection regardless of where the question appears. The shared dialog frame
already supports scrolling the entire dialog when its fixed parts cannot fit. The shared question code already knows how
to check that an answer has actually appeared in full.

The urgency is lower than the brief might suggest. Farhelm requests a minimum window of 720 by 560 logical pixels. The
existing test demonstrating whole-dialog scrolling uses a window only 160 pixels high. Long body text normally scrolls
independently.

The follow-up should establish which real questions can overflow at supported sizes and cover Enter on the dialog
itself, which can invoke its main action independently of the focused button.

#### What the user would still run into

A hidden answer would require another press after it became visible. Visible answers should continue working
immediately. The extra press is the point of requiring the user to see the choice.

#### Doubts

I couldn't establish a realistic overflowing standalone confirmation at the supported minimum size. That makes leaving
this alone a reasonable alternative if the shared protection proves complicated.

Option: B Confidence: unsure Limits: necessary

### Q5: B, final answer

#### As the user

I open a confirmation with a long heading and scroll back to read it. The selected answer disappears below the bottom of
the dialog. I press Enter without realizing that it would immediately confirm the action.

I'd expect the same protection I get when reviewing a question in Trash.

#### Decision

Plan a follow-up so Enter or Space reveals a hidden confirming answer before accepting it. Cover Enter when the dialog
itself has focus too.

#### Why

Ordinary dialogs keep their answers visible because the body scrolls first. That makes this less urgent than the
permission-request problem.

The verified layout establishes that the window minimum doesn't guarantee visible answers. The heading can grow without
a height cap, and the whole dialog scrolls once its fixed parts no longer fit. A forced short window can produce the
same result.

The shared question already tracks whether individual answers have appeared in full, and the whole dialog already has a
scrolling region. Extending that protection is reasonable given what some confirmations authorize. Enter on the dialog
itself needs the same check because it can invoke the main action independently of a focused button.

#### What the user would still run into

A hidden confirming answer takes another press after it comes into view. A visible answer works immediately. Escape
remains available to cancel.

#### Doubts

I still expect this to be uncommon. That affects priority more than the decision.

#### What changed

A's strongest argument was the minimum window height. The uncapped heading establishes why that minimum alone cannot
settle the question. I'm now confident that extending the existing protection is worthwhile.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

I tile Farhelm into a short window on Linux, or open a confirmation dialog whose session title or host name wraps into
many lines in the header, so the Confirm and Cancel buttons sit below the bottom of the dialog and scroll out of view.
If I scroll up to read the details and press Enter—expecting to inspect or not realizing Confirm is focused
off-screen—Farhelm immediately runs a permanent delete or host removal whose button I couldn't even see, even though
questions inside scrolling pages now scroll the button into view first.

#### Decision

Plan a follow-up to give standalone confirmation dialogs the same out-of-view Enter and Space guard as inline questions,
including when Enter is pressed on the dialog itself while Confirm is scrolled out of view.

#### Why

While `MIN_WINDOW_SIZE` (720×560) keeps ordinary standalone dialogs fitting on macOS, tiling window managers on Linux
can make windows much shorter, and `DialogFrame`'s `header` has `flex_shrink_0()` with no max height
(`components/dialog.rs`), so a long wrapped host name or session title in a confirmation's title or summary can push the
footer below the dialog's scroll fold even at normal window sizes. Standalone dialogs guard irreversible actions like
bulk Delete, Remove host, and Forget host.

The fix is very small because the machinery already exists: `Prompt` already allocates `self.in_view` and implements
`note_in_view` and `holds_back` (`prompt.rs`), and `DialogFrame` already wraps the whole card in `focus::scroll_region`.
Reusing `inline`'s capture listener and `note_in_view` canvas for `Shown::Centered` (plus checking `holds_back` in
`ask_inner`'s `main_action`) closes the inconsistency cleanly. Because the trigger is rarer than Q4 and pre-existing, a
small follow-up plan is the right pace.

#### What the user would still run into

- When a standalone dialog's Confirm button is scrolled out of view, the first Enter or Space scrolls it into view and a
  second press confirms. Necessary: that is the point of refusing blind confirmation.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: C, final answer

#### As the user

I open a standalone confirmation dialog—such as deleting sessions, removing a host, or forgetting a sandbox—in a short
tiled window on Linux, or for a session or host whose long name wraps into many lines in the dialog header. The Confirm
and Cancel buttons sit below the visible area of the dialog. If I scroll up to read the details and press Enter without
realizing Confirm is off-screen, Farhelm immediately runs the irreversible action whose button I couldn't see, even
though questions drawn inside pages now scroll the hidden button into view first.

#### Decision

Plan a follow-up to give standalone confirmation dialogs the same out-of-view Enter and Space guard as in-page
questions, including when Enter is pressed on the dialog itself while the confirming button is scrolled out of view.

#### Why

Even at Farhelm's supported 720×560 minimum window size, `DialogFrame`'s header uses `.flex_shrink_0()` with no
max-height cap (`components/dialog.rs:501`), so a confirmation dialog with a long wrapped title or summary can push the
footer buttons past the dialog's scroll fold—and Linux tiling window managers can also size windows below 560 pixels.
Standalone dialogs protect Farhelm's most destructive actions.

Because `Prompt` already allocates `self.in_view` and implements `note_in_view` and `holds_back` (`prompt.rs`), and
`DialogFrame` already wraps the card in `focus::scroll_region`, extending the existing in-page guard to
`Shown::Centered` and checking `holds_back` in `ask_inner`'s `main_action` is small and keeps confirmation safety
uniform across presentations. Since the trigger is pre-existing and rarer than Q4, planning a small follow-up is the
right pace.

#### What the user would still run into

- When a standalone dialog's confirming button is scrolled out of view, the first Enter or Space scrolls it into view
  and a second press confirms. Necessary: refusing blind confirmation is the point of the guard.

#### Doubts

None.

#### What changed

Held Option B, `confident`, and `Limits: necessary`. Member A's argument for Option A rested on the assumption that
standalone dialog buttons stay visible at every 720×560 window and explicitly noted A would switch to B if any dialog's
buttons can leave view at 720×560. The chair's verified layout fact—`DialogFrame`'s un-capped `.flex_shrink_0()`
header—confirms that long wrapped titles or summaries can push buttons out of view even at supported sizes, reinforcing
Option B.

Option: B Confidence: confident Limits: necessary

### Q6: A, first answer

#### As the user

I double-click Launch, and the warning stays up for me to read. I double-click a tab's close button, and only that tab
closes. In Trash, Enter shows me the hidden Delete button before it will delete anything. Slower separate clicks still
work. I can't think of an everyday action nearby that would still surprise me.

#### Decision

Nothing else needs to happen beyond the follow-up in Q4.

#### Why

The accidents the plan set out to stop are covered, and its two most noticeable leftovers have since been fixed: barely
visible buttons accepting Enter, and duplicate tab-close questions.

The guard sits in the shared question buttons, so new confirmation questions get it automatically. That fixes the
pattern, not just the reported cases. Agent requests are the exception because they use their own buttons, and Q4 covers
them.

#### What the user would still run into

- **Two very quick deliberate clicks on an answer may need another click.** This is necessary, because they look like a
  double-click.
- **A second click beside a small attached question closes it.** This could be avoided by ignoring that click too. It is
  small, because nothing is answered and I can ask again.
- **A question on a session's row accepts Enter while its button is only partly visible.** Pages now need the whole
  button. This could be avoided by giving the sidebar the same check. It is small, because part of the button is on
  screen, and the change that tightened the page check says the maintainer chose this difference.

#### Doubts

None of this has been tried on a real Mac, where late mouse releases are reported differently. A test imitates that
case.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I double-click Launch, and the warning waits for me. I double-click a tab's close button, and one tab closes. When a
sidebar question asks about YOLO mode, it starts on Cancel. To confirm with only part of the button showing, I must have
moved to that answer myself and then scrolled. I'd still see part of it, so I wouldn't feel tricked.

#### Decision

Nothing else needs to happen beyond Q4, which covers agent forms and approval cards as well as permission requests.

#### Why

C's proposal is the same work as Q4, so it needs no second item.

B's proposal asks the maintainer to reverse a choice made on 2026-12-24. The written rule already says that the same
question can be held to a stricter check in another place, and calls that an accepted difference. That the question can
move between the two places is therefore a consequence of the choice, not new information.

The serious case is already handled: if the button is completely out of view, Enter only brings it back. Requiring the
whole button would mean a second version of the check, because the sidebar does its own scrolling.

#### What the user would still run into

- **A sidebar question accepts Enter while its button is only partly visible.** This is avoidable by giving the sidebar
  the stricter check. It is small, because I chose that answer and can still see part of it.
- **A second click beside a small attached question closes it.** This is avoidable by ignoring that click. It is small,
  because nothing is answered and I can ask again.

#### Doubts

One sidebar answer permanently stops Farhelm asking about YOLO on that host. If the maintainer didn't have that answer
in mind, B's point is stronger than I've allowed.

#### What changed

My choice is the same. B made me look at the sidebar question more closely, and its lasting answer is the best reason to
reconsider. It isn't enough to reopen such a recent, specific decision without anyone having hit the problem.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I choose Replace on a session and Farhelm asks whether to start the replacement in YOLO mode. I move to an answer, then
scroll the sidebar to check which session I'm dealing with.

If I can see only the edge of the selected button, I'd want Enter to bring it back into view. One of the choices also
stops Farhelm asking about future YOLO launches on that host. I care which one I've selected.

#### Decision

Revisit the sidebar exception and plan to require the whole confirming answer to be visible there too. Leave ordinary
outside-click dismissal and the other landed behavior alone.

#### Why

The later fix for partially visible answers deliberately excludes questions on session rows.
`SessionList::reveal_answer` still considers any intersection with the visible list sufficient.

The maintainer explicitly chose to leave those rows alone. The reason I'd revisit that choice is that the same pending
YOLO question can now move between a sidebar row and the open session, keeping its focused answer. In the open session
it gets the stronger protection. There's no user-visible reason why moving the question should change what counts as
consent.

The sidebar manages its own scrolling, so this requires additional work to check and reveal the individual answer and
wait until it has appeared. The possible consequences justify that work.

#### What the user would still run into

A partially hidden answer would take another press. Cancel should remain easy to reach. Clicking outside a small
attached question can still dismiss it without authorizing anything, which is ordinary behavior.

#### Doubts

The maintainer made a specific decision about this exception. I'd ask them to reconsider it given the same question can
change locations, especially since it offers lasting permission changes.

Option: B Confidence: unsure Limits: necessary

### Q6: B, final answer

#### As the user

I choose Replace on a session, move to an answer about starting in YOLO mode, then scroll the sidebar to check which
session I'm replacing. Only the edge of the selected button remains visible.

I'd want to see that button before Enter acts. There's a meaningful difference between starting once and stopping future
warnings on that host.

#### Decision

Plan a follow-up to reconsider the sidebar exception and require the whole confirming answer to be visible there too.
The agent forms and approval cards belong in Q4.

#### Why

The later visibility fix deliberately leaves the session list's separate check in place. Even a tiny intersection with
the visible list is sufficient.

The maintainer explicitly accepted this difference. My reason for reconsidering it is that the same pending YOLO
question can move between a session row and the open session while retaining its focused answer. Its protection then
depends on where Farhelm happens to display it.

The sidebar would need to check the individual answer's full visibility and wait for the revealed answer to appear on
screen. That is additional work, but it would protect a choice that can change future permissions.

#### What the user would still run into

A partially hidden confirming answer would require another press. Clicking beside an attached question could still
dismiss it without answering. Preventing that would require changing ordinary outside-click dismissal, with little
benefit because the question can be reopened.

#### Doubts

The question starts on Cancel, so the user must first move to a consequential answer. The maintainer may reasonably
consider that sufficient.

#### What changed

C's remaining proposals are covered by Q4. A correctly points out that the sidebar exception was deliberate. I still
favor reconsidering it because a visible edge can contain none of the button's wording, and the same question can
receive stronger protection elsewhere.

Option: B Confidence: unsure Limits: small

### Q6: C, first answer

#### As the user

In an agent's multi-step question form, I double-click Next or Review out of habit; Submit appears in the exact same
bottom-right corner, and if my second click lands at 0.45 seconds (within macOS's default 0.5-second double-click
window), it submits the form before I review it. Similarly, if an agent form or an agent approval card pops up under a
slow double-click, the second click can answer it unread—whereas Farhelm's own confirmation questions now ignore the
second click of a double-click.

#### Decision

Fix this now alongside Q4 by applying the same double-click guard to agent form Submit, Decline, and Cancel buttons and
to agent approval card answer buttons, so every consequential question, form, and approval surface in Farhelm follows
one consistent rule.

#### Why

All six items in `questions-need-a-fresh-click` landed cleanly, and its two main leftovers (partial-button clipping on
Enter and duplicate tab-close questions) are already fixed on main (`44fde9ca6`, `a137f2c39`). The remaining
inconsistency is that `Button::first_click_only(true)` protects Farhelm's own prompts (`prompt.rs`), while the other two
`Button`-based irreversible answer surfaces—`act_button_with` in `direct_agent/view/question_dock.rs`
(Submit/Decline/Cancel, guarded only by the 400 ms `ASK_GUARD`, shorter than macOS's 500 ms default double-click) and
`answer_button` in `approvals/card.rs` (700 ms pause, still beaten by slower accessibility double-click settings)—were
left without it.

Adding `.first_click_only(true)` to those two builders (and checking `click_count <= 1` in `act_pressed`) is a few lines
in the same direct follow-up as Q4, leaves form stepping buttons (`Next`/`Back`/`Skip`) untouched so fast navigation
still works, and completes the pattern across the whole app.

#### What the user would still run into

- Deliberately clicking the same Submit, Decline, Cancel, Allow, or Deny spot twice inside the OS double-click interval
  ignores the second click and takes one more click, while a click slower than double-click still counts. Necessary:
  indistinguishable from an accidental double-click or a deliberate click respectively.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q6: C, final answer

#### As the user

Double-clicking Launch, Delete, or a tab's close button now behaves safely, held clicks across changed questions or
switches are ignored, and out-of-view Enter in scrolling pages reveals the button first—with partial-button clipping and
duplicate tab-close questions already fixed since. Once Q4 adds the double-click guard to agent permission requests,
agent form submissions, and approval cards, and Q5 covers standalone dialogs, I can't think of an everyday action left
behind here that would still surprise me.

#### Decision

Nothing else needs to happen for `questions-need-a-fresh-click` beyond Q4 and Q5. Leave the sidebar session-row YOLO
question's partial-visibility rule and outside-click dismissal of small attached questions as they are.

#### Why

With agent form Submit/Decline/Cancel and approval cards folded into Q4, the only remaining proposal is Member B's
suggestion to revisit the sidebar row YOLO question's weaker partial-visibility check (`SessionList::reveal_answer`
checking `answer.intersects(&view)` rather than full-button visibility).

The maintainer explicitly chose to keep that difference in `#6593`
(`spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md`) because the virtualized session list manages its own
scrolling outside `focus::scroll_region`. Even though the same YOLO question can move between a row and the open
session's header, it starts on Cancel, blocks Enter when wholly out of view, and calls `reveal_again`
(`replace_yolo.rs`) to scroll back into view when moving back to its row while focused. Reopening a day-old maintainer
decision for the remaining sliver-visible case adds complexity without a new hazard.

#### What the user would still run into

- **A second click beside a small attached question closes it.** Avoidable by ignoring outside double-clicks, but
  `small`: it cancels safely without answering, and clicking the anchor button itself does not close it.
- **A sidebar row YOLO question accepts Enter when only part of its button is visible.** Avoidable by adding per-answer
  whole-bounds and presentation tracking to the virtualized sidebar list, but `small`: completely hidden buttons are
  already blocked, focus starts on Cancel, and the maintainer accepted this tradeoff.
- **Rapid deliberate consecutive clicks inside double-click speed need another click.** Necessary.

#### Doubts

None of this plan's macOS click-release paths have been verified on real Mac hardware yet; tests imitate those events on
Linux.

#### What changed

Changed from Option C to Option A and `Limits: small`. My Round 1 Option C was solely to cover agent form
Submit/Decline/Cancel and approval card buttons, which all three members now fold into Q4. On the remaining
disagreement—Member B's Option B to revisit the sidebar row partial-visibility exception—the existing protections
(starts on Cancel, blocks fully hidden buttons, re-reveals on row return) and the maintainer's explicit decision in
`#6593` outweigh the consistency argument.

Option: A Confidence: confident Limits: small
