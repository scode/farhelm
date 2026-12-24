# A key typed after a terminal's program is gone can go unacknowledged for a while

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a terminal's program is gone and a lot of its output is still being delivered, a key typed then is discarded, as it
should be. In a narrow race the terminal's background process does not say so until something else wakes it. No visible
effect on the user was found.

## Details

Bucket: `other`. No visible effect was found: the discarded input was meant to be discarded, and only its
acknowledgement is late.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-1/l1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The filter "Harm whose route is not established in shipped code" may fit, because no
visible effect was found and the triggering race rests on an unverified premise. It is kept because it also breaks what
`SPEC.md` "Input" says about discarded input, in a program whose running copies outlive releases.

Location: `crates/terminal-host/src/host.rs:407`

`Host::step` (`crates/terminal-host/src/host.rs`) discards input for a closed pty only through `write_input`
(`host.rs:388-395`) and runs `act_on_buffered` once more afterwards (`host.rs:407`). An Input taken in there with
`pty_open` false has no wakeup: `pty_events` stays 0 (`host.rs:307-319`), nothing is queued for the socket, and
`poll_timeout` is -1 with no deadline pending. It stays unresolved until an unrelated event. The comment at
`host.rs:396-406` ('whatever it queues brings its own wakeup') is wrong for a closed pty, and `SPEC.md` 'Input' says
later input is discarded and acknowledged as discarded. The race needs the Input held by the outgoing bound (unsent >
`OUTGOING_HIGH_WATER`) and one `write_client` call then emptying more than 256 KiB, with nothing left in the journal.

The sibling: `crates/agent-host/src/host.rs:746` (`accept_input`) resolves an Input as discarded at once when stdin is
closed, and its docstring gives this reason: 'with stdin closed nothing polls the pipe, so a queued Input would wait for
a wakeup that never comes'. Its step comment (`host.rs:529`) says the same. The terminal host has no equivalent.

Supervisor side, from source: `Runtime::turn` (`crates/farhelm-supervisor/src/hosts/terminal.rs:3188`) accepts caller
input whenever nothing waits in `pending`; neither it nor `send_input` / InputSequence checks the replay or the
liveness, and liveness stays Running until the exit record is processed. A viewer's input
(`crates/farhelm-supervisor/src/service/grid_stream.rs`, handle) goes straight there, so a viewer attached across a
reconnect can type during the replay. Prompts cannot: `send_prompt` refuses until status()`.caught_up`
(`crates/farhelm-supervisor/src/service/core.rs:13051`), so they are not sent during an adoption's replay. Effects of a
missing acknowledgement: `grid_stream` only waits on the fate and treats Discarded as fine; its paste backlog share and
the runtime's in-flight entry are held until then. Any later input, resize, checkpoint or connection wakes the host and
releases it, and a replay long enough to matter usually makes a checkpoint due when it finishes (`checkpoint_if_due`,
`terminal.rs:3713`).

Verify: a stepped test with a closed pty, unsent just above `OUTGOING_HIGH_WATER`, an empty journal remainder, an Input
in client.buf and a socket buffer that takes the whole queue; after one step client.input is non-empty and outgoing
empty. Fix: resolve an Input as discarded at once in handle when `pty_open` is false, as the agent host does. No
existing terminal-host test covers it.

Reviewer's suggested bucket: other. Confidence: likely; the unverified premise is that a concurrent reader lets one
`write_client` call drain more than 256 KiB.
