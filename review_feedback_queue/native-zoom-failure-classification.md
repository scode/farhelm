# Guest-native release checks can still classify a complete broken zoom trace as unavailable

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The same measured failure that Skydive reports as broken can be recorded as inconclusive in the native runner.

## Details

Independent check. Main guest_tester.py:725-736,759-761 checks both statuses and promotes FrameViolation to failure.
Pinned window_geometry.py:209-219 raises generic RuntimeError for multiple misses. The cited main source does not
establish that multiple misses now raise FrameViolation rather than MissedToggle or generic RuntimeError. The latter two
can preserve could-not-run.

### Source from `release-checks/l8`

Change under review: a1422a1f15ae20b274f44cc3875d13e9aebfa67e

Location: `releasing/mac-vm-test/guest_tester.py:305`

All Python references are under releasing/mac-vm-test/. BRICK-TEST.md:708-711 and RECIPE.md:316-317 require failure for
multiple missed toggles in a complete trace regardless of Finder. guest_workflow.py:566-567 supplies
checkpoint_contract.py:568-574, which does not state that exception. guest_tester.py:305,384-390 only runs the new
geometry check for pass, where any contradiction becomes TesterError. A could-not-run answer bypasses it, including at
:656-665, unlike skydive.py:171-181. The geometry tests at test_window_geometry.py:146-174 call the helper directly.
Assess complete, validated native traces independently of the UI status, separating missing measurements and
NoGestureEffect from established zoom failures. Cover the unavailable result through the native importer. This is an
incomplete extension of #6401's check to its other caller.

Suggested bucket: other, maintainer release checks only. Confidence: confirmed (source analysis only).

Possible cover: none

Proposed drop: none
