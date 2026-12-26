# Follow-ups after Mac dictation stop and send fixes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of voice-stops-and-sends
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work fixed six issues in Farhelm's unreleased Mac dictation feature: refusing Undo and Redo as dictation
shortcuts, clearing stray refusal messages immediately when typing with a lone modifier key in a shell tab, keeping
dictated prompts instead of typing them into an ended terminal session, keeping a prompt dictated before `/clear` from
auto-sending into the new conversation, stopping the wait after ten seconds while keeping your speech if macOS fails to
close the microphone after you press **Send**, and isolating microphone names and error messages so right-to-left text
cannot scramble Farhelm's sentences. Two follow-up questions came out of reviewing these changes:

1. **Kept recording from a stuck microphone still advises quitting and reopening Farhelm after you already reopened
   it:** If macOS fails to close the microphone within ten seconds after you press **Send**, Farhelm stops waiting,
   keeps what was recorded, and shows a message advising you to send the recording first if you can, then quit and
   reopen Farhelm if your Mac still shows the microphone in use. Because that exact message is stored with the kept
   recording, if you quit and reopen Farhelm before sending, the recovered recording still displays that same "quit and
   reopen Farhelm" advice even though you just restarted. Nothing is lost, and you can still send or discard the
   recording. This microphone-close hang has never been observed on macOS. Should Farhelm leave the message as it is,
   show different post-restart wording after reopening, or reword the single sentence so it works both before and after
   reopening?
2. **Anything else needed after these Mac dictation fixes:** Beyond item 1, does anything else in these changes need a
   fix, follow-up, or decision?

## As the user

1. I dictate a prompt on my Mac and press **Send**, and macOS gets stuck closing the microphone for ten seconds. Farhelm
   keeps my recording and tells me nothing was sent, and that if my Mac still shows the microphone in use I should send
   the recording first if I can, then quit and reopen Farhelm. If I send it first, I never see the message again. If I
   instead quit and reopen Farhelm before sending, my recording is still there with **Send** and **Discard** working,
   still carrying that same advice. If my Mac's microphone indicator is gone, I see the advice no longer applies and
   click **Send**; if it were somehow still on, I might wonder whether I am supposed to restart Farhelm again.
2. I finish dictating a prompt on my Mac and press **Send**, and macOS gets stuck while closing the microphone. Farhelm
   stops waiting after ten seconds and offers to send what it kept. I expect that kept recording to include every word
   Farhelm had already received from my microphone—especially the end of my last word if it was a number or a filename—
   even if audio macOS never handed over cannot be recovered. Otherwise, everything from these fixes works coherently on
   screen: shortcuts behave as expected, ended sessions and `/clear` do not swallow or misdirect prompts, and right
   after restarting a session Farhelm at worst keeps a dictated prompt for a moment until I press **Send** one more
   time.

## Decision

1. **Kept recording from a stuck microphone still advises quitting and reopening Farhelm after you already reopened it —
   tentative:** Recommendation (two of three members): leave the message as it is. Switching to separate post-restart
   wording after reopening was turned down unanimously because it adds extra saved-recording state (or fragile text
   matching) for a hang nobody has ever observed. Rewording the single stored sentence so it says "if you haven't
   reopened Farhelm since this happened" and tells you to "check that it's saved" (recommended by the third member) was
   turned down by the majority because it makes the message longer and clunkier for someone seeing it for the first
   time, and Farhelm has no "saved" badge to check (it only warns when saving fails).
   - _Limits:_ If someone ever hits this unobserved ten-second microphone-close hang and quits and reopens Farhelm
     without sending first, the recovered recording repeats the "if your Mac still shows the microphone in use, quit and
     reopen Farhelm" advice. This limit is avoidable—either by recording a separate reason so Farhelm can switch wording
     after a restart, or by qualifying the single sentence—and the majority considers it small because the hang has
     never been observed, requires quitting before sending, loses nothing, and stays conditionally phrased.
2. **Anything else needed after these Mac dictation fixes — tentative:** Recommendation (two of three members, both
   unsure): when you press **Send**, have Farhelm save the last audio it has already received from the microphone before
   waiting for macOS to close it, so that audio is kept if closing hangs rather than dropped when the ten-second wait
   times out. One of those two members specifically recommends folding this as a tiny addition into the Mac dictation
   work already scheduled rather than making it a separate piece of work. Leaving this as it is (recommended by the
   third member) was turned down by the slim majority because the audio is already in Farhelm's hands and saving it
   before closing looks very small; the third member argued the dropped tail is at most a tenth of a second on an
   unobserved hang and does not justify making a separate Mac-only audio change on its own (though it would be a trivial
   cleanup if already editing that audio handling). No other follow-ups are needed: a live manual check of dictation on
   a real Mac is already scheduled before release, the user-guide updates are already scheduled before dictation ships,
   and if a recording hits the ten-minute automatic stop and the microphone fails to close, the recording bar stays on
   screen so pressing **Send** starts the ten-second close limit.
   - _Limits:_ Even if Farhelm saves its already-received audio before closing, any final snippet macOS never delivered
     to Farhelm cannot be recovered, and Farhelm cannot force macOS to release a stuck microphone (necessary). If this
     follow-up is skipped, up to a tenth of a second of already-received audio can be lost if the unobserved ten-second
     close hang happens; this limit is avoidable, and the dissenting member treats it as small because the hang is
     unobserved and the tail is at most a tenth of a second, while the majority considers it worth keeping if the change
     is tiny. Separately, three small avoidable limits remain: right after you restart a session, the session can
     briefly still read as ended for a moment, causing a dictated prompt to be kept instead of sent until you press
     **Send** one more time; if a recording stops automatically at ten minutes and macOS gets stuck closing the
     microphone, the ten-second close timeout does not start until you press **Send** (the recording bar stays on screen
     so you are not stuck); and the user guide and live real-Mac verification await their already-scheduled updates
     before dictation ships.

## Why

1. **Stuck-microphone recovery wording:** In `crates/gui/farhelm-gui/src/voice/controller.rs`
   (`Controller::never_closed`, lines 1130–1152) and `crates/gui/farhelm-gui/src/voice/files.rs`
   (`Stopped::Microphone`), the stop message is stored as one English sentence. All three members agreed that adding a
   persisted `Stopped` variant or matching saved English prose on reload is disproportionate for a macOS hang that has
   never been observed (`product-council/PRINCIPLES.md` #8), especially since the message already leads with
   `"If your Mac still shows the microphone in use"` and tells the user to send first if they can, so nothing is lost
   and **Send** / **Discard** remain usable after reopening. Member B proposed rewriting the single stored sentence
   instead—requiring zero format or state changes—to say
   `"If your Mac still shows the microphone in use and you haven't reopened Farhelm since this happened, send the recording or check that it's saved, then quit and reopen Farhelm."`
   Members A and C rejected that rewrite because it makes the already long primary message clunkier at the moment the
   user first reads it, and C verified in `voice/overlay.rs:475` that there is no "saved" indicator to check (Farhelm
   only shows a warning when disk saving fails).
2. **Flushing already-captured audio before `queue.close()`:** All six commits (`#6477`–`#6482`) passed 6,299
   desktop/GUI tests and 23 macOS tests on a hosted Mac, the `#6482` size check was already accepted and cleared in
   `#6744`, `website/docs-notes.d/voice-recordings-are-kept.md` already records the three new limits, and `TODO.md`
   already schedules a live Mac dictation pass before release. However, in `crates/farhelm-desktop/src/voice.rs` (lines
   848–892), `record()` hands audio to the GUI every 100 ms (`HANDOVER`) and then enters `queue.close()` before
   `finish()` hands over the remaining buffered samples. If `queue.close()` hangs for ten seconds, the timeout drops the
   receiver and discards samples already sitting in Farhelm's memory. Members A and B noted that the worker can already
   hand over buffered samples without double-counting and the GUI accepts audio arriving after Send, making a pre-close
   flush look small enough to preserve user speech already captured (while leaving `R-MC1DX` untouched since macOS may
   still withhold undelivered audio). Both A and B remained unsure because the hang is unobserved and the change touches
   the macOS-only path every recording runs through; A specifically recommended folding it into existing queued
   dictation work and dropping it if it turns out to be more than a few lines. Member C held Option A because `HANDOVER`
   already limits the lost tail to at most 100 ms (~half a syllable) and `AudioQueueStop(raw, 1)` drops the final 20 ms
   CoreAudio buffer anyway, so touching macOS-only FFI code for an unobserved hang fails Principle 8 unless `voice.rs`
   is already being edited.

## Where the members differed

- **Q5 (tentative, 2–1 favoring Option A):** In round 1, A and C chose Option A (confident: leave the message as is,
  noting that separate post-restart wording adds saved state for an unobserved hang) while B chose `other` (confident:
  reword the single stored sentence with zero new saved state so it works both before and after reopening). In round 2,
  A conceded that B's idea avoids new saved state, but A and C both held Option A confidently because adding a "haven't
  reopened since" clause makes the primary message clunkier, and C verified `voice/overlay.rs:475` has no "saved"
  indicator for the user to check. B held `other` confidently, arguing that a one-sentence wording tweak is cheap enough
  to remove the ambiguity for users who cannot send before restarting. The best argument against Option A is that if the
  macOS microphone indicator were somehow still on after restarting, the current wording could make the user wonder
  whether to keep restarting Farhelm.
- **Q6 (tentative, 2–1 favoring Option B):** In round 1, A and C chose Option A (confident: nothing beyond Q5) while B
  chose Option B (unsure: flush already-captured audio samples on the Mac recorder worker before `queue.close()`,
  revisiting the approved allowance for losing the last moment). In round 2, after checking `voice.rs`, A moved to
  Option B (unsure), agreeing that samples already in Farhelm's memory are avoidably dropped—while scoping it as a tiny
  addition to already-queued dictation work rather than a standalone plan, and noting the written rule does not need
  reopening. B held Option B (unsure), and C held Option A (confident), confirming the code path but arguing that at
  most 100 ms of audio on an unobserved hang does not warrant a macOS-only FFI change (unless `voice.rs` is already open
  during the queued Mac pass). The best argument against Option B is that it modifies the Mac recording path every
  successful dictation uses to protect at most a tenth of a second during a hang that has never been observed.

## Members' answers

### Q5: A, first answer

#### As the user

I dictate a prompt and press Send, and macOS never lets go of the microphone. Farhelm says nothing was sent, that my
recording is kept, and that if my Mac still shows the microphone in use I should send it if I can, then quit and reopen.
I do that. My recording is still there with the same message. I might think "I just did that", then see that the
microphone is no longer in use and press Send. I'd be briefly puzzled at most.

#### Decision

Leave it as it is.

#### Why

The message stays true after reopening. Its advice begins with "If your Mac still shows the microphone in use", so once
the microphone is free it no longer applies. What I need to know, that nothing was sent and the recording is kept, is
still right, and Send and Discard still work.

To see this at all, macOS has to hang while closing the microphone, which nobody has observed, and I have to reopen
Farhelm before sending. That is a rare problem with a tiny consequence. The fix isn't large, but it needs either a new
kind of saved reason or rewriting saved text at startup. Both add a state to maintain for a case that may never occur.

#### What the user would still run into

After reopening, the kept recording can repeat advice already followed. Nothing fundamental requires this. Removing it
would take a separate saved reason with its own wording after a restart. A typical user would not run into it, because
the hang has never been seen, and nothing is lost if they do.

#### Doubts

If real use shows that macOS does hang here, the wording deserves another look.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

macOS doesn't let go of the microphone after I press Send. I read the message for the first time, and at that moment I
need it to be short and clear: nothing was sent, my recording is kept, send it, then restart Farhelm if the microphone
still seems to be in use. If I restart first and see the same message, I check whether the microphone is still in use,
see that it isn't, and press Send.

#### Decision

Leave the message as it is.

#### Why

Member B's idea needs no new saved state, which removes one of my earlier objections. The wording is the problem. "And
you haven't restarted Farhelm since this happened" would be read first by someone who obviously hasn't, in a message
that is already long. It makes the moment that matters worse in order to improve a later one.

The current advice is already conditional, so it stops applying once the microphone is free. The hang has never been
observed, and nothing is lost either way.

#### What the user would still run into

After reopening, the kept recording can repeat advice I've already followed. Nothing fundamental requires that. Removing
it cleanly would take a separate saved reason with its own wording after a restart. It is small because it needs a hang
nobody has seen, plus a restart before sending.

#### Doubts

If the microphone still shows as in use after a restart, the message could suggest restarting again. By then another app
is the likelier cause.

#### What changed

I no longer say that any fix needs extra saved state. The proposed sentence still doesn't improve on the current one for
most people who would see it.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

My Mac still shows the microphone in use after Send. I follow Farhelm's advice and reopen it. My recording is there, but
the message still suggests reopening Farhelm.

If the microphone indicator has gone away, I'd understand that the advice no longer applies. If it's still on, I might
start wondering whether I'm supposed to keep restarting the app.

#### Decision

Use one message that makes sense before and after reopening. Tell me nothing was sent, that my recording is available,
and that if the microphone remains in use I should quit and reopen Farhelm **once**, after sending the recording or
checking that it's saved.

#### Why

The saved reason should explain what happened. Troubleshooting advice can be phrased so that following it satisfies it.

For example, “If your Mac still shows the microphone in use and you haven't restarted Farhelm since this happened, send
the recording or check that it's saved before quitting and reopening Farhelm.”

The current implementation stores the complete sentence. Changing that sentence for future recordings requires neither a
new saved status nor recognizing old wording during recovery.

The hang has never been observed. That argues against adding recovery machinery, but a wording change is exceptionally
cheap. Checking that the recording is saved also matters when sending isn't possible.

#### What the user would still run into

Someone who already has such a recording from a development build could still see the old advice. Recognizing and
rewriting old messages would remove that minor inconvenience. Dictation is unreleased and the hang unobserved.

#### Doubts

The cited December 25 council record is marked unreviewed. I relied on the maintainer's earlier decision to preserve
interrupted speech.

Option: other Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I reopen Farhelm because my microphone appeared stuck. My recording is waiting for me, alongside the same advice to
reopen Farhelm.

If the microphone indicator is gone, I'd understand that the advice no longer applies. If it's still there, I might
wonder whether I'm supposed to keep restarting the app.

#### Decision

Change the advice to cover both situations in one sentence. Keep the explanation that nothing was sent and the recording
is available.

“If your Mac still shows the microphone in use and you haven't reopened Farhelm since this happened, send the recording
or check that it's saved, then quit and reopen Farhelm.”

#### Why

Someone unable to send immediately is precisely the person most likely to see the recovered recording. They may be
waiting for their agent or host to reconnect.

A single wording change removes the ambiguity. It also gives someone who can't send a reason to check whether quitting
would lose the recording.

The existing saved-string mechanism can stay exactly as it is. No additional recovery state, file-format change or
recognition of old English messages is necessary.

#### What the user would still run into

A recording already saved by a development build could retain the older advice. Rewriting existing messages would remove
that limitation. The feature is unreleased and nobody has observed this hang, so the benefit is negligible.

#### Doubts

None.

#### What changed

The others' strongest point is that the existing advice is already conditional. That makes the problem minor. It doesn't
justify leaving the ambiguity when the remedy is changing one sentence. I agree that adding recovery machinery would be
excessive.

Option: other Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I dictate a prompt on my Mac and press Send. In the rare event that macOS hangs for ten seconds while closing the
microphone, Farhelm stops waiting, keeps my recording, and tells me to send it first if I can, then quit and reopen
Farhelm if my Mac still shows the microphone in use. If I follow that advice, I send it first and never see it again.
Only if I instead quit and reopen Farhelm without sending first would I see that same message again on my recovered
recording. I would glance at my menu bar, see the microphone is no longer in use, notice the "if your Mac still shows
the microphone in use" wording does not apply anymore, and click Send. It might cause a brief double-take, but nothing
is lost and Send works normally.

#### Decision

Leave it as it is.

#### Why

This is a textbook Principle 8 case: a very rare scenario with a tiny consequence. The ten-second macOS microphone-close
hang has never been observed in practice, and hitting the stale text also requires quitting and reopening Farhelm before
sending—contrary to the message's own advice to send first. Even then, no speech is lost, the controls work normally,
and the conditional phrasing ("If your Mac still shows the microphone in use…") remains truthful rather than misleading.

Changing it requires either adding a new persisted `Stopped` variant to `crates/gui/farhelm-gui/src/voice/files.rs` plus
reload-time tracking so `sentence()` picks post-restart wording, or brittle string-matching of saved English prose on
reload. Neither is worth the added state and format complexity for an unobserved edge case.

#### What the user would still run into

If a user ever hits this unobserved ten-second microphone-close timeout and quits and reopens Farhelm without sending
the kept recording first, the recovered bar still displays the pre-restart "If your Mac still shows the microphone in
use…" advice. Removing this is avoidable by storing a dedicated stop kind and switching wording on reload, and small
because the hang has never been observed, requires quitting before sending, loses nothing, and stays harmlessly
conditional.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I dictate a prompt on my Mac and press Send. If macOS ever hangs for ten seconds while closing the microphone, Farhelm
stops waiting, keeps my recording, and tells me that if my Mac still shows the microphone in use, I should send the
recording first if I can, then quit and reopen Farhelm. If I follow that advice, I send it first and never see the
message again. If I instead quit and reopen Farhelm before sending, my recording is waiting for me with Send and Discard
working, my Mac's microphone indicator is gone so the "if" advice no longer applies, and I simply press Send.

#### Decision

Leave it as it is.

#### Why

Member B's proposal—rewriting the single stored sentence without adding saved state—avoids recovery-format complexity,
which is a strong point. However, it makes the message worse where it matters most (before restarting) for a hang nobody
has ever observed. Telling a user to "check that it's saved" is misleading because `voice/overlay.rs:475` only shows a
warning when disk saving _failed_; there is no "Saved" badge to check. Adding "and you haven't restarted Farhelm since
this happened" turns crisp troubleshooting advice—already vetted by the user-facing text review—into wordy legalistic
fine print, while offering no useful next step if macOS's indicator somehow stayed stuck after a restart anyway. Under
Principle 8, an unobserved hang combined with quitting before sending does not justify making the live wording clunkier
and re-running wording review.

#### What the user would still run into

If a user ever hits this unobserved ten-second microphone-close timeout and quits and reopens Farhelm before sending,
the recovered bar still displays the pre-restart "If your Mac still shows the microphone in use…" advice. Removing this
is avoidable by storing a dedicated stop kind and switching wording on reload (or complicating the live wording), and
small because the hang has never been observed, requires quitting before sending, loses nothing, and stays harmlessly
conditional.

#### Doubts

None.

#### What changed

Held Option A. Member B's wording-only tweak avoids new saved state, but checking `voice/overlay.rs` showed there is no
"saved" indicator for the user to check, and adding a "haven't restarted since" clause makes the primary message
clunkier for an unobserved double coincidence.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I dictate prompts on my Mac. I want them to reach the right agent, or wait for me with an honest reason. After these
changes, a prompt isn't typed at an agent that reads as ended, doesn't send itself into a fresh conversation after
`/clear`, and doesn't vanish if the microphone hangs. Right after a Restart I may have to press Send once more. That's a
small price, and the message explains it.

#### Decision

Nothing else needs to happen because of this work.

#### Why

- **Not tried by hand on a Mac.** The to-do list already has an entry for a live dictation pass before the next release,
  from the earlier dictation work. The council's principles now advise against recommending manual tests, and these
  fixes have automated ones, so I wouldn't add another.
- **The oversized microphone-name fix.** The reminder to revisit its size has been cleared from the to-do list, in a
  change that describes the cleared decisions as accepted.
- **Three tests that would pass without the changes.** They guard behavior that was meant to stay, and the landing
  reviewers found that each fix also has a test that fails without it.
- **The docs.** A note for the next docs refresh already lists all three new limits.
- **No ten-second limit after the automatic stop at ten minutes.** The controls stay on screen, and pressing Send starts
  the limit, so I'm not stuck.

#### What the user would still run into

Just after a Restart, a dictated prompt may be kept instead of sent, because the session's status lags for a moment.
Removing that would take a fresher status at the moment of delivery. A typical user would rarely hit it, since the
prompt has to arrive in that moment, and one more Send fixes it.

#### Doubts

How macOS behaves with a stuck microphone is unknown, including whether another recording can start meanwhile.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I finish dictating, press Send, and the microphone hangs. Farhelm keeps my recording and offers to send it. I expect it
to contain everything Farhelm heard. Losing up to a tenth of a second at the end would usually be silence, but it could
clip a last word. I probably wouldn't know it was missing.

#### Decision

When I press Send, Farhelm should set aside the audio it has already received before it waits for the microphone to
close. Do this as a small addition to the dictation work already on the to-do list, not as a plan of its own. Nothing
else needs to happen.

#### Why

I checked the recorder, and Member B is right. Audio is handed over about every tenth of a second. After Send, the
remainder is handed over only once the microphone has closed. If closing hangs, audio already in Farhelm's memory is
dropped for no good reason.

The hang has never been observed, so this is worth doing only because it is so simple. The recorder can already hand
over audio without repeating any, and the app already accepts audio that arrives after Send.

The written rule doesn't need reopening. It says anything heard is kept, and only allows that the last moment may be
missing. That stays true, because macOS may still hold audio it never delivered.

#### What the user would still run into

- Audio macOS never handed over is lost if closing hangs. That is necessary, because Farhelm never had it.
- Just after a Restart, a dictated prompt may be kept instead of sent, because the session's status lags briefly.
  Avoiding that would take a fresher status at delivery. It is small, because it's rare and one more Send fixes it.

#### Doubts

This touches the path every successful recording takes, to help in a case nobody has seen, and the Mac-only part is hard
to test automatically. If it turns out to be more than a few lines, I'd drop it. A sensible person could decide it isn't
worth doing.

#### What changed

In round 1 I missed that some of the lost audio is already in Farhelm's hands. That makes the loss avoidable, and the
fix looks cheap enough to be worth adding to work that is already planned.

Option: B Confidence: unsure Limits: small

### Q6: B, first answer

#### As the user

I finish dictating an instruction, release the key, and the microphone gets stuck. Farhelm offers to send what it kept.
I'd want that to include the end of my last word, especially if it was a number, a filename or an important
qualification.

I wouldn't expect speech my Mac had already captured to disappear just because the microphone took too long to shut
down.

#### Decision

Have Farhelm keep the last audio it has already captured before waiting for the microphone to close. Keep the ten-second
timeout and require another Send after a timeout.

#### Why

The report acknowledges that the last moment can be missing. The Mac recorder shows that some of that loss is avoidable.

It passes audio to the app roughly every 100 milliseconds. When recording stops, the worker calls `queue.close()` before
`finish` hands over the remainder. If closing hangs, the new timeout drops the receiver. Those samples may already be in
Farhelm's memory.

Hand over the outstanding samples on the worker before entering the potentially blocking close. Keep completion separate
so this doesn't authorize an upload. The existing audio accounting supports taking samples without counting them twice.
Check that ordering and that an ordinary successful close delivers each sample once.

I would accept the microphone-name fix at its landed size. The other reported test and documentation leftovers need no
separate action.

#### What the user would still run into

Audio macOS never delivered can't be recovered. Farhelm also cannot guarantee that macOS will release a stuck microphone
or permit another recording.

#### Doubts

The approved rule explicitly accepts losing the last moment. I'd revisit that allowance because the recorder appears
able to preserve already captured audio cheaply, although the hang itself remains unobserved.

Option: B Confidence: unsure Limits: necessary

### Q6: B, final answer

#### As the user

I finish dictating a prompt and press Send. My microphone gets stuck. Farhelm offers the recording it kept, and I want
to know whether it includes the end of what I just said.

Losing the end of a word could matter if I ended with a number or filename. I'd especially expect Farhelm to keep speech
it had already received from my microphone.

#### Decision

Preserve the last audio Farhelm has already captured before waiting for the microphone to close. Keep the ten-second
timeout and require another Send when it expires.

#### Why

The Mac recorder normally hands audio to the app every 100 milliseconds. The remaining samples wait until
`queue.close()` returns. If it hangs, the timeout drops the receiver before those samples reach the app.

The worker already has a way to hand over accumulated samples and count them toward the recording limit. Use it before
closing, while keeping the completion signal separate. Check automatically that ordinary completion doesn't duplicate
audio and that a stalled close leaves the final delivered samples available.

I accept the other members' conclusions about the microphone-name change, documentation, existing tests and automatic
stop controls. None needs another follow-up.

#### What the user would still run into

Speech macOS hasn't supplied cannot be recovered. Farhelm also cannot guarantee that macOS releases a stuck microphone
or allows another recording immediately.

#### Doubts

The approved rule explicitly accepts losing the last moment. The hang has never been observed, and the practical benefit
may be extremely small.

#### What changed

I confirmed that the outstanding samples can already be in Farhelm's memory when closing begins. That distinguishes them
from speech the microphone hasn't supplied. The apparent simplicity of preserving them keeps me in favor of the
follow-up, despite the uncertainty about its value.

Option: B Confidence: unsure Limits: necessary

### Q6: C, first answer

#### As the user

With these fixes landed, Mac dictation refuses Undo and Redo as shortcuts, clears stray refusal pills when I use Right
Option to type a character or shortcut in a shell tab, stops typing into terminal sessions whose status says the agent
has ended, keeps prompts dictated before `/clear` in the message box instead of sending them into a fresh conversation,
stops waiting after ten seconds if macOS fails to close the microphone, and isolates external microphone names and error
text. Everything works coherently on screen.

#### Decision

Nothing else needs to happen beyond Q5.

#### Why

All six commits (`#6477`–`#6482`) are clean and match their specs: `controller::cancel` no longer drops
`state.interrupted`, `DirectAgentView::run_slash` increments `voice_generation` cleanly without cancelling an open
recording, and all 6,299 desktop/GUI tests plus 23 macOS platform tests passed on a hosted Mac. The other leftovers are
already handled:

- The maintainer already accepted `#6482`'s size (~175 lines vs. the 100-line gate) and cleared its TODO entry in
  `#6744`.
- The user-guide updates are already logged in `website/docs-notes.d/voice-recordings-are-kept.md` for the next docs
  refresh.
- The three tests that still pass without the plan's changes intentionally guard preserved behavior alongside tests that
  fail when each fix is removed.
- Following Principle 15, no new manual Mac test pass is needed: all six fixes have strong automated coverage, and
  `TODO.md` already schedules a real-Mac dictation pass from `keep-dictated-speech` before release (where typing with
  Right Option in a shell tab can be glanced at naturally).

#### What the user would still run into

- The automatic stop at ten minutes of audio has no ten-second close timeout until you press Send (avoidable by adding a
  timeout there too, small because the controls stay visible so you can press Send).
- The user guide does not yet mention these dictation limits until the next documentation refresh (avoidable, small
  because dictation is unreleased).
- These fixes have only been checked by automated Mac tests rather than tried by hand on a Mac (avoidable, small because
  live Mac dictation verification is already queued before release).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

With these dictation fixes landed, Undo and Redo cannot steal dictation shortcuts, typing with Right Option in a shell
tab clears the refusal pill right away, prompts are not typed into ended terminal agents or sent into a fresh
conversation after `/clear`, a stuck microphone times out cleanly after ten seconds while keeping what I said, and
external microphone names and errors are isolated. Everything works coherently on screen.

#### Decision

Nothing else needs to happen beyond Q5.

#### Why

All six commits (`#6477`–`#6482`) are clean, passed 6,299 desktop/GUI and 23 macOS tests on a hosted Mac, and the
remaining report items are already settled (`#6482` accepted in `#6744`, docs note filed, real-Mac dictation pass
already in `TODO.md`).

Member B is factually right about `crates/farhelm-desktop/src/voice.rs:848–892`: `record()` hands audio to the GUI every
100 ms (`HANDOVER`), then enters `queue.close()` before `finish()` flushes the remaining in-memory tail. However, that
tail is at most 0.1 seconds (~half a syllable, not a whole filename or number), only lost if
`AudioQueueStop`/`AudioQueueDispose` hangs for ten full seconds—a hang never observed on macOS—and even flushing it
cannot prevent losing the final 20 ms CoreAudio buffer because `AudioQueueStop(raw, 1)` stops immediately without
draining. Commissioning a new plan and touching macOS-only FFI code (which cannot run on Linux) to save at most 100 ms
during an unobserved hang is disproportionate under Principle 8, and `R-MC1DX` already explicitly accepts losing the
last moment. If the queued real-Mac pass opens `voice.rs` anyway, flushing before `queue.close()` is a trivial cleanup
then.

#### What the user would still run into

- If the unobserved ten-second microphone-close hang happens, up to 100 ms of already-buffered audio before
  `queue.close()` (plus any undelivered CoreAudio buffer) can be missing (flushing before `queue.close()` is avoidable,
  small because the hang is unobserved and loses at most a tenth of a second).
- The ten-minute auto-stop waits for Send to start the ten-second close timeout, docs wait for the next refresh, and
  live Mac verification waits for the already-queued Mac dictation pass (all avoidable, small).

#### Doubts

None.

#### What changed

Held Option A. Checking `crates/farhelm-desktop/src/voice.rs` confirmed Member B's technical finding about the pre-close
buffer, but because `HANDOVER` already flushes every 100 ms and the hang is unobserved, commissioning a macOS-only
follow-up for ≤0.1 seconds of audio does not pass Principle 8.

Option: A Confidence: confident Limits: small
