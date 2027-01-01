# A matching Clear refusal after a Guarded failure leaves Restart withdrawn

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Claude can decline to clear the chat, yet Farhelm still leaves the saved conversation unavailable for Restart if the
exchange failed before the refusal arrived.

## Details

Review report launch-2/l8 on 181c18e1fa24a35425e53e3208daa1de0a754f12

In crates/farhelm-supervisor/src/direct_agent/, claude-v2.mjs:892–895,1034–1037 can report removal of Clear and refuse a
command already sent against the earlier list, without forwarding it. A concurrent Guarded mode conflict
(claude/mod.rs:557–564) closes input while retaining confirmed and clearing (:264–281). Event output continues after
failure, but :339 discards the matching ClearRefused before :429–439. Thus claude/runtime.rs:309–333 keeps the capture
withdrawn even without reset or loss. Compare the same two reports in reverse order. Process a matching refusal in
Requested before the failure catch-all, preserving failure, gap and reset guards, without releasing input.

Suggested bucket: other, requires coincident changes and does not establish loss of the vendor record.

Confidence: likely, the individual reports and handlers are explicit, their coincidence on a live SDK is unverified.

Possible cover: R-K32D7 requires restoration on a definite refusal. R-BWGME keeps the confirmed conversation after
failure unless retired by reset or lost output.

Proposed drop: none
