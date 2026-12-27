# The leftover-list summary omits first-failure ordering and the full-coverage condition for None found

Reviewed commit: e777422edd43c3b42703e3a92d7a840a9257a2fe

## TLDR

A reader following the summary could show None found alongside the name of a skipped host, or name the wrong failure
when two hosts fail.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l25` at `CONTRACT/environments-containers.md:157-160,717-720`.

Commit `e777422edd43c3b42703e3a92d7a840a9257a2fe` for failure order and 674024b484755eecc70384d5092f81839272bf68 for
coverage.

R-DNXMR's summary requires naming skipped hosts and a failed host. An empty result from one working host with a second
skipped could therefore draw both None found and Not checked. Detail :717 forbids that, and
crates/gui/farhelm-gui/src/settings/containers.rs:599-606 explicitly separates them. For two ordinary errors before the
deadline, naming the later failure satisfies the summary but violates :720. R-TV9YX covers timeouts separately. State
both conditions in the summary and limit the naming obligation to host failures, since a local registry read can fail
before any request (crates/farhelm-helm/src/environment/podman.rs:1066-1067).

Suggested bucket: other, incomplete specification of visible status.

Confidence: confirmed by contract comparison. No execution.

Possible cover: l12 concerns implementation ordering. This summary mismatch remains independent of the implementation.

Proposed drop: none
