# After a server is reinstalled, the changed-key error leaves out how to fix it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user reinstalls a server or recreates a cloud machine at the same address. Farhelm reports that the host key "has
changed and you have requested strict checking" and that verification failed. The user never requested anything of the
kind. The text says nothing about what to do. SSH itself prints which line of which file is out of date and, on some
systems, the command that removes it, but Farhelm keeps only the last two lines of its output. Retry gives the same
result, and Farhelm goes on retrying.

## Details

Suggested bucket: `other`. It is occasional, and the two lines shown do name the problem. Only the way out is missing.

`observe_chunk` keeps the newest two completed lines of SSH's error output
(`crates/farhelm-helm/src/transport.rs:819-858`), and the sign-in and setup paths use the same tail, so all displays
lose the rest. No text in the helm, the app or on the website recognizes a changed host key; only the question about an
unknown key is described. An unreachable remote host gets no advice
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:702`).

Fix: recognize this failure and say that the machine's SSH key has changed, that this is normal after a reinstall, and
how to remove the old entry (`ssh-keygen -R <host>`) before choosing Retry. Add the caution that an unexpected change
should be checked first. Keeping more lines for display is a smaller alternative.

Confidence: likely. The limit of two lines is confirmed from source. The order of OpenSSH's lines, with the fix before
the last two, is from general knowledge.

Possible cover: R-S0XTZ and R-SGMFC specify the bounded tail and do not consider a message whose remedy is cut off.
R-REZPK covers unknown keys only.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
