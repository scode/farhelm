---
kind: changed
---

Setting up or updating a Linux host no longer shows a "Remove the bundled tmux" step. Updating to 0.39.0 already removed
the copy of tmux that earlier releases installed in Farhelm's private folder on the host.

If that removal failed on a host (0.39.0 or later warned that the bundled tmux may have been left in place), the copy
stays in `~/.local/lib/farhelm/` until you delete it. On a host where `farhelm` is installed in that same folder (the
default), sessions start with that folder first on `PATH`, so typing `tmux` in a session can still run the old copy rather than
the host's own; uninstalling Farhelm from the host removes it too. Farhelm itself does not use it.
