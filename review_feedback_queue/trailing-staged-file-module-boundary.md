# The new staged-file deletion API has only a supervisor caller despite the common-crate boundary

Reviewed commit: 5ece02f30c63e222fd0371531ec18a09aca98e96

## TLDR

Likely, based on source inspection. No observed runtime impact. The shared crate gained a standalone cleanup operation
used only by the supervisor.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-1/l8` at `crates/farhelm-common/src/files.rs:343`.

crates/farhelm-common/INTERNALS.md:22-40 R-27A42 allows moving whole modules but says “New code that only the supervisor
uses is never added here on its own.” A source search for remove_staged_copies finds only the supervisor at
crates/farhelm-supervisor/src/service/credential_files.rs:302 outside the function and its own tests. The helm uses a
different implementation at crates/farhelm-helm/src/provisioning/backend.rs:2926. Keep shared stage naming at
files.rs:314-324, and move the standalone directory traversal and deletion into the supervisor, or specify that cleanup
belongs with the file tier.

Suggested bucket: other, contract boundary.

Confidence: likely, depends on whether a new public operation beside the existing writer counts as added on its own.

Possible cover: R-27A42 whole-module allowance for existing private file tiers.

Proposed drop: none
