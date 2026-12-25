# After a failed delivery, saving a token again looks like a retry and does nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You replace a token that several servers use, and one of them could not take it. Settings says "Saved, but couldn't
deliver to" that server, without naming the token or saying what to do. You fix the server, open the token again and
press Save. The field says the token is saved, so you leave it empty. The editor closes and the warning is gone, which
looks like success. Nothing was sent, and the server still has the old token.

## Details

The failure line is "Saved, but couldn't deliver to <host>: <reason>"
(`crates/gui/farhelm-gui/src/settings/credentials.rs:658`). It names no credential and no next step, and it does not
list hosts that were offline.

For a saved credential Save is available while the field is empty
(`crates/gui/farhelm-gui/src/settings/credentials/editor.rs:380`), and `malformed` lets a blank replacement through
(`crates/gui/farhelm-gui/src/settings/credentials.rs:196-209`). The helm delivers only a nonblank value
(`crates/farhelm-helm/src/credentials.rs:510-524`) and otherwise answers with no failures. `close_editor` then replaces
the list of failures with the empty one (`crates/gui/farhelm-gui/src/settings/credentials.rs:467`); Back and Cancel
clear it too. The host's own details keep their warning.

Fix: make Save unavailable while a saved credential's field is empty, or let it send the stored value again to hosts
whose delivery failed. Name the credential in the line, say that the host gets it at its next connection, and keep the
line until the host's warning clears.

Confidence: confirmed from source. Suggested bucket: `other`: the host still shows "Credentials not delivered". The
false success could argue for `high`. Possible cover: R-4G1V6 (an empty replacement keeps the saved value), R-JTP60 and
R-GS2BM (failures are shown on the overview) and R-JP9V3 (when delivery is tried again) specify the parts; none accepts
a Save that clears the report without sending anything.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
