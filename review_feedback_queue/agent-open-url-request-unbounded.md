# An agent's open-link request is forwarded without a size check and can drop the host connection

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A program inside a session can ask Farhelm to open a link, and the host forwards that request without checking its
length. A request close to the protocol's 8 MiB message limit makes the shared connection to that host fail, which
detaches every terminal on the host until Farhelm reconnects. A slightly smaller one travels in full over the connection
that also carries typing, only to be refused at the other end.

## Details

Bucket: `other`. The disconnect needs a program that speaks the protocol itself. Sessions keep running and the helm
reconnects.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-core-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-0T985 (CONTRACT/global.md) accepts weak isolation against 'deliberate interference with
agents or those terminal hosts and agent hosts' by same-account processes. It does not name the helm connection.
FILTER.md, 'Rare, self-correcting glitches', may match the disconnect alone (no shipped client sends such a request, and
the helm reconnects), but the missing bound also applies to requests the shipped command can send, up to 128 KiB.

Location: `crates/farhelm-supervisor/src/service/handlers.rs:3921`

The frame limit is in crates/farhelm-proto/src/lib.rs:616 and Frame::exceeds_max_len (lib.rs:750). validate_agent_verb
returns Ok(()) for AgentVerb::OpenUrl at crates/farhelm-supervisor/src/service/handlers.rs:3921 (the comment leaves URL
validation to the helm), although the function's doc says it exists so agent text cannot ride 'two more shared,
byte-unbounded queues', and every other verb with free text that the reviewer read there (Notify, Prompt, Rename, the
creating verbs) is bounded. HelmLink::upcall then builds Frame::control(AgentRequest) and queues it with no
exceeds_max_len check (crates/farhelm-supervisor/src/service/agent_relay.rs:326-342). An inbound frame may be exactly 8
MiB; the forwarded frame has the same fields but the link's own req_id, which can have more digits than the sender's, so
it can go over. FrameWriter::write_frame then returns an encode error, and the writer task treats any error as a dead
connection (crates/farhelm-supervisor/src/service/connection.rs:1034-1040). reply_frame's doc (connection.rs:1068-1080)
says such a frame must be caught before it is queued because it would 'tear down every attachment sharing the
connection'. R-VNDSJ limits the URL to 4096 bytes, which only the helm checks.

Route: an AgentRequest with OpenUrl sent over the supervisor's socket with a session's own credential. The shipped
`farhelm agent open-url` takes the URL as one argument, which Linux limits to 128 KiB, so the disconnect needs a program
that speaks the protocol itself. Such a program already runs as the host's user, so this gives it little it could not do
otherwise.

How to verify: read validate_agent_verb's OpenUrl arm and upcall. Fix: apply the 4096-byte limit in validate_agent_verb,
and have upcall refuse a frame that exceeds_max_len. The helm's own request path (`request_with_receiver` in
`crates/farhelm-helm/src/client.rs`) lacks the same check and is a separate finding.

Confidence: confirmed by reading for the missing checks; the disconnect was not run.

possible_cover: R-0T985 (CONTRACT/global.md:381) in part: 'Farhelm does not provide strong same-account isolation
against deliberate interference with agents or those terminal hosts and agent hosts'. It covers deliberate interference
by a same-account program, and does not name the helm connection or excuse the missing bound.
