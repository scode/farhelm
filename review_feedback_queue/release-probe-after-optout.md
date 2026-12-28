# Automatic /latest requests still start after switching updates off during the installation read

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A background check can still contact the release site after the setting is saved off.

## Details

### Source from `desktop/f1`

Change under review: c4faa8adb0ad5ac009de2bc79b7efdce7905a4a1 (pre-existing probe, reviewed through
e9a52270f2f6ae9f8772fa0dd8e11c35f1bf16ba)

Location: `crates/farhelm-desktop/src/updater.rs:1144`

Correcting attribution after checking the pinned base and blame for the unconditional probe. In
crates/farhelm-desktop/src/updater.rs:926-946 automatic_due admits a check. If the user disables while snapshot() at
1067 runs, set_automatic_updates at 258-276 can finish. A complete snapshot still goes through the status lock at 1121
then unconditionally calls probe at 1144, potentially recording a failed check at 987-1005. R-CTYXR forbids further
requests. The download test at 3983 toggles only after this request. Check permission again immediately before probe and
return Stopped if disabled and unjoined. Missing guard predates this change but conflicts with its explicit each-request
promise at 251-252.

Suggested bucket: other, short race, extra request. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
