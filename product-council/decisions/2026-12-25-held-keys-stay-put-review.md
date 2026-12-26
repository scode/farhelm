# Follow-ups after keeping held keys where they were pressed

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of held-keys-stay-put
- Commit: b13e90639aa833865f2b3c8af45a1d47fcafc23c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Holding a key down across a focus change (such as pressing Enter on a sidebar session, holding a key on a button that
disappears, or holding a key ending a quick-launch sequence) no longer spills repeated keypresses into the agent or New
session dialog. In addition, agent permission requests in Farhelm's own interface now pause answers for 0.4 seconds
right after the message box is cleared (for example after sending a message), so a quick second Enter cannot approve a
waiting request. Three follow-up questions came out of reviewing what landed:

1. **Linux quick-launch prefix + early Shift release:** Code reading raised a concern that holding the Linux
   quick-launch shortcut and releasing Shift early might turn the repeated presses into another shortcut that cancels
   the sequence and leaks into the terminal. Should Farhelm fix this or leave it alone?
2. **Wayland and macOS input-method held-key gaps:** Some Wayland input methods deliver repeated plain letters as fresh
   presses without marking them as repeats, and code reading found two unobserved macOS input-method edge cases (moving
   focus onto unfinished composition text, or a shell tab exiting mid-hold after typing only via an input method).
   Should Farhelm leave both alone, investigate on a real Mac, or fix the macOS cases now?
3. **Anything else needed now that this has landed:** Does anything else in what landed need a follow-up or fix
   (excluding slow double-clicks on permission requests, which are considered separately)?

## As the user

1. On Linux, pressing the quick-launch shortcut, holding it a moment too long, and letting go of Shift early keeps the
   launch bar open and sends nothing into the terminal—the feared misfire does not actually happen on Linux.
2. Typing Japanese or Chinese with an input method on Wayland can still emit a few extra letters if focus jumps mid-hold
   because the system does not mark them as repeats. On a Mac, ordinary held keys (including Backspace through a
   composition) already work, and the two theoretical edge cases require unlikely combinations that nobody has seen.
3. Holding Enter on a session, holding a key on a vanishing button, holding the key that ends a quick-launch sequence,
   or tapping Enter twice right after sending a message while a permission request waits all behave as expected, while
   Tab and arrow keys still move smoothly when held.

## Decision

1. **Linux quick-launch prefix + early Shift release — confident:** Leave it alone and schedule no follow-up. The
   misfire does not occur in Farhelm on Linux.
   - _Limits:_ None.
2. **Wayland and macOS input-method gaps — tentative:** Recommend leaving both alone for now—accepting the Wayland OS
   limit and waiting for a real-world report before touching the two unobserved macOS input-method edge cases.
   - _Limits:_ On Wayland, held plain letters from some input methods can still type after focus moves (necessary: the
     Wayland input system does not report repeats for those letters). On macOS, the two theoretical edge cases remain
     possible (avoidable by tracking input-method keys separately and testing on a real Mac; small because neither has
     been observed and the tab-closing case requires typing zero ordinary keys after clicking into the tab).
3. **Anything else — confident:** Nothing else needs to happen beyond the separate permission-request double-click
   question.
   - _Limits:_ A fresh second press after a control disappears still reaches the agent (necessary: indistinguishable
     from deliberate typing, and the maintainer chose fresh presses to count immediately); deliberate answers within 0.4
     seconds of sending or clearing a message wait while the request is visibly dimmed (necessary).

## Why

1. Verified in `vendor/gpui_platform_linux/src/linux/wayland/client.rs:2278-2304`: GPUI's bundled Wayland client
   constructs one `KeyDownEvent` (including `Shift`) at initial key-down and dispatches `input.clone()` on each repeat
   timer tick. Releasing `Shift` while holding `Ctrl+X` does not alter the repeated keystroke on Linux Wayland, so
   `templates/armed.rs` keeps seeing the prefix and consumes it. (On macOS, releasing `Cmd` leaves plain `X`, which is
   also consumed.)
2. Wayland's `zwp_text_input_v3::Event::CommitString` provides no repeat flag, so timing heuristics would drop real
   typing. On macOS, altering event dispatch before AppKit's `inputContext handleEvent:` risks breaking everyday CJK
   editing (as the landing already had to fix for Backspace) without a real Mac reproducer, and the tab-closing case
   requires clicking a tab, pressing zero non-IME keys (neither Enter nor Ctrl+D), holding an IME key, and having the
   shell exit mid-hold.
3. The focus-change guard (`focus::key_held_from_elsewhere`), walking-key exceptions, and empty-draft permission pause
   are cohesive, and the four same-focus held-key findings from the report have already been triaged and addressed on
   main.

## Where the members differed

- **Q1:** In round 1, A and B checked Wayland's repeat timer and chose Option A (no misfire occurs), while C assumed
  Linux updated modifiers on repeat like macOS and chose Option B. In round 2, C verified the Wayland source and moved
  to Option A.
- **Q2:** In both rounds, A and C chose Option A (leave both alone unless a real Mac report appears), while B stayed
  unsure on Option B (plan a focused Mac check of the tab-closing case, since `note_ime_press` leaves `last_press` empty
  after a click). The best argument against A is that clicking a tab and typing through an IME is normal CJK usage and
  macOS does supply an `is_held` flag.
- **Q3:** All three members agreed unanimously and confidently on Option A from round 1.

## Members' answers

### Q1: A, first answer

#### As the user

I press Ctrl+Shift+X over my agent's terminal, keep X down a moment too long, and let go of Shift first. If that
cancelled the sequence, the template name I type next would go to my agent, and Enter would submit it. I'd care about
that.

But as far as I can tell it doesn't happen on Linux. The sequence just stays open.

#### Decision

Change nothing and queue nothing. The problem described doesn't occur in the Farhelm we ship.

#### Why

The report says this was found by reading the code, and it missed how Linux key repeats are made. Farhelm supports only
Wayland, where the app produces the repeats itself. The bundled interface toolkit copies the original press, Shift
included, and sends that same copy until X comes up. Letting go of Shift doesn't alter it. Farhelm sees Ctrl+Shift+X
held, recognizes the prefix, and ignores it.

Newer Wayland versions let the desktop send repeats, but Farhelm doesn't ask for a version that does.

On a Mac, repeats do change when a modifier is released. There the shortcut is Cmd+X, and letting go of Cmd leaves a
held plain X, which an open sequence already ignores.

If the misfire were real, I would choose B: the fix is small, and text reaching an agent by accident is serious.

#### What the user would still run into

None.

#### Doubts

I read the code and didn't run it. An unusual input method that re-sends shortcut keys itself could behave differently.
A toolkit upgrade could also change this, so one test of a repeat after Shift is released would be cheap insurance.

Option: A Confidence: confident Limits: none

### Q1: A, final answer

#### As the user

I press Ctrl+Shift+X, hesitate over the template name, and let go of Shift before X. I expect the launch bar to stay
open and nothing to reach my agent. On Linux, that is what the code does today.

#### Decision

Change nothing and queue nothing. The misfire doesn't occur in the Farhelm we ship.

#### Why

C is right that a held Ctrl+X would cancel the sequence and reach the terminal. But Linux never delivers that event
here. The app makes its own repeats, and each one is a copy of the original press with Shift still in it. Farhelm
recognizes it as the prefix and ignores it.

The same applies to the other shortcuts C wants covered, because their repeats are copies too. A follow-up would add
state to the key handling to stop an event nobody receives.

#### What the user would still run into

None.

#### Doubts

I read the code and didn't run it. A future toolkit upgrade could change how repeats are made, so whoever does one
should check this.

#### What changed

Nothing. The strongest argument for B was that text could leak into a live agent, which would be serious. It depends on
the repeat losing Shift, and the chair confirmed that it doesn't.

Option: A Confidence: confident Limits: none

### Q1: B, first answer

#### As the user

I press Ctrl+Shift+X to start a quick launch, then hesitate while remembering the template name. I release Shift
slightly before X. I'd expect the launch indicator to stay up and the terminal to receive nothing. Having my next few
letters go into the terminal instead would be particularly surprising.

#### Decision

Leave this alone. The Linux version already handles this sequence correctly.

#### Why

The report appears to have mistaken a hypothetical sequence of keyboard events for one Linux actually delivers.

Farhelm's Linux desktop requires Wayland. Its bundled Wayland implementation in
`vendor/gpui_platform_linux/src/linux/wayland/client.rs` constructs the repeating event from the original keystroke,
including its modifiers, when the key first goes down. Each repeat sends a copy of that event. Releasing Shift doesn't
turn the repeating Ctrl+Shift+X into Ctrl+X.

The quick-launch handler in `templates/armed.rs` consumes held repeats of the original prefix without cancelling the
sequence. There's also an existing test for modifier changes followed by held prefix repeats.

The handler would indeed cancel if it received the changed shortcut described in the brief. I found no reason to expect
that event from the supported Linux keyboard path.

#### What the user would still run into

None for the reported gesture. Input methods that deliver text separately are covered by Q2.

#### Doubts

A future change to how Wayland repeats are generated could invalidate this conclusion. I checked the implementation
without running the app.

Option: A Confidence: confident Limits: none

### Q1: B, final answer

#### As the user

I press Ctrl+Shift+X over a terminal, pause while remembering a template name, and release Shift before X. I expect the
launch indicator to stay up and my next letters to go into the sequence. An accidental terminal shortcut would be a
serious surprise.

#### Decision

Leave this alone. The supported Linux desktop already handles that gesture correctly.

#### Why

The Wayland implementation constructs the repeating keyboard event when the original key goes down. Every repeat reuses
that event, including its original modifiers. Releasing Shift cannot turn the repeating Ctrl+Shift+X into Ctrl+X.

The same reasoning applies to the other Ctrl+Shift shortcuts used inside a sequence. The sequence handler already
consumes their unchanged repeats.

Matching physical keys would make sense if the platform supplied the changed shortcut described in the brief. Adding
that machinery today would address an event sequence the supported Linux implementation doesn't produce.

#### What the user would still run into

None for this gesture.

#### Doubts

A future change to how the desktop framework generates repeats could change the conclusion.

#### What changed

C correctly identified what the sequence handler would do with a held Ctrl+X. The verified Wayland implementation
establishes why it won't receive that event from this gesture. That settles the question for me.

Option: A Confidence: confident Limits: none

### Q1: C, first answer

#### As the user

On Linux, I press Ctrl+Shift+X to start a quick-launch sequence, pause for a beat while thinking of the template name,
and lift my pinky off Shift before letting go of Ctrl and X. Suddenly the launch pill disappears and Ctrl+X fires
straight into my active terminal—where it can exit nano, trigger a readline or editor command, or combine with the
template letter I type next. Lifting Ctrl first doesn't do this, and lifting Cmd first on a Mac doesn't either. I'd
expect relaxing Shift slightly early while holding the shortcut to keep the sequence open and leak nothing into my
terminal.

#### Decision

Plan a follow-up so that holding the Linux quick-launch prefix—or any other Ctrl+Shift shortcut used inside a launch
sequence—and releasing Shift early keeps the sequence open and sends nothing to the terminal.

#### Why

On Linux, `Ctrl+Shift+X` becomes `Ctrl+X` when Shift comes up early. In `templates/armed.rs`, `on_key` treats any held
repeat classified as `Key::Other` as a cancel-and-pass-through, whereas releasing Ctrl (`Shift+X`) or macOS Cmd (`X`)
classifies as `Key::Input` and is harmlessly consumed. The same happens for `Ctrl+Shift+P` and `Ctrl+Shift+digit` chords
inside an armed sequence.

Sending an unintended `Ctrl+X` or `Ctrl+P` into a live terminal or agent violates the maintainer's stray-input
principle, and the fix is small: `actions::same_key` already exists from `#6128` to match held repeats by physical key
after modifiers drop, so `Armed` can track the physical key of the starting prefix (and latest consumed sequence key)
and consume its held repeats. Because this is pre-existing rather than a regression, planning a small follow-up keeps it
scoped cleanly with its spec check.

#### What the user would still run into

None. Pressing a different fresh key still cancels the sequence and goes to its normal target immediately.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q1: C, final answer

#### As the user

On Linux, I press Ctrl+Shift+X to start a quick-launch sequence, hold X a beat too long while thinking of the template
name, and let go of Shift first. Because Linux keeps repeating the shortcut I originally pressed rather than turning it
into Ctrl+X, the sequence stays open and nothing leaks into my terminal.

#### Decision

Leave it alone and queue nothing. The misfire described does not occur in Farhelm on Linux.

#### Why

In `vendor/gpui_platform_linux/src/linux/wayland/client.rs:2278-2304`, GPUI's bundled Wayland client builds one
`KeyDownEvent` (with Shift included) at initial key-down and dispatches `input.clone()` on each repeat timer tick until
the key comes up. Because Farhelm on Linux runs only on Wayland, releasing Shift while holding Ctrl+X never changes the
repeating keystroke into Ctrl+X; `templates/armed.rs` sees repeated `Key::Prefix` events and consumes them without
cancelling. On macOS, releasing Cmd leaves plain X (`Key::Input`), which `on_key` already consumes.

#### What the user would still run into

None.

#### Doubts

A future GPUI or Wayland upgrade that switches to compositor-driven repeats or recalculates modifiers on each repeat
could make this misfire real, so it is worth keeping in mind if key repeat handling is ever changed.

#### What changed

Changed from Option B to Option A after checking `vendor/gpui_platform_linux/src/linux/wayland/client.rs:2278-2304` and
Members A and B's findings. In Round 1 I assumed Linux repeats updated modifiers on release like macOS AppKit does;
since Wayland clones the initial keystroke, there is no real bug to fix.

Option: A Confidence: confident Limits: none

### Q2: A, first answer

#### As the user

I type Japanese or Chinese. For this to affect me, I must be holding a key at the moment focus moves elsewhere, such as
when a tab closes. On Linux I might get a few extra letters where focus landed, which I'd see and delete.

On a Mac I also need half-composed text waiting in the destination, or a tab that closes mid-hold after I clicked into
it and typed only through the input method. I struggle to picture meeting either.

#### Decision

Leave both. Ordinary held keys, including Backspace held through a composition, already behave.

#### Why

On Wayland, these input methods hand Farhelm finished text with no sign that a key is held. A repeat and a deliberate
second press look identical. Guessing from timing would swallow real typing, which is worse.

The Mac cases each need several unlikely things at once. Nobody has seen either, and the reviewer wasn't sure the first
can happen. The landing already fixed the input-method problem people would plausibly meet. More special cases here
would add subtle states to code that every keystroke passes through.

#### What the user would still run into

- **Linux:** a held letter can type a few extra characters after focus moves. This is necessary, because the system
  doesn't report the hold.
- **Mac:** a held key might act in the new place in those two cases. This isn't fundamental. Removing it would take
  tracking input-method keys separately and testing on a real Mac. A typical user wouldn't meet it.

#### Doubts

If the held key were Enter, the Mac cases could submit a draft, which is worse than stray letters. A real report should
reopen this.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I type Japanese on a Mac and hold Backspace in a shell tab. The shell happens to exit at that moment, and the repeats
delete a few characters from the draft in the session underneath. I'd be annoyed, but I'd see it and let go.

I can't picture this happening more than once in years. I'd be much angrier if a fix made Backspace stop halfway through
ordinary typing.

#### Decision

Leave both. Reopen the Mac cases if someone reports one or a Mac check happens to show one.

#### Why

B's example needs a lot at once. I must have clicked into the tab, typed only through the input method since then, and
be holding a key when the shell exits by itself. The usual ways to end a shell, Enter after a command or Ctrl+D, are
normally ordinary key presses, which bring the protection back.

The other case also needs half-finished text waiting where focus lands, and nobody knows whether a Mac allows that.

A special investigation costs more than either case justifies. Changing this code also risks the common experience: the
landing already had to repair Backspace stopping too early.

#### What the user would still run into

- **Linux:** held letters from some input methods can type after focus moves. This is necessary, because the system
  doesn't say that the key is held.
- **Mac:** a held key could act in the new place in those two cases. This is avoidable by tracking input-method keys
  separately and testing on a Mac. It is small, because it needs that whole combination and the effect stops when I let
  go.

#### Doubts

Held Enter could submit a draft, which is worse than a few lost characters.

#### What changed

B is right that the tab case is a concrete gap in the code, not just a theory. That didn't change my answer, because the
ordinary ways of closing a shell avoid it.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I'm writing Japanese in a session. I hold Backspace to remove a few characters, and the shell I'm working in exits. I
don't want Backspace to start deleting the draft in the session underneath.

I'd also be frustrated if Backspace routinely stopped halfway through deleting text because I'd been using Japanese
input.

#### Decision

Plan a focused investigation on a real Mac and fix any confirmed spillover that Farhelm can prevent. Accept the Wayland
limitation where the input method supplies no evidence that a letter is repeating.

#### Why

The two platforms give Farhelm different information.

On Wayland, a single ASCII character committed by an input method arrives without physical key identity and is marked as
a fresh press. Guessing by timing risks dropping intentional typing.

On macOS, Farhelm does receive a repeat indicator when the input method consumes a key. The current focus handling
records where that happened, even for repeats, and a preceding click can leave it without an ordinary keypress to
compare against. There is something concrete to investigate.

The Mac implementation also offers some keys to the input method before Farhelm gets a chance to intercept them.
Establish which cases actually occur, then check both the unwanted spillover and ordinary Backspace through the end of a
composition.

#### What the user would still run into

Repeated letters can cross a focus change when Wayland supplies only indistinguishable text. Preventing that reliably
requires information the input method doesn't provide.

#### Doubts

I couldn't establish whether unfinished composition survives the relevant Mac focus changes or whether both reported
cases occur in practice.

Option: B Confidence: unsure Limits: necessary

### Q2: B, final answer

#### As the user

I'm composing Japanese text and holding Backspace when my shell tab exits. I wouldn't want the remaining repeats to
start deleting a draft in the next tab.

I'd also be frustrated if an attempted fix made Backspace stop working halfway through deleting a composition.

#### Decision

Accept the Wayland limitation. Plan a focused Mac investigation of the tab-closing case and check the
unfinished-composition case during the same investigation. Make changes only for behavior that can be demonstrated.

#### Why

Wayland supplies some committed letters without physical key identity or repeat information. Guessing which ones are
repeats would risk dropping intentional typing.

The Mac tab-closing case has a concrete explanation. Clicking clears the record of the last ordinary keypress. Keys
consumed by the input method update the recorded destination but leave that record empty, so the repeat check can stand
down after focus moves.

The necessary coincidence is the tab exiting during a hold. Clicking into a terminal and then typing through an input
method is ordinary use for someone who relies on one.

The unfinished-composition case is less convincing. I wouldn't change the platform's handling of composition without
evidence from a real Mac.

#### What the user would still run into

On Wayland, a held letter can still type after focus moves when the input method supplies no distinguishing information.
That limitation is necessary.

#### Doubts

The Mac cases remain unobserved. I don't know whether either produces consequential input in practice.

#### What changed

A and C persuaded me to narrow the investigation around the tab-closing case. Their concern about speculative changes to
everyday composition handling is sound. A targeted reproduction attempt is worthwhile precisely because it can settle
that question without introducing those changes.

Option: B Confidence: unsure Limits: necessary

### Q2: C, first answer

#### As the user

On Linux with Wayland and an input method, if I hold a plain letter down while focus jumps to a terminal, a repeat can
still type there. On a Mac using a Japanese or Chinese input method, two theoretical corner cases might let a held key
act where focus lands—if the destination somehow already had unfinished composition text sitting in it, or if I clicked
into a shell tab, typed exclusively through the input method without pressing any other key, and the shell exited in the
exact moment I was holding a key. Neither Mac case has ever been observed.

#### Decision

Leave both alone for good: accept the Wayland input-method limit and do not spend effort on the two unobserved macOS
input-method edge cases unless a real Mac user hits them.

#### Why

On Wayland, `zwp_text_input_v3::Event::CommitString` sends only text with no repeat flag
(`vendor/gpui_platform_linux/src/linux/wayland/client.rs`), so Farhelm has no way to distinguish a held letter from fast
deliberate typing.

On macOS, both remaining cases require unlikely combinations and have never been seen on real hardware. Blocking repeats
when the destination already has marked text would mean intercepting events in vendored GPUI before AppKit's
`inputContext handleEvent:` (`vendor/gpui_platform_macos/src/window.rs`), risking regressions in real CJK editing with
no Mac available to verify it; it isn't even clear AppKit leaves marked text alive across focus changes. The tab-exit
case only occurs if the user clicked into a shell tab, pressed zero non-IME keys since clicking, held an IME key, and
the shell exited mid-hold (`note_ime_press` leaves `last_press` as `None`). Investing in speculative IME fixes without a
real Mac fails the cost-versus-likelihood test.

#### What the user would still run into

- Held plain letters via some Wayland input methods can still type after focus moves. Necessary: Wayland's text-input
  protocol does not report repeats.
- The two macOS IME corner cases remain theoretically possible. The tab-exit case is avoidable with a separate flag
  distinguishing IME keys from clicks in `MovedOn`, and the pre-existing composition case would require platform-layer
  changes; neither is plausible for a typical user to run into, so they are small.

#### Doubts

None of the macOS IME changes in this plan were tested on a real Mac; if a real Mac check later turns up an IME bug, it
should be fixed from that reproducer.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I type Japanese or Chinese with an input method. On Wayland, holding a plain letter while focus jumps to a terminal can
still type a few stray letters there. On a Mac, two theoretical corner cases could let a held key spill across a focus
move: if the destination somehow already had unfinished composition text waiting in it, or if I clicked into a shell
tab, typed exclusively through the input method with no other keys, and the shell exited at the exact moment I held a
key. Neither Mac case has ever been seen in practice, and ordinary Backspace held through a composition already works.

#### Decision

Leave both alone for good: accept the Wayland limit and wait for a real-world report before touching the two unobserved
macOS input-method cases.

#### Why

On Wayland, `zwp_text_input_v3::Event::CommitString` reports only committed text with no repeat flag, so Farhelm cannot
distinguish repeats from fast deliberate typing.

On macOS, both remaining cases require improbable coincidences. Blocking repeats before a destination's unfinished
composition would mean altering event dispatch in vendored GPUI ahead of AppKit's `inputContext handleEvent:`, risking
regressions in everyday CJK input without clear evidence AppKit even preserves marked text across focus changes. The
tab-exit case requires clicking a tab, pressing zero non-IME keys, holding an IME key, and having the shell die
mid-hold. With no Mac runner available to normal plan execution, spending dedicated Mac investigation time on
unconfirmed edge cases isn't justified.

#### What the user would still run into

- **Wayland:** held plain letters through some input methods can still type after focus moves. Necessary: the Wayland
  text-input protocol does not report repeats.
- **macOS:** the two unobserved IME edge cases remain theoretically possible. The tab-exit case could be avoided with a
  separate click-vs-IME flag in `MovedOn`, and the pre-existing composition case would need platform-layer changes, but
  neither is plausible for a typical user to encounter (`small`).

#### Doubts

None of the plan's macOS IME changes have been run on a real Mac; if a real user hits an IME spillover or broken
Backspace, that reproducer should immediately reopen this.

#### What changed

Held Option A, `confident`, and `Limits: small`. Member B's strongest point is that macOS does supply an `is_held` flag
and the `focus.rs` gaps exist on paper, making a real-Mac check concrete. I wasn't persuaded because normal runs have no
Mac available and both scenarios require an unlikely stack of conditions never seen in practice; chasing them
speculatively isn't worth the cost or the risk to ordinary CJK editing.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I hold Enter a little too long on a session, and it opens without anything being sent. I object to a permission request,
tap Enter twice, and the request is still waiting. Tab and the arrows still move while held. That is what I'd want, and
I don't notice anything missing.

If I tap Enter a second time after a button has gone, that press reaches my agent. I might regret it, but I did press
it.

#### Decision

Nothing else needs to happen for this plan.

#### Why

The four accidents behind the plan are fixed, and the related held-key findings already have decisions. At least one of
those, a held Escape closing more than one thing, has since been fixed on main.

I looked for a wider version of Q1: other Linux shortcuts that might leak when Shift is released early. The same fact
rules them out, because the repeats keep the original keys.

The plan hasn't been tried on a real Mac. That is worth including the next time someone tests there, but it doesn't
justify a plan without a symptom. Tests imitate the Mac's key events.

#### What the user would still run into

- **A new press of Enter can reach the agent after a control disappears.** This is necessary, because Farhelm can't tell
  it from deliberate typing. The maintainer also chose that new presses count at once.
- **Answers wait 0.4 seconds after I send a message.** This is necessary to the protection, and the request is visibly
  dimmed meanwhile.

#### Doubts

The Mac behavior rests on imitated events. A real Mac could show something the tests don't.

Option: A Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

I open a session with Enter and start typing immediately. Sometimes I hold Enter slightly too long. Sometimes I
deliberately press it again because I already know what I want to send.

I also expect holding Tab to walk through controls and holding an arrow to keep moving through a list. I wouldn't want
those conveniences sacrificed to prevent accidental submissions.

#### Decision

Nothing further beyond Q1, Q2 and the permission-request question in Q4. Keep fresh keystrokes responsive and preserve
ordinary keyboard navigation.

#### Why

The current behavior makes a useful distinction between continuing a press and making another one. It prevents a held
key from following an automatic focus change into the terminal while preserving deliberate navigation. The permission
pause also covers clearing the message box through editing or removing the final attachment.

The brief is behind the checkout on the four same-focus findings. I found subsequent fixes for all four in the launcher
dismissal handling, sidebar drag cancellation, template name submission and launcher Cut handling.

I found no additional case in this work that warrants delaying ordinary typing or extending the pause generally.

#### What the user would still run into

A deliberate new press can reach a terminal immediately after a control disappears. Clicking into another field also
allows a held key to continue there. Those are established choices that preserve immediate keyboard use.

Someone intending to approve immediately after sending a message may have to press again during the brief pause. The
dimmed answers make that visible. A genuinely intended rapid second Enter and an accidental one can be
indistinguishable.

#### Doubts

None beyond the input-method cases in Q2.

Option: A Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

Holding Enter on a session row, holding a key on a button that vanishes, holding the key that ends a quick-launch
sequence, or tapping Enter twice right after sending a message while a permission request waits all now behave
predictably: held repeats stay put, fresh presses work immediately, and the permission bar visibly dims during its brief
pause while letting me keep typing.

#### Decision

Nothing else needs to happen for `held-keys-stay-put` beyond Q1, Q2, Q4, and the four same-focus held-key findings
already triaged.

#### Why

Checking the four landed commits (`b9eea6a2a`, `727950a7e`, `8e151ee70`, `5fb7c4acd`) and the landing fixes shows the
design is cohesive: `focus::key_held_from_elsewhere` handles every focus-change route in one place, `WALKING_KEYS`
preserves held Tab/arrow navigation outside terminals and direct-agent text inputs, `PHYSICAL_KEYS` runs before it so
held tab shortcuts keep repeating, and `RenderedAsk::drafted` plus `ask_ready` catches every way the message box can
empty—including clicks arriving before the next draw or held through the pause. Two of the four same-focus leftovers
(`held-escape-on-launcher-list-discards-draft` and drag-cancel Escape) have even landed since.

#### What the user would still run into

- A quick fresh second tap of Enter after opening a session or dismissing a button still types into the terminal.
  Necessary: Farhelm cannot tell a fast accidental second tap from deliberate typing.
- Deliberately clicking or pressing an answer key on a waiting permission request within 0.4 seconds of emptying the
  message box is ignored while the bar is dimmed. Necessary: the brief pause is what prevents double-Enter from
  approving a request.

#### Doubts

None of the macOS-specific paths (modifier-stripped repeats and IME handling) have been verified on real Mac hardware
yet; they rely on simulated events on Linux.

Option: A Confidence: confident Limits: necessary
