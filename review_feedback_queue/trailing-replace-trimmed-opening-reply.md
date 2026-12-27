# Marked Replace treats a trimmed opening reply as fully read once replay crosses the gap

Reviewed commit: c4fdb9b29fb7d66a5fa3da97435c58aae5b2eef0

## TLDR

After a chat agent’s opening reply falls out of the host’s journal, marked Replace can delete the session and its
attachments without knowing whether it had a conversation.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `restart-1/l8` at `crates/farhelm-supervisor/src/direct_agent/runtime.rs:894–896`.

Source only. Under crates/farhelm-supervisor/src, consider a new session without a capture, with session/new already
sent. During a disconnect the reply and enough later output to trim it arrive. crates/agent-host/CONTRACT.md:406–424
gives the resulting gap, explicitly saying the missing bytes cannot be reconstructed. direct_agent/runtime.rs:1185–1224
advances offset across the missing bytes. direct_agent/acp.rs:5655–5661 fails startup on that gap, leaving no
conversation ID. Once the retained suffix is consumed, runtime.rs:894–896,4681–4687,3754–3764 report no unread output.
Even if the host then dies, :4082–4083 saves no uncertainty. A matching ended guard with no capture then passes
service/core.rs:15079–15181 and crates/farhelm-proto/src/lib.rs:1571–1585. R-M429Y requires refusing an unverifiable
source. Trace a gap spanning the opening answer followed by catch-up and host loss, unlike the behind-offset cases in
runtime/tests.rs:10718. Retain uncertainty when a missing span could contain the opening reply, separate from the byte
cursor, until positive evidence resolves it. Further check: the host can advertise the bytes before trimming them if
output continues between Info and Read. The shared journal can trim stdout under stderr load
(crates/agent-host/CONTRACT.md:410–424). A stderr suffix advances the offset to the end at
direct_agent/runtime.rs:1023–1032. direct_agent/acp.rs:1846–1866 fails the opening without recovering an ID, and
:5902–5906 reports only a known session ID. Thus even without interpreting a gap as new output, bytes previously known
to exist are skipped. This needs no forged or malformed message.

Suggested bucket: highest because an ineligible replacement removes the original session and its attachments
(service/teardown.rs:805–821). The missing reply itself was already lost.

Confidence: confirmed by source for the gap and eligibility result. The ambiguity is whether the word “read” includes
skipped bytes, which cannot verify the source.

Possible cover: R-G7KCV permits trimming, but does not authorize marked replacement after losing the answer. Distinct
from l5, which needs a failed pin.

Proposed drop: none
