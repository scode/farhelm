# Can a space turn returned text into a command?

- Outcome: confident
- Reserved: yes, loss of undelivered messages
- Asked by: landed-plan review of ime-cancel-upload-returned-clear
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should cancelling input composition and editing after a returned command word keep the message literal? Does file upload
need further changes?

## As the user

A message containing /clear comes back unsent. I start composing after it, cancel, add a space and press Enter. Starting
a new conversation could erase other unsent messages from Up history.

## Decision

Cancelled composition (confident). Change — After cancellation, a space might make a returned or recalled /clear run as
a command. This hasn’t been reproduced live. Keep it literal when edits stay outside the first word. Deliberately
replacing that word, even with identical text, should still invoke the command. Test both cases.

Upload completion (confident). Leave as landed — no follow-up. A completed upload preserves the message and attachment.
Reopening the editor mid-composition may turn provisional text into ordinary text that needs manual editing. Keeping the
entire input interaction alive would cost more than this rare inconvenience warrants.

## Why

A cancelled composition can make the next edit look like a full replacement. Finishing cancellation in the editor can
preserve the difference between adding a space and replacing the word. The sequence was found in source and hasn’t been
reproduced with a live input method.

## Where the members differed

A initially judged the sequence too rare. C initially checked an older editor. After verifying the pinned version all
agreed that an identical paste can remain deliberate. Everyone accepted the upload fix.

## Members' answers

### Q6: A, first answer

#### As the user

I struggle to picture this happening. I'd need a returned message that says only `/clear` and that I meant as words for
the agent. I'd then start composing text after it with an input method, cancel, type just a space and press Enter. If
the conversation cleared, I'd be surprised, though the box did say `/clear`. If I typed any real words after it, it
would go out as a message.

#### Decision

Leave it as landed. Don't add protection or schedule an investigation unless someone reports it.

#### Why

The editor code supports the concern. When an input method cancels by sending empty text, the editor component keeps its
old copy and reports the next edit as replacing everything. Farhelm then treats `/clear` as newly typed. Some input
methods cancel in a different way that doesn't leave this behind.

Losing undelivered messages would matter, but it takes a chain of unusual steps. An ordinary `/clear` that Farhelm
refuses comes back as a command anyway, so this affects only a literal `/clear` message.

Option B sounds simple, but Farhelm must still recognize when someone deliberately replaces the word with the same
command. An investigation would mostly confirm what the code already shows.

#### What the user would still run into

- In that exact sequence, Enter can clear the conversation and lose undelivered messages. Nothing fundamental requires
  this. Removing it would take remembering that a composition was cancelled and comparing the text on the next edit,
  plus a test. A typical user won't meet it.

#### Doubts

Nobody has reproduced it with a real input method. If someone is already changing this editor code, the fix may be small
enough to include.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I start composing text after a returned `/clear`, cancel, add a space and press Enter. I didn't touch the command word,
so it should go out as a message. If I instead select the word and paste `/clear` over it, I've replaced it on purpose.
That should count as a fresh command, whether or not I cancelled a composition just before.

#### Decision

Keep the returned message literal after a cancelled composition and edits outside its first word. Deliberately replacing
that word always counts as a fresh edit, including an identical paste immediately after cancelling.

#### Why

The project uses version 1.1.0 of the editor library. There, telling the editor that composition has ended clears its
old copy when the text is unchanged. Farhelm's own cancel action already does this. Doing the same when an input method
cancels means the next edit reports its true position. A space at the end stays harmless, and an identical paste is
recognized as a replacement.

That removes any need for C's exception. C's argument rests on version 0.9.1, which this project doesn't use for this
editor. Ignoring the next edit's position would work, but it would break the existing rule in one case for no gain.

The sequence is unlikely, but it can lose undelivered messages and the fix is small. Automated tests should cover the
space and the identical paste separately, each immediately after cancellation.

#### What the user would still run into

None.

#### Doubts

Nobody has reproduced this with a real input method, and the fix is untested. If ending composition at that point proves
unsuitable, C's approach is a safe fallback, because it errs towards sending the text as a message.

#### What changed

I no longer treat the identical-paste exception as an equal alternative. The version the chair confirmed makes it
unnecessary, so I've settled on deliberate replacement always working.

Option: B Confidence: confident Limits: none

### Q6: B, first answer

#### As the user

I’m retrying a message containing `/clear`. I start composing an extra word using my input method, cancel it, then add a
space. The message still looks like the one Farhelm gave back to me. I press Enter expecting it to reach the agent.

Starting a fresh conversation and losing access to undelivered messages would be a serious surprise. I made no change to
the command word.

#### Decision

Keep returned messages literal through cancellation and subsequent edits outside the first word. Deliberately replacing
that word, including pasting the same word over a selection, should still let me invoke a command.

#### Why

The source provides stronger evidence than the brief suggests. The editor can remove an empty composition mark while
retaining the original text for its next change report. That report then describes a replacement starting at the
beginning of the document. Farhelm has already stopped treating the editor as composing, so it can mistake the report
for a deliberate replacement.

The editor adapter already knows how to finish cancellation without leaving that bookkeeping behind. Address the
distinction there and cover the next committed edit with automated regression cases, including deliberate replacement.
Comparing the resulting text alone would break intentional pastes.

The potential loss outweighs the narrow circumstances. This also follows the maintainer’s earlier decision about
committed edits.

#### What the user would still run into

Deliberately replacing `/clear` with identical text can still turn it into a command. That is an intentional editing
gesture, consistent with other returned commands. Adding ordinary trailing whitespace should carry no such risk.

#### Doubts

I haven’t reproduced the operating-system event sequence. The source establishes the problematic sequence when that form
of cancellation occurs.

Option: B Confidence: confident Limits: none

### Q6: B, final answer

#### As the user

I recall an agent’s `/clear` message, start composing an argument, cancel it and add a space. I expect Enter to send the
original message. Losing the conversation and earlier undelivered messages would be a serious surprise.

If I instead select the whole word and paste `/clear` over it, I expect that deliberate replacement to work exactly as
it would before I started composing.

#### Decision

Preserve a returned or recalled message’s literal meaning through cancellation and subsequent edits outside its first
word. Deliberately replacing that word, even with identical text immediately after cancellation, must still count as a
fresh edit.

#### Why

The sequence is unusual, but an accidental clear can discard other writing. The editor’s existing cancellation behavior
provides a promising way to prevent that without weakening deliberate replacements.

Farhelm pins `gpui-base` 1.1.0. In that version, `unmark_text` clears the saved original when the text has returned to
its previous value. Farhelm’s own composition-discard helper already uses this behavior. An empty marked replacement
alone can leave the saved original behind and distort the next edit report.

Finish cancellation at that boundary. Cover both a subsequent trailing space and an identical first-word paste with
automated regression cases. Ignoring the next edit’s location would unnecessarily lose the distinction.

#### What the user would still run into

None from the recommended behavior.

#### Doubts

No real input method has reproduced the sequence. The relevant editor behavior is established from source.

#### What changed

I retain B. The chair’s verification settles the dependency-version disagreement. C’s proposed exception for identical
replacement relies on an older version’s behavior. There is no demonstrated need to sacrifice an existing deliberate
editing gesture in the version Farhelm uses.

Option: B Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

A literal `/clear` message failed to send and came back into my prompt box. Using an input method, I start composing at
the end of `/clear`, cancel the composition, and then press Space (to add more words or right before pressing Enter).
When I press Enter, instead of sending my message, Farhelm runs `/clear`, wiping the conversation and clearing my
undelivered messages from **Up** history. That's a nasty, silent data loss triggered by ordinary editing, even with no
file upload involved.

#### Decision

Fix the editor's composition tracking so cancelling an input-method composition (or accepting by unmarking) and then
typing a space keeps a returned `/clear` literal, while deliberate edits to the first word still run commands.

#### Why

Code inspection of `gpui-base 0.9.1` (`src/input/base/state.rs`) confirms this bug is real, not merely theoretical:
`replace_and_mark_text_in_range` saves `self.ime_original_text`, and neither cancelling with empty text
(`new_text.is_empty()`) nor `unmark_text()` clears it—even Farhelm's own `discard_composition` hits this path. On the
very next ordinary keystroke (such as Space), Kit's `emit_change` consumes `ime_original_text` and emits a synthetic
full-document edit starting at byte `0`. Farhelm already wrote a workaround in
`TextInputState::subscribe_composer_edits` (`components/text_input.rs`) using a `composing` flag to ignore that byte-`0`
offset, but it resets `composing` as soon as `is_composing()` turns false—before Kit consumes `ime_original_text`.
Latching that flag until the next `InputEditsEvent` (and clearing it on programmatic `set_text`) is a ~10-line fix in
one function plus a regression test, with no changes to `slash.rs`, and prevents accidental `/clear` from wiping
undelivered history.

#### What the user would still run into

If someone cancels an input-method composition on a returned `/clear` and, as their very next edit, pastes the exact
string `/clear` over itself without changing a byte, Farhelm keeps the literal message meaning rather than switching to
the `/clear` command. Avoiding even that would require fixing `gpui-base` upstream to clear `ime_original_text` on no-op
cancel; it is small because nobody relies on an identical self-paste right after a cancelled composition, and editing a
character or using the slash menu still runs `/clear`.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

A returned literal `/clear` message sits in my prompt box. Using an input method, I start composing at the end, cancel,
type a space, and press Enter. I expect my literal message to go to the agent—never to clear the conversation and wipe
my undelivered messages from **Up** history. At the same time, if I deliberately select `/clear` and paste `/clear` over
it, that intentional replacement should still count as typing the command fresh.

#### Decision

Keep a returned or recalled `/clear` message literal when an input-method composition is cancelled and followed by edits
outside the first word, while preserving deliberate replacement of the first word—including pasting identical text over
it—as a fresh command.

#### Why

Checking the pinned `gpui-base 1.1.0` (`src/input/base/state.rs:5728-5746`) confirms why this is clean: `unmark_text()`
already clears `self.ime_original_text` when `self.text` is unchanged (and emits a change only if it changed), whereas
cancelling via empty `replace_and_mark_text_in_range` clears `ime_marked_range` without calling `unmark_text()`. Calling
`unmark_text` in Farhelm's editor adapter (`components/text_input.rs`) when composition ends without a change event
clears the stale `ime_original_text` at the source—without wiping undo history or adding a fallback flag that blinds the
next edit's byte offset. As a result, a trailing space reports its real end offset and keeps `DraftKind::Message`, while
deliberately pasting identical `/clear` over `/clear` still reports byte `0` and flips to `DraftKind::Typed` per
`R-51AQN`. Even though the sequence is narrow and unreproduced with a live OS input method, the fix is tiny and prevents
silent loss of undelivered history.

#### What the user would still run into

None. Trailing edits after a cancelled composition keep literal messages safe, and deliberate identical-text replacement
keeps working.

#### Doubts

No live OS input-method reproduction exists, though the editor sequence is established in `gpui-base 1.1.0` and can be
covered by automated regression tests for both trailing space and identical-text replacement.

#### What changed

Held Option B (`confident`), and updated both the mechanism and `Limits` (from `small` to `none`). I had mistakenly
checked `gpui-base 0.9.1` earlier; verifying pinned `gpui-base 1.1.0` confirmed Member A's and Member B's point that
`unmark_text` clears `ime_original_text` when text is unchanged, so we can fix the cause cleanly without sacrificing
deliberate identical-text replacement.

Option: B Confidence: confident Limits: none

### Q7: A, first answer

#### As the user

I'm composing text after a returned message when my file finishes uploading, and I cancel the composition. Enter sends
the message with its file, as I'd expect. I wouldn't notice anything else missing.

#### Decision

No other work after landing.

#### Why

The reported bug is fixed at its cause: a background upload no longer reinterprets text I haven't committed. Tests cover
cancelling, committing, recreating the editor and interrupting with Ctrl+C.

The only substantial leftover is the separate case in Q6, which predates this change and doesn't involve uploads. The
tests call the editor's input-method functions directly and don't use a live input method. That's acceptable for a rare
case, and a manual pass isn't justified.

#### What the user would still run into

- The rare cancel-then-space case in Q6. Nothing fundamental requires it, and a typical user won't meet it.

#### Doubts

Cancelling with a Mac input method is untested. The fix depends on whether the editor is composing and has no
Mac-specific part, so I don't expect a difference.

Option: A Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I attach a file while correcting a returned message. The upload finishes before I finish typing. I cancel the correction
and send the original message, or switch sessions and come back to it later.

I want my text and file to stay together, and I want Enter to follow the meaning of the message I’m looking at.

#### Decision

Beyond Q6, leave the landed behavior in place. Keep the visible writing when the editor has to be recreated, and
preserve deliberate command choices only while they still fit that writing.

#### Why

The upload no longer changes the live message’s meaning during composition. The saved copy accounts for provisional text
and recording positions, and cancellation restores the committed draft. The existing regression cases cover both
cancellation paths followed immediately by Enter, committed edits, recreating the editor and recovering visible text
through Ctrl+C and Up.

The subsequent prompt and recording changes don’t give me another concrete failure to address. Preserving an input
method’s entire unfinished interaction across editor replacement would add substantially more complexity than retaining
the visible text.

#### What the user would still run into

If the editor is recreated during composition, the visible provisional text can become ordinary text. The user may have
to edit it manually instead of cancelling the original composition. A previously selected command can also lose its
special meaning if that text changed its name.

Keeping the original editor alive across more transitions could reduce this inconvenience. It requires an editor
replacement during an unfinished composition, and the writing remains available, so I consider it small.

#### Doubts

The automated cases exercise editor callbacks, without establishing every platform’s input-method behavior.

Option: A Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

When a file upload finishes while I'm composing text with an input method on a returned `/clear`, cancelling the
composition keeps `/clear` as a literal message and sends it with the attached file on Enter, while committing an edit
to the first word turns it into typed text as expected and Ctrl+C still preserves my visible text in **Up** history.

#### Decision

No other work is needed for `ime-cancel-upload-returned-clear` beyond the composition-tracking fix in Q6.

#### Why

PR #7280 cleanly keeps `self.slash.draft` and `self.recordings` strictly committed while composing, projects provisional
text only onto cloned `PromptDraft` snapshots for remounts and Ctrl+C, and reconciles `PromptDrafts` in `composer_moved`
once composition ends. Landing also integrated it cleanly with `voice-upload-in-prompt-history` and
`replace-readonly-prompt-box`. The one remaining gap—empty-preedit cancel and `unmark_text` leaving `ime_original_text`
armed in Kit—is Q6, and adding Q6's regression test will also cover the empty-preedit cancellation path that the
Linux-style test alone missed.

#### What the user would still run into

None beyond Q6.

#### Doubts

None.

Option: A Confidence: confident Limits: none
