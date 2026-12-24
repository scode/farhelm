---
kind: added
---

When the session launcher can't start a sandbox because of something in **Settings** (a missing Tensorlake API key or SSH
key, or a recipe that needs a change), the message now has a button that opens Settings at that setting. Close Settings
and you are back in the launcher, with what you entered still there and the message up to date.

When a custom agent no longer supports resumption, the session's Restart menu has an entry under the greyed **Restart
with…** that opens the setting. If the agent loses resumption or is deleted while **Restart with…** is open, the message
you get on pressing Restart has a button to that agent's settings, or to **Add custom agent**.

The message about a host whose identity changed also has a button, to that host's settings.

Also covered: the button beside New sandbox's line about missing Tensorlake setup, and the one in Add host, now land on
the missing key rather than at the top of the page. A default checkout folder saved in Settings while the launcher asks
for one is noticed when Settings closes. The message that What's new popups couldn't be turned off has a button to its
switch in **Settings → App**.
