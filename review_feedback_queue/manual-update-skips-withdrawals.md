# A manual check joining after opt-out can install without trying to learn withdrawals

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A check requested just after switching updates off can install a release without reading an available withdrawal notice.

## Details

### Source from `desktop/l8`

Change under review: c4faa8adb0ad5ac009de2bc79b7efdce7905a4a1 (pre-existing guard, reviewed through
e9a52270f2f6ae9f8772fa0dd8e11c35f1bf16ba)

Location: `crates/farhelm-desktop/src/updater.rs:1146`

Closing lead on a reachable ordering. Turning off during /latest skips advisories entirely at
crates/farhelm-desktop/src/updater.rs:1144-1146,1326-1329. While the worker subsequently reads Installed at 1167, Help
menu Check for updates (crates/gui/farhelm-gui/src/help_menu.rs:390) joins at updater.rs:781-792. The worker uses old or
empty advisories at 1176-1196 and the new guards at 1217-1224,1343-1345,1466-1470,1498 now allow installation. No failed
download or missing file is required. CONTRACT/app-updates.md R-YNAR0, R-F3P3A, R-K3NRV. Preserve cancellation as a
distinct result and schedule a complete user check if joined after skipping, including a skipped signature
(updater/advisories.rs:120-131). The test at 3983 joins only after advisory processing.

Suggested bucket: high, can install a withdrawn build, no particular loss of work established. Confidence: confirmed
source ordering, impact depends on /latest still naming a newly withdrawn version.

Possible cover: l3 involves a later join without installation. R-CY56F concerns failed fetches, not omitting an
on-demand attempt.

Proposed drop: none.
