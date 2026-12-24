# An agent that answers with another protocol version is driven as version 1 instead of refused

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If Antigravity stops speaking the version of its protocol that Farhelm knows, Farhelm does not say so. It carries on as
if nothing had changed, and the user sees whatever confusing failure or missing output follows.

## Details

Bucket: `other`. No data or security consequence was established, and no released agent is shown to trigger it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-direct-acp-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover for triage: FILTER.md's unestablished-route filter, since no released agent
is shown to answer with another version (TODO.md records `agy acp` answering 1 even when offered 2). Not applied,
because the missing check itself goes against R-EF0DR. The audit note in efforts/direct-agent-experience.md states the
gap but accepts nothing.

Location: `crates/farhelm-supervisor/src/direct_agent/acp.rs:3509`.

begin (acp.rs:4684-4706) offers protocolVersion 1 (ACP_PROTOCOL_VERSION, acp.rs:164). ACP lets the agent answer with a
different version it supports, and says a client that cannot speak that version should close the connection and tell the
user. InitializeResult (acp.rs:1156-1161) reads only agentCapabilities, and the Initialize arm of on_response
(acp.rs:3509-3520) opens the session whatever version the answer names. A search for protocolVersion and
ACP_PROTOCOL_VERSION in the module finds the one send and test replies that all say 1, so nothing checks or tests a
mismatch. The governing rule is CONTRACT/global.md R-EF0DR: a configuration Farhelm does not support is refused with a
clear message rather than left to undefined behavior, except the cases listed there, and this is not one of them.

Verify: read the two places above.

Fix: read protocolVersion from the answer, fail the start through AcpDriver::fail with both versions named when it is
present and not 1, and add a driver test.

Suggested bucket: other. No data or security consequence was established: Guarded still needs an explicit confirmation
before any prompt goes. Confidence: confirmed that the check is missing; that any released agent answers with another
version today is not shown (efforts/direct-agent-experience.md:266-267 records agy 1.6.3 on protocol 1).

possible_cover: efforts/direct-agent-experience.md:2337-2340 states that Farhelm 'doesn't check the returned version',
and its 'Decisions for review' recommends 'Reject incompatible negotiation and conflicting reopen IDs'. That is an audit
note for the maintainer, not a rule that accepts the behavior. R-EF0DR is the rule broken.
