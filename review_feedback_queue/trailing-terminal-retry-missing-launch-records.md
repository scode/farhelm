# A keyed retry can mark a never-started terminal session created after an incomplete launch listing

Reviewed commit: ce34ed330b554dad3045233265511efb223fe243

## TLDR

A retry after a startup directory read failure can report success forever for a session that never started.

## Details

R-DCCV6 allows filesystem failures but may not cover a false, persistent Created after listing access recovers.
Post-restore PR 5 keeps the placeholder and adds background reconciliation, without requiring a keyed retry before that
pass to check it. Retain. See `CONTRACT/global.md` (R-DCCV6: Healthy local filesystems),
`plans/queue/post-restore-recovery-follow-ups.md` (PR 5: `05-narrow-unreadable-launch-dir-and-recover` (entry B, second
part)).

### Evidence at the reviewed revision

R-DCCV6 allows filesystem failures but may not cover a false, persistent Created after listing access recovers.
Post-restore PR 5 keeps the placeholder and adds background reconciliation, without requiring a keyed retry before that
pass to check it. Retain. See `CONTRACT/global.md` (R-DCCV6: Healthy local filesystems),
`plans/queue/post-restore-recovery-follow-ups.md` (PR 5: `05-narrow-unreadable-launch-dir-and-recover` (entry B, second
part)).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `restart-2/l7` at `crates/farhelm-supervisor/src/service/core/host_launch.rs:996`.

Source-only synthesis. Under crates/farhelm-supervisor/src, follow service/core/tests/host_terminals.rs:6520-6575
through its pending assertion, with the unread reload published as on serve. Restore access to an empty launch folder
before retry. service/core.rs:8003-8017 correctly excludes the synthetic later-launch placeholder from create evidence.
But :11351-11418 delegates to service/core/host_launch.rs:994-998 which accepts any published terminal, even this
placeholder, before checking a record. service/core.rs:11426-11444 settles Created and replays. #6183's generation guard
only affects refusal. Recheck later records on retry for unread entries and leave pending while uncertain. Extend the
test through a keyed retry against the published map.

Suggested bucket: high, false success permanently prevents the intended launch under that key.

Confidence: confirmed by source. Caller verification at service/core.rs:11221-11240 shows Present settles the intent,
then :11210-11216 replays Created. The placeholder comes from service/core/host_handover.rs:1098-1107,1222-1228 via
service/core.rs:7578-7586,7681-7689,8000 and survives serve at host_handover.rs:776-785. No restored database is
necessary. A temporary inability to list while individual reads remain possible suffices. The test uses a reload result
local to its closure, so would miss retry against a published placeholder.

Possible cover: R-HQJ57, R-6EKEX, R-JBGB5.

Proposed drop: none

## Review through 9fd21953

After a launch directory read failure, a placeholder can make every retry report success for a terminal session that
never started.

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review lifecycle/l4 at `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md:152`.

Change dde7c578db1523140d5fb2b7249a04b849ba560a newly specifies this behavior at R-FHJE0 and adds the inconclusive
listing path. The published-terminal shortcut predates it.

Source only. For an interrupted generation-zero terminal create with no first stage, scope, sentinel or later launch, a
failed directory listing makes crates/farhelm-supervisor/src/service/core/host_handover.rs:844-861 publish a placeholder
without a socket. service/core.rs:8129-8134,8238-8246,8567-8584 keeps it in memory but correctly excludes it from
startup settlement. Retry at core.rs:10656,12155-12189 gets Unresolved from later_launch_evidence but
service/core/host_launch.rs:1113-1116 treats any terminal handle as Present, overriding that result.
core.rs:11976-11990,12200-12216 durably settles Created and returns the row. Subsequent requests at 11966-11970 replay
regardless of directory repair. Distinguish a folder placeholder from a real published host, retaining pending status
until a real launch is found or absence can be established. Extend the direct-agent cases at
core/tests/direct_agents.rs:16138,16271 to terminal sessions without a real runtime. The direct path checks
entry.direct, so it cannot detect this failure.

Reviewer priority — high. A rare recovery reports success and indefinitely suppresses the requested work under the same
key. No established loss of existing work. Confidence: confirmed by source.

Possible overlap — R-FHJE0 explicitly says “An unavailable terminal, published because the launch folder could not be
read at startup, counts too.” It gives no reason for accepting false success. CONTRACT/global.md:289-292 R-DCCV6
expressly includes launch folder recovery. R-JBGB5 requires a pending refusal in the absence of evidence.

Further source validation pins the crash window to service/core.rs:12984-13032,13051-13056,13076 (AfterRecord, before
even allocating a fresh checkout). The placeholder enters SessionEntry.terminal at 8756 with recovery at 8762. A
matching key returns immediately at 10656-10658, bypassing validate_retry at 10684-10686. R-JBGB5 at
host_launch/CONTRACT.md:77-81 defers to the signs listed by R-FHJE0, so the defect is the new rule counting a
placeholder as evidence, not a literal failure to implement that rule. host_launch/CONTRACT.md:214-225 explains only why
a later record counts. host_handover/CONTRACT.md:179-180 covers background re-adoption, which cannot supply a host that
never started. The host_terminals.rs:10129 test inserts a row without a reservation and cannot expose this outcome. The
sentinel check at core.rs:12157-12166 can return absence despite a failed listing.
core/tests/direct_agents.rs:16117-16131 preserves lookup by name while denying listing (mode 0300). This distinguishes
the trigger from a sentinel read error, which would refuse earlier. The same shortcut applies if listing recovers before
retry but the placeholder is still published.
