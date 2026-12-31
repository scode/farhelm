# Should hiding a saved recording notice also hide a new failure?

- Outcome: confident
- Reserved: yes, loss of unsaved speech
- Asked by: landed-plan review of protect-dictated-speech
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

If a recording save fails during a click on Hide notice, should the release dismiss the new warning? Does the rest of
dictation recovery need more work?

## As the user

I switch sessions and hide a notice saying my speech was saved. Before I let go it changes to say quitting will lose the
recording. If I miss that warning I may quit without sending it.

## Decision

Hide notice (confident). Change — A click begun while the recording looked saved can hide a new failure. Require a fresh
press after the warning appears, keeping keyboard focus on Hide notice. Close the existing feedback item with the fix.
You can still hide the warning deliberately and lose unsaved speech on Quit.

Other dictation recovery (confident). Leave as landed — no follow-up. Quitting before saving catches up can lose recent
speech. Startup can briefly overstate what’s saved. A delayed microphone reply can give a false timeout even when audio
survived. These uncommon limits could be reduced with extra tracking or waiting.

## Why

Losing minutes of speech outweighs repeating one click. Checking what was visible when the press began and whether it is
still true preserves keyboard focus without adding another warning.

## Where the members differed

A initially considered this too rare. The existing way to reject a stale click without moving focus persuaded A.
Everyone left the remaining recovery limits alone.

## Members' answers

### Q4: A, first answer

#### As the user

I switch sessions during a dictation, and a notice says the recording is saved. I press Hide notice. For this to go
wrong, the disk has to fail in the fraction of a second while my finger is down. The notice would change to "not saved"
and vanish as I let go. I'd care if I then quit and lost the recording, but I can't picture this happening to a real
person.

#### Decision

Leave it. Hide notice keeps working as it does now, and a save that fails after you've hidden the notice still brings it
back.

#### Why

It needs a disk failure and a mouse press to overlap almost exactly, and then the user has to quit without going back to
that session. Audio is written about every tenth of a second while you speak, so a full disk normally shows up during
the recording. Little is left to write once the notice appears.

The maintainer recently turned down a similar held-button case for dictation as "extremely unlikely and rare, not worth
it".

The stated tradeoff isn't real, though. Farhelm could ignore the old press and keep the keyboard where it is, because a
button can keep its focus when its identity changes. That would be a small change plus a test. It still isn't worth it
for this.

A queued review finding, `recording-hide-before-failure.md`, describes the same case and should be dropped with this
decision.

#### What the user would still run into

- In that instant, the warning can be hidden unread, and quitting then loses the recording. This is avoidable with the
  change above. I call it small because of how rarely it could happen, not because the speech is unimportant. The
  session's own recording bar still shows the warning.

#### Doubts

A very slow or stalled disk could report the failure later than usual, which makes the overlap slightly more likely.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I click Hide notice on a recording that Farhelm says is saved. As I click, saving fails and the message changes to a
warning. Letting go hides it. I'd almost certainly never meet this, but if I did, I could quit and lose several minutes
of speech without having had a chance to read the warning.

#### Decision

A click that began while the notice said "saved" should not hide the warning that replaces it. The keyboard stays where
it is, and a new click hides the warning.

#### Why

Agreeing to hide "your recording is saved" isn't agreeing to hide "you will lose it".

The timing is still very unlikely. The last writes are queued at about the time the notice appears, so the disk would
have to stall and then fail during the click. That alone would be a reason to leave it.

But Farhelm already has a shared way to ignore a press that began before something changed. It keeps the button and its
focus, so the executor's tradeoff goes away. Hiding should also check that the recording is still saved, in case the
failure hasn't reached the screen yet.

For the queue, fix `recording-hide-before-failure.md` as a small standalone fix and remove the entry in the same change.
It doesn't need a plan. If it turns out to need new machinery, drop it instead.

#### What the user would still run into

- If saving fails during the click, I have to click again. This is necessary, because the first click came before the
  warning.
- I can still hide the warning on purpose and then quit. That's my choice.

#### Doubts

The benefit is tiny. The case depends on the fix staying small.

#### What changed

I had relied on the held Cancel case the maintainer dropped. Its consequences were judged minimal, and here the only
warning about losing speech can disappear. The Settings switch decision is closer. Its timing was also very unlikely,
and the maintainer said users shouldn't have to watch for such races unless the fix is "exceedingly complex". The
existing press check shows that it isn't.

Option: B Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I switch sessions while dictating. Farhelm says my recording is saved, so I press Hide notice. While my mouse button is
down, the message changes to say quitting will lose the recording. I release the button and the warning disappears.

I might quit that evening believing the recording will be there tomorrow. I never chose to hide that warning.

#### Decision

Require a fresh press after the failed-save warning appears. Keep keyboard focus on Hide notice if it was there, and let
me deliberately hide the warning afterward.

#### Why

The two messages call for different decisions. Hiding reassurance shouldn't count as acknowledging possible loss of
work.

The timing requires a delayed failure during a click, but Farhelm already handles this kind of change for Settings
switches. Its shared `ActionFrame` and `shown_before_press` mechanism can distinguish a press begun before the warning
appeared without replacing the button's focus handle.

Also check that the displayed save status still matches the recording when dismissing it. That covers failure before the
changed notice has even been drawn. Unrelated redraws and changes to the session title shouldn't invalidate the press.

The later fix for dismissing replacement microphone messages protects a different button.

#### What the user would still run into

If saving fails during my click, I have to press again. That's necessary because the original press predates the
information I need to decide.

I can still knowingly hide the warning and subsequently quit without saving the audio. That preserves the explicit
choice to hide it.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I've switched sessions after dictating several minutes of instructions. Farhelm tells me the recording is saved. I press
Hide notice, saving fails, and releasing the button removes the new warning before I've read it.

I might quit later believing I can finish the recording tomorrow.

#### Decision

Require a fresh press after the failed-save warning appears, keeping keyboard focus on Hide notice. Let me hide the
warning deliberately afterward.

#### Why

The failure must overlap a click, which makes this uncommon. But the original notice specifically reassured me that my
work was safe. I have no reason to revisit that session before quitting.

The existing `ActionFrame` and `shown_before_press` mechanism can check whether the displayed save status preceded the
press while preserving the button's identity and focus. Also compare the displayed status with the current recording
when dismissing, covering failure before redraw. No separate warning or timer is needed.

Accept `review_feedback_queue/recording-hide-before-failure.md` for correction and close it with that fix. Its proposed
button identity change is unnecessary.

#### What the user would still run into

A click spanning the failure does nothing. I have to press again after the warning appears. That's necessary because my
original press concerned different information.

Farhelm cannot know whether I actually read the warning before a fresh press. It should respect that press without
imposing a delay.

#### Doubts

None.

#### What changed

A makes a persuasive case that actual loss requires unusual timing. The maintainer's rejected live-button case, however,
required multiple failures and unusual user behavior. Here an ordinary click overlaps one failure, and an existing
mechanism removes the risk without sacrificing keyboard focus.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I dictated a five-minute prompt, switched to another session, and see the notice telling me my recording is saved on
this computer. Satisfied it's safe, I click Hide notice. Between pressing the mouse button down and releasing it, saving
fails and the notice changes to warn that quitting will lose the recording. Releasing the button immediately hides that
warning before I can read it—and because save failure is reported only once, nothing ever brings it back. I later quit
or restart Farhelm for an update and lose five minutes of speech.

#### Decision

Require a fresh click or key press to hide the recording notice after saving fails, ignoring any press that began while
the notice still claimed the recording was saved, without moving keyboard focus off Hide notice.

#### Why

Even though a save failing during a single click is rare, losing the only warning for an unsaved recording can destroy
minutes of irreplaceable speech. The maintainer's precedent on settings switches (`2026-12-23`) and stray clicks
(`2026-12-24`) is clear: users should not have to watch out for mid-click state changes unless the fix is complex.

The executor's worry about moving keyboard focus assumed changing the button's element ID. Farhelm already has a
focus-preserving primitive for this exact race: `ActionFrame::shown_before_press` (used by
`settings/configured.rs::presented_switch` and `prompt.rs`). Keying an `ActionFrame` on `voice-notice-dismiss-{id}` for
`kept.saved` in `voice/notice.rs` and checking `recording.saved == expected_saved` in `recordings::dismiss` keeps the
button's ID and keyboard focus untouched, ignores presses started before the failure was drawn, ignores releases on
stale frames, and leaves unrelated redraws unaffected—in roughly a dozen lines plus one test (clearing
`review_feedback_queue/recording-hide-before-failure.md`).

#### What the user would still run into

- If saving fails mid-click, releasing Hide notice does nothing and the user must click once more after seeing the
  warning. Necessary—that is the safeguard.
- A fresh click right after the warning draws still hides it even if the user didn't pause to read. Necessary unless
  Farhelm adds an artificial pause to Hide notice.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: C, final answer

#### As the user

I dictate a prompt, switch sessions, and see a notice saying my recording is saved on this computer. Satisfied it's
safe, I click Hide notice. While my mouse button is going down, saving fails and the notice changes to warn that
quitting will lose the recording. Releasing the button immediately hides that warning unread—and because save failure is
reported only once, nothing ever brings it back. I later quit or restart Farhelm and lose minutes of speech.

#### Decision

Require a fresh click or key press to hide the recording notice after saving fails, ignoring any press begun while the
notice still said the recording was saved, without moving keyboard focus off Hide notice. Resolve and remove the queued
review finding in the same change.

#### Why

Member A's strongest point is rarity, citing `2026-12-28-held-cancel-voice-recording.md`. That case differed sharply: it
required four events in one frame plus dictating new sentences while holding Cancel, and the earlier recording still
survived. Here an ordinary click right after switching sessions—when the final stop description write runs—can
permanently hide the sole warning and lose an entire recording on quit.

This matches the maintainer's `2026-12-23-switch-changes-while-pressed.md` precedent: users shouldn't have to watch out
for mid-click state changes unless fixing them is complex. Farhelm already has the focus-preserving primitive:
`ActionFrame::shown_before_press` (used by `presented_switch` and `prompt.rs`). Keying an `ActionFrame` on
`voice-notice-dismiss-{id}` for `kept.saved` in `voice/notice.rs` and checking `recording.saved == expected_saved` in
`recordings::dismiss` keeps the element ID and keyboard focus intact, covers both pre-draw and post-draw failures,
ignores unrelated redraws, takes roughly a dozen lines plus a test, and closes
`review_feedback_queue/recording-hide-before-failure.md`.

#### What the user would still run into

- If saving fails mid-click, releasing Hide notice does nothing and the user must click once more after seeing the
  warning. Necessary—that is the safeguard.
- A fresh click right after the warning draws still hides it even if the user didn't pause to read. Necessary unless
  Farhelm adds an artificial pause to Hide notice.

#### Doubts

None.

#### What changed

Held Option B and specified resolving and removing `review_feedback_queue/recording-hide-before-failure.md` in the same
fix. Answered Member A's rarity objection by distinguishing this ordinary-click, full-recording-loss race from
`held-cancel-voice-recording` and aligning it with the maintainer's `switch-changes-while-pressed` precedent.

Option: B Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I dictate, get pulled into another session, come back, and my words are there. Discard deletes the recording I'm looking
at. If saving fails, I'm told. That's what I need. I don't see an everyday situation where this change leaves me stuck.

#### Decision

No other work on this plan.

#### Why

It covers the ordinary ways of losing speech, and later dictation changes built on it without undoing it. They keep
microphone errors on screen, warn when a minute is left, and keep displaced recordings on the bar.

The leftovers are minor:

- After Send, Farhelm can wrongly say the microphone didn't close in time. The recording is kept and can be sent again.
- Two docs pages call the local copy a WAV file. That makes no practical difference to a user, and a docs refresh can
  correct it.
- Two unusual timing cases have no test of their own. They use the same handling as the tested switch.

Other dictation findings are in the review queue. They should be judged there, not added to this plan.

#### What the user would still run into

- Quitting or crashing can lose the last moment of speech. Some of this is necessary, because audio that hasn't reached
  the disk can't survive a crash.
- Right after startup, a new recording can say it's saved while older ones are still loading. Quitting then would lose
  it. This is avoidable, but it's estimated to last well under a second, and the maintainer decided on 2026-12-28 not to
  fix it.
- The wrong microphone message and the Hide notice case from Q4. Both are avoidable, and few people would ever see them.

#### Doubts

Someone with many long undelivered recordings on a slow disk could have a longer startup gap. Nobody has measured it.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I switch away while dictating, come back, and my words are there. Discard deletes the recording I can see, and I'm
warned if one isn't saved. Apart from the rare click in Q4, nothing here would make me ask for more.

#### Decision

No separate work beyond Q4, and no documentation task.

#### Why

The changes do what was asked, and I found nothing in the later dictation work that undoes them.

Two guides call the local copy a WAV file, although only the uploaded copy is one. This doesn't change what a user does
or how well their speech is protected. The next routine docs refresh can correct it, without a task of its own.

The inaccurate microphone message after Send doesn't lose the recording. The untested timing cases use the same handling
as the tested one. Other dictation findings already in the review queue should be judged there.

#### What the user would still run into

- Quitting or crashing can lose the last moment of speech. Some of that is necessary, because sound that hasn't reached
  the disk can't survive a crash. Losing more when Farhelm is behind is avoidable by waiting at Quit, which the
  maintainer has deferred.
- Just after startup, a new recording can claim to be saved while older ones load. Changing the loading order or the
  message would remove this. The maintainer chose not to.
- Farhelm can wrongly say the microphone didn't close in time. Checking for a late reply first would avoid it. Few
  people would see it, and the recording is kept.

#### Doubts

Nobody has measured the startup gap with many long recordings on a slow disk.

#### What changed

My answer is the same, and all three of us agree on it. I've made clear that the guide correction is not separate work,
and Q4 is now a fix instead of an accepted limit.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I switch sessions mid-sentence, return later and find my recording waiting. An older upload fails while I'm looking at
it. I expect the recording I'm looking at to stay put, and I want to know if either recording will disappear when I
quit.

I'd also want the words I already spoke to survive a microphone problem or a reconnection.

#### Decision

Apart from Q4, leave the recording changes as landed. Correct the description of local recording storage at the next
documentation refresh.

#### Why

The important paths now collect audio already received before keeping or uploading a recording. A window reset and
microphone deadline use that same collection routine. The existing tests exercise queued audio and timeouts separately.
I wouldn't add special timing machinery solely to combine them.

The later changes also keep a recording displaced into prompt history available on its bar, explain withheld sends and
warn before the recording limit. I found no new reason to revisit the maintainer's decisions about Quit or startup.

#### What the user would still run into

Quit can lose recent speech, or more when Farhelm is behind. A new recording can look saved while older recordings are
still loading. Removing these limits would require tracking completed writes, changing startup ordering or waiting at
Quit. Losing a whole new recording at startup requires recording and quitting before recovery finishes. The maintainer
explicitly declined that work.

A delayed microphone reply can produce an inaccurate timeout explanation, and a failed description update can overstate
the risk to saved audio. More precise wording or separate tracking would help, but the recording remains available.

Two guides still describe local audio as WAV. That's the upload format. Correcting the guides is straightforward.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I switch sessions mid-dictation and later come back to finish my recording. I want the words Farhelm received to be
there, the recording I'm looking at to stay in place, and a warning if quitting could lose another recording.

The remaining issues don't prevent me from doing that in ordinary use.

#### Decision

No separate work beyond Q4. Don't schedule a documentation task for this plan.

#### Why

The later dictation changes preserve the important protections. They also keep displaced recordings available, explain
withheld sends and warn before the recording limit.

The microphone deadline and window reset collect waiting audio through the same mechanism exercised by the
session-switch tests. Separate tests requiring additional timing controls aren't warranted without evidence of a
distinct failure.

The maintainer explicitly accepted the limits on saving at Quit and declined the startup change. I found no new evidence
to reopen either decision.

#### What the user would still run into

Quitting while Farhelm is behind can lose recent speech. During startup, a new recording can appear saved before older
recordings finish loading. Tracking completed writes or changing startup and shutdown behavior could reduce those risks.
Losing a whole recording during startup requires recording and quitting within that loading period.

A delayed microphone reply can produce an inaccurate timeout explanation despite the audio being kept. More precise
wording would help.

Two guides describe local recovery files as WAV. Farhelm actually stores raw audio and creates WAV files for upload.
Routine documentation editing can correct that distinction.

#### Doubts

None.

#### What changed

I agree with A and C that the documentation discrepancy doesn't warrant separate work. My earlier suggestion meant
correcting it during an ordinary refresh, and I would leave it at that.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

Switching sessions mid-dictation keeps everything I said up to the switch. Discard always acts on the recording I'm
looking at even when an earlier upload fails or older recordings finish loading. The bar warns me if another recording
in the session isn't saved, a hidden notice comes back when saving fails, and the chat prompt no longer claims Escape
closes a menu or cancels a turn when Escape would discard my dictation. Later dictation updates—keeping displaced
recordings on the bar, explaining withheld sends, naming the default microphone, and warning in the final minute—work
cleanly alongside these changes.

#### Decision

No other work beyond Q4.

#### Why

Inspecting the landed code in `voice/controller.rs`, `voice/recordings.rs`, `voice/overlay.rs`, `voice/notice.rs`, and
`direct_agent/view/prompt_strip.rs` alongside later dictation PRs (#7279, #7352, #7398, #7399) shows all five fixes
intact with no regressions.

The remaining leftovers do not warrant work:

- Losing extra queued audio on Quit when the app is behind, and briefly showing "saved" while older recordings load at
  startup, were explicitly accepted and deferred by the maintainer on 2026-12-28.
- Saying the microphone didn't close after Send requires the GUI thread to stall for the full 10-second `CLOSE_TIMEOUT`
  after the recorder already closed; even then `wait_deadline` calls `capture.collect`, zero audio is lost, and the
  restart advice is conditional.
- `wait_deadline` and `retire` call the exact same `Capture::collect` helper already tested on switches.
- Two docs pages (`security-model.md`, `work-in-a-session.mdx`) still call local temporary storage WAV instead of raw
  audio, and golden scenes use `show_listening` without a live capture; neither misleads ordinary users in the app.

#### What the user would still run into

- A 10-second GUI stall after Send can show "microphone didn't close in time" even when it did, though the speech is
  kept. Distinguishing a queued `Finished` event in `wait_deadline` would avoid that; small.
- Quitting while behind can lose more than a second of speech, and a recording made during startup loading can briefly
  claim to be saved; both avoidable and previously accepted/deferred (small).
- Two docs pages describe private local recovery files as WAV instead of raw audio; avoidable in a routine docs edit and
  small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

Switching sessions mid-dictation keeps everything I said up to the switch. Discard acts on the recording shown even when
an earlier upload fails or older recordings finish loading. The bar warns if another recording in the session isn't
saved, a hidden notice comes back when saving fails, and the chat prompt hides misleading Escape hints while dictating.
Later dictation updates build on these changes cleanly.

#### Decision

No separate work beyond Q4, including no separate documentation task.

#### Why

All five landed fixes in `voice/controller.rs`, `voice/recordings.rs`, `voice/overlay.rs`, `voice/notice.rs`, and
`direct_agent/view/prompt_strip.rs` remain intact alongside later dictation PRs (#7279, #7352, #7398, #7399).

Nothing remaining merits a separate task:

- Two docs pages (`security-model.md`, `work-in-a-session.mdx`) still call private local temporary storage WAV instead
  of raw audio. That makes no practical difference to users and should not be scheduled as its own documentation task; a
  future routine edit to those pages can adjust the wording opportunistically.
- The Quit-while-behind and startup-loading limits were explicitly accepted and deferred by the maintainer on
  2026-12-28.
- The `CLOSE_TIMEOUT` wording edge case requires a 10-second GUI stall after the recorder closed, preserves all audio
  through `capture.collect`, and gives conditional restart advice.
- `wait_deadline` and `retire` reuse the exact tested `Capture::collect` helper, and golden scenes use `show_listening`
  without a live capture. Unrelated dictation items in `review_feedback_queue/` belong to their own triage.

#### What the user would still run into

- A 10-second GUI stall after Send can show "microphone didn't close in time" even when it did, though the speech is
  kept. Distinguishing a queued `Finished` event in `wait_deadline` would avoid that; small.
- Quitting while behind can lose more than a second of speech, and a recording made during startup loading can briefly
  claim to be saved; both avoidable and previously accepted/deferred (small).
- Two docs pages describe private local recovery files as WAV instead of raw audio; avoidable in an ordinary future edit
  and small.

#### Doubts

None.

#### What changed

Held Option A alongside Members A and B, and clarified explicitly that no separate documentation task is recommended for
the two WAV storage mentions.

Option: A Confidence: confident Limits: small
