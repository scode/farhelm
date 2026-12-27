# A slow local ownership check can produce a cleanup 504 without a trackable result

Reviewed commit: 3311a5b196a2b7cad39cfda4f4e135e1c556008a

## TLDR

Settings can direct the user to Refresh to see how cleanup ended even when a later refusal will never appear there.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `sandboxes-1/l17` at `crates/farhelm-helm/src/tensorlake/orphans.rs:363`.

Commit `3311a5b196a2b7cad39cfda4f4e135e1c556008a` makes the tracking promise, with pre-existing admission ordering.

Source only. Additional verification. crates/farhelm-common/src/db.rs:325-339 waits on a blocking worker and a mutex
without a deadline. The SQLite busy timeout at :31 does not bound this queue. sessions.rs:4052-4061 times out the task
handle. sessions.rs:4008-4013 wraps the entire task. tensorlake/orphans.rs:197-246 bounds the vendor lookup alone. The
local key read (tensorlake/hosts.rs:821-830), registry lookup (store.rs:6889-6899) and ownership reads
(orphans.rs:101-115) precede inserting Running at :248-266. If a local read stalls beyond the reply bound then fails,
the detached 502 is lost and no cleanup result exists for :120-135 to list. R-8FHSN explicitly says “a 504 would promise
a cleanup that nothing records.” Bound the full read-only admission stage and send the tracking reply only after
admission.

Suggested bucket: other, misleading advice under prolonged local delays.

Confidence: confirmed ordering, conditional on a local stall. No execution evidence.

Possible cover: R-7XK88, R-8FHSN. orphans.rs:30-35 assumes fast local reads but does not enforce that.

Proposed drop: none
