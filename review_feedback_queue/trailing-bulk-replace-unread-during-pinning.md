# Bulk Replace can miss unread output reported during child pinning

Reviewed commit: c4fdb9b29fb7d66a5fa3da97435c58aae5b2eef0

## TLDR

A marked session can be deleted as having no conversation even after Farhelm learned it had more agent output to read.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `restart-1/l5` at `crates/farhelm-supervisor/src/direct_agent/runtime.rs:4549`.

Under crates/farhelm-supervisor/src/, direct_agent/runtime.rs:4527–4529 resets unread on reconnect to a published core
caught up to the first Info. hosts/terminal.rs:2826–2837 gets another Info, which can now report the first conversation
reply in the journal, then asks again. If the host dies between replies, the error at runtime.rs:4558 bypasses 4585 (the
later #6258 fix covers only successful pins). retire at 4082–4083 checks the old core's old replay_end, not the
intervening answer. Gone with no known conversation or capture and no unread flag therefore passes the marked
replacement checks (service/core.rs, check_bulk_replace, both halves), violating
crates/farhelm-proto/CONTRACT.md:563–568. Trace the first successful pin query followed by failure, unlike the test
which advertises output from the start. Record each observed end before another await, or conservatively refuse on
incomplete pin until replay resolves it. Also account for inherited-input polls at runtime.rs:4789–4796,2165–2183 which
ignore end. Caller verification: crates/agent-host/src/host.rs:917–940 supplies the current journal end on each query.
On the following failed connection, direct_agent/runtime.rs:3968–3986 retires to Gone, counted as ended at 2685
and 2763. With the matching ended guard and no capture, crates/farhelm-proto/src/lib.rs:1571–1585 permits replacement.
service/core.rs:9845,15079–15181 and service/handlers.rs:1435–1446 use this reading before creation and teardown,
including service/teardown.rs:820–821 removal of attachments. This finding rests on the intermediate pin answer,
independently of polling.

Suggested bucket: highest because a marked Replace can delete the original session and attachments without establishing
eligibility. The unread conversation itself may already be unrecoverable.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
