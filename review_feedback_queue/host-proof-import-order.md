# The startup test can pass after the helper imports the SDK before checking trust

Reviewed commit: b7a92c34bc4bee8eb61a847f7672ba220d9197c8

## TLDR

The check can miss a regression in when the fixture loads the SDK. The current helper orders these steps correctly.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review host-proof/l4 at `scripts/claude-host-proof/inside.ts:86`.

scripts/claude-host-proof/inside.ts:46-62,106-107 observes a marker only from a substitute callback passed directly to
withStartup. The real helper subprocess at lines 65-90 checks exit, stdout, the error text and absence of peer.json. In
scripts/claude-host-proof/sdk.ts:70-85 import and provider creation are separate. A successful silent import moved ahead
of withStartup in start would change none of those observations because provider creation would still be skipped and the
substitute callback test never calls start. Verify by comparing the two call paths. Instrument the SDK module load in
the actual helper subprocess with an inert test module via an import map and a positive control for the same path.

Reviewer priority — other, a gap in maintainer test coverage. Confidence: confirmed by source, no execution.
