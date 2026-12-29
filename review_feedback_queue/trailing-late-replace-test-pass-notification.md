# Late Replace test can pass before the notification writer finishes

Reviewed commit: 90c2dd38e1ed7b12fc805cc2e3eb847406159a41

## TLDR

A regression posting a false failure after a successful late Replace could pass this test on a busy machine.

## Details

Review navigation-2/l7 at 90c2dd38e1ed7b12fc805cc2e3eb847406159a41

crates/farhelm-helm/src/sessions_tests.rs:3199–3231 waits for the deletion mark to go, then 3373–3377 sleeps 250 ms and
samples the store. The mark in sessions.rs:6488 ends with finish_replacement, before the route builds the result at
6672–6697. At 4649–4652 the result goes through a channel to a separate task at 4676–4695 that may still be pending at
the sample. sessions_tests.rs:4343–4347 joins only the supervisor peer. Verify by tracing ownership of the mark and the
two tasks. Await a test-only completion signal at the end of this operation's late handler before reading notices.

Suggested bucket: other, test coverage only. Confidence: confirmed from source, no observed test failure.

Possible coverage: R-068V0 requires an empty feed in this case.
