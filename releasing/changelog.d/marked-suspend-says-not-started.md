---
kind: fixed
---

If you open Hosts while Farhelm checks what is running before it suspends marked sandboxes or containers, the marked sessions now say that nothing was started. Before, the action was dropped without a word, and a billed sandbox you thought was suspended kept running.

Context, not part of the entry: the same line appears when the session list could not be read at that moment. The same change keeps keyboard focus on the marked bar's Suspend, and Stop and suspend, while the check runs (it used to jump, normally to the open session's terminal), and names the local host "Local (this machine)" on the question's skipped rows.
