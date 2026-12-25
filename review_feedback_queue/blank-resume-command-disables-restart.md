# A blank resume command is described as a default, but it turns Restart off

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user makes a command template for their agent and adds Resume command, because they want Restart to work. The hint
says "Leave blank to use the default", so they leave it blank and save.

There is no default. A blank value turns Resume off, and sessions from the template cannot be restarted. The user finds
out when a session has ended and they need Restart. If Resume was ticked and filled in an open launcher, applying the
template also clears it. The template list repeats the mistake by summarizing the blank value as "Resume default".

## Details

Confidence: confirmed from source and the documentation.

The hint is in `crates/gui/farhelm-gui/src/templates/editor/rows.rs:389-397`. The hover help and the placeholder say the
same (`templates/editor.rs:1517-1523`), and so does the list (`templates/summary.rs:135`). A blank text is stored as an
explicit null (`editor.rs:1404-1455`). Applying it switches Resume off and empties the text
(`templates/apply.rs:645-650`). The launch then sends no resume command (about `launcher/request.rs:602`). The
documentation page on custom commands says "Farhelm never derives a resume command from your start command; you write it
yourself", and that Restart stays unavailable without one.

To verify: save such a template, apply it, and look at the Resume checkbox.

Fix: say what blank does, for example "Leave blank to turn Resume off. Without a resume command, sessions can't be
restarted." Change the hint, help, placeholder and list summary together.

Bucket: `other`, since it needs a command template that adds this field and leaves it blank. `high` is arguable: the
advice is false and the harm shows only when Restart is needed.

Coverage: none found. `R-C1SZ9` says a command launch "supplies its own resume command, never derived from the start
command", which contradicts the hint.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
