# Delete can start its last process check after the shared five-second grace expires

Reviewed commit: 36ca4b72e5f06e5f12b714928cdb59cf732453a4

## TLDR

When a process survives terminal shutdown, Delete can keep waiting for process checks beyond the five seconds allowed
for confirming cleanup.

## Details

Review terminal-4/l8 at 36ca4b72e5f06e5f12b714928cdb59cf732453a4

Source only. Revised the manager timeout citation after checking numbered lines.
crates/farhelm-supervisor/src/service/sweep.rs:203-214 joins both checks. The manager query uses timeout_at at :238, but
:1382-1438 awaits a blocking task without a timeout, checks the deadline only after the pass, and sleeps right up to
that deadline before starting another pass. Trace a survivor through the last iteration. Even a queued worker can extend
the wait, and a process ending after the deadline can count as gone. service/teardown.rs:818-822 awaits this before
releasing the session. R-6NT3B requires re-verification within one KILL_GRACE. Bound the post-host process future by the
same deadline and retain unresolved identities on timeout, preserving the separate zero-duration one-shot caller. The
earlier polling helper also allowed overruns, but this change expressly promises the shared bound.

Suggested bucket: other, a timing guarantee with no demonstrated loss of work. Confidence: confirmed by source, duration
of excess not measured.

Possible coverage: none
