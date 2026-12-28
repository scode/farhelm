# Where should typing resume after recalling a message or finishing a recording?

- Outcome: tentative
- Reserved: yes, history can contain the last copy of unsent writing
- Asked by: landed-plan review of recall-prompt-attachments
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Where should typing resume after recalling a message or finishing a recording?

## As the user

Press Up to extend an earlier prompt. Typing can put your addition before the old text. A recording finishing while you
edit can also move the cursor.

## Decision

**Change — keep your place when a recording finishes (confident).** Today a finished upload can move the cursor.
Preserve the cursor and selection in recalled and ordinary drafts. During input-method composition Farhelm can still
omit the recording instruction with a notice. Deferring it would add complexity for a rare case.

**Change — resume editing in the right place (confident).** Today recalled and returned messages can put the cursor at
the start. Start at the end, restore your own draft’s selection and let repeated Up and Down browse until you edit or
move. Then navigate wrapped lines first so Up won’t replace a draft midway through a paragraph.

**Leave as landed — no follow-up (tentative).** Keep attachment recall and the existing quit rule. A displaced draft
stored only in history can still disappear on quit without warning. That loss matters. Protecting it would reopen the
decision to exclude history. Missing files neither side kept can’t be restored.

## Why

You can keep typing without first checking where the cursor went. Tracking whether you moved lets the same arrows browse
history and edit multiple lines. Guide updates can wait for the usual refresh.

## Where the members differed

A proposed broader editing work. B and C initially focused on recordings, then agreed to include recall and wrapped
lines. The three ‘other’ answers agree. B highlighted loss of the last draft in history, which keeps the separate
no-work decision tentative.

## Members' answers

### Q1: A, first answer

#### As the user

I press Up to bring back a message and add to it. My words land in front of the old text. The same happens when I switch
sessions and return to a half-written prompt, or press Down to get my draft back. I meet this daily, recording or not.
If I press Enter without looking, the agent gets a jumbled message.

#### Decision

Fix the cursor wherever Farhelm puts text in the prompt. A recalled or returned message gets the cursor at its end, and
my own draft gets it back where I left it. A finishing recording never moves a cursor I placed. Plan this now.

#### Why

The brief describes one corner of a wider problem. Up already puts the cursor at the start, and an existing test expects
`!Read` after recalling "Read" and typing "!". Option B alone would preserve a cursor that is already in the wrong
place.

`efforts/user-experience-tweaks/restored-prompt-caret-at-start.md` describes this and suggests high priority.
`up-in-wrapped-prompt-swaps-draft.md` concerns the same keys, so plan them together.

The recording case is nearly a one-line change, because ordinary dictation already uses a helper that puts the cursor at
the end. Recall needs more care: repeated Up must keep stepping through multi-line messages until I edit or move the
cursor. I'd expect one small to medium desktop change with tests.

#### What the user would still run into

After I move the cursor inside a recalled multi-line message, Up moves by line until I reach the top. That is necessary,
since one key does both jobs.

#### Doubts

I read the code and tests but ran nothing.

Option: other Confidence: confident Limits: necessary

### Q1: A, final answer

#### As the user

I press Up to add to an earlier message, or return to a half-written prompt after checking another session. I type, and
the words land in front of the old text. This happens every day, without any recording. A recording that finishes while
I'm editing mid-sentence can also move my cursor.

#### Decision

Do both, planned now as one change:

- A finishing recording never moves my cursor or selection. If the cursor was at the end, it stays at the end.
- Recalled and returned messages open with the cursor at the end. My own draft reopens with the cursor where I left it.

#### Why

The recording fix is about 20 lines and could go first. Alone, it would faithfully preserve a cursor that recall had
already put in the wrong place.

Repeated Up needs one rule: while a recalled message is unedited and I haven't moved the cursor, Up and Down keep
stepping through messages, however many lines they have. After I move the cursor or edit, the arrows work within the
text. Tests should cover multi-line messages in both directions and a restored draft.

#### What the user would still run into

- After I move the cursor in a multi-line message, Up goes line by line until the top. That is necessary, because one
  key does two jobs.
- If a recording finishes while I'm composing characters with an input method, its instruction is left out, with an
  explanation. Inserting it later could remove this, but few users would meet it.

#### Doubts

I read the code and tests but ran nothing.

#### What changed

B and C are right that ordinary dictation also moves the cursor, so I now include selections in both paths. C calls the
cursor at the start necessary for repeated Up. It isn't, because Farhelm can remember that nothing has moved since the
last step.

Option: other Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I dictate part of a request, look back through earlier messages, then return to the one with the recording. I put the
cursor halfway through a sentence to correct something. The upload finishes just as I start typing. My correction lands
at the beginning of the message, possibly several lines away from where I'm looking.

I'd expect the recording to appear without interrupting my edit.

#### Decision

Fix this now. Preserve the cursor and any selected text when a recording finishes uploading, including when I've already
started editing the recalled message.

#### Why

The timing is unusual, but the consequence is misplaced writing that I could send without noticing.

The desktop replaces the entire recalled text when adding the dictation instruction. That resets the cursor and clears
Undo. Once an edit ends history browsing, the ordinary recording path instead moves the cursor to the end.

The cost looks modest. The shared text input already supports reading and restoring selections and appending text as an
undoable edit. Use those facilities for both paths. Keep the existing protection for unfinished input-method
composition.

Extend the delayed-recording tests to type at a chosen position after completion and check the resulting message,
recording, Undo and selection replacement.

#### What the user would still run into

During input-method composition, Farhelm attaches the audio and explains that it omitted the instruction. Inserting it
later would require tracking an additional pending edit. The existing explanation and retained recording make that a
small inconvenience.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I press Up to extend an earlier request. I expect to type at its end. If I press Up again, I want the previous request,
even when the first one spans several lines. Down should eventually return me to exactly where I was writing.

A recording finishing in the background shouldn't disturb any of that.

#### Decision

Plan the broader cursor fix now. Put the cursor at the end of recalled and returned messages, restore my own draft's
previous selection, and preserve the current selection when a recording finishes in either kind of draft.

#### Why

The same text replacement resets the cursor on recall, on restoring an editor and on returning a message. Ordinary
recording completion instead forces the cursor to the end.

The recording fix is small. The broader change is moderate because history navigation currently depends on the cursor
being on the first or last logical line. Keep consecutive Up and Down presses browsing until the user deliberately moves
the cursor or edits. Handle wrapped rows correctly when navigating within a draft.

Test both repeated navigation and typing immediately after recording completion, including Undo.

#### What the user would still run into

After deliberately moving into a multiline message, Up navigates its rows before reaching history. The shared key needs
a predictable distinction between those actions.

#### Doubts

None.

#### What changed

A identified a broader, documented problem that I confirmed in the current editor. C's concern about repeated Up is
valid, but starting every recalled message at the beginning isn't necessary to preserve repeated browsing.

Option: other Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I record a voice message on a draft, switch up to send an older message while the recording is still uploading, then
press Up to bring that draft back. I move the cursor to the end or middle to add a thought, and just before I type, the
recording finishes uploading. Suddenly the cursor jumps to the very start of the text, so the words I type land in front
of what I already wrote—and if I hit Enter right away, I send garbled text. This is uncommon, but when it happens it
breaks my typing flow. I expect my cursor to stay where I put it.

#### Decision

Keep the cursor where it was when a voice recording finishes uploading into a recalled message (and when appending to a
non-empty draft), rather than jumping to the start. Fix this now in a small standalone change with tests covering edits
right after completion.

#### Why

Even though the overlap is narrow (a recording still uploading across a displacement, recall, and cursor move before the
first edit), moving the cursor unexpectedly violates keyboard trust and can corrupt a fast send. The fix is extremely
small and self-contained: `DirectAgentView::uploaded` (`view.rs`) calls `TextInputState::set_text`, which invokes GPUI
Kit's `set_value` (resetting the caret to byte 0 and clearing undo), whereas `TextInputState::set_text_at_end`
(`text_input.rs`) already appends a suffix in one suppressed undo group without firing a fake edit. Adding a tiny
sibling helper that appends the preamble suffix while restoring the existing selection (placing it at the end only for
an empty draft) is roughly 20 lines plus 1–2 tests verifying edits and `follow_instructions` ranges—no spec change or
plan needed.

#### What the user would still run into

- Pressing Up itself still puts the cursor at the start of a recalled message until you move it; this is necessary so
  repeated Up presses can keep stepping past multi-line messages.
- If an input method is actively composing characters when the recording finishes, Farhelm attaches the audio without
  inserting the preamble; this is necessary to avoid discarding uncommitted composition.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

I press Up to recall an earlier prompt and add a word, or switch back to a session with a half-written draft, and my
typing lands in front of the old text. If I press Up inside a long wrapped paragraph to fix a typo two rows up, my draft
swaps out for an old message instead. And if a voice recording finishes uploading while I'm editing or viewing a
recalled prompt, the cursor jumps away from where I'm typing. I want recalled and returned prompts to start at the end,
my draft to keep the cursor where I left it, Up to move by wrapped rows inside a paragraph, and finishing recordings to
leave my cursor alone.

#### Decision

Plan one small-to-medium desktop change that fixes prompt cursor placement together: preserve the cursor and selection
when recordings finish in both recalled and ordinary drafts, put the cursor at the end on recall or return while letting
repeated Up/Down keep stepping through unmoved multi-line entries, restore the cursor when returning to a draft, and
make Up/Down respect wrapped rows.

#### Why

Fixing only recording completion would preserve a cursor that `browse`, `hand_back`, and `ensure_composer`
(`direct_agent/view.rs`) already dropped at byte 0 via `TextInputState::set_text`. Those are the daily cases already
recorded as high priority in `efforts/user-experience-tweaks/restored-prompt-caret-at-start.md` and
`up-in-wrapped-prompt-swaps-draft.md`, and they touch the exact same history-walk state and `text_input.rs` helpers.

Putting the cursor at the end on recall while tracking whether the user has moved or edited lets repeated Up still step
past multi-line messages without breaking normal editing, and using an undo-preserving suffix append fixes both
`uploaded` and `voice_prompt` (putting the cursor at the end only for an empty draft). Bundling them avoids churning the
same editor tests twice.

#### What the user would still run into

- Once you move the cursor inside a recalled multi-line prompt, Up moves line by line until you reach the top row;
  necessary since one key serves both jobs.
- During active input-method composition, a finishing recording still omits its preamble to avoid discarding uncommitted
  text; necessary.

#### Doubts

None.

#### What changed

Moved from Option B to `other`, persuaded by Member A's evidence from `restored-prompt-caret-at-start.md` and
`up-in-wrapped-prompt-swaps-draft.md`. Fixing only recording completion treats one rare instance while leaving the daily
caret-at-start bug in the exact same `set_text` callers, and Member B's scope covers ordinary drafts as well.

Option: other Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I press Up and get my message back with its screenshot and recording. Down returns me to my draft with its own files. If
a file is gone, Farhelm names it. That is what I'd expect, and nothing is missing apart from the cursor problem in Q1.

#### Decision

No other work. Fix the cursor under Q1.

#### Why

The change does what was asked, and landing fixed the one serious gap, the cut-off list of missing files. The other
leftovers are covered:

- Two later changes have landed for the Up hints and the quit warnings.
- Two guides still say to add all the files again. The docs refresh owns those pages and reads recent changes itself, so
  a separate task would duplicate it.
- The three style warnings predate this work and don't affect users.

#### What the user would still run into

- Until the docs refresh, the Antigravity and Stop, Restart and Resume guides give outdated advice. Nothing fundamental
  requires this. Few people would be bothered, because the app itself names what is missing.
- If the host lost a message and this window has no copy, Up can't restore it. That is necessary, since nobody has the
  content. Farhelm still gives a count or warning.

#### Doubts

I didn't check whether the later quit-warning change removed the rare extra warning mentioned in the landing notes.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I press Up and get my message with its own files. Down returns my draft with its files. Missing files are named or
counted. That is what I wanted.

#### Decision

No separate work beyond Q1 and the ordinary docs refresh.

#### Why

The guides' "add all the files again" advice is outdated, but the docs refresh owns those pages and already reads the
changes that landed. The quit-warning follow-up has landed too, so C's leftover there needs nothing more.

#### What the user would still run into

- Until the refresh, two guides give outdated advice. Nothing fundamental requires this. The app itself names or counts
  what is missing, so few people would be misled.
- A draft I displaced by sending a recalled message lives only under Up, and quitting loses it without a warning.
  Nothing fundamental requires this either. This change didn't introduce it, and the current rule says history never
  triggers the warning, "even the last copy".
- If neither the host nor this window has the content, it can't be restored. That is necessary.

#### Doubts

If the maintainer wants to reconsider displaced drafts, that is a question about quitting, not about this change.

#### What changed

My choice didn't. B's strongest point is the lost draft, and I had missed listing it. But the lifetime of history was
settled recently, and B offers no new evidence against it. B's documentation work is the ordinary refresh, so it isn't
separate work.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I send two requests with similar wording but different screenshots. While writing a third, I recall the second to make a
correction. I'd expect to see its screenshot, then get my unfinished message and its own files back when I press Down.

If I send the correction instead, I want to know where my unfinished message went and how long I can still retrieve it.

#### Decision

Update the guides at the next documentation refresh. Explain attachment recall, how to recover a displaced draft, when
that opportunity ends, and how to recognize files that need adding again. Keep the existing recall behavior.

#### Why

The desktop distinguishes prompts with identical text and different files, restores file-only messages, and keeps
unfinished uploads with their receiving draft during browsing. The supervisor's new advice correctly says to add missing
files only.

The Antigravity and restart guides still suggest adding attachments again. Following that advice could duplicate files.
The session and keyboard guides should also explain that editing or sending a recalled message puts the displaced draft
under Up.

This is a small documentation change. The subsequent work on Quit warnings already addresses the extra-warning concern
from landing.

#### What the user would still run into

A displaced draft available only through Up can disappear on Quit or a window reset, even if it contains the user's only
copy of some writing. The maintainer explicitly chose that lifetime and excluded history alone from Quit warnings.
Preventing the loss would require retaining unsent drafts separately or revisiting that decision.

When neither the host nor the window has the original text or filenames, Farhelm cannot reconstruct them.

#### Doubts

The distinction between an unfinished draft and history is easy to miss after sending a recalled message. Losing the
last copy matters even with better documentation.

Option: B Confidence: confident Limits: avoidable

### Q2: B, final answer

#### As the user

I recall a request with a screenshot, send a correction, then recover my unfinished draft with Up. I want to know that
closing Farhelm can lose that displaced draft, even though I could retrieve it moments earlier.

#### Decision

No separate work beyond Q1 and the ordinary documentation refresh. Keep the agreed distinction between active drafts and
history.

#### Why

The desktop restores each message's available attachments, including file-only messages. It keeps the displaced draft
available through Up without resending it.

The subsequent Quit-warning change has landed. It explicitly excludes history alone, including when history holds the
last copy. The maintainer also chose against storing unfinished writing on disk.

The ordinary refresh should correct the advice about reattaching files and explain how long displaced drafts remain
available.

#### What the user would still run into

A displaced draft available only through Up can disappear without warning on Quit or a window reset. Avoiding that loss
would require separate retention of unsent drafts or revisiting the warning policy. This is an intentional tradeoff, but
losing writing is consequential.

Missing text or filenames that neither side retained cannot be reconstructed.

#### Doubts

None about the scope of this follow-up.

#### What changed

I previously counted the guide corrections as additional work. A and C correctly distinguished routine documentation
maintenance from a separate task. I retain the history-loss qualification because the later change explicitly accepts
it.

Option: A Confidence: confident Limits: avoidable

### Q2: C, first answer

#### As the user

I press Up in agent chat to recall earlier prompts—including messages that were only files—and each comes back with its
own files and voice recordings. Down restores my unfinished draft and its own attachments untouched. If the host
couldn't keep a file, Farhelm names every missing file in a scrollable reminder (or counts unnamed ones) without pushing
my draft or permissions off screen, and never resends anything on its own. That matches what I want.

#### Decision

No additional product work is needed beyond Q1.

#### Why

The landed change resolves both queued attachment-recall bugs, handles late uploads across history walks and closed
views, and fixes the narrow-pane reminder scrolling and layout budget. The remaining items in the landing report are
already accounted for:

- The rare extra Replace/Quit warning when a late upload lands after re-sending identical text is already covered by the
  queued `visible-quit-warnings` plan (explicitly sequenced after this change).
- The outdated Antigravity, Stop/Restart/Resume, session, and shortcut guides are owned by the regular docs refresh,
  which reads the new changelog fragment and updated contract rules.
- The three pre-existing Clippy style warnings are unrelated lint debt with no user effect.

#### What the user would still run into

- User guides briefly describe the older "add all files again" behavior until the next docs refresh. Avoidable, small.
- A rare extra Replace/Quit warning if a late upload finishes after re-typing and sending identical text remains until
  `visible-quit-warnings` lands. Avoidable, small.
- Delivery remains uncertain when the host drops a prompt without confirming it; necessary.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

Pressing Up recalls earlier messages with their own files and recordings—including file-only messages—and Down returns
my draft with its own attachments. Missing files are named in a scrollable reminder, and Farhelm never resends on its
own. That works as expected.

#### Decision

No separate work is needed beyond Q1; let the routine documentation refresh update the outdated guides.

#### Why

Checking `git log` confirms `visible-quit-warnings` has already landed, so history alone no longer triggers Quit or
Replace warnings and that landing leftover is gone. Updating the Antigravity, Stop/Restart/Resume, session, and keyboard
guides is explicitly owned by the routine docs refresh (`website/docs-notes.d/README.md`), which reads `git log`,
`CONTRACT/`, and `releasing/changelog.d/recall-attachments.md` automatically. Creating a separate plan or TODO would
duplicate that workflow.

#### What the user would still run into

- User guides briefly describe the older "add all files again" behavior until the next routine docs refresh. Avoidable,
  small, since the app itself names only missing files.
- Host-lost messages with no local copy cannot be recalled; necessary.
- A displaced draft kept only under Up still disappears on Quit or reset without a warning; deliberate maintainer
  policy, small here.

#### Doubts

None.

#### What changed

Held Option A, updated to reflect that `visible-quit-warnings` has already landed. Member B's Option B didn't persuade
me because the routine docs refresh already handles guide updates from the changelog fragment and contracts without
separate work.

Option: A Confidence: confident Limits: small
