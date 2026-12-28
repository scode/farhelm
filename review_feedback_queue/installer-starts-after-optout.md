# An automatic installer can still start after the off setting has been saved

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Turning off automatic updates just before installation can still leave the next version installed for the next launch.

## Details

### Source from `desktop/l4`

Change under review: e9a52270f2f6ae9f8772fa0dd8e11c35f1bf16ba

Location: `crates/farhelm-desktop/src/updater.rs:1498`

crates/farhelm-desktop/src/updater.rs:1498-1499 checks once before calling run. Production run at 1583-1586 still
creates and clones a log, prepares the command and scans the environment (1600-1624) before spawning at 1626. During
that interval the UI can take the status lock and finish saving off (258-276). No installer had started, contrary to
CONTRACT/app-updates.md:217-222 R-0HWDW. The fake run at 3983-4016 treats entry as start. Serialize final eligibility
and spawn with setting saves under the same lock, releasing before wait.

Suggested bucket: other, narrow race with an unwanted but ordinarily supported update. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
