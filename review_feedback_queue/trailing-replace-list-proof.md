# Lost-reply advice can mistake an unrelated or failed session for completed replacement

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

An agent can report success and continue replacing other sessions even though the requested program never started.

## Details

crates/farhelm/src/agent_instructions.rs:337-350 says “only if”. crates/farhelm-proto/src/lib.rs:3799-3803 positively
says the replacement finished. A failed launch can leave a new ID in that folder with the requested title
(crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs:642-692). The original remains independently
deletable. If the answer is lost and the user removes the original, even a complete refreshed listing can match. An
unrelated identical session is also possible (CONTRACT/session-creation.md:820-822). Compare
crates/farhelm-helm/src/agent_requests.rs:6172,6260-6282 and its CONTRACT.md R-Y95TV. There is no request association or
create result in that projection. Advise stopping and reporting ambiguous results unless independently confirmed. Align
the spec and manual. No broken peer is needed. The test at crates/farhelm/tests/agent_cli.rs:1889-1897 pins the
condition wording. Update it and replace the proof claim at crates/farhelm-proto/src/lib.rs:3794-3798 with references to
R-YMJV2 and R-66SF7, retaining the reason to share the remedy. Also qualify CONTRACT/agent-cli-core.md:94-97 with the
instruction from lines 542-547 to stop and report when only the original remains.

Suggested bucket: other, incorrect recovery advice with no established loss. Confidence: confirmed by source for the
unsupported inference. No runtime observation or assumption of actual agent reliance.

Possible cover: R-YMJV2 CONTRACT/agent-cli-core.md:533-548 and R-66SF7 crates/SHARED/agent-relay.md:432-439 prescribe
the check without accepting false positives.

Introduced in e29a88bd270abf1c55366c423aafecbf734f3d90 (later edit to 225ab31000b74494938d419b7c2ada867d1b1373).

Trailing review relay/l5, request/l3.
