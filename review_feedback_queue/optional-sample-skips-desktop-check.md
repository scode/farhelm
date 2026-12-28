# A missing old-session sample also disables the importer’s app continuity check for that step

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The host can accept the main upgrade checks despite a contradictory app identity in the optional session check.

## Details

### Source from `release-checks/l4`

Change under review: 12df0656acb161d6b36a1c1d3cc1e62d518010af

Location: `releasing/mac-vm-test/skydive.py:152`

All Python references are under releasing/mac-vm-test/. skydive_commands.py:419-429 verifies and saves the app before
old_sessions can report unavailable at 234-238. trial_commands.py:301-307 retains the observations. skydive.py:152-153
skips the entire successful unavailable step before lines 159-166, so even a different process between old-remote and
select-update goes unchecked. trial.py:248-263 compares monitor identities only during pending to restarted. Under
#6413's explicit independent export check (skydive.py:121-124), only the missing session proof should be exempt.
Validate the version and desktop before omitting the unavailable seed from completed, and cover both matching and
conflicting identities. This concerns contradictory evidence, not an observed crash.

Suggested bucket: other, maintainer release checks only. Confidence: confirmed (source analysis only).

Possible cover: none

Proposed drop: none
