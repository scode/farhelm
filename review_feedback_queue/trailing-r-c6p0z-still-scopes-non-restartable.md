# R-C6P0Z in CONTRACT/durability-and-upgrades.md still scopes interrupted-card Replace with to non-restartable legacy sessions

Reviewed commit: b95aafaa8112f1ccda2e5e62b07b2e7a35d6cd41

## TLDR

The durability specification contradicts itself on what an interrupted resumable legacy session's recovery card offers:
one rule was updated to say every legacy session gets Replace with, while the rule it cites still says only
non-restartable legacy sessions do.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### R-C6P0Z in CONTRACT/durability-and-upgrades.md still scopes interrupted-card Replace with to non-restartable legacy sessions

Reviewer record `retired-cursor-and-experimental-labels/f1` (finding, log line 1); location:
`CONTRACT/durability-and-upgrades.md:134`.

Reviewed commit: b95aafaa8112f1ccda2e5e62b07b2e7a35d6cd41 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: The durability specification contradicts itself on what an interrupted resumable legacy
session's recovery card offers: one rule was updated to say every legacy session gets Replace with, while the rule it
cites still says only non-restartable legacy sessions do. Details: Commit b95aafaa8112f1ccda2e5e62b07b2e7a35d6cd41
updated R-2DFP2 in CONTRACT/durability-and-upgrades.md (lines 301-303 at eb65f30ac97ace103892d916d4adaabb1ef9858b) from
"For a legacy session that cannot restart (R-C6P0Z)..." to "For any legacy session (R-EY4Z6, R-C6P0Z) or a session that
selected or declared Cursor (R-HPYP7) or old Grok (R-FYFY9), the card offers Replace with in place of Replace. A legacy
or old Grok session can still offer Restart if resumable (R-TXQH8, R-RQBTB)." However, it did not update R-C6P0Z in the
same file (line 134, with no separate body text at lines 602-605): "R-C6P0Z: An interrupted legacy session that cannot
be restarted offers Replace with in place of Replace." Because R-C6P0Z is the rule specifically titled "An interrupted
legacy session's card" and is cited directly by R-2DFP2 for "any legacy session", a reader following R-C6P0Z would
conclude a resumable interrupted legacy session offers plain Replace instead of Replace with (which R-EY4Z6 refuses).
Verification: inspect CONTRACT/durability-and-upgrades.md lines 134, 301-303, and 602-605. Fix: update R-C6P0Z's summary
line to remove "that cannot be restarted" (e.g. "An interrupted legacy session offers Replace with in place of Replace,
alongside Restart when resumable (R-TXQH8, R-2DFP2)") and cite
a_resumable_legacy_session_offers_restart_but_only_edited_replacement in R-C6P0Z's enforced_by list.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `retired-cursor-and-experimental-labels/f1` (finding), group `retired-cursor-and-experimental-labels`, findings log
  line 1
