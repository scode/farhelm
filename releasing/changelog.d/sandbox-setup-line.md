---
kind: changed
---

The session launcher now always lists **New sandbox**, so you can find Tensorlake sandboxes before setting them up. If
the API key or Farhelm's SSH key is missing, the row says **needs setup**. Once you choose New sandbox, one line says
what to do next, with a button that opens Settings → Tensorlake and keeps what you have entered.

The line replaces the long `tl sbx ssh keys add` command that used to sit in the launcher on every launch. The command
is in Settings → Tensorlake. Farhelm can't check whether you ran it, so the launcher reminds you until one of your
recipes has a built snapshot. If you replace the key or switch Tensorlake accounts after that, there is no reminder; a
launch or build that Tensorlake refuses says how to register the key.

Plan `sandbox-launcher-polish` expected no release note.
