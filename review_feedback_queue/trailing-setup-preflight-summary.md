# The setup progress summary permits assigning a preflight failure to an unstarted step

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Someone implementing the summary alone can show that an installation step failed when setup stopped before it began.

## Details

Review report provision-1/f1 on 6bbe909d6de31ecb7eeea06566d267032165a80d

R-ZCG2R ends its summary with “failure opens it.” This change adds the obligation to put preflight errors on the run and
step errors on the failed step only in the detail. Opening the row and marking the first planned step failed for a
preflight refusal satisfies that summary while violating lines 562-563. Compare the changed preflight case with
a_failed_setup_opens_its_row_with_the_step_and_the_reason. State both locations in the summary.

Suggested bucket: other, spec maintenance. No additional runtime failure claimed.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
