# A different directory at the hidden name can displace the actual checkout in Copy path

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When an interrupted move leaves the checkout at its original location and a different folder occupies the intended
destination, Trash can direct the user to the wrong folder.

## Details

Review report trash-1/f2 on 04cf5d8dd04aa2e077d0c872eba17c6b3eecf9e8

CONTRACT/checkouts-trash.md:472-475 promises “the folder's current path on its host” while
crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md:167-170 prescribes “preferring the hidden name”.
checkout_trash.rs:493-512 checks directory type only. Compare service/trash_remover.rs:924-959 (original remains,
destination is a file) with checkout_trash.rs:1643-1653 (destination is the actual checkout). For a different directory
at the destination, recovery at :1112 fails identity verification before moving the original, but display_path returns
the unrelated directory. Resolve the spec disagreement. Prefer a confirmed matching folder and mark ambiguous locations
unknown. Preserve independent deletion verification.

Suggested bucket: other, misleading recovery guidance. Confidence: confirmed by source, no deletion of the unrelated
folder demonstrated.

Possible cover: R-2CTJ5 specifies preference but gives no rationale for knowingly pointing at a different folder.
R-M3446 and R-T8NVH require the current path.

Proposed drop: none
