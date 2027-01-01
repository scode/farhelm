# Container focus regression test checks only vertical distance, while fallback uses both axes

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A layout change could let the keyboard focus test pass even if Settings loses its explicit safeguard against landing on
another Delete button.

## Details

Review report recipes-2/f1 on 1c22e4615365b64b833b31c41207660812464b5b

crates/gui/farhelm-gui/src/settings/containers_tests.rs:1218–1221,1253–1267 claims another Delete is closer than the
intended Refresh. The prior exact center equality was replaced with a comparison of absolute y deltas.
crates/gui/farhelm-gui/src/focus.rs:2003–2035 ranks controls by dx² + dy². The row reserves different widths for
Deleting… and Delete (settings/containers.rs:697–720). This corrects the earlier width citation and distinguishes
reserved space from actual button bounds. Vertical distance alone cannot establish the stated premise. Compare both
squared center distances from held_at, then retain the named focus assertion. This is a test precondition gap, not
evidence that current production focus is wrong.

Suggested bucket: other, regression coverage only. Confidence: confirmed by source for the mismatch in metrics, no
runtime layout measured.

Possible cover: R-DNXMR and R-RW94D require named recovery.

Proposed drop: none.
