# A widened set of pinned rules can still leave the file’s main line unmarked

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Reviewers scanning file lines can miss that a follow-up requires reading additional rules. Only an alternate reason and
the top note show the change.

## Details

### Source from `maintenance/l4`

Change under review: 0508cbf6abb8d89a28e642e1cc80d611e0b94e30

Location: `scripts/spec-for:3421`

scripts/spec-for:148-153 promises the main reason is marked for widened pins. Follow the existing case at
scripts/test-spec-for.py:5853-5867 in normal path order. pin_a remains first
(scripts/spec-for:2245-2247,2266,2299-2304), pin_b is new. Lines 3372-3378 detect widening and 3415 marks the first
reason, but 3417-3421 replaces the marked list with only pin_b. Equal head entries keep the unmarked pin_a primary at
3210-3211,3242-3252,3575-3576. The test checks only pin_b's mark. Mark the final primary after merging for escalation,
remapping or widening, and check it in that test. The rule set itself and newly_routed remain correct.

Suggested bucket: other, maintainer tooling only. Confidence: confirmed by source inspection, no runtime observation.

Possible cover: none

Proposed drop: none
