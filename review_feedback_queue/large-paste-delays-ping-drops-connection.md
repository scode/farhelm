# Pasting several megabytes to a slow host can drop the terminal connection and lose the paste

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Paste a few megabytes of text into a terminal on a host with a slow uplink while the program there prints nothing. After
about half a minute the app decides the connection is dead, though it is only busy sending the paste. It shows the
reconnect card, and the paste is normally gone, with nothing saying so.

## Details

Bucket: `other`. Needs rare sizes and speeds, and the text is still on the clipboard and can be pasted again.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-crate-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-2N1JJ says a slow host 'may hold up that host's other work meanwhile, terminal input and
output included. That is accepted, not a defect.' It accepts slowness, not a healthy connection being dropped and the
paste lost with it. (CONTRACT/global.md R-2N1JJ)

Location: `crates/farhelm-helm-client/src/terminal.rs:856`.

The client writes a paste as 32 KiB parts to the helm over loopback, whose socket buffers can take the last megabytes at
once, and then sends its next ping behind them on the same socket. The helm's inbound task handles one message at a time
and awaits `send_grid_input` (`crates/farhelm-helm/src/terminal.rs`, the inbound spawn), which waits for room in the
64-frame queue to the host (`crates/farhelm-helm/src/client.rs:173` and :4302). It therefore reads the ping only after
it has forwarded the paste bytes ahead of it. The comment there says answering a ping 'never parks', but reading it
does. If that takes 30 s with no output arriving, the client's watchdog ends the socket (`terminal.rs:819-825` and
:960). Output restarts the clock (`terminal.rs:838-842`), so a program that keeps drawing hides this. A paste is written
only once its last part arrives (R-FV73M, `crates/farhelm-supervisor/src/grid/CONTRACT.md`), so when the reattach
replaces the old attachment first, all of it is dropped; if few parts remained, the old socket's data may still complete
it. The text is still on the clipboard.

Reach: the queue itself holds 2 MiB, so smaller pastes cannot do this; the runtime takes at most 8 MiB. The bytes ahead
of the ping are the paste beyond that 2 MiB, up to what the socket buffers hold, so a paste near the 8 MiB limit needs a
link under roughly 200 KB/s and a 4 MiB one under roughly 70 KB/s. This comes sooner than the supervisor's 60 s stall
limit and needs no output (the case with output is a different one).

Verify by reading those lines.

Fix: have the helm answer pings without waiting for forwarded input (read ahead, or forward from a separate task), or
treat the helm's continued reading as a sign of life.

Confidence: likely; the ordering and limits are confirmed from source, while the loopback buffer size and whether the
paste completes anyway are unverified.

Possible cover: R-2N1JJ (`CONTRACT/global.md`) accepts that work 'may take as long as the host [...] makes it take, and
it may hold up that host's other work meanwhile, terminal input and output included. That is accepted, not a defect.'
That accepts slowness, not a healthy connection being dropped.
