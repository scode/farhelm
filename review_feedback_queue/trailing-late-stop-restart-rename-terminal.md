# Late Stop, Restart, Rename and New terminal can republish success after session or host retirement

Reviewed commit: 18aa6cde20a484aca4c5b8ca105ce93ccb94cb6c

## TLDR

A slow Stop can leave a completion attached to a removed host or make a session on a replacement installation appear to
have finished an earlier action.

## Details

Review navigation-5/l1 at 18aa6cde20a484aca4c5b8ca105ce93ccb94cb6c

At range end crates/farhelm-helm/src/sessions.rs:3485-3518 releases the mutation guard on returning. Lines 4648-52 and
4676-94 publish separately, even awaiting notice storage first for a partial Stop. Host retirement or adoption can run
forget_host (crates/farhelm-helm/src/manager.rs:2376,3919,4358) in between. sessions.rs:5422 inserts unconditionally
before checking status at 5427, returning with the entry retained if absent. Even a new installation with the same bare
ID shares the key. Verify by tracing the order success, cleanup, delayed receiver. The manager tests at 14446 and 18581
only seed before cleanup. Carry an entry lifetime token into publication and invalidate it under the same lock as
forget_host, preserving ordinary reconnects. Synthesis extension: terminal-2 l4 is the same publication defect, extended
to New terminal in 2bf4f1b24344ca7b18039b33721984f936f83c4e at sessions.rs:6746-63. A confirmed Delete or Replace at
:5488 also races publication. Invalidate pending results for explicit session deletion too. aggregate.rs:202-211 and
231-239 serialize inserts and forgets but do not link an insert to the lifetime it belongs to. The never-reused host
number (R-C8037) rules out a removed and re-added entry inheriting the result. Adoption preserves the entry UUID
(R-NCM7A). A misleading waiting-line dismissal additionally requires a newer request with an earlier baseline (GUI
operations.rs:1079-1104). hosts-6 l4 is distinct, since that warning survives a coalesced UI push while this problem
restores data on the helm.

Suggested bucket: other, stale bookkeeping and possible misleading completion on rare reuse. Confidence: confirmed by
source for stale entries, visible effect requires reused session ID.

Possible coverage: Merge with terminal-2 l4. R-CN3XF requires dropping numbers on removal and adoption.

### Related report from terminal-2/l4

The helm can retain a deleted session's completion state. If a replacement host lists the same session ID, a completion
from the old host can appear on the new row.

Review terminal-2/l4 at 2bf4f1b24344ca7b18039b33721984f936f83c4e

Source analysis only. crates/farhelm-helm/src/sessions.rs:6746-6763 returns Some(key) even when record_change
(:1817-1832) lost its claim or manager.rs:3041-3043 found no row. The detached receiver at sessions.rs:4676-4695 can
also be scheduled after a concurrent Delete (:5488), removal (manager.rs:4358) or identity adoption (:3919) clears the
map. sessions.rs:5420-5430 inserts before even checking host existence. Removing the host between delivery of the
successful late result to the oneshot and polling the receiver leaves an entry for a host that cannot prune it. R-CN3XF
requires dropping those numbers. Verify by tracing the queued completion past forget_host. Bind publication to the
original generation and invalidate pending publications under the same lock as forget, retaining support for temporarily
missing listings. Synthesis extension: crates/farhelm-helm/src/aggregate.rs:202-239 confirms forget and forget_host
remove only present values, with no check on pending senders. Pruning explicitly retains the just-recorded number. Even
a valid cache update followed by Delete before the receiver runs suffices. sessions_tests.rs:3896-3927 checks a
disconnected client with the session still listed and cannot catch this ordering. Preserve that case when checking
removal. R-CN3XF at src/session_list/CONTRACT.md:483-489 distinguishes the two lifetimes. This publication does not
itself reopen a tab or change a destructive target.

Suggested bucket: other, in-memory residue is established. Seeing stale success on a replacement also requires reuse of
a session ID and the right timing. Confidence: confirmed by source for cleanup ordering. The shared helper predates this
change, which newly uses it for New terminal. Discovery correction: R-C8037 rules out reuse of a removed entry's host
number. The visible replacement scenario requires identity adoption retaining the entry under R-NCM7A, the same session
ID and a waiting line predating publication. Removal alone leaves residue.

Possible coverage: Merge with navigation-5/l1, which covers the same receiver across actions. R-CN3XF protects the
freshly recorded entry from pruning on an empty listing, not an explicit removal.
