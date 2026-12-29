# Same-named archives on one host get indistinguishable permanent deletion questions

Reviewed commit: 5e79128d8ba00e41acbca9c422d261e51e204e1c

## TLDR

Two checkouts from different folders can have the same archive name on one host. The confirmation gives no way to
distinguish them, especially after Retry now closes the notice.

## Details

Review navigation-6/l4 at 5e79128d8ba00e41acbca9c422d261e51e204e1c

crates/farhelm-supervisor/src/working_copies.rs:1667-1676,1739,1981-2012 allocates basename plus a seconds timestamp and
checks collisions only within the archive root. Changing checkout folders (CONTRACT/checkouts.md:437-438) permits
matching basenames across roots and bulk session deletion can archive both within a second.
checkout_trash.rs:437-448,502-519 aggregates roots and strips removal markers. Under crates/gui/farhelm-gui/src,
trash/dialog.rs:1091-1117 uses only name and host, even though path is available. rail_notices.rs:891-911,1092-1093
closes the panel containing repository information. Compare the resulting question labels for two such records and
include the frozen archive path or another differentiator in both questions.

Suggested bucket: other, ambiguous warning. The selected ID remains frozen, so no actual deletion beyond the selected
row established. Confidence: likely, same-second matching names across roots are inferred from source, not observed

Possible coverage: R-HVZFM requires naming the checkout but does not specify uniqueness.

Synthesis confirmed the basename scope via CONTRACT/checkouts.md:119-124,642-650 and
crates/farhelm-supervisor/src/working_copies.rs:1294-1306,1402. Occupancy is per root. Later host-name disambiguation at
trash.rs:465-475 handles two hosts, not two roots on one host. The regression test at trash/dialog/tests.rs:492-530
checks ID stability across replacement, not simultaneous identically named entries. No upgrade in priority.
