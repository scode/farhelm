# Skydive tells the operator to stop before the Finder check needed to classify one missed zoom

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The release test can blame the app for one lost double-click before the operator can check whether the gesture reached
the test Mac.

## Details

Independent check. Main skydive_assignment.py:134-149,293-302 explicitly permits Check Finder at F19 and still requires
stopping on STOP. Pinned trial_commands.py:405-409 and skydive_control.py:85-91 emit and honor STOP for failed
measurements. The cited main instructions do not establish that the panel actually emits Check Finder after one miss, so
full coverage remains unverified.

### Source from `release-checks/f1`

Change under review: a1422a1f15ae20b274f44cc3875d13e9aebfa67e

Location: `releasing/mac-vm-test/skydive_assignment.py:142`

Under releasing/mac-vm-test/, skydive_assignment.py:132-144 requires OK for each marker and moves the Finder check after
the final button. For one missed toggle window_geometry.py:214-219 raises NoGestureEffect at frame19 via
skydive_commands.py:470-472. trial_commands.py:299-309,408-409 and skydive_control.py:85-91 produce STOP instead of OK.
The assignment at :292-301 requires immediate stop and never explicitly permits input after this STOP. Without a blocked
row, skydive.py:178-181 records a product failure. test_skydive.py:316-334 supplies the blocked reply directly,
bypassing the panel. Give this specific final measurement a separate delivery-check signal with explicit Finder
instructions and preserve the measured trace for host judgment. Keep STOP for unrelated errors and cover the actual
panel response. Distinct from l8, which concerns guest-native classification.

Suggested bucket: other, release tooling only. Confidence: confirmed by source for the contradictory instructions and
response, operator interpretation varies.

Possible cover: none

Proposed drop: none
