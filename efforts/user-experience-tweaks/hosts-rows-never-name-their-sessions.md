# Hosts offers Delete on look-alike sandboxes without saying which sessions they hold

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has started four sessions in new sandboxes from the recipe "dev" and wants to delete the one that is no longer
needed. Hosts lists "dev sandbox · a12f", "dev sandbox · 9c3e" and so on. The Delete question names the sandbox's
resource and says that every session and file in it will be deleted, but not which sessions those are. The user has to
guess or go looking.

## Details

The label is the recipe, the kind of environment and the last four characters of the resource name
(`crates/gui/farhelm-gui/src/hosts/identity.rs:54-79`). Its own comment says that those characters are random and need
not be unique. The details add the full resource name and a number of sessions, without titles
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:533-536`). The Delete question shows the resource name
(`crates/gui/farhelm-gui/src/hosts/remove.rs:177-194`) and the provider's fixed warning.

A session's hover card shows the name of its host, and the quick switcher finds sessions by it, so there is a way to
match them. Hosts mentions neither, and the card has to be opened session by session.

Fix: name the known sessions in the row's details and in the Suspend and Delete questions, for example "Known sessions:
Fix login". Keep the warning about every session, since the list can be incomplete.

Bucket: `high`. It is ordinary for anyone with several sandboxes, and deleting cannot be undone. The question does say
that everything inside goes, and the hover card gives a way to check, so `other` is defensible.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-3YMM2 specifies the label and R-8ZHNE the question. Neither accepts that the sessions are not named.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
