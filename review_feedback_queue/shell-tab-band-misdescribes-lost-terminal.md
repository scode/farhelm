# Launch and opening a new tab expose internal terminal errors

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session that fails to start may send the user looking for a machine or network problem when the failure was local to
the terminal.

## Details

Bucket: `other`. The launch and Restart paths are separate from the shell tab's Reconnect message.

One example is "starting the session's terminal host: the terminal host did not start" for a launch or Restart on a
strained machine (`crates/farhelm-supervisor/src/hosts/spawn.rs`, `service/core/host_launch.rs`). Whether the window
shows that one unchanged was not traced.

Opening a new tab beside a terminal Farhelm cannot read can also name the internal session ID and call the terminal
process an "agent terminal host" (`crates/farhelm-supervisor/src/service/core.rs`). One underlying error in
`crates/farhelm-supervisor/src/hosts/client.rs` names the constant `EVENT_QUEUE_LIMIT`. Check which diagnostics reach
the window when tracing the launch error.
