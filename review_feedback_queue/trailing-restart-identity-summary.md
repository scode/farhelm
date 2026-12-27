# Restart identity summary omits refusal of a different conversation reported by the agent

Reviewed commit: 293cfbabe701594c58ffea5b3f841ba9c86cec8f

## TLDR

A reader implementing Restart from the product summary could save a different conversation when a resume names one.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/f4` at `CONTRACT/sessions-restart.md:93`.

CONTRACT/sessions-restart.md:93-94 describes the accepted report as “for a directly integrated harness, the conversation
its protocol reports”. Lines 458-460 say “except that a resume or load answer naming another conversation than the one
asked for is refused and fails the start”. A resume of one ID explicitly returning another meets the summary's
protocol-report test yet must fail. Add the mismatch exclusion or point to that case in R-A6JEC. Source review only, the
supervisor already checks the reply.

Suggested bucket: other for an incomplete product summary.

Confidence: confirmed.

Possible cover: R-A6JEC summary includes the check but the product summary does not reference it.

Proposed drop: none
