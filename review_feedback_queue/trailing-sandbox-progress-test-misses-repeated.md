# Sandbox progress test misses a repeated step announcement when only the detail message changes

Reviewed commit: 719b5c455a84a15f324b9fdff27e7c7141fb9a54

## TLDR

A screen reader could repeat the current step on each progress update without the test noticing.

## Details

Review hosts-3/f2 at 719b5c455a84a15f324b9fdff27e7c7141fb9a54

The test promises that a new message announces neither step nor explanation again. Under crates/gui/farhelm-gui/src,
launcher/sandbox_view_tests.rs:2424-2459 compares words and politeness for both but compares AccessKit identity only for
the explanation. test_support.rs:1135-1166 distinguishes a repeated live label on a fresh node from a redraw. A step
label keyed by the changing detail would pass these assertions, and the ordinary launch timer test changes only time.
Compare the label's node id across the same message push too. This is a gap in the assertion, not evidence of repeated
speech in the app.

Suggested bucket: other, regression coverage. Confidence: confirmed by source.

Possible coverage: none
