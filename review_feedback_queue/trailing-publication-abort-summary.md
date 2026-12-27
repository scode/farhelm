# R-69QAJ summary permits the missing or late abort that makes a definite publication failure read as unknown

Reviewed commit: a86a766350eea83bf3cf61f20b9619a2eaf1061e

## TLDR

Following the supervisor summary alone can restore the misleading failure message this change fixed.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/l17` at `crates/farhelm-supervisor/src/service/CONTRACT.md:161`.

crates/farhelm-supervisor/src/service/CONTRACT.md:160-162 restricts when an abort is allowed but only :442-444 requires
it before the error. The previous Error-only failure satisfies the summary. So does reversing the two messages.
crates/farhelm-helm/src/client.rs:4811-4838 can retire the upload on Error before proof arrives, leaving the response
unmarked at crates/farhelm-helm/src/uploads.rs:177-184. Compare the RefuseCommit and AbortThenRefuseCommit cases at
:1839-1848. State the known publication failure's required pair and order in the summary, retaining the unknown
exception. Current normal send order is correct.

Suggested bucket: other, contract maintenance.

Confidence: confirmed by source.

Possible cover: R-YFS7C describes the consumer. l14 covers actual mixed builds.

Proposed drop: none.
