# The first-frame tooltip test models a main-agent request where it claims to cover a child’s request

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test can pass if tooltip suppression works only for permission requests from the main agent. It still detects a
stale card on the generic row removal path.

## Details

Review report chat-2/l8 on b16d5820cf1f01f704c6e14749b92d8b46495cb3

In crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs:352-353,380-390, the fourth child moves into view as
Waiting, but tests.rs:7286-7292 creates a request with child false. The asserted bar alone does not distinguish the two.
Compare tests.rs:1643, transcript.rs:1989-1996 and view/subagents.rs:29-43. A regression gating withdrawal on
root_permission_waits instead of every request would pass the request case. Set the flag on the request and assert the
incoming origin. Keep the disconnected case.

Suggested bucket: other, test premise only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
