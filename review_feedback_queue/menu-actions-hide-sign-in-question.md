# Retry, Adopt and Take over from the host menu do not open the sign-in question they cause

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host reads "Sign-in needed". Its menu has no Sign in, only Retry, so the user chooses that. The menu closes. The host
now asks for a password, but nothing opens; the row changes to "Waiting for sign-in" and a button appears elsewhere. A
user who waits for the connection to come up misses it, and after two minutes the host is back at "Sign-in needed".
Pressing the Sign in button does the same work and opens the box at once.

## Details

Suggested bucket: `other`. The row changes its words and offers a button, so a user who looks again can continue.

Both controls call the same retry. The Sign in button then calls `sign_in::started`
(`crates/gui/farhelm-gui/src/sign_in.rs:432` and 530-560), which records that this press may open this host's next
question. The automatic opening at 249-287 requires that record. The menu's Retry ignores the result and records nothing
(`crates/gui/farhelm-gui/src/hosts/menu.rs:318-345`), and Adopt and Take over do not record it either
(`crates/gui/farhelm-gui/src/hosts/remedies.rs:180-220`). Outside `sign_in.rs`, only Add host records it
(`crates/gui/farhelm-gui/src/hosts/add.rs:1251`).

Fix: record the press after a successful Retry, Adopt or Take over, and offer Sign in in the menu while the host needs
it. To verify, search for callers of `sign_in::started`.

Confidence: confirmed from source.

Possible cover: R-RRYM6 says that the sign-in popover opens on a manual action that needs the same connection, so this
falls short of the rule. R-KJ5VF asks that controls doing the same operation behave identically. The Host settings save
that asks behind its own dialog is a separate item from the same review; both would use the same call.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
