# An edited ordinary plan can bypass the expedited plan on an obsolete independence decision

Reviewed commit: d5d29cf50d3fcfb1a5a297c3a783450e916c8030

## TLDR

An executor can start work that now conflicts with the maintainer’s expedited plan, delaying that plan.

## Details

Review tooling-1/l3 at d5d29cf50d3fcfb1a5a297c3a783450e916c8030

scripts/plans-queue.py:667-671 permits revisions to pending goals. After the executor compares A with expedited B, a
planning change can expand A into B’s scope without changing its slug or state. Status at :1592-1598 binds independence
only to B. The claim at :1074-1087 still succeeds, including when :1248-1259 rereads after a race. Compare
scripts/test-plans-queue.py:1633 which changes B only. Include the reviewed A blob in the claim and compare both on
every attempt.

Suggested bucket: other, maintainer scheduling. Confidence: confirmed by source for queue admission.

Possible coverage: none
