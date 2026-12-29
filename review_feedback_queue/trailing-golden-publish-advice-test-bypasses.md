# The golden publish-advice test bypasses the decision it claims to verify

Reviewed commit: b340378df6c1fe08b12e09175182abe506ac854d

## TLDR

The tests can pass even if a failed, partial, or differently rendered run starts recommending publication.

## Details

Review tooling-1/f2 at b340378df6c1fe08b12e09175182abe506ac854d

scripts/boat/boat-tests.ts:1197-1204 claims to check which runs get a publish command but supplies the final true and
false decisions directly. The actual selection at :954-956 could always pass true without affecting either that
assertion or the separate rendererNote checks at :1190-1195. The negative check also only rejects --captures, missing
the bare publish command the comment warns against. Move eligibility into the tested helper or call the decision with
the raw run conditions and check for absence of the publish command. The current eligibility expression itself looks
correct.

Suggested bucket: other, maintainer test coverage. Confidence: confirmed by source.

Possible coverage: none
