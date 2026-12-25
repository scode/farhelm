---
kind: fixed
---

The instructions for removing the Mac app by hand now include restarting the Mac before moving the app to the Trash.
Farhelm's background service keeps running after you quit the app, so without the restart a new installation could end
up using the old version.

Only `docs/install_uninstall.md` has the new step so far. The website's Uninstall page keeps the old steps until a docs
refresh, and the removal steps that the installer and `farhelm uninstall` print are unchanged.
