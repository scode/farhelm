---
kind: fixed
---

- A failed Restart of an Antigravity (ACP) session no longer leaves processes of the agent it had just started running
  when that agent's background process died or stopped answering. This could happen on a Mac, or on Linux without
  systemd user services.
- When a failed Restart or Delete leaves such a session on its earlier background process, deleting it again now works
  even if that process has stopped answering. The app's Delete used to refuse and keep the session.

After a failed Delete whose background process had ended, the next Restart also keeps a model or effort picked just
before, and names each prompt that was never sent. Both problems were found in code review; no report of either is
known.
