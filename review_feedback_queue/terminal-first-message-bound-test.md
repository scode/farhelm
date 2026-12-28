# Terminal timing tests still pass with a fixed five-second first-message timeout

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The regression tests can miss the old five-second cutoff returning on a slow upload. The current implementation uses the
correct delay.

## Details

### Source from `uploads/f1`

Change under review: affb38f03c349c480c803ca7df43947733b6c058

Location: `crates/farhelm-helm-client/src/terminal/tests/catch_up.rs:64-142`

Source only. Compare crates/farhelm-helm-client/src/terminal.rs:415-417,855-858 with
crates/farhelm-helm-client/INTERNALS.md:9-11,29-39. A fixed five-second grid wait would accept the one-second delay with
replay_idle set to 200 ms in src/terminal/tests/catch_up.rs:109-141. With pongs the silent test at lines 64-94 sets a
1.5 s watchdog but allows 10 s, so five seconds passes there too. Without pongs src/terminal/tests.rs:1088-1125 lets the
independent ping watchdog end the attempt after about 270 ms and only checks the retry events. The default UI watchdog
test in src/channel/tests.rs:618-623 does not check the grid codec. The tests do catch direct reuse of replay_idle. Pin
the grid first-message wait to both the default 30 seconds and a distinct configured watchdog value, or use a controlled
clock to check both sides of the deadline.

Suggested bucket: other, regression coverage only.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
