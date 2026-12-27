# Tensorlake’s host-only delivery test does not observe the GitHub token upload

Reviewed commit: 3bf3fcaf9e18e04cbea26b8de594a733bef68f77

## TLDR

Tests could report GitHub delivery before attachment even if the file upload were skipped or sent to the wrong machine.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-1/l13` at `crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs:1951`.

Commit `3bf3fcaf9e18e04cbea26b8de594a733bef68f77` (corrected attribution after checking history of github_only_setup.
The event filter was also edited by 5ece02f30c63e222fd0371531ec18a09aca98e96).

crates/farhelm-helm/src/provisioning/e2e.rs:417-421 classifies the upload as write-unit.
provisioning/tensorlake_add_tests.rs:539-603 filters that out and times only the required event, configure-github-helper
at 1951. Neither warning nor stamp at 1946–1973 independently observes an upload. The refusal check at 2921–2935 also
ignores it. Emit a distinct event based on the destination, include it in the filters, require a host write before setup
in both outcomes.

Suggested bucket: other, coverage only, no wrong delivery established.

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
