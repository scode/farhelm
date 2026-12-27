# A keyed retry can discard the pinned agent from a failed terminal start once its host disappears

Reviewed commit: 299c194624fb6c2d9cd06334861c0801333b2b10

## TLDR

Retrying the same create can start another agent while the supervisor still knows about the first one and has been
unable to end it. Delete then loses the first agent's process identity.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-1/l16` at `crates/farhelm-supervisor/src/service/core.rs:12110`.

Source only. In crates/farhelm-supervisor/src/service/core/host_launch.rs:868–882,926–939 a pin survives an unconfirmed
shutdown. service/core.rs:12895–12934 publishes it without a terminal after a failed sweep and keeps the key pending.
Consider an unscoped Mac launch without a conversation report or failure sentinel, whose host later exits while the
child ignores hangup. Even with a readable live pin, core.rs:11337–11417 and core/host_launch.rs:994–1022 use only the
terminal and recorded host for in-memory and host evidence. Gone returns Absent. core.rs:11235,9896,12094–12111 and
store.rs:4954–4964 allow takeover of that generation-zero launching row and remove the entry holding the pin. A
marker-free child has no root for later Delete despite R-KQHJK. Verify by tracing those branches for a pending same-kind
retry against an existing directory. Include the retained child in the evidence decision and refuse retake on a live or
unreadable pin.

Suggested bucket: high for duplicate running agents and loss of cleanup control. Actual work loss would move this to
highest.

Confidence: confirmed source path for retained pin, absent host and no other launch evidence. No execution. Extended
after checking the shared failure dependency. hosts/stop.rs:600–635 and 659–679, hosts/process.rs:83–88,454–456 use
process reads to confirm shutdown and authorize the fallback. The same process table becoming unreadable after pinning
can prevent the rollback recheck (hosts/terminal.rs:487–492 and service/core.rs:17073–17098). Thus failed shutdown
confirmation and failed sweep need not be independent. Once reads recover, core/host_launch.rs:1113–1125 checks the
starter and socket only. An unchanged CLI retry (R-2DHS2) can pass core.rs:10794 onward. The test in
core/tests/failed_creates.rs:1643 checks pending direct state, not a terminal retake. A separate rare cause of the
original adoption failure could bring a specific instance within R-XJFA6. The confirmed defect is ignoring the surviving
in-memory pin on retake.

Possible cover: R-XJFA6 covers two independent rare faults, but the retry ignores known evidence even under healthy
conditions after retention. Distinct from restart-2/l7 which needs an incomplete launch listing.

Proposed drop: none.
