# Follow-ups after keeping dictated speech across interruptions

- Outcome: tentative
- Reserved: yes, Q6 recommends reversing a Cancel/Escape behavior that the maintainer explicitly approved in the plan
- Asked by: landed-plan review of keep-dictated-speech
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes made Farhelm keep dictated speech indefinitely—on disk as well as in memory—across switching sessions,
microphone failures, failed sends, and closing the app, rather than discarding recordings or expiring them after ten
minutes, and rewrote Mac microphone capture to stream audio continuously and flush leftover speech on errors. Six
follow-up questions came out of reviewing what landed:

1. **Choosing a microphone in Settings or the session bar auto-continuing an old kept recording:** When a dictation
   stops because of a microphone problem, Farhelm keeps that recording indefinitely on the session. The kept recording
   bar's own **Mic** button says it will choose a microphone and continue recording, whereas the microphone menus in
   **Settings** and the **session bar** say nothing about recording—yet if the open session still holds an older
   recording that stopped on a microphone problem (even days later), picking a microphone in Settings or the session bar
   immediately turns the live microphone on and appends new audio to that old recording. Should Farhelm leave this as it
   is, make only the kept recording bar's own **Mic** (or **Continue**) button start recording again on an idle kept
   recording, or keep auto-continuing from Settings and the session bar with a warning or an age limit?
2. **Double-clicking Discard deleting two kept recordings at once:** When a session holds two or more kept recordings,
   the kept recording bar shows the oldest one with **Discard** (as well as **Send** and **Continue**) in a fixed spot
   and deletes immediately on click; window notices shown for kept recordings whose sessions were deleted stack the same
   way. If you double-click **Discard** quickly, the first click deletes the first recording, the second recording
   shifts immediately into the exact same spot, and the second click permanently deletes the second recording too.
   Should Farhelm leave Discard as it is, ignore the second click of a double-click on buttons where another recording
   slides under the pointer (keeping a single deliberate Discard immediate), or guard against accidental Discard at the
   root cause with a confirmation or Undo?
3. **Verifying rewritten Mac microphone capture live on a real Mac before the next release:** Dictation is Mac-only, and
   this work rewrote how Farhelm captures Mac microphone audio to stream short chunks continuously and flush remaining
   speech on errors. A hosted Mac build verified that the desktop app compiles and passes automated tests, but live
   microphone capture on real hardware—dictating, switching away, returning, sending, and handling a microphone
   disconnect—has never been run. Should Farhelm leave live verification for ordinary use after release, require a
   manual live dictation pass on a real Mac before the next release and fix anything found, or do the manual check and
   also build an automated virtual-audio test setup for future changes?
4. **Warning after a full disk while dictating and a restart:** If your disk fills up while dictating and Farhelm later
   restarts before you send or discard the recording, Farhelm recovers whatever audio was saved before the disk filled
   up and shows it with the same message as any recording cut off by closing ("Farhelm closed while you were
   recording"), with only its shorter duration hinting that the ending is missing. (In addition, Farhelm currently shows
   its "not saved" warning only on the kept bar or window notice after recording stops, not while you are still actively
   talking.) Should Farhelm leave this as it is, or warn you when a recovered recording may be missing its ending (and,
   as members discussed, warn while you are still recording when saving fails)?
5. **Preventing a just-discarded or just-sent recording from reappearing after an immediate Quit:** When you discard a
   kept recording or finish sending one, deleting its saved files happens in the background so the app stays responsive
   and Quit stays instant. If you quit Farhelm in the brief window before that background deletion finishes, the files
   remain on disk and the next start offers that recording again as unsent. Should Farhelm leave this as it is, or make
   deliberate discard and completed delivery survive an immediate ordinary Quit without delaying Quit noticeably or
   waiting on unfinished uploads?
6. **Anything else needed now that these dictation-keeping changes have landed:** Considering everything that changed in
   this work beyond Q1–Q5, does anything else need a fix or follow-up?

## As the user

1. My headset died yesterday while I was dictating, so Farhelm safely kept the unfinished recording on that session.
   Today I open **Settings**—sitting right over the session—or open the microphone menu in the **session bar** to pick a
   new microphone for later. Neither menu says anything about recording. The moment I pick the microphone, my Mac's live
   microphone turns on behind Settings and starts recording room noise onto yesterday's prompt. If I do not notice, the
   recording sends itself to the agent when it hits the ten-minute limit; if I notice and press **Escape** to stop it,
   yesterday's speech is deleted. (By contrast, switching microphones while I am already speaking should still work
   right away.)
2. I have two kept recordings waiting in a session—say a short false start followed by five minutes of dictated
   instructions. I double-click **Discard** on the first out of habit. The first recording vanishes, the second snaps
   into the exact same spot, and my second click permanently erases five minutes of speech I never looked at.
   Double-clicking **Send** does the same thing, sending the second recording to my agent unasked. In stacked window
   notices for deleted sessions, **Discard** and **Send** shift the same way, and **Discard** sits right beside
   **Dismiss** in the same style even though one permanently deletes speech and the other only hides the notice.
3. I dictate a five-minute prompt on my Mac, switch sessions to check something, come back, and press **Send**—or unplug
   my headset mid-sentence and continue on another microphone. If the rewritten Mac recording path drops, repeats,
   garbles, or hangs audio on real hardware, the agent gets nonsense or my speech is lost on day one. I expect a
   rewritten Mac microphone capture path to have been tried live on a real Mac before it ships.
4. I dictate a long prompt ending with an important qualifier like "don't deploy anything yet." Halfway through, my
   Mac's disk fills up—and nothing warns me while I am still talking. Farhelm then quits or crashes and restarts. When
   it reopens, it offers the earlier portion of my prompt as "Farhelm closed while you were recording," with only its
   shorter length hinting that my final instruction is missing. I could send a truncated prompt without realizing the
   ending was cut off.
5. I finish dictating a prompt, press **Send**, see it arrive in my session, and immediately press **Cmd+Q** to close
   Farhelm while my agent keeps working—or I press **Discard** on a recording with private speech and quit right away.
   Next time I open Farhelm, the recording I already sent or discarded reappears as unsent. Seeing a sent recording pop
   back up makes me doubt whether my agent received it and risks sending the same prompt twice; seeing a discarded
   recording return makes me wonder whether **Discard** really deleted my private speech.
6. My headset died after five minutes of dictating, so Farhelm safely kept the recording. I click **Continue**—either by
   mistake or to add one last thought—realize the wrong microphone opened or stumble over my words, and press **Cancel**
   or **Escape** expecting to drop only what I was adding. Instead, Farhelm permanently deletes all five minutes of
   already-kept speech, even if I never said a new word, and gives me no button on the recording bar to return to the
   kept recording without either sending or deleting it. Separately, one member points out three other user problems:
   when you send a recording, Farhelm uploads the audio file to the remote host and then hands a prompt referencing that
   file to the session's terminal, so a remote disconnect right between those two steps can drop the prompt while
   Farhelm stops offering the recording; having several kept recordings over days leaves no way to pick a later one or
   listen back to tell them apart without resolving the oldest first; and the published user guide still tells people to
   switch away or quit to discard private speech.

## Decision

1. **Choosing a microphone in Settings or the session bar auto-continuing an old kept recording — confident:** Change
   microphone selection so **Settings** and the **session bar** only change your preferred microphone (and switch an
   already-live recording). Only the kept recording bar's own **Mic** button (which says it will choose a microphone and
   continue recording) or **Continue** starts recording again on an idle kept recording. Adding warnings or an age
   cutoff to Settings and the session bar was turned down because picking a microphone preference is not a request to
   record, a warning clutters unrelated menus, and an arbitrary time threshold makes the same click behave
   unpredictably.
   - _Limits:_ If a microphone fails and you switch microphones through Settings or the session bar instead of the kept
     bar's **Mic** button, you must also click **Continue** on the kept bar to start recording again (avoidable by
     adding an explicit continuation option in Settings or keeping auto-resume; small because **Continue** and **Mic**
     are already right there on the kept bar).
2. **Double-clicking Discard deleting two kept recordings at once — tentative:** Unanimous recommendation (all three
   members confident, marked tentative because one member flagged an avoidable limit that matters): ignore the second
   click of a double-click on **Discard**, **Send**, and **Continue** in the kept recording bar and on **Discard** and
   **Send** in kept-recording window notices, while keeping a single deliberate **Discard** immediate. One member also
   recommends renaming **Dismiss** on window notices (for example to **Hide notice**) and visually separating it from
   **Discard** so the harmless action is not confused with permanent deletion. Adding a confirmation on every discard
   was turned down because the maintainer explicitly approved immediate Discard (like Cancel) so clearing false starts
   stays fast; adding Undo was turned down because it would keep private speech after the user explicitly asked to
   delete it.
   - _Limits:_ A single mistaken click on **Discard**—especially next to **Dismiss** in a window notice—still
     permanently deletes that kept recording (avoidable with a confirmation or Undo, and reduced cheaply by renaming and
     separating **Dismiss**; two members treat single-click deletion as small because immediate Discard is the approved
     design, while one member flags losing speech from a single misclick as an avoidable limit that matters). Clearing
     several kept recordings at double-click speed requires slowing down into separate clicks, and two slower deliberate
     clicks still act on consecutive recordings (necessary because separated clicks look like deliberate input; small).
3. **Verifying rewritten Mac microphone capture live on a real Mac before the next release — confident:** Require a
   manual live dictation check on a real Mac before the next release—dictating and listening to the delivered audio end
   to end, switching away and returning before sending, quitting and reopening with a kept recording, and disconnecting
   a microphone mid-sentence before continuing on another—and fix anything found. Building an automated virtual-audio
   test setup was turned down because virtual microphone drivers and macOS permission prompts are brittle to maintain
   and still cannot test real device disconnects.
   - _Limits:_ Testing on one Mac cannot verify every microphone and macOS combination (necessary for any hardware
     sample). Future edits to Mac microphone capture still need a manual check on a real Mac rather than automated
     live-audio tests (avoidable only at high maintenance cost for partial virtual-audio coverage; small given how
     seldom the capture layer changes).
4. **Warning after a full disk while dictating and a restart — tentative:** Unanimous recommendation on the recovery
   message (all three members confident): when Farhelm recovers a recording that was cut off by closing without a clean
   stop, reword the bar and notice so they warn plainly that the ending may be missing (for example, "Farhelm closed
   while you were recording, so the end may be missing" or "Farhelm recovered this recording. The end may be missing."),
   without trying to write a new marker to a full disk. Split recommendation (two of three members) on two companion
   fixes: also warn while you are still actively recording if saving to disk fails, and remember that earlier speech
   failed to save even if disk space frees up before you stop normally, so an ordinary stop message (such as switching
   sessions) does not hide the warning that part of the recording is missing; the third member recommends only the
   recovery-message rewording and leaving out the live warning and extra tracking for a rare full-disk failure. Relying
   on writing a new error marker to disk was turned down by all three members because a full disk is the exact situation
   where a new write fails.
   - _Limits:_ The warning that the ending may be missing can appear even when every word happened to be saved before
     closing, and audio never saved before closing cannot be recovered (necessary because without a recorded clean stop
     or saved audio Farhelm cannot tell what survived). If only the recovery-message rewording is applied without the
     two-member additions, someone who quits mid-sentence on a full disk sees no warning while talking, and freeing disk
     space before stopping replaces the missing-audio warning with an ordinary stop message (both avoidable via the
     two-member additions; one member treats both as small because they require rare full-disk combinations, while two
     members recommend fixing them because the live warning is the only notice while talking and remembering the save
     failure is small).
5. **Preventing a just-discarded or just-sent recording from reappearing after an immediate Quit — tentative:**
   Recommendation (two of three members): make deliberate discard and completed delivery survive an immediate ordinary
   Quit by finishing pending local deletions during an ordinary Quit—removing the audio before anything else and making
   sure earlier in-flight saves cannot write the deleted recording back—without waiting on unfinished network uploads or
   noticeably delaying Quit. Deleting only the recording's listing entry immediately without deleting the audio file
   itself was turned down because it could leave private audio sitting on disk where Farhelm can no longer see or remove
   it; waiting on unfinished uploads during Quit was turned down so Quit stays prompt and interrupted uploads remain
   safely recoverable. One member recommends leaving this as is, judging the window too brief and re-discarding a
   visible recording too minor for extra Quit coordination.
   - _Limits:_ An abrupt crash or power loss in the brief instant between discarding or delivering a recording and the
     background deletion finishing—or a disk error that refuses deletion—can still leave the recording on disk to
     reappear at next start (avoiding the abrupt-crash window would mean blocking the interface on synchronous disk
     deletion during normal use, and power loss or refused deletions are necessary; small because an abrupt crash in
     that tiny window is rare and loses no speech). Quitting while an upload is still running still brings the recording
     back on next start (necessary and intended, so unfinished uploads stay recoverable). Under the one-member
     alternative of leaving this as is, an ordinary Quit right after Discard or delivery can also bring the recording
     back once (avoidable by settling pending local deletions on Quit; small according to the dissenting member, worth
     fixing according to the majority because it breaks Discard's deletion promise and invites sending a prompt twice).
6. **Anything else needed now that these dictation-keeping changes have landed — tentative:** Split recommendation (two
   of three members, both unsure, and requiring the maintainer's decision because it reverses a Cancel/Escape rule the
   maintainer previously approved): change **Cancel** and **Escape** while continuing a kept recording so they drop only
   the audio added since **Continue** and return to the kept recording, while **Discard** on the kept bar still deletes
   the entire recording. One member disagrees with reversing that approved rule—preferring to keep **Cancel** and
   **Escape** discarding the whole recording while making that clearer—and instead recommends three separate follow-ups:
   (1) keeping a recording recoverable when a remote connection drops between uploading the audio file and handing the
   prompt to the terminal, (2) letting you choose and play back individual kept recordings instead of showing only the
   oldest, and (3) updating the published user guide before release. The two-member majority turned down separate
   follow-ups for those three items here: the user guide updates are already noted to be made before release as part of
   Farhelm's regular documentation updates; selection and playback are separate new features that were not part of this
   work; and confirming terminal delivery across disconnects requires a much wider change across how Farhelm talks to
   the terminal for a narrow timing race where the uploaded audio file still sits on the remote host. (Double-clicks on
   **Send** and in window notices are covered by item 2.)
   - _Limits:_ Under the two-member recommendation, throwing away the whole recording while continuing takes **Cancel**
     (or **Escape**) followed by **Discard** (avoidable, one extra click on the safe side; small), while **Escape**
     during a first, uninterrupted recording still deletes all of it as agreed. If the maintainer keeps today's approved
     rule, pressing **Escape** by reflex after clicking **Continue** still permanently deletes already-kept speech
     (avoidable via the two-member recommendation; significant according to the majority). Without the third member's
     separate follow-ups: a remote disconnect right between uploading the audio file and handing the prompt to the
     terminal can still drop the prompt while Farhelm stops offering the kept recording, leaving only the uploaded audio
     file on the host (avoidable with confirmed terminal delivery, though a lost confirmation still leaves delivery
     uncertain; small according to the majority because the race is narrow); with multiple kept recordings you still act
     on the oldest first without playback (avoidable as separate feature work); and the published user guide lags the
     new behavior until the regular pre-release documentation update runs (avoidable; already noted).

## Why

1. Turning on a live microphone from a preference menu the user did not ask to record from breaks both user expectations
   and privacy (`R-06NS4`), especially now that kept recordings never expire and Settings covers the session where the
   recording indicator appears—and a resumed recording auto-sends at ten minutes or loses the old speech on Escape. In
   `crates/gui/farhelm-gui/src/voice/controller.rs`, `switch()` already switches an already-live capture before checking
   `about`, so passing `about = None` from `SettingsDialog` and `Picker::Details` and passing the kept recording ID only
   from `Picker::Kept` (updating the rule and test that expect Settings to restart) is small and mostly removes code.
2. When two recordings wait in `kept_bar` or stacked `voice/notice.rs` notices, the existing recording-scoped button IDs
   protect a held press across a swap but leave two complete clicks of a double-click unprotected—letting a stray second
   click erase an unseen recording or send it unasked, directly matching the maintainer's stray-click ruling
   (`2026-12-24-stray-clicks-and-keys.md`). Farhelm already has `Button::first_click_only(true)` (used on shifting tab
   close buttons and approvals), so guarding `Discard`, `Send`, and `Continue` on the kept bar plus `Discard` and `Send`
   on window notices takes about one line per button plus tests. Confirmation (`Prompt`) was rejected because the
   maintainer explicitly approved `"Discard acts at once, like Cancel"` in `plans/queue/keep-dictated-speech.md`, and
   Undo was rejected because holding deleted private speech in limbo contradicts asking to delete it—though Member B
   noted that a single misclick still deletes speech (especially with `Discard` next to `Dismiss` on window notices) and
   suggested renaming `Dismiss` to something like `"Hide notice"`.
3. Hosted Mac runs (`voice-stops-and-sends` run `51847653919`) verified compilation and 6,299 pure-Rust tests, including
   buffer handoff and error-flush logic with a stand-in capture backend, but none of the `unsafe`
   CoreAudio/AudioToolbox/CFRunLoop capture code in `crates/farhelm-desktop/src/voice.rs` (`mod mac`, 100 ms `HANDOVER`
   streaming and `finish()` flush) has ever executed against real hardware. A manual Mac pass takes minutes and checks
   real audio quality, permissions, and device unplugs; building a virtual-audio CI harness faces brittle drivers,
   `.app` bundle / `NSMicrophoneUsageDescription` / interactive macOS TCC permission constraints, and on-demand CI.
4. During the rounds, Members A and B caught—and the chair verified—a factual error in the brief: when a disk write
   fails during live dictation (`recordings::not_saved`), `"Not saved: it will be lost if Farhelm quits"` appears only
   on the kept bar or window notice _after_ recording stops, not while you are still actively dictating. Writing a new
   disk-full marker file fails on `ENOSPC` (`overwrite_private_file_sync` uses temp-file + rename on copy-on-write
   APFS), which initially pushed A and C to Option A. Member B showed that no full-disk write is needed: `read_one` in
   `crates/gui/farhelm-gui/src/voice/files.rs` already maps recordings with no saved stop reason (`stopped: None`) to
   `Stopped::Closed`, which honestly means Farhelm cannot establish where speech ended (whether from a full disk, crash,
   or quit), so rewording that message costs one string change and matches `2026-12-24-messages-tell-the-truth.md`.
   Members B and C further argued that preventing a later `Change::Describe` from hiding an earlier write failure in
   `recordings.rs` and surfacing `not_saved` while still actively recording are small, worthwhile additions that close
   the silent live-failure gap without building disk-recovery machinery (`R-DCCV6`), while Member A preferred stopping
   at the single wording change.
5. Quitting immediately after a prompt is delivered is routine because sessions outlive the app, and Discard is a
   privacy promise. In `crates/gui/farhelm-gui/src/voice/recordings.rs`, `Change::Append`, `Change::Describe` (up to
   three `overwrite_private_file_sync` calls with `fsync` during Send/delivery), and `Change::Delete` share one FIFO
   background writer channel, while `on_app_quit` returns immediately without settling pending deletes—widening the race
   window beyond a few milliseconds. Members B and C recommend tracking deleted IDs so queued writes skip them (avoiding
   file recreation), removing `.pcm` samples before metadata so audio is never orphaned, and settling still-pending
   local deletions on ordinary Quit (matching the fast local cleanups `farhelm-desktop` already runs in `on_quit`,
   staying well inside GPUI's 200 ms quit window without waiting on network uploads under `R-WP6AH`). Member A argued
   that coordinating with an in-flight write adds subtle concurrency work for a brief coincidence where nothing is lost.
6. Clicking **Continue** on a kept recording puts minutes of already-safe speech one reflex **Escape** away from
   permanent deletion with no control to back out to the kept state. Members A and C argued that remembering the sample
   offset and prior metadata in `reopen()` and truncating back on `controller::cancel` is modest and localized, while
   leaving both unsure because `plans/queue/keep-dictated-speech.md` and `R-2P4J5` explicitly approved discarding the
   whole recording on Cancel/Escape while continuing. Member B opposed reversing that explicit approval (recommending
   clearer wording instead) and instead proposed three other follow-ups: (a) terminal delivery currently treats queueing
   local PTY input as delivered even if the remote stream drops during a disconnect, though A and C viewed protocol-wide
   PTY acknowledgements as disproportionate for a narrow race where the uploaded file remains on the host; (b) selecting
   and playing back individual kept recordings instead of oldest-first only, which A and C viewed as new features
   deliberately scoped out of this plan; and (c) applying `website/docs-notes.d/voice-recordings-are-kept.md` to
   `work-in-a-session.mdx` and `security-model.md` before release, which A and C treated as already queued under
   `website/AGENTS.md`'s docs-refresh process. Double-clicks on `Send` and in `voice/notice.rs` (raised by C in Round 1)
   folded into Q2, and the stale microphone-error banner after retry is already tracked in
   `review_feedback_queue/microphone-error-outlives-retry.md`.

## Where the members differed

- **Q1:** Settled in round 1: all three members chose Option B confidently with no avoidable limit that matters (A and B
  noted the small extra click on **Continue** if switching mics via Settings/session bar; C listed no limits).
- **Q2:** In round 1, A and B chose Option B (`first_click_only(true)` on shifting Discard, Send, and Continue buttons
  in the kept bar and window notices), while C chose Option C (unsure) to require a confirmation popover on Discard so a
  single misclick—especially beside **Dismiss** on notices—cannot delete speech. In round 2, after the chair verified
  that the approved plan explicitly specifies `"Discard acts at once, like Cancel"`, C moved confidently to Option B
  (persuaded also by B's point that Undo would retain private speech after a delete request), while B adopted C's
  concern about the Discard/Dismiss pairing (proposing `"Hide notice"` and visual separation) and marked the single
  mistaken-click deletion of speech as an avoidable limit that matters. Result: unanimous on Option B, marked
  `tentative` because of B's avoidable limit.
- **Q3:** Settled in round 1: all three members chose Option B confidently with no avoidable limit that matters (manual
  live Mac check before release, no virtual-audio CI harness).
- **Q4 (chair correction on script comparison, plus brief correction):** Members A and B caught—and the chair verified
  for round 2—that the brief overstated current behavior: save failures are shown only on the kept bar or notice after
  stopping, not while actively dictating. In round 1, A and C chose Option A (confident) because writing a marker to a
  full disk fails on `ENOSPC`, while B chose Option B (confident) by noting that `Stopped::Closed` already indicates an
  unverified ending without writing anything to a full disk, plus warning during live recording and preserving
  incomplete status on later metadata writes. In round 2, A and C both moved confidently to Option B, so the script
  reported `agreed, all confident`. The chair corrected Q4 to `tentative` because the members converged on two different
  scopes within Option B: all three agreed on rewording the `Stopped::Closed` recovery message to warn that the ending
  may be missing without writing a disk marker, whereas B and C also recommended warning while still dictating when
  saving fails and preserving the incomplete flag if a later metadata write succeeds, while A wanted only the
  recovery-message rewording.
- **Q5:** In round 1, A chose Option A (confident, viewing the race as a few milliseconds and fearing Quit delays or
  queued-write races), while B and C chose Option B (confident). In round 2, A conceded that queued metadata writes
  widen the window beyond a few milliseconds and that `on_quit` already does fast local cleanup, but still held
  confidently to Option A on the ground that the coincidence is rare, no speech is lost, and coordinating with an
  in-flight write is subtle; B and C held confidently to Option B, pointing to queued `fsync` writes, the privacy
  promise of Discard, and skipping obsolete writes by deleted ID while unlinking samples first at Quit. Result: 2–1
  tentative for Option B.
- **Q6 (chair correction on script comparison):** In round 1, all three members chose Option B for completely different
  items: A (unsure) proposed changing Cancel/Escape while continuing a kept recording to drop only newly added audio; B
  (confident) proposed terminal-delivery disconnect recovery, selection/playback of kept recordings, and applying queued
  user docs before release; C (confident) proposed double-click guards on kept Send and window-notice buttons plus
  applying queued user docs. In round 2, with Send and notice double-clicks folded into Q2 and the chair noting that
  user docs follow the standard `website/docs-notes.d/` refresh, C moved to join A (2–1, both unsure because it reverses
  an explicitly approved plan rule) on changing Cancel/Escape while continuing, while B explicitly disagreed with
  reversing Cancel/Escape—preferring clearer wording—and held to its three separate follow-ups. Because all three picked
  letter B (with A and C unsure), the script reported `agreed, not all sure`; the chair corrected this record to note
  that Q6 is a 2–1 split across two different scopes (both `tentative` and reserved because the majority recommends
  reversing an explicitly approved plan behavior).

## Members' answers

### Q1: A, first answer

#### As the user

My headset died on Monday and I left the recording waiting. On Thursday I open Settings to pick my new microphone. I'm
setting a preference. The microphone should not go live behind the Settings window and add the room to Monday's
recording.

It gets worse from there:

- If I don't notice, the recording sends itself to the agent at ten minutes.
- If I notice and press Escape to stop it, Monday's speech is deleted.

#### Decision

B. Choosing a microphone in Settings or the session bar only changes the preference. A kept recording starts again only
from its own bar, with Mic (which says so) or Continue. Changing microphones during a live recording still works from
every menu.

#### Why

An open microphone needs an action that is clearly about recording. The rules already say this about other kept
recordings: the choice "may be about the next prompt, and must not open a microphone". That applies equally here once
recordings can wait for days.

The change mostly removes behavior. The product rule on choosing an input and one test that expects the restart from
Settings must change too.

A warning (C) adds words to menus that have nothing to do with recording. An age limit makes the same click behave
differently for reasons I can't see.

#### What the user would still run into

- If the microphone fails and I pick another in the session bar, I must also press Continue. This is avoidable, but it
  is one labelled click on a bar already in view. It wouldn't bother a typical user.

#### Doubts

The landed plan deliberately kept the restart, but it was designed when a stopped recording lasted ten minutes.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

My headset died yesterday while I was dictating. Today I plug in a desk microphone and select it in Settings before a
call. I don't expect Farhelm to start recording the conversation into yesterday's prompt. I might not even see the
recording indicator behind Settings.

I'd expect changing the microphone while I'm already speaking to work immediately.

#### Decision

Choosing a microphone in Settings or the session bar changes the preference and switches an already live recording. Only
Continue or a microphone choice explicitly offering to continue the interrupted recording should start recording again.

#### Why

Choosing which microphone to use and deciding to record are separate decisions. The distinction matters even seconds
after a failure. Someone might be fixing their setup before they're ready to speak.

The consequences go beyond unexpected local recording. A resumed recording sends automatically when it reaches ten
minutes of audio. An old recording could already be close to that limit.

The existing rule requires a local user action, which these choices technically are. I'd narrow the product rule about
continuing after microphone failure. Carry the recording's identity from its own button through the preference save, and
make the continuation clear in the menu and its accessible wording.

#### What the user would still run into

Someone fixing a failed microphone through Settings must press Continue afterwards. An additional explicit continuation
action in Settings could save that trip, but the recording already offers both controls together. This is small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

My headset died yesterday while I was dictating, so that session still holds a kept recording. Today I open Settings—or
click the microphone menu in the session bar—to pick my USB microphone for later. Neither menu says anything about
starting a recording, and Settings is sitting right over the session. The moment I choose the microphone, my Mac's live
microphone turns on and starts recording room noise onto yesterday's prompt. I would be startled, lose trust in the
microphone controls, and have unintended audio appended to speech I meant to keep. I expect Settings and the session bar
to change my preferred microphone only, and never turn the microphone on unless I am already recording or explicitly
choose to continue from the kept recording's own bar.

#### Decision

Change microphone selection so only the kept recording bar's own **Mic** button resumes a microphone-interrupted
recording. Choosing a microphone in Settings or the session bar should only save the preference (and switch an
already-active live recording), never open a microphone for an idle kept recording.

#### Why

Turning on a live microphone from a preference menu the user did not ask to record from breaks both user expectations
and privacy—especially now that kept recordings never expire and Settings covers the session where recording starts. The
kept recording bar's own **Mic** button already tells the user it will choose a microphone and continue recording, and
**Continue** sits right beside it. In code, `controller::switch` already handles live-capture switching before checking
`about`, so passing `about = None` from `SettingsDialog` and `Picker::Details` and passing the bar's recording ID only
from `Picker::Kept` is a small, clean fix. Option C's warnings or age cutoffs still ambush users behind Settings and add
arbitrary time thresholds no user can predict.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: A, first answer

#### As the user

I have two recordings waiting in a session. I double-click Discard out of habit, and both are gone. I never looked at
the second, and I can't retype speech. I would be angry.

Double-clicking Send looks just as bad: the second recording appears under my pointer and goes to the agent too.

#### Decision

B. The second click of a double-click does nothing on the recording bar's buttons, Send and Continue included, or on
Discard and Send in the window notice. A separate, deliberate click works at once.

#### Why

The maintainer already agreed that a second click never acts on something that slid into place. The only stated
exception was tiny consequences combined with a lot of complexity, and this is the opposite.

Farhelm has a ready-made button setting for this, already used on tab close buttons and approvals. It takes about one
line per button plus a test. The bar already guards against holding the button down while recordings swap, so this
closes the remaining gap.

Undo or a confirmation (C) is a bigger product change. The approved design says Discard acts at once, like Cancel, and
its hover text says the deletion is permanent.

#### What the user would still run into

- A second click slower than a double-click still counts. This is necessary, because it looks like a deliberate click.
- One press of Discard deletes one recording for good. That is what the button says and what was approved, so I count it
  as intended behavior.

#### Doubts

I read the Send case from the code and didn't see it happen.

Option: B Confidence: confident Limits: necessary

### Q2: A, final answer

#### As the user

I have two kept recordings and double-click Discard on the first. Both vanish, and I never looked at the second. A
double-click on Send would send the second one too.

When I press Discard once, I mean it, and I expect it to happen.

#### Decision

B. The second click of a double-click does nothing on Discard, Continue and Send in the recording bar, or on Discard and
Send in window notices. A single deliberate Discard still acts at once.

#### Why

The harm comes from a click landing on something I never aimed at. Farhelm has a ready-made button setting for exactly
that, and it costs about one line per button plus a test.

A confirmation answers a different question: whether one press of a button labelled Discard should be trusted. The
maintainer approved "Discard acts at once, like Cancel". The hover text says the deletion is permanent. Asking every
time would slow the normal way of clearing out false starts.

#### What the user would still run into

- A second click slower than a double-click still counts. This is necessary, because it looks deliberate.
- One mistaken press of Discard deletes one recording. The maintainer has already chosen that, so I don't count it as a
  limit left open here.

#### Doubts

On window notices, Discard and Dismiss are similar words on nearby buttons. If people do confuse them, clearer labels
would be a better first step than a confirmation.

#### What changed

My decision didn't. Member C's best point is that a single misclick loses speech too, and the Discard and Dismiss
pairing makes that more believable. It doesn't outweigh an explicit choice by the maintainer, and nothing new has
happened to reopen it.

Option: B Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I interrupted two prompts in the same session. The first was a false start and the second contains several minutes of
instructions. I double-click Discard on the false start and both disappear. I never got a chance to read the second
recording's details.

I'd expect one double-click to dispose of one recording.

#### Decision

Ignore subsequent clicks of a double-click on Discard, both on the recording bar and in window notices. Apply the same
protection to Send wherever another recording can take the first one's place.

#### Why

The second recording might be the only copy of work I cannot reconstruct. Sending an unseen second prompt could be
equally unwelcome.

Farhelm already has a button option that ignores subsequent presses of a double-click. It protects shell tabs that move
under the pointer. The recording bar currently protects a press that starts on one recording and finishes on another,
which leaves two complete clicks unprotected.

This is precisely the situation the maintainer's stray-click decision covers. The existing protection is cheap and
preserves immediate deliberate actions. Confirmation on every discard would interrupt an ordinary action. Undo would
require retaining speech after the user asked to delete it.

#### What the user would still run into

Someone deliberately clearing several recordings at double-click speed would have to slow down. A separate action to
discard several selected recordings could avoid that inconvenience, but it would add another destructive operation for a
comparatively narrow use.

A single mistaken click still deletes the recording. Confirmation or undo could prevent that, at the costs above.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I have two unfinished prompts. I double-click Discard on a false start and lose the second recording before I've even
read its description. Double-clicking Send could give the agent instructions I wasn't ready to send.

I'd also hesitate over a notice offering both Discard and Dismiss. Those words are too similar for actions with such
different consequences.

#### Decision

Ignore subsequent clicks of a double-click on recording controls that can replace one another, including Send, Continue
and Discard in bars and notices. Keep deliberate discard immediate, and distinguish the notice's harmless dismissal more
clearly with wording such as “Hide notice”.

#### Why

Farhelm already has `first_click_only(true)` for precisely this situation. The existing recording-specific button
identities protect a held press across a change of recording, but two complete clicks get through.

Confirmation would protect against another class of mistakes. It would also interrupt every deliberate discard, contrary
to the approved interaction. I'd first remove the particular confusion between hiding and deleting a recording.

#### What the user would still run into

Rapid intentional consecutive discards require separate clicks. That's a small cost of recognizing a double-click.

A genuinely mistaken single click can still permanently delete speech. A confirmation would address that. I'd retain
immediate discard given the explicit decision, but losing speech this way would matter.

#### Doubts

I don't know how often people mistake the two notice actions for one another.

#### What changed

C persuaded me that Discard beside Dismiss deserves attention. I'd change the harmless action's wording and
presentation. I still favor the existing double-click protection over a new confirmation.

Option: B Confidence: confident Limits: avoidable

### Q2: C, first answer

#### As the user

I have a five-minute voice recording kept in a session, or two kept recordings waiting in a row. If I double-click
**Discard** out of habit or impatience, the first recording vanishes, the second snaps into the exact same spot, and my
second click permanently erases it too. Even with a single recording, **Discard** sits next to other buttons—and in a
window notice, **Discard** sits directly beside **Dismiss** in the same plain button style. One wrong click permanently
destroys minutes of dictated speech I never typed anywhere, with no confirmation and no undo. I would want Farhelm to
protect irreplaceable speech from both double-clicks and single misclicks.

#### Decision

Require confirmation before discarding a kept recording, using Farhelm's existing confirmation popover (defaulting to
Cancel, which also ignores double-clicks). Keep **Cancel** and **Escape** instant while actively recording.

#### Why

Farhelm just invested significant work to keep dictated speech because spoken thought is the hardest user work to
recreate. Option B—adding `Button::first_click_only(true)` to Discard (~10 lines)—fixes the double-click on a second
recording cleanly, but leaves a single misclick on **Discard** permanently destroying up to ten minutes of speech,
including confusing **Discard** with its neighbor **Dismiss** on window notices. Reusing Farhelm's existing `Prompt`
confirmation (as Farhelm already does for deleting credentials, recipes, and sessions) solves both double-clicks and
single misclicks with low complexity and no undo-limbo state, while adding friction only to the uncommon act of
discarding a kept recording.

#### What the user would still run into

Deliberately discarding a kept recording takes one extra click. This is avoidable by offering a timed Undo banner
instead of a confirmation, which would require holding deleted recordings in limbo and deciding quit/crash behavior;
because kept recordings are discarded rarely and live Cancel stays instant, the extra click is small.

#### Doubts

On the 2026-12-24 planning page the maintainer approved the sketch where Discard acts at once like Cancel. A sensible
person could prefer Option B (keeping Discard instant with `first_click_only(true)` and separating Discard from Dismiss)
to avoid the extra click.

Option: C Confidence: unsure Limits: small

### Q2: C, final answer

#### As the user

I have two kept recordings waiting in a session—say a short false start followed by five minutes of instructions. I
double-click **Discard** on the first out of habit or impatience. The first vanishes, the second immediately slides into
the exact same spot, and my second click permanently erases five minutes of speech I never looked at. Double-clicking
**Send** does the same thing, sending the second recording unasked. Even in stacked window notices, double-clicking
**Discard** or **Send** hits the next notice that shifts under my pointer. I expect one double-click to affect only the
recording I aimed at, while a single deliberate click stays fast.

#### Decision

Ignore subsequent clicks of a double-click on the kept recording bar's buttons (**Discard**, **Send**, and **Continue**)
and on **Discard** and **Send** in kept-recording window notices. Keep a single deliberate **Discard** immediate.

#### Why

Losing an unseen second recording or sending one unasked breaks trust in kept recordings and matches the maintainer's
stray-click ruling. Farhelm already has `Button::first_click_only(true)` for shifting tab close buttons and approvals,
so protecting all shifting bar and notice buttons takes only a few lines plus tests, with zero new state or friction on
intentional single clicks. Adding a confirmation popover on every Discard (Option C) interrupts ordinary discards and
reverses the maintainer's approved planning-page choice ("Discard acts at once, like Cancel"), while Undo would require
retaining private speech after the user explicitly asked to delete it.

#### What the user would still run into

- Two slower deliberate clicks still act on consecutive recordings, and clearing several recordings at double-click
  speed requires slowing down (necessary: indistinguishable from intentional input).
- A single misclick on **Discard**—especially beside **Dismiss** in a window notice—still permanently deletes that
  recording. Adding confirmation or undo would avoid this at the costs above (visually separating **Discard** from
  **Dismiss** in notices would help cheaply), and since single-click Discard is the approved behavior, this is small.

#### Doubts

None.

#### What changed

Changed from Option C (unsure) to Option B (confident). Members A and B and the verified plan text convinced me: the
maintainer explicitly approved instant Discard, confirmation adds friction to deliberate discards, and Member B's point
that Undo retains private speech after the user asked to delete it is decisive. Extending `first_click_only(true)` to
Send and notices inside Q2 closes the full shifting-button bug cleanly.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I talk for five minutes on my Mac and press Send. If the new recording code drops, repeats or garbles sound, the agent
gets nonsense, and I may not know why. This is the whole feature, so I'd expect someone to have tried it once.

#### Decision

B. Before the next stable release, someone dictates on a real Mac:

- dictate and send, then check that the recording sounds right from start to end
- switch away, return and send
- unplug a microphone while talking, then continue on another

Fix whatever turns up.

#### Why

Dictation hasn't been in a stable release yet, so this would be its first impression. The rewritten part takes sound
from macOS every tenth of a second, and the automatic tests replace exactly that part with a stand-in. Reading it, I
found no mistake, but that isn't evidence that it records.

The check takes a person a few minutes. The code is already in release candidates 13 and 14, so the maintainer may have
done some of this in daily use. If so, only the untried steps remain.

Automated sound capture (C) needs a virtual microphone and macOS's permission prompt on a hosted Mac. That is likely
fragile, for code that has changed twice.

#### What the user would still run into

None from this decision. A later change to this code would need the same check again.

#### Doubts

An agent can't do this unattended, so it needs to be recorded where the release will meet it. I found no sign that
anyone has done it.

Option: B Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I wait for Listening, dictate a long prompt, switch sessions to check something, then come back and send it. I expect
the agent to receive what I said. If the recording is silent, garbled or missing most of my speech, I may only discover
that after I've finished.

I'd also expect the part I dictated before unplugging my headset to survive.

#### Decision

Require a live dictation check on a real Mac before the next release. Verify the actual audio received after switching
away and returning, and after disconnecting a microphone and continuing with another one. Fix failures before shipping.

#### Why

The later hosted Mac run establishes that the Mac code builds and its automated tests pass. The tests already exercise
handing off successive chunks, flushing the remaining samples before an error, and respecting the duration limit.

The missing evidence is whether the operating system delivers real microphone audio through that path and whether the
resulting recording sounds right. A recording indicator and a successfully uploaded file alone wouldn't establish that.
Use recognizable phrases at the beginning, around each interruption and at the end, then listen to the resulting files.
Include quitting and reopening with a kept recording.

A virtual audio setup would add ongoing maintenance and still leave real device removal and microphone permission
behavior to verify. I'd reconsider that investment if this path changes frequently or the manual check reveals recurring
failures.

#### What the user would still run into

One Mac cannot establish that every microphone and operating system combination works. That uncertainty is inherent in
testing a sample of hardware.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

Dictation only exists on macOS, and Farhelm rewrote how it reads the Mac microphone to stream audio continuously and
flush remaining speech when the microphone fails. If Farhelm ships this release without anyone ever dictating once on a
real Mac, a real-hardware bug—broken audio format, hung stop, crash on device unplug, or dropped audio—would break
dictation for every Mac user on day one. I expect a rewritten microphone capture path to have been tried live on a real
Mac before it reaches me.

#### Decision

Require a manual live dictation verification pass on a real Mac before the next release—covering dictating, switching
away, returning, continuing, sending, and triggering a real microphone disconnect or error—and fix anything found. Do
not build an automated macOS virtual-audio CI harness.

#### Why

A hosted GitHub Mac already verified compilation and pure-Rust buffer tests, but none of the `unsafe`
CoreAudio/AudioToolbox/CFRunLoop capture code (`crates/farhelm-desktop/src/voice.rs`) has ever executed. Leaving it for
post-release use (Option A) risks shipping completely broken dictation. A manual pass on a real Mac takes minutes and
tests real hardware, real permissions, and real device unplugs. Option C's automated loopback/virtual-audio CI path adds
disproportionate inherent complexity: `authorize()` checks for a `.app` bundle with `NSMicrophoneUsageDescription` and
macOS TCC microphone approval, hosted Mac runners cannot run interactive TCC grants or real unplug failures without
brittle virtual-driver setups, and CI runs only on demand.

#### What the user would still run into

Future changes to Mac microphone capture still will not be exercised against live audio in CI, so a later edit could
introduce a hardware bug if not checked manually on a Mac. Real device disconnects and macOS permission prompts are
fundamentally hard to automate; automating just the queue/flush loop via a virtual audio driver is avoidable at high
maintenance cost, and with manual Mac checks for capture edits this risk is small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

My disk fills up while I dictate, and Farhelm closes before I send. Later I find a recording that is shorter than I
remember. I'd like to be told that the end is missing. But my Mac would already be complaining about the full disk, and
I'd mostly be glad that anything survived.

#### Decision

A. Leave it. Farhelm offers the part it could save, with its length.

#### Why

This needs two unlikely things together: a full disk during a dictation, and a quit or crash before sending. The project
also assumes healthy disks and builds no recovery for full ones.

A marker would have to be written to the disk that just refused a write, so it could fail exactly when it is needed.
Neither option saves the missing speech.

The brief is slightly off. Farhelm doesn't warn at the moment the disk fills. The "Not saved: it will be lost if Farhelm
quits" text appears only once the recording has stopped and is waiting. Someone who quits while still talking gets no
warning. That makes the case a little worse, but no more likely.

#### What the user would still run into

- After a full disk and a restart, a cut-off recording looks like any other interrupted one. This is avoidable: it would
  take a saved "incomplete" mark, which might itself fail to save. A typical user would never meet it. The disk loses
  the speech, and this decision only leaves out a hint about it.

#### Doubts

If the marker turned out to be trivial and reliable, adding it would do no harm.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

Farhelm closed while I was dictating, and now it offers me what it saved. If my last sentence was "don't deploy yet" and
it's missing, I want a hint to check before I press Send. I don't care whether a full disk or a crash caused it.

#### Decision

B, in its simplest form. When Farhelm finds a recording that was cut off by closing, the bar and notice say that the end
may be missing. For example: "Farhelm closed while you were recording, so the end may be missing."

Nothing extra is saved, and there is no special full-disk handling.

#### Why

Farhelm already shows this message whenever it finds a recording with no saved reason for stopping. If the disk stays
full, that is normally the state left behind, so the same sentence covers it.

It is also true after any quit or crash, which can cost about the last second. One changed sentence makes the message
honest, as the maintainer asked of all messages.

I would leave out member B's other two parts, a save warning while still talking and extra saved details. They add
states for a rare case.

#### What the user would still run into

- The warning also appears when nothing is missing. This is necessary, because Farhelm can't know.
- If the disk frees up before the recording stops, the normal reason is saved and hides the gap. Avoiding that takes a
  saved "incomplete" mark. It needs a full disk, freed space and a restart together, so a typical user won't meet it.
- While I'm still talking, nothing says that saving has failed. Showing it would take another line in the recording
  display. It matters only if I quit mid-sentence on a full disk.

#### Doubts

The exact words need the usual wording review.

#### What changed

I had argued that a marker could fail on a full disk. Member B showed that no marker is needed, because the missing
reason already tells Farhelm enough. That removes my main objection and member C's.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I dictate instructions and finish with “Don't deploy anything yet.” My disk fills up, I free some space and reopen
Farhelm. It offers a recording described as saved on this computer. I might send it without realizing that the
qualification at the end is missing.

I want to know when Farhelm can only offer part of what I said.

#### Decision

Warn that the ending may be missing whenever Farhelm recovers a recording whose completion it cannot establish. Show a
save failure while I'm still recording, too.

#### Why

The brief overstates the warning I get today. A write failure changes the recording's saved status, but that status
appears on the kept bar or notice. I can quit while still speaking without seeing either.

A full disk is particularly poor ground for relying on another successful write. Fortunately, a recording recovered
without a recorded stopping reason already tells Farhelm something useful. It cannot establish where the speech ended.
Say that plainly, including after an ordinary crash or quit. Where a later description can be saved, preserve the
failed-write information or the expected audio length so a later stopping reason cannot conceal the gap.

This needs no attempt to repair a broken disk. It makes recovery truthful, consistent with the maintainer's decision
about messages.

#### What the user would still run into

The warning can appear even when every word survived. Without a reliable record of the ending, Farhelm cannot tell.
Audio never saved before the app closed cannot be recovered.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I finish a long prompt with “Wait for my approval before changing anything.” My disk fills up while I'm talking. I quit,
free some space and reopen Farhelm. The recovered recording looks ordinary. Its duration won't tell me whether that last
instruction survived.

I'd want a warning before I send it.

#### Decision

Warn during recording when saving fails. When reopening a recording that Farhelm cannot establish was saved through its
ending, say that the ending may be missing.

#### Why

The other members are correct that a full disk cannot reliably accept an error marker. Fortunately, Farhelm already
recognizes recordings whose description has no stopping reason. A truthful recovery message could simply say “Farhelm
recovered this recording. The end may be missing.”

That is also true after an ordinary quit or crash. It needs no new recovery mechanism and makes no claim about why
saving stopped.

If a later description write succeeds after an audio write failed, preserve the incomplete status in that description.
Otherwise a later stopping reason can conceal the missing ending.

The immediate warning matters independently. Someone who quits while dictating can currently miss the only indication
that the complete recording exists solely in memory.

#### What the user would still run into

Some complete recordings will carry the warning because Farhelm lacks evidence that they are complete. Missing audio
cannot be reconstructed after the only copy disappears. Both limits are necessary.

#### Doubts

None.

#### What changed

A and C reinforced the case against depending on another disk write. Their observation that a crash and a failed write
can leave indistinguishable files is precisely why the recovery message should express uncertainty.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

My Mac's disk fills up completely while I am in the middle of dictating. While Farhelm stays open, I still have
everything I said and the kept bar warns that the recording is not saved and will be lost if Farhelm quits. If Farhelm
then quits or crashes and restarts before I send or discard it, the partial audio saved before the disk filled up comes
back labeled "Farhelm closed while you were recording," with only its shorter duration hinting that the end is missing.
That is mildly misleading, though I just ran my Mac out of disk space and can see the shorter length before choosing
whether to send.

#### Decision

Leave this as it is. Do not add a disk-full marker or special restart warning for partial recordings.

#### Why

Hitting this requires running completely out of disk space mid-dictation and restarting Farhelm before handling the
in-memory recording. More importantly, Option B cannot reliably work in the scenario it targets: once the disk is full
(`ENOSPC`), Farhelm cannot write a marker file or atomically update the recording's description
(`overwrite_private_file_sync` creates a temp file and renames, and macOS APFS is copy-on-write). On disk, the partial
`.pcm` and `stopped: None` description are indistinguishable from an ordinary crash at the moment writes stopped. Adding
a new file-format flag, wording, and partial-disk-error logic for a rare full-disk failure—which still fails whenever
the disk remains full—adds complexity against `R-DCCV6` without fixing the main case.

#### What the user would still run into

After a full disk mid-dictation and a restart, the recovered recording reports that Farhelm closed while recording (or
the stop reason if space freed up before quit) without warning that its ending is missing. When the disk stays full
until restart, this is necessary because Farhelm cannot reliably write a marker to a full disk. In the narrower subcase
where disk space frees up again before restart and a later metadata write succeeds, persisting an incomplete flag would
avoid a clean stop reason, but needing all three events together makes it small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I dictate a long prompt ending with "Don't deploy anything yet." Halfway through, my Mac's disk fills up—nothing warns
me while I am still talking. Farhelm then quits or crashes and restarts. When it reopens, it offers the earlier part of
what I said as "Farhelm closed while you were recording," with only its shorter duration hinting that the crucial ending
is missing. I want to know immediately if Farhelm stops being able to save while I am recording, and I want any
recording recovered without a clean ending to warn me that its end may be missing before I send it.

#### Decision

Warn that the ending may be missing whenever Farhelm recovers a recording that closed without a clean stop, ensure a
later status update cannot hide an earlier save failure, and warn while the user is still recording if saving to disk
fails.

#### Why

Sending a truncated prompt without realizing the end is missing is a real hazard, and right now a write failure during
active dictation is completely silent until recording stops. Member B's approach avoids the fatal flaw of writing a new
marker to a full disk (`ENOSPC`): on disk, a recording with no recorded stop reason (`Stopped::Closed`) already means
Farhelm cannot establish where speech ended—whether from a quit, crash, power loss, or full disk. Saying plainly that
the ending may be missing costs one wording change, needs zero writes on a full disk, and is more truthful after
ordinary crashes and power losses too (`2026-12-24-messages-tell-the-truth.md`). Preventing a later `Change::Describe`
from overwriting `stopped: None` (or preserving an incomplete flag) once a write fails in `recordings.rs` is a few
lines, and surfacing `not_saved` on the live pill or as a notice closes the silent-failure gap without building
disk-recovery machinery (`R-DCCV6`).

#### What the user would still run into

- The warning that the end may be missing can appear even when every word happened to flush before closing, and audio
  never saved to disk before closing cannot be recovered. Both are necessary because without a recorded stop or flushed
  bytes Farhelm cannot know what was missed.

#### Doubts

None.

#### What changed

Changed from Option A to Option B (and Limits from small to necessary). Member B showed how to warn truthfully without
writing a marker to a full disk, which eliminated my Round 1 technical objection and also fixes the verified gap where
save failures stay hidden while actively recording. Member A's objection that a marker can fail on a full disk does not
apply to this approach.

Option: B Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I discard a recording and quit. To hit this, I'd have to quit within the few milliseconds the deletion normally takes.
If I did, the recording would be offered at the next start, and I'd press Discard again. I'd shrug.

#### Decision

A. Leave it, and keep Quit instant.

#### Why

Nothing is lost, and it errs in the safe direction: a recording comes back instead of disappearing. The moment is too
short to hit except by coincidence.

Deleting immediately isn't quite as simple as it sounds. Changes to a recording's files are written in order in the
background, and one still waiting could recreate the file just deleted. Waiting at Quit would go against the rule that
Quit is prompt.

#### What the user would still run into

- Rarely, a discarded recording comes back once. This is avoidable by waiting briefly at Quit, but a typical user won't
  meet it.
- Rarely, a recording that was sent comes back saying it wasn't sent, and sending it again would repeat the prompt. This
  is avoidable in the same way and just as unlikely. The prompt is already visible in the conversation.

#### Doubts

A very slow disk would lengthen the moment. I judged the timing from the code and didn't measure it.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I discard a recording, or see my prompt arrive, and then quit. By the time I've reached for Cmd+Q, the file should be
long gone. To see it again, I'd have to quit by coincidence in the same instant. Then I'd find one recording to discard
again.

#### Decision

A. Leave it.

#### Why

The others describe an everyday habit, but the habit doesn't reach this gap:

- **After Discard:** normally only one quick deletion is waiting.
- **After a delivery:** one or two small saves may come first. I'd expect tens of milliseconds, which is less than it
  takes to see the prompt appear and react.
- **Quitting right after Send:** this usually interrupts the upload. The recording then comes back on purpose, and
  neither proposal changes that.

What remains is a coincidence with a small consequence: no speech is lost, and the recording is visible at the next
start. The fix is modest, but it must also stop a save already in progress from recreating the file. That is subtle work
for something almost nobody will meet.

#### What the user would still run into

- Rarely, a discarded recording comes back once. This is avoidable by finishing pending deletions at Quit, but a typical
  user won't meet it.
- Rarely, a delivered recording comes back saying it wasn't sent, and sending it again would repeat the prompt. This is
  avoidable in the same way and just as unlikely. The first prompt is visible in the conversation.

#### Doubts

I estimated the timing from the code and didn't measure it on a Mac. If deletions regularly took half a second, I would
choose B.

#### What changed

Member C is right that saves can be queued ahead of the deletion, so my "few milliseconds" was too low after a delivery.
Member C is also right that Quit already does some quick file cleanup, so a fix needn't make Quit slow. That weakens my
cost argument, but the likelihood and harm are still too small.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I discard a recording containing something private and immediately quit. Tomorrow Farhelm offers it again. I'd wonder
what Discard actually means.

If I'd sent it instead, I might reasonably conclude that delivery failed and give the agent the same instructions twice.

#### Decision

Make completed delivery and deliberate discard survive an immediate ordinary Quit. Keep Quit prompt and continue to
interrupt unfinished uploads.

#### Why

Discard is a promise about what happens to a private recording. The timing window may be short, but closing the app
immediately after finishing work is an ordinary sequence.

I'd settle deletion when the recording is discarded or delivered. The existing writer serializes changes, including
earlier writes that could recreate a file. A fix must respect that ordering.

Deleting only the description is particularly unattractive. It could leave the actual speech on disk indefinitely, with
no way to reach it through Farhelm. Instead, ensure the samples are removed first and earlier writes cannot recreate
them. A small leftover description after a crash is a much better outcome. Don't introduce a general wait for uploads at
Quit.

#### What the user would still run into

A crash or power failure during deletion, or a filesystem that refuses deletion, can still leave a copy. Report a known
failure while the app is running. An interrupted upload can still bring back a recording because Farhelm cannot
establish delivery. Keeping that recording protects the user's work.

#### Doubts

The writer needs careful coordination to avoid blocking the interface behind unrelated recording work. That affects the
implementation choice, not the expected behavior.

Option: B Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I discard a private recording and immediately quit. Tomorrow it comes back. I'd wonder whether Farhelm had deleted any
of my previous recordings.

If I'd just sent it instead, I might send the same instructions twice because Farhelm offered them again.

#### Decision

Make deliberate discard and completed delivery survive an immediate ordinary Quit. Keep Quit prompt and let unfinished
uploads remain recoverable.

#### Why

Sending a prompt and closing Farhelm while the agent works is ordinary use. Discarding private audio before closing the
app is equally reasonable. The consequences of misleading the user extend beyond another click.

The shared writer means the vulnerable interval includes whatever earlier work is queued. We haven't measured it.
Deleting independently while an earlier append can still recreate the file would be incorrect.

Track pending deletions, suppress obsolete writes for those recordings, and coordinate with any write already running.
Remove the samples first. Complete outstanding local deletions on ordinary shutdown without draining the entire writer
queue or waiting for uploads.

#### What the user would still run into

A crash between the action and deletion could still bring a recording back. Completing deletion before acknowledging the
action would narrow that window further, at the cost of synchronous filesystem work during ordinary use. A crash during
that short interval is a small residual risk. A failed filesystem can prevent removal altogether.

#### Doubts

The implementation must establish that an ordinary Quit remains prompt. I wouldn't assume a particular deletion time
without measuring it.

#### What changed

A correctly identified the race with earlier writes. C's proposal to retire those writes and finish outstanding
deletions addresses it. I still favor B, without relying on an unverified timing estimate.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I finish dictating a prompt, press Send, see it delivered to my agent, and immediately press Cmd+Q to close Farhelm
while my agent works in the background—or I discard a kept recording and quit right away. Next time I open Farhelm, the
recording I already sent or discarded reappears as unsent. Seeing an already-sent recording pop back up makes me doubt
whether my agent received it and invites me to send the exact same prompt a second time. Once I have sent or discarded a
recording and quit normally, I expect it to stay gone.

#### Decision

Ensure recordings that were just sent or discarded do not reappear after an immediate Quit, without noticeably delaying
Quit.

#### Why

Sending a prompt and quitting immediately is an everyday Farhelm workflow because sessions outlive the app. In code,
this window is wider than a split second: `recordings.rs` queues up to three `Change::Describe` writes—each calling
`overwrite_private_file_sync` with an `fsync`—ahead of `Change::Delete` on a single FIFO background channel, while
`on_app_quit` returns immediately without completing pending deletions. Skipping obsolete queued writes for deleted IDs
and synchronously unlinking any still-pending deletions on Quit (samples first, then description, matching the fast
local file cleanups `farhelm-desktop` already performs in `on_quit`) takes microseconds on a healthy local disk, stays
well inside GPUI's 200 ms quit budget, and does not wait on network uploads (`R-WP6AH`).

#### What the user would still run into

An abrupt crash or power loss in the brief instant between discarding or delivering a recording and the background
deletion finishing can still leave the files on disk so the recording reappears at next start. Avoiding the crash window
would require synchronous unlinks on the UI thread during Discard/Delivery (and power loss before directory sync remains
necessary). Because an abrupt crash in that tiny window is rare and loses no data, this is small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I finish dictating a prompt, press **Send**, see it arrive in my session, and immediately press Cmd+Q to close Farhelm
while my agent keeps working—or I discard a private kept recording and quit right away. Next time I open Farhelm, the
recording I already sent or discarded pops back up as unsent. A resurrected sent recording makes me doubt delivery and
invites me to send the same prompt twice; a resurrected discarded recording breaks the promise that Discard deleted my
private speech.

#### Decision

Ensure recordings that were just sent or discarded stay gone after an immediate ordinary Quit, without waiting on
network uploads or noticeably delaying Quit.

#### Why

Quitting right after sending a prompt is a normal Farhelm workflow because sessions outlive the app, and Discard is a
privacy promise. In code, the race window is not just a few milliseconds: during Send and delivery, `recordings.rs`
queues up to three `Change::Describe` updates—each calling `overwrite_private_file_sync` with an `fsync`—ahead of
`Change::Delete` on one FIFO background channel, while `on_app_quit` exits without settling pending deletes. Tracking
deleted IDs so queued writes skip them prevents any earlier write from recreating a file, and unlinking remaining
pending deletions (samples first, then description) on Quit takes microseconds on a healthy local disk—matching the fast
local cleanups `farhelm-desktop` already performs in `on_quit`, staying well inside GPUI's 200 ms quit window, and never
waiting on uploads (`R-WP6AH`).

#### What the user would still run into

- An abrupt crash or power loss in the brief instant before background deletion finishes (or a filesystem that refuses
  deletion) can still leave the recording on disk to reappear on next start. Avoiding the abrupt-crash window would mean
  unlinking synchronously on the UI thread during Discard/Delivery (power loss before directory sync and refused
  deletions remain necessary). Because an abrupt crash in that tiny window is rare and loses no data, this is small.

#### Doubts

None.

#### What changed

Held Option B (confident, small). Member A's argument that the window is only a few milliseconds and that fixing it
risks delaying Quit or racing with queued writes does not hold against the code: queued `fsync` metadata writes widen
the window well beyond a few milliseconds, a deleted-ID guard prevents recreation, and local unlinks on Quit match
`on_quit`'s existing fast cleanups without touching `R-WP6AH`.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

My headset died after five minutes of talking, and the recording is safely kept. I press Continue. The wrong microphone
opens, or I stumble over my words, so I press Cancel or Escape. I meant "stop adding". Instead, all five minutes are
deleted for good, even if I hadn't said a new word.

The button's hover text says only "Discard this recording". If I pressed Continue by mistake, nothing on the recording
bar takes me back without sending or deleting.

#### Decision

B. Cancel or Escape while continuing a kept recording drops only what was added since Continue and returns to the kept
recording. Its own Discard still deletes everything.

#### Why

This feature exists so that speech isn't lost, and Continue puts already safe speech one keypress from deletion. Escape
is also the key people use to interrupt an agent.

The fix is to remember where the recording stood at Continue, then cut it back there in memory and on disk. That is a
modest change, but it alters a written rule and a test that expects today's behavior.

Smaller things need no new decision:

- The user docs are out of date, and a note for the next docs refresh covers that.
- The microphone error that outlasts a successful retry is already in the review queue.

#### What the user would still run into

- Escape during a first, uninterrupted recording still deletes all of it. This is the agreed meaning of Escape.
- Throwing away everything while continuing takes Cancel and then Discard. This is avoidable, but it is one extra click
  on the safe side.

#### Doubts

The plan says that Cancel or Escape while continuing "discards the whole recording", and the maintainer approved the bar
it describes. They may have meant exactly that, or may not have noticed this consequence. That is why I'm unsure.

Option: B Confidence: unsure Limits: small

### Q6: A, final answer

#### As the user

I have five minutes of speech safely kept. I press Continue, the wrong microphone opens, and I press Cancel before
saying anything. All five minutes are gone. I meant "never mind", not "delete everything".

#### Decision

B, for one item only. Ask the maintainer whether Cancel or Escape while continuing a kept recording should drop only the
new part and return to the kept recording. I recommend that it should.

If the maintainer confirms today's behavior, the answer here is A.

#### Why

Continue puts speech that was already safe one keypress from deletion, and the recording display offers no way back
except sending. The fix is to remember where the recording stood at Continue and cut it back there.

The other members' items need no separate follow-up:

- **Double-clicks on Send and in notices:** covered by Q2.
- **User docs:** they are wrong today, and a note is already queued. The next docs refresh should happen before the
  stable release.
- **A prompt lost if the connection breaks as it is typed:** this is real, but it needs a break in the instant after a
  successful upload. The audio is still on the host. A confirmed handover would be a much wider change.
- **Choosing and playing back recordings:** these are new features that the plan deliberately left out.

#### What the user would still run into

- Escape during a first, uninterrupted recording still deletes all of it, as agreed.
- Throwing everything away while continuing takes Cancel and then Discard. This is avoidable, but it is one extra click
  on the safe side.
- In the rare broken-connection case, I must dictate again or point the agent to the file. This is avoidable with a
  confirmed handover, but a typical user won't meet it. The recording itself still exists on the host.

#### Doubts

The approved plan says that Cancel or Escape "discards the whole recording" here. It was one line in a long list, so I
can't tell whether the maintainer weighed this case.

#### What changed

My item stands, because nobody argued against it on the merits. The approval is a good reason to ask before changing it,
which is why I remain unsure. Member B's point about lost prompts is accurate, but it didn't persuade me that the fix is
worth its cost.

Option: B Confidence: unsure Limits: small

### Q6: B, first answer

#### As the user

I send a recording just as my remote host disconnects. After reconnecting, the agent has no prompt and Farhelm no longer
offers my recording. Somewhere on the host there may be a file, but I don't know its name or where to find it.

I'd also be stuck if I had two interrupted prompts and wanted to finish the second while keeping the first for later.

#### Decision

Follow up on terminal delivery so a prompt that fails to reach the terminal remains recoverable. Let me choose and
listen to individual kept recordings before sending or discarding them. Correct the user documentation before release.

#### Why

The terminal currently treats putting input on a local queue as delivery. The stream can subsequently drop that input
during a disconnect without reporting the outcome to the recording holder. This is separate from the fixed ended-agent
race. Preserve the recording and uploaded path until the terminal handoff is confirmed. Explain uncertain outcomes and
never replay automatically.

The oldest-first bar also leaves no way to send or continue a later recording without resolving the earlier one.
Duration and interruption reason are poor identifiers days later. Playback and selection were outside the original plan,
but indefinite retention makes them worth a follow-up.

The published guide still recommends switching away or quitting as ways to discard speech. That's consequential privacy
advice. The existing documentation note identifies the correction. The stale microphone banner already has a separate
review finding.

#### What the user would still run into

A lost acknowledgement can leave delivery uncertain. Farhelm should preserve the recording and warn before another Send.
It cannot infer whether the agent acted.

#### Doubts

Reliable terminal acknowledgement may require a wider change than the recording work itself. I'd investigate that
separately from the simpler documentation correction.

Option: B Confidence: confident Limits: necessary

### Q6: B, final answer

#### As the user

I send a recording as my remote connection breaks. When I reconnect, the agent has no prompt and Farhelm no longer
offers my recording.

I can also have two interrupted prompts and want to finish the second without sending or deleting the first. Days later,
I might need to hear them to remember which is which.

Finally, I'd expect the instructions for discarding private speech to be accurate.

#### Decision

Follow up on terminal delivery failures, and provide a way to select and listen to individual kept recordings. Apply the
queued documentation corrections through a dedicated docs refresh before release. Keep the approved meaning of Cancel
and Escape, but make clear that cancelling a continuation discards the entire recording.

#### Why

The terminal currently declares delivery after queuing input locally. The stream can subsequently drop it during
disconnection. At least report known failures back to the recording holder and preserve the uploaded path for retry.
Where delivery is uncertain, warn instead of replaying automatically.

Selection and playback were outside the original plan. Indefinite retention makes them useful follow-up work. The oldest
recording currently blocks sending or continuing later ones.

The guide still explicitly recommends switching away or quitting to discard speech. The security page also needs to
describe local retention.

#### What the user would still run into

A lost acknowledgement can leave delivery uncertain. Farhelm cannot establish whether the agent acted. Continuing still
makes the entire prompt the subject of Cancel, as approved.

#### Doubts

The appropriate extent of terminal delivery acknowledgement needs investigation.

#### What changed

A identified a real surprise, but the approved cancellation rule is explicit. I'd clarify it. C's double-click cases
belong in Q2. The remaining follow-ups independently justify B.

Option: B Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

I have two kept recordings in a session—or two window notices for recordings whose sessions were deleted—and I
double-click **Send** on the first one. The first starts uploading and leaves the bar or notice stack, the second
recording immediately shifts into the exact same spot, and my second click sends the second recording to my agent
without my asking. Separately, if I check Farhelm's documentation for dictation or security, it still tells me dictation
stays in memory only and is discarded on interruptions, which no longer matches what Farhelm does.

#### Decision

Guard kept **Send** buttons (on both the kept recording bar and deleted-session notices) and window-notice **Discard**
buttons against double-clicks so a rapid second click never sends or discards a second recording unasked, and apply the
queued user-documentation updates before release. Leave the remaining minor report leftovers alone.

#### Why

Q2 only asks about Discard on the kept bar, yet `recordings::kept()` immediately promotes the next waiting recording
into the bar as soon as recording 1 begins uploading, and stacked notices in `voice/notice.rs` shift up as soon as the
top notice leaves. None of `voice-kept-send`, `voice-notice-send`, or `voice-notice-discard` set
`Button::first_click_only(true)`, so a double-click on Send violates the core promise that Farhelm never sends a kept
recording unasked; adding `first_click_only(true)` is a handful of lines. Applying
`website/docs-notes.d/voice-recordings-are-kept.md` to `work-in-a-session.mdx` and `security-model.md` before release
prevents docs from falsely claiming recordings never touch local disk. The other leftovers—an orphan metadata file on a
millisecond-window crash, `"the helm"` wording already seen by wording review, and stale text in open queue items—do not
warrant changes.

#### What the user would still run into

Two slower deliberate clicks on Send or Discard still act on consecutive recordings (necessary: indistinguishable from
intentional clicks). A crash in the brief window between writing description and samples can leave a small private
metadata file (session title and preamble, no audio) on disk; removing it would require a startup sweep, and because it
is tiny, private, and rare, it is small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

My headset died after five minutes of dictating, so Farhelm safely kept the recording. I click **Continue**—maybe by
mistake, or to add one last note—and then stumble over my words or realize the wrong microphone opened. I press
**Cancel** or **Escape** expecting to abort just what I was adding. Instead, Farhelm permanently deletes the entire
five-minute recording, even if I hadn't spoken a new word, and gives me no way on the recording bar to return to my kept
recording without either sending or deleting it.

#### Decision

Change **Cancel** and **Escape** while continuing a kept recording so they drop only the audio added since **Continue**
and return to the kept recording; **Discard** on the kept bar still deletes the whole recording. Leave the remaining
items raised in Round 1 alone (shifting Send/notice double-clicks are covered by Q2, and user docs are already queued
for the standard docs refresh).

#### Why

Keeping dictated speech is undermined when clicking **Continue** puts already-safe speech one reflex Escape away from
permanent deletion with no back-out control. Remembering the sample offset and prior metadata when `reopen()` starts and
truncating back to it on `controller::cancel` is modest and localized, while throwing away everything still takes only
one extra click on Discard.

The other Round 1 items do not need separate follow-ups here: shifting Send and notice double-clicks are now folded into
Q2; user docs (`work-in-a-session.mdx`, `security-model.md`) are already tracked in
`website/docs-notes.d/voice-recordings-are-kept.md` under `website/AGENTS.md`; playback and multi-recording selection
are new features explicitly scoped out of the plan; and guaranteeing terminal paste delivery across disconnects would
require protocol-wide PTY acknowledgements for a narrow race where the uploaded file already sits on the host.

#### What the user would still run into

- Deleting a whole recording while continuing takes Cancel/Escape followed by Discard (avoidable, one safe extra click,
  small).
- If a terminal connection breaks in the instant after upload as the prompt is handed to the terminal stream, the prompt
  can be lost while the file remains on the host; adding protocol-level PTY delivery confirmation would shrink but not
  eliminate uncertain delivery across disconnects, and the race is narrow (small).

#### Doubts

The approved plan and `R-2P4J5` explicitly say Cancel or Escape while continuing discards the whole recording. The
maintainer may have intended that or simply overlooked the trap, so this needs maintainer confirmation.

#### What changed

Changed my Q6 target from Send/notice double-clicks and docs to Member A's Cancel/Escape-while-continuing fix, and moved
to unsure. Q2 now covers Send and notice double-clicks, and the chair confirmed user docs belong to the normal
`website/docs-notes.d/` refresh. Member A's Continue trap is a genuine permanent-data-loss bug in what landed, whereas
Member B's terminal-ack and playback/picker proposals are disproportionate cross-layer work or out-of-scope new
features.

Option: B Confidence: unsure Limits: small
