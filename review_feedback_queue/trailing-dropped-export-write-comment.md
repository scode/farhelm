# The new Settings task comment incorrectly promises a dropped export cannot write

Reviewed commit: 25e8eba9fd0a6a1fdd150b2435289d46571e229f

## TLDR

A reset after the file writer starts can still leave a complete export. The comment says it writes nothing.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `config-1/f1` at `crates/gui/farhelm-gui/src/settings/transfer.rs:197`.

Commit `25e8eba9fd0a6a1fdd150b2435289d46571e229f` (retains an inaccurate guarantee in a rewritten ownership comment)

Source only. crates/gui/farhelm-gui/src/settings/transfer.rs:197-200 describes dropping the page as preventing a write.
crates/farhelm-helm-client/src/transfers.rs:520-528,565-572 drops the waiting future, but 816-828 starts a blocking
writer which continues independently, as its own comment explains. R-5YFKT covers an unanswered panel, not a chosen
destination after handoff. Limit the comment to cancellation of the wait and cite the handoff. No change to runtime
behavior needed.

Suggested bucket: other, misleading lifecycle contract for future changes.

Confidence: confirmed by source.

Possible cover: R-EYM56 covers runtime reset reporting only.

Proposed drop: none
