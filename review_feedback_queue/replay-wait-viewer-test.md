# Widening the viewer deadline also relaxed coverage of the supervisor’s unchanged replay wait

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A longer delay on the host before showing a recovering terminal can now pass the test even if it exceeds the host’s
promised wait.

## Details

### Source from `uploads/l3`

Change under review: affb38f03c349c480c803ca7df43947733b6c058

Location: `crates/farhelm-supervisor/src/service/grid_stream/tests.rs:482-490`

crates/farhelm-supervisor/src/grid/CONTRACT.md:85-88,155-158,166-172 still requires up to three seconds then one. In
crates/farhelm-supervisor/src/service/grid_stream/tests.rs:457-500 the paused-clock test derives its lower bound from
production constants (grid_stream.rs:203,218,533,549), and changed its upper bound from 5 to 30 seconds. The enclosing
timeout at tests.rs:32,482 is ten seconds. A five-second catch-up plus one second for size would satisfy both assertions
and used to fail. Retain a separate tight upper bound around four seconds with timer tolerance, or independently pin
each wait. This concerns the supervisor, independent of the client timeout in f1.

Suggested bucket: other, lost regression coverage. The shipped waits are correct.

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
