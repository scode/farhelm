# Failed terminal adoption loses an already pinned agent if the host dies during replay setup

Reviewed commit: 299c194624fb6c2d9cd06334861c0801333b2b10

## TLDR

A failed create or Restart on macOS can leave an invisible running agent beside a retry if the new terminal host dies
after identifying the running agent.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-1/l7` at `crates/farhelm-supervisor/src/hosts/terminal.rs:1825`.

Commit `299c194624fb6c2d9cd06334861c0801333b2b10` (incomplete fix, pin loss predates it)

crates/farhelm-supervisor/src/hosts/terminal.rs:1810-1827,1848-1853 holds Child::Running after two Info replies but
returns only reason and peer if Read or either subsequent Info fails. service/core/host_launch.rs:703-718 retries by
socket. A host that died during Read now returns Gone at :857-862, yielding Ok(None).
service/core.rs:12727-12749,17066-17096 can treat the marker-only sweep as successful. A hangup-ignoring agent without
readable markers survives. A single host exit suffices. Preserve the verified fresh host's pin on later adoption errors
and recheck it at rollback. Compare the healthy reconnect premise at service/core/tests/failed_creates.rs:858-890.
Unlike history-1/l9 this loses an actual identity before reconnect, and unlike l6 the first stage succeeded.

Suggested bucket: high, an active agent the user cannot stop from its session.

Confidence: confirmed by source, conditional on hangup and marker behavior.

Possible cover: R-KQHJK says a host never read gives no root, but here the child was pinned. R-MP3CE discourages
significant complexity for SIGKILL, preserving an existing pin also covers ordinary host termination. R-XJFA6 needs two
independent faults or a supervisor crash.

Proposed drop: none
