# What should you see when one approval has to wait for another?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of approval-cards-cover-ask-bar
- Commit: 7ecd9055408843eec7c71d66f1251de901b2397d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-23)

## The question

Two kinds of approval can be on screen at once. The first comes from the coding agent Antigravity, whose conversation
Farhelm draws itself: it asks before it runs a command, and the request sits just above the box you type in. You answer
it with a button or with a key such as `y` or `n`. The second is Farhelm's own approval dialog, which opens at the top
of the window when any agent, perhaps in another session, asks Farhelm to do something like start a new session.

As long as such a dialog is open, the agent's request now can't be answered, so that you never approve something the
dialog is hiding. The maintainer decided that this holds even when the two don't overlap, and that isn't in question
here. The request's buttons are dimmed and the line that lists its keys disappears, but nothing says why.

**What should the answer keys do meanwhile?** Today `y` goes into the box you type in, like any other letter. As long as
that letter stands there, `y` and `n` keep typing and don't answer, even after the dialog is gone. The choices were to
leave this alone, to say why the request can't be answered, to make the answer keys do nothing while the dialog is open,
or both of the last two.

**Does anything else need to happen?** There is also a safety pause: for 0.4 seconds after a request appears, or after
the dialog in its way closes, answers don't count yet. The buttons already look ready during that time.

## As the user

I'm about to press `y` when a dialog about some other session appears at the top. The request goes dim and I don't know
why. I press `y` anyway and a "y" lands in the box I type in. Has Farhelm frozen? I want to be told what it's waiting
for.

Another time I leave the keys alone until I've answered the dialog. The buttons light up, I press `y` at once, and again
a letter lands in the box. Half a second later it would have worked, but nothing on screen told me to wait.

## Decision

**The answer keys (confident): say why, and let the keys keep typing.** Where the line of keys was, Farhelm shows a
short text such as "Answer the approval above first". Making the keys do nothing was turned down because a letter would
vanish without a sign, and because the same key would then do nothing, type, and answer within a second. A `y` pressed
out of habit still ends up in the box, and you have to delete it before `y` works again. Farhelm could avoid that, but
you can see it and it takes one keystroke.

**Anything else (tentative): make the buttons tell the truth.** This is a recommendation for the maintainer. While a
dialog is open, the text you get by hovering over a dimmed button, and what a screen reader says, should also tell you
to answer the approval above first. Today the button claims that it sends your answer. And whenever a request appears or
can be answered again, the buttons should stay dimmed and the keys hidden until the 0.4 seconds are over. A key pressed
during the pause still types, but you can see that it's too early. Each new request would then light up after a brief
dim moment, so somebody should look at whether that feels sluggish.

All three members agree on these changes. The answer is still only tentative, because of a problem that the changes
don't solve: a dialog from an unrelated session holds up the requests in all your Antigravity sessions until you answer
it or it expires, which takes up to nine minutes. Farhelm could avoid that, but it follows from what the maintainer
decided. Two members call it small, because answering or denying takes a moment. One thinks it would bother people who
run several agents and want to look into a request before they decide. The council doesn't call an answer settled while
a member sees such a problem left over, so that the maintainer gets to see it.

## Why

The missing explanation is the real problem, and there is already room for it, because the space of the hidden line
stays reserved. While a request can't be answered yet, its keys type today in every other case too, such as during the
0.4 seconds and while Farhelm is reconnecting. Ignoring them only while a dialog is open would be a special case, and it
wouldn't help in the moment right after the dialog closes, when a fast `y` is most likely.

Farhelm's own dialogs already keep their buttons dimmed through a similar pause of 0.7 seconds. After a dialog closes
the request's buttons are dimmed anyway, so they'd light up a little later than today and nothing flickers. The new
hover text belongs together with the new line, since the two would otherwise contradict each other.

## Where the members differed

**The answer keys.** All three chose this from the start. C was unsure at first, because someone who presses `y` out of
habit is more likely than someone who starts a message with that letter just then. That is also the best argument
against the decision. C became confident because ignoring the keys wouldn't help during the 0.4 seconds.

**Anything else.** At first A wanted nothing beyond the new line, B wanted the pause to be visible, and C wanted the
hover text and the spoken name corrected. B and C took over each other's points in the first debate round. A took over
the hover text then, but the pause only in the last round. It had argued that dimmed buttons don't stop a fast key
press, and then agreed that without any sign of the pause you can't learn why the key sometimes fails. B and C also want
the highlighted button to get the same "not available" mouse pointer as the others. A would leave that alone, because it
follows a rule for the whole app.

## Members' answers

### Q3: A, first answer

#### As the user

I'm reading a permission request and about to press `y` when a dialog appears at the top about another session. The
request is still in plain view, but its buttons go dim. I press `y` and a "y" lands in my prompt. I'd wonder whether
Farhelm had frozen. I want to know what it's waiting for. I might also want to type "no, use the other file", and have
all of it arrive.

#### Decision

Where the answer keys were listed, say that the approval at the top has to be answered first. Keys keep typing into the
prompt.

#### Why

The real problem is that nothing explains the dimmed buttons. One line in a space that is already reserved fixes that,
and nothing moves.

I wouldn't swallow keys. Farhelm would drop the first letter of a real message, turning "no, use…" into "o, use…". The
maintainer also decided the prompt stays usable meanwhile. A stray "y" is visible and one Backspace removes it, while a
swallowed letter gives no sign. Typing is also what these keys already do whenever the request can't be answered yet, so
C would add a special case.

#### What the user would still run into

If I press `y` before reading the line, a "y" stays in the prompt, and later `y` presses type too. Nothing fundamental
requires it; C would remove it at the cost above. Once the dialog is gone, the line says that Alt with a digit "answers
while you type", so I can see the way out. It needs two requests at once and costs one keystroke, so it wouldn't bother
most people.

#### Doubts

Someone who answers purely by reflex might prefer D. If stray letters turn out to be common, C can be added later.

Option: B Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I'm about to press `y` when a dialog about another session appears at the top. The request below goes dim and I don't
know why. I want one line telling me what to do. If I've already pressed `y`, I want to see where it went.

#### Decision

Where the answer keys were listed, say "Answer the approval above first". Keys keep typing into the prompt.

#### Why

The missing explanation is the real problem, and the line fixes it in space that is already reserved.

Swallowing keys still isn't better. It would only help while the dialog is open. The likeliest moment for a fast `y` is
right after closing the dialog, and during those 0.4 seconds it would still type. The same key would do nothing, then
type, then answer, within a second. With this decision there are two states: either the request can be answered, or keys
type.

A typed letter is also visible and easily removed, while a swallowed one gives no sign.

#### What the user would still run into

A reflex `y` stays in the prompt, and later `y` presses type too until I clear it. Up can likewise bring back an old
prompt. Nothing fundamental requires this, but removing it means dropping keys silently. After the dialog closes, the
line says Alt with a digit "answers while you type". It takes two requests at once and one Backspace, so it wouldn't
bother most people.

#### Doubts

Reflex presses are probably more common than messages starting with those letters, so D is defensible. The harm is small
either way.

#### What changed

The chair's first fact weakens my earlier example: "no, use the other file" can't normally be typed while a request
waits, because `n` rejects it. I had overstated what swallowing keys would cost. The second fact, and C's point about
the 0.4 seconds, give a better reason for the same answer.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I'm about to approve a command when another session asks to start an agent. The command is still fully visible. I press
`y` and see it appear in the prompt. I might press Enter before realizing what happened.

On another occasion I want to type “no more edits until I've checked the tests” while I consider the other request.
Losing the first letter would change what I told the agent.

#### Decision

Replace the missing shortcut line with “Answer the approvals above first. Keys go to the prompt.” Keep ordinary typing
and prompt history available.

#### Why

Dimmed buttons tell me I can't click. They don't tell me why, what to do about it, or where my next keystroke goes.
Farhelm already reserves room for the explanation.

Ignoring answer keys would silently discard perfectly ordinary beginnings of messages, including `a`, which can normally
mean Allow always. Ignoring the arrows would also make prompt history unexpectedly unavailable. The prompt should behave
consistently while it has the keyboard.

#### What the user would still run into

A key already on its way when the dialog appears can still leave an unwanted letter in the prompt. Enter can queue it.
Escape can retract the newest queued message while it's still waiting, and Alt with a digit can answer the permission
request once available without clearing a draft.

Farhelm cannot distinguish an intended answer from the same letter deliberately typed. Preventing every accidental
message would require restricting typing or asking for confirmation.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I see a command I want to approve, press `y` just as another session's approval dialog appears, and find a stray letter
in my prompt. I'd want an immediate explanation of where my key went and how to answer the original request.

#### Decision

Show “Answer the approvals above first. Keys go to the prompt.” Keep typing and prompt history working normally.

#### Why

The strongest argument for ignoring those keys is that I already can't start a message with `y`, `a`, `n` or a matching
digit when a request is ready. Someone pressing one out of habit probably wants to answer.

But those keys do type whenever a request is temporarily unavailable, including during reconnection and the safety
pause. Ignoring them only while a dialog is open would give the same key three different behaviors. It would also
silently lose the first character of a deliberately typed message.

The explanation makes the distinction visible while preserving a consistent rule. When answers are unavailable, the
prompt behaves like a prompt.

#### What the user would still run into

A reflex `y` can leave a stray letter, and Up can recall a previous message. Enter can queue that text. Backspace
removes the letter, Escape can retrieve the newest queued message while it waits, and Alt with a digit can answer
afterward without clearing a draft.

Ignoring these keys would prevent that inconvenience at the cost of ordinary editing. With the explanation visible, I'd
accept the tradeoff.

#### Doubts

I don't know how often people try to answer by reflex during overlapping requests.

#### What changed

The chair's observation weakens my original example about starting a message. The existing behavior during other
temporary pauses still makes B the more predictable choice. I've also reclassified the stray letter as an avoidable,
small inconvenience.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I'm in an Antigravity (Farhelm) session with a permission request waiting above the prompt. An approval dialog from
another session opens at the top of my tall window, leaving the permission request in plain view at the bottom. Today
its buttons turn dim and the shortcut line simply vanishes with no explanation, so I don't know if Farhelm froze or
disconnected. I want the permission bar to tell me right away that I need to answer the approval dialog above first.

#### Decision

Show a short message where the keyboard-hint line was—such as "Answer the approval above first"—and keep letting keys
type into the prompt editor while the approval dialog is open.

#### Why

Hiding the shortcuts with no explanation leaves users guessing why dimmed buttons and `y` stopped working. Putting a
short reason in the space `ask_bar` already reserves for `ASK_KEYS_ID` costs almost nothing and shifts no layout.

Keeping keys typing (B) narrowly beats swallowing answer keys (D). First, the prompt is intentionally kept focused and
usable while approval dialogs wait; silently dropping `y`, `a`, `n`, and digits when no shortcut hint is shown makes
starting a prompt like "no, wait..." or "actually..." feel like a broken keyboard. Second, swallowing keys only while
the dialog is open still lets `y` type into the prompt during the 0.4-second guard right after closing the dialog—when a
fast user is most likely to hit `y`. Third, letting `ask_ready` stay the single gate keeps one predictable rule across
guards, reconnects, and approval dialogs.

#### What the user would still run into

Pressing `y`, `n`, `a`, or a digit by habit before noticing the approval dialog (or during the 0.4-second wait after
closing it) types into the prompt, and pressing `Up` recalls the previous prompt from history. Until cleared, `y`, `n`,
and `Enter` won't answer the request, and `Enter` queues that text behind it (Escape takes it back). Swallowing those
keys while the dialog is open (Option D) would remove the open-dialog half, at the cost of breaking typing messages
starting with those letters. With the notice right above the prompt and easy retraction, the tradeoff is small.

#### Doubts

A sensible person could easily prefer D. While a permission request is uncovered, you already can't start a prompt with
`y`, `a`, `n`, or digits without answering it, so very few people will try to start a message with those letters while
both are open, whereas a reflex `y` or `Up` when an approval dialog pops up is realistic.

Option: B Confidence: unsure Limits: small

### Q3: C, final answer

#### As the user

I'm looking at an Antigravity (Farhelm) session waiting for permission to run a command when an approval dialog from
another session opens at the top of my tall window. The permission request stays in plain view, its buttons turn dim,
and the shortcut line disappears with no explanation. I want Farhelm to tell me right on the permission bar that I need
to answer the approval above first, while still letting me type normally in the prompt if I want to write a follow-up
message.

#### Decision

Show a short explanation where the shortcut line was—such as "Answer the approval above first"—and keep letting keys
type into the prompt while the approval dialog is open.

#### Why

The real confusion is dimmed buttons with no reason given; replacing the hidden line in the space `ask_bar` already
reserves fixes that cleanly with no layout shift.

Swallowing `y`, `a`, `n`, digits, or arrows (Option D) is worse even though those keys don't start a prompt while an
uncovered request is ready. Once the approval dialog hides the shortcut hints and dims the buttons, silently dropping
the first letter of "no, wait…" or "actually…" in a focused prompt feels like a broken keyboard and contradicts keeping
the prompt usable. Moreover, those keys already type into the prompt during the 0.4-second safety wait right after
closing the dialog (and while reconnecting), so swallowing them only while the dialog is open wouldn't even eliminate
stray letters for a fast user. With Q3's line visible, a stray "y" is easy to spot and backspace, the bar shows `Alt`
plus a digit once the dialog closes, and Escape takes back an accidental queued send.

#### What the user would still run into

Pressing `y`, `a`, `n`, a digit, or `Up` by habit just as the dialog arrives puts text into the prompt, disabling plain
`y`/`n`/`Enter` answers until cleared (Escape retracts an accidental queued send). Swallowing keys while the dialog is
open would remove part of this at the cost of silently dropping letters while typing; with the explanation line and easy
recovery, the tradeoff is small.

#### Doubts

If stray letters from reflex presses turn out to be a frequent complaint in real use, swallowing keys could be revisited
later.

#### What changed

Kept B and moved from `unsure` to `confident`. Member A's point that `Alt`+digit hints immediately show the way out once
the dialog clears, plus the chair's confirmation that keys already type during the 0.4-second wait after closing the
dialog, convinced me that swallowing keys only while the dialog is open creates a confusing special case without cleanly
solving reflex presses.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I run several agents. One asks to start a session while another waits for permission to run a command. I answer the
dialog at the top, then the request below. That order feels natural. If I ignore the dialog, my other Antigravity
sessions wait too, which is odd when it came from an unrelated session. But the dialog is in front of me whichever
session I open, and Deny is always there.

#### Decision

Nothing more is needed once the text from Q3 is added.

#### Why

With that text I know what is holding things up and how to clear it. The dialog can be answered from anywhere in the
app, so I'm never stuck waiting out the nine minutes.

The report's remaining points don't need separate work. The outdated docs pages already have a note for the next
refresh. Up and Down should keep going to the prompt, for the same reason as letters in Q3. The dimmed look is the one
already used while reconnecting. It should be looked at once when the new text is added.

#### What the user would still run into

- One unanswered dialog holds back requests in every Antigravity (Farhelm) session. Nothing fundamental requires this;
  Farhelm could check whether the two actually overlap. The maintainer chose the simpler, safer rule, and one answer
  clears it, so I don't think it would bother most people.
- If I answer the dialog and press `y` within 0.4 seconds, it types a "y". Some pause is needed so that I don't approve
  something I haven't read. Typing the letter is a choice, but a visible and easily undone one.

#### Doubts

Someone whose agents ask for approvals constantly could find the blanket hold tiresome. Nobody has measured how often
both happen at once.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I hover over a dim button to learn why it's dim, and it should tell me. Then I answer the dialog, the buttons light up,
and I press `y` at once. A letter appears in my prompt. The next time I'm slower and it works. Nothing on screen ever
showed a pause, so I'd conclude that the answer keys are unreliable.

#### Decision

Do both, together with the line from Q3:

- While a dialog is open, the buttons' hover text and spoken name say to answer the approval above first. The spoken
  name still includes the option.
- The buttons stay dimmed and the answer keys hidden until the request can really be answered. This applies always, not
  only after a dialog closes.

Leave the mouse pointer alone.

#### Why

The first part gives the same explanation as Q3 in the other places people look for it. It isn't worth a change of its
own.

The second part makes the pause visible. It won't rescue a key pressed too early, but it shows that there is a moment to
wait for. Farhelm's own approval dialogs already behave this way, for longer. "Looks ready only when it is ready" is
also a simpler rule than a special case for closing dialogs. It could be done on its own, but the same part of the
screen is being changed anyway.

The pointer follows an app-wide rule for busy buttons, so any change belongs there.

#### What the user would still run into

- A key pressed within the 0.4 seconds still types into the prompt. The pause is necessary. The typing could be avoided
  by dropping the key, but that would lose letters silently.
- The highlighted button keeps its ordinary pointer. This is avoidable but trivial.
- A dialog from an unrelated session holds up my request. I don't think this matters much to a typical user, because
  answering or denying it takes a moment and Q3's line says so. Checking for actual overlap would avoid it, but the
  maintainer has decided that.

#### Doubts

Every new request would light up after a brief dim moment. Someone should look at it to make sure it feels crisp and not
sluggish. If it feels sluggish, keep it only after a dialog closes.

#### What changed

I dropped my objection to showing the pause. After a dialog closes there is no flicker, because the buttons are already
dim and simply light up later. My other argument, that it wouldn't stop a fast key press, is true but missed the point:
without any sign of the pause, the user can't learn why the key sometimes fails.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I answer the last approval and immediately turn back to the command I was reading. Its buttons light up and the shortcut
line says `y` allows it. I press `y` and get another letter in my prompt. There was nothing on screen telling me I was
still too early.

I'd run into the same surprise returning to a session with a request waiting.

#### Decision

Keep the buttons visibly unavailable and the answer shortcuts hidden until the 0.4-second safety pause actually ends. Do
this whenever a permission request becomes visible again, and keep the highlighted choice where I left it.

#### Why

The current appearance promises that answers work before they do. The code restores the buttons and hints immediately
when the last approval disappears. The tests explicitly expect that appearance, even though the safety pause still
prevents an answer.

Farhelm already knows when the pause ends. Its own approval dialogs also have a timed pause before their buttons become
available. Making the permission request's appearance follow its actual readiness is worth the extra redraw.

The documentation correction is already recorded for the next refresh.

#### What the user would still run into

A request from another host can hold up my work until I decide it, potentially for minutes. Further requests can extend
that. This is avoidable and could bother someone supervising several agents who needs time to investigate one request.
Removing the interruption while preserving the settled rule would require a way to set approvals aside, close their
dialogs and reliably find them again.

#### Doubts

I wouldn't add that deferral mechanism without better evidence about how often users need it. I'd fix the misleading
readiness cue regardless.

Option: B Confidence: confident Limits: avoidable

### Q4: B, final answer

#### As the user

I answer the approval dialog and watch the permission buttons light up. I press `y` immediately and get a letter in my
prompt. I'd wonder why Farhelm offered a shortcut that didn't work.

If I hover over a dimmed button or reach it with a screen reader, I expect to learn what's preventing me from answering.

#### Decision

Always keep the permission buttons dimmed and the shortcuts hidden until the 0.4-second pause ends. While an approval
dialog waits, explain the reason in the buttons' hover text and spoken names, and give every unavailable answer the same
unavailable pointer.

#### Why

A highlight tells me which answer I've selected. Whether I can send it is a separate question.

Farhelm's own approval dialogs already show their safety pause this way. After closing a dialog, this change simply
delays the existing transition. For newly appearing or returning requests, one transition is worth having a reliable
indication that answers now work.

Showing the pause is worthwhile independently. Accurate spoken feedback also matters independently of the visible
explanation. I'd deliver the hover and pointer corrections alongside Q3 and check the result visually.

#### What the user would still run into

A key pressed during the pause still types. Preventing that would require interrupting ordinary typing, which I wouldn't
do.

I still think the unrelated-session hold could bother a typical user running several agents. Answering or denying
immediately is easy when the decision is obvious. Sometimes the user needs to investigate before deciding and wants to
continue other work meanwhile.

#### Doubts

The transition on newly arriving requests could feel distracting. I'd check it with several consecutive requests.

#### What changed

I retain B. A's observation that dimming cannot stop a reflex press is correct, but someone who waits for the buttons to
light up should be able to trust that cue. The chair confirmed that Farhelm already follows this convention for its own
approvals.

Option: B Confidence: confident Limits: avoidable

### Q4: C, first answer

#### As the user

An approval dialog is open at the top of Farhelm while my Antigravity session has a permission request at the bottom.
The permission buttons look dimmed. If I hover over "Allow once" to see why clicking does nothing, a tooltip still tells
me "Send this answer to the agent"—and on the highlighted button, my cursor still looks clickable while the buttons
beside it show a not-allowed cursor. If I'm using Tab or a screen reader, nothing on those buttons says they are waiting
on the approval dialog above.

#### Decision

While an approval dialog is open, change the dimmed permission buttons' hover help and accessible name to explain that
the approval dialog above must be answered first, make all dimmed buttons show a consistent unavailable cursor, and
check the dimmed bar visually.

#### Why

In `direct_agent/view.rs`, `ask_bar` sets `.busy(true)` on the buttons while leaving
`HoverHelp::tooltip("Send this answer to the agent")` and the bare option label as the accessible name. `Button::busy`
deliberately keeps hover help and Tab focus so unavailable buttons can explain _why_ they cannot act; leaving the active
tooltip contradicts what the button does, and omitting the reason from the accessible name leaves assistive-technology
users without the explanation. Meanwhile, `Button::busy` only sets `cursor: not-allowed` on neutral buttons, not on the
highlighted primary option, and the dimmed look was added after code review without ever being checked by eye. Fixing
all three in `ask_bar` (and verifying with a visual check) is small and clean.

The report's other leftovers need no extra action: the docs note is already queued in `website/docs-notes.d/`, and
updating the internal effort brief can wait until that effort is touched.

#### What the user would still run into

An unanswered approval dialog from any session or host holds back permission requests in every Antigravity session until
answered or expired (up to nine minutes), even when the two don't overlap; that was already settled to avoid layout
races. Also, keyboard users still have no dedicated shortcut to jump to or answer an open approval dialog (`R-54J4H`),
so being told to answer the approval above forces clicking or tabbing through controls. Removing that requires settling
app-wide approval shortcuts, which is a separate decision; since clicking approval dialogs is already how Farhelm works
today, the extra friction here is small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

An approval dialog is open at the top while my Antigravity session waits for permission at the bottom. Hovering a dimmed
button still tells me "Send this answer to the agent" (and only the highlighted button keeps a clickable pointer), while
screen-reader and Tab users hear nothing about the waiting approval. Then, the instant I answer the approval dialog, the
permission buttons light up and show `y` allows—yet for the next 0.4 seconds, clicking does nothing and pressing `y`
types a "y" into my prompt.

#### Decision

Do two things:

1. **Always keep permission buttons visibly dimmed and answer shortcuts hidden until the 0.4-second safety pause
   ends**—when a request first appears, when returning to it, and after closing an approval dialog—**worth doing on its
   own** (and cleanly paired with Q3).
2. **While an approval dialog is open, update the dimmed buttons' hover text and spoken name to say to answer the
   approval above first (keeping each option's own name), give all dimmed buttons the same unavailable mouse pointer,
   and check the dimmed bar visually**—**worth doing together with Q3's line**, not as standalone work.

#### Why

Showing the 0.4-second pause **always** beats "after a dialog closes only" and "not at all." After an approval dialog
closes, the buttons are already dimmed, so keeping them dimmed 0.4 seconds longer adds no flicker and removes a glaring
false green light right when the user returns to answer. Applying the same rule on first arrival and return matches how
Farhelm's own approval dialogs already stay dimmed through their 0.7-second pause (`approvals/region.rs`), avoiding an
arbitrary inconsistency where only one kind of cover shows the pause. Even though a blind reflex keypress still types
into the prompt, anyone actually looking at the buttons stops being promised an action that fails silently.

Updating the hover tooltip, spoken name, and primary-button pointer alongside Q3 is tiny and removes direct
contradictions between the new Q3 line and the buttons right above it (the pointer mismatch only happens because
`Button::busy` skips `Tier::Primary` even though all busy buttons draw identically dimmed).

#### What the user would still run into

An unanswered approval dialog from another session or host blocks permission requests in every Antigravity session for
up to nine minutes (extended by new approvals), even when they don't overlap. For a typical user this is a small
inconvenience rather than a major blocker: the dialog sits in front of them whichever session is open, and answering or
denying it clears the hold immediately; it only bites when someone wants to leave an approval sitting open while
continuing to approve commands elsewhere. Keyboard users also still lack a shortcut to jump to an open approval dialog
(`R-54J4H`), which is a small pre-existing friction already present across Farhelm.

#### Doubts

Dimming newly arrived requests for 0.4 seconds is a slight visual change on every request; checking it by eye will
confirm it feels as natural as approval cards' 0.7-second pause.

#### What changed

Held B on all points. Member A's concern about flicker on first arrival is outweighed by Farhelm's own 0.7-second dimmed
pause on approval dialogs, and doing it only after approval dialogs close would leave an odd inconsistency across
identical 0.4-second guards. I kept `Limits: small` on the cross-session hold because answering or denying the visible
dialog is immediate for most users.

Option: B Confidence: confident Limits: small

## Maintainer review

Agreed, without giving a reason.
