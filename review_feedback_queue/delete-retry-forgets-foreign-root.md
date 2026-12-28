# A second Delete can forget a surviving program from a recorded launch with no runtime and report success

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

**Unverified after investigation.** After Delete warns that an agent running as another user survived, retrying can
remove the session while that very agent still runs.

## Details

### Source from `agent-lifecycle/l3`

Change under review: f04f64a682349c7ac27403687e1ef47fd66ef675

Location: `crates/farhelm-supervisor/src/service/teardown.rs:745`

Under crates/farhelm-supervisor/src/service/, consider an unscoped unconfirmed Restart with a live recorded host and no
runtime (core/host_launch/CONTRACT.md:565-574). Delete pins its root only locally in
session_hosts.rs:646-678,949-965,979-995. teardown.rs:668-701 defers the error, ends the host at 718-741, then returns
the survivor error at 745-750 without retaining the pin. On retry the gone socket supplies no root
(session_hosts.rs:646,979-986), and teardown.rs:433-506 has no runtime pin for that host. sweep.rs:575-594 skips foreign
markers. The retry can therefore succeed with the previously pinned root still alive. R-VWAAM explicitly distinguishes a
pinned root from an unidentifiable detached descendant. Preserve these roots in session state before ending their hosts
and revalidate them on subsequent sweeps. Check two successive Deletes with the same surviving root. The new test at
teardown.rs:2823-2856 only checks the first and injects an unrelated survivor.

Revision after checking the marker filter and retained-create paths: the filter is at sweep.rs:592. This concerns a
terminal replacement under R-NKQG2, distinct from failed creates retaining a child at core.rs:17136-17173.

Synthesis revision: crates/terminal-host/src/host.rs:256-274,821-830 closes the pty on Shutdown. No unconditional reap
of a live child there. hosts/terminal/CONTRACT.md:345-365 explicitly recognizes a child ignoring hangup and pins from
verified connections. R-1P2ZG service/sweep/CONTRACT.md:414-424 requires a surviving foreign root to continue blocking.
R-VWAAM is at CONTRACT/process-cleanup.md:252-255. This needs neither PID reuse nor delayed signalling of a number.
INTERNALS.md:440-453 R-AZJV7 and agent-setup/l2 concern bounded reuse only (bounded_command.rs:573-584 signals directly
after wait). The missing premise is a visible unscoped foreign root ignoring hangup in that launch, not an ordinary sudo
descendant. No such run observed. Further synthesis: launch.rs:1654-1682 execs in place. On unscoped macOS,
procs.rs:1678-1696 includes foreign effective UIDs, sweep.rs:770-812 admits the pinned identity, and :1187-1202 treats
permission denial on a surviving PID as OutOfReach. For the terminal case the correct first pin citation is
session_hosts.rs:939-965. Lines 646-678 and 979-995 concern direct agents only. teardown.rs:416-445,473-506 cannot
supply the lost terminal pin. The loss of that identity is established. The specific end-to-end survivor remains
conditional because the checkout cannot establish an external launcher changing credentials in place so the original
user cannot signal the root, with that same process remaining alive through terminal hangup. A concrete supported launch
with those properties would settle reachability. An ordinary child under sudo is insufficient. No claim about a
particular sudo implementation.

Suggested bucket: other, false cleanup confirmation under a narrow condition, no demonstrated work loss. Confidence:
likely, requires an unheld launch whose foreign root survives hangup. Source only.

Possible cover: R-EWWP0 covers detached descendants, but CONTRACT/process-cleanup.md:251-253 excepts the pinned root.
R-1P2ZG expects it to block deletion.

Proposed drop: none

Coverage check against CONTRACT/process-cleanup.md R-VWAAM,
crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md R-NKQG2,
crates/farhelm-supervisor/src/service/sweep/CONTRACT.md R-1P2ZG, INTERNALS.md R-AZJV7. The lost pin is established and
excluded from the detached-child exception. A foreign root surviving hangup remains unverified.

### Related evidence from `agent-setup/l5`

Change under review: f04f64a682349c7ac27403687e1ef47fd66ef675 (neighbour cross-check)

Location: `crates/farhelm-supervisor/src/service/teardown.rs:745-750`

Resolved l5 as a duplicate cross-check. Under crates/farhelm-supervisor/src/service, core/host_restart.rs:805-833 can
retain an unanswered replacement, core.rs:14668-14700,3784 restores no terminal or failed-create pin. On macOS no scope
is needed. A subsequently responsive terminal supplies a root to session_hosts.rs:949-965. sweep.rs:1774,1930-1938
revalidates identity without an ownership filter. teardown.rs:668-750 consumes it and ends the host before returning the
survivor error. crates/terminal-host/src/host.rs:256-263,821-831 closes the pty on shutdown without mandatory kill. The
next Delete lacks that socket or cached identity and sweep.rs:571-594 excludes foreign markers. Retain and revalidate
roots across retries. Missing premise: a visible unscoped _root itself_ that refuses signals and survives pty close.
launch.rs:1013,1682 permits in-place exec, but does not establish any particular deployed program does this. A foreign
grandchild under a dead shell does not suffice per CONTRACT/process-cleanup.md:251-255. Source showing those properties
of the actual root would settle it. No execution.

Suggested bucket: other, conditional false success. Confidence: likely subject to the above premise.

Possible cover: agent-lifecycle/l3, same issue.

Proposed drop: consolidate duplicate with agent-lifecycle/l3, record l3 “A second Delete can forget a surviving program
from a recorded launch with no runtime and report success”. Keep the original for adjudication.
