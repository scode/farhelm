# Finished sessions keep their whole terminal history in memory until they are deleted

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps finished sessions in the list to look back at them. Each one costs as much memory as a running terminal
until it is deleted. With 40 of them, many with long output, Farhelm's background service on that machine can hold up to
about 2 GB for sessions that all say they have exited. On a small server that crowds out builds. The user sees a large
Farhelm process, and nothing connects it to the old sessions. Restarting the service does not help, because it loads
them all again.

## Details

`on_exited` (`crates/farhelm-supervisor/src/hosts/terminal.rs:4073-4085`) draws what was left, records the exit and
keeps the runtime with its emulator. No code was found that releases an exited terminal's screen before the session or
tab is deleted. At startup the supervisor adopts and restores every usable terminal, all at once
(`crates/farhelm-supervisor/src/service/core/host_handover.rs:645-648`).

The cost is documented in `crates/farhelm-terminal-emulator/src/lib.rs`, "Memory budget": 56 MiB measured for ordinary
output at 12,000 history lines (the default, `DEFAULT_SCROLLBACK_LINES`) by 200 columns, 24 bytes a cell. Rows are
allocated at full width (`vendor/alacritty_terminal/src/grid/storage.rs`, `initialize`), so short lines cost as much as
long ones. The history grows as it fills, so a session with little output costs little, and so does an agent that draws
on the full-screen display. A narrower terminal costs less in proportion. Each session also keeps its own small process.

To verify, compare the supervisor's resident memory before and after creating several sessions that print more than
12,000 lines and exit.

A fix could release an exited terminal's screen after a while and rebuild it from the saved copy when someone opens the
session. A smaller step is to say in the app what old sessions cost and suggest deleting them.

Confidence: likely. Keeping the screen and its size at full history are confirmed from source and from the project's own
measurement. Not known: how many finished sessions users keep and how much history the supported agents leave. Suggested
bucket: `other`: the cost is gradual and goes away when sessions are deleted.

Possible cover: none that accepts it. R-B1E1E (`crates/farhelm-terminal-emulator/CONTRACT.md`) counts at least 12
terminals per GiB doing ordinary work and does not mention finished ones. R-7BF1B (`CONTRACT/terminal-core.md`) requires
an ended session's terminal to stay viewable.

This came from the whole-product user-experience review. It was read from source and not reproduced.
