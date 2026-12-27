# Protocol and HTTP comments promise a pre-launch refusal even when Create trusts cached manager success

Reviewed commit: 473bfaf492cde2f29a39f2655a1b040586b09cbf

## TLDR

Callers could assume a failed session launch is always safe to retry when the manager is down, even though the session
may already exist.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-1/f4` at `crates/farhelm-proto/src/lib.rs:579`.

Source only. crates/farhelm-proto/src/lib.rs:579-581 and crates/farhelm-helm/src/lib.rs:2047-52 generalize the
supervisor’s preflight guarantee to a create on a host with an unusable manager. CONTRACT/process-cleanup.md:157-165
R-CEY1Z expressly permits a previously healthy manager to die and leave a new session showing a launch error.
scope.rs:970 reuses cached success. State what receiving Unavailable implies, cite R-8K281 and R-CEY1Z for when it is
sent. The Create extension came later than #6098, which introduced the Restart explanation.

Suggested bucket: other, cross-module contract drift only.

Confidence: confirmed.

Possible cover: R-CEY1Z describes the actual behavior, not the misleading promise.

Proposed drop: none. Commit correction: d448a7cae412f4741d850f048d588a223e6693bd introduced the concrete Create mismatch
(git blame proto:579-581), so route to systemd-2. #6098 introduced the external promise about Restart in the same two
comments. It too should refer to a failed check, given the acknowledged failure window after a successful check.
