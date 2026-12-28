# A failed reopen after log rotation sends users to the wrong supervisor log

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If Farhelm moves the old log aside but cannot open a fresh one, a startup failure can point users to a missing file
while the diagnostic is in supervisor.log.1.

## Details

Independent check. lib.rs:1261-1271,1430-1433,1515-1527 confirm the wrong path after successful rename and failed
reopen. The consequence is diagnostic only. CONTRACT/global.md:266-292 accepts local filesystem failures to avoid
recovery complexity. Whether that expressly covers misidentifying a successfully retained log is unclear given desktop
INTERNALS.md:267-282's naming and fallback requirements.

### Source from `desktop/l9`

Change under review: 771032c4e5543a8c25fd7d76701c54bb6657113f

Location: `crates/farhelm-desktop/src/lib.rs:1432`

Reopening the earlier candidate after the independent check found the scope of the filesystem exception ambiguous. In
crates/farhelm-desktop/src/lib.rs:1261-1271, a successful rename followed by a failed open returns the kept descriptor,
which now writes to supervisor.log.1. If spawning succeeds and the child exits during startup,
:1408-1414,1430-1433,1515-1527,1542-1543 read and report supervisor.log regardless of the descriptor's actual path. The
fallback predates the reviewed diagnostic change. The test at :3690-3703 forces the rename itself to fail, leaving the
original path valid. Trace the two failure branches separately. Return the actual path with the retained file and use it
for both the excerpt and the message.

Suggested bucket: other, diagnostic only. No loss of the retained log established.

Confidence: confirmed by source for successful rename, failed reopen and subsequent child startup failure. No runtime
observation or healthy-filesystem trigger established. Contract coverage remains ambiguous.

Possible cover: The prior refutation relied on CONTRACT/global.md R-DCCV6, especially :256-268, which accepts local
filesystem failures to avoid recovery complexity. The independent check cites :266-292. Whether this extends to
misidentifying a successfully retained log is unclear given crates/farhelm-desktop/INTERNALS.md:267-282 R-WEQAE and
R-JGC69, which require naming the log and falling back to appending. Reporting the retained path need not recover the
failed open.

Proposed drop: none
