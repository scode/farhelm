---
kind: fixed
---

If an agent switched to another conversation while Farhelm's background service was down, and the computer then
restarted, **Restart** could bring back the earlier conversation. It now brings back the one the agent reported last.
**Replace** of several sessions no longer refuses such a session with "Farhelm couldn't check the original session's
conversation reports", and the background service no longer keeps working on the same report without end.

A few reports can't be matched to the session's last start once its terminal is gone, for example in sessions from the
time Farhelm used tmux. Farhelm discards those, and **Restart** then resumes the conversation it knew before.
