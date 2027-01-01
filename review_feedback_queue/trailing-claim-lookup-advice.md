# An unsuccessful claim lookup still tells the monitor its claim is held

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When the monitor cannot tell whether the maintainer released its claim, it stops but reports that it still owns the
plan.

## Details

Review report tooling-1/l7 on 825ed4ef2a05f88a177817ac7d7a7c85a87b1af7 (retained diagnostic in the changed claim
handling)

scripts/plans-landing/landing.py:423-435 and scripts/plans-landing/test-landing.py:458-462 distinguish a failed check
from both success and release. The queue explicitly raises Failure for an indeterminate entry at
scripts/plans-queue.py:1587-1590. Trace the exit 3 covered by the test through landing.py:784,915-923,1854-1856. The
command prints the lookup failure followed by an unconditional “still held” without another read. The helper test stops
before the wrapper. This is diagnostic only, as the exception prevents the guarded operation. The parent
825ed4ef^:scripts/plans-landing/landing.py:336-340,634-640 already made this claim on status failures. The changed
handler now separates known release but retains the wrong result for the explicitly indeterminate outcome. Tell the
monitor that ownership needs checking for this case and verify the final CLI diagnostic separately from the helper
exception.

Suggested bucket: other, maintainer recovery guidance.

Confidence: confirmed by source. Actual remote ownership after a failed read is unknown by definition. No execution.

Possible cover: none

Proposed drop: none
