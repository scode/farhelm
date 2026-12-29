# Restart can discard recoverable scrollback when a restored session has no attached terminal

Reviewed commit: 3dedef33270d4448f8533a1760c9b888f47f4d25

## TLDR

After restoring a backup, restarting an agent before restarting the supervisor can permanently lose terminal output that
a supervisor restart would recover.

## Details

Review launch-9/l14 at 3dedef33270d4448f8533a1760c9b888f47f4d25

Static source. Follow crates/farhelm/tests/e2e/host_relaunches.rs:1410-1470 through the failed replacement and retry
successfully in the same supervisor instead of first reloading. The earlier host is alive and recoverable, yet under
crates/farhelm-supervisor/src/service/, core.rs:15415-15464 leaves no attached terminal. core/host_restart.rs:583-700
settles host records without adopting their history. core.rs:14895-14898 therefore passes no seed, without attempting a
read or logging a failed copy. The generation reservation permits a successful launch above those hosts. Once confirmed,
core/host_handover.rs:1464-1494,1560-1581 ends the earlier host on reload. Compare the recovery choice at :1422-1445.
Read the surviving terminal before replacing it or refuse until reattached. The failure is optional. The same path
applies if the first replacement succeeds at host_relaunches.rs:1444-1449 after the placeholder has been removed, with a
healthy replacement program. This avoids relying on repeated restart eligibility. The test's visible RESUMED line alone
is not proof of scrollback. The affected content is history already above the screen in that survivor, not its final
frame (R-YHMHC).

Suggested bucket: highest. Unique terminal output can be lost. Whether recoverable scrollback counts as user work is
uncertain. Confidence: confirmed from source for empty seed and supersession given retained history and successful
retry. No execution.

Possible coverage: core/host_launch/CONTRACT.md R-KTME5 says “A session with no old runtime to read restarts with an
empty terminal.” Its reason concerns a dead host. Here the host still exists. CONTRACT/sessions-restart.md R-8Y3CF
accepts unreadable history, but no read fails here. R-TK73X promises retained scrollback.
