# Linux recovery directs users to delete unverified neighboring files and directories

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A user following the manual removal instructions can lose a backup they kept beside Farhelm.

## Details

### Source from `uninstall/f1`

Change under review: 1b67c8b07d515b551bc67b597e7dca378c4b3eb7

Location: `crates/farhelm/src/uninstall/ownership.rs:247-255`

Trace a Linux copy in a shared bin directory without an installer receipt through
crates/farhelm/src/uninstall/ownership.rs:129-145,216-239,247-255. Even on that refusal, any existing .farhelm.old
(including a user's own backup directory), .farhelm-install.lock or invalid receipt is listed for deletion solely by
name, without checking type, ownership or contents or warning to verify it. No automatic deletion is alleged. Limit
unconditional advice to the known program and tell users to verify uncertain artifacts and preserve unrelated contents.

Synthesis confirms the manual branch applies even without any journal or ownership evidence. Compare locks.rs:93-105
which checks for a journal and tells users to wait for a running installer, with ownership.rs:235-255 which lists even
an active lock without that qualification. CONTRACT/install-local.md:368-376 R-EFR1A reserves recognized app bundles and
specific Mac temporaries only. Preserve active locks and condition removal on identifying installer artifacts. The
fixture in ownership.rs:696-707 intentionally includes leftovers but does not distinguish unrelated names.

Suggested bucket: highest because following explicit deletion advice can discard user files. Confidence: confirmed from
source for the advice, loss requires following it with such a sibling present.

Possible cover: CONTRACT/install-local.md R-BEPD8 and R-E9EEE govern what uninstall itself removes, not an exception for
manual instructions.

Proposed drop: none
