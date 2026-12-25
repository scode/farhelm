---
kind: changed
---

Host settings is now laid out like Settings: a wider dialog with a sidebar that lists Connection, Appearance,
Checkouts, Permissions and Credentials, showing one section at a time instead of one long scrolling page. The checkout
folder and credentials now have Discard and Save at the bottom of the dialog. Closing Host settings now asks before
throwing away anything unsaved, naming each section that has it: a checkout folder, credential choices (which already
asked), or a Destination or Alias you typed but did not save (which used to be dropped without asking).

The plan's maintainer note says no release note is needed; this fragment is here because every `feat`/`fix`-style PR
leaves one. Switching sections keeps unsaved choices and saves in progress, but an open Destination or Alias field with
nothing being saved is cancelled when you leave Connection. A dot in the sidebar marks each section with unsaved
changes, Connection included. The question's Discard closes Host settings and drops those changes, but does not cancel a
save that was already sent. A press on Discard in Credentials does nothing until the
button has been on screen. The docs pages' screenshots of Host settings still show the old layout until a docs refresh.
