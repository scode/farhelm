# Delete can say the checkout never moved after moving it

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When deleting a session but keeping its sandbox or container, Farhelm can tell the user that it could not move the
checkout aside even though it already did.

## Details

The saved Delete outcome survives cleanup. The filter for rare diagnostic glitches excludes persistent wrong state.

Review report checkout-1/l9 on 47f33bbdbd5ff4a6e437e97a800f9083be43096e (introduced),
206d9fea361a90f640f0c990e74961c2defe8ecb (reviewed edit retained the claim)

Under crates/farhelm-supervisor/src/, checkout_trash.rs:1038–1062 renames first, then opens and verifies the moved
directory and syncs its parent. Follow a failed sync through :1127–1133 and :105–110. service/teardown.rs:1299–1306
renders every such error as a move that did not happen. The journal remains valid and the promised retry still applies.
CONTRACT/checkouts-trash.md:465 (R-0W9JN) governs restart recovery. Say removal could not be completed, leaving the
location to the current Trash listing. This concerns a second move after checkout archival succeeded.

Revision following history and contract check. The introducing version already synced after rename in
checkout_trash.rs:891,962. CONTRACT/sessions-delete.md:241–252 R-BBMQG distinguishes the saved Delete outcome from a
live cleanup notice. CONTRACT/checkouts-trash.md:470–477 R-M3446 explicitly accounts for a failed removal already at a
hidden name. The saved diagnosis can therefore contradict the current path.

Suggested bucket: other, inaccurate diagnosis only. No change in removal authority.

Confidence: confirmed by source only.

Possible cover: R-0W9JN governs retained removal work, without endorsing this wording.

Proposed drop: none.
