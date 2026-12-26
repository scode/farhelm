---
kind: added
---

On macOS, hold Right Option to record a prompt or tap it to record hands-free. Wait for **Listening — speak now**.
Farhelm uploads the recording to the session's host and sends the agent a WAV file with a short prompt. Use a model
that understands audio. You can switch microphones while recording and change the shortcut or prompt in Settings →
General → Voice. For models that can't listen to audio, use your desktop's regular dictation software instead.

The draft names macOS because microphone capture is available only there. It also calls out the signal to start
speaking so users know when the microphone is ready.

While you hold Right Option to record, the recording bar shows how to cancel. Pressing another key cancels without
typing or running its usual Farhelm shortcut. For example, Right Option+1 cancels instead of answering a permission
request. This applies to whichever single modifier you choose for dictation. macOS or an input method may still act
on the key. In a shell tab, or when the agent or the microphone isn't available, a message says why dictation can't
start. If you were using the modifier for a character or shortcut, the message goes as soon as you press the other key.

Settings refuses Farhelm's fixed shortcuts for dictation, including those for Copy, Paste, Undo and Redo. It accepts
keys that move the cursor in text, such as Cmd+Left, and dictation then takes them over in the prompt editor.

For the curator: a microphone's name or an error in Hebrew or Arabic is now drawn apart from Farhelm's own words. No
wrong order was observed before, so this probably needs no mention.

Automatic submission depends on the terminal agent's reported status when the upload finishes. If its status reads
**Waiting** or says that the agent has ended, Farhelm types nothing and keeps the recording for you to send again. That
needs no second upload. If the status is unknown, Farhelm pastes the prompt and leaves Enter to you. It also leaves
Enter to you if you type in the terminal or open a dialog after sending the recording, or if you were composing text
with an input method when you sent it, when the upload started or when it finished. Farhelm can miss a permission
question, in which case the automatic Enter can still approve an action you didn't intend to allow. For a directly
integrated agent, a pending permission request or a `/clear` you ran after sending the recording leaves the prompt in
your draft. If the new conversation opens before the microphone has closed, Farhelm keeps the recording for you to send
again.

If something interrupts a recording, what you said is kept: the microphone fails, the agent exits, you switch to another
session, the host disconnects or suspends, or Farhelm quits or crashes. It waits in its session with the reason. You can
send it, record more or discard it, and Farhelm never sends it by itself. The same happens when the upload fails. If the
file may already be on the host, Farhelm warns that sending again may add a second copy. If you switch away right after
pressing Send, the recording still uploads, but Farhelm types nothing until you come back and press Send again. While
you're looking at something else, a notice says where it is. If the session has been deleted, you can send the recording
to the open one. Until it's sent or discarded, the recording is saved on your computer, readable only by you. Quitting
or a crash can cost about the last second.

At ten minutes of audio, Farhelm stops recording and keeps the recording on your computer until you send or discard it.
This also applies if you continued an earlier recording or switched to another app.

Choosing a microphone in Settings or the session bar switches a live recording and leaves a stopped one alone. If a
microphone problem interrupted you, you can resume with **Continue** or choose a microphone from the recording's own
**Mic** menu.

Double-clicking **Discard**, **Continue** or **Send** on a kept recording leaves the next recording alone.
**Hide notice** keeps the recording in its session, while **Discard** deletes it immediately.

If Farhelm can't save a recording, it warns you while you speak. You can still send all of it before quitting.
After a restart, the recording and its notice warn if the end or another part may be missing. If the disk stayed
full, Farhelm may have been unable to save that warning either.

When you quit, Farhelm waits briefly to delete local copies of recordings you discarded or it delivered. If deletion
fails or takes too long, the recording can still come back as unsent.

While you're adding to a kept recording, **Cancel** or Escape drops only the new audio. **Discard** on the kept
recording still deletes it all.

If you press Send while Farhelm is listening and macOS doesn't close the microphone within 10 seconds, Farhelm sends
nothing, says so and keeps the recording, which may lack the last moment of speech. You can send it from its session or
record again.

An open recording keeps the session's Tensorlake sandbox awake, even while the microphone opens. If the microphone
takes 10 minutes to open, Farhelm stops, keeps what you had already recorded and shows a notice. A kept recording
doesn't keep the sandbox awake. Ending or cancelling a recording restarts the full idle interval, which can add to your
bill.
The recording stops counting as activity if the app disconnects or quits. If you suspend the host yourself or it
suspends outside Farhelm, Farhelm stops recording and keeps what you said.
