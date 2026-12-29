# Failed removal of the replacement record blocks recovery of a surviving terminal after undo

Reviewed commit: 3dedef33270d4448f8533a1760c9b888f47f4d25

## TLDR

After restoring an older database and a failed Restart, the promised surviving terminal can stay inaccessible across
supervisor restarts if cleanup failed to remove the new launch record.

## Details

Review launch-9/l13 at 3dedef33270d4448f8533a1760c9b888f47f4d25

Static source. Under crates/farhelm-supervisor/src/service/, compare core/host_launch/INTERNALS.md R-H47Y8 with R-HQJ57.
In core/host_restart.rs:865-892 after a replacement host fails and its end and sweep are confirmed, failure to unlink
its record adds context but leaves the result definitive. core.rs:15118-15119,15287-15294 and ../store.rs:946-951 retain
the advanced generation with empty address. On every restart core/host_handover.rs:1693-1704 reads the surviving
replacement record as Name, so :900-908 never invokes newest_recorded_earlier even after its socket is gone.
launch_artifacts.rs:911-930 preserves same-boot records. Compare the successful removal premise at
crates/farhelm/tests/e2e/host_relaunches.rs:1456-1468. Persist a verified surviving host identity on abort or explicitly
qualify R-H47Y8 and give recovery guidance when removal fails. Do not relax the fallback for a replacement that might
still start. Additional startup check: service/core/host_reclaim.rs:53-62,91-103 reserves stray record cleanup for
sessions unknown to the store. The row remains known here. Supersession at core/host_handover.rs:1464-1476 requires an
earlier generation and a confirmed replacement, both absent for this record. The definitive branch in
core/host_restart.rs:885-892 returns without scheduling unresolved scope cleanup.

Suggested bucket: other. Rare recovery failure, no proven loss of terminal contents. Confidence: confirmed from source
conditional on a readable record left by failed unlink. No execution.

Possible coverage: R-RZQAY reports removal errors. R-HQJ57 requires absence of the record, conflicting with the
unconditional recovery statement. R-XJFA6 discusses temporary unavailability until the next start, not repeated failure
on each start.
