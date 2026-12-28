# Progress still promises pending feedback and announcements after an earlier P0 failure blocks both

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The maintainer sees two checks as still ahead even when the release test can no longer run them.

## Details

### Source from `release-checks/l6`

Change under review: a1422a1f15ae20b274f44cc3875d13e9aebfa67e

Location: `releasing/mac-vm-test/brick_transition.py:143`

All Python references are under releasing/mac-vm-test/. BRICK-TEST.md:330-332,958-968 requires naming blockers
immediately. brick_test.py:2273-2275 puts both P2 rows on the installer pair. Fresh or updater failure already blocks
both via brick_test.py:2017-2022, but settle skips pending and preparing pairs (:1956-1958). brick_transition.py:143-150
returns Not yet run before consulting dead_end for those phases. This is incomplete coverage of #6401's reporting fix,
also present before it. Check cross-pair dependencies before the phase fallback and include the originating pair and
check, since artifact-verification occurs on multiple pairs. Cover a failed fresh check with installer pending.

Synthesis: The same early return hides blocked bonus pairs as well. brick_transition.py:175-181 passes untouched bonus
pairs to check(), which prints Not yet run at :143-144. brick_test.py:2142-2147 refuses bonus after a definitive P0
failure, and :1915-1921 refuses subsequent bonus work after a failed bonus. BRICK-TEST.md:330 and :958-968 require the
actual blocker. Distinguish terminal failures from simply waiting for incomplete prerequisites.
test_brick_transition.py:184-219 checks a same-pair P0 row only.

Suggested bucket: other, maintainer release checks only. Confidence: confirmed (source analysis only).

Possible cover: none

Proposed drop: none
