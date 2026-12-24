# On a slow connection a directly integrated agent with a long conversation can never be opened

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With a remote host on a slow connection, such as tethering or hotel Wi-Fi, opening a directly integrated agent that has
a long conversation shows only the reconnect card, forever. Each attempt is given up after 5 seconds, before the
conversation has finished arriving, and the next one downloads it again from the start. The card says that it will
reconnect automatically, which never happens, and Reconnect now does not help.

## Details

Bucket: `high`. The session cannot be viewed at all from the app over such a link, with no workaround there. The agent
keeps running and nothing is lost, so not highest. The condition (a sustained rate under about 210 KB/s with a long
transcript) is uncommon but ordinary.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-crate-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-2N1JJ accepts that work takes as long as a slow network makes it take, not work that can
never complete. R-1ARWD's accepted gap concerns the stall timeout of a paused stream, not this bound.
(CONTRACT/global.md R-2N1JJ)

Location: `crates/farhelm-helm-client/src/terminal.rs:810`.

serve() sets the catch-up deadline to now + `replay_idle` as soon as the socket opens
(`crates/farhelm-helm-client/src/terminal.rs:809-810`) and only restarts it when the caller has taken a whole decoded
message (`terminal.rs:845-846`). With nothing decoded in time it ends the socket as Dropped { attached: false }
(`terminal.rs:928-936`), so the ladder keeps climbing and then probes every 30 s. The default is 5 s (`channel.rs`,
`ChannelConfig::default`, `replay_idle`). The helm accepts the WebSocket before it attaches at the supervisor and sends
nothing until the supervisor answers (`crates/farhelm-helm/src/terminal.rs`, `serve_term`: `attach_from_query` first,
outbound task after), so the 5 s cover the attach round trip plus the whole transfer of the first message from the host.
For the grid that message is packed to about 32 KiB, but a direct agent's attach sends one snapshot message first, with
nothing before it (`crates/farhelm-supervisor/src/service/direct_stream.rs`, `DirectSender::stream`; R-ZE9PQ, R-6A50T),
which the supervisor fills with the newest transcript events up to `DIRECT_AGENT_MAX_OUTPUT_MESSAGE` - 4 KiB, about 1
MiB (`crates/farhelm-supervisor/src/direct_agent/transcript.rs:1040-1085`, `crates/farhelm-proto/src/grid.rs:417`), from
a transcript kept up to 2 MiB (`transcript.rs:57`). The helm relays it as one binary message, so partial arrival is
invisible to the client. 1020 KiB in 5 s needs about 209 KB/s, less the attach round trip. Nothing in the helm's ssh
options turns compression on (`crates/farhelm-helm/src/ssh.rs`).

Spec: R-48NJ4 (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) says 'A quiet catch-up ended by the stream's idle
bound before its snapshot is not a fault: the attachment goes live when the snapshot comes.' The client never lets that
happen: when the bound passes with no message it drops the socket, so the snapshot cannot come on that attachment. No
CONTRACT rule states the 5 s bound or that a first message must beat it; only the module docs do, and they also say 'a
slow replay that keeps arriving is never cut off' (`terminal.rs`, 'What it measures'), false for a replay that is one
message. R-1ARWD (a grid rule, `crates/farhelm-proto/src/grid/CONTRACT.md`) and R-X59H1 put the slowest served viewer at
about 110 KB/s over ssh, and R-FA3JX says slow viewers are served slowly; R-ZE9PQ applies pause and stall to direct
agents as to terminals.

An aborted attempt's bytes already queued on the link also delay the next one. The same bound also fails any attach,
grid included, that a busy host takes over 5 s to answer.

In the app: the direct-agent view stores every Reconnecting status, first attach included
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:3472-3510`), and draws the shared reconnect card while it holds one
(`view.rs` about 9044-9070; texts in `crates/gui/farhelm-gui/src/terminal/chrome.rs:55` and :214). Its reconnect()
(`view.rs:2587`) acts only after a fault, a detach or a refusal, none of which happens here.

Tests: `terminal/tests/direct_agent.rs` sends its snapshot whole and at once, and `terminal/tests/catch_up.rs` covers a
first message that never comes, so neither covers one that is still arriving.

Verify by reading: the numbers above, and that no caller raises `replay_idle`.

Fix: do not run the no-message bound until the helm reports the attach answered, and measure progress for the snapshot
(for example a longer bound for the first message sized to its cap at the slowest served rate, or a helm notice that
data is arriving).

What the user sees: the card appears over an empty conversation on a first open, or over the last one shown. It counts
six attempts and then says it retries every 30 s. Nothing else in that view names the cause (from reading the view, not
observed).

Confidence: likely; the arithmetic and control flow are confirmed from source, the unverified premise is a real link
with sustained throughput under about 210 KB/s and a snapshot near the cap (smaller snapshots need proportionally slower
links).

Possible cover: R-2N1JJ (crates-wide slow-host rule) accepts that work takes as long as a slow network makes it take; it
does not accept work that never completes. None other known.
