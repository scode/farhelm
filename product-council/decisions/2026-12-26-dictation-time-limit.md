# Should a stray dictation tap be able to send audio automatically?

- Outcome: tentative
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `stray-tap-records-and-sends.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: partly 2026-12-26

## The question

Should a stray dictation tap be able to send audio automatically? On Dec 24 you kept interrupted speech available
locally. That left the recording limit open.

## As the user

A short tap can start microphone recording. The time limit can send it while the user is in another app.

## Decision

Stop and keep audio locally at ten minutes. Require Send or Discard. Show a Mac menu bar recording indicator with stop
and discard controls even when notifications are off. Keep intentional send and background dictation.

## Why

People can switch apps deliberately. They can also miss a recording indicator, and even a deliberate stop gesture can be
mistaken.

## Where the members differed

All favored keeping audio at the limit. Debate made a persistent indicator part of the recommendation. One remained
unsure this sufficiently protects against accidental recording. The maintainer's options were expanded after debate to
include Add a recording indicator.

## Members' answers

### A, first answer

#### As the user

I brush Right Option, then switch to a call. Ten minutes later my agent receives the call, and acts on it. I would be
horrified, and I can't take it back.

If I'm deliberately dictating for ten minutes, I'd want my speech kept and to be told that recording stopped. Pressing
Send once is nothing after talking that long.

#### Decision

At ten minutes Farhelm stops the microphone, keeps the recording and offers Send, Continue and Discard. It never sends
by itself, whether Farhelm is in front or not. If Farhelm is in the background, a system notification says that
recording stopped. Stopping and sending on purpose works as today.

#### Why

On December 24 you agreed to a decision that said "Nothing you haven't sent is ever sent by itself". The time limit is
the remaining exception. Kept recordings already have a place with those three buttons, so this mostly removes a special
case.

B would break a real use, talking while looking at a browser or document, and it isn't needed once nothing is sent
unasked.

#### What the user would still run into

- A stray tap still records for up to ten minutes. Farhelm shows it only in its own window. A warning on every switch
  away would avoid that, but would nag people who dictate that way on purpose. It's small, because the audio stays on my
  computer until I choose.
- Tapping the key again to stop a stray recording sends it. Cancel or Escape discards it. That is small, because the tap
  is my own action and the recording is visible by then.
- Anything said after the limit isn't recorded. Some limit is necessary, and the notification tells me.

#### Doubts

How often people brush the key is unknown.

Option: A Confidence: confident Limits: small

### A, final answer

#### As the user

I brush Right Option and join a call. I need something outside Farhelm's window that names Farhelm as the one listening.
A passing notification is easy to miss, and call or focus modes may hide it. When I dictate on purpose while reading in
a browser, I want no interruption.

#### Decision

The indicator is part of the decision.

- **Whenever Farhelm's microphone is open, the Mac menu bar shows a Farhelm recording mark with the running time.** Its
  menu offers Show, Stop and keep, and Discard. It needs no notification permission.
- **At ten minutes, recording stops and stays on this computer.** Nothing is uploaded. The mark changes to "Recording
  kept" until I return to Farhelm, where I can Send or Discard.
- **Sending stays deliberate:** releasing the key after holding it, tapping again to finish, or pressing Send.
- Changing apps doesn't stop a hands-free recording.

#### Why

Keeping the audio prevents the irreversible harm. The mark lets me notice the recording while I can still stop it,
without nagging people who dictate this way on purpose.

The menu has no Send, because I can't see there which session or draft would receive the recording.

The mark needs new Mac-specific work. Fix the time limit first if that is ready sooner.

#### What the user would still run into

- A full-screen app or crowded menu bar can hide the mark, so a stray recording could still run to the limit. Stopping
  on every app switch would prevent that, but would break deliberate use. It's small, because it takes a stray tap and a
  hidden mark together, and the audio stays on my computer until I choose.
- Speech after ten minutes isn't recorded. Some limit is necessary, and the mark says it stopped.

#### Doubts

How often people brush the key, and how noticeable the mark is, are unknown.

#### What changed

C is right that a menu bar mark beats my notification and Dock mark: it lasts, needs no permission and can stop the
recording. B's "Stop and keep" is safer there than C's Send.

Option: other Confidence: confident Limits: small

### B, first answer

#### As the user

I tap Right Option while thinking about typing a symbol, change my mind and switch to a call. Ten minutes later, a
recording of that call could be on the agent's machine. Having granted microphone access once would never make me expect
that.

I also sometimes dictate while reading another window. Having the microphone stop whenever I switch apps would make that
frustrating.

#### Decision

At ten minutes, stop recording and keep the audio privately on this computer until I choose Send or Discard. Preserve
deliberate stop-and-send gestures and hands-free recording across app switches. Make ongoing background recording
conspicuous.

#### Why

Reaching a duration limit says nothing about whether I meant to share the recording. Even uploading it without
submitting the prompt would already disclose it.

Farhelm now has a place for interrupted recordings that survives quitting and reopening. It already knows when a
recording is full and can omit Continue. The same treatment fits the limit, including when a resumed recording reaches
it.

I wouldn't interrupt every deliberate background recording to prevent an accidental upload that can be prevented
directly.

#### What the user would still run into

An accidental tap can still record private speech locally, potentially until the limit, and the recording survives
quitting. A more deliberate hands-free gesture or requiring an explicit choice to continue in the background would
reduce that risk. Either changes a useful shortcut, but someone leaving for a call could reasonably be troubled by the
recording itself.

#### Doubts

I don't know how often people accidentally start recording or notice it outside Farhelm. The local privacy concern makes
stopping on loss of focus a defensible alternative.

Option: A\
Confidence: unsure\
Limits: avoidable

### B, final answer

#### As the user

I start dictating and switch to a browser to read something aloud. I want recording to continue. But if I accidentally
started dictation before joining a call, I want to know that Farhelm is listening too, while I can still stop it.

I'd be bothered to discover a recording of the call afterwards, even on my own computer.

#### Decision

The background indicator is part of the decision. Show a recognizable Farhelm recording indicator in the Mac menu bar
whenever the microphone is open, with controls to stop and keep the recording or discard it. It works independently of
notification settings.

At ten minutes, stop and keep the audio locally for Send or Discard. Notify me if notifications are enabled. Otherwise
the recording remains visibly waiting when I return.

Keep deliberate hold-and-release sending, a second tap to stop and send during hands-free recording, and the Send
button.

#### Why

A persistent indicator tells me which application is recording without interrupting deliberate dictation. A notification
alone can disappear or be disabled. Reaching the limit provides no evidence that I intended to share anything.

#### What the user would still run into

Someone overlooking the indicator could still record a private conversation locally. Requiring a more deliberate
hands-free gesture would reduce that risk. I wouldn't dismiss it as small given the sensitivity of what might be
recorded.

#### Doubts

I don't know how reliably people would notice the indicator, particularly during calls.

#### What changed

C's menu-bar proposal gives my earlier recommendation a concrete minimum. A's notifications are useful supplements.
Neither should be a prerequisite for preventing automatic uploads at the limit.

Option: other Confidence: unsure Limits: avoidable

### C, first answer

#### As the user

On a Mac, I accidentally brush Right Option while working and switch to a browser or join a call. Because a quick tap
starts hands-free recording and continues in the background, I don't notice—especially if another app is already using
the microphone. Ten minutes later, Farhelm stops and automatically uploads ten minutes of room conversation to the
remote host and submits it to my agent, with no way to take it back.

Even when I dictate on purpose and talk past ten minutes, I would rather Farhelm stop cleanly and let me click Send than
fire off an unfinished thought mid-sentence. At the same time, I still want to dictate hands-free while looking at a
browser or editor in another window.

#### Decision

When dictation reaches the ten-minute limit—whether Farhelm is in front or in the background—stop the microphone and
keep the recording locally for an explicit Send or Discard, never uploading or submitting it automatically. Keep
intentional hold-to-send, tap-to-stop-and-send, and hands-free dictation across windows working as today.

#### Why

Uploading and submitting unreviewed room audio to an agent and model provider is an irreversible privacy and safety
failure. The Dec 24 interrupted-dictation decision already established that "nothing you haven't sent is ever sent by
itself" and built the kept-recording bar (`R-3J7J9`), which already handles the ten-minute cap by omitting Continue and
microphone switching. Reusing `recordings::keep` at `capped: true` fixes the root gap cleanly.

Option B would stop the microphone whenever Farhelm loses focus, which breaks a common deliberate workflow: reading a
PR, issue, or documentation in another window while speaking a prompt hands-free.

#### What the user would still run into

- An accidental tap of Right Option still records up to ten minutes of background audio privately to local disk (and
  holds a sandbox awake) until the user notices macOS's microphone indicator or returns to Farhelm and clicks Discard.
  Removing this requires either stopping on focus loss (Option B, breaking background dictation), requiring a more
  deliberate hands-free trigger, or turning dictation off (tracked separately). Because accidental tap frequency is
  unknown and finding ten minutes of a private call saved locally would bother a user who hits it, this is avoidable.
- Deliberate ten-minute dictations need one click on Send (small, and better than submitting mid-sentence).

#### Doubts

A privacy-first user who never dictates while viewing another window could prefer Option B's hard stop on focus loss.

Option: A Confidence: confident Limits: avoidable

### C, final answer

#### As the user

I accidentally brush Right Option before joining a call. Because the call already lights macOS's orange microphone dot,
I have no clue Farhelm is also recording. Even if nothing is uploaded, discovering ten minutes of a private call saved
on my computer would bother me.

At the same time, when I deliberately dictate hands-free, I often read a browser or document in another window while
talking—stopping the mic on every app switch would break that. I want Farhelm to tell me clearly outside its window
whenever it is recording, and never send anything by itself at the limit.

#### Decision

At the ten-minute limit—foreground or background—stop the microphone and keep the recording locally with Send and
Discard (no Continue, since the limit is full), never uploading or sending automatically. **Include a macOS menu-bar
recording indicator as part of this decision**, shown whenever Farhelm's microphone is open, with controls to Stop and
keep, Send, or Discard.

Keep all intentional send gestures working as today: holding and releasing the shortcut, pressing the shortcut again or
clicking Send in hands-free mode, and clicking Send on a kept recording. Keep hands-free recording active across app
switches.

#### Why

Keeping audio at the limit removes the irreversible upload, fulfilling the Dec 24 rule that nothing unsent is ever sent
by itself (`recordings::keep`, `R-3J7J9`).

Making the menu-bar indicator (`NSStatusItem`) part of the decision directly solves the call scenario without Option B's
disruption. Unlike OS notifications or a Dock badge (Member A), a menu-bar indicator requires no notification
permission, stays visible when notifications are disabled or Focus/Do Not Disturb is active during calls, never nags
deliberate background users, and lets you stop or discard from any app. If OS notifications are disabled or unused,
active recording remains visible in the menu bar and a limit-stopped recording waits safely in Farhelm's kept-recording
bar and window notice.

#### What the user would still run into

- In a full-screen app where macOS auto-hides the menu bar, someone who misses the indicator can still record up to ten
  minutes locally until noticing or returning to Farhelm (avoidable by stopping on focus loss or tightening the
  single-tap hands-free gesture; small because nothing ever leaves the machine and one click discards it).
- Deliberate ten-minute recordings need one click on Send (small).

#### Doubts

`farhelm-desktop` has no `NSStatusItem` today, so adding one adds modest native macOS code; a privacy-first user who
never dictates across windows could still prefer Option B.

#### What changed

Kept `Option: other`, `Confidence: confident`, and `Limits: small`, while explicitly making the macOS menu-bar indicator
part of the decision, adding Member B's "stop and keep without sending" control to it, and clarifying
notification-independent behavior and preserved intentional send gestures. Member A's notification-plus-Dock approach
breaks down when Focus/Do Not Disturb is active during calls or the Dock is hidden.

Option: other Confidence: confident Limits: small

## Maintainer review

> It's not unreasonable from a user experience perspective to do what the council suggests here, but it's just too much.
> It's just going overboard. This is an extremely rare edge case that almost never happens. It is just not worth it to
> do all of that special integration with Mac and all of that.

The maintainer chose Wait for Send. Stop at ten minutes and keep the recording locally for Send or Discard. Keep
intentional stop-and-send gestures. This leaves out the proposed Mac menu bar indicator.
