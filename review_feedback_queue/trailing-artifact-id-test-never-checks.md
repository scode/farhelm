# Artifact ID test never checks that a partial list prevents the first download

Reviewed commit: c2752e78536ef9b78493d9546554ff8fa0e1c60c

## TLDR

The release test can pass even if assembly starts downloading archives before noticing a later builder supplied no ID.

## Details

Review release-1/l5 at c2752e78536ef9b78493d9546554ff8fa0e1c60c

releasing/test-candidate.py:52-58 checks malformed scalar values in isolation and passes only duplicate, nonempty IDs to
collect. In releasing/candidate.py:124-130 all IDs are checked before the loop. Moving format validation to fetch alone
(which already checks at line 97) while retaining duplicate rejection would leave both assertions green. The missing
observable is zero calls to fetch for a collection whose first builder supplied a valid ID and a later one supplied an
empty ID. Assert both the refusal and that fetch was never called. The retry test at releasing/test-candidate.py:145-177
exercises verdict, downstream of collection.

Suggested bucket: other, a test coverage gap. Current code checks IDs up front. Confidence: confirmed by source.

Possible coverage: R-WEVMD requires missing outputs to block publication, which still happens.
