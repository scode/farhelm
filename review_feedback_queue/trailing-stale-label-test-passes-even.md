# The stale-label test passes even when its Undo copy cannot be restored

Reviewed commit: 9e386243f899c7ac9079aad750418193a9baa634

## TLDR

The test verifies the Undo notice but would pass if Undo sent a template the helm cannot save.

## Details

Review launch-4/l3 at 9e386243f899c7ac9079aad750418193a9baa634 (modified test)

Source only. Separating the verified test limitation from the live hypothesis.
crates/gui/farhelm-gui/src/templates/leave_tests.rs:1147-1176 injects Restorable on a command containing a zero-width
space, bypasses the footer, never pushes removal and asserts only notice visibility. editor.rs:1034-1044 saves that same
invalid copy for Undo. dialog.rs:847-875 would first see a taken name without a removal push, then after removal would
submit a copy rejected by crates/farhelm-helm/src/templates.rs:150 and crates/farhelm-proto/src/launcher.rs:895-904.
Test a valid same-name agent edit through the shown footer, push removal and verify the Undo request body against the
expected loaded copy. Keep permanent-to-repaired coverage for the opposite direction.

Suggested bucket: other, coverage only. The test's stated narrow notice assertion works, but does not establish
successful restoration. Confidence: confirmed from source.

Possible coverage: R-NNAQK requires the offer, R-TSDZ2 describes what is restored.
