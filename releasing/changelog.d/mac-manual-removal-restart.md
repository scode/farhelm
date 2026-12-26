---
kind: fixed
---

The instructions for removing Farhelm by hand, including those printed by the installer and `farhelm uninstall`, now
say to restart your Mac before moving the app to the Trash. Farhelm's background service keeps running after you quit
the app, so without the restart a new installation could end up using the old version.

The website's Uninstall page keeps the old steps until a docs refresh.
