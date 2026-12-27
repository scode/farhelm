# The provisioning sweep checks individual lines instead of the complete staged-copy suffix

Reviewed commit: 5ece02f30c63e222fd0371531ec18a09aca98e96

## TLDR

The cleanup rule can classify more filenames as Farhelm copies than the product allows. No ordinary case of unrelated
file loss was established.

## Details

The independent check retained the narrower rule about which names belong to Farhelm. No ordinary route to losing an
unrelated file has been established.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-1/l4` at `crates/farhelm-helm/src/provisioning/backend.rs:2083`.

crates/farhelm-helm/src/provisioning/credential_delivery.rs:190–204,2003–2009 constructs a fixed prefix followed by one
canonical UUID. The provisioning sweep at crates/farhelm-helm/src/provisioning/backend.rs:2079–2084 tests lines of the
suffix, so a matching line need not constitute the whole suffix. The concern here is the use of that predicate for
removal under crates/SHARED/agent-credentials.md:83–88 (R-EAJ19). Independent review agreed that the shipped writer
produces canonical names and that no ordinary accidental loss route was established. It disagreed with dismissing the
narrower contract mismatch. Require a whole-suffix match before counting a file as a staged copy.

Suggested bucket: other

Confidence: confirmed by source for the predicate mismatch only. An ordinary route to unrelated file loss remains
unestablished. No execution.

Possible cover: CONTRACT/global.md:408–427 (R-569FE) limits ordinary mistake scenarios but “never removes a protection
the spec states for a specific case”. R-EAJ19 explicitly restricts GitHub removal to the owned file and Farhelm’s staged
copies.

Proposed drop: none
