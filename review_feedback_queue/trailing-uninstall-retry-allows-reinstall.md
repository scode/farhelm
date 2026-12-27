# A refused stale Uninstall retry drops the previous failure and lets automatic Update put the installation back

Reviewed commit: a5af364d505e0fd78d1dd30161857047eabe57eb

## TLDR

Correcting an address while a retry confirmation is outstanding can let automatic updates resume after the retry is
rejected, even though the user still wants Farhelm removed.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l16` at `crates/farhelm-helm/src/provisioning/service.rs:2958–2964,3001–3029`.

Commit `a5af364d505e0fd78d1dd30161857047eabe57eb` (new exclusion relies on existing admission rollback).

Source only. After a failed Uninstall, plan another Uninstall, then save a different address for the same machine before
confirming. hosts.rs:1348–1353 serializes with running operations, not retained plans. provisioning/service.rs:2884–2909
consumes that still-valid id. Lines 2958–2964 replace the failure before checking the route. Lines 3001–3029 reject the
stale address, delete the replacement and bump the feed without restoring the failure. No run starts. Lines 147–158 and
automatic.rs:241–252 now permit a scan on a still-connected older installation. Validate the route before replacing
progress or restore the previous failed Uninstall on withdrawal. Check the stale admission path against R-39HEM and
R-S6Q48.

Suggested bucket: high, can reverse a partially completed removal.

Confidence: confirmed by source, requires overlapping clients or requests.

Possible cover: R-39HEM ends suppression for a new run, but the retry here fails admission and editing alone explicitly
does not end it.

Proposed drop: none.
