# Forget can commit while a newly admitted recipe Delete is using the place

Reviewed commit: 0c5a43da32d12729842b34ffd03df7fabd769e77

## TLDR

Likely, based on source inspection. Overlapping requests can leave a recipe cleanup reporting that its host vanished
after it started, despite the promised busy refusal.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-2/l1` at `crates/farhelm-helm/src/environment/forget_host.rs:254`.

R-6MRBP requires refusal during a referenced recipe Delete. Under crates/farhelm-helm/src/environment/, build.rs:341-357
returns a snapshot, forget_host.rs:253-259 then queues a separate write via store/podman.rs:490-515 and
crates/farhelm-common/src/db.rs:332-339. A recipe with only images here can pass recipes.rs:1355-1367 and acquire
deletion admission at build.rs:388 after that snapshot. podman/build.rs:1066-1085 can read the old place before the
blocking transaction acquires its connection. The transaction only checks references and claim. If it commits first, the
cleanup edit at :659-667 fails on the vanished row. Hold per-place admission exclusion until commit or check under the
database lock before the transaction reads. Existing forget_host/tests.rs:779 checks a job admitted before Forget, not
this interval.

Suggested bucket: other, concurrent route contract issue with no established ordinary simultaneous GUI path or loss
beyond authorized records

Confidence: likely, requires a concurrent recipe request and delayed scheduling of the blocking write (source inspection
only).

Possible cover: none

Proposed drop: none
