---
kind: changed
---

Host settings is now laid out like Settings: a wider dialog with a sidebar that lists Connection, Appearance,
Checkouts, Permissions and Credentials, showing one section at a time instead of one long scrolling page. The checkout
folder and credentials now have Discard and Save at the bottom of the dialog, and closing Host settings with an unsaved
checkout folder now asks before throwing it away, as unsaved credential choices already did.

The plan's maintainer note says no release note is needed; this fragment is here because every `feat`/`fix`-style PR
leaves one. Switching sections keeps unsaved choices and saves in progress, but an open Destination or Alias field with
nothing being saved is cancelled when you leave Connection. The docs pages' screenshots of Host settings still show
the old layout until a docs refresh.
