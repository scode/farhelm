# The late Replace test would pass with the new session ID omitted

Reviewed commit: 97fc9400835393a1c13b82d7d4d20a466192b50b

## TLDR

The test cannot detect losing the identity of the session the user must find after a partial Replace.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-2/f1` at `crates/farhelm-helm/src/sessions_tests.rs:2786`.

sessions_tests.rs:2785-2795 checks contains("replacement") and the fixture at :3160-3173 uses that ordinary word as the
ID. sessions.rs:5605-5609 already says "created replacement session" before interpolating the ID. Removing that
interpolation leaves both checks true. Give the fixture a unique ID absent from the prose and check it for both refusal
and lost removal answer (:2825-2839). This is independent of l8.

Suggested bucket: other, test gap in the two-ID promise.

Confidence: confirmed by source.

Possible cover: R-WBB7X.

Proposed drop: none.
