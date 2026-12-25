# A cloned machine is said to be the same machine as the original, and no advice helps

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user clones a virtual machine that is already in their host list and wants to use both. Adding the copy is refused
because another host already holds its ID, or an entry that reaches the copy turns red and says that its address "points
to the same machine" as the original. That is false. The advice is to remove the original, which is a working host, or
to change the address, which is already right. Update is refused for the same reason. Nothing says that a copied disk is
the likely cause or how to give the copy its own ID.

## Details

Suggested bucket: `other`. The dead end is complete, but cloning a machine that already ran Farhelm is uncommon.

`ensure_host_identity` (`crates/farhelm-supervisor/src/store.rs:6794`) returns a stored ID and creates one only when
none is stored, so a copied state folder keeps it. The sentence is at
`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:586-598`, the advice at 724-732, and the refusal in Add host is
`IdentityClaimedBeforeRegistration` (`crates/farhelm-helm/src/store.rs`, about 2729). Farhelm empties this state for its
own sandbox snapshots, but no guidance for ordinary SSH hosts was found in the contracts or on the website. Reading the
code, the way out is to stop Farhelm on the copy, delete its data folder there and start it again.

Fix: say what is known, "This address answers with the same Farhelm ID as <original>", add a sentence for a copied
machine with the steps, and describe the case on the website's hosts page.

Confidence: confirmed from source for the copied ID, the refusals and the wording. The way out was read from the code
and not tried.

Possible cover: R-JWFRY specifies the duplicate state and its two remedies and R-VDHBP the ID. Neither mentions copies.
The plan `host-settings-keep-edits` changes this advice by kind of host and keeps it for two SSH entries.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
