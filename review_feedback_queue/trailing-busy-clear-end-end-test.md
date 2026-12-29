# The busy-clear end-to-end test stops counting at the first refusal, so a duplicate passes

Reviewed commit: 8bf83ef567f1f359fd0ddcfab39a91f64626d4e1

## TLDR

The test would miss a viewer receiving two refusals for one clear command.

## Details

Review messages-3/l3 at 8bf83ef567f1f359fd0ddcfab39a91f64626d4e1

In crates/farhelm/tests/e2e/direct_agents.rs:1993–1997 the test promises one refusal and no queue change. Lines
2010–2027 check both upon seeing the first refusal. Trace until at 309–315 into direct_viewer.rs:178–187 and 139–154.
Each iteration appends only one message and checks the condition before reading another. Even a duplicate already
waiting in the next frame cannot affect the count. Refusals can also overtake updates under R-HCKBW. Lines 2029–2046
read further frames and verify eventual delivery in the same conversation, but never recheck refusal count or the queue
event sequence. Assert the single refusal again after reading through the queued prompt's answer and check that only the
expected dispatch transition occurred. For strict absence use a drained stream or check at the producer.

Suggested bucket: other, a test blind spot. Confidence: confirmed from source. No duplicate observed or alleged in
production.

Possible coverage: none
