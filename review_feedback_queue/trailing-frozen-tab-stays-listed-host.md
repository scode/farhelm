# A frozen tab stays listed after its host is confirmed gone until the final cleanup finishes

Reviewed commit: 2c9f01ac89f8016e58154b4cb81546271c4780c2

## TLDR

Farhelm can keep showing an already ended tab and count it in session warnings while checking for leftover jobs.

## Details

Review terminal-3/l2 at 2c9f01ac89f8016e58154b4cb81546271c4780c2

Source only. In crates/farhelm-supervisor/src/service/core/host_tabs.rs:1491-1531 a listed unavailable placeholder
freshly settled Gone waits through the entire cleanup and socket removal without publishing that end. Likewise a
verified silent host ended at 1579 waits for 1580-88. The placeholder cannot update itself. Only forget_host_tab at 1600
or mark_end_failed at 1609 hides it. status.rs:839 in the parent service reads listed_host_tabs directly and
host_tabs.rs:216-224 still says unfinished during that wait. A fresh manager probe alone can take 15s (R-YR8KD). R-YDVED
and R-W9PAV say to hide at once. Publish host_ended and hint as soon as confirmed under the claim, keeping the entry
until sweep success. Inspect the listing while the final sweep is pending. The gone-placeholder test checks only after
return.

Suggested bucket: other, transient incorrect listing. Confidence: confirmed by source.

Possible coverage: none
