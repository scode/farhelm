# Should Farhelm lock a chat's prompt box while Replace is running or waiting on its YOLO question?

- Outcome: confident
- Reserved: yes, typing into an old chat while Replace is running or waiting can silently discard newly written user
  prompt text
- Asked by: triage of trailing-replace-silently-strand-writing-added.md,
  trailing-earlier-draft-consent-covers-completely.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

When you replace a live built-in chat session, the old chat's prompt box currently stays open and editable in two
situations:

- The prompt box was empty when you confirmed Replace (or "Replace with…"). While Farhelm creates the new session—which
  can take several seconds on a slow host or sandbox—you type or paste a new message into the old prompt box. When
  Replace finishes, Farhelm deletes the old session and switches to the new empty session, silently discarding what you
  wrote.
- On a host that asks before starting a YOLO (act-without-asking) session, the session already had an unsent draft or a
  copy of a failed message, so you agreed to lose unsent writing. While the "Confirm YOLO launch" question sits waiting
  on that session's sidebar row, you click back into the prompt box, write or change a message, and then answer the YOLO
  question. Because you already confirmed losing some draft earlier, Farhelm treats the new writing as covered and
  discards it with no warning and no Copy button.

The choices offered to the council were:

- lock the old prompt box while Replace is running, and track edits during the waiting YOLO question so answering it
  cancels Replace with a note if the draft changed;
- lock the old prompt box only while Replace is running, and accept edits during the YOLO question in Farhelm's written
  rules;
- accept both in Farhelm's written rules;
- do nothing.

The council instead converged on a simpler option: lock the old prompt box across both running Replace and its waiting
YOLO question, with a Cancel button beside the box. After the council answered, the triage page added this
council-proposed option.

## As the user

I replace a chat to start fresh on a slow host or sandbox. The old prompt box is right in front of me and looks ready,
so I start typing or pasting my next message—and seconds later the screen switches to an empty session and my writing is
gone. Or Farhelm asks whether to allow YOLO mode, I write something in the old box while thinking it over, then answer
the question and lose it. I want the prompt box to tell me at once that this chat is being replaced, let me copy
anything already there, and give me one click to cancel if I decide to keep writing in the old chat.

## Decision

Make the old chat's prompt box read-only from the moment Replace is confirmed until it finishes, fails, or is
cancelled—including while its inline YOLO confirmation question is waiting. Block typing, pasting, dictation,
attachments, and sending while keeping existing text selectable and copyable, and keep the lock if the user switches to
another session and back. Show a short note beside the prompt box explaining why editing is paused, with a Cancel button
right in that note whenever the YOLO question is waiting so the user can resume editing immediately even if the question
sits on a scrolled-away sidebar row. Also keep checking for newly failed in-flight messages that arrive during the YOLO
wait before completing a YOLO answer.

What remains:

- You cannot draft the first message for the new session in the old prompt box until the replacement opens. Carrying
  typed text over or holding a separate draft for the replacement would avoid this, and was turned down because the
  replacement may never be created and carrying text over risks sending it to the wrong session. This limit is avoidable
  and small, since the note explains why and you can cancel or work in other sessions.
- If a Replace request times out on a very slow host and unlocks the box so a still-live session is not stuck read-only,
  a background Replace finishing later can still discard newly typed text. Leaving the box locked indefinitely until the
  outcome is known would avoid that, but risks wedging a usable chat; keeping a visible warning while the outcome is
  uncertain makes this avoidable limit small.

Letting the user keep editing during the YOLO question and aborting Replace afterward (the first original choice) was
turned down because it invites the user to write a full message only to call off Replace after they answer, forcing them
to copy their text out and start over, and requires tracking editor revisions on top of the lock. Accepting silent loss
in Farhelm's written rules was turned down because typing while waiting on a slow host is ordinary behavior and silently
wiping writing breaks trust.

## Why

Preventing conflicting edits upfront is cleaner for the user than letting them write into a session being discarded and
aborting Replace afterward, and one click on Cancel gives the prompt box back immediately. It also follows the
maintainer's preference for blocking conflicting actions during a short operation and protecting unfinished writing
without heavy persistence machinery (`2026-12-26-recover-unsent-writing.md`).

Implementation-wise, one read-only state covers plain Replace, "Replace with…", and affected bulk Replace targets
without adding draft-revision tracking. The chat view (`crates/gui/farhelm-gui/src/direct_agent/view.rs`) already
supports a read-only composer mode with selectable, copyable text (used for ended chats), and `session_list/replace.rs`
already tracks in-flight replacements across plain, launcher, and bulk flows. Because an earlier sent message can still
fail in the background without user typing, keeping a check for newly added recovery text in
`session_list/replace_yolo.rs` closes that path even when an earlier draft warning was already confirmed.

## Where the members differed

In Round 1, A and B independently proposed the same `other` option (locking the prompt box through both running Replace
and its waiting YOLO question, with a note and Cancel beside the box), while C chose Option A (locking only during
running Replace and tracking draft revisions during the YOLO question, concerned about locking the editor while a
sidebar YOLO question sits idle). In Round 2, C switched to A and B's `other` proposal after seeing that putting Cancel
directly in the locked-box note solves an off-screen sidebar question, while A and C adopted B's point about still
checking for newly failed in-flight messages during the YOLO wait. The best argument against locking during the YOLO
question is that a question can sit unanswered for a long time and the editor would feel stuck if Cancel were not
immediately visible beside it. Because all three members wrote `Option: other`, the council script reported "no
majority"; reading their final answers confirms all three agreed confidently on the exact same proposal with only small
limits, so the outcome is confident.

## Members' answers

### A, first answer

#### As the user

I replace a chat to start fresh. The host is slow, and the prompt box is right in front of me, so I start typing my
first message for the new session. Then the screen switches and my text is gone. That could easily happen to a fast
keyboard user, and I'd be annoyed. The same goes for writing something while Farhelm waits for my answer about YOLO.

#### Decision

From the moment Replace is confirmed until it finishes, fails or is cancelled, lock the old prompt box, including while
the YOLO question waits. A short note says why. While a question waits, the note offers Cancel. Existing text can still
be selected and copied.

#### Why

The maintainer wants unfinished writing protected before Replace, without heavy machinery. They also want conflicting
actions blocked during a short operation rather than their timing sorted out.

One lock covers both situations. Option A instead tracks edits during the YOLO question and cancels Replace afterwards,
which lets people write something and then makes them start over. With the lock there are no edits to track. Chats that
have ended already make their prompt box read-only, so there is something to build on.

The lock must cover pasting, dictation, attaching files and sending, as well as typing.

#### What the user would still run into

- They can't write the next message until the new session opens. This is avoidable by carrying text over, which risks
  sending it to the wrong session. It is small, because the box says so.
- A message sent just before Replace could fail during it, and its copy would be lost. This is avoidable with another
  check before deletion. It is small, because it needs a failed send at that moment.
- If Farhelm stops waiting for a very slow host, the box unlocks although the replacement may still finish. Keeping it
  locked until the outcome is known would avoid that. It is small if the note stays.

#### Doubts

The YOLO question can appear on a sidebar row that is scrolled away. Without Cancel in the note, the locked box would
feel broken. If that proves awkward, option A is a good fallback.

Option: other Confidence: confident Limits: small

### A, final answer

#### As the user

I replace a chat, and while the host works I start typing my next message into the box in front of me. It vanishes when
the new session opens. Or Farhelm asks about YOLO, I write something while thinking it over, answer, and lose it. I'd
want the box to tell me at once that this chat is being replaced, not after I've written a paragraph.

#### Decision

Lock the old prompt box from the moment Replace is confirmed until it finishes, fails or is cancelled, including while
the YOLO question waits. A short note says why. While the question waits, the note itself offers Cancel, which unlocks
the box immediately. Existing text can still be selected and copied.

#### Why

The two approaches differ in when the user finds out. With C's, they can write a whole message, answer the question, and
only then learn that Replace was called off. They must then copy the text out and start again, or lose it by confirming
again. With the lock they find out before typing a word, and one click gives the box back.

It is also one rule instead of two, and it follows the maintainer's preference for blocking conflicting actions during a
short operation. No edits need tracking.

The lock covers pasting, dictation, attachments and sending. It must also hold when the user switches to another session
and back.

#### What the user would still run into

- They can't write the next message until the new session opens. This is avoidable with a separate draft for the
  replacement, which may never exist. It is small, because the box says so.
- If an earlier message fails while the question waits, and they had already agreed to lose other text, its copy is lost
  too. This is avoidable by comparing what would be lost before going ahead, which is worth doing if it stays simple. It
  is small, because it needs a failed send at that moment.
- After a timeout, the replacement may still finish. The note should stay until the outcome is known. If the box is
  unlocked by then, new text could still be lost. It is small, because it needs a very slow host.

#### Doubts

The YOLO question can sit on a sidebar row that is out of view. The lock is only acceptable if Cancel is in the note
beside the box. Without that I'd choose C's approach.

#### What changed

My choice is the same. C's best argument is that a question can sit unanswered for a long time, and the box shouldn't be
locked throughout. Cancel beside the box answers that. C is right that agreeing to lose an old failed message shouldn't
cover new writing. The lock prevents that for anything typed, and I added the check for messages that fail later.

Option: other Confidence: confident Limits: small

### B, first answer

#### As the user

I start replacing a chat, then paste the instructions I want to give the new agent. The old prompt box is still there
and accepts them. When the new chat opens empty, I've lost what I just wrote.

I might also reconsider while reading the YOLO question. If I can keep writing in the old chat, I expect that writing to
remain mine when I answer.

#### Decision

Make the old prompt read-only from the moment I commit to Replace, including while its YOLO question is waiting. Keep
the text copyable, explain why editing is paused, and let me cancel the question to resume editing immediately.

#### Why

There's no useful reason to let me compose a message in a chat I've asked Farhelm to remove while it is carrying out
that request. During the permission question, Cancel already provides a natural way back.

The same restriction throughout avoids tracking every edit and discovering only after I answer that I must start over.
It also avoids saving additional copies of potentially sensitive writing.

Apply it to plain Replace, Replace with and each affected batch target. Switching sessions and returning must preserve
the restriction. Keep checking for newly arrived recovery text before proceeding, since a previously sent message can
fail without any editing.

#### What the user would still run into

I can't prepare the next prompt in the old editor. Supporting that would require a separate draft for the replacement,
which may never be created. I wouldn't add one.

A timeout can leave Replace running. Keep the warning while the outcome remains outstanding, and restore editing when
replacement fails and the old chat remains available.

#### Doubts

None about preventing editing during both stages. The timeout deserves particular care so a missing reply doesn't leave
a usable chat permanently locked.

Option: other Confidence: confident Limits: small

### B, final answer

#### As the user

I start replacing a chat and begin typing instructions for the new agent while I wait. If the old prompt box looks
ready, I'll assume my writing is safe.

If Farhelm is waiting for my permission to launch in YOLO mode, I might instead decide to keep working in the old chat.
I want an obvious way to do that, even if the question is somewhere offscreen.

#### Decision

Make the old prompt read-only throughout Replace, including while its YOLO question waits. Keep existing writing
copyable, explain the restriction beside the editor and offer Cancel there whenever cancellation is still possible.

#### Why

Allowing edits during the question means Farhelm lets me compose a message and only later tells me that I've invalidated
the replacement. Cancel lets me make that choice immediately.

Block typing, pasting, dictation, attachments and sending consistently. Other sessions remain usable.

Still check for newly recoverable messages before acting on any YOLO answer, even when an earlier warning covered
different writing. Those copies can arrive independently of editing.

A timeout isn't proof of failure. Keep the protection while the replacement is known to be outstanding. If Farhelm loses
track of the outcome, explain the remaining risk before allowing editing again.

#### What the user would still run into

I have to wait for the new chat before drafting its first message. Removing that restriction would require somewhere
separate to keep writing for a replacement that might never exist. That's little benefit given that I can cancel while
deciding or work elsewhere.

#### Doubts

None about locking during the question.

#### What changed

C correctly identified that failed-message recovery still needs checking independently. A's suggestion to put Cancel
beside the editor resolves my main concern about a question hidden in the sidebar. I'd retain that approach and
distinguish a timeout from a confirmed failure.

Option: other Confidence: confident Limits: small

### C, first answer

#### As the user

I click **Replace** on a chat session on a slow remote host or sandbox. While Farhelm creates the replacement over the
next few seconds, the old prompt box still looks ready, so I type or paste my next prompt into it—only for Replace to
finish and silently wipe what I wrote. Or, after agreeing to discard an old failed-message copy or brief draft, an
inline **Confirm YOLO launch** question appears; while it sits open, I type a new prompt into the box, then answer the
YOLO question, and my new writing disappears without warning. I expect Farhelm to stop me typing into a session being
replaced and never silently discard writing I added while a YOLO question waited.

#### Decision

Make the old chat prompt box read-only with a short "Replacing this session…" note while Replace is running (re-enabling
it if Replace fails), and abort Replace with a note if unsent writing is added or edited (and remains) while an inline
YOLO confirmation question sits open.

#### Why

Typing a next prompt while waiting for a slow replacement is ordinary behavior, not an edge race, and silently
discarding user writing breaks trust. Locking the prompt box during a running Replace follows the short-UI-operation
principle and reuses `set_read_only` and `replace::in_flight`, which already cover plain, launcher, and bulk
replacements.

For the YOLO question, `had_draft: bool` in `replace_yolo.rs` is already incomplete: a failed-message copy makes
`had_draft` true even when the prompt box is empty, letting brand-new writing vanish. Tracking a draft revision (while
allowing clearing a draft to empty) closes that hole cheaply (~50–90 lines beyond item 1) without locking the editor
while the YOLO question sits idle.

#### What the user would still run into

- If you edit a draft while the YOLO question is open and still want Replace to discard it, you must retry Replace once.
  This is necessary because Farhelm cannot know whether newly written text is meant to be thrown away.
- Editing an already-warned draft in a queued bulk Replace before its turn starts, or typing during a slow single
  Delete, can still discard the new edit. Reusing the same revision check or read-only lock there would avoid it; few
  users would hit either.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

I click **Replace** on a chat session on a slow host or sandbox. While Farhelm creates the replacement, the old prompt
box still looks ready, so I start typing or pasting my next prompt—and seconds later Replace finishes and silently wipes
it. Similarly, if an inline **Confirm YOLO launch** question appears (perhaps on a scrolled-away sidebar row), leaving
the old prompt box open invites me to compose or send a message in a session I am halfway through discarding. I want
Farhelm to pause editing in the old prompt box immediately, show why, let me copy existing text, and give me a one-click
Cancel if I change my mind.

#### Decision

Make the old chat's prompt box read-only from the moment Replace is confirmed until it finishes, fails, or is
cancelled—including while its inline YOLO confirmation question is waiting. Block typing, pasting, dictation,
attachments, and sending while keeping existing text selectable and copyable; show a short note explaining why editing
is paused, with a **Cancel** action whenever a YOLO question is waiting so you can resume editing right away. Also keep
checking for newly failed in-flight messages before completing a YOLO answer.

#### Why

Blocking conflicting edits during a short operation is simpler and cleaner for the user than letting them write into a
dying session and aborting Replace afterward (Option A). One read-only state covers plain Replace, Replace with, and
affected bulk Replace targets across session switches, reusing `DirectAgentView`'s existing read-only composer mode
rather than adding editor draft-revision tracking. Including Cancel in the note prevents feeling stuck when a YOLO
question sits on a scrolled-away sidebar row. Because an earlier sent message can still fail in the background without
user typing, keeping the YOLO check for newly added recovery text closes that path too.

#### What the user would still run into

- You cannot draft your next prompt in the old box until the new session opens. Carrying text over automatically risks
  sending to the wrong session, so waiting is small and clear from the note.
- If a Replace request times out on a very slow host and unlocks the box so a still-live session is not wedged, a
  background Replace can still finish later and discard new typing (keep the timeout warning visible; avoidable only by
  leaving the editor locked indefinitely, small).

#### Doubts

None.

#### What changed

Switched from Option A to `other` (staying `confident`, `Limits: small`). Members A and B convinced me that locking the
prompt box through both running Replace and its waiting YOLO question is much better UX than letting users type only to
abort Replace afterward, and putting Cancel directly in the locked-box note removes my Round 1 concern about feeling
stuck when a YOLO question sits in the sidebar. I also incorporated Member B's point about still checking for newly
arrived failed-message recovery text.

Option: other Confidence: confident Limits: small

## Maintainer review

The maintainer agreed on 2026-12-28: "This is the simple option that avoids a bunch of complexity in one fell swoop."
After the council answered, the triage page added this council-proposed option—making the old prompt box read-only
through both Replace and its waiting YOLO question with a Cancel button beside the box—and in triage the maintainer
chose "Make the old prompt box read-only through both Replace and its waiting YOLO question". The council's further
suggestions—re-checking for newly failed in-flight messages arriving during a waiting YOLO question even when an earlier
draft warning was confirmed, and keeping a timeout warning visible if a timed-out Replace may still finish in the
background—were not explicitly named in that triage choice.
