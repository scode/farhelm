# "N hosts need attention" counts hosts that need nothing from the user

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts an Update and goes back to their sessions. The sidebar says "1 host needs attention" over a row that
reads "Updating" with a progress bar and no button. They look for what they have to do, and there is nothing. With
automatic updates on, several hosts can be counted this way after a release while Farhelm is working through them.

## Details

`list` builds the heading from the number of rows, whatever their kind
(`crates/gui/farhelm-gui/src/session_list/attention.rs:648-653`). `classify` also makes rows for hosts that are being
worked on and for optional updates (`crates/gui/farhelm-gui/src/session_list/attention.rs:227-265`).

Fix: count only problems, sign-ins and required updates as needing attention. Use a neutral heading otherwise, such as
"1 host working" or "2 host updates available".

Bucket: `other`. The words are misleading and common, with little harm beyond teaching the user to ignore the heading.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-KNYCP (`CONTRACT/hosts-ui.md`) fixes the heading's text without accepting this effect.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
