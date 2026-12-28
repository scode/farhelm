# Should Farhelm fix four cases where the user loses dictated speech because of what the screen says?

- Outcome: tentative
- Reserved: yes, the user can lose dictated speech
- Asked by: triage of four findings about voice dictation
- Commit: 18aa078e2f2dc8613d75801b7d21501c6e4a89ee
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm keeps dictated speech on the user's computer until an agent has it. In four cases the screen says something
reassuring that isn't true:

1. Two recordings are waiting, and the disk is full, so the second exists only in memory. The bar that shows waiting
   recordings above the prompt says "Saved on this computer", which is true only of the first.
2. The user hides a notice that says a recording is saved. Then saving fails, and nothing tells them.
3. The user dictates right after opening Farhelm. Old recordings are still loading, and the new one isn't saved until
   they have. The bar already says that it is.
4. The user dictates in a chat, and the hint below the prompt says that Escape closes a menu or cancels the turn. Escape
   throws the dictation away.

The choices were to fix all four, to leave out the third, to only correct the message in the third, or to fix none.

## As the user

I dictate two prompts, see "Saved on this computer" and quit. The second one is gone. I checked before I quit, and I
can't retype what I said.

## Decision

Fix all four. Two of the council's three members wanted this. The bar says when any waiting recording isn't saved, a
failed save brings a hidden notice back, and new recordings are saved while old ones load. The misleading hint
disappears during dictation. Escape still throws the dictation away, as the recording's own controls say.

What the user could still run into: with a full disk, a recording still can't be saved, but Farhelm now says so. A crash
can lose the last moment of speech. Both are necessary. Quitting right after speaking on a slow disk can lose a little
too, which is avoidable but small. Only correcting the message in the third case was turned down, because the recording
could still be lost.

## Why

Speech is hard to recreate, and the maintainer ruled on 2026-12-24 that only Escape, Cancel or Discard throws it away.
Cases 1, 2 and 4 are small. Case 3 costs about as much as the others together: old recordings have to be loaded
separately from saving, without changing the order of saves or offering a new recording twice.

## Where the members differed

All three agreed on cases 1, 2 and 4 from the start, and nobody changed their choice. A would leave out case 3: the user
would have to speak and quit before a few old recordings have loaded, which should take well under a second. B and C
answered that the number of waiting recordings has no limit, and that the whole new recording is lost, not just its end.
Nobody measured the loading time. A would fix case 3 if it took seconds with a few recordings.

## Members' answers

### A, first answer

#### As the user

I dictate for minutes and believe the bar. "Saved on this computer" means I can quit. If my disk is full and the second
recording exists only in memory, I'd quit and lose something I can't retype. I'd be angry. The same goes for a failure
after I hid a notice that said "saved".

If a hint says Esc closes a menu and it throws away my dictation instead, I've been misled. I can't picture case 3
hurting me. I'd have to launch, dictate and quit before a few old recordings had loaded.

#### Decision

Fix 1, 2 and 4.

- The bar says when any recording waiting in that session isn't saved, even if the one it shows is.
- A failed save brings a hidden notice back.
- The prompt hint disappears while I dictate, since the recording's own controls explain the keys.

Leave case 3.

#### Why

The first two can cost speech because of a false sentence, and the fixes are small. I confirmed that the bar reads only
the oldest recording's state, and that a failed save leaves a hidden notice hidden. Hiding the hint is simpler than
rewording it.

A ten-minute recording is about 19 MB, and loading starts when the app does. Seconds of exposure would take dozens of
long undelivered recordings or a very slow disk. C adds a state to the bar that almost nobody would ever see.

#### What the user would still run into

Quitting or crashing just after launch, before old recordings load, can lose a new one. This is avoidable by saving new
recordings while old ones load, which is most of A's cost. A typical user wouldn't meet it, because loading should take
milliseconds.

#### Doubts

Loading time is estimated from file sizes, not measured.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

I dictate for minutes and believe the bar. "Saved on this computer" means I can quit. If the second of two recordings
exists only in memory, quitting loses speech I can't retype. The same goes for a save that fails after I hid a notice
saying "saved". And if a hint says Esc closes a menu, I don't expect it to throw away my dictation.

Case 3 still doesn't reach me. To lose speech worth keeping, I'd have to open Farhelm, talk for a while, and quit while
old recordings were still loading. Loading would have to take longer than my talking.

#### Decision

Fix 1, 2 and 4.

- The bar says when another recording waiting in that session isn't saved.
- A failed save brings a hidden notice back.
- The prompt hint disappears while I dictate.

Leave case 3.

#### Why

The first two can cost speech because of a false sentence, and all three fixes are small.

In case 3, loading starts with the app and reads about 19 MB per full ten-minute recording. A handful should finish in
well under a second, about when the microphone opens. The user must then also quit or crash inside that window.

#### What the user would still run into

Quitting or crashing before old recordings have loaded can lose a new one. This is avoidable by loading and saving
separately. A typical user wouldn't meet it, because it takes dozens of long undelivered recordings or a very slow disk.

#### Doubts

Loading time isn't measured. If it took several seconds with a few recordings, I'd fix case 3 too.

#### What changed

Nothing. The others' best argument is that saving today's speech shouldn't wait for yesterday's. That's true, and the
fix looks manageable: load separately, and ignore anything recorded in this run. But they describe the harm without
showing how a user would get there. The delay has to outlast the speech and also meet a quit or crash.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

I dictate a second prompt while an earlier one is waiting. I see “1 of 2 recordings” and “Saved on this computer”, so I
quit. Losing the second recording would be particularly upsetting because I checked before quitting.

If I hide a notice saying my recording is safe, I expect Farhelm to tell me if that changes. And if I press Escape to
close a menu, I certainly don't expect to lose five minutes of speech.

#### Decision

Fix all four. Start saving immediately, make clear which recordings are at risk, and bring back a hidden notice when
saving fails. While dictating, show what Escape really does.

#### Why

The startup problem deserves the extra work. Farhelm already has somewhere to save speech and can do so independently of
reading earlier recordings. Making recovery of yesterday's work delay protection of today's is an unnecessary
dependency.

Keep the existing ordering of recordings and prevent the startup reader from offering a new recording twice. Don't call
a queued write a successful save.

A warning about a later recording should identify it separately, so the user knows which recording the visible Send and
Discard buttons affect. Hiding an earlier reassurance shouldn't hide a subsequent failure.

#### What the user would still run into

A disk that refuses writes cannot preserve speech across a crash. A crash can also lose the last moment before the audio
reaches disk. Ordinary Quit could still lose a little queued audio. Waiting briefly for outstanding saves would reduce
that exposure, although an indefinitely stalled disk cannot be accommodated.

#### Doubts

None. The extra work protects an existing promise without adding another recovery system.

Option: A Confidence: confident Limits: small

### B, final answer

#### As the user

I dictate two prompts, see “1 of 2 recordings” and “Saved on this computer”, and quit. I'd be upset to discover that
only the first was saved. Likewise, hiding a reassurance shouldn't mean I never hear that saving failed.

I might also open Farhelm specifically to dictate something before I forget it. I wouldn't know that earlier recordings
were still loading or that this made my new recording particularly vulnerable.

#### Decision

Fix all four. Warn when any recording for the session is unsaved, bring back a hidden notice when saving fails, save new
recordings immediately, and suppress conflicting Escape hints during dictation.

#### Why

The startup problem is unlikely on a healthy disk with a few recordings. But Farhelm keeps recordings indefinitely, and
reading all their audio makes the exposure grow with accumulated recordings.

Keep one ordered writer. Let recovery read independently, excluding recordings created during this run, including ones
already discarded or delivered. That preserves the reasons for the existing ordering without holding up new writes.

#### What the user would still run into

A failed disk cannot preserve new speech. A crash can lose the last moment of recording. Ordinary Quit can still lose
recently queued audio on a slow disk. Waiting briefly for outstanding writes would reduce that exposure.

Escape still cancels dictation while the slash menu is visible. Consistent cancellation across sessions is worth
keeping, provided the hint is accurate.

#### Doubts

Loading times remain unmeasured.

#### What changed

A's size estimate makes the startup case less compelling in isolation. C's proposal preserves ordered writes without
making protection depend on how much speech the user has accumulated. That modest additional complexity still seems
worthwhile.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I dictate two prompts as my disk fills up. The warning vanishes when I stop talking, and the bar says "1 of 2
recordings" and "Saved on this computer", so I quit and lose the second one. Or I switch sessions, hide a notice saying
my recording is saved, and never hear that saving failed moments later. Or I open Farhelm, dictate right away, see
"Saved on this computer", quit, and lose it while old recordings were still loading. Or I'm dictating in a chat, see
"Esc closes" under the prompt, press Escape to close the slash menu, and discard my speech by mistake. In every case,
trusting what Farhelm told me costs me speech I can't easily recreate.

#### Decision

Fix all four. Always warn on the bar if any waiting or uploading recording for that session isn't saved, bring back a
hidden notice if saving fails, save new recordings in parallel while old ones load at startup, and stop promising other
Escape actions in the prompt hint during dictation.

#### Why

Spoken thoughts are the hardest user work to recreate, and false reassurance turns ordinary actions—quitting or pressing
Escape—into traps. This aligns with the maintainer's rulings that only Escape, Cancel, or Discard discards speech and
that misleading messages should all be fixed.

Cases 1, 2, and 4 are small local fixes (~100–150 lines). For case 3, running startup loading separately from the
writer—skipping IDs created in this run—adds ~100–150 lines and removes the cause without adding a "Saving…" bar state
(Option C) that still loses speech on quit.

#### What the user would still run into

- A crash or power loss can lose the last second of speech (necessary: audio buffers asynchronously).
- Quitting right after speaking on a slow disk can also lose speech before the background write finishes or reports
  failure. Avoiding that requires blocking Quit or adding a "Saving…" state, neither worth the friction once startup
  loading stops stalling writes (avoidable, small).
- While dictating with the slash menu open, Escape still discards the recording first; dropping the false hint prevents
  accidental loss (avoidable, small).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

I dictate two prompts as my disk fills up. The warning vanishes when I stop talking, and the bar says "1 of 2
recordings" and "Saved on this computer", so I quit and lose the second one. Or I switch sessions, hide a notice saying
my recording is saved, and never hear that saving failed moments later. Or I open Farhelm, dictate right away, see
"Saved on this computer", quit, and lose the whole recording because old recordings were still loading. Or I'm dictating
in a chat, see "Esc closes" under the prompt, press Escape to close the slash menu, and discard my speech by mistake.
Believing Farhelm's words shouldn't cost me speech I can't retype.

#### Decision

Fix all four. Always warn on the bar if any waiting or uploading recording for that session isn't saved—making clear
when a later one is at risk—bring back a hidden notice if saving fails, save new recordings while old ones load at
startup, and hide the prompt key hint while dictating.

#### Why

Speech is the hardest work to recreate, and false reassurance turns quitting or Escape into traps. Cases 1, 2, and 4 are
small fixes; hiding the prompt hint during dictation is simpler than rewording it and matches waiting forms.

For case 3, Farhelm places no cap on undelivered recordings and loading reads all audio eagerly (~19 MB per ten-minute
recording). Running startup loading in its own task while skipping IDs created in this run preserves write ordering and
prevents double-offering, removing an artificial dependency without adding a "Saving…" bar state (Option C).

#### What the user would still run into

- A crash or power loss can lose the last second of speech (necessary: audio buffers asynchronously).
- Quitting right after speaking on a slow disk can lose buffered audio before the background write finishes or fails.
  Avoiding that requires blocking Quit or adding a "Saving…" state, neither worth it once startup loading no longer
  stalls writes (avoidable, small).

#### Doubts

None.

#### What changed

Held Option A, adopting A's simpler choice to hide the prompt hint during dictation and B's point about distinguishing a
later unsaved recording on the bar. A's argument that loading is usually milliseconds didn't persuade me: undelivered
recordings have no limit, loading reads every byte, and quitting while loading loses the entire new recording—not just
the last second—for a bottleneck that is clean to remove.

Option: A Confidence: confident Limits: small
