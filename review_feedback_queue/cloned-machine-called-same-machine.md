# A cloned machine needs its own Farhelm ID

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who clones a virtual machine may want to keep both machines in Hosts. Farhelm explains that the IDs match.
Changing an address or removing an entry does not let the user connect to both machines when both addresses are right.

## Details

Suggested bucket: `other`. The dead end is complete, but cloning a machine that already ran Farhelm is uncommon.

`ensure_host_identity` in `crates/farhelm-supervisor/src/store.rs` returns a stored ID and creates one only when none is
stored, so a copied state folder keeps it. Farhelm clears this state for its own sandbox snapshots.

What remains is to establish a safe way to give the copy its own ID and explain it to users of ordinary SSH hosts. The
original review inferred a workaround involving deletion of data on the copy. It did not test that workaround or
establish what the user would lose.

Confidence: confirmed from source for the copied ID and the refusals.

Possible cover: R-JWFRY describes a duplicate and R-VDHBP the ID. Neither explains how to keep both machines.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source.
