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
