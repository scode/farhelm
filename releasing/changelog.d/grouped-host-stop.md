---
kind: added
---
Mark sessions in the session list to suspend or resume their environments together. **Stop and suspend** stops the
marked sessions before suspending each environment, which also freezes any unmarked sessions there.

If a Stop fails or leaves cleanup unfinished, that environment stays up. Other environments can still suspend.
