# Retry can leave a discarded checkout showing the previous failure time and reason

Reviewed commit: 4e2fd8981795217a48ca3417b528893791c6e5a8

## TLDR

If Retry cannot read the session folders, Trash still shows the last attempt’s time and possibly an outdated reason.

## Details

Review environment-3/f2 at 4e2fd8981795217a48ca3417b528893791c6e5a8

Synthesis clarifies that one persistent fault suffices for stale time. Compare
crates/farhelm-supervisor/src/service/teardown.rs:1128-1156,4167-4194 with service/core.rs:6592-6607. A failed
prerequisite read recorded on discard can recur on Retry. Retry exits through ? before updating the retained failure, as
it does if delete_timed returns a batch error. service/trash_remover.rs:215-217 retains the first report. A different
previous move failure also leaves the wrong reason. service/teardown.rs:4201-4260 checks only a later per-ID refusal.
Under admission record the new batch failure for selected previously failed IDs, preserving coalescing. Source only.

Suggested bucket: other, stale diagnostics. Confidence: confirmed by source on a read error.

Possible coverage: crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md:173-177 R-KVBZ1 explicitly requires
replacement. CONTRACT/durability-and-upgrades.md R-XJFA6 does not exempt this single persistent fault.
