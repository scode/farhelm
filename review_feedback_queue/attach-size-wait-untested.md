# No test reaches the wait for the viewer's window size when a terminal is opened

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Opening a terminal in a window of a different size is meant to wait briefly, so that the screen and scrollback are sent
once at the right size. No test found would fail if that wait broke. The user would then get the scrollback twice, or a
one-second delay on every open.

## Details

Bucket: `other`. Missing coverage; the code looks right by reading.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-hosts-terminal-3/f4`. Source and contract analysis only, unless the text says
otherwise.

R-M37BD (crates/farhelm-supervisor/src/grid/CONTRACT.md) opens with 'an attach waits up to a second for the viewer's
size to take effect' and cites two tests. an_attach_during_output_sends_the_screen_then_the_history uses Viewer::start,
whose GridStreamParts have attach_size: None (crates/farhelm-supervisor/src/service/grid_stream/tests.rs:134), so
await_attach_size returns at once; the only other construction in that file (line 1634) passes None too.
a_host_agent_attaches_as_a_grid (crates/farhelm/tests/e2e/host_terminals.rs:1277) attaches at 80x24 to a host start_host
created at 80x24 (line 86), so the size already matches, and it checks only that the first message is a hello, not its
size. A search for attach_size and ATTACH_SIZE_WAIT in the crates finds no other test. Other end-to-end tests that
attach at another size may run the code, but none was found that asserts on the hello's size or on the absence of a
second history; not every e2e test was read.

The code looks right by reading: the attach handler resizes before it builds the stream
(crates/farhelm-supervisor/src/service/handlers.rs:2126), and the runtime forwards and publishes the size
(crates/farhelm-supervisor/src/hosts/terminal.rs:3209, 4006).

Fix: a unit test with attach_size set to another size and the stand-in host's resize held until the stream waits,
asserting hello at the new size and no history_reset; and one where the size never comes, asserting the attach still
completes.

Confidence: confirmed for the cited tests; likely for 'no other test', because not every e2e test was read.

Possible cover: none known.
