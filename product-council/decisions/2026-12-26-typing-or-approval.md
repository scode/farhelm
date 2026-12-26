# When can a chat keystroke grant permission?

- Outcome: confident
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `first-letter-answers-permission-request.md`, `second-enter-approves-permission-request.md`,
  `permission-interrupts-form-answer.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-26

## The question

When can a chat keystroke grant permission? Dec 24’s “ignore stray input everywhere” decision favored guards. The
current shortcuts intentionally resume after a pause.

## As the user

While an agent waits for permission, the first letter of a message or a second Enter can grant it, even when the user
was objecting.

## Decision

Keep plain letters and numbers in the editor. Start with no permission answer selected. Require an explicit selection
for Enter and clear it on edits, send or switching away. Keep clicks and modified shortcuts. Restore interrupted answers
without overwriting new text.

## Why

Time alone cannot distinguish typing from consent. Deliberate keyboard answers take an extra step but still work without
a mouse.

## Where the members differed

All three initially favored deliberate answers. Debate clarified what resets selection and how to preserve recalled
text, resolving the remaining doubt.

## Members' answers

### A, first answer

#### As the user

The agent asks to run something. The prompt box has the cursor, so I type "also run the tests". The "a" vanishes and I
have allowed that kind of command for good. Or I type "use the other folder", press Enter, see nothing happen, press
Enter again, and approve what I objected to. I would stop trusting Farhelm with permissions. I still want to approve
quickly from the keyboard.

#### Decision

Nothing is approved until I pick an answer. Plain letters and digits always type. No answer starts selected, so Enter
works only after I choose one with the arrows. Pressing it earlier says "Choose an answer first". Option or Alt with a
number still answers in one press, as do clicks.

If a request arrives while I'm writing in a form, my typing stays in that form until I turn to the request. A form that
was put away comes back afterwards, unless I've started a message.

#### Why

An unintended "always allow" can't be taken back. The existing pause catches only fast accidents, while these happen at
normal speed. "Nothing until you pick" is also easier to learn than a timer.

B keeps the second-Enter approval, which is close to the double-Enter case you already chose to fix.

#### What the user would still run into

- `y` and a bare Enter no longer approve. This is necessary, because they can't be told apart from typing or a stray
  press.
- On a Mac, Right Option with a number may cancel dictation instead of answering. Left Option works, and the dictation
  key can be changed, so it's small.

#### Doubts

Terminal agents accept a bare Enter, and heavy users may miss it. A milder version would drop the preselected answer
only after I've written something past the request. How often Antigravity asks permission while its form is open is
unknown.

Option: A Confidence: unsure Limits: small

### A, final answer

#### As the user

I type "use the other folder" and press Enter. My message is waiting, the box is empty, and the request is still there.
If I press Enter again, I'm nudging, not approving. The same goes for pressing Up to get my last message back.

If I'm halfway through a sentence in the agent's question form, I want to finish that sentence where I started it.

#### Decision

Plain letters and digits always type, and a request starts with no answer selected. Down enters the answers, the arrows
move between them, and Enter confirms. Until then, Up still recalls earlier messages.

**Typing, sending, clearing the box or leaving the session drops the selection.** Enter then approves nothing. It says
"Choose an answer above", and adds that my message is waiting if there is one. Option or Alt with a number and clicks
still answer at once, after today's short pause.

**A form I'm using keeps the keyboard.** The request is announced and shown as one line beside it. It opens when I
choose it, or when I submit the form or put it away. Afterwards an unfinished form returns to the same field. If I've
started a message, it waits behind Answer instead.

#### Why

After a pause, Farhelm can't tell a nudge from an approval. The test that expects the second Enter to answer should
change, because it keeps a choice I made before I objected.

#### What the user would still run into

- A bare `y` or Enter no longer approves. This is necessary, because they look the same as typing or nudging.
- On a Mac, Right Option with a number can cancel dictation instead of answering. Left Option works, so it's small.
  Removing it needs a dictation exception that could cause accidental answers.

#### Doubts

Regular users may miss bare Enter. How often a request interrupts a form is unknown.

#### What changed

B is right that an earlier choice must not survive a message, and C's point about Up then Enter led me to start with
Down. The one-press shortcut already works and is shown, so I'm now confident.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

The agent wants to run something in the wrong folder. I start typing “actually, use the other one.” I would be horrified
if the first letter gave it lasting permission.

If I send my objection and nothing happens, I might press Enter again. I'd expect the message to go through, or an
explanation of why it's waiting.

If I was halfway through answering another question, I want to finish that answer without reconstructing it from two
different boxes.

#### Decision

Plain typing always writes text in the focused editor. Enter answers a permission request only after I deliberately
choose an answer to that request. Keep clicks and modified shortcuts, and preserve interrupted answers separately from
new messages.

#### Why

Reading a question takes longer than 400 milliseconds. A pause protects against a key already on its way, but tells us
nothing about the intention behind the next one. The existing test even preserves an earlier choice through sending a
message.

Keep the pause and require fresh selection after editing, sending, or leaving the request. Make the choice visible and
explain when a message is waiting behind it.

An active form should keep accepting its answer while a newly announced permission waits for the user to take it up. If
displaced, restore the same field when safe, or offer Resume beside the newer draft.

#### What the user would still run into

Approving from the editor takes an extra deliberate action. The modified shortcuts retain a fast path. Restoring
bare-letter shortcuts would recreate the ambiguity.

#### Doubts

The source establishes form displacement and saved answers. It doesn't establish how often real agents overlap requests
or exactly where continuing text lands mid-field. The ordinary message cases suffice.

Option: A\
Confidence: confident\
Limits: necessary

### B, final answer

#### As the user

I send “please use the other folder” while the agent waits for permission. The message disappears into the queue. I
press Enter again because nothing seems to have happened. The last thing I expect is to approve the command I just
objected to.

If I'm halfway through answering a question when permission is requested, I want to finish my sentence in the same box.

#### Decision

Start every permission request with no answer selected. Let me deliberately focus an answer and confirm with Enter, or
answer directly with a click or modified shortcut. Writing or sending a message clears any earlier selection. Bare Enter
without a selection explains how to answer.

Keep typing in an active form until I turn to the permission request. Restore an interrupted form afterwards unless I've
begun another draft, in which case offer Resume.

#### Why

The existing test preserves an earlier selection even after sending a message. That choice is stale evidence of intent.
Waiting another 400 milliseconds doesn't renew it.

Keep Up available for message history in the editor. Tab into the answers, then arrows and Enter, gives the keyboard a
clear destination. Modified number shortcuts preserve one-gesture approval.

#### What the user would still run into

Bare letters and Enter lose their approval shortcuts. Distinguishing those presses from ordinary typing reliably
requires another indication of intent. A newer draft can require an extra Resume action to return to the form. Showing
both editors simultaneously would remove that step at considerable cost in screen space.

#### Doubts

The frequency of overlapping forms and permissions remains unknown.

#### What changed

C's history example convinced me that accepting an arrow from the editor as explicit selection still leaves an ordinary
Up-then-Enter habit exposed. Require focus on the answers first.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

An agent asks permission to run a command while my cursor stays in the chat box, which looks empty and ready to type. I
begin typing "also run the tests" or "yes, only in src", and the very first letter approves the command—even granting
standing permission—instead of typing into my message.

Or I type "please use the other folder" and press Enter. My message queues, the box clears, and the request stays put. A
second later I press Enter again to nudge things, and I approve the exact command I just objected to. Or a permission
request interrupts me mid-sentence in an agent's question form, swallows my next key, and never brings the form back
afterward. I want typing in the chat box to stay typing, and approvals to require a deliberate choice.

#### Decision

Always treat plain typing in the chat box as message text, require an explicit option choice (such as arrows first, a
modified shortcut, or a click) before Enter approves a permission request, and restore an interrupted question form
automatically once the request is settled unless the user has started a new draft.

#### Why

A live chat composer is not a modal confirmation menu: focus sits in a text field where letters and Enter mean writing
and sending messages. The 400 ms pause after the editor empties only catches rapid double-taps, leaving the second-Enter
trap and Up-then-Enter history habit intact. Keeping Option B's bare Enter is even more surprising once plain letters
stop answering.

Power users keep fast single-gesture keyboard approval through `⌥1`–`⌥9` / `Alt+1`–`Alt+9` (already implemented and
shown on the buttons, working even with a draft) or Down then Enter. Remembering that Farhelm—not the user—collapsed an
engaged form in `question_dock.rs` is small and avoids hand-stitching half-typed answers.

#### What the user would still run into

- Approving from the keyboard now takes a chord (`⌥1` / `Alt+1`) or arrow then Enter instead of a single bare letter or
  Enter (necessary tradeoff of keeping chat typing and empty-box Enter safe).
- If a permission request interrupts a half-typed form mid-sentence and extra words land in the chat box before the user
  stops, those words stay visibly in the draft and block auto-reopening the form so nothing is overwritten (avoidable by
  keeping both visible at once; small, since nothing is approved or lost and overlapping requests during open forms are
  rare).

#### Doubts

Users accustomed to approving routine requests with a single bare Enter lose that shortcut in favor of a modifier chord
or arrow+Enter; how often agents emit overlapping permission requests during an open form was not observed live.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

An agent asks to run a command while my cursor stays in the empty chat box. I type "also run the tests" and the "a"
immediately grants standing permission instead of typing. Or I type "use the other folder", press Enter, see the request
still waiting, press Enter again a second later, and approve what I just refused.

Or I am halfway through typing an answer in an agent's question form when a permission request arrives and rips the form
away, spilling my next words into the chat box. I want typing to stay typing, approvals to require a deliberate pick,
and an active form to keep my typing until I finish or switch to the request.

#### Decision

Keep plain letters and digits as message text, start every permission request with no option selected for Enter, and
clear any arrow selection whenever I edit or send a message, leave and return, or the request changes. Pressing bare
Enter with nothing selected says to choose an answer first, while arrows then Enter, clicks, and Option/Alt with a digit
still answer quickly.

If I am actively answering a question form when a permission request arrives, keep the form open for my typing while
announcing and showing the waiting request on the status line; if a form steps aside, restore it once the request is
settled unless I started a new message (otherwise keep its Answer button ready).

#### Why

A live chat composer is not a modal menu. Keeping selection across a sent message—as
`an_emptied_editor_pauses_the_answers` tests today—recreates the second-Enter approval right after the 400 ms pause.
Clearing selection on send (and explaining that the message is queued) fixes the cause while preserving single-chord
`⌥1`–`⌥9` / `Alt+1`–`Alt+9` approvals.

Keeping an engaged form open until the user turns to the permission request prevents mid-sentence keystrokes from
splitting across two boxes at all, fixing the leftover gap from collapsing the form automatically.

#### What the user would still run into

- Approving by keyboard requires a chord (`⌥1` / `Alt+1`) or arrow then Enter instead of bare `y` or Enter (necessary to
  keep typing and empty-box Enter safe).
- On macOS with default Right Option dictation, Right Option plus a digit cancels dictation instead of answering; Left
  Option plus a digit works, and the dictation key can be rebound (avoidable, small).

#### Doubts

Users accustomed to bare-Enter approval in terminal agents may miss one-key confirmation, and how often real agents
overlap a permission request with an open form is unverified.

#### What changed

Adopted Member A and B's better handling of interrupted forms—keeping an actively edited form open while signaling the
waiting permission request, rather than collapsing it mid-sentence—and explicitly specified clearing arrow selection
after sending or editing a message. Added Member A's Right Option Mac catch, keeping `Option: A`,
`Confidence: confident`, and `Limits: small`.

Option: A Confidence: confident Limits: small

## Maintainer review

> The council should have stepped back and suggested a fundamental fix here, not just "yay." There should be a
> deliberate choice. We have keyboard-oriented software, and the suggested option of removing a shortcut means you
> suddenly need to use the mouse, presumably, to do something. As a tool, either we make it so that these menu options
> take over from the editing box, or, if we're going to have the ability to just send more messages while that dialog is
> up, there needs to be some keyword, keyboard-oriented way of saying, "I want to answer the dialog now." We can't just
> remove the shortcuts.

The maintainer asked for a keyboard gesture to move from typing to answering, or for the answers to replace the editor.
In triage the maintainer chose Tab to answer. Keep the editor available. Plain letters and numbers type in chat and
answer only after focus moves to the permission choices. Keep Option or Alt plus a number from chat. This retains
single-letter shortcuts inside the menu and requires an explicit move there before using arrows and Enter.
