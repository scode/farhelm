# Only the test wrapper warns that a mount refusal can follow partial deletion

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The failure tells users that the mount was untouched but omits that other files may already be gone.

## Details

Review report trash-1/l7 on 04cf5d8dd04aa2e077d0c872eba17c6b3eecf9e8 rewrites the mount diagnostic and its regression
test. The missing warning predates this revision.

R-SSM0S in crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md:113-122 requires failures to name the partial
outcome. checkout_trash.rs:422-432 can unlink earlier entries before encountering a mount. The test at :2222-2260 checks
a warning added only by cfg(test) delete_with at :732-748. Production :1139-1178 returns the traversal error unchanged.
service/trash_remover.rs:442-448,245-254,287-293 keeps the mount message alone.
crates/gui/farhelm-gui/src/trash/dialog.rs:1292-1306 warns on the running branch only. rail_notices.rs:1034-1053 names a
failure but no potential partial loss. Put the warning in the shipped reason, preserving the final component and advice
under R-M3446, and assert the worker's formatted reason in the mount test.

Suggested bucket: other, incomplete diagnostic after authorized deletion. Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none
