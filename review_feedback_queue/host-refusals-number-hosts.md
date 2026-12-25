# Some refusals name hosts by an internal number the app never shows

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Setting up a machine that another entry already reaches ends with 'identity ... belongs to host 3; remove that entry or
change this one's destination'. The app shows names and never numbers, so the user cannot tell which entry is meant and
could remove the wrong one. Other refusals read 'host 7 already has a provisioning operation in flight' or 'host 7
identity is Some("old"), not the expected "new"'.

## Details

The `Duplicate` arm of `attach_refusal` (`crates/farhelm-helm/src/provisioning/service.rs:514-518`) prints the other
host's number into the last step's failure. `Busy` (`crates/farhelm-helm/src/provisioning/http.rs:30`) is returned when
an automatic update claims the host while the user's Update is still checking it. The store's errors print numbers too
(`crates/farhelm-helm/src/store.rs:2558`, 2651, about 2697, 2718 and 2736), and `IdentityMismatch` prints optional
values in debug form; Update's own check returns it when a reinstalled machine is found before the connection noticed
(`crates/farhelm-helm/src/provisioning/service.rs`, about 2016).

Verify: read those texts and follow `provisioning_error`, which passes them on unchanged. Fix: look up the host's shown
name where the reply is built, and say what is running.

Suggested bucket: `other`, because the states are uncommon and the advice is otherwise right.

Confidence: Confirmed from source for the texts and the route of the duplicate case. The busy and identity cases need a
particular timing.

Possible cover: R-JWFRY requires the entry that holds a machine to be named 'by name', so it supports the finding.
`identity-refusal-shown-as-host-error.md` and its plan give the display name in Update's refusal for a duplicate host,
and not in these texts.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
