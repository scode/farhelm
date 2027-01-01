# R-9X5HR summary allows a successful refresh to count after a subsequent failure

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Someone implementing the summary alone could keep showing Guarded after the host stops supplying current permission
evidence.

## Details

Review report launch-4/f1 on 8a609aff58a320743a42720e738552d83c95797a

crates/farhelm-helm/src/session_list/CONTRACT.md:86-88 requires “a successful refresh on that connection”. A successful
list followed by a failed list on that same connection still meets that condition. Lines 212-216 require unknown after
failure and preserving warnings. aggregate.rs:260-273 and :706-738 correctly check last_refresh and retain warnings.
Specify in the summary that the latest refresh on this connection must have succeeded, otherwise show unknown and keep
run warnings without rewriting the cache. This is a concrete summary gap under Checks beyond the verdicts.

Suggested bucket: other, spec only, implementation handles the case.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
