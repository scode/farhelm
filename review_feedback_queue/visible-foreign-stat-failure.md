# A transient Linux stat read failure can count a known foreign survivor as gone even without hidepid

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Delete can say cleanup succeeded while a program it just found running as another user still runs if a process check
fails temporarily.

## Details

### Source from `agent-lifecycle/l6`

Change under review: f04f64a682349c7ac27403687e1ef47fd66ef675

Location: `crates/farhelm-supervisor/src/service/sweep.rs:116`

Under crates/farhelm-supervisor/src/, service/teardown.rs:745-750 uses the new service/sweep.rs:114-126 confirmation. At
:1223-1279 one Ok(None) drops the identity permanently. The pre-existing Linux procs.rs:1152-1157 converts every
read_stat error on another user's PID to Ok(None), assuming a hidden replacement. This now runs on known foreign
survivors. For example, an open failing for lack of file descriptors while metadata still succeeds (procs.rs:1067-1089)
reads as absence, even on a normal visible procfs. The new listing at :1113-1139 makes the same distinction solely by
owner. Verify by tracing a failed read and successful foreign metadata check during the first post-host poll. Preserve
I/O and parse errors for known foreign processes, distinguishing denied visibility from other failures. Test error
classification independently from PID ownership.

Revision after checking single-failure limits: this also applies to Stop, with no host shutdown or need to survive
hangup. The new service/sweep.rs:1491-1503,1187-1202 path relies on that same poll before checking signal permission. An
unscoped visible process still running under another user is a supported input (service/sweep/INTERNALS.md:117-123
R-5FYAM), not a second independent fault. A single transient read failure in that poll suffices. procs.rs:968-970
distinguishes absence before the broader suppression.

Suggested bucket: other, false cleanup confirmation requires a coincident read failure. Confidence: confirmed by source
for those inputs, no execution.

Possible cover: CONTRACT/durability-and-upgrades.md:335-351 R-XJFA6 concerns two rare faults or an exactly timed crash.
CONTRACT/process-cleanup.md:399-416 R-TMNM3 accepts hidden processes under hidepid, not resource errors on visible ones.

Proposed drop: none
