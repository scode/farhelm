# Delete drops the known cause when a checkout root changes or the final absence check fails

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When the parent folder is replaced and the checkout disappears from view, Delete suggests a disconnected disk without
explaining that Farhelm detected a different parent. A failed final check also loses the specific reason.

## Details

Review report checkout-1/f2 on 206d9fea361a90f640f0c990e74961c2defe8ecb

crates/farhelm-supervisor/src/working_copies.rs:1781–1794 distinguishes missing from changed roots.
service/teardown.rs:1578–1590 retains the error but :350–352 omits it for MissingPath. Follow the existing empty
replacement case at :5202–5273. Similarly store.rs:4695–4714 supplies identity or OS details to teardown.rs:1255–1265
which now logs them but calls :148–156 with only the path. R-74JV4 requires the notice to give the reason where known.
Preserve the missing-disk guidance and add the specific identity or OS reason, passing structured evidence for late
release. Assert the user-facing cause in both tests.

Suggested bucket: other, reduced diagnostic accuracy without changing file handling.

Confidence: confirmed by source only.

Possible cover: none.

Proposed drop: none.
