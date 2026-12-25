# After a silent network loss, a remote terminal looks live for up to a minute and swallows typing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user closes the laptop, opens it on another network, and types an instruction into a remote session. Nothing appears.
The terminal shows its last screen with a cursor, and the host still reads as connected. The user types again, or
decides that the agent has hung and reaches for Stop or Restart. Up to about a minute later the "Session unavailable"
card appears, the host reconnects, and what they typed may be missing. Nothing says at any point that the host was not
answering or that typing may have been lost.

## Details

Confidence: the checks, their timing and the missing notice are confirmed from source. The unverified premise is how
often a loss is silent. A network that resets the connection is noticed at once, and if the old connection survives, the
typing arrives late instead of being lost. Suggested bucket: `high`, an ordinary situation for a laptop with remote
hosts, with a wrong state shown and typing lost. The text can be typed again, so it is not `highest`.

What looks for a dead link today:

- The terminal's own ping goes from the window to the helm, which answers it itself
  (`crates/farhelm-helm/src/terminal.rs:398-415`). Both are in one app, so the ping cannot notice a dead SSH connection.
  Its comment names the laptop that wakes as the case it is for and leaves the host's health to "the host's connection
  state".
- SSH's keepalive, 15 seconds times 3 (`crates/farhelm-helm/src/ssh.rs:129-132`).
- The session list refresh, every 30 seconds with a 30 second timeout (`REFRESH_INTERVAL` and `REFRESH_TIMEOUT` in
  `crates/farhelm-helm/src/manager.rs`).

Input is queued on the connection's writer, and no answer is awaited (`send_grid_input`,
`crates/farhelm-helm/src/client.rs:4324-4358`). Nothing in the window notes that typing got no reply. A search of the
crates found no handling of a system wake or a network change.

Fix: check every remote connection at once after a wake (a jump of the wall clock against the monotonic clock is enough
to notice one). When typing has had no output from the host for a few seconds, probe the host over the existing
connection and show "No answer from <host>" on the terminal. After a loss that followed typing, say on the card that the
last input may not have arrived. A check that only redials must also close the host's shared SSH connection, or the new
attempt reuses the dead one.

Possible cover: none accepts it. R-F6GJV says a terminal that "looks connected and carries nothing" is "checked for
rather than left for the user to discover by typing", and R-H9Y9G says that "typing goes nowhere" is "detected and
reported". R-68S0P's summary line calls about a minute on a quiet host an accepted gap, but its detail section neither
says so nor gives a reason. The plan `hosts-reconnect-with-reasons` gives ordinary SSH connections a heartbeat and a
deadline on the host's side, which does not make the app notice sooner.

This came from the whole-product user-experience review, by source reading only.
