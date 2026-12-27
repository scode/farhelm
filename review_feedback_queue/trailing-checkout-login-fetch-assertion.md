# Checkout login assertions can lose the cache fetch result when the clone overwrites it

Reviewed commit: 3bf3fcaf9e18e04cbea26b8de594a733bef68f77

## TLDR

The checkout test can miss a wrong GitHub login on the first fetch, which a private repository would need to succeed.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-1/l12` at `crates/farhelm/tests/e2e/github_checkouts.rs:80`.

crates/farhelm-supervisor/src/launch.rs:3301-3319,3348 fetches then clones.
crates/farhelm/tests/e2e/github_checkouts.rs:27-36,75-87 asks Git at both steps, but accepts any password and replaces
the same witness per visible/background path. A fallback to the fixture login on fetch would still let the local
transport succeed and a correct clone replace that answer before assertions at 136-140,172-175 and 223-227. Check each
password in the wrapper against the expected login or retain every result separately.

Suggested bucket: other, test coverage only.

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
