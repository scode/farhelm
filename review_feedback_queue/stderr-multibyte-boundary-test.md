# The long stderr test never puts the cut inside a multibyte character

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The test can pass if the code that prevents a crash on a split character is removed. The current implementation handles
this case.

## Details

### Source from `reconnect/f3`

Change under review: 5fa3938cbe970d2769503828e8c0e72492269dc0

Location: `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1132-1134`

crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1079-1081 claims character-boundary coverage. At :1132-1134
the input is exclusively two-byte é. In runtime.rs:221-231,428,1223-1233 the 512-byte retained head and the 400-byte
limit minus the 10-byte marker both fall exactly between characters. The boundary loop therefore never backs up, and a
direct slice at byte 390 passes the same assertions. Verify by comparing byte offsets. Offset the repeated text by one
ASCII byte and assert the exact retained prefix and marker, so skipping the boundary adjustment would fail. This
corrects the earlier synthesis assessment of UTF-8 coverage.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source and byte counts.

Possible cover: none

Proposed drop: none
