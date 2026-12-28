# The ownership summary omits the sender-only rule for same-name pending builds

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Following the summary alone can lead a maintainer to clean up the wrong project's builder and lose track of a billed
machine.

## Details

### Source from `sandbox-keys/f1`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/INTERNALS.md:175`

Paths relative to crates/farhelm-helm/src/tensorlake/. R-HEJ53 at INTERNALS.md:175-176 only rules out adoption without a
pending create. Lines 852-854 impose a further obligation for a set-aside create and an active create sharing its role
with a set-aside entry. The concrete case in build_key_tests.rs:262-292 has the first project's pending create and a
second project's same-name machine set aside. Looking up the pending create under the second key would satisfy the
summary while consuming the wrong record. records.rs:139-142 implements the detail. Add the sender-only restriction to
the summary and keep the rationale in detail.

Suggested bucket: other because this is a contract defect and the current guard handles this case

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
