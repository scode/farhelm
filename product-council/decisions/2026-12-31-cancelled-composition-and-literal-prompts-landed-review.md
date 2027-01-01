# Leftovers from keeping unsent returned prompts literal after cancelling composition

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of cancelled-composition-and-literal-prompts
- Commit: f92ccd8a264e355ddea86e6223422c88cef75862
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When a `/clear` message sent as literal text comes back unsent into the chat input box (a returned prompt) or is
recalled from prompt history, Farhelm remembers that it was meant as plain text rather than the `/clear` command. After
fixing direct-agent chat so cancelling an input-method composition on that text no longer turns it into a `/clear`
command, three questions remained:

- **Q1 (Unchanged input-method commit over `/clear`):** If you select a returned or recalled `/clear` message, start an
  input-method composition over it, and commit the exact same `/clear` text without changing it, Farhelm still sends it
  as a literal message instead of running `/clear` (unlike pasting `/clear` over itself, which runs the command). Should
  that change, or stay literal?
- **Q2 (Wayland history navigation on cancelled composition):** On Linux (Wayland) with an input method, if you are
  typing a draft, press Up to look at an earlier prompt, start composing at its end, and cancel without changing the
  text, Farhelm treats it as an edit and exits history browsing. Pressing Down stops returning to your draft and
  selection (Farhelm moves your unfinished draft's text into the prompt history list instead, so pressing Up can still
  find the text, but without your cursor selection). Should Farhelm fix this directly now, or leave it as landed?
- **Q3 (Anything else):** Does anything else from this composition change need attention?

## As the user

- **Q1:** An unsent `/clear` message came back into my input box. I would almost never compose the exact same ASCII word
  `/clear` through an input method expecting to clear the conversation, whereas accidentally starting and cancelling an
  input-method edit is plausible and wiping my conversation by mistake would be much worse.
- **Q2:** I am halfway through writing a prompt on Linux (Wayland) with an input method, press Up to check an earlier
  message, start composing a character at its end, and cancel. Nothing on screen changed, so I press Down expecting my
  draft and cursor selection back. Instead nothing happens, and my draft looks gone even though pressing Up would find
  its text in prompt history without my selection.
- **Q3:** Cancelling an input-method edit at the end of a returned or recalled `/clear` and typing a space now sends it
  as a message, deleting an argument keeps it literal, and deliberately replacing the command word still runs `/clear`.

## Decision

- **Q1 — Confident:** Leave as landed, with no follow-up; keep an input-method commit that leaves `/clear` unchanged as
  a literal message.
  - _Limits:_ Someone who selects a returned or recalled `/clear` and deliberately commits the exact same `/clear`
    characters via an input method will send it as a message rather than clearing the conversation. This is avoidable
    (by distinguishing a deliberate text-input commit from a cancelled one) and small because deleting and retyping or
    pasting works, and mistaking a cancellation for `/clear` is far worse.
- **Q2 — Confident:** Make a small direct fix now (not a plan, and with no live Wayland investigation) so cancelling an
  input-method composition without changing a recalled prompt keeps prompt-history navigation active and lets Down
  restore the original draft, attachments, and selection.
  - _Limits:_ None for an unchanged cancelled composition. A composition over selected text that actually deletes or
    changes text still counts as an edit. Leaving it alone was turned down because everyday input-method users cancel
    compositions frequently, Up is an unexpected way to recover a draft that looks lost, and the fix is tiny.
- **Q3 — Confident:** Nothing else needs to happen beyond Q2; leave the rest as landed.
  - _Limits:_ None beyond Q1 and Q2.

## Why

- **Q1:** In `components/text_input.rs` and `direct_agent/view.rs` (`composer_changed`), both a cancellation and an
  unchanged input-method commit can arrive as a marked edit leaving the bytes identical. Separating them would require
  lower-level platform/editor state for a nearly theoretical gesture while risking accidental conversation clears.
- **Q2:** Cancelling an edit means "never mind", and `composer_changed` already resolves `start` to `None` solely for an
  unchanged marked callback where `apply_draft_edit` is a no-op. Today it still calls `end_history_walk`, moving the
  set-aside draft into `prompt_history` (dropping its selection, and removing Quit/Replace warnings once the recalled
  prompt is cleared or sent, per `drafts.rs`). Guarding the edit consequences (such as `end_history_walk` and
  `follow_slash`, while preserving redraw and composition/upload cleanup) takes only a couple of lines with zero new
  state and can be tested directly with `cancel_composition_for_test`.
- **Q3:** Commit `4ded4c00f` (#7513) covers returned and recalled messages, repeated `/clear /clear`, identical pastes,
  and uploads, with no need for a manual desktop input-method test pass.

## Where the members differed

- **Q1 and Q3:** All three members agreed unanimously and confidently from Round 1.
- **Q2:** In Round 1, A and C chose Option A (leave as landed because the draft survives in Up history and live Wayland
  IMEs were not tested), while B chose Option B (small direct fix). In Round 2, C moved to Option B after confirming
  that `prompt_history` drafts lose selection and Quit/Replace protection and that the fix in `composer_changed` is
  trivial. In Round 3, A also moved to Option B, noting that people using input methods compose and cancel all day,
  someone hitting this would assume they lost their draft rather than reporting it, and the fix is one condition with a
  test (cautioning to keep it narrow so upload-during-composition tests stay intact). The best argument against fixing
  now is that which live Wayland IMEs emit this sequence remains unverified.

## Members' answers

### Q1: A, first answer

#### As the user

A `/clear` I sent as a message comes back unsent. I select it and use an input method, or perhaps dictation, to put the
exact text `/clear` back in one go. I press Enter and it goes to the agent as a message instead of starting a new
conversation.

I struggle to see why I'd do this. To start a new conversation I'd clear the box and type `/clear`, which works. With a
typical Chinese or Japanese input method, I'd expect `/` to go in as its own character. That already changes the text,
so the command would work. The opposite mistake, losing my conversation after cancelling an edit, would bother me far
more.

#### Decision

Leave it. Putting back exactly the same `/clear` through an input method keeps it a message. Typing it fresh or pasting
it over itself still makes it a command.

#### Why

The remaining case is odd, and its failure is mild and visible: the message appears in the chat, and I can then type
`/clear`. The code deliberately treats an unchanged result as a possible cancellation. Telling the two apart would mean
also tracking what the composition replaced, which adds subtle state to an area that has already needed several
corrections.

The precedent file the brief cites isn't in my copy. The plan only asked for an identical paste to count, and that
works.

#### What the user would still run into

An identical replacement through an input method is sent as a message. Nothing fundamental requires this. Removing it
would take tracking the replaced range through the composition. A typical user wouldn't run into it.

#### Doubts

Some dictation or text-expansion tools might insert `/clear` in one piece. It would still have to go over a selected,
identical, returned message.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I picked my agent’s `/clear` command, but the message came back unsent. I select the word, start typing with an input
method, then change my mind. The box says exactly what it said before. I expect Enter to retry the message.

I can also imagine wanting Farhelm’s own `/clear` instead. Deliberately composing that exact spelling over the existing
word is an unusually roundabout way to ask for it.

#### Decision

Keep unchanged compositions literal. Leave the landed behavior in place, including the ability to run the command by
deleting and retyping the word or pasting over it.

#### Why

An accidental clear starts a new conversation and removes the previous conversation’s undelivered messages from Up.
Accidentally sending `/clear` to the agent is also undesirable, but the user already had that message in the box.

The earlier council decision favored recognizing deliberate replacements, including identical pastes. Paste supplies
evidence of that intent. The pinned editor can finish a composition with the original text and no edit notification at
all, or report a replacement even when cancellation restored the original text. The resulting spelling alone cannot
settle intent.

#### What the user would still run into

Someone deliberately composing the identical word over itself will send a message. Removing that discrepancy would
require reliable evidence of an explicit commitment from the input method. I would leave it alone given the particular
selection, spelling and input method required, and the straightforward alternatives.

#### Doubts

I would reconsider if a supported input method provided an unambiguous distinction that Farhelm could use cheaply.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

A message saying `/clear` comes back unsent or is recalled from Up history, so Farhelm treats it as a literal message
instead of a conversation-clearing command. I would almost never select `/clear`, start an input-method composition, and
commit the exact ASCII characters `/clear` expecting Farhelm to switch it into a command. If I really want to clear the
conversation, I delete it and retype `/clear`, or paste `/clear` over it. Accidentally starting and cancelling an
input-method edit over `/clear` is much more plausible, and if Farhelm mistook that cancellation for a deliberate
replacement, pressing Enter would wipe my conversation and could lose other undelivered messages.

#### Decision

Leave as landed — keep an input-method commit that leaves the text identical to the returned or recalled `/clear` as a
literal message, with no follow-up.

#### Why

Defaulting to the safer choice matters more than supporting an almost purely theoretical gesture. In
`components/text_input.rs` and `direct_agent/view.rs` (`composer_changed`), Kit reports both a Linux/Wayland
cancellation (`replace_text_in_range(None, "")`) and an unchanged input-method commit as a marked edit whose resulting
bytes equal the existing draft. Separating an explicit identical commit from a cancellation would require lower-level
platform or editor-library plumbing to carry commit-versus-cancel state, for a sequence virtually no user performs
intentionally. Deliberate pastes (`Source::Ordinary`) and input-method commits that change the text (such as replacing
`/clear x` with `/clear`) already invoke `/clear`.

#### What the user would still run into

Selecting a returned or recalled `/clear` and deliberately committing the exact same `/clear` bytes through an input
method leaves it literal rather than running the command. Nothing fundamental requires this—the platform input handler
and editor component could distinguish an explicit commit from a cancellation—so it is avoidable. It is small because
almost no user composes plain ASCII `/clear` through an input method over itself, nothing is lost, and deleting/retyping
or pasting works.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I'm writing a message, press Up to look at an earlier one, start composing a character at its end, and cancel. The old
message is unchanged. I press Down to get back to my draft and nothing happens. I'd be puzzled and briefly worried that
my draft was gone. Pressing Up would bring it back, because Farhelm moved it into the prompt history.

#### Decision

Leave it. The draft isn't lost, and the sequence is unusual.

#### Why

The code supports the reviewer's reading. On Wayland, cancelling counts as an edit even when the text is unchanged, and
any edit ends history browsing. However, ending it saves the set-aside draft as the newest locally kept history entry,
so Up normally reaches it first. The brief leaves this out, and it makes the consequence small.

It takes a Linux user with an input method who recalls a prompt over an unfinished draft, starts composing, cancels, and
then wants to go back. The fix looks short: don't end browsing when a cancelled composition leaves the text unchanged.
It would still touch drafts, attachments and history together, and nobody has reported the problem. If someone does, it
should be a small direct fix, not a plan.

#### What the user would still run into

Down doesn't return to the draft after a cancelled composition, and Up is needed instead. Nothing fundamental requires
this. Removing it would take the small condition above plus a test. A typical user wouldn't run into it.

#### Doubts

People who write Chinese, Japanese or Korean on Wayland cancel compositions often, so they could meet this more than I
expect. I read the code and didn't reproduce it.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I'm on Linux with an input method, halfway through a message. I press Up to check an earlier one, start composing a
character at its end, and cancel. Nothing on screen has changed, so I expect Down to take me back to my draft. Instead
nothing happens and my draft looks gone. Up would bring it back, but I have no reason to try that, and I might just
write it again.

#### Decision

Make a small direct fix now. Cancelling a composition that leaves the recalled message unchanged shouldn't count as
editing it, so Down still brings back the draft with its attachments and selection.

#### Why

Cancelling means "never mind", and Farhelm should treat it that way. The rule for prompt history is that editing the
recalled message ends browsing, and here the user edited nothing.

The problem is uncommon, but the fix is simple enough not to need a stronger case. The edit handler can already tell
that a composition left the text unchanged, so this needs one condition, no new state, and a test using the existing
cancellation helper. The test should set aside a draft with a selection, cancel over a recalled message, and check that
Down restores both.

Keep the change narrow. Returning early for every unchanged composition would also skip other work in that handler, such
as following the slash menu and saving the draft. If the early return is used, the existing tests for uploads finishing
during a composition must still pass. It doesn't need a plan or a live Wayland investigation.

#### What the user would still run into

None for a cancellation that leaves the text unchanged. Composing over selected text can delete it, and that remains an
edit.

#### Doubts

I haven't seen this happen with a real input method. If the fix turned out to need more than that one condition, I'd
leave the problem alone.

#### What changed

I moved from A to B. My case had come down to the cost of a small change and its review. I had already accepted that the
code does this whenever Wayland cancels by deleting the composed text, and that some people compose all day, so calling
it rare was weaker than I made it sound. Waiting for a report was also a poor test, because someone who hits this would
probably think they had lost the draft themselves. The warning argument didn't decide it, since any real edit to a
recalled message has the same effect.

Option: B Confidence: confident Limits: none

### Q2: B, first answer

#### As the user

I’m halfway through a detailed prompt. I press Up to look at my previous message, start adding something to it, then
cancel. The previous message looks unchanged. Down should put me back where I was writing.

If Down does nothing, I’ll wonder whether I lost my draft. I might even send the previous message again if I’m moving
quickly.

#### Decision

Make a small direct fix so cancelling composition without changing the recalled text keeps history navigation active.
Down should restore the original draft, attachments and selection.

#### Why

The consequence goes beyond losing one keyboard shortcut. The original draft moves into temporary history. Up can
recover its contents, but its selection is lost, and history alone gets no warning before Quit or Replace.

The Wayland path is concrete. When composition ends without another preedit, GPUI can delete the marked range. Kit
reports a whole-document edit even when that restores the original text. `composer_changed` recognizes the unchanged
spelling for command purposes but still unconditionally ends the history walk.

The new distinction between ordinary and marked edits already supplies what this fix needs. Ignore an unchanged marked
edit for history purposes, preserve genuine edits and identical pastes, and cover both cancellation paths with automated
tests. There’s no need for new draft storage.

#### What the user would still run into

None for an unchanged cancellation. If composing over a selection actually deletes text, that remains an edit.

#### Doubts

I couldn’t establish which desktop input methods produce this sequence in ordinary use. The code path and inexpensive
fix are enough to recommend it.

Option: B Confidence: confident Limits: none

### Q2: B, final answer

#### As the user

I’m halfway through writing a prompt. I press Up to check an earlier message, start composing a character at its end,
then cancel. The message looks unchanged. I expect Down to return me to my draft, with my selection intact.

Instead, nothing happens. I might think I’ve lost my writing. Pressing Up can recover it, but I wouldn’t know to try
that.

#### Decision

Make a small direct fix now. Cancelling composition without changing the recalled text should keep history navigation
active so Down restores the original draft, attachments and selection. No separate investigation is needed.

#### Why

Cancelling an edit should leave me where I started. For someone who regularly uses an input method, beginning and
abandoning a composition is ordinary typing behavior.

The Wayland cancellation path can report an edit even when the committed text remains unchanged. `composer_changed`
already identifies that case. Skip the edit consequences when it occurs, retaining the redraw and existing composition
cleanup. An automated regression test can exercise this through the existing cancellation helper without introducing new
state.

#### What the user would still run into

None for unchanged cancellation. A composition that actually changes or deletes selected text remains an edit.

#### Doubts

Which live Wayland input methods produce this sequence remains unverified.

#### What changed

A persuaded me to give the warning argument less weight. The recalled message can itself trigger an exit warning, and
deliberately sending or clearing it would displace the original draft under either proposal. The strongest reason to fix
this is simpler. Cancellation unexpectedly ends browsing and loses the original selection, and Farhelm already has the
information needed to prevent both. That warrants the small change and focused test.

Option: B Confidence: confident Limits: none

### Q2: C, first answer

#### As the user

I am typing a draft prompt in direct-agent chat on Linux with an input method enabled. I press Up to check an earlier
prompt, accidentally start an input-method composition at the end of it, and cancel the composition so the text is
unchanged. When I press Down to go back to the draft I was writing, nothing happens. My draft text is not actually
gone—Farhelm moved it into Up history—so pressing Up brings it back, though my cursor position and selection in it are
lost, and until I think to check Up it can look like my draft disappeared.

#### Decision

Leave as landed — do not investigate Wayland input methods live or open a standalone follow-up for this pre-existing
edge case.

#### Why

This requires a narrow chain of steps (a Linux input-method user with an active draft pressing Up, starting and
cancelling a composition without changing text, and then pressing Down), has not been reproduced with a live Wayland
input method, and predates `#7513`. Importantly, no user text is lost because `HistoryExit::Edit` saves the set-aside
draft into prompt history (`kept.push(walk.draft)`), leaving it one Up press away. While `composer_changed` in
`direct_agent/view.rs` could skip `follow_slash`, notice-clearing, and `end_history_walk` when `start` is `None` (an
unchanged marked callback where `apply_draft_edit` is already a no-op), spinning up a separate PR and review cycle for
an unreproduced post-landing leftover isn't justified until a real user hits it or someone next edits
`composer_changed`.

#### What the user would still run into

If a Linux input method cancels composition via an empty replacement while browsing prompt history, Farhelm exits the
history walk, drops the set-aside draft's selection, and requires pressing Up instead of Down to retrieve the draft (and
can also run slash-menu or notice cleanup as if an edit occurred). Nothing fundamental requires this; returning early
after `cx.notify()` in `composer_changed` when `start.is_none()` plus a test would fix it. It is small because the
combination is rare, unverified live, and does not lose the draft's text.

#### Doubts

Because the fix in `composer_changed` is roughly two lines with no new state (reusing `start.is_none()` and the existing
`cancel_composition_for_test` helper), a sensible reviewer could argue it qualifies as trivial enough for a direct fix.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I am halfway through typing a prompt on Linux with an input method enabled. I press Up to check an earlier prompt,
accidentally start an input-method composition at the end, and cancel it so the recalled prompt looks unchanged. When I
press Down expecting to return to my draft and cursor selection, nothing happens. I have no intuitive reason to press Up
to look for the draft I was just writing—it looks lost—and if I clear or send the recalled prompt, my original draft
sitting in temporary history loses its Quit and Replace protection.

#### Decision

Make a small direct fix now (not a plan, and without a live Wayland investigation) so cancelling an input-method
composition without changing the recalled text keeps history navigation active and lets Down restore the original draft,
attachments, and selection.

#### Why

Even though the draft text survives in Up history and the recalled prompt still guards against Quit/Replace while it
sits in the editor, Up is an unexpected recovery gesture, the draft's selection is lost immediately, and clearing or
sending the recalled prompt leaves the displaced draft unguarded (`drafts.rs`'s `unfinished()` and `replacement_loss()`
do not check `prompt_history`). People who compose CJK text on Linux cancel compositions routinely, and the Linux
empty-replacement path is already modeled directly in Farhelm's codebase.

The fix clears Principle 8's bar for a genuinely trivial change with zero new state. `DirectAgentView::composer_changed`
already resolves `start` to `None` solely for an unchanged marked callback where `apply_draft_edit` is already a no-op;
guarding `end_history_walk` (and checking whether `follow_slash` should also be skipped when `start.is_none()`) is a 1–3
line change directly verifiable with the existing `cancel_composition_for_test` helper.

#### What the user would still run into

None for an unchanged cancelled composition. A composition over a selection that actually deletes or changes text
remains a real edit.

#### Doubts

None.

#### What changed

I held Option B. Member A makes two fair points: the recalled prompt itself keeps a Quit/Replace warning active until
cleared or sent, and the implementer should be careful not to blindly skip unrelated cleanup in `composer_changed` if
only `end_history_walk` (and `follow_slash`) needs the `start.is_some()` guard. Neither outweighs doing the tiny direct
fix now—even Member A notes in Doubts that calling the behavior "unreproduced" overstates the uncertainty and that
everyday IME users could hit it more often than expected.

Option: B Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

A `/clear` message that came back unsent stays a message if I start composing something after it and change my mind. If
I really replace it, it becomes a command. That's what I'd expect, and I see nothing else missing.

#### Decision

Nothing else needs to happen.

#### Why

The change does what was asked for both returned and recalled messages. The tests check what Enter actually sends,
including cancelling after the word, cancelling over an argument, pasting the same word, and two identical words in one
message. The release note describes the behavior in plain terms, and the to-do entry is gone.

The report says nobody has confirmed which desktop input methods send the exact sequence that caused the original
problem. That doesn't call for a manual test, because the protection is harmless if the sequence is rare and the
editor's handling is covered automatically.

The report also mentions one unrelated supervisor test that failed once in a combined run and then passed ten times
alone. It isn't part of this change and doesn't justify work here.

#### What the user would still run into

None beyond Q1 and Q2.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I’m retrying a returned message or looking through previous prompts. I might add a space, remove an argument, attach a
file, or decide to replace the command entirely. I want Enter to act on the choice I made.

I particularly care that retrying a message doesn’t unexpectedly start a fresh conversation and make other undelivered
prompts disappear.

#### Decision

Leave the rest of the change as landed. Beyond Q2, I wouldn’t schedule more work.

#### Why

The change addresses the source of the original problem. Finishing an empty composition prevents the editor from
attributing the next keystroke to a replacement of the entire message.

The regression coverage checks what Enter actually sends for both returned and recalled messages. It distinguishes
identical pastes, changing a longer selection to `/clear`, and deleting different parts of `/clear /clear` even though
the remaining text is identical. Existing coverage also checks cancellation while a file upload finishes and
preservation of earlier undelivered messages.

The landing report’s intermittent supervisor test failure occurred outside this behavior and passed ten isolated
repetitions. It gives me no reason to reopen this GUI change.

#### What the user would still run into

None beyond the cases addressed in Q1 and Q2.

#### Doubts

The automated tests establish how Farhelm handles particular input sequences. They don’t establish which keyboards or
desktop configurations produce them. I wouldn’t commission a separate investigation without evidence of another
user-visible failure.

Option: A Confidence: confident Limits: none

### Q3: C, first answer

#### As the user

Cancelling an input-method edit at the end of a returned or recalled `/clear` and typing a space now sends the literal
message instead of clearing the conversation. Deleting a selected argument keeps `/clear` literal, deleting the first
copy of `/clear /clear` turns the remaining word into a command while deleting the second keeps it literal, and
deliberately replacing the first word (including pasting `/clear` over itself or committing `/clear` over `/clear x`)
runs the command as expected.

#### Decision

Nothing else needs to happen — leave the rest of `cancelled-composition-and-literal-prompts` as landed.

#### Why

Commit `4ded4c00f` meets every acceptance criterion in the plan cleanly: `components/text_input.rs` finishes empty
preedits via `unmark_text` bracketed with `cx.defer` so subsequent edits keep their true byte range without disturbing
already-queued edits like identical pastes; `direct_agent/view.rs` promotes a marked edit's origin when the committed
bytes change; `direct_agent/INTERNALS.md`, `TODO.md`, and `releasing/changelog.d/ime-upload-returned-clear.md` are all
updated consistently; and the targeted direct-agent and text-input suites cover all cases. The lone non-reproducing
supervisor failure seen during the five-plan landing batch was in an unrelated test
(`a_deleted_restarts_scope_is_retried_at_startup_after_its_host_is_gone`) that passed ten isolated repeats.

#### What the user would still run into

None beyond the limits already covered in Q1 and Q2.

#### Doubts

None.

Option: A Confidence: confident Limits: none
