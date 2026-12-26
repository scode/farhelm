# Follow-ups after the compact prompt redesign in Farhelm's agent interface

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of direct-agent-compact-prompt
- Commit: b13e90639aa833865f2b3c8af45a1d47fcafc23c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Short conversations in Farhelm's own agent interface now sit directly above the prompt, with labeled Model, Effort, and
Permissions settings joined to the draft by a green line and steady green block caret, and no visible idle Ready line.
Three follow-up questions came out of reviewing what landed:

1. **Slash command menu click pause:** Because the idle Ready line is gone, starting or ending a turn shifts an open
   slash menu by a row. Farhelm now ignores clicks on the slash menu for 0.4 seconds after it moves (leaving keyboard
   navigation active) without visually dimming the menu. Should Farhelm keep the silent 0.4-second pause, dim the menu
   during it, remove the pause, or handle it another way?
2. **Green block caret at wrapped lines:** Placing the green block caret cleanly where a long line wraps relies on an
   undocumented call in the pinned editor library, and a reminder asks to revisit that choice. Should Farhelm keep it
   and retire the reminder, plan a replacement, or remove it now?
3. **Anything else needed now that this has landed:** Does anything else in what landed need a follow-up or fix?

## As the user

1. I type `/` and reach for `/model` just as the agent finishes its turn. The menu shifts down by a row, putting
   `/clear` where my pointer was. Ignoring that stray click saves me from accidentally wiping my conversation; if I
   re-aim and click right away, the menu is still open so clicking again works, whereas flashing the menu or cursor
   every time a turn starts or ends would distract me.
2. When I type a long prompt that wraps onto another line, the steady green block stays in the right place at the wrap
   boundary. I never see or care how the editor library calculates that spot, as long as upgrades keep it right.
3. The redesigned prompt works well for Antigravity, but when Codex arrives in this same interface, pressing Enter while
   the agent works will steer the active turn and Ctrl+Enter will queue a message for later. Today, the prompt's
   keyboard shortcut hint ("Enter sends...") only appears in the empty space when an agent reports no settings at all,
   and Codex will report settings—so without a visible label, I could easily interrupt work I meant to leave running.

## Decision

1. **Slash command menu click pause — confident:** Keep the 0.4-second click pause with no visual or pointer change on
   the menu, leaving keyboard navigation immediately usable.
   - _Limits:_ A deliberate click within 0.4 seconds of the menu moving is ignored without explanation (avoidable by
     adding pointer-only feedback or holding the menu stationary across turn changes; small because re-aiming takes
     nearly that long, the menu stays open, and clicking again immediately works).
   - _Why not dim or change the pointer:_ Dimming misleads keyboard users whose keys still work, and pointer-only
     feedback adds hover and timer complexity for a sub-half-second window while flashing for anyone whose pointer
     happens to rest on the menu.
2. **Green block caret at wrapped lines — confident:** Keep using the editor library's function for wrap-boundary caret
   placement, rely on the automated test during future library upgrades, and retire the reminder to revisit it.
   - _Limits:_ None for users today.
   - _Why not remove or replace it:_ Falling back to a thin stroke at wrap points degrades the product today, and
     maintaining a custom copy of the editor library adds far greater maintenance cost.
3. **Anything else — tentative:** Leave the landed compact prompt as it is, and add one requirement to the upcoming
   Codex work so that while Codex is busy, the Queue control shows its `Ctrl+Enter` shortcut and it is clear that Enter
   steers the running turn. Leave the older prompt-editing and truncated-settings hover issues to be handled through
   their existing tracked issues.
   - _Limits:_ Two pre-existing editing problems—pressing Up in a wrapped draft opening message history instead of
     moving up a visual line, and returning to a draft placing the cursor at its start—remain unresolved until those
     tracked issues are scheduled (avoidable, and can affect ordinary editing). Minor layout caveats—ending a turn while
     scrolled up under two lines returning to the bottom, the empty-settings key hint clipping at the narrowest 320 px
     pane, and the queued-prompt count and experimental badge losing up to a pixel of height when stacked in the
     shortest panes—are small.

## Why

1. Removing the pause risks accidental `/clear` or wrong commands right when a turn ends. Even once `/clear` refuses
   while busy and the menu is rebuilt, the risk remains right as a turn finishes. Adding a custom pointer-only hover
   suppression and wake timer to `OptionRow` and `SlashMenu` right before `slash-menu-keeps-the-pick.md` rebuilds the
   menu is not worth the complexity for a 0.4-second guard.
2. `gpui-component` is pinned to exact version `1.1.0`, `TextareaState::cursor_layout` is a public Rust method (so
   removal fails at compile time), `the_block_caret_follows_kits_own_over_every_wrap` checks wrap placement on upgrade,
   and `BlockCaret::row_at_wrap` falls back cleanly to the native thin green stroke if bounds are missing.
3. The outdated docs (`website/docs-notes.d/direct-agent-prompt-strip.md`) and pre-existing editing/hover issues
   (`up-in-wrapped-prompt-swaps-draft.md`, `restored-prompt-caret-at-start.md`,
   `prompt-strip-explains-nothing-on-hover.md`) are already tracked in their proper queues. By contrast, nothing carries
   the Codex key-hint gap forward once this report closes, and adding one sentence to the held
   `plans/queue/direct-agent-codex.md` is nearly free.

## Where the members differed

- **Q1:** In round 1, A and C chose Option A (keep the silent 0.4-second pause) while B chose Option D (keep the pause
  and add pointer-only feedback with an unavailable cursor while hovering). In round 2, B moved to A, persuaded that
  tracking hover suppression and timed restoration for 0.4 seconds adds too much complexity when the open menu already
  makes retrying obvious.
- **Q2:** All three members agreed unanimously and confidently on Option A from the first round.
- **Q3:** In round 1, A chose Option B only for the Codex Queue shortcut requirement, B chose Option B for a
  prompt-editing follow-up (wrapped-draft Up, restored-draft cursor, truncated-settings hover) plus the Codex shortcut,
  and C chose Option A (nothing else needed). In round 2, all three converged on adding the Codex shortcut requirement
  to the held Codex plan while leaving the three pre-existing findings in the review queue; B still flagged the two
  pre-existing editing bugs as avoidable limits pending triage, keeping the overall outcome tentative.

## Members' answers

### Q1: A, first answer

#### As the user

I type `/`, reach for the mouse and am about to click `/model` when the agent finishes. The menu drops by a row, and my
click lands on something else. I'd be furious if that wiped my conversation. If the click does nothing, the menu is
still open, so I click again. I'd barely notice, because a click that soon after the menu moved was aimed at the old
position. I would notice the whole menu flickering.

#### Decision

Keep the short click pause, without dimming. A click right after the menu moves does nothing, the menu stays open, and
the next click works.

#### Why

The pause catches the clicks most likely to be wrong, and `/clear` can't be undone. It must cover every row, since the
wrong model or agent command is unwanted too.

Dimming suits a new permission request, which the user hasn't seen before. This menu is already being read, so dimming
adds distraction and explains little in 0.4 seconds.

The queued menu redesign keeps this pause and puts `/model` first. Another plan in progress makes `/clear` refuse while
the agent is busy. Neither removes the danger when a turn has just ended, so the pause is still needed.

#### What the user would still run into

- A deliberate click within 0.4 seconds of a move is ignored without explanation. Nothing fundamental requires this.
  Holding the open menu still when a turn starts or ends would remove the commonest case, but adds placement rules
  around permission requests. A typical user would rarely meet it, and one more click fixes it.

#### Doubts

If people often keep the menu open while an agent works, holding it still would be the better fix.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I type `/`, reach for `/model`, and the agent finishes just as I click. The menu drops a row and my click does nothing.
The menu is still open, so I click again and it works. If my pointer turned into a "not allowed" sign for a moment, I'd
wonder what I had done wrong, especially if I hadn't clicked yet.

#### Decision

Keep the short click pause and add nothing visible to it. A click right after the menu moves does nothing, the menu
stays open, and the next click works.

#### Why

The pause protects against running a command I didn't aim at. The question is only whether to announce it.

Pointer feedback is better than dimming, because it leaves the keyboard highlight alone. But it would last under half a
second, while I'm still noticing that the menu moved. By the time I'd understood it, it would be over. It would also
flash for anyone whose pointer merely rests on the menu when a turn ends.

It isn't free either. Every row would need a second hover state, plus a timed redraw so that the normal look returns
under a still pointer. This menu is about to be rebuilt to remove such extra states.

#### What the user would still run into

- A deliberate click within 0.4 seconds of a move is ignored without explanation. Nothing fundamental requires this.
  Holding the open menu still when a turn starts or ends would remove the commonest case, but adds placement rules
  around permission requests. It's rare and one more click fixes it, so it's small.

#### Doubts

If people report clicks that do nothing, I'd hold the menu still before adding a pointer signal.

#### What changed

Nothing in my choice. B is right that a silent pause can look like a missed click, and that pointer feedback avoids
dimming's main fault. But the signal is too brief to explain anything, and clicking again already works.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I type `/` while the agent is finishing its answer and reach for `/model`. The menu moves just as I click. I definitely
don't want to start a new conversation. But if nothing happens and the menu looks perfectly usable, I'll wonder whether
I missed or the app is stuck.

#### Decision

Keep the 400 ms protection, but show that clicks are temporarily unavailable when the pointer is over the menu. Leave
the keyboard highlight and keyboard operation unchanged.

#### Why

Checking that a click begins and ends on the same command doesn't protect against the menu moving just before the press.
The queued redesign changes the command order and makes `/clear` refuse while busy, but an unintended command can still
run once idle.

Dimming the entire menu would suggest that keyboard choices are unavailable too. Instead, suppress the usual clickable
hover appearance and show a temporarily unavailable pointer while the guard applies. Restore normal feedback when it
expires, even if the pointer hasn't moved.

This uses the existing timing decision and avoids flashing the menu for someone navigating entirely by keyboard.

#### What the user would still run into

Someone who deliberately clicks immediately after a move must click again. Removing that inconvenience safely would
require keeping the commands stationary through layout changes, including incoming permission requests that must remain
visible. That seems disproportionate for a brief interruption that requires both an open menu and a coincident layout
change.

#### Doubts

None.

Option: D Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I reach for `/model` just as the agent finishes. The menu moves and my click does nothing. I can see the menu is still
open, so I check where the command went and click again. I'd be much more bothered if the first click started a new
conversation.

#### Decision

Keep the 0.4-second pause without changing the menu's appearance. Leave keyboard navigation immediately available.

#### Why

The pause protects against a click aimed before the menu moved, even when the press and release both happen afterward.
Changing the command order or refusing `/clear` while busy cannot eliminate that risk.

Pointer-only feedback would accurately distinguish mouse availability from keyboard availability. But it would have to
appear promptly, suppress the usual hover treatment, and restore it even if the pointer never moved again. That
introduces another timed interaction with the menu's presentation.

The benefit is limited to someone who deliberately clicks the repositioned menu within that brief interval. The menu
remaining open already makes the outcome apparent, and retrying costs one click.

#### What the user would still run into

A deliberate click immediately after movement can fail silently. Pointer-only feedback could explain this, or keeping
the menu stationary could prevent it. The combination of an open menu, a layout change and a quick deliberate click
makes this a small inconvenience.

#### Doubts

None.

#### What changed

I changed from D to A. My earlier proposal avoids the flicker the others objected to, but I underestimated the work
needed to keep pointer feedback accurate for such a short interruption. The existing behavior makes recovery
sufficiently obvious.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I type `/` while the agent is finishing a turn and move my mouse to click `/model`. Just before I click, the turn ends,
the activity line disappears, and the menu drops by one row—putting `/clear` where `/model` was. If my click went
through, I would wipe out queued prompts or start a new conversation by accident. With the 0.4-second pause, that stray
click is safely ignored. On the other hand, if I noticed the menu move, re-aimed quickly, and clicked within 0.4
seconds, nothing happens and I have to click once more.

#### Decision

Keep the 0.4-second click pause with no visual dimming of the slash menu.

#### Why

Removing the pause (C) leaves users exposed to accidental `/clear` or wrong agent commands whenever a turn ends,
violating the expectation that clicks act on what was aimed at. Keeping the menu fixed in place or guarding only
`/clear` (D) would either float the menu detached from the prompt, risk covering a permission request, or leave agent
commands unprotected.

Dimming the menu (B) looks attractive by analogy to permission requests, but differs in two ways: keyboard navigation
(arrows, Tab, Enter) keeps working during those 0.4 seconds, so dimming the whole menu would misrepresent it as
disabled; and it would flicker every time a turn starts or ends while the menu is open, while adding a redraw timer. The
queued slash-menu redesign (`slash-menu-keeps-the-pick.md`) keeps this same 0.4-second guard (`ASK_GUARD` in
`slash.rs`).

#### What the user would still run into

- A deliberate click within 0.4 seconds of the menu shifting is ignored; the wait itself is necessary because Farhelm
  cannot distinguish a stray click already in flight from a fast intentional one.
- Nothing visually indicates that clicks are briefly paused. Dimming with a wake timer would avoid this at the cost of
  flickering and misleading keyboard users; because re-aiming a pointer after a shift already takes roughly 0.3–0.4
  seconds and keyboard use is unaffected, this is small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I type `/` while the agent is finishing a turn and reach with my mouse to click `/model`. The turn ends right before I
click, the activity line disappears, and the menu drops by a row—putting `/clear` under my pointer. Blocking that click
saves me from accidentally starting a new conversation. If I notice the move, re-aim, and click again right away, the
menu is still open and the next click works. Seeing the menu flash or my cursor briefly turn into an unavailable icon
every time a turn starts or ends would be more distracting than helpful.

#### Decision

Keep the 0.4-second click pause with no visual or pointer change on the slash menu.

#### Why

Removing the pause (C) risks accidental `/clear` or wrong agent commands when a turn ends, and dimming the whole menu
(B) misleads keyboard users whose arrows, Tab, and Enter still work.

Member B's pointer-only feedback (D) avoids misleading keyboard users, but does not pay for its complexity. Suppressing
hover styling and showing an unavailable cursor only during the 0.4-second guard—and restoring them automatically when
it expires—would require a new non-standard hover-suppression mode on the shared `OptionRow` component, a
`ticker::after(ASK_GUARD, ...)` wake timer on the `SlashMenu` popover (which `slash-menu-keeps-the-pick.md` is about to
rewrite), and extra cursor-state plumbing, all for a 0.4-second window barely longer than human reaction and pointer
re-aim time. Worse, anyone whose pointer happens to rest over the menu while typing would see a brief unavailable-cursor
flash on every turn boundary.

#### What the user would still run into

- A deliberate click within 0.4 seconds of the menu moving is ignored (necessary to stop stray clicks already in
  flight).
- Nothing visually announces that 0.4-second pointer pause (avoidable with pointer-only feedback and a wake timer; small
  because re-aiming usually exceeds the pause, keyboard use is unaffected, and a second click immediately works).

#### Doubts

None.

#### What changed

Nothing changed my vote. Member B's Option D is cleaner than dimming the whole menu, but adding a new `OptionRow` mode,
unavailable cursor, and popover wake timer for a 0.4-second window—right before the slash-menu redesign—costs more
complexity and resting-pointer jitter than the rare ignored click warrants.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I type a long message, and the green block shows where I am, including where a line wraps. I never learn how it's done.
I'd care only if the block were on the wrong row, which would look like a second cursor. Today it's right.

#### Decision

Keep the block as it is, and drop the reminder to revisit it. The user gets the same block everywhere in the message.

#### Why

Replacing it would make the product worse: the block would change to a thin stroke at some wraps, or Farhelm would have
to maintain its own copy of the editor.

The risk is contained:

- The editor version is pinned exactly and upgraded only as a dedicated change.
- If the function disappears, the build fails.
- If it gives no usable answer, the block is hidden and the editor's own thin stroke still shows the right place.
- If it answers differently, a test covering every wrap fails. A comment at the call names that test.

An editor upgrade that skipped the desktop app's tests would risk far more than this caret. The reminder asks for no
work that is worth doing now. If a documented way appears, the upgrade is the time to switch.

#### What the user would still run into

None.

#### Doubts

The warning is beside the call and in the written rules, not beside the pinned version. A one-line note there would be
cheap, but isn't needed for this decision.

Option: A Confidence: confident Limits: none

### Q2: B, first answer

#### As the user

I click just beyond the last word on a wrapped row to insert something, then use the arrow keys to edit the next row. I
expect the green block to show exactly where my next character will go. A second cursor somewhere else would be
confusing.

#### Decision

Keep the green block working as it does today, including at wraps. Retire the revisit item and require the existing
cursor-placement test when upgrading the editor.

#### Why

The editor can put the insertion point on either side of a visual line break at the same position in the text. Its
documented geometry doesn't distinguish those cases.

The undocumented function is public, narrowly used and pinned to an exact library version. The repository already
requires dedicated editor upgrades. The test compares the block with the editor's own stroke through clicks and arrow
movements, including in a scrolling two-row field. The native stroke remains available when the answer is missing or
unusable.

That's a reasonable maintenance commitment. A fork would create a much larger one. Switching cursor styles every time
someone crosses a wrap would introduce a visible inconsistency today to avoid a possible problem at a deliberate future
upgrade.

I'd put the test reminder beside the dependency pin as well as the call.

#### What the user would still run into

None from retaining this function in the current version.

#### Doubts

A future upgrade could change the answer in a way the test misses. I would reconsider the dependency then if the editor
provides a documented equivalent or the workaround becomes more complicated.

Option: A Confidence: confident Limits: none

### Q2: C, first answer

#### As the user

I type a long prompt that wraps onto a second line and place the cursor right where the line breaks. I expect the steady
green block cursor to stay a green block in the right spot, whether at the end of the upper line or the start of the
lower one. I do not know or care which internal helper the editor toolkit uses as long as typing works reliably and
future updates do not break it.

#### Decision

Keep using the editor library's function for wrap-boundary placement, rely on the automated test during future library
upgrades, and remove the revisit TODO entry.

#### Why

Removing the call now (C) would either downgrade the cursor to a thin blinking line at every wrap boundary—an odd visual
glitch for a problem that does not exist today—or require forking the editor toolkit, which adds far more maintenance
cost than one method call. Keeping an open TODO (B) is not actionable while `gpui-component` is pinned to exact version
`=1.1.0`.

In `components/text_input.rs`, `TextareaState::cursor_layout` is a public Rust method (merely hidden from docs), so
removal fails at compile time, `the_block_caret_follows_kits_own_over_every_wrap` catches changed behavior when
upgrading (with an inline note telling the upgrader to run it), and `BlockCaret::row_at_wrap` falls back cleanly to the
toolkit's thin green stroke if bounds ever look wrong—never showing two cursors.

#### What the user would still run into

None. If a future toolkit upgrade silently changes `cursor_layout` and desktop tests are skipped, the block could
misalign at a wrap point, which is an upgrade-process risk rather than a limit of the app today.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

I ask a short question, and the answer now sits right above where I type. I can see which model and permissions I'm
using. Nothing here makes me want a repair.

I would get stuck later, with Codex. There, Enter is meant to add my message to the work already running, and Ctrl+Enter
to save it for afterwards. If nothing says so, I'll interrupt work I meant to leave alone.

#### Decision

Leave the new prompt as it is. Add one requirement to the planned Codex work: while the agent is busy, the Queue button
shows its key, and it's clear that Enter adds to the running turn.

#### Why

The key hint is hidden whenever an agent reports settings, and Codex will report some. The Codex plan defines both keys
but doesn't say how the user learns them. The report noticed this and says nothing carries it forward. One sentence in a
plan that hasn't started is the cheapest fix.

The outdated docs pages already have a note for the next refresh. The older review findings are already in their queue.

#### What the user would still run into

- A link in a short conversation can move as new output arrives, so a click on it does nothing. Honoring the original
  press would remove this. It's a repeatable click, so small.
- If I've scrolled up by less than about two lines, the end of a turn can return me to the bottom. Keeping my place
  explicitly would remove this. It's small.
- In a very narrow pane, a long setting value is cut. Hover help could show it. It's small, and widening the pane shows
  it too.

#### Doubts

Nobody has tried this in the running app or on a Mac. The Codex point could also be left to that plan's own review.

Option: B Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

The new prompt works as I'd expect, and I don't want it redesigned.

With Codex I'd get stuck later. Enter will add my message to the work already running, and Ctrl+Enter will save it for
afterwards. If the screen doesn't say so, I'll steer work I meant to leave alone.

I'd also be annoyed if Up in a long wrapped message swapped my draft for an old one, or if I came back to a draft and
typed in front of it. Those problems were there before this change.

#### Decision

Leave the new prompt as it is. Add one requirement to the planned Codex work: while the agent is busy, the Queue button
shows its key, and it's clear that Enter adds to the running turn. Handle the older editing problems through the review
queue, where they already are.

#### Why

The test is what would be lost if this plan were closed today. B's three items wouldn't be: each is recorded with its
cause and a suggested fix. Scheduling them here would bypass the queue and risk doing the work twice.

The Codex point would be lost. That plan defines the keys but never says the user is shown them, and the report says
nothing carries this forward. The plan is on hold, so adding a sentence now is cheap.

#### What the user would still run into

- A link in a short conversation can move as output arrives, so a click on it does nothing. Honoring the original press
  would remove this. A second click works, so it's small.
- If I've scrolled up by less than about two lines, the end of a turn can return me to the bottom. Keeping my place
  explicitly would remove this. It's small.
- In a narrow pane, a long setting value is cut. Hover help would show it and is already in the review queue. It's
  small.

#### Doubts

The two editing problems are real and ordinary, and the queue suggests high priority for both. If triage were unlikely
to happen soon, B's case for scheduling them now would be much stronger.

#### What changed

My decision is the same, but its scope is clearer. B found worse everyday problems than any I listed. I checked them,
and they are older than this plan and already recorded. C says the Codex hint belongs to the Codex plan. I agree, and
that's why the plan needs the sentence: having a Queue button doesn't tell anyone what the keys do.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I write a long paragraph, notice a mistake two rows up and press Up. My draft disappears and an earlier message takes
its place. Down brings my draft back, but typing now inserts text at the beginning.

I can also switch sessions halfway through a draft, return and accidentally put the next words before everything I've
written. The bright green cursor makes its location clearer, but I shouldn't have to check it every time.

#### Decision

Plan a small prompt-editing follow-up covering arrow navigation through wrapped drafts and restoring the insertion point
when returning to a draft. Also give shortened settings their full values on hover and show the Queue shortcut when the
Codex interface arrives.

#### Why

These editing surprises are already recorded in the review queue. I checked that the history navigation counts explicit
line breaks, while restoring a draft puts the cursor at its beginning. The new wrap-placement test exercises the editor
without the surrounding history behavior. Both can therefore be correct in isolation while ordinary editing goes wrong.

The settings follow-up is also already recorded. A cut model name in a narrow pane can conceal the distinction the
labels were meant to clarify. Hover help costs no permanent space.

The animation differences, smaller settings beside a crowded permission request and missing reference pictures don't
justify another visual redesign. The layout and scrolling tests provide useful evidence.

#### What the user would still run into

Until the editing follow-up lands, ordinary long drafts and session switches can produce these surprises. Both are
avoidable by respecting displayed rows and retaining the draft's insertion point. The outdated documentation already has
a refresh note.

#### Doubts

None.

Option: B Confidence: confident Limits: avoidable

### Q3: B, final answer

#### As the user

The answer is close to where I type, and the labeled settings make sense. I still want Up to move through a wrapped
paragraph and my cursor to return where I left it after switching sessions.

When I eventually use Codex, I'll also want to know whether pressing Enter changes the work already underway or saves my
message for later. Those are meaningfully different actions.

#### Decision

Close the compact-prompt work without another implementation plan. Add one requirement to the held Codex plan so its
busy prompt explains that Enter steers the running turn and shows Ctrl+Enter on Queue.

#### Why

The compact prompt hides its keyboard hint whenever settings are present. Codex will report settings, so its new
distinction between steering and queuing could easily go undiscovered. The held plan specifies the actions but leaves
their discoverability open. Recording the requirement now is inexpensive.

The wrapped-arrow, restored-cursor and settings-hover findings already have individual review records. They deserve
consideration through that process. Scheduling another prompt plan here would duplicate their ownership.

The documentation refresh also has its own note. The visual differences and remaining test omissions don't warrant
reopening the redesign.

#### What the user would still run into

Wrapped drafts can unexpectedly enter history, and restored drafts can put subsequent typing at the beginning. Both
affect ordinary editing and remain avoidable through visual-row navigation and cursor restoration. Truncated settings
could also benefit from hover help. These findings remain unresolved pending triage.

#### Doubts

None.

#### What changed

I agree with C that existing findings shouldn't be scheduled again here. A identified the distinction that matters for
Codex: the action is planned, but teaching the user what it does isn't. That's the one addition I'd carry forward from
this review.

Option: B Confidence: confident Limits: avoidable

### Q3: C, first answer

#### As the user

In an Antigravity session, short conversations now sit right above the prompt, settings are clearly labeled on the top
rule, the idle `Ready` line is gone, and the green elbow and block cursor make focus and readiness clear. Aside from the
menu click pause and wrap-point cursor in Q1–Q2, nothing left in this change gets in my way during normal work.

#### Decision

Do nothing else for `direct-agent-compact-prompt` beyond Q1 and Q2.

#### Why

Every remaining item in the report and landing notes is either deliberate, minor, or already owned elsewhere:

- Outdated docs (`work-in-a-session.mdx` and `antigravity.md`) already have a pointer in
  `website/docs-notes.d/direct-agent-prompt-strip.md` for the next docs refresh.
- The four older review-queue findings (two already covered by `slash-menu-keeps-the-pick.md`) and the lack of hover
  help on truncated strip values (`prompt-strip-explains-nothing-on-hover.md`) are already tracked in the review queue;
  opening follow-ups here would duplicate them.
- Showing `Enter`/`Ctrl+Enter` hints for Codex belongs to the queued `direct-agent-codex` plan (which already adds a
  `Queue` control while busy), not to this plan.
- Remaining layout differences and corner cases (6 px prompt gap, 13 px value cap in the shortest panes at max zoom with
  a permission request, narrow golden drafts clipping past two rows, no live Mac run) do not justify extra work.

#### What the user would still run into

- Ending a turn while scrolled up by less than about two lines reclaims the activity line's height and pulls the view
  back to the newest lines (necessary consequence of removing the idle `Ready` slot).
- In the narrowest/shortest panes, the fallback key hint (when no settings are reported) clips at 320 px, stacked
  `queued` + `· exp` can lose up to a pixel, and a temporary reconnecting card can cover rows of a short conversation.
  All are avoidable with extra layout rules, and small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

In an Antigravity session, short conversations sit cleanly above the prompt, settings are clearly labeled on the top
rule, the idle `Ready` line is gone, and the green elbow and block cursor show readiness and focus clearly. Nothing in
this change itself needs a fix.

When Codex arrives in this same interface, though, pressing Enter while the agent works will steer the active turn
instead of queueing my message, and `Ctrl+Enter` will queue it. Because Codex reports settings, the fallback key hint
will never appear—so without a clear label, I could easily steer a turn I meant to leave running.

#### Decision

Leave the landed compact prompt as it is, and add one requirement to the held Codex plan so that while Codex is busy,
the Queue control shows its shortcut and it is clear that Enter steers the running turn.

#### Why

Member A caught a real tracking gap: unlike the outdated docs (`website/docs-notes.d/direct-agent-prompt-strip.md`) and
the three pre-existing findings Member B cited (`up-in-wrapped-prompt-swaps-draft.md`,
`restored-prompt-caret-at-start.md`, and `prompt-strip-explains-nothing-on-hover.md`), which are already recorded in
`review_feedback_queue/` for normal triage, nothing carries the Codex key-hint gap forward once this report closes.
Because `plans/queue/direct-agent-codex.md` is currently `[held]` and has not started, adding one sentence there is
nearly free and prevents shipping a steering-vs-queueing surprise.

Per prior council precedent (`2026-12-24-permission-request-blocked-reason.md`), already-queued review findings should
stay in `review_feedback_queue/` rather than spawning duplicate follow-ups here.

#### What the user would still run into

- Ending a turn while scrolled up by less than two lines reclaims the activity line's height and returns to the newest
  lines (necessary consequence of removing the idle `Ready` slot).
- In the narrowest/shortest panes, the fallback hint clips at 320 px, stacked `queued` + `· exp` can lose up to a pixel,
  and a temporary reconnect card can cover short-conversation rows (avoidable, small).
- The three pre-existing prompt-editing and hover-help items remain tracked in `review_feedback_queue/` pending triage.

#### Doubts

None.

#### What changed

Changed from Option A to Option B (matching Member A's narrow scope). I initially dismissed the Codex key-hint point as
belonging to the Codex plan, overlooking that `direct-agent-codex.md` does not yet require naming the shortcut or
Enter-to-steer and nothing else tracks it. I still reject bundling Member B's three already-queued review-feedback
entries into a duplicate follow-up here.

Option: B Confidence: confident Limits: small
