# The test that a failed connection's last read is bounded would pass without the bound

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

One safeguard keeps a terminal responsive when a broken connection keeps sending data. The test meant to protect it
would usually still pass if the safeguard were removed. Nothing is wrong for users today.

## Details

Bucket: `other`. Test coverage only; the shipped code applies the bound.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/terminal-host/src/host.rs:3865`, `the_last_reading_of_a_failed_connection_is_bounded` (the test after
`a_takeover_sends_the_old_client_nothing_more`).

The test claims that `close_client` stops after `RECEIVE_LIMIT` bytes "even while its peer keeps writing". It starts a
writer thread, runs one step and asserts only that the client was dropped. `close_client` (`host.rs:727-747`) always
ends in `drop_client`, and `receive` (`host.rs:1191-1216`) also returns, as `Drained`, the first time the socket is
momentarily empty. With the limit replaced by `usize::MAX`, the test fails only if the writer thread never once lets the
host drain the socket during the whole loop. Nothing ensures that: the writer may not have written yet when the step
runs, and once the socket buffer is full it must be woken for each refill. The test does not check how many bytes were
read either.

Neighboring tests do not close the gap. `one_receive_call_reads_up_to_its_limit_and_no_further` pins `receive`'s own
limit, not the limit `close_client` passes. `a_close_is_acted_on_beyond_the_buffer_limit` pins only that `close_client`
reads enough.

Verify: by inspection, or by a mutation run with `close_client`'s limit set to `usize::MAX` (not run). Fix: make the
read amount observable, for example with more than `RECEIVE_LIMIT` bytes that are certain to be available (a stand-in
descriptor that is always readable, or an injected receive), and assert how much was consumed.

Confidence: likely. That the test passes without the bound rests on thread scheduling reasoned from source, not on a
run.
