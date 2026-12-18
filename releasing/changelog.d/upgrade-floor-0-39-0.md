---
kind: breaking
---
Updating now requires Farhelm v0.39.0 or later. If you are on an older release, step through v0.39.0 first with
`curl -fsSL https://get.farhelm.io/install.sh | FARHELM_VERSION=0.39.0 sh` and then update normally, or stop your local
sessions, quit Farhelm, run `farhelm uninstall`, and reinstall with `curl -fsSL https://get.farhelm.io/install.sh | sh`
(your data stays on disk).

The paragraph above is the plan's settled release note, word for word. Two limitations it does not mention, for the
curator to weigh: stepping through v0.39.0 works only from v0.23.0 or later (v0.39.0's own floor), so an older
installation has to uninstall and reinstall; and remote hosts follow the same floor, so a remote host below v0.39.0 has
to be updated from v0.39.0 during the step-through, or else Update refuses it and it has to be removed from Farhelm and
set up again. `docs/install_uninstall.md` spells out both.

This raises the upgrade floor from v0.23.0 to v0.39.0, the release that ended the old tmux terminals. Later changes in
the same plan remove what only installations older than that needed: the startup step that turned off an older
release's private tmux server, and the Add and Update step that deleted the tmux copy earlier releases installed on a
remote Linux host.
