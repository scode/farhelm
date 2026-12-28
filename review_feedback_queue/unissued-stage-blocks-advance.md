# After interrupted P2 staging, collection permits cleanup but the normal advance command still refuses

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

After a failed handoff that nobody received, the coordinator cannot use the usual transition to the next independent
pair and asks for a stopped reply that cannot exist.

## Details

### Source from `release-checks/l9`

Change under review: b44d25997a645ef10d7ecb7ca1b08143adf0f109

Location: `releasing/mac-vm-test/brick_transition.py:30`

Under releasing/mac-vm-test/, skydive.py:330-336 now allows a never-issued P2 batch to finish without a pair failure.
Its synthetic reply has no stopped field. Even with a complete export, no unfinished action and all required outcomes
recorded, brick_transition.py:30-32 rejects it before checking cleanup eligibility. Both the brief (:236-245) and
advance (:65) use that gate. BRICK-TEST.md:175-184,1013-1016 distinguishes ordinary transitions from failed-pair
discard. Separate cleanup and serve remain available (brick_test.py:2447-2464,2683-2685), so coverage is recoverable.
Distinguish an explicitly never-issued staging interruption from a delivered assignment at this gate, retaining export,
interruption and ownership checks. Extend test_skydive.py:635-663 through the next-action preview. This preexisting gate
conflicts with the new tier behavior.

Suggested bucket: other, maintainer workflow with a manual fallback. Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
