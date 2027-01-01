# Landing tests would miss branch pushes before the records guard or on a completed rerun

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The monitor could change PRs before saving its record or push again after completion without breaking the tests meant to
prevent that.

## Details

Review report tooling-1/l3 on 6658412700db4926d22d6fe497eb4340f03fadf4

scripts/plans-landing/test-landing.py:879-884 checks the failure and subjects() (608-609), which only reads main. At
886-904 before_step also observes only main moves (531). Neither observes PR retargets (512-514) or the branch push in
scripts/plans-landing/landing.py:790-792. Moving the records guard at 857 to just after that push would still satisfy
the first test. Record calls to retarget and jj git push in the fake and assert neither happened on these paths. Include
a base needing correction to exercise retargeting. Synthesis extends this to
scripts/plans-landing/test-landing.py:850-861 which promises refusal before pushing but checks exceptions and main only.
At 893-905 even skipping the final merged-state wait still produces the expected output if ALL-MERGED prints
immediately. Assert the lag was actually exhausted and observe push attempts directly.

Suggested bucket: other, test coverage gap only.

Confidence: confirmed by source. The current guard precedes publication.

Possible cover: none

Proposed drop: none
