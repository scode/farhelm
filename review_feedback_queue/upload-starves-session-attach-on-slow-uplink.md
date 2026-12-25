# While a large file uploads over a slow uplink, other sessions on that host cannot be opened

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Attach a large file to a session on a remote host over a slow uplink, such as tethering or a basic home line. Until the
upload ends, switching to any other session on that host shows only the reconnect card. The request to open it is stuck
behind the file's data, and the app gives up after 5 seconds and asks again at the back of the line. It recovers by
itself up to 30 seconds after the upload is done. This is about terminals: a session in the Farhelm interface now waits
60 seconds for its first message (R-FCWQN), so it opens if the backlog clears within that time.

## Details

Bucket: `other`. Arguably high, since it needs only an ordinary upload and a slow uplink. But R-2N1JJ accepts the delay
itself, the rest is temporary, nothing is lost and open terminals stay attached; how much data really waits ahead of the
request is unverified.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-crate-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-2N1JJ covers the delay (work on a slow host 'may hold up that host's other work
meanwhile, terminal input and output included'), but not attempts that are abandoned and restarted for as long as the
delay lasts. R-FSQB0's detail speaks of typing only. (CONTRACT/global.md R-2N1JJ; CONTRACT/attachments.md R-FSQB0,
R-80P3Q)

Location: `crates/farhelm-helm-client/src/terminal.rs:810`.

Everything for one host shares one connection. An upload may have 4 MiB unacknowledged in transit
(`crates/farhelm-proto/src/lib.rs:2402`, `UPLOAD_WINDOW_BYTES`; `crates/farhelm-helm/src/client.rs:4611`,
`wait_for_credit`). Only four of its frames may wait in the helm's own queue, but the comment on `UPLOAD_ENQUEUE_FRAMES`
(`client.rs:231`) says this 'does not bound bytes already accepted by the pipe or ssh/TCP buffers, or latency'. An
Attach goes through the same writer (`client.rs`, `attach_with_policy`), so it reaches the host after whatever those
buffers hold. The helm has accepted the app's WebSocket by then but sends nothing until the attach is answered
(`crates/farhelm-helm/src/terminal.rs`, `serve_term`), and the client's bound has run since the socket opened
(`terminal.rs:809-810`). At 5 s with no message it ends the attempt as never attached (`terminal.rs:965-971`). The next
attempt queues behind newer upload bytes, so while the upload keeps the buffers full, every attempt meets the same wait.
The amount ahead is an estimate: OpenSSH normally lets about 2 MiB of a channel go unread by the far side (general
knowledge, not checked here), so the rest of the 4 MiB window waits before it. With 2 MiB ahead this needs an uplink
under about 420 KB/s (3.4 Mbit/s); with less buffered, a slower one.

Fix: start the no-message bound only when the helm reports the attach answered. A direct agent's large first message had
the same bound and now gets 60 s. Here no large snapshot is involved, ordinary terminals are hit, and it is the request
that is late, not the reply.

Verify by reading the lines above. No test runs an attach whose answer is late: `catch_up.rs` covers one that never
sends anything.

Confidence: likely; the order and limits are confirmed from source, the unverified premise is how much of the 4 MiB the
ssh and TCP buffers really hold ahead of the attach.

Possible cover: R-2N1JJ, `CONTRACT/global.md`, accepts that work on a slow host 'may hold up that host's other work
meanwhile, terminal input and output included'. It accepts the delay, not an attach that is abandoned and restarted for
as long as the delay lasts. R-FSQB0 (`CONTRACT/attachments.md`) says an upload must not block the terminal, but its
detail speaks of typing. R-80P3Q (`CONTRACT/attachments.md`) says attachments are meant for 'ordinary session inputs
such as screenshots and documents'; a document of several megabytes is one, and R-254X4 sets no size limit.
