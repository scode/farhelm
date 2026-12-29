# Should cancelling input-method typing after a mid-composition upload keep a returned /clear as plain text?

- Outcome: confident
- Reserved: yes, an unintended /clear starts a fresh conversation and permanently erases host-only undelivered messages
- Asked by: triage of trailing-cancelling-composition-upload-turn-returned.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When a message whose text is literally `/clear` is returned to an empty built-in chat prompt box (after a failed send or
being taken back from the queue), Farhelm keeps it as plain text instead of running Farhelm's built-in `/clear` command
— which starts a fresh conversation and permanently erases any earlier never-delivered messages stored only on the host.
Normally, it stays plain text unless you edit its first word, so starting and cancelling temporary input-method typing
(such as a dead key or CJK composition) leaves it as plain text. Today, if you attach a file that finishes uploading
while temporary underlined input-method text sits directly at the end of `/clear` (with no space), Farhelm treats that
temporary text as an edit to the first word and permanently switches the draft into a typed command. After you cancel
the composition so the box returns to `/clear`, pressing **Enter** while the agent is idle runs Farhelm's built-in
`/clear` instead of sending the text.

The choices were:

- ignore temporary underlined input-method text when updating whether a returned message (or a slash command picked from
  the command menu) became a typed command;
- accept this edge case in Farhelm's written rules;
- drop the finding without code or rule changes.

## As the user

A returned `/clear` message sits in my prompt box as plain text, and I attach a file. While it uploads, I start typing
right after `/clear` with my input method, change my mind, and cancel the unfinished typing so the box looks exactly as
it did before. When I press **Enter** to send the message with the file, Farhelm instead runs its built-in `/clear` —
starting a new conversation and permanently wiping earlier undelivered messages on the host — simply because the upload
happened to finish while I was mid-composition.

## Decision

Keep a returned message's plain-text status (and any slash command picked from the command menu) tied strictly to
committed edits while input-method composition is active, so an upload finishing mid-composition never changes what
**Enter** does once composition is cancelled.

Limits: none specific to this decision. Actually committing an edit to the first word still switches a returned message
to a typed command, as it does today.

Accepting the edge case in Farhelm's written rules was turned down because a background file upload finishing should
never silently flip what **Enter** does, the consequence is permanent loss of host-only undelivered messages, and other
parts of the prompt box already guard against uncommitted input-method text.

## Why

While the four-step `/clear` sequence is rare, the underlying behavior makes no sense to a user: whether **Enter** sends
a message or wipes the conversation and its undelivered history depends on whether an upload finished a moment earlier
or later. The maintainer already ruled on December 24 (`#6812`) to keep recalled or returned `/clear` distinct from
typed built-in `/clear` (`R-51AQN`), and the same bug also strips a previously selected agent command when an upload
finishes mid-composition.

On the implementation side, `crates/gui/farhelm-gui/src/direct_agent/view.rs` already checks
`holds_marked_text(window, cx)` in three adjacent places (`slash_target`, the history-walk upload branch, and
`voice_prompt`); only `upload_finished`'s `sync_draft` call omitted it. Guarding that update (or separating committed
draft meaning from provisional marked text so voice-recording offsets stay aligned) is a focused change (~40–80 lines
including tests, or less if skipping the text update during composition keeps recording offsets intact) without
rewriting input-method handling.

## Where the members differed

In Round 1, B and C chose Option A while A chose Option B (judging the four-coincidence scenario too rare to risk
touching delicate input-method edit tracking). In Round 2, A moved from B to A after seeing that neighboring code
already uses `holds_marked_text`, making the fix much smaller and safer than assumed (noting it would revert to
accepting the case if keeping voice-recording positions intact turned out to require complex separate tracking). All
three ended confident on Option A with no limits. The best argument against is A's original concern combined with B's
implementation caveat: the scenario requires an unusual chain of events, and if preserving voice-recording offsets
during composition requires separate committed-vs-provisional text tracking rather than a small guard, the complexity
could outweigh the rare trigger.

## Members' answers

### A, first answer

#### As the user

I can't come up with a realistic situation. The box holds a returned message that says exactly `/clear`. I start
composing a character right behind it, an upload finishes in that instant, I cancel, and I press Enter. By then I see
`/clear` in the box. If I press Enter on that, I probably expect the conversation to be cleared.

#### Decision

Leave it as it is, and note the case in Farhelm's written rules.

#### Why

It needs four unusual things together, starting with a returned message that is literally `/clear`. Typing `/clear`
normally runs the command, so it rarely becomes a message at all. Ordinary returned messages aren't affected, because
only slash commands change meaning.

What happens also matches what is on screen: the box says `/clear`, and Enter clears. The difference between a `/clear`
that is text and one that is a command is already hard for a user to see.

The change isn't large, but it touches how Farhelm tracks edits during composition, which is delicate and easy to break
for people who use input methods every day. That's a poor trade for a case nobody is likely to meet.

#### What the user would still run into

In this exact sequence, Enter starts a new conversation and removes earlier undelivered messages kept on the host.
Nothing fundamental requires this. Removing it takes A. A typical user wouldn't run into it, although someone who did
could lose those messages.

#### Doubts

If the same timing affected ordinary drafts, I'd fix it. I found no sign of that in the code, but I didn't run it with a
real input method.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

I still can't come up with a realistic situation. It needs a returned message that says exactly `/clear`, unfinished
input-method typing right behind it, an upload finishing in that instant, and then a cancel. If it did happen, I'd
expect cancelling to leave everything as it was.

#### Decision

An upload that finishes while I'm composing no longer changes what my message means. Only text I've actually entered can
do that.

#### Why

On rarity alone I'd leave this. But principle 8 makes an exception for extremely simple fixes, and this looks like one.

When an upload finishes during composition, Farhelm can attach the file and leave its record of my text alone until the
composition ends. The check for "is the user composing?" already exists and is used in the code right next to this. When
composition ends, the normal update catches up.

It also removes behavior that makes no sense to a user: a file finishing its upload shouldn't change what Enter does.

#### What the user would still run into

None.

#### Doubts

B says that simply skipping the update would break the tracking of voice recordings. From reading the code, I don't
think so: during composition a recording is attached without inserting any text, so its position can be updated
afterwards. If that's wrong and the change grows into separate tracking of entered and unfinished text, I'd go back to
accepting the case. I haven't run it.

#### What changed

I moved from B to A. I had assumed that the fix meant risky changes to how Farhelm follows edits during composition. C
pointed out that the neighboring code already has this check. After reading it, I think the change is a few lines and a
test, below the brief's estimate.

Option: A Confidence: confident Limits: none

### B, first answer

#### As the user

I take back a message containing `/clear`, attach a file and start adding something using my input method. I change my
mind and cancel the unfinished typing. The message looks exactly as it did before.

I'd expect Enter to send it with the file. Discovering that I'd opened a new conversation and lost earlier undelivered
messages would be alarming. I couldn't possibly connect that outcome to when the upload finished.

#### Decision

Cancelling composition must preserve the meaning of a returned message or a previously selected command. Only a
committed edit should change how Farhelm interprets it.

#### Why

The particular sequence is unusual. The broader problem is that finishing an unrelated operation can change what Enter
does without any lasting edit by the user.

The editor already prevents commands from running during composition. But saving a draft when an upload finishes can
treat temporary text as a permanent edit to its first word. Cancelling the composition then restores the spelling
without restoring the meaning.

Keep command interpretation tied to committed edits across all draft updates. Continue tracking temporary text where
needed for recording positions and attachments. Simply skipping draft updates during composition would break that
existing behavior.

The consequences justify the modest change. A successful built-in clear removes the previous conversation's undelivered
history, including writing that may have no other copy.

#### What the user would still run into

None specific to this decision. Actually editing the first word can still turn the message into a typed command, as it
does today.

#### Doubts

None. The exact timing was established by reading the code, without a live input-method reproduction.

Option: A Confidence: confident Limits: none

### B, final answer

#### As the user

I take back a message containing `/clear`, attach a file and start adding something using my input method. I cancel the
unfinished typing. The message looks exactly as it did before.

I'd expect Enter to send it with the file. I wouldn't expect the timing of the upload to decide whether I lose my
previous conversation's undelivered messages.

#### Decision

Cancelling composition must preserve the meaning of a returned message or a previously selected command. Only committed
edits should change how Farhelm interprets it.

#### Why

A returned `/clear` is unusual, but the distinction between a message and a command is deliberate. The same distinction
protects an explicitly selected agent command when Farhelm offers a command with the same name.

Farhelm already prevents executing commands during composition. Extend that reasoning to saving the draft's meaning.
Continue tracking provisional text where necessary to keep recording positions valid.

This is more delicate than simply skipping the draft update. The existing recording behavior needs to survive, and a
genuine committed edit to the first word must still relinquish the previous meaning.

The potential loss of earlier undelivered writing justifies the focused change.

#### What the user would still run into

None specific to this decision.

#### Doubts

None about the intended behavior. The exact timing was established through source inspection rather than a live
input-method reproduction.

#### What changed

A's strongest point is that `/clear` visibly looks like a command. But the same visible text sends a message if the
upload finishes a moment earlier. That inconsistency is exactly what should disappear. C correctly identifies the
existing composition guards, though I wouldn't assume the fix requires no additional state.

Option: A Confidence: confident Limits: none

### C, first answer

#### As the user

A returned `/clear` message sits in my prompt box as plain text, and I attach a file. While it's uploading, I start
typing right after `/clear` with an input method (such as a dead key or CJK composition), realize I don't want it, and
cancel the composition so the box is back to `/clear`. Because the file upload happened to finish while the underlined
temporary text was on screen, pressing Enter now runs Farhelm's built-in `/clear`, wiping the conversation and
permanently deleting any host-only undelivered prompts. Cancelling an input-method composition should leave my prompt
unchanged.

#### Decision

Ignore temporary underlined input-method text when updating whether a returned message (or picked command) became a
typed command, so cancelling composition after a mid-composition upload leaves `/clear` as plain text.

#### Why

Although this exact `/clear` sequence is contrived, the consequence is irreversible loss of host-only undelivered
prompts and an unintended fresh conversation—and the underlying defect is simply one missed guard. In `view.rs`,
`slash_target`, the history-walk upload branch, and `voice_prompt` right below `upload_finished` all already check
`holds_marked_text(window, cx)` so uncommitted IME text isn't treated as a committed edit; only `upload_finished`'s
`sync_draft` call omitted it.

Adding that guard (~40–80 lines including tests) fixes the cause cleanly with zero new state or architectural
complexity, also protecting picked agent commands from losing their pick during mid-composition uploads.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### C, final answer

#### As the user

A returned `/clear` message sits in my prompt box as plain text, and I attach a file. While it uploads, I start typing
right after `/clear` with an input method (such as a dead key or CJK composition), change my mind, and cancel the
composition so the box returns to `/clear`. Because the background upload happened to finish while temporary underlined
text was on screen, pressing Enter now runs Farhelm's built-in `/clear`, wiping the conversation and permanently
deleting earlier host-only undelivered prompts. Cancelling unfinished input-method typing should leave my prompt's
meaning unchanged.

#### Decision

Keep a returned message's plain-text status (and any previously picked command) tied strictly to committed edits while
input-method composition is active, so cancelling composition after a mid-composition upload leaves `/clear` as plain
text.

#### Why

Although this exact `/clear` chain is unusual, an unintended built-in `/clear` permanently erases host-only undelivered
prompts, and the same defect strips picked agent commands when an upload finishes mid-composition. Farhelm explicitly
keeps returned `/clear` distinct from typed `/clear` (`R-51AQN`) precisely to prevent accidental wipes, and an
asynchronous file upload finishing in the background should never silently flip that meaning.

In `view.rs`, `slash_target`, the history-walk upload branch, and `voice_prompt` right below `upload_finished` already
check `holds_marked_text(window, cx)`. Guarding `upload_finished`'s `sync_draft` call (or separating committed draft
meaning from provisional text) keeps committed `draft.text`, `draft.kind`, and recording offsets consistent until
composition either cancels or commits—matching the existing guards in ~40–80 lines without rewriting input-method
handling.

#### What the user would still run into

None.

#### Doubts

None.

#### What changed

Nothing changed; I remain confident in Option A. Member A's strongest argument—risky churn in delicate IME code for a
rare scenario where the box shows `/clear`—overstates the change: `view.rs` already uses `holds_marked_text` in three
adjacent places, and leaving `draft.text`/`draft.kind` on committed text during an async upload keeps recording offsets
aligned (addressing Member B's note) without altering normal IME editing.

Option: A Confidence: confident Limits: none
