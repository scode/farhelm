# Follow-ups after giving the missing-file reminder its own row and hiding the Up hint during question forms

- Outcome: tentative
- Reserved: yes, accepting the smallest-window form button overflow in Q4 would weaken an existing product guarantee
- Asked by: landed-plan review of returned-prompt-missing-file-row
- Commit: 1b297ea01c96fb5b24594d992a8e4e094121290e
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When an unsent or queued chat message comes back while you are writing something else, Farhelm shows a note quoting the
message (usually with "(Up recalls it)"). Farhelm now puts the reminder to attach lost files again on its own full-width
row directly below that returned-message note — both sit above the text box, or below any open question form when a form
replaces the text box — with its own screen-reader label so long quotes never cut it off. On closed sessions, that
reminder row is omitted while the main note still states how many files were attached. Farhelm also hides the "Up
recalls it" hint while an open question form from the agent replaces the text box (bringing it back when the form closes
or minimizes) and tightens short-window spacing inside open question forms.

Four follow-up questions came out of reviewing these changes:

1. **Open question form's Next button pushed out of view at the smallest window and largest text size when a failed
   upload stacks beside other warnings:** Farhelm promises that even at the smallest supported window size (where the
   chat pane inside the window shrinks to 320 by 420 pixels after sidebars and headers) and the largest text size, an
   open question form keeps its buttons and error messages in view while leaving part of the conversation visible above
   it. When several things stack up at once in that smallest chat pane at the largest text size — a returned message
   with a missing-file reminder, a kept voice recording waiting to be sent or discarded, the settings bar wrapped onto
   two rows, a failed file upload banner, and a multi-step question form on a second question that asks for typed text
   and shows a validation error — the form's Next button is pushed below the bottom of the chat pane. (On the first
   question, or without the failed upload, the button stays in view; dismissing the upload error, enlarging the window,
   or lowering the text size should bring it back.) Should Farhelm document this pile-up as an accepted limit on the
   smallest-window guarantee (a choice reserved for the maintainer because it weakens an existing product guarantee),
   plan a follow-up so secondary warnings and upload banners give up vertical room while a question form is open, or
   defer it for later review?
2. **Missing-file reminder counting lost files without naming or restoring them:** When a message comes back while you
   are typing something else (or when several messages return at once), Farhelm saves the message text in Up-arrow
   history and shows how many files to attach again (for example, "Re-attach 3 files."), even though Farhelm had already
   uploaded those files to temporary storage on the host machine moments earlier. Instead of restoring those files with
   the recalled message or naming them, it drops their names and paths. For screenshots pasted straight from the
   clipboard, you may have no easy way to find or recreate them. Should Farhelm defer this for later review, plan a
   follow-up now so returned messages keep their attachments when recalled with Up (or at least name lost files), or
   keep the count-only reminder for good?
3. **32-file attachment limit refusal showing an outdated free-slot count after you remove files:** When you already
   have 32 files attached (counting uploads still in progress) and try to add another, Farhelm refuses the addition and
   shows how many attachment slots were free at that moment (for example, saying 0 of 32 slots are free). If you then
   remove one or more attached files (or an upload fails) to make room, that message stays on screen unchanged and still
   claims 0 slots are free, making it look like removing a file did not help even though dropping the file again now
   works. Should Farhelm defer this for later review, fix it in a small follow-up now, or leave the message as it is for
   good?
4. **Anything else needed after these changes:** Beyond items 1 through 3 (and excluding a rare case already accepted as
   a limit where restarting an agent while two windows are open can replace a recovery note), does anything else in
   these changes need a fix, follow-up, or decision?

## As the user

1. I use the largest text size in a small window so I can read comfortably. A brief connection hiccup interrupts both a
   message (leaving a returned-message note and missing-file reminder) and a file upload (leaving a failed-upload
   banner), while a kept voice recording is also waiting and the narrow pane wraps the settings bar onto two rows. The
   agent asks me a multi-step question; on the second step, which asks for typed text, I trigger a validation error and
   the form's Next button disappears below the bottom of the chat pane. I should not have to shrink text I need
   enlarged, resize the window, or guess that dismissing an unrelated upload error will uncover the form's button.
2. While the agent is busy, I paste three screenshots from my clipboard, type "compare these", and queue the message, so
   Farhelm uploads the screenshots to the host machine. Before the agent runs that message, I start typing a follow-up
   draft — and then I stop the agent (or a disconnect returns the queued message). Farhelm puts "compare these" in
   Up-arrow history and tells me "Re-attach 3 files." My clipboard has already moved on, so those screenshots may exist
   nowhere else I know of, even though Farhelm had them uploaded a moment ago. I want pressing Up to bring back the
   message with its files.
3. I have 32 files attached and drop one more. Farhelm tells me the file was not attached and 0 of 32 slots are free. I
   remove two attached files to make room, and the warning still says 0 of 32 slots are free. I wonder whether removing
   the files failed, or whether I have to start the message over.
4. An agent is waiting for my permission to run a command. Earlier, a queued message came back while I was typing
   another draft, so Farhelm shows a note quoting it with "Up recalls it." I clear my draft and follow Farhelm's hint by
   pressing Up and then Enter to recover and resend my message — and instead Up moves the highlight in the permission
   prompt and Enter answers it, potentially allowing a command I never meant to allow. Separately, if a single message
   is cut off during a disconnect while I am typing something else, Farhelm quotes it and tells me it was not sent
   without mentioning that Up recalls it, unlike every other returned-message note.

## Decision

1. **Open question form's Next button pushed out of view at the smallest window and largest text size when a failed
   upload stacks beside other warnings — tentative (recommendation, reserved for the maintainer):** Plan a follow-up so
   secondary warnings and upload banners yield vertical room when an open question form runs out of space — using a
   bounded scrollable or compact area (keeping upload failures visible with keyboard-accessible details, while keeping
   the missing-file reminder itself visible) — so the form's buttons, validation errors, and part of the conversation
   stay in view down to the smallest window and largest text size. Accepting this pile-up as a documented limit (which
   one dissenting view favored as rare enough to live with) or deferring it for later review was turned down by a 2–1
   majority because the failing chat pane matches Farhelm's smallest supported window, a single connection hiccup can
   naturally create both a returned message and a failed upload, and a user who needs large text should not have to
   shrink text, resize the window, or guess that dismissing an unrelated upload banner will uncover the Next button.
   - _Limits:_ At the smallest window and largest text size with several notices stacked at once, reading full upload
     error details or every stacked warning may take scrolling or expanding the compact notice area (or minimizing the
     form), and the form's own scrollable body shows only a couple of lines at a time (necessary, because the smallest
     chat pane at maximum text size cannot physically fit every warning and form control at full height simultaneously).
2. **Missing-file reminder counting lost files without naming or restoring them — confident:** Plan a follow-up now so
   returned messages kept in Up-arrow history keep their uploaded attachments (including voice recordings and messages
   containing only files), restoring them when recalled with Up while keeping your current draft's attachments separate,
   and naming any file that can no longer be restored instead of showing only a count. Handle this together with the
   closely related bug where pressing Up on any sent message loses its files or mixes them with your current draft's
   files. Deferring it or keeping a count-only reminder was turned down because dropping already-uploaded files loses
   work you made (especially pasted screenshots) solely because history currently stores only text; only naming the
   files was turned down as a weaker patch when Farhelm can restore them.
   - _Limits:_ If a file has genuinely been deleted from the host machine (for example after a host reboot) or an older
     history entry from before this change never recorded which files were attached, Farhelm cannot re-attach it and can
     only name any identifiable missing file and explain what could not be recovered (necessary, because the file or its
     identity no longer exists).
3. **32-file attachment limit refusal showing an outdated free-slot count after you remove files — confident:** Fix this
   in a small follow-up now so the 32-file attachment refusal stays truthful as you remove files or in-progress uploads
   finish or fail — either by updating the free-slot count live while shown or by phrasing the count from when the files
   were refused in the past tense with clear next-step wording (such as telling you how many slots were free at the time
   and to remove a file and try again), without hiding that the dropped files were not attached. Deferring it or leaving
   it as is was turned down because the message goes false right when you act on it, and Farhelm's rule is to fix untrue
   messages with the smallest correction that makes them true. Clearing the message when a file is removed was turned
   down because it could mislead you into thinking the refused files were automatically attached.
   - _Limits:_ You still have to attach the refused file again after making room (avoidable by auto-attaching refused
     files later, which could surprise users; small because attaching again is easy and hitting 32 files is uncommon).
     If past-tense wording is chosen rather than a live counter, the message will not update as you remove files
     (avoidable by updating the count live; small because hitting 32 files is rare and the past-tense wording clearly
     describes the earlier attempt). A compact single-line warning in narrow panes also will not spell out separately
     that uploads still in progress use slots (avoidable with longer text that would wrap in narrow panes; small because
     hitting 32 files is rare and the upload list is visible right above it).
4. **Anything else needed after these changes — confident:** Schedule a follow-up covering two verified gaps in the same
   recovery-hint behavior:
   - Stop showing the "Up recalls it" hint whenever another control handles the Up key ahead of message history —
     specifically a waiting permission request over an empty text box and (by a 2–1 majority, with one dissenting view
     that would leave the slash menu alone because Up visibly moves its highlight and nothing submits unexpectedly) an
     open slash menu — saying instead that the message is in history and restoring the Up shortcut hint once Up reaches
     history again. Leaving this alone was turned down because following Farhelm's own hint to press Up and Enter over
     an empty text box while a permission request is waiting can select and submit an unintended permission answer.
   - Give a single unsent message cut off during a disconnect that still has text in history (whereas multiple cut-off
     messages already show the hint) the same "Up recalls it" hint as other returned messages. Leaving it out was turned
     down because knowing how to recover your message is worth more than fitting a couple of extra words of the quoted
     message on that line.
   - _Limits:_ While a question form, a waiting permission request over an empty text box, or an open slash menu handles
     the Up key, you still must finish or dismiss that control before pressing Up recalls history (necessary, because
     one key cannot control two things at once; the message stays safe in history).

## Why

On Q4, Farhelm promises in `CONTRACT/direct-agents.md` (`R-YC4WY`) and
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-F20D9`) that open forms keep buttons and validation errors in
view down to a `720×560` window at every text size. Verifying `minimum_pane()` in `tests.rs:8450-8458` and
`tests/questions.rs:2185-2192` confirms that the trial's `320×420` pane represents that supported `720×560` minimum
window after sidebar and header chrome. Structurally, `view.rs:10617-10618` adds a hard `STRIP_ROOM` (44 px) above
`prompt_area` to the transcript's `min_h` whenever `dock_open()` is true, and `prompt_warnings()` (`view.rs:9596-9655`)
renders up to five uncapped `flex_none()` rows below the form with zero vertical headroom left after commit `02b3bf76e`
(#6823) shaved short-pane spacing. Giving warnings and upload banners a bounded scrollable or compact height budget that
activates only when an open form runs out of room fixes the structural cause without touching ordinary cases, aligns
with the maintainer's 2026-12-24 ruling on `attachment-failure-strip-unbounded.md`, and stops pixel-shaving
whack-a-mole. The minority argument—that the full pile-up is unlikely, Enter can advance the form, and an extra
scrollable or collapsible region risks hiding warnings meant to stay visible—remains worth weighing because accepting
Q4's limit is reserved for the maintainer.

On Q5, losing pasted screenshots or forcing users to reconstruct attachments from a count is avoidable data loss: both
the desktop outbox (`view.rs:5390`) and host `Undelivered` records (`farhelm-proto`) already hold attachment names and
host paths when `history_entries` (`view.rs:4803-4851`) discards them and drops file-only entries. That mirrors the
artificial UI limit the maintainer rejected in `2026-12-23-unsent-messages-when-agent-exits.md`. Handling
`review_feedback_queue/returned-prompt-loses-its-files.md` together with its sibling
`review_feedback_queue/up-swaps-prompt-attachments.md` solves attachment-preserving prompt history coherently rather
than patching returned prompts in isolation.

On Q6, commit `02b3bf76e` shortened `AttachmentRefusal::Limit(String)` at `view.rs:5691` while leaving the message
frozen across `remove_chip` (`view.rs:6029`) and in-flight upload completion or failure. Because the maintainer already
ruled in `2026-12-24-messages-tell-the-truth.md` to fix untrue messages with the smallest correction that makes them
true, sending `review_feedback_queue/attachment-limit-message-goes-stale.md` through another triage pass costs more than
the 5–10 line fix in `view.rs` (plus a minor wording alignment in `CONTRACT/attachments.md` `R-PRYFD` if switching to
live free slots).

On Q7, commit `02b3bf76e` updated `prompt_warnings()` (`view.rs:9524-9585`) to suppress `"Up recalls ..."` only when
`closed || dock_open`, whereas `DirectAgentView::vertical` (`view.rs:4724-4780`) routes Up/Down in order: (1) open
question form, (2) open slash menu, (3) waiting permission request over an empty editor, and only then (4) prompt
history. Because a `Place::History` note survives clearing the draft, a user who follows `"Up recalls it"` over an empty
editor while a permission request is waiting can highlight and submit an unintended permission answer. Sharing one
helper between `vertical()` and `recovery_note()` fixes the pattern cleanly (and the follow-up should guard against line
wrapping shifting permission buttons when the hint toggles). Separately, `before_quote` (`view.rs:1165`) sets
`HandedBack::CutOff => (UNSENT_NAMED_TEXT, false)`, omitting the Up hint only for a single cut-off message despite its
text sitting in history; flipping that flag makes all four returned-message reasons consistent.

## Where the members differed

- **Q4:** In round 1, A picked Option A (`confident`, `small` limits), doubting whether `320×420` was within the
  `720×560` minimum-window promise and preferring to document the rare pile-up as a limit, while B and C picked Option B
  (`confident`, `necessary` limits) to make warnings and upload banners yield room when a form runs out of space. In
  round 2, after confirming that `minimum_pane()` equates `320×420` with the `720×560` minimum window and that the
  uncapped `flex_none()` rows plus `STRIP_ROOM` are structural, A dropped from `confident` to `unsure` but kept Option A
  because the pile-up is unlikely, Enter can still advance the form, and an extra scrolling or collapsing region could
  hide warnings meant to stay visible. B and C held Option B (`confident`, `necessary` limits), yielding a 2–1 tentative
  majority for Option B (with B favoring a keyboard-accessible compact summary for upload notices while keeping the
  missing-file row visible, and C favoring a bounded scrollable area).
- **Q5:** All three members agreed from round 1 with confidence on Option B (planning a follow-up paired with
  `up-swaps-prompt-attachments.md` so Up history keeps attachments and names any truly missing file), so Q5 did not go
  to round 2.
- **Q6:** All three members agreed from round 1 with confidence on Option B (fixing the stale 32-file refusal in a small
  follow-up), so Q6 did not go to round 2. Members noted both valid phrasings: A favored a live free-slot counter
  computed when drawn, B favored compact past-tense wording so upload failures cannot outdate it either, and C accepted
  either live free slots or past-tense wording.
- **Q7:** In round 1, A and C picked Option A (nothing else needed beyond Q4–Q6), while B picked Option B (`confident`,
  `necessary` limits) after finding both verified gaps in `view.rs` (the Up hint staying shown when a permission request
  over an empty editor or an open slash menu owns Up, and single `HandedBack::CutOff` omitting the Up hint). In round 2,
  after those code paths were verified, A and C both moved to Option B (`confident`), creating a 3–0 confident consensus
  to fix both gaps. Members split 2–1 on one sub-detail: B and C include an open slash menu alongside waiting permission
  requests so the hint uses the exact same rule as `vertical()`, whereas A would leave the slash menu alone because Up
  visibly moves its highlight and changing the note could shift the menu slightly as it opens.

## Members' answers

### Q4: A, first answer

#### As the user

I can't come up with a realistic version of this. I'd need a tiny pane, the largest text, a returned message with a
missing file, a kept recording, a failed upload, and a form on its second question showing an error. If it did happen,
I'd miss the Next button, but I'd see a pile of warnings and dismiss one or enlarge the window.

#### Decision

Leave the layout as it is and accept this pile-up as a limit. Record it in the detailed rule for the form, and leave the
plain product promise unchanged.

#### Why

Each ingredient is uncommon, and all of them together is not something a normal user meets. The harm is small: no answer
is lost, and Enter also moves the form on, so the button isn't the only way forward.

The maintainer has already said that extreme window sizes are "completely outside of reasonable bounds for us to spend a
lot of complexity" on. A fix means deciding which warning gives way and adding another scrolling or collapsing area,
which would affect ordinary cases too.

The trial's pane was 320 by 420 pixels, while the smallest window is 720 by 560. I didn't work out how tall the pane is
in that window, so the trial may be smaller than anything the promise covers.

#### What the user would still run into

The Next button can be out of view in this pile-up. Nothing fundamental requires it. Removing it would take a height
limit on the warnings below a form. A typical user wouldn't run into it.

#### Doubts

Nobody tried fewer of these together, or confirmed that dismissing the upload error brings the button back. If two or
three common ones were enough, I'd choose B.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I have the smallest window and the largest text. A message came back with a missing file, a recording is waiting, an
upload failed, and I'm on the second question of a form with an error showing. The Next button is out of view. I'd be
briefly annoyed, then press Enter, dismiss a warning or enlarge the window. I still can't picture this happening in real
work.

#### Decision

Leave the layout as it is and accept this pile-up as a limit. Record it in the detailed rule for the form, and leave the
plain product promise unchanged.

#### Why

Every failing case needs both the smallest window and the largest text, plus several unrelated leftovers at once.
Nothing the user entered is lost, Enter also moves the form on, and a larger window gives more room.

On another narrow-pane problem, the maintainer said that extreme window sizes are "completely outside of reasonable
bounds for us to spend a lot of complexity" on.

B's expandable summary and C's extra scrolling area each add a new state or a nested scrolling region. Either could hide
warnings that were deliberately kept visible, including the file reminder this plan just made impossible to miss.

#### What the user would still run into

The Next button can be out of view in this pile-up. Nothing fundamental requires it. Removing it takes a shared height
limit for the notices around a form. A typical user wouldn't run into it.

#### Doubts

The product promise names exactly this corner, the smallest window at the largest text, so keeping it is a reasonable
choice. The space is already used up without the failed upload, so another warning might also be enough. If the upload
area could simply shrink to one line while a form is open, and that proved sufficient, I'd take that fix.

#### What changed

I was wrong to suggest that the trial's pane might be smaller than Farhelm allows. The plan itself equates that pane
with the smallest window. So this does break the promise as written, and C is right that the cause is structural. I keep
A because of how unlikely and mild it is, but I'm no longer confident.

Option: A Confidence: unsure Limits: small

### Q4: B, first answer

#### As the user

I use large text and have a narrow conversation pane. I’m answering the agent’s questions when I get to a text field and
make a mistake. I can see the error, but the Next button has disappeared. An unrelated upload failed earlier. It would
never occur to me that dismissing its warning might let me finish the form.

#### Decision

Keep the existing promise about form controls, validation and visible conversation. When space runs short, compact the
upload notices into a visible, keyboard-accessible summary with their details available on demand, while keeping the
missing-file reminder visible.

#### Why

A user should be able to finish the question without dismissing an error they might still need or reducing text to a
size they cannot comfortably read.

The reported trial establishes one failing combination. It doesn't establish that all seven conditions are necessary.
Moreover, the warnings can accumulate together for a reason. A connection problem can interrupt both messages and
uploads.

The form already yields space by scrolling its contents. Several other areas reserve space independently. Give their
combined layout a limit that protects the form’s controls, including on later steps and after validation. Preserve the
upload failure announcement, details and dismissal action. Cover the failing combination in the existing automated
layout tests.

#### What the user would still run into

At the smallest sizes, reading every upload error may take an extra action. There is a physical limit to how much text
and how many controls fit simultaneously. The failure itself should remain apparent, and opening its details should
preserve the answers.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I use large text and a narrow conversation pane. An upload has failed, and I have a recording to deal with later. I’m
answering the agent’s questions when a validation error appears and the Next button disappears. I wouldn't think to
dismiss an unrelated upload failure to get the button back.

#### Decision

Plan a follow-up that keeps the form’s buttons, validation messages and part of the conversation visible. Compact
secondary notices when necessary, with their details available by keyboard, while keeping the missing-file reminder
visible.

#### Why

The full combination is unusual. However, the trial establishes one sufficient combination, without establishing that
all its ingredients are necessary.

The existing minimum-pane test helper explicitly simulates a 720×560 window and reserves 320×420 for the conversation
after allowing for surrounding controls. The trial therefore exercises a size Farhelm already uses to represent its
supported minimum.

The upload strip reserves 44 pixels above the form, while several warnings below it each demand their full height. A
shared height budget would address the pattern. Apply the compact treatment only when the ordinary layout runs out of
room.

Enter provides another way forward in some circumstances. That reduces the harm, but leaves a missing button and an
undiscoverable workaround.

#### What the user would still run into

In a crowded pane, reading every warning in full may require expanding or scrolling its details. Available screen space
fundamentally limits how much can be visible simultaneously. Keep failures apparent and preserve form answers
throughout.

#### Doubts

None.

#### What changed

A’s strongest objection was that the trial might be outside the supported window sizes. The minimum-pane helper directly
addresses that concern. I retain B.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I'm working in a small pane with large text so I can read comfortably. An agent asks me a multi-step question while a
failed upload banner, a kept voice recording, and a returned-message warning are also on screen. On step two, I trigger
a validation error, and the form's Next button gets pushed below the bottom of the pane where I cannot see or click it.
I shouldn't have to shrink my text size, resize my window, or guess that dismissing an unrelated upload error will
uncover the form's button.

#### Decision

Plan a follow-up so secondary warnings and upload banners yield vertical room while a question form is open—by giving
them a bounded scrollable area rather than hard unyielding height—so an open form's buttons and validation messages
always stay in view down to the smallest window and largest text size.

#### Why

Farhelm promises (`R-YC4WY`, `R-F20D9`) that open forms keep buttons and validation errors in view down to the smallest
window at maximum text size. Inspecting `view.rs:9596-9655` and `10617-10620` shows the problem is structural, not
unique to one seven-item trial: `prompt_warnings()` renders up to five `flex_none()` rows with no height cap, and
`upload_strip` (which actually sits above the form, between the transcript and `prompt_area`) adds a hard `STRIP_ROOM`
(44 px) to the transcript container's `min_h` whenever a form is open. Shaving single pixels left zero margin, so any
extra warning or upload banner pushes buttons off screen. While a form replaces the editor, the user cannot send prompts
anyway, so capping/scrolling the warning rows and letting the upload strip yield fixes the root cause once and matches
the maintainer's `attachment-failure-strip-unbounded.md` ruling.

#### What the user would still run into

In a 320×420 pane at maximum text size with many notices stacked at once, the user may have to scroll the warning/upload
area (or minimize the form) to read every notice at once, and the form's scrollable body shows only a couple of lines at
a time. That is necessary: 420 vertical pixels at maximum font size cannot physically display all elements unclipped
simultaneously.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: C, final answer

#### As the user

I use large text in a narrow pane so I can read comfortably. After a brief connection hiccup that interrupts both a
message and a file upload, the agent asks me a multi-step question. On step two, a validation error appears and pushes
the Next button off the bottom of the pane. I shouldn't have to shrink text I need enlarged, resize my window, or guess
that dismissing an unrelated upload error will uncover the form's controls.

#### Decision

Plan a follow-up so secondary warnings and upload banners yield vertical room while a question form is open—through a
bounded scrollable or compact region—so the form's buttons, validation errors, and part of the transcript always stay in
view down to the smallest window and largest text size.

#### Why

Farhelm explicitly promises this (`R-YC4WY`, `R-F20D9`), and `minimum_pane()` in `tests.rs:8450–8458` confirms `320×420`
_is_ the minimum `720×560` window's pane with sidebar and chrome—not smaller than the promise covers. Nor does breaking
it require seven independent coincidences: at 320 px, settings always stack to 58 px, and one connection drop naturally
creates both a returned message and a failed upload. Structurally, `view.rs:10617–10618` adds a hard 44 px
(`STRIP_ROOM`) to the transcript's `min_h` while `dock_open()`, and `prompt_warnings()` (`view.rs:9596–9655`) renders up
to five uncapped `flex_none()` rows with zero headroom left after `02b3bf76e` shaved spacing down to 1 px. Giving
warnings/upload banners a bounded scrollable cap while a form replaces the editor leaves ordinary cases untouched, stops
pixel-shaving whack-a-mole, and matches `attachment-failure-strip-unbounded.md`.

#### What the user would still run into

In a 320×420 pane at maximum text size with several notices stacked at once, reading every warning or upload failure
takes scrolling that bounded area (or minimizing the form), and the form body shows only a couple of lines at a time.
That is necessary: 420 vertical pixels at maximum text cannot physically display every element unclipped simultaneously.

#### Doubts

None.

#### What changed

Held Option B. Checked `tests.rs:8450–8458` to verify `320×420` is indeed the exact `720×560` minimum-window pane
(answering Member A's size doubt), and addressed A's rarity and ordinary-case concerns: a single disconnect stacks
returned-prompt and upload failures together, and a height cap only engages when overflow occurs.

Option: B Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

The agent is busy, so I queue "review these" with three pasted screenshots. I start typing something else, and the
message comes back. Farhelm says "Re-attach 3 files." Which three? I pasted them from the clipboard, and they may exist
nowhere else that I know of. I'd be annoyed, because Farhelm had them a moment ago. I'd want Up to bring back the
message with its files.

#### Decision

Plan a follow-up so that a returned message keeps its files, and recalling it with Up brings back both. The reminder to
attach files again then goes away, except for a file that really is gone, which it names.

#### Why

This is work the user made, and Farhelm throws away its only pointer to it. The files are still on the host, and the app
holds their names and locations when it drops them. The limit comes only from how the message history is stored. The
maintainer rejected that kind of limit for unsent messages: "Yes to getting the messages back. No to the limit."

The cause is wider than this reminder. A queued finding, already high priority, says that Up on any sent message
silently loses its files, and that files attached to the current draft go out with the recalled one. Both come from a
history that remembers only text. One plan should fix both: each entry keeps its own files, and the current draft's
files are set aside with its text. Only naming the files would be a weaker patch.

#### What the user would still run into

A file since deleted from the host can't come back. That is fundamental, and Farhelm should name it.

#### Doubts

This is more than a one-line change, because it touches how drafts are set aside while browsing history. Ordinary triage
could reach the same result later.

Option: B Confidence: confident Limits: necessary

### Q5: B, first answer

#### As the user

I queue three screenshots with “compare these,” then take the message back while writing another one. Up retrieves
“compare these.” The screenshots are gone from the message, and I’ve since copied something else. Knowing there were
three doesn't help me find them.

If I sent two messages with the same words and different screenshots, I need to know which pictures belong to each.

#### Decision

Plan a follow-up to recover returned messages with their own attachments, including recordings and messages containing
only files. Keep the current draft and its files separate, and let me inspect or remove recovered files before sending
anything.

#### Why

The user already uploaded the files. Farhelm can usually put the message back together without asking them to
reconstruct it.

The current code retains names and paths in the returned submission for a while. The loss occurs when history exposes
only its text and eventually keeps only that text. History also leaves the current draft's files attached while
browsing. Fix this together with the queued finding about Up sending another draft’s files.

Keep the association with the individual message wherever Farhelm retains it, including the host’s recoverable message
history. Equal text with different attachments must remain distinguishable. Returning a message should never resend it
automatically.

#### What the user would still run into

An older recovery record may contain only a count. A referenced file may genuinely be gone. Name any identifiable
missing files, explain what cannot be recovered, and preserve the remaining work. A count cannot reconstruct a
screenshot when neither the file nor its identity survives.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

I paste two screenshots from my clipboard, type "Fix the layout in these", and queue the message while the agent works.
Before it runs, I start typing a follow-up—or two queued messages come back together. Farhelm puts my text in Up history
and says "Re-attach 2 files." It doesn't say which files, and because they were pasted screenshots my clipboard has
already moved on, so I have no easy way to find or recreate them even though Farhelm already uploaded them.

#### Decision

Plan a follow-up from this review so returned messages kept in prompt history keep their uploaded attachments (restoring
them when recalled into an empty editor, including file-only returned messages, and naming any file that can no longer
be restored), rather than showing only a count.

#### Why

Losing pasted screenshots or forcing users to reconstruct which files belonged to a returned prompt is lost user work.
Inspecting the code shows this limit is purely artificial: both the desktop `outbox.entries` (`view.rs:5390`) and the
host's `Undelivered` entries (`farhelm-proto`) already hold the attachment names and host paths, and `history_entries`
(`view.rs:4803-4851`) simply discards them and drops file-only entries. That mirrors the artificial UI limit the
maintainer rejected in `2026-12-23-unsent-messages-when-agent-exits.md`. The follow-up should address
`returned-prompt-loses-its-files.md` together with its closely related sibling
`review_feedback_queue/up-swaps-prompt-attachments.md` so Up history handles attachments coherently (setting the current
draft's chips aside during a walk instead of mixing them with recalled prompts) rather than patching returned prompts in
isolation.

#### What the user would still run into

If the host cleans up or loses an uploaded temporary file (such as after a host reboot), or if the host's bounded
undelivered storage trims old attachment paths, Farhelm can no longer re-attach the file and can only tell the user it
is missing. That is necessary because the file or its path no longer exists.

#### Doubts

If coordinating full attachment history (`up-swaps-prompt-attachments.md`) proves much larger than expected, the
maintainer could choose to name the lost files first; even so, scheduling the follow-up now rather than leaving data
loss in the `other` triage bucket is the right call.

Option: B Confidence: confident Limits: necessary

### Q6: A, first answer

#### As the user

I have 32 files attached and drop one more. Farhelm says "1 file not attached. 0/32 slots free." I remove one, and it
still says 0 free. I'd think the removal hadn't worked, and might remove more or give up. Few people attach 32 files,
but whoever does will do exactly this next.

#### Decision

Fix it in a small follow-up. The number of free slots in the message updates as files are removed, so after removing one
it says "1/32 slots free".

#### Why

The message is wrong at the moment the user relies on it, right after doing what it implies. It is rare and mild, so it
would not deserve much effort, but it needs very little: work out the number when the message is drawn instead of when
the file was dropped.

The maintainer has already chosen to fix untrue messages, "each with the smallest correction that makes it true".
Another trip through triage would cost more than the fix.

A live number is better than the other options. Clearing the message would hide that a file was never attached. A longer
past-tense sentence would take a second line in narrow panes, which this plan shortened the message to avoid. The
written rule asks for how many slots were free, so its wording needs a small adjustment.

#### What the user would still run into

The user still has to drop the refused file again after making room. Farhelm could remember it and attach it later, but
attaching a file unasked could surprise people. Few users reach this limit, and dropping again is easy.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I try to add one more file, see that I’m at the limit, and remove two. The warning still says there are no free slots. I
wonder whether the removals worked or whether I have to start the message again.

#### Decision

Fix the refusal wording in a small follow-up. State how many files were refused, how much room there was at the time,
the limit, and that the user can try again.

#### Why

Users are most likely to look at this message immediately after doing something that makes its present-tense count
false.

A historical explanation stays accurate without tracking every subsequent change. For example, “3 files weren’t
attached. There was room for 1 more of 32. Try fewer files.” With no room, suggest removing a file and trying again.

The whole batch is refused, and uploads in progress also occupy places. An upload failing can therefore free space even
without a removal. Clearing the message only on removal would miss that case. Keeping the original refusal also
preserves the explanation of which attempted upload failed.

The wording needs to stay compact enough for the narrow-pane layout. This is a small correction worth settling now given
the maintainer’s prior decision about inaccurate messages.

#### What the user would still run into

The refusal won't provide a live capacity counter. Adding one would require updating it as files are removed and uploads
finish or fail. Most users won't need one because the limit is 32 files and the refusal will clearly describe the
earlier attempt.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

I have 32 files attached to a message and drop one more. Farhelm refuses it and says "1 file not attached. 0/32 slots
free." I remove two attached files to make room, and the warning still says "0/32 slots free." It looks like removing
files didn't actually free any slots, leaving me unsure whether I can drop my file now.

#### Decision

Fix this in a follow-up from this review so the attachment-limit refusal stays truthful when files are removed or
uploads fail—either updating the free-slot count live while shown or phrasing what happened in the past tense alongside
clear next-step wording, without hiding the fact that the dropped files were not attached.

#### Why

The maintainer already ruled in `2026-12-24-messages-tell-the-truth.md` to fix every untrue message with the smallest
correction that makes it true, so leaving this in the review feedback queue would only repeat an already-settled
question. Commit `02b3bf76e` just shortened this exact string at `view.rs:5691` while leaving
`AttachmentRefusal::Limit(String)` frozen across `remove_chip` (`view.rs:6029`). Storing the refused count and
formatting live free slots in `prompt_warnings()` (or keeping the refused-time count in past tense, e.g.
`"1 file not attached (0/32 were free). Remove a file and try again."`, while keeping it within one narrow line) is
roughly a 5–10 line change in `view.rs`—and avoids clearing the banner on removal, which could mislead a user into
thinking the refused files were automatically attached.

#### What the user would still run into

If in-flight uploads are occupying some of the 32 slots, a compact one-line warning at narrow widths won't spell out
separately that in-progress uploads count toward the 32 slots (though the upload strip sits right above it). That is
avoidable with longer copy, which would wrap in 320 px panes, and small because hitting 32 simultaneous attachments is
uncommon.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

A message comes back with a long quote, and I can still see that I have to attach files again. When the agent's question
takes over the editor, I'm no longer told to press Up, which would move around the form instead. When the form goes
away, the hint returns. That is what I'd expect.

#### Decision

Nothing else needs to happen.

#### Why

I read the report, the code that builds the note and its reminder, and the test for the form.

- The reminder has its own line that isn't cut, and it stays below an open form.
- The Up hint is decided each time the note is drawn, so it can't go stale when a form opens, is put away or is
  answered.
- A message with only files never offers Up.
- When the agent has ended, the note still counts the files without suggesting something I can't do.

The reminder hasn't been tried with a real screen reader. It uses the same support as the neighboring messages, and its
label is tested, so I wouldn't ask for a manual check.

The spacing of forms in short panes became tighter, but only there. The comparison pictures were inspected and matched
again at landing.

#### What the user would still run into

None beyond the earlier questions and the two-viewer case that the maintainer asked to leave alone.

#### Doubts

I ran nothing, so this rests on reading the code and on the recorded test results.

Option: A Confidence: confident Limits: none

### Q7: A, final answer

#### As the user

The agent is waiting for my permission to run a command. A message of mine came back while I was typing something else,
and the note says "Up recalls it". I clear my draft, press Up and then Enter to send the message again. Instead, Up
moves the highlight in the permission request and Enter answers it. I may have just allowed a command I never meant to
allow. I'd be alarmed, because I did what Farhelm told me to do.

#### Decision

Plan a small follow-up with two parts:

- The note stops suggesting Up while a permission request would take that key, and suggests it again when Up works.
- When a single message couldn't be sent and is waiting under Up, the note says so, as it does in the other cases.

#### Why

I checked the first case in the code. With an empty editor, a waiting permission request takes Up before the message
history does, yet the note still offers Up. It takes an unusual sequence, but the result can be an unintended
permission, and the fix is one more condition. This plan fixed the same mistake for question forms, so fixing only that
case leaves the more dangerous one.

The second part is mild. The hint was left out on purpose, to show more of the quoted message. But telling me where my
message went is worth more than a few extra words of it.

I'd leave the slash menu alone. The conflict there lasts only while the menu is open, and Up visibly moves its
highlight. Changing the note then could also move the menu as it opens.

#### What the user would still run into

- Up can't recall the message until the request is answered or the editor has text. One key can't do both jobs.
- With the slash menu open, the note still mentions Up. That is avoidable, but few would notice, and nothing runs by
  surprise.

#### Doubts

Hiding the hint can change how many lines the note takes, which could shift the permission buttons slightly. The
follow-up should prevent that.

#### What changed

I moved from A to B. I had checked only that the hint was right around forms, and missed that a permission request takes
the same key. Member B's finding is correct, and its possible result is serious enough to outweigh its rarity.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I take back a queued message while an agent is waiting for permission. I’ve started another draft, so the returned
message gets a note saying Up recalls it. I clear my draft, read the note, and press Up followed by Enter. Those keys
can now select and submit a permission answer.

I would be particularly surprised if following a recovery hint answered a question about running a command.

#### Decision

Make the recall hint follow what Up actually does. When another control owns the arrows, say the message is in history
and offer the shortcut again when it works.

#### Why

The form fix handles one reason the shortcut can be unavailable. The same problem remains with the slash menu and a
ready permission request over an empty editor.

The note currently decides whether to suggest Up from whether the session is closed or a question form is open. The
keyboard handler checks the slash menu and permission answers before history. A returned message beside a draft survives
clearing that draft, so the permission case is reachable. Once the permission guard expires, Enter can confirm the
highlighted answer.

Use the same conditions for the hint and key handling. Also tell users where to find a single message known to have been
cut off during reconnection. Its current note omits the recall hint even when the text is available in history.

#### What the user would still run into

Up cannot simultaneously navigate a menu or permission choices and retrieve history. Keeping the current key priorities
is reasonable if the recovery advice accurately reflects them. The message should remain available throughout.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q7: B, final answer

#### As the user

I take back a queued message while the agent waits for permission. I had already started another draft, so the returned
message gets a note saying Up recalls it. I clear my draft, then follow that advice. Up can select a permission answer,
and Enter can submit it.

After a reconnect, I can also see “This prompt wasn't sent” without learning that I can recover it from history.

#### Decision

Schedule both corrections together. Advertise Up only when it can reach history, and give a single recoverable message
interrupted by a reconnect the same recall guidance as other returned messages.

#### Why

The misleading hint has consequences beyond inconvenience. Someone trying to recover their work could answer a
permission request instead.

The note checks whether the session is closed or a form occupies the editor. The keyboard handler also gives priority to
an open slash menu and, over an empty editor, a ready permission request. Use the same decision for the shortcut and its
advertised availability. Where another control owns Up, the note can still say the message is in history.

The single interrupted message is the converse problem. Its text is recoverable, but the note deliberately omits the
shortcut. Correcting both establishes one consistent rule for recovery advice.

#### What the user would still run into

The same arrow key cannot simultaneously navigate a permission request or menu and retrieve an earlier message. The
history remains available once the competing control releases the key.

#### Doubts

None.

#### What changed

A and C correctly found that the landed work meets its specific requirements for question forms. The additional verified
cases show why that scope leaves misleading advice elsewhere. I retain both follow-ups, with the permission case
carrying greater urgency.

Option: B Confidence: confident Limits: necessary

### Q7: C, first answer

#### As the user

When a message comes back beside a draft, the reminder to re-attach missing files now sits on its own unclipped line
below the main note, stays readable in narrow panes and to screen readers, stays visible below an open question form,
and disappears cleanly on closed sessions where factual file counts remain in the main note. While a question form
replaces the editor, the note no longer tells me to press Up, and the Up hint returns when I minimize or finish the
form. Beyond Q4–Q6, nothing in this change surprises me.

#### Decision

Nothing else needs to happen for this plan beyond Q4–Q6.

#### Why

Inspecting commit `02b3bf76e` confirms every acceptance criterion is met: `MISSING_FILES_ROW_ID` renders unclamped via
`HostSentence` (`view.rs:9535, 9606`), closed surfaces omit the row while preserving factual counts in both
`before_quote` and `came_back_text` (including file-only prompts), `dock_open()` hides Up hints cleanly and restores
them when the editor returns, `pad_strip()` keeps stacked settings at full size under open forms, and
`keep-typed-messages` already removed the old present-tense closed-agent note. The rare two-viewer post-Restart note
quirk was explicitly left alone by the maintainer, and no manual screen-reader pass is warranted since the reminder
reuses existing `HostSentence` accessibility covered by automated accessibility-tree tests.

#### What the user would still run into

None beyond the issues addressed in Q4–Q6 and the two-viewer quirk the maintainer already accepted.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q7: C, final answer

#### As the user

An agent is waiting for my permission to run a command. I had queued a message, started a new draft, and took the queued
message back with Escape—so Farhelm shows a note saying "Up recalls it." I clear my draft to recall it, follow Farhelm's
hint by pressing Up, and press Enter. Instead of recalling my message, Up moves the permission choice—potentially onto
Allow—and Enter answers the permission request. Separately, if a single message is cut off during a disconnect while I'm
writing another draft, Farhelm tells me it wasn't sent without mentioning that Up can recall it, unlike every other
returned-message note.

#### Decision

Plan a follow-up so the returned-message Up hint follows the same rules as the Up key itself—omitting the Up shortcut
whenever an open question form, an open slash menu, or a waiting permission request over an empty editor owns Up, and
restoring it once Up returns to history—and so a single cut-off message with text also tells the user that Up recalls
it.

#### Why

`returned-prompt-missing-file-row` fixed the Up hint only for `dock_open()` (`view.rs:9524`), missing the other two
controls `DirectAgentView::vertical` (`view.rs:4724–4780`) routes Up to ahead of prompt history: an open slash menu and
a waiting permission request over an empty editor. Because a `Place::History` note survives clearing the draft, the
permission-request case is easily reached and turns Farhelm's own advice into a trap that can submit an unintended
permission answer—violating `2026-12-24-messages-tell-the-truth.md` and "fix the pattern, not the instance." Sharing one
helper between `vertical()` and `recovery_note()` fixes all three controls together cheaply. At the same time,
`before_quote` (`view.rs:1165`) sets `hints_up = false` only for single `HandedBack::CutOff` due to a stale comment from
before `keep-typed-messages`; flipping that single flag makes all four returned-message reasons truthful and consistent.

#### What the user would still run into

While a form, slash menu, or permission request over an empty editor owns Up, the user still must finish or dismiss that
control before pressing Up to recall history. That is necessary because one key cannot control two widgets at once, and
the note will now state accurately what is in history without giving misleading shortcut advice.

#### Doubts

None.

#### What changed

Changed from Option A to Option B (`Limits: necessary`). Member B caught two real verified bugs in the exact code
`02b3bf76e` modified: hiding the Up hint only for `dock_open()` leaves a dangerous truthful-hint gap when a waiting
permission request (or open slash menu) owns Up, and single `HandedBack::CutOff` uniquely omits the Up hint due to a
leftover flag. Both are small, clear fixes worth scheduling.

Option: B Confidence: confident Limits: necessary
