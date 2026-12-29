# Managed Mac window check accepts a pass without any of the required control interactions

Reviewed commit: 88f7caf3498b0f3b0ab80b0a9073ac4e9c385371

## TLDR

A release test can report success without checking whether dragging a tab or Delete moves the window, or whether the
window stays put when Settings closes.

## Details

Review focus-2/l4 at 88f7caf3498b0f3b0ab80b0a9073ac4e9c385371

At range end releasing/mac-vm-test/checkpoint_contract.py:522-557 requires a measurement after each control input
including the final close. guest_tester.py:650-680 validates gestures through S7 only and requires just a measurement
for each screenshot thereafter. window_geometry.py:162-174 checks whatever later frames exist. The new positive test
test_guest_tester.py:273-290 sends no control gestures at all after S7 and appends a duplicate last measurement without
a matching event. This is a gap in the new validation and fixture, also possible under the earlier validator. Verify by
inspecting the passing case's emitted events. Require the three control drags, intervening clicks and corresponding
frame queries in order, including close after S10, while leaving visual target judgment to the tester. Add negative
cases omitting those operations.

Suggested bucket: other, maintainer test coverage only. Confidence: confirmed by source, no execution.

Possible coverage: guest_tester.py:634-640 leaves visual targets and states to tester but does not exempt missing
gestures.
