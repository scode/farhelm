# A stray space around a pasted SSH destination is kept and breaks the connection

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Copying 'me@box ' from a wiki or a terminal often brings a trailing space along. Farhelm keeps it. In Add host the name
looks right but SSH rejects it, and the check for a host that is already in the list does not notice the duplicate. In
Host settings the value is saved without complaint and a host that worked stops connecting. The space cannot be seen in
the field.

## Details

`probe_command` (`crates/gui/farhelm-gui/src/hosts/add.rs:417-446`) sends the destination as typed, and
`refused_before_contact` (458 to 481) trims the alias but compares the destination raw. Host settings sends the raw
value as well (`crates/gui/farhelm-gui/src/hosts/settings.rs`, `Field::command`, about 485 to 500).
`destination_is_usable` (`crates/farhelm-helm/src/store.rs:3042-3047`) refuses only an empty value, a leading dash, a
NUL byte and the `podman:` prefix. Aliases are trimmed on both sides (`crates/farhelm-helm/src/store.rs`,
`validate_alias`).

One reviewer ran OpenSSH's parse-only mode (`ssh -G`) with a trailing space and it answered 'hostname contains invalid
characters'. No connection was made.

Verify: read the lines above. Fix: trim surrounding white space where a person enters a destination, in both dialogs and
in the helm, before the duplicate check.

Suggested bucket: `other`, because the slip is common, but it is easy to correct once noticed and nothing is lost.

Confidence: Confirmed from source that nothing trims. The SSH wording is from a parse-only run and may differ between
versions.

Possible cover: R-0JSSM and R-KT1WH judge duplicates on the destination 'exactly as typed'. That explains the comparison
and does not accept a stray space breaking a host; their wording needs a small change.
`plans/queue/host-settings-keep-edits.md` changes only a destination that was not edited.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.

A destination of nothing but spaces is accepted as well (`destination_is_usable`,
`crates/farhelm-helm/src/store.rs:3042-3047`). After trimming, a space inside the destination should be refused.
