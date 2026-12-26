# Follow-ups after protecting approval-card clicks and buttons

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of card-presses-hit-their-target
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Clicks on approval cards now leave keyboard focus where it was, moved or resized approval answer buttons briefly pause
and dim for 0.7 seconds so a click aimed at Deny does not hit Allow, and screen readers can no longer activate controls
covered by a dialog or scrolled out of view. Three follow-up questions came out of reviewing these changes:

1. **Short-window scrolling of the approval area and the 0.7-second answer pause:** Approval answer buttons pause for
   0.7 seconds whenever they move or change size, except when the approval area itself scrolls. In a window shorter than
   a single approval card, when another overlay closes or focus returns to an off-screen button inside the card, Farhelm
   itself scrolls the approval area to bring that button into view, moving Allow and Deny on screen without starting the
   0.7-second pause. The rule was broadened so any scrolling of the approval area is exempt, not only the user's own
   scrolling. Should Farhelm keep that broader exception or distinguish Farhelm's own automatic focus-recovery scroll so
   it starts the pause too?
2. **Keyboard scrolling of an approval card's long text when a dialog is open underneath:** When a focused approval card
   disappears, keyboard focus falls back to the closest remaining control on screen—which can be a destructive button
   like Delete in a dialog underneath. To prevent that, clicking an approval card's scrolling text box no longer moves
   keyboard focus into the card. As a side effect, while a dialog is open underneath, clicking the text box no longer
   lets a user scroll that text with keys like Page Down or arrow keys (the mouse wheel or trackpad still scrolls it,
   and Tab reaches it whenever no dialog is open). Should Farhelm leave clicks non-focusing, or allow keyboard scrolling
   after a click while keeping focus safe from the dialog underneath?
3. **Anything else needed now that these changes are in place:** Separately, another completed change already stops
   screen readers from moving focus _behind_ an open dialog, while still allowing them to reach approval cards _above_
   the dialog so those cards stay usable. Does anything else in these changes need a follow-up or fix?

## As the user

1. To hit the short-window scroll case, I would have to shrink Farhelm far below its normal minimum height so that even
   one approval card's fixed heading and buttons cannot fit, move keyboard focus into the card (since clicking never
   focuses it), scroll that focused control out of view, and click Deny at the exact instant another overlay closes or
   focus returns to that off-screen control and Farhelm shifts the buttons vertically. Meanwhile, if every automatic
   scroll paused the buttons, tabbing to an off-screen answer in a short window and pressing Enter right away would
   silently stall for 0.7 seconds.
2. I have a Delete confirmation dialog open when an approval card pops up above it with a long command. Because I
   already used my mouse or trackpad to click the card, I can scroll the command with the wheel or trackpad and know my
   keyboard stays safely on Cancel underneath. What actually blocks a keyboard-only user is not that clicks leave focus
   alone—it is that there is no keyboard shortcut to reach an approval card at all while a dialog is open.
3. I use a screen reader while a Delete confirmation dialog is open, with focus safely on Cancel. An approval card
   appears above the dialog, so I move screen-reader focus to Deny on the card (which remains allowed above the dialog)
   and press it—or the request expires before I answer. The card disappears, and instead of returning focus to Cancel
   where I left off, Farhelm picks whichever button in the dialog underneath sits closest on screen, which can be
   Delete. My next Enter destroys the session or sandbox.

## Decision

1. **Short-window scrolling of the approval area — tentative:** Recommendation: keep the broader scrolling exception and
   leave the behavior as is, without starting the 0.7-second pause for scrolling of the approval area itself (continuing
   to pause for layout changes, window resizes, and changes in the scrollable height of the approval area's content).
   Starting the pause on every automatic scroll was turned down because it would also freeze Allow and Deny for 0.7
   seconds whenever a keyboard user Tabs to an off-screen answer in a short window, while separating automatic
   focus-recovery scrolls from Tab scrolls adds extra complexity for a situation that requires an abnormally short
   window and several unlikely steps at once.
   - _Limits:_ In an abnormally short window (such as under a tiling window manager that overrides Farhelm's minimum
     window height), an automatic focus-recovery scroll can move approval buttons vertically under the pointer without a
     0.7-second pause (avoidable by distinguishing focus-recovery scrolls from user wheel and Tab scrolls; small because
     Farhelm's normal minimum height and the required sequence of events make it very unlikely in ordinary use).
2. **Keyboard scrolling of an approval card's long text over a dialog — confident:** Keep clicks anywhere on an approval
   card from moving keyboard focus, relying on the mouse wheel or trackpad while a dialog is open underneath and Tab
   when no dialog is open. Address keyboard-only reading and scrolling of approval cards over dialogs through a
   dedicated keyboard shortcut into approval cards (already planned separately) rather than by making clicks steal
   focus. (Making text-box clicks move focus was turned down because it breaks the simple rule that clicking a card
   never steals focus from a terminal or open dialog, makes pressing Escape stop closing the underlying dialog while
   focus sits on the card, and still would not help keyboard-only users who do not click.)
   - _Limits:_ While a dialog is open underneath an approval card, clicking the card's text and immediately pressing
     Page Down or arrow keys does not scroll it—affecting someone using a click device without a scroll wheel or
     trackpad, or trying to scroll a long horizontal line with arrow keys—until they close the dialog or a future
     approval shortcut is added (avoidable by letting clicks focus the text with a safe focus return, or by adding the
     approval shortcut; small because anyone who clicked already has a pointer over the text and closing the dialog
     restores Tab).
3. **Anything else needed — confident:** Plan a small follow-up so that whenever a focused control on an approval card
   disappears over an open dialog—whether focus got there through a screen reader or through a future keyboard shortcut,
   and whether the user answers the card, the request expires, or another approval replaces it—keyboard focus returns
   safely to the dialog's prior control (or its safe default answer if that control is gone or destructive) rather than
   picking whichever dialog button happens to sit closest on screen, and handle the underlying dialog closing first
   cleanly as well. Nothing else needs action beyond this follow-up.
   - _Limits:_ Returning to Cancel instead of a previously highlighted Delete button means a user who deliberately
     selected Delete before visiting the approval card has to select Delete again (avoidable by restoring the
     destructive selection, which would bring back the accidental-Delete risk; small). Two previously accepted minor
     limits remain: approval answers can briefly pause and dim for 0.7 seconds when no movement was noticeable
     (avoidable with finer tracking at the risk of missing real moves; small), and a screen-reader press on a
     scrolled-away control still does nothing instead of scrolling it into view first (avoidable by revealing eligible
     controls first; small and already accepted). Screen-reader behavior has been verified through automated tests
     rather than a live screen reader (avoidable with manual testing; small).

## Why

1. **Short-window approval scrolling:** A card expands to fill the viewport height before `region_scroll` activates, so
   the approval area scrolls as a whole only when the window is shorter than the card's fixed heading and answer bar
   (Farhelm's nominal minimum size is 720×560 px; the tests force this state with windows down to 48 px). Because commit
   `df1c9f9ef` stopped clicks on cards from taking focus, hitting an unintended scroll-under-click requires a sub-card
   window height, prior non-click focus on a card control, scrolling that control off-screen, and clicking Deny at the
   exact moment `focus::reveal_control` fires—and vertical motion only swaps Allow under Deny if the buttons wrapped
   onto multiple rows or the pointer sat vertically aligned with Allow. Every normal source of button movement (banners,
   refusal lines, wrapping headings, window resizes, and `scroll_range` changes) already restarts the pause in
   `bar_tracker` (`crates/gui/farhelm-gui/src/approvals/region.rs:247-277`). Pausing on every `focus::reveal_control`
   scroll would hurt keyboard users tabbing to an off-screen answer in short windows, and plumbing scroll-cause
   distinctions from `focus::reveal_control` into `bar_tracker` adds cross-module coupling for a contrived case.
2. **Click-to-focus on card text over a dialog:** Keeping one uniform invariant—a click anywhere on an approval card
   never moves keyboard focus (`OnPress::Keep` in `df1c9f9ef`, `R-EN4P4`)—protects both open dialogs and terminal input,
   and keeps Escape closing the underlying dialog rather than being swallowed by the card (`R-P1QYF`). Someone who
   clicked the text box already has a pointer over it to wheel- or trackpad-scroll, whereas keyboard-only users cannot
   click at all and are already blocked from reaching approval cards over a dialog. That wider keyboard gap is already
   tracked in `review_feedback_queue/no-shortcut-reaches-approval-cards.md`, which (paired with the safe focus return in
   Q6) solves keyboard reading and scrolling without breaking click predictability.
3. **Safe focus return when a focused approval card vanishes:** Inspecting
   `plans/queue/screen-readers-reach-controls.md` (complete, awaiting landing) and `focus::recover`
   (`crates/gui/farhelm-gui/src/focus.rs`) confirmed a real gap: the queued screen-reader plan blocks focus from
   escaping _behind_ an open dialog while deliberately keeping approval cards _above_ the dialog focusable
   (`layers::focus_is_where_dialogs_allow`). When that focused approval card then closes or expires, `focus::recover`
   has no dialog-specific safe return target and falls back to `closest_control`, which can land directly on
   Delete—recreating the destructive hazard `df1c9f9ef` closed for mouse clicks. Remembering a safe return target on the
   underlying dialog (building on the focus memory added by `screen-readers-reach-controls.md`, so this should follow
   after it lands) fixes the screen-reader hazard now and provides the exact safe return mechanism that
   `no-shortcut-reaches-approval-cards.md` will need. The other report notes (the dropped voice-shortcut finding `#6162`
   and brief conservative pauses) need no further work.

## Where the members differed

- **Q4:** In round 1, A and C chose Option A (keep the broader exception) while B chose Option B (start the pause on
  Farhelm's own focus-triggered scroll). In round 2, B moved to Option A as `unsure`, making the choice unanimous on
  Option A but tentative overall because B remained unsure whether the tallest possible real card could overflow the 560
  px minimum height and still saw a serious consequence if an automatic scroll ever moved Allow under the pointer. The
  best argument against leaving the exception as-is is that an accidental Allow is high-stakes and
  `focus::reveal_control` already knows when it initiates an automatic scroll.
- **Q5:** In round 1, A and C chose Option A (keep clicks non-focusing) while B chose Option B (allow focusing and
  scrolling card text over a dialog with a safe return). In round 2, after the chair verified that
  `review_feedback_queue/no-shortcut-reaches-approval-cards.md` already tracks a keyboard route into approval cards and
  after C emphasized preserving predictable Tab and Escape behavior, B moved to Option A, making it unanimous and
  confident. The best argument against Option A was that someone without a scroll wheel or trackpad who clicks a long
  command over an open dialog cannot immediately press Page Down.
- **Q6:** In round 1, A and C chose Option A (assuming the awaiting `screen-readers-reach-controls.md` plan covered the
  remaining screen-reader-over-dialog risk) while B chose Option B after spotting that focus placed on an approval card
  above a dialog still falls back to `closest_control` when the card disappears. In round 2, after the chair verified
  that `screen-readers-reach-controls.md` intentionally allows focus on approval cards above dialogs without adding a
  safe return target on disappearance, both A and C moved to Option B, making it unanimous and confident. Within Option
  B, A noted returning to a user's own prior selection (even Delete if the user had deliberately moved there), whereas B
  preferred returning to a safe control like Cancel rather than restoring a destructive selection.

## Members' answers

### Q4: A, first answer

#### As the user

I can't come up with a realistic situation. The window would have to be too short for even the card's fixed parts, such
as its heading and buttons. Keyboard focus would then have to return to an off-screen button just as I click Deny with
the mouse.

#### Decision

Leave it alone. Scrolling inside the approval area doesn't start the pause.

#### Why

- **It's even rarer than the brief suggests.** A card that doesn't fit first takes over the whole window height. The
  area scrolls as a whole only if that is still too short. Farhelm's smallest supported window is 720 by 560, while the
  tests force this state with windows as short as 48 pixels.
- **A wrong Allow is serious, but this needs several unlikely things at once.** The ordinary causes of a moving card,
  such as a line appearing above it or a resize, already start the pause.
- **The fix could hurt keyboard users.** Tab also makes Farhelm scroll a button into view. If that started the pause,
  tabbing to an answer and pressing Enter would do nothing at first. Avoiding that means telling several kinds of
  scrolling apart, which is subtle work for almost no benefit.
- **The current wording matches what Farhelm does.**

#### What the user would still run into

In an extremely short window, buttons could move under the mouse without a pause. Nothing fundamental requires it. A
typical user wouldn't meet it, because the app's minimum size normally prevents such a window.

#### Doubts

I didn't measure the tallest possible card. Some Linux window managers ignore minimum sizes. If a real card overflows a
560-pixel window, this deserves another look.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I still can't come up with a realistic situation. My window would have to be too short for a card's fixed parts even
after the card takes the whole window height. Focus would then have to return to an off-screen button just as I click.

#### Decision

Leave it alone. Scrolling inside the approval area doesn't start the pause.

#### Why

- **An ordinary small window isn't enough.** This state needs a window shorter than the card's heading, buttons and
  other fixed parts. The tests use windows as short as 48 pixels to reach it, while the supported minimum is 560.
- **Clicks on a card no longer give it focus.** So the card must first have been focused another way, its button must be
  out of view, and focus must return at the moment of the click.
- **The fix has a cost.** If every automatic scroll started the pause, tabbing to an answer and pressing Enter would do
  nothing at first. Telling those cases apart adds subtle logic for almost no benefit.

#### What the user would still run into

In such a window, the buttons could move under the mouse without a pause. Nothing fundamental requires it. Removing it
means telling focus recovery apart from Tab. A typical user wouldn't meet it.

#### Doubts

I didn't measure the tallest real card. If one can overflow a 560-pixel window, this deserves another look.

#### What changed

Nothing. Member B's best argument is that a wrong Allow is serious however rare it is. I agree that it deserves
scrutiny. But this takes several unlikely things at once in an unsupported window size, and B's own fix would make
keyboard users press Enter twice.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I have Farhelm in a small tiled window. I’ve scrolled through an approval and am reaching for Deny when Farhelm moves
the card to show a button that regained keyboard focus.

I would care very much if my click approved the request. I wouldn’t expect the protection to depend on which part of the
window moved.

#### Decision

Restart the 0.7-second pause when Farhelm scrolls the approval area to reveal a control. Keep deliberate scrolling
immediately usable and restore the narrower wording.

#### Why

The reason to exempt my scrolling is that I initiated the movement and know where I’m aiming. An unexpected jump during
focus recovery has the same problem as a layout change.

The circumstances are quite specific. The window must be exceptionally short, and a purely vertical shift is especially
dangerous when answers wrap across rows. But granting permission to an agent is a serious consequence.

The focus coordinator already performs the automatic scroll. It can distinguish that movement from ordinary scrolling
without trying to infer intent from the final button positions.

#### What the user would still run into

Someone tabbing to an off-screen answer and immediately pressing Enter may have to press it again. Removing that delay
would require distinguishing deliberate keyboard activation from a pointer click already in motion. That seems
unnecessary for this unusually short window, given the existing shared pause.

#### Doubts

I couldn't establish how frequently focus recovery moves an answer under the pointer. The consequence makes the
distinction worth preserving even if it happens seldom.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I can picture a small tiled window where I’m reading an approval and its buttons move unexpectedly. I would care
enormously about accidentally granting permission.

I have more difficulty picturing myself scrolling a previously focused control out of sight and then clicking another
answer just as Farhelm restores that focus.

#### Decision

Keep the existing scrolling exception. Continue pausing answers for layout changes, including changes in how far the
approval area can scroll.

#### Why

The window must be shorter than even the card’s fixed parts after the card has taken the entire window height. The
normal minimum height is 560 pixels.

Even then, the movement is vertical. For Deny to move away and an affirmative answer to take its place, the answers
generally need to wrap into multiple rows. Automatic focus recovery must also coincide with the click.

The proposed fix has a more predictable consequence in those same windows. Tabbing to an off-screen answer and
immediately pressing Enter would fail. Avoiding that requires distinguishing intentional keyboard navigation from other
focus restoration, in addition to distinguishing scrolling from layout changes.

#### What the user would still run into

An automatic scroll can move answers under the pointer without a pause. Distinguishing the causes of automatic scrolling
would remove this gap. The combination of window geometry, focus history and timing makes it very unlikely in ordinary
use.

#### Doubts

I haven’t established the tallest possible arrangement of fixed card content at the supported minimum window size.

#### What changed

I changed from B to A. The minimum window size and the distinction between deliberate Tab navigation and automatic
recovery make the tradeoff less favorable than I initially judged. The consequence remains serious.

Option: A Confidence: unsure Limits: small

### Q4: C, first answer

#### As the user

I would have to shrink my Farhelm window so short that it cannot fit a single approval card, Tab into the card to focus
a control (clicking never focuses it), scroll that control off-screen with the wheel, and then click Allow or Deny at
the exact instant something else returns focus to that off-screen control and scrolls the card vertically. I cannot see
myself realistically hitting this in normal use, and if Farhelm paused Allow/Deny every time keyboard navigation
scrolled the card into view in a short window, I would be annoyed by the delay after Tabbing to an answer.

#### Decision

Keep the broader exception and leave the behavior as landed, without starting the 0.7-second pause for scrolling of the
approval area itself.

#### Why

In `approvals/region.rs`, `bar_tracker` cleanly subtracts `region_scroll.offset()` (while still pausing if
`scroll_range` changes from a resize). Programmatic scrolling of `region_scroll` only occurs via `focus::reveal_control`
when `place.scrolls` is true (a window shorter than one card). Because commit `df1c9f9ef` stopped clicks on cards from
taking focus, hitting an unintended scroll-under-click requires four unlikely conditions at once: a sub-card window
height, explicit keyboard focus on a card control, scrolling that control off-screen, and clicking at the instant focus
recovers. Meanwhile, naively pausing on all `reveal_control` scrolls would wrongly freeze Allow/Deny for 0.7 seconds
whenever a keyboard user in a short window Tabs down to the answer bar, and distinguishing Tab-triggered reveals from
recovery-triggered reveals adds fragile cross-module coupling for a contrived edge case (principles 7 and 8).

#### What the user would still run into

In a window shorter than one approval card, if focus recovers to an off-screen card control at the exact moment I click,
the approval buttons move vertically without a 0.7-second pause. Nothing fundamental prevents distinguishing recovery
scrolls from wheel and Tab scrolls, so this is avoidable, but a typical user will not realistically encounter it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I would have to shrink Farhelm far below its normal minimum window height so that even a single approval card's fixed
header and answer bar cannot fit, explicitly Tab onto a card control (clicking never focuses a card), scroll that
control off-screen, and click with the mouse at the exact instant focus recovers to that off-screen control and shifts
the buttons vertically. Meanwhile, if Farhelm paused Allow and Deny whenever Tab scrolled the card to bring them into
view in a short window, keyboard answering there would hit an annoying 0.7-second freeze.

#### Decision

Keep the broader exception and leave the behavior as landed, without starting the 0.7-second pause for scrolling of the
approval area itself.

#### Why

A card first expands to use the full viewport height; `region_scroll` activates only when the window is shorter than
even the card's fixed parts (Farhelm's nominal minimum size is 720×560 px, though tiling window managers can force
smaller sizes). Because `df1c9f9ef` stopped clicks on cards from taking focus, an unexpected programmatic scroll under a
click requires four unlikely conditions at once—and vertical scrolling only puts Allow under a cursor aimed at Deny if
the pane is also narrow enough to wrap the buttons onto separate rows, or if the cursor was above/below Allow. Every
realistic cause of moving buttons (new banner above the terminal, refusal line, wrapping heading, window resize,
scroll-range clamping) already restarts the pause. Pausing on all `focus::reveal_control` scrolls would wrongly freeze
Allow/Deny when keyboard users Tab to answer in a short window, and distinguishing Tab reveals from recovery reveals
adds cross-module coupling for a contrived edge case (principles 7 and 8).

#### What the user would still run into

In an abnormally short window (such as under a tiling window manager overriding minimum size), focus recovery scrolling
the approval area moves the buttons vertically without a 0.7-second pause. Nothing fundamental prevents separating
recovery scrolls from wheel and Tab scrolls, so this is avoidable, but a typical user will not realistically encounter
it.

#### Doubts

None.

#### What changed

I held Option A. Member B makes the strongest case for B—an accidental Allow is serious—and notes that Linux tiling WMs
can shrink windows below 560 px. Even so, combining sub-card height, explicit keyboard focus on a card, scrolling it
off-screen, and clicking during a recovery jump is far too contrived to justify either penalizing keyboard Tab-to-answer
with a 0.7-second pause or coupling `focus::reveal_control` scroll causes into `bar_tracker`.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I have a Delete question open when an agent's request appears above it with a long command. I click the command to read
it and turn the wheel, which works. I might press Page Down out of habit and see nothing happen. I'd use the wheel, or
close the question first. I'd care far more about Enter never landing on Delete.

#### Decision

Leave it as it is. Clicking a card's text doesn't move the keyboard, and the mouse wheel scrolls the text.

#### Why

- **The lost ability needs a mouse anyway.** You had to click the text first, so the pointer is already over it and the
  wheel works.
- **What it prevents is worse.** The same click could leave the keyboard on Delete once the card closed.
- **It's predictable.** Clicking a card never moves the keyboard, wherever you click.
- **The real keyboard gap is wider.** Without a mouse, you can't reach a card at all while a dialog is open. That was
  true before this plan and is recorded in `no-shortcut-reaches-approval-cards.md`. A shortcut that moves focus to the
  card, and back safely, would also solve scrolling. A separate fix for scrolling would be the wrong place.

#### What the user would still run into

With a dialog open, the keyboard can't scroll the card's text after a click. Nothing fundamental requires it, and the
approval shortcut would remove it. A typical user would rarely notice, since the wheel works and closing the dialog
restores Tab.

#### Doubts

Someone who clicks with a device that can't scroll would be more affected. They can still close the dialog first.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

A request with a long command appears over my Delete question. I click the command and turn the wheel to read it. Page
Down doesn't work there, which I might notice once. Without a mouse, I couldn't reach the card at all, and that would
bother me much more.

#### Decision

Leave clicks as they are: they never move the keyboard, and the wheel scrolls the text. Give keyboard users a proper way
to reach cards through the item already recorded for that.

#### Why

- **Whoever clicked has a pointer already over the text**, so scrolling is at hand.
- **One rule is easy to trust.** Clicking a card never moves the keyboard, whether a dialog or a terminal is underneath.
- **Letting clicks take focus wouldn't help keyboard-only users.** They can't click. They need a shortcut that reaches
  the card, which `no-shortcut-reaches-approval-cards.md` asks for. Once it exists, the scroll keys work too.

#### What the user would still run into

With a dialog open, keys can't scroll the card's text after a click. Nothing fundamental requires that, and the shortcut
would remove it. Few people who click would be bothered.

#### Doubts

The recorded item hasn't been triaged. If it were rejected, keyboard-only users would still be unable to read or answer
a card over a dialog.

#### What changed

My answer didn't change. Member B is right that reading the whole command matters and that keyboard users are shut out.
That gap is older than this plan and needs a shortcut, not a change to what clicks do. Their point about returning focus
safely did persuade me, and I took it up in Q6.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I’m considering deleting a sandbox when an agent asks to run a long command. I click the command and press Page Down to
inspect the rest. Nothing in the command moves.

If I’m working entirely from the keyboard, I can’t even Tab into that command while the question underneath remains
open. I shouldn’t have to dismiss one decision to read another.

#### Decision

Let me deliberately focus and scroll an approval’s text while another dialog is open, including through a keyboard-only
route. When the card goes away, return focus safely to the underlying dialog without selecting a destructive answer.

#### Why

Reading the complete command is central to informed approval. The wheel is an inadequate substitute for a keyboard user.

The original problem was how Farhelm recovered focus after the card disappeared. Preventing the text from taking focus
closes one route to Delete, but also removes a useful interaction.

Give the card a way to remember where the user came from, with a safe fallback if that control disappears or was
destructive. Keep ordinary answer-button clicks from moving focus. Preserve the dialog’s normal Tab cycle and provide an
explicit keyboard route into the approval.

This is worth planning because expiry, switching requests and closing the underlying dialog all matter.

#### What the user would still run into

Returning to Cancel instead of a previously selected Delete would require deliberately selecting Delete again. Restoring
the destructive selection would remove that inconvenience, but reintroduce the risk. The extra navigation is minor.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I click a long command on an approval over a Delete question and press Page Down. I expect the command to scroll.
Instead, the keyboard is still in the question.

I can use the wheel, but when working entirely from the keyboard I need a way to read the approval without dismissing
the question or abandoning another unfinished dialog.

#### Decision

Keep card clicks from moving keyboard focus. Pursue the existing proposal for an explicit keyboard route into approvals,
including their scrolling text, with a safe return to the underlying dialog.

#### Why

Keeping pointer clicks consistent protects both the dialog’s selected answer and whatever I was typing in the terminal.
Making scrolling text an exception would also change where Tab and Escape act after a click.

A keyboard shortcut solves the wider problem. It gives someone without a mouse access to the approval and lets someone
alternating between mouse and keyboard deliberately choose where their keys go. It should cover horizontally scrolling
values as well as long commands.

The existing review finding is untriaged. I recommend accepting it, including safe focus recovery as part of that work.

#### What the user would still run into

Clicking text and immediately using the keyboard to scroll it would still fail. Allowing the click to focus the text
would remove that extra step. Most people who clicked can already scroll with their pointing device, and a shortcut
would provide an alternative.

#### Doubts

None.

#### What changed

I changed from B to A on click behavior. Member A identified the existing shortcut proposal, which addresses the
keyboard problem more completely. Member C persuaded me that preserving predictable Tab and Escape behavior after a
click is valuable.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I have a confirmation dialog (like Delete) or Settings open, and an approval card pops up over it with a long command or
prompt. Because I am already using my mouse or trackpad to interact with the card over the dialog, I scroll the long
text with the scroll wheel or trackpad, read it, and click Allow or Deny—knowing my keyboard focus stays safely on
Cancel in the dialog underneath. If I click the text box and press Down or Page Down, nothing scrolls in the card
because focus stayed in the dialog.

#### Decision

Leave this as it is: clicking an approval card's scrolling text leaves keyboard focus where it was, relying on
mouse-wheel or trackpad scrolling while a dialog is open underneath and Tab when no dialog is open.

#### Why

Keeping one uniform invariant—a mouse click anywhere on an approval card never steals keyboard focus
(`R-EN4P4`)—protects both open dialogs (focus cannot drift onto Delete) and normal terminal work (focus stays in the
main agent view per principle 3). Letting clicks on `ScrollBox` or `FactLine` take focus over a dialog would break that
invariant, make Escape stop closing the dialog while focused on the card (`R-P1QYF`), risk Tab landing on a different
dialog button, and require new per-layer focus-memory state in `layers.rs` and `focus.rs` (handling vanished controls
and nested layers). That complexity is not justified for someone who already has a pointer in hand to click the text box
and can scroll with a wheel or trackpad, or close the dialog first.

#### What the user would still run into

While a dialog is open underneath an approval card, someone without a scroll wheel or trackpad—or trying to scroll a
long horizontal value with arrow keys—cannot keyboard-scroll the card's text without first closing the dialog. Nothing
fundamental prevents remembering each dialog's last focused control so clicking the text could take focus safely, so
this is avoidable, but small given mouse-wheel/trackpad scrolling and Tab access whenever no dialog is open.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I have a Delete confirmation dialog or Settings open, and an approval card pops up over it with a long command. Because
I am already using my mouse or trackpad to interact with the card above the dialog, I scroll the command with the wheel
or trackpad, read it, and click Allow or Deny while my keyboard focus stays safely on Cancel underneath. If I instead
want to work purely from the keyboard while a dialog is open, clicking the text box would not help me anyway—what I
really need is a keyboard shortcut to jump into the approval card and back safely.

#### Decision

Leave clicking an approval card's scrolling text non-focusing, relying on mouse-wheel or trackpad scrolling while a
dialog is open underneath and Tab when no dialog is open. Solve keyboard-only reading and answering of approval cards
over dialogs through the open approval-shortcut work rather than by making mouse clicks steal focus.

#### Why

Keeping one uniform invariant—a mouse click anywhere on an approval card never moves keyboard focus (`R-EN4P4`)—is
predictable over both dialogs and terminals (principle 3), and keeps Escape working on the underlying dialog instead of
being swallowed by the card (`R-P1QYF`). Someone clicking the text box already has a pointer over it to wheel- or
trackpad-scroll. Member B's strongest concern—that a pure keyboard user cannot inspect a long command while a dialog is
open—is real, but click-to-focus doesn't solve it; `review_feedback_queue/no-shortcut-reaches-approval-cards.md` already
tracks the proper keyboard route into approval cards (which will pair with Q6's safe return target). Making text clicks
steal focus would fix the wrong place (principle 13).

#### What the user would still run into

While a dialog is open underneath an approval card, someone without a scroll wheel or trackpad—or trying to scroll a
long horizontal value with arrow keys—cannot keyboard-scroll the card's text after clicking it without closing the
dialog first. Nothing fundamental requires this, and the approval-card shortcut would resolve it for keyboard users; for
typical pointer users it is small.

#### Doubts

None.

#### What changed

I held Option A. Member B emphasizes that reading long commands by keyboard is essential for informed consent, which is
true—but Member A and the chair's verified reference to `no-shortcut-reaches-approval-cards.md` confirm that mouse-click
focusing is the wrong fix for keyboard-only users, while preserving a clean, uniform non-focusing click rule on approval
cards.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I click Deny as a card shifts, and the click is ignored for a moment instead of allowing something. I answer a card over
a Delete question, and Enter still does what it did before. That's what I'd want, and I can't think of an ordinary
situation this work leaves broken.

#### Decision

Nothing else needs to happen for this plan.

#### Why

- **The three original problems are fixed.** Clicks on cards leave the keyboard alone, moved answer buttons pause, and a
  screen reader's press on a covered control does nothing.
- **The remaining screen-reader problem is handled.** The finished plan awaiting landing keeps focus inside an open
  dialog.
- **The voice shortcut follow-up is settled.** Its finding was already dropped from the queue.
- **The missing keyboard route to cards is older than this work** and already recorded as high priority. It deserves its
  own plan, not a follow-up here.

#### What the user would still run into

- Answers are sometimes dimmed for 0.7 seconds though I noticed no movement, or in the Add host dialog when the card
  behind it moved. Nothing fundamental requires every one of these pauses. Removing them would take finer tracking and
  risk missing a real move. They're brief and visible, so few users would mind.
- Until the screen-reader plan lands, a screen reader can still move focus behind a dialog.

#### Doubts

Nobody has tried this with a real screen reader or by hand on a Mac. The tests send the same requests a screen reader
would, in a simulated window. I read the code and the reports and ran nothing.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I use a screen reader. A request appears over my "Delete sandbox?" question, whose focus rests on Cancel. I move to Deny
on the card and press it, and the card goes away. I expect to be back on Cancel. If I land on Delete sandbox, my next
Enter destroys everything in it.

#### Decision

Make a small follow-up. When a card that has keyboard focus goes away, focus returns to the control in the dialog that
had it before, however focus reached the card. If that control is gone, focus goes to the dialog's safe answer.

#### Why

- **The harm is the one this plan set out to prevent.** The mouse route is closed, but a screen reader can still put
  focus on a card. When the card disappears, Farhelm picks the closest control, which can be Delete.
- **The awaiting screen-reader plan doesn't cover it.** It deliberately allows focus on cards. It does add a memory of
  where focus was, which this could build on, so do this after it lands.
- **It will matter more later.** A keyboard shortcut to reach cards would send ordinary keyboard users down the same
  path. That work needs this first.

#### What the user would still run into

- If I had already moved to Delete myself, I'd return to Delete. That's where I put the focus, so it isn't a surprise.
- A screen reader's press on a scrolled-away control still does nothing. Scrolling it into view first would remove that.
  It's a small nuisance.
- Until this lands, the risk remains in this uncommon situation.

#### Doubts

I read the code and didn't try a real screen reader. It would usually announce the new control, which lowers the risk.
How often this happens is unknown.

#### What changed

I moved from A to B. I had assumed the awaiting plan settled the screen-reader problem. Member B showed that it leaves
this path open, and the code agrees. The situation is uncommon, but losing a whole sandbox is serious and the fix is
modest.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I use a screen reader to move to Deny on an approval over a sandbox deletion question. I answer the approval, or it
expires before I answer.

I expect the deletion question to remain safe. If my next Enter deletes the sandbox because the keyboard moved there
when the approval vanished, the protection has failed me.

#### Decision

Extend safe focus recovery to every way an approval control can receive focus, including a screen reader explicitly
selecting it. Cover this alongside Q5, even if keyboard scrolling is deferred.

#### Why

The new click behavior prevents the original mouse sequence. A screen reader can separately request focus on a card
control, however, and that is permitted even with a dialog open.

The forthcoming screen-reader plan deliberately preserves that exception. It repairs focus that escapes behind a dialog,
while disappearance of a legitimately focused card still goes through ordinary recovery. That recovery chooses the
closest control, which can be Delete.

Remembering a safe return destination solves both problems. Verify it with a real two-answer deletion question,
including an approval that expires without any press.

The other reported leftovers don’t warrant separate work. The voice-shortcut finding was settled, and the brief extra
pauses favor safety.

#### What the user would still run into

A screen-reader press on an obscured or scrolled-away control still does nothing. Automatically revealing eligible
controls could improve that, but silently activating something behind a dialog would be worse. The existing council
decision explicitly accepted this inconvenience.

#### Doubts

I verified the permitted focus path and recovery rule in the source. I couldn't reproduce the complete sequence with a
real screen reader.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

A Delete question is open with Cancel selected. I use my screen reader to focus Deny on an approval above it. The
approval expires, or I answer it.

I expect the keyboard to return somewhere safe. If Enter now deletes the sandbox because Delete happened to be closest
to the vanished card button, I could lose my work.

#### Decision

Make focus return safely whenever a focused approval control disappears, however focus reached it. Cover screen-reader
navigation now and use the same behavior for any future keyboard shortcut into approvals.

#### Why

The completed screen-reader work explicitly permits focus on an approval above a dialog. That is appropriate because the
approval remains usable.

The unresolved problem occurs afterward. Once the focused approval control disappears, ordinary recovery can choose the
nearest dialog control. The new protections against clicking covered controls and focusing the page behind a dialog do
not change that choice.

Remember the underlying dialog’s safe return destination, with a harmless fallback if it has disappeared. Test
answering, expiry and switching requests over a real deletion question. Also cover the underlying dialog closing first.

#### What the user would still run into

Someone who deliberately selected Delete before visiting the approval might need to select it again. Restoring that
selection would avoid the extra navigation at the cost of making an unexpected Enter dangerous.

A screen-reader press on a scrolled-away control still does nothing. Revealing it first could improve that separately.

#### Doubts

None.

#### What changed

I retain B. Both other members correctly describe the forthcoming protection against focus escaping behind a dialog. The
chair confirmed that focus on an approval is expressly allowed and its subsequent disappearance remains unprotected.
That distinction is decisive.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

Clicking anywhere on an approval card leaves my keyboard safely where it was (in my terminal or on Cancel in an open
dialog), approval buttons pause for 0.7 seconds whenever layout shifts move or resize them, and a screen reader pressing
a covered or scrolled-away control no longer accidentally activates whatever is drawn on top. Beyond Q4–Q5 and the
already-built fix keeping screen-reader focus inside open dialogs, everything behaves as expected.

#### Decision

Nothing else needs to happen beyond Q4–Q5.

#### Why

Auditing commits `df1c9f9ef`, `015086f96`, and `7406fed1a` confirms all interactive controls in `approvals/card.rs` and
`approvals/region.rs` (answers, both copy buttons, waiting headers, late-notice Dismiss, `LongText`, and `FactLine`)
keep focus on press, `bar_tracker` handles sub-pixel scroll snapping and short-window resize clamping cleanly, and the
GPUI patch in `vendor/gpui/src/window.rs` and `div.rs` checks `Hitbox::is_hovered_at` at the node's center before
synthesizing a click. The report's remaining items are already resolved or tracked: screen-reader focus escaping dialogs
is built in `plans/queue/screen-readers-reach-controls.md`, and the voice-shortcut review queue item was already dropped
in `#6162`.

#### What the user would still run into

Screen-reader presses were verified through GPUI's simulated accessibility events rather than a live screen reader, and
pressing a scrolled-away control with a screen reader does nothing instead of scrolling it into view first. Both are
avoidable, already accepted in prior council decisions, and small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I use a screen reader while a Delete confirmation dialog is open, with focus safely on Cancel. An approval card appears
above the dialog, so I move screen-reader focus to Deny on the card and activate it—or the request expires while I am
reading it. The card disappears, and instead of returning focus to Cancel where I left off, Farhelm moves focus to the
closest button in the dialog underneath, which can be Delete. My next Enter deletes the machine or session.

#### Decision

Plan a follow-up so that whenever keyboard or screen-reader focus leaves a disappearing approval card over an open
dialog, focus returns to a safe control in that dialog (such as the control that had focus before or the dialog's safe
starting control) rather than picking whichever button sits closest on screen.

#### Why

Inspecting `plans/queue/screen-readers-reach-controls.md` (PR 2) and `focus::recover` in
`crates/gui/farhelm-gui/src/focus.rs` confirms Member B's finding. The queued screen-reader plan blocks screen-reader
focus from escaping _behind_ an open dialog, while deliberately keeping approval cards _above_ the dialog focusable
(`layers::focus_is_where_dialogs_allow`). When a focused approval card then closes or expires, `focus::recover` has no
dialog-specific return target and calls `closest_control`, which can land directly on Delete—the exact hazard
`df1c9f9ef` prevented for mouse clicks. Fixing safe focus return from approval cards solves the root cause
(principle 13) for serious destructive harm (principle 9), covers screen readers immediately, and provides the exact
safe return path that `no-shortcut-reaches-approval-cards.md` will also need.

#### What the user would still run into

Screen-reader presses were tested through simulated accessibility events rather than a live screen reader, and a
screen-reader press on a scrolled-away control does nothing rather than scrolling it into view first. Both are
avoidable, already accepted in prior council decisions, and small.

#### Doubts

None.

#### What changed

I changed from Option A to Option B. In Round 1 I assumed `screen-readers-reach-controls.md` closed the remaining
screen-reader-over-dialog focus risk; Member B's check of the plan and `focus::recover` showed that focus legitimately
placed on an approval card above a Delete dialog still falls back to `closest_control` when the card vanishes, risking
an accidental Delete.

Option: B Confidence: confident Limits: small
