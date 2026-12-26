---
kind: fixed
---

- When Restart fails in an Antigravity (Farhelm) session, Farhelm now tries to stop any programs the new agent started
  and warns if its launch helper disappeared before Farhelm could identify the agent. The agent could be left running
  on a Mac or on Linux without systemd user services.
- When a failed Restart or Delete leaves such a session on its earlier background process, deleting it again now works
  even if that process has stopped answering. The app's Delete used to refuse and keep the session.

After a failed Delete whose background process had ended, the next Restart also keeps a model or effort picked just
before, and names each prompt that was never sent. Both problems were found in code review; no report of either is
known.
