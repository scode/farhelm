# The template editor keeps showing a refusal after the user has fixed it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Save says "Enter a command, or remove this field". The user types the command, and the message stays. They cannot tell
whether the correction was accepted until they press Save again.

If they undo their edits instead, Save turns grey and the message remains. Then only opening another template or closing
the dialog clears it.

## Details

Confidence: confirmed from source.

The editor's status lasts "until the next save or until another template opens"
(`crates/gui/farhelm-gui/src/templates/editor.rs:262`). `typed` (`editor.rs:487-505`) and `edit` (`editor.rs:510-523`)
leave it alone. `templates/dialog.rs:1473-1490` draws it whenever it is set. The launcher clears its refusals at the
next edit (`R-QR5S8`, `R-XENXN`), so the two forms differ.

Fix: clear the editor's own refusal at the next edit. The helm's answer to a sent save may deserve to stay longer.

Bucket: `other`. Misleading for a moment, and Save settles it.

Coverage: none found. `refused-template-undo-hidden-by-old-message.md` is about this same lasting line hiding another
message, so this fix would make that case rarer without removing it.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
