# A direct create retry can launch alongside a newer agent after startup failed to list launch records

Reviewed commit: ce34ed330b554dad3045233265511efb223fe243

## TLDR

Likely, based on source inspection. Restoring a backup made while a chat session was starting can let a retry start the
same work twice if startup could not list the launches.

## Details

R-DCCV6 may explain the initial failed listing, not clearly a second launch after access recovers. R-XJFA6 requires
coinciding faults or an exactly timed crash, not an earlier interrupted create followed by normal recovery and a later
restore. Post-restore PR 5's background pass need not precede keyed takeover. See `CONTRACT/global.md` (R-DCCV6: Healthy
local filesystems), `plans/queue/post-restore-recovery-follow-ups.md` (PR 5:
`05-narrow-unreadable-launch-dir-and-recover` (entry B, second part)).

### Evidence at the reviewed revision

R-DCCV6 may explain the initial failed listing, not clearly a second launch after access recovers. R-XJFA6 requires
coinciding faults or an exactly timed crash, not an earlier interrupted create followed by normal recovery and a later
restore. Post-restore PR 5's background pass need not precede keyed takeover. See `CONTRACT/global.md` (R-DCCV6: Healthy
local filesystems), `plans/queue/post-restore-recovery-follow-ups.md` (PR 5:
`05-narrow-unreadable-launch-dir-and-recover` (entry B, second part)).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `restart-2/l8` at `crates/farhelm-supervisor/src/service/core/direct_agents.rs:2220`.

Source analysis. An interrupted keyed create leaves generation zero pending without address or conversation source. A
subsequent retry launches and the user restarts it, ending generation zero. Restore the pending backup with generation
one running. A listing error at service/core/host_handover.rs:1018 makes the supervisor publish no runtime and settle no
reservation (service/core.rs:7480-7501,8003-8017,8265-8302, absent old sentinel and scope). When access recovers,
service/core.rs:11351-11418 checks generation zero only. service/core/direct_agents.rs:2220-2239 sees no runtime and no
generation-zero record and answers Absent, unlike the false Present in l7. service/core.rs:11222-11240 selects Relaunch.
store.rs:4956-4962 accepts the old generation, allowing a new launch beside generation one. The retry test assumes a
complete listing and a settled reservation. Require fresh later-launch evidence before taking over an unread entry. This
is a remaining gap in #6182's coverage of an older retry behavior. Further verification for a matching ordinary launch,
title and folder. service/core.rs:10801-10860 checks the stored request, :12092-12137 removes the entry on acquired
takeover, :12606 and service/launch_artifacts.rs:405-413 clear only generation zero, then service/core.rs:12648-12672
starts the direct create with the initial prompt. No check of generation one in these steps. This narrows l5's
refutation to known later evidence and nonzero durable generations.

Suggested bucket: high, concurrent agents on one request. No demonstrated loss.

Confidence: likely, assumes no other admission check stops generation-zero takeover in this state.

Possible cover: R-XJFA6 covers certain coincident rare faults, but the listing failure can happen long after the
interrupted create and normal subsequent recovery.

Proposed drop: none
