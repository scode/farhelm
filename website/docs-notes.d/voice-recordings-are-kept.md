# Interrupted voice recordings are kept

`work-in-a-session.mdx` still says recordings send automatically after ten minutes. At the limit Farhelm keeps the
recording locally for Send or Discard, even in the background (R-MC1DX).

`work-in-a-session.mdx` still says that switching away, losing the window's focus during a hold, a suspended host and
similar interruptions discard the recording. They now keep it (`CONTRACT/voice-dictation.md`, R-2P4J5 and R-3J7J9).
Only Escape, Cancel, Discard, and pressing another key or the terminal grid while holding a lone modifier discard speech.
While continuing a kept recording, Escape and Cancel discard only the new audio (R-2P4J5).

The reader can be tripped up by where a kept recording shows: on its session's agent, or in a window notice while that
isn't on screen. Recordings are also written to disk on this computer, which `security-model.md` may need to say.

A failed or cut-off upload brings the recording back too, and so does an agent that was waiting for an answer, instead
of an attachment error or a path to copy (R-MC1DX, R-D30DP).

Switching away right after Send doesn't stop the upload, but the prompt isn't typed until the user comes back and
presses Send again (R-D30DP, R-27FD6).

The page also doesn't say that nothing is typed at an agent whose session reads as ended (R-D30DP), that a `/clear` after
Send leaves a chat prompt in the message box (R-27FD6), or that a microphone that hasn't closed ten seconds after Send
keeps the recording instead of sending it (R-MC1DX).
