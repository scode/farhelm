# Mac lock failure directs users to delete a Terminal command the preview explicitly retains

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Following manual removal instructions can delete the user's own command at the former Terminal link.

## Details

Independent check. Main installation/mod.rs:68-69 qualifies removal correctly, but locks.rs:186,211-216 applies that
wording to an unsupported installation lock before rechecking. The reviewed uninstall.rs:342-348,358-363,387-391,708-719
concerns version-lock failures. The cited coverage does not establish that those refusal paths now use qualified advice
or no longer offer deletion instructions.

### Source from `uninstall/l8`

Change under review: a5d5e4d298b57030f0c9e3330fd29fe95e7f1da6 (pre-existing manual instruction retained in the rewritten
refusal and newly pinned by an exact assertion)

Location: `crates/farhelm/src/uninstall.rs:706-716`

With a replacement regular file at ~/.local/bin/farhelm, run the app’s own version directly.
crates/farhelm/src/uninstall/app.rs:471-493 classifies it as Retain and uninstall.rs:131-139 promises to keep it. But
opening a version for locking or acquiring its lock can fail (uninstall.rs:342-348,358-363,387-391). The advice at
708-719 always says to delete that name. The test at 2105-2118 pins this without a link plan. Base advice on LinkPlan,
naming only a verified matching link and asking the user to recheck before deletion.

Suggested bucket: highest, possible loss of a user-written replacement if advice is followed. Confidence: confirmed from
source for the instructions, no automatic deletion.

Possible cover: CONTRACT/install-local.md R-6W247 requires manual advice. R-YJSNC documents the installer preserving a
replacement, not a permission to delete it.

Proposed drop: none
