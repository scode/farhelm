---
kind: added
---
Mark sessions in the session list to suspend or resume their environments together. **Stop and suspend** stops the
marked sessions before suspending each environment, which also freezes any unmarked sessions there.

If a Stop fails or leaves cleanup unfinished, that environment stays up. Other environments can still suspend.
**Stop and suspend** also leaves an environment alone when one of its marked sessions is unmarked or drops out of the
list before the request goes out.

Context for curation: no release note is needed for this part, because the feature has not shipped in a stable release.
The confirmation opens only after Farhelm has checked what is running, so it starts on **Cancel** and ignores the
confirming button until the question is on screen. Before, Enter pressed at that moment could stop and suspend
everything unseen. (Plan `async-bulk-env-presentation-wait`.) Before, a session that dropped out while Farhelm checked
activity was frozen with the rest instead of being stopped. (Plan `act-on-shown-frame`.)
