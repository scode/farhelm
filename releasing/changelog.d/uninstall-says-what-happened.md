---
kind: fixed
---

On a Mac, `farhelm uninstall` no longer says "Uninstall is incomplete" when it refused before removing anything. If the
removal fails partway after Farhelm's background service was stopped, it now says to finish the uninstall or reinstall
Farhelm, and no longer advises opening an app that may be partly gone.

When Farhelm runs a background service for each of two data folders and only one of them stops, the refusal now says
that the other was already stopped and which data folder it used. The reason for a refusal is now printed before the
note about the stopped service.
