# A cancelled drag hides activity even when the host never resized

Reviewed commit: 83becce09e3e70b50f93d61ec2204311cf3b688e

## TLDR

A shell can print background job results yet stay idle with its old activity time after a window drag that never changed
the terminal.

## Details

Review misc-5/l2 at 83becce09e3e70b50f93d61ec2204311cf3b688e

Static review. crates/farhelm-supervisor/src/hosts/terminal.rs:2589,3414-3430,3470 coalesces an away-and-back pair into
a completed no-op. service/ticker.rs:723-728 under the same crate arms two samples on each request. At 775-805
completion with unchanged size and reflow count drops pending_resize but leaves both samples suppressed. Lines 835-853
absorb new text permanently. Even the zero-reflow case at 4701-4713 asserts missed activity after completion despite the
test title. Check that assertion against R-R1Z4Y (service/status/CONTRACT.md:439-443), which requires actual size
change. Keep request tracking for input but apply redraw suppression only on evidence of a reflow, preserving any
previous genuine window. Synthesis: prior note_size only armed on a sampled size difference.
hosts/terminal/tests.rs:3046-3072 explicitly holds the pump in reconnect and checks zero reflows with an input fence. In
ticker.rs:4708-4719 one speculative baseline is spent before completion, so just one remains in that test. Without that
intervening sample both remain. This concerns change counting without input, not an anchored reading or the separate
startup gate.

Suggested bucket: other, intermittent status error. Confidence: confirmed from source.

Possible coverage: R-HSP22 is general, R-R1Z4Y describes changed sizes only.
