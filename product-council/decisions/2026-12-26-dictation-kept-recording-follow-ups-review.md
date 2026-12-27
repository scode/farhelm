# Follow-ups after kept voice dictation fixes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of dictation-kept-recording-follow-ups
- Commit: 2a50e2cfb8e7f3490e3b764b537a19bf9a62632d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work fixed five issues with kept voice dictation recordings on a Mac: changing your microphone in Settings or the
session bar leaves stopped recordings idle so only a kept recording's own microphone menu or **Continue** starts
recording again; double-clicking **Discard**, **Continue**, or **Send** on a kept recording bar (or **Discard** or
**Send** on a kept-recording banner notice) ignores the second click so another recording sliding into that spot is
spared, while **Dismiss** on kept-recording notices was renamed to **Hide notice** and visually separated from
**Discard**; failing to save audio to disk shows and announces an amber warning right away while keeping the audio in
memory to send, and after restarting Farhelm warns plainly whenever a crash or failed write may have left part of a
recording missing; quitting Farhelm finishes pending local deletions and cancelled continuations within the app's brief
quit window without waiting on network uploads so deleted speech does not come back; and pressing **Cancel** or Escape
while continuing a kept recording drops only the newly recorded part and restores the earlier recording. Two follow-up
questions came out of reviewing these changes:

1. **Double-clicking Continue on a kept recording can hit the live recording's Send button and send speech before you
   add anything:** The live recording bar's own **Send** button does not ignore the second click of a double-click. When
   you click **Continue** on a kept recording, the live recording bar replaces the kept bar right away. At common window
   widths (740 to 840 pixels while the microphone is opening, and 860 to 960 pixels while listening), the live **Send**
   button lands in the same spot where **Continue** was. If you double-click **Continue** at one of those widths, the
   first click starts continuing the recording and the second click can hit **Send**, uploading and sending your
   unfinished recording to the agent immediately before you say anything new. Should Farhelm leave this behavior as it
   is, fix it so the live recording's **Send** button also ignores the second click of a double-click while keeping a
   single deliberate click working immediately, or set it aside to revisit later?
2. **Anything else needed after these kept-recording fixes:** Beyond item 1, does anything else in these changes need a
   fix, follow-up, or decision?

## As the user

1. My microphone disconnects halfway through dictating a prompt on my Mac, leaving my speech in a kept-recording bar
   with **Discard**, a microphone menu, **Continue**, and **Send**. I come back and double-click **Continue** out of
   habit, meaning to finish my thought. Instead of starting to record again, Farhelm immediately sends my unfinished
   prompt to the agent, which starts acting on it before I can add what I meant to say. I cannot take it back.
2. My microphone fails mid-dictation, leaving a kept recording on screen. I pick a different microphone from that
   recording's microphone menu. Nothing seems to happen right away while the microphone choice is still saving, so I
   click **Continue** myself, then change my mind and press **Cancel** to finish later. I expect the microphone to stay
   off. Instead, moments later the earlier microphone choice finishes saving and Farhelm reopens the microphone and
   starts recording on its own after I cancelled. Otherwise, kept recordings work as expected: changing microphones in
   Settings or the session bar leaves stopped recordings idle, warnings appear when audio may be incomplete, cancelling
   a continuation keeps my earlier speech, and quitting finishes local deletions.

## Decision

1. **Double-clicking Continue on a kept recording can hit the live recording's Send button — confident:** Fix this so
   the live recording bar's **Send** button also ignores the second click of a double-click, while keeping a single
   deliberate click on **Send** working immediately. Leaving this behavior unchanged and setting it aside to revisit
   later were turned down unanimously because clicking **Continue** means you are not finished speaking, sending
   unfinished speech to an agent cannot be undone, and the button overlap was confirmed at common window widths with a
   tiny, zero-downside fix. (Two members noted as an optional extra that applying the same double-click protection to
   the live **Cancel** button beside **Send** would prevent a double-click on **Continue** from immediately closing the
   microphone and bouncing back to the kept bar at adjacent widths, though it is not required because no speech is lost
   or sent there.)
   - _Limits:_ If you click **Continue**, immediately change your mind within double-click speed, and deliberately click
     **Send** in the same spot, you will need one more click to send (necessary, because Farhelm cannot distinguish a
     deliberate rapid second click from a habit double-click, and the recording stays ready to send). A slower second
     click still sends immediately (necessary). At adjacent window widths where the live **Cancel** button lands under
     **Continue**, double-clicking **Continue** can still close the microphone and return to the kept bar if the
     optional guard on live **Cancel** is omitted; this limit is avoidable and small because no speech is lost or sent.
2. **Anything else needed after these kept-recording fixes — tentative:** Recommendation (two of three members):
   schedule a small follow-up so starting a continuation, cancelling it, sending, or discarding a kept recording cancels
   any pending request from that recording's microphone menu to start recording automatically once the microphone choice
   finishes saving, while still letting the microphone preference finish saving. Leaving this unfixed (favored by the
   third member) was turned down by the majority because turning the microphone back on right after you explicitly
   pressed **Cancel** undermines trust in dictation and can capture audio you did not expect, even though the live
   recording bar appears visibly and nothing is sent without **Send**. The dissenting member considered that timing
   sequence too rare (needing a slow preference save right during **Continue** followed by **Cancel**) and too visible
   to warrant extra tracking. No other follow-ups are needed: the remaining quit-time and disk-failure edges were
   accepted earlier, and website documentation updates are already scheduled separately.
   - _Limits:_ If this follow-up is skipped, picking a new microphone from a kept recording's menu during a slow save,
     then clicking **Continue** and **Cancel**, can reopen the microphone right after you cancelled; this limit is
     avoidable, and the majority considers it worth fixing while the dissenting member considers it small because it
     needs a slow save during two quick clicks, shows visibly on screen, and never sends speech on its own. Separately,
     three small limits remain from earlier decisions: if a deletion or cancelled continuation fails or runs past the
     app's brief quit window (a fifth of a second) on a slow or failing disk, Farhelm logs it without alerting you and
     the recording can reappear at the next start (necessary given the app's short quit time limit without a broader
     redesign to save cancellations permanently before quitting, and small on healthy disks because nothing is lost and
     you can discard it again); if a disk write failed only during newly recorded audio that you then cancelled, the
     intact earlier recording still carries the cautious warning that part may be missing after restart (avoidable with
     finer failure tracking, and small because it only follows a real disk error and errs on the safe side); and the
     website guide lags until the next documentation update (avoidable, small).

## Why

1. **Double-click protection on live Send:** Clicking **Continue** expresses intent to say more, and sending an
   unfinished voice prompt to an agent cannot be undone and breaks the reviewed rule that nothing unsent is ever sent by
   itself (`product-council/decisions/2026-12-24-interrupted-dictation.md`, `2026-12-26-dictation-time-limit.md`). At
   planning, the guard was limited to the five kept-recording buttons before button overlap was known, while asking to
   measure whether **Continue** and live **Send** overlap. Layout measurements now confirm overlap at 740–840 px while
   opening and 860–960 px while listening, and `voice-send` in `crates/gui/farhelm-gui/src/voice/overlay.rs` already
   accepts clicks while opening because a continuation carries kept audio. Under the reviewed stray-input principle
   (`2026-12-24-stray-clicks-and-keys.md`), a concrete input race with irreversible consequences should be fixed unless
   the fix is complex. Adding `.first_click_only(true)` to `voice-send` (plus a regression test covering opening and
   listening, and updating `R-3J7J9` and `R-6V6DF`) is a one-line change with no timer, confirmation, or delay on normal
   clicks. (Optionally adding `.first_click_only(true)` to `voice-cancel` also prevents a harmless bounce back to the
   kept bar at adjacent widths.)
2. **In-flight Mic-menu auto-continue race after Continue + Cancel:** The five landed commits (`#6813`, `#6819`,
   `#6829`, `#6835`, `#6840`) otherwise satisfy the planned requirements cleanly: background-thread writer draining with
   `pending_removals` and `deleted` tracking keeps Quit within the 200 ms GPUI cap without waiting on uploads,
   `Change::Revert` truncates samples before writing the restored description, stale website docs are recorded in
   `website/docs-notes.d/voice-recordings-are-kept.md`, and none of the commits touched macOS-native audio capture code.
   However, `#6840` changed **Cancel** during a continuation from deleting the recording to reverting it while keeping
   the same `RecordingId` and restoring its original `Stopped::Microphone` reason. In
   `crates/gui/farhelm-gui/src/voice/controller.rs` (lines 718–748), an async microphone-preference save triggered from
   a kept recording's Mic menu calls `controller::switch(uid, Some(id), cx)` when it finishes. If the user clicks
   **Continue** and then **Cancel** while that save is still in flight, `idle` is true and `recordings::stopped(id, cx)`
   still has `reason.microphone() == true`, so `reopen(id, uid, cx)` reopens the microphone unasked. Members B and C
   concluded that unrequested microphone capture right after **Cancel** breaks user trust (Principle 9) and is cheap to
   fix: tag each stopped state with a per-recording generation incremented on `resume`/`keep`/`revert` so
   `controller::switch` only auto-reopens if the original stopped state is still current, and cover it with an automated
   test delivering the delayed save after **Cancel**. Member A accepted the bug is real but argued that the in-process
   preference save normally finishes faster than two clicks, the recording bar is visible, and nothing is sent without
   **Send**, making extra state unnecessary for such a rare timing window.

## Where the members differed

- **Q1 (confident, 3–0 for Option B):** All three members agreed confidently in round 1 that live **Send** should also
  ignore the second click of a double-click (Option B). Members A and C also mentioned as an optional extra that adding
  the same guard to live **Cancel** avoids a harmless flicker back to the kept bar at adjacent widths.
- **Q2 (tentative, 2–1 favoring Option B):** In round 1, A and C chose Option A (confident: nothing else needed beyond
  Q1), while B chose Option B (confident, flagging an avoidable limit) after finding the delayed Mic-menu
  preference-save race in `voice/controller.rs` after **Continue** + **Cancel**. In round 2, after the chair verified
  that race in `controller.rs:718-748`, C moved to Option B (confident) and joined B in recommending a small follow-up
  that invalidates pending auto-continue requests whenever a kept recording leaves its stopped state. A held Option A
  (confident), accepting B's facts and adding the race to its limits, but judging it too rare and visible to warrant
  extra state. The best argument against Option B is that triggering the race requires a slow in-process preference save
  during **Continue** followed by **Cancel**, and if it happened the live recording bar would appear visibly and send
  nothing without **Send**.

## Members' answers

### Q1: A, first answer

#### As the user

My microphone dropped halfway through a prompt. I come back, see my kept speech and double-click Continue out of habit.
I expect to start talking again. Instead, half a prompt goes to the agent, which starts working on it. I would notice, I
would be annoyed, and I couldn't take it back.

#### Decision

The live recording's Send should ignore the second click of a double-click, as the kept recording's buttons already do.
One deliberate click on Send still works at once.

#### Why

The user pressed Continue, which means "I'm not finished". Sending does the opposite, against the reviewed decision that
nothing is sent without a deliberate Send. Double-clicking is an ordinary habit, and the overlap was measured at common
widths.

The fix is one existing button setting, a test and a correction to the written rule. The planning choice to leave this
button out came before anyone knew the buttons overlap.

The same change should cover the live Cancel button beside Send. If a second click lands there, the microphone closes
again and Continue seems to do nothing. I didn't find a measurement of that overlap. No speech is lost in that case, so
it's optional.

#### What the user would still run into

None. A slower second click counts as a separate click on a button already on screen.

#### Doubts

The measurement compared button positions and didn't complete an upload. The code sends on that click even while the
microphone is still opening, so I believe the problem is real.

Option: B Confidence: confident Limits: none

### Q1: B, first answer

#### As the user

My headset disconnected halfway through explaining a problem. I double-click Continue out of habit, intending to add an
important qualification. Instead, the agent gets the unfinished instruction and may already be acting on it.

I would be particularly unhappy if the recording contained something I intended to correct before sending.

#### Decision

Protect the live recording’s Send button against the second click of a double-click. A single deliberate click should
still send immediately.

#### Why

Continue expresses an intention to say more. Sending the recording is almost the opposite of what I asked for.

The measured overlap makes this a concrete problem at ordinary window sizes. Although the measurement didn't exercise an
actual upload, the live Send handler accepts the second click, and a continuation already has audio available to send.

The maintainer previously accepted the five-button boundary while asking whether the overlap existed. We now have that
answer. The maintainer’s subsequent decisions about stray clicks and requiring deliberate Send also support extending
the protection.

The existing button mechanism handles this without a timer, another confirmation or any delay to normal sending. Cover
both microphone opening and listening in the regression test.

#### What the user would still run into

Someone who immediately changes their mind after Continue and deliberately clicks Send in the same spot within
double-click speed will need another click. Farhelm cannot distinguish those two intentions from the clicks alone. The
recording remains available.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

On a Mac, my voice dictation was interrupted—say my headset cut out or I switched sessions—leaving a kept-recording bar
with Discard, Mic, Continue, and Send. I click Continue to finish my thought, and out of habit (or a twitchy click) I
double-click it. The live recording bar immediately replaces the kept bar in the same spot, and at ordinary window
widths the live Send button lands right under my pointer. My second click hits Send and immediately uploads and sends my
half-finished speech to the agent before I add a word. I would care: I explicitly chose to keep talking, not to send an
unfinished prompt.

#### Decision

Make the live recording bar's Send button also ignore the second click of a double-click, while keeping a single
deliberate click on Send working immediately.

#### Why

Sending an unfinished voice prompt to an agent cannot be undone and breaks the settled rule that nothing unsent is ever
sent by itself. At planning, live Send was left out before overlap was confirmed while asking to measure it;
measurements now confirm overlap at common window widths (740–840 px while opening, 860–960 px while listening). By the
maintainer's stray-input principle, an input race with real consequences should be fixed unless the fix is complex. Here
it is a one-line `.first_click_only(true)` on `voice-send` in `voice/overlay.rs` (plus a test and spec update to
`R-3J7J9` and `R-6V6DF`), with zero downside because nobody needs a double-click to press live Send.

#### What the user would still run into

- A slower second click (outside double-click speed) on live Send still sends immediately. This is necessary, because
  Farhelm cannot distinguish it from a deliberate Send.
- At adjacent window widths where live Cancel sits under Continue, double-clicking Continue can hit Cancel and
  immediately revert back to the kept bar without losing or sending speech. Adding `.first_click_only(true)` to
  `voice-cancel` too would prevent that flicker; because nothing is lost or sent, it is small.

#### Doubts

The button overlap was measured in Linux layout tests rather than on a Mac, though the one-line guard has no downside
regardless of slight platform font differences.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I dictate, get interrupted, and come back to continue, cancel, discard or send. I want my speech safe, buttons that mean
what they say, and a warning if something is missing. These changes give me that. If I change my mind after Continue,
Cancel now returns what I had, where before it threw everything away.

#### Decision

Nothing else is needed beyond Q1.

#### Why

I read the plan's report and the code for cancelling a continuation, deleting on Quit, and the kept and live recording
bars. I found no new problem:

- Cancel restores the earlier audio, its stop reason and any copy already on the host. It also works after switching
  microphones.
- Quit waits only for deletions and restores, never for uploads.
- A deleted recording can't be recreated by an older queued write.

The rest was accepted at planning or has an owner. The outdated website page has a note for the next docs refresh. A
manual Mac session isn't justified, since the changed code is shared and has automated tests.

#### What the user would still run into

- If a deletion fails or takes over 200 ms while quitting, a discarded recording can come back at the next start. The
  app's toolkit sets that time limit. It takes a slow or failing disk, nothing is lost, and the user can discard it
  again.
- After a disk failure during audio that was then cancelled, Farhelm may warn that an intact recording could be
  incomplete. That is rare and errs on the safe side.

#### Doubts

I read the main code paths, not every line or test of the five changes.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

My microphone failed, so I pick another from the recording's Mic menu. Normally recording resumes almost at once. For
B's case, the saved choice would have to hang while I press Continue and then Cancel. The microphone would then come
back on after I'd cancelled. I'd be puzzled, but I'd see the recording bar return, and I'd press Cancel again.

#### Decision

Nothing else is needed beyond Q1.

#### Why

B's sequence is real, and I missed it. It needs three things in a row: a microphone failure, a stalled save, and both
Continue and Cancel during that stall.

The part of Farhelm that saves the choice runs inside the same app, so the save normally finishes faster than two
clicks. The user did ask for the microphone moments earlier, the recording bar shows it's on, and nothing is sent
without Send. That makes it a rare problem with a small, visible consequence.

A fix would have to track separate attempts to continue the same recording. That is modest work, but it adds state for a
case I don't expect people to meet.

#### What the user would still run into

- In that rare sequence, the microphone can reopen after Cancel. Tracking each attempt would remove it. A typical user
  wouldn't run into it.
- After a slow or failed deletion at Quit, a discarded recording can come back. The toolkit limits the time available,
  and the user can discard it again.
- After a disk failure during cancelled audio, an intact recording may carry a cautious warning.

#### Doubts

An unwanted microphone is more sensitive than most glitches. If saves turn out to stall in practice, I'd fix it.

#### What changed

I accept B's facts and have added the limit. B's best argument is that unrequested capture deserves fixing even when
rare. I'd agree if it were hidden or could send speech, but it is visible and sends nothing.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

My microphone fails. I choose another one from the recording’s Mic menu. Nothing seems to happen immediately, so I press
Continue myself, then Cancel because I decide to finish later.

I expect the microphone to stay off. Discovering that it started listening again after I cancelled would undermine my
trust in dictation.

#### Decision

Make Cancel and Escape revoke any outstanding request to resume that recording through its Mic menu. The microphone
preference can still finish saving.

#### Why

The five changes otherwise address the intended problems well. There is a remaining interaction between microphone
selection and cancellation.

The microphone menu remembers the recording’s identity until the preference save completes. Meanwhile Continue remains
available. Cancelling that continuation restores the original microphone-failure reason and the same recording identity.
A delayed successful save can consequently pass every check in `controller::switch` and reopen the microphone.

The recording identity distinguishes different recordings, but cannot distinguish separate attempts to continue the same
one. Associate the pending request with the particular stopped state the user saw and invalidate it when that state
ends. Exercise the delayed reply after Continue and Cancel in an automated test.

This requires a delayed save and a particular sequence of actions. Unrequested microphone capture warrants fixing even
with those conditions.

#### What the user would still run into

The accepted disk-failure and Quit limitations remain. A failed or timed-out removal can bring back cancelled speech,
and a failed save can leave speech missing after restart. Stronger guarantees would require durable recovery work beyond
the current shutdown arrangement. The cautious warning can also survive cancellation of the only affected audio.

#### Doubts

I traced the delayed-save sequence in the code without reproducing it. I don't know how often a save takes long enough
for this sequence.

Option: B Confidence: confident Limits: avoidable

### Q2: B, final answer

#### As the user

My microphone fails. I choose another one from the recording’s Mic menu. Nothing happens immediately, so I press
Continue myself. Then I change my mind and press Cancel.

I expect the microphone to stay off. I might already be talking to someone else when Farhelm starts listening again.

#### Decision

Cancel and Escape must override any outstanding request to resume that recording. The microphone preference can still
finish saving.

#### Why

Cancellation is the latest and clearest expression of intent. An earlier microphone choice cannot justify starting
another recording afterward.

The delayed save remembers which recording the choice concerned. Cancel restores that same recording and its original
microphone-failure reason, making it eligible for automatic continuation again.

Associate the pending request with the particular interruption it was intended to resolve. Once another continuation
starts, that request loses permission to reopen the microphone. Add an automated regression test that delivers the save
reply after Cancel.

This requires unusual timing, but unintended microphone capture warrants a straightforward fix.

#### What the user would still run into

The existing Quit deadline can leave cancelled speech on disk if cleanup fails or takes too long. Stronger protection
would require recording the cancellation durably before Quit. A failed write during cancelled speech can also leave an
unnecessary warning, which finer tracking could prevent. Both limitations were explicitly accepted at planning and
require a storage problem or delayed cleanup.

#### Doubts

The frequency of delayed microphone saves is unknown.

#### What changed

A and C correctly describe the normal cancellation and storage paths. Neither addresses the outstanding preference save,
which can undo the user's cancellation even when every disk operation succeeds. The chair’s verification strengthens my
original recommendation.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

With these five follow-ups in place, kept voice recordings behave predictably on a Mac: changing microphones in Settings
or the session bar leaves stopped recordings idle, Hide notice is clearly distinct from Discard, double-clicking kept
buttons stays safe (once Q1 is fixed), disk-save failures warn right away and missing audio is called out clearly after
a restart, quitting right after Discard or Send doesn't bring old speech back, and cancelling after Continue restores my
earlier recording intact.

#### Decision

Nothing else needs to happen beyond Q1.

#### Why

All five changes match the settled requirements cleanly. In `voice/recordings.rs`, moving the writer loop to the
background executor with `pending_removals` and `deleted` tracking ensures immediate Quit drains deletions and
continuation reverts in order without waiting on uploads or trailing saves, and `Change::Revert` truncates samples
before writing the restored description. The remaining edges were already settled or handled: GPUI's 200 ms quit limit
and log-only cleanup failure were accepted at planning; keeping the cautious missing-audio warning when a write failed
only during cancelled audio was accepted (`R-DCCV6`); the lagging website page is already recorded in
`website/docs-notes.d/voice-recordings-are-kept.md` for the next docs refresh; and none of the five commits touched
macOS-native audio capture code, so a dedicated manual Mac test is unwarranted under Principle 15 (separate Mac capture
verification remains in `TODO.md`).

#### What the user would still run into

- If a deletion or revert fails or exceeds the 200 ms quit window on a slow or failing disk, Quit gives no alert and the
  recording can reappear at next start. Waiting indefinitely would stall Quit and exceeds GPUI's quit cap; on a healthy
  local disk this is small.
- If a disk write failed only during audio later cancelled after Continue, the intact earlier take still warns after
  restart that part may be missing. Tracking failures per continuation range would avoid it, but it only happens after a
  real disk failure, so it is small.
- Website docs lag until the next docs refresh (small).

#### Doubts

The macOS session-bar microphone menu was verified through the shared picker code path on Linux rather than live on
macOS.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

My microphone drops mid-dictation, leaving a kept recording on screen. I open its Mic menu and pick another microphone.
While that choice is still saving, I click Continue myself, then change my mind and press Cancel so I can finish later.
Expecting the microphone to stay off, I instead find Farhelm opening the microphone and listening again moments later
when the earlier microphone save finishes. Unrequested recording right after I pressed Cancel would seriously undermine
my trust in dictation.

#### Decision

Schedule a follow-up so cancelling (or otherwise leaving) a kept recording's stopped state invalidates any in-flight
Mic-menu request to auto-continue that recording, while still letting the microphone preference finish saving.

#### Why

Member B found a real race introduced by PR 5 (`#6840`). Previously, Cancel deleted the recording, so a delayed
preference save from `voice/overlay.rs` calling `controller::switch(uid, Some(id), cx)` found nothing to reopen. Now
`recordings::revert` preserves the same `RecordingId` and restores the original `Stopped::Microphone` reason, so when
the delayed save completes after Continue → Cancel, `idle` is true and `reason.microphone()` is true, causing `reopen`
to open the microphone unasked (`voice/controller.rs`).

Although this needs a slow save during Continue → Cancel, opening a user's microphone right after Cancel is a
trust-breaking defect (Principle 9). The fix is small: tag each stopped state with a per-recording generation
incremented on `resume`/`keep`/`revert` and have `controller::switch` continue only if that exact stopped state is still
current, plus an automated test.

#### What the user would still run into

- On a slow or failing disk during Quit, a deletion or revert exceeding GPUI's 200 ms quit cap can reappear at next
  start without a closing alert (small).
- If a write failed only during audio later cancelled after Continue, the intact earlier recording still carries the
  cautious "may be missing" warning after restart (small).
- Website docs lag until the next docs refresh (small).

#### Doubts

None on the bug itself; the frequency of slow preference saves in real use is unknown, but the fix is tiny enough to be
clearly worth doing.

#### What changed

Changed from Option A to Option B (`Limits: small` once this fix lands). I had missed how PR 5's `revert` keeping both
`RecordingId` and `Stopped::Microphone` interacts with an in-flight Mic-menu save; verifying `voice/controller.rs`
confirmed Member B's race cleanly.

Option: B Confidence: confident Limits: small
