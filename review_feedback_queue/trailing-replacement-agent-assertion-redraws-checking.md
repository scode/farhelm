# The replacement agent assertion redraws before checking the claimed first frame

Reviewed commit: 524987b3706ec5a078a3d5cc6f10451bbd33e48e

## TLDR

The test could miss a brief display of the previous agent immediately after replacement. No product failure observed.

## Details

Review messages-16/l5 at 524987b3706ec5a078a3d5cc6f10451bbd33e48e

crates/gui/farhelm-gui/src/session_pane/tests.rs:9154-9178 promises the first frame but settles after the listing change
and uses assert_prompt_agent at 8584-8589. test_support.rs:935-940 calls frame at 829-832 which explicitly redraws at
338-341. A first render with stale identity corrected on a deferred redraw would pass. The attaching assertion still
detects waiting until the first snapshot. Enable driver capture before the change and inspect the first frame containing
the replacement without requesting another redraw, or narrow the stated guarantee to before snapshot.

Suggested bucket: other, narrow test coverage gap. Confidence: confirmed by source.

Possible coverage: none.
