# Quit test only sometimes catches releasing the lock before failed reservation cleanup

Reviewed commit: 64b6652811919c47742556f6dd470fdc44ee219e

## TLDR

The test could pass if quitting left an empty download behind after a failed rename.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `download-1/f5` at `crates/farhelm-helm/src/downloads.rs:588-590`.

Revised because crates/farhelm-common/src/files.rs:848-849 removes both the reservation and the staged file.
crates/farhelm-helm/src/downloads.rs:576-586 proves locking at rename then spawns cleanup without synchronizing its
start. At 588-590 the only check during removal is existence. Cleanup at 29-42 only removes staging, so an early unlock
can be detected indirectly if cleanup wins the race to the staged file. If the publisher runs first the test passes,
despite no exclusion during removal. Hold the cleanup thread at a barrier until the seam has asserted lock ownership
during reservation removal too. Current source at 399-412 holds the lock.

Suggested bucket: other, nondeterministic regression coverage for the explicit claim at 599-601.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
