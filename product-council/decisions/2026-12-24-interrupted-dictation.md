# What should happen to dictated speech when something interrupts it?

- Outcome: confident
- Reserved: no
- Asked by: triage of the review feedback queue's highest-priority findings, 2026-12-24
- Commit: c755f4a1f0471669c576790a45e0dabbacaa4531
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

You can dictate a prompt of up to ten minutes. The agent gets the recording as a file, and until that is uploaded
Farhelm holds the only copy. Four things can destroy it first: your microphone disconnects, the agent exits while you
talk, you switch sessions right after pressing Send, or the upload fails. When the agent exits or you switch, nothing
tells you.

Three more things discard it by design today: switching sessions while still talking, quitting Farhelm, and pressing
Escape or Cancel. Nobody proposed changing the last one.

The choices were to leave it (A), to only say that the speech was lost (B), to keep it after a lost microphone or after
Send but not otherwise (C), or to keep it in all four cases while the app runs (D).

## As the user

I talk for five minutes, thinking out loud. My headset dies, or I click another session to check something, and it is
all gone. I can't retype it, because I never typed it. Nothing I did said "throw this away".

## Decision

Keep every recording until it is delivered or you discard it. This goes further than any of the choices: it also covers
switching while you talk, quitting and crashes, because those lose the same speech. Only Escape, Cancel or Discard
throws it away.

- Switching sessions while you talk stops the microphone and keeps what you said. You can send it, continue or discard
  it.
- Farhelm saves the recording privately on your computer, and deletes it once it is delivered or discarded.
- If the session is gone, you can send the recording to another one.
- Nothing you haven't sent is ever sent by itself.

What you would still run into:

- A crash can lose the last moment of speech, and speech the microphone never picked up is gone. Both are unavoidable.
- If the connection breaks while sending, Farhelm may not know whether the agent got it. This is unavoidable, and it
  tells you.
- You can't keep talking while looking at another session. That is avoidable, but recording for a session you can't see
  would be surprising, and you can continue afterwards. It is small.

## Why

Speech is the hardest work to recreate. The four cases share one cause: the recording belongs to whatever is on screen
and goes away with it. One shared place for recordings fixes all of them.

Keeping recordings only while the app runs would leave quitting, updating and crashing as ways to lose them. Warning on
every quit would be a nuisance and wouldn't help with a crash. Saving them is a modest privacy cost, since delivery
already puts the same recording on the session's host as a file.

This goes beyond the four-case estimate of 400–600 lines, so it needs a plan, which should look at the privacy side.

## Where the members differed

All three first chose to keep recordings in the four cases. B also wanted them to survive closing the app, and A wanted
them to survive switching sessions while talking. In the debate each point won over the other two members. Today's rules
cancel a recording when you switch or quit, and give no reason. The one reason recorded, about losing the window while
holding the key, justifies stopping the microphone but not discarding what was said.

The best argument against is that unfinished recordings are then stored on your computer.

## Members' answers

### A, first answer

#### As the user

I dictate a long, rambling prompt, five minutes of thinking out loud. My earbuds die, the agent crashes, or I press Send
and jump to the next session. Then my speech is gone. I can't retype it, because I never typed it. I'd be furious, more
so if nothing told me. I want it to still be there, with Send and Discard.

I'd expect the same if I click another session while still talking.

#### Decision

Keep the recording until it is delivered or I discard it. Only Escape, Cancel or Discard throws it away.

This also covers cases the question leaves out:

- **Interruptions:** switching session or tab mid-dictation, a disconnect, or a suspended host stops the microphone and
  keeps the speech.
- **Session gone:** I can send the recording to another session.
- **Quitting:** Farhelm warns me first if it holds a recording.

A kept recording is never sent on its own.

#### Why

Speech is the hardest user work to recreate. The four cases share one cause: the recording belongs to whatever is on
screen, so it dies with it. Fixing two cases (C) would leave speech surviving a dead microphone but not a dead agent,
which no user could guess.

Today's rules say that switching sessions cancels a recording, but give no reason. It is probably the commonest way to
lose one. 400–600 lines is fair for one shared holder, though my additions will cost somewhat more.

#### What the user would still run into

- If Farhelm crashes or the computer loses power, the recording is lost. Nothing fundamental requires that. Removing it
  means continuously saving speech to disk, which adds a privacy question. Few users would hit it, but the loss is real.
- A resent prompt may arrive after the conversation has moved on. That is unavoidable.

#### Doubts

Keeping speech after a deliberate switch changes a written rule, so the maintainer should see it. I read the code but
ran nothing.

Option: D Confidence: confident Limits: avoidable

### A, final answer

#### As the user

I talk for five minutes, then something gets in the way: my headset dies, the agent crashes, the upload fails, or I
click another session. I might also quit, or press "Restart to update" forgetting I had a recording waiting. In every
case I expect my speech to still be there. Nothing I did said "throw this away". Escape and Cancel say that.

#### Decision

Keep every recording until it is delivered or I discard it, including after quitting or a crash.

- **Saved:** Farhelm saves speech privately on my computer as I talk. It deletes the copy after delivery or Discard.
- **Interrupted while talking:** switching session or tab, quitting, or losing the window while holding the key stops
  the microphone and keeps the speech. I can send, continue or discard it.
- **Session gone:** I can send it to another session.
- **Never sent on its own:** only a recording I already sent finishes uploading by itself, and it isn't typed into a
  terminal I've left.

#### Why

Speech is the hardest work to recreate. Losing the window is a good reason to stop listening, but not to destroy what
was said.

The privacy cost is small, because delivery already puts the same recording on the session's host as a file. Saving
makes this larger than the 400–600 line estimate, which suits a plan.

#### What the user would still run into

- A crash can lose the last moment of speech. Necessary.
- I can't keep talking while viewing another session. Avoidable, but recording for a session I can't see would be
  surprising, and I can resume.
- An accidental recording may need one Discard. Avoidable by guessing which ones matter, which isn't worth the risk.

#### Doubts

This changes written rules about switching and quitting. The rules give no reason for them, so there may be one I don't
know.

#### What changed

B convinced me to save recordings on the computer. My quit warning didn't help with crashes and would have nagged people
who quit. C's privacy concern belongs in the plan, but isn't a reason to lose speech. I kept my position on switching,
since the only reason recorded, about releasing the key, justifies stopping the microphone and nothing more.

Option: D Confidence: confident Limits: small

### B, first answer

#### As the user

I spend six minutes explaining a problem, including several exceptions I remembered as I went. I release the key and
switch sessions to check on another agent. When I come back, nothing happened. I can remember the gist, but
reconstructing the explanation is real work. I'd be equally frustrated if my headset died five minutes in.

#### Decision

Keep the recording through all four interruptions, with Send, Retry or Discard as appropriate. Let me resume after a
microphone failure, recover the recording after reopening Farhelm, and save it elsewhere if the original session is
gone.

#### Why

The recording is the only copy of something I made. The distinction between a microphone closing, an upload starting and
an upload failing is invisible to me.

One place in the desktop app should own the recording until the host acknowledges the upload. Keep pending recordings
privately on the Mac, make their retention visible, and remove them after successful handoff or deliberate discard. That
adds work beyond the estimate, but preserves prompt Quit without sacrificing recordings.

An upload can finish after a switch. Keep the existing protection against typing into a terminal I've left. Give me the
uploaded recording when I return and make clear whether the agent actually got the prompt.

#### What the user would still run into

Speech the microphone never captured cannot be recovered. A deleted session cannot receive the recording. If the
connection breaks after submission, Farhelm may be unable to establish whether the agent acted. Say so before offering
another send.

#### Doubts

Saving unfinished speech locally has privacy implications. The recovery controls and retention policy deserve explicit
review.

Option: D Confidence: confident Limits: necessary

### B, final answer

#### As the user

I dictate several minutes of instructions, then switch sessions to check a detail I want to mention. I'd understand the
microphone stopping. I wouldn't expect everything I've already said to disappear.

If Farhelm tells me my recording is waiting to be sent, I'd expect to find it there tomorrow, even if I quit tonight.

#### Decision

Keep recorded speech through all four interruptions, switching sessions or tabs mid-dictation, and closing or crashing
the app. Stop recording when the target changes, and let me resume, send, save elsewhere or discard the recording.

#### Why

Stopping the microphone prevents recording speech I didn't intend to capture. Keeping what I already recorded creates no
additional microphone exposure.

Save pending recordings privately on the Mac as they're captured. Make that retention visible and remove the recovery
copy after successful handoff or deliberate discard. This costs more than D's estimate, but avoids a warning on every
Quit with unfinished speech and covers crashes too.

After Send, switching away should let the upload finish without typing into a terminal I've left. Make clear whether the
agent actually received the prompt.

#### What the user would still run into

A crash can lose audio the microphone hasn't delivered or the computer hasn't finished saving. A deleted session cannot
receive its recording. An interrupted submission can leave delivery uncertain, so explain that before offering another
send.

#### Doubts

The privacy implications of retaining unfinished recordings deserve explicit consideration in the plan.

#### What changed

A convinced me to cover switching while still talking explicitly. The existing reason for stopping capture when focus
changes doesn't justify erasing speech. A Quit warning alone still leaves crashes uncovered.

Option: D Confidence: confident Limits: necessary

### C, first answer

#### As the user

I spend several minutes dictating a detailed prompt; I never typed it anywhere. Then my Bluetooth mic dies, the agent
crashes, Wi-Fi blips during upload, or I hit Send and immediately switch to another session while it works. Farhelm
throws away minutes of my speech—often without even telling me—even though it already recorded the audio. I expect
Farhelm to hang onto my recording until it actually reaches the agent or I choose to discard it.

#### Decision

Keep a dictated recording in one shared place in the app until it is delivered or the user explicitly discards it. After
a mic disconnect, agent exit, or failed upload, show what happened and keep the audio ready with Send/Retry and Discard
(and let me switch mics or redirect it if the session was deleted). Once Send is pressed, switching sessions finishes
draining and uploading in the background without auto-submitting into a terminal I left.

#### Why

Up to ten minutes of spoken thought is irreplaceable user work (principles 1, 9), and silent loss violates principle 5.
Option B still destroys audio the app already holds. Option C (~350 lines) splits identical losses arbitrarily—saving a
dead mic but discarding an agent crash or failed upload—violating principle 13.

Option D (~400–600 lines) fixes the cause: today `voice.rs` drops captured PCM on stream errors, `controller.rs` cancels
on view/target loss even during `Intent::Send`, and `attachments.rs` consumes `Source::Bytes` or aborts it in
`hand_over()`. One shared holder above `UiSession` keeps audio across view drops and reconnects, and releasing the
sandbox idle hold once recording stops removes any billing reason to auto-discard after ten minutes.

#### What the user would still run into

- Quitting, restarting, or crashing the desktop app loses an unsent held recording kept only in memory. Removing this
  takes saving pending WAVs to local app storage until delivered or discarded, which trades against Farhelm's
  in-memory-only audio design; because losing minutes of speech loses user-made work, it is avoidable.
- Retrying after an ambiguous network drop can leave an extra unused WAV on the host (necessary: network uncertainty).

#### Doubts

Writing raw voice recordings to local disk for app-restart survival carries privacy and cleanup tradeoffs that belong in
the plan.

Option: D Confidence: confident Limits: avoidable

### C, final answer

#### As the user

I spend five minutes dictating a detailed prompt I never typed anywhere. Halfway through I click another tab to check an
error message, or my earbuds die, or the agent crashes, or I hit Send and jump to another session, or Wi-Fi drops and I
restart Farhelm. I expect Farhelm to guard my recording until it reaches the agent or I explicitly discard it—never
silently throw away minutes of spoken thought.

#### Decision

Keep a dictated recording in one shared place in the app until it is delivered or explicitly discarded; only Escape,
Cancel, or Discard throws it away. Switching sessions or tabs while talking stops the microphone and keeps the speech.
After Send, switching away finishes draining and uploading in the background (without auto-submitting into a terminal I
left). If the original session is deleted, let me send it elsewhere. Save kept recordings privately on the Mac (flushed
periodically, deleted on delivery or discard) so quitting stays instant and speech survives restarts and crashes.

#### Why

Speech is the hardest user work to recreate (principles 1, 5, 9), and one shared holder fixes the cause across all
interruptions (principle 13).

Saving kept recordings privately on the Mac beats Member A's Quit warning, which conflicts with Farhelm's prompt-Quit
rule (`R-WP6AH`) and still loses recordings on crashes. Because Farhelm already writes `voice-<n>.wav` to the host on
delivery, temporary `0600` local recovery storage deleted on handoff or discard adds modest scope without a new trust
boundary. Stopping rather than discarding on a mid-dictation tab or session switch closes a common accidental loss that
`R-2P4J5` gives no reason to keep.

#### What the user would still run into

- Audio the microphone never captured before disconnecting cannot be recovered (necessary).
- A deleted session cannot receive the recording, and an ambiguous network drop followed by retry can leave a duplicate
  unused WAV on the host (necessary).

#### Doubts

Writing raw audio to local disk (even privately and temporarily) and reversing `R-2P4J5` on session switches expand
scope beyond 400–600 lines and deserve maintainer sign-off during planning.

#### What changed

Changed on both open points. Member A convinced me that clicking another tab or session while talking shouldn't discard
speech, since the rule gives no reason and checking another tab mid-dictation is ordinary. Member B convinced me to save
kept recordings privately on the Mac so Quit stays instant (`R-WP6AH`) and crashes don't lose speech, moving `Limits`
from `avoidable` to `necessary`.

Option: D Confidence: confident Limits: necessary

## Maintainer review

The maintainer agreed and gave no reason.

In triage the maintainer chose this wider option, which was added after the debate.
