# Testing the agent host

NOTE: This crate is held to the terminal host's bar because a running agent host outlives every release, as a terminal
host does (`INTERNALS.md`, R-1JM4B). This file records how that bar was measured for this crate and what is knowingly
left uncovered, so the next change starts from the same baseline instead of rediscovering it. Where the reasoning is the
terminal host's own (most of the event loop is a copy of its code), it points at `crates/terminal-host/TESTING.md`
rather than repeating it.

## The suites

R-1JM4B lists them. Two things it does not spell out:

- `tests/spec_bounds.rs` reads the resource-bound table (R-44FSA) and the `Error` message bound (R-BEYC2) out of
  `CONTRACT.md` and compares them with the constants in `src/protocol.rs`, so neither side can drift alone. The tunables
  in `src/tunables.rs` are left out on purpose: they are not contract (R-WK4CM).
- `src/host.rs`'s step-driven unit tests call `Host::step` from the test's own thread, on pipes and a socket whose other
  ends the test holds, and look at the host's state between iterations. Most are ports of the terminal host's, and they
  pin what a client cannot observe exactly: the read budget, the exit drain's bounds, the outgoing high-water mark, the
  pending-input bound, the pending-connection cap and expiry, what poll waits for, and the order of work within one
  iteration. Some put a regular file where a pipe goes, so that how much output is ready does not depend on the kernel.
  Tests that rely on a tunable's size relative to another value assert that relationship first, by name, so a legitimate
  retune fails those tests with a message saying which premise broke rather than somewhere in the middle.

Linux runs locally; the focused macOS CI job runs the crate's suite and `farhelm`'s `agent_host_entry` test
(`.agents/validation.md`), the only place the macOS-only tests run.

## Running the tests: one test thread under libtest

`cargo nextest run -p agent-host` runs each test in a process of its own and needs nothing else. Under libtest
(`cargo test`, `cargo llvm-cov`, `cargo mutants`) the tests need one test thread, for the reason R-1JM4B gives.
`running_out_of_descriptors_pauses_accepting` and `listen_reports_a_socket_that_cannot_be_created` also rely on it: they
lower the test process's own soft `RLIMIT_NOFILE` to make `accept` and `socket` fail for real, and restore it on drop.
That is safe in a process of its own or with one test thread, and would starve any test running beside it otherwise.

`.agents/validation.md` has the commands, the tool versions and how to install them.

## Coverage

Measured with `cargo +nightly llvm-cov -p agent-host --branch --summary-only -- --test-threads=1` on Linux, 2026-12-18,
after the tests below were added. The in-crate unit tests count as part of the file they live in, which is also why the
branch figure dropped as tests were added: before them the crate measured 95.7% of lines and 82.1% of branches.

| File                    | Lines  | Branches |
| ----------------------- | ------ | -------- |
| `src/bin/agent-host.rs` | 100.0% | n/a      |
| `src/host.rs`           | 96.6%  | 79.9%    |
| `src/journal.rs`        | 99.6%  | 95.3%    |
| `src/protocol.rs`       | 100.0% | 100.0%   |
| `src/spawn.rs`          | 90.1%  | 62.5%    |
| total                   | 96.3%  | 81.0%    |

The bar is 95% of lines; branches are reported only, as for the terminal host. Excluded with `coverage(off)`, because it
runs between a fork and an exec, where no profile can be written: `child_after_fork` and its `fail`, `signal_count` and
`errno_location` in `src/spawn.rs`. What remains uncovered is mostly system-call failure arms. A few cannot happen at
all (`fcntl` setting a flag on a descriptor that is open, say). The rest happen only when the system or the starter runs
out of something, or is handed a path that cannot be used: `tests/host_process.rs` forces a few of those with a lowered
descriptor limit, and the others stay uncovered. The bar is a share of lines, not every failure arm, and the maintainer
chose not to add a fault-injection layer to reach them (R-1JM4B).

## Mutation testing

NOTE: This is the list of mutants that survive, and why each is acceptable. Line numbers drift with every edit, so each
mutant is named by its function and its mutation, in cargo-mutants' own words. The list is only as current as the runs
below: code changed since has to be mutated again (restricted to the changed functions with `--file` and `--re`) before
the list can be trusted for it.

The baseline (cargo-mutants 27.1.0, Linux, 2026-12-18, one test thread, `--timeout 120 --jobs 2`) listed 674 mutants.
Two were excluded before running (see "Running it" below), and the other 672 gave 383 caught, 124 timed out, 58 unviable
and 107 missed. A TIMEOUT counts as caught: a test noticed. Nearly all of the missed were in the event loop, because the
crate then had about ten step-driven tests where the terminal host has about 45 pinning the same code.

The step-driven tests in `src/host.rs`, one more refusal case in `tests/protocol_codec.rs` and one more failed start in
`tests/host_process.rs` were written against that list, and reruns of the 107 left 44, listed below. Of the 63 killed,
these deserve a note:

- The arithmetic of `EXIT_DRAIN_BYTES` and `OUTGOING_HIGH_WATER` (five mutants) is caught only through the named
  premises of the tests that depend on them. A retune within R-WK4CM that breaks such a premise is not a host bug: it
  means that test's fixture needs resizing.
- `replace > with >= in Host::act_on_buffered` and `replace < with <= in Host::refill_outgoing`. Above the high-water
  mark a client that stops reading can leave `Shutdown` waiting forever. Either change lets that happen at the mark too,
  before the host cuts off stdin. The terminal host has the same risk and the same tests
  (`a_frame_at_the_high_water_mark_is_acted_on`, `the_stream_queue_is_not_refilled_at_the_high_water_mark`).

### Running it

Run it on Linux, contained like this, with a fresh UUID for the unit and `TMPDIR` pointing at a scratch directory of
yours:

```sh
systemd-run --user --scope --unit=fh-mutants-<uuid>.scope \
  -p CPUQuota=400% -p TasksMax=512 -p MemoryMax=8G -p OOMPolicy=continue \
  nice -n 19 env RUST_TEST_THREADS=1 cargo mutants -p agent-host --timeout 120 --jobs 2 \
  --exclude-re 'delete - in (Host::hang_up|kill_child_group)$'
systemctl --user stop fh-mutants-<uuid>.scope
```

The scope and its CPU cap are there for the terminal host's reasons (its "Running it without disturbing a shared
machine"). The memory cap stops one mutant from taking the machine's memory, and `OOMPolicy=continue` is there because
the first attempt at this baseline did without it: one mutant pushed a test past the cap, systemd's default policy then
stopped the whole scope, and cargo-mutants was interrupted after 447 of 672 mutants. With `continue`, the scope keeps
running after the kernel kills a process in it. In the rerun that finished the baseline, the process killed was the test
that had grown, and cargo-mutants counted its mutant as caught. The cap covers cargo-mutants and both jobs, though, and
nothing makes the kernel pick the test, so after an OOM kill check which process died (the scope's journal and that
mutant's log) before counting its mutant as caught.

The excluded mutants are `delete -` on the two `libc::kill` calls, in `Host::hang_up` and `kill_child_group`, which
would send SIGHUP or SIGKILL to a single process id instead of the child's process group. Before a run, check with
`cargo mutants -p agent-host --list` that the exclusion still matches exactly those two and no other `kill` line. They
were left out as a precaution the plan for this baseline set: a systemd scope caps a run and stops it as a whole, but
does not limit which processes it can signal, and once the child is gone its id can belong to any process of the same
user. `ending_the_host_hangs_up_the_child` is there to catch the one in `Host::hang_up`, and
`an_abandoned_start_ends_the_childs_process_group` the one in `kill_child_group`: each needs a second process in the
child's group to end. The exclusion stays because of what such a mutant could signal, not because a test is missing.
`replace kill_child_group with ()` stays in: it only leaves a child unsignalled, which stopping the scope ends.

### Equivalent mutants

These compute the same result as the original in every state the program can reach, checked against the code.

- `replace | with ^ in Host::step` at both operators of `POLLIN | POLLHUP | POLLERR` (the output pipes' read check) and
  at `POLLHUP | POLLERR` (the client hangup check), `replace | with ^ in accept_connection` and both
  `replace | with ^ in listen`: the flags are distinct bits.
- `replace > with >= in Host::drain_signal_pipe`, `delete -` on `SIGNAL_PIPE`'s initial value,
  `replace < with <= in accept_connection` (on `accept4`'s result, the Linux half) and `replace < with <= in listen`,
  `replace < with <= in Host::write_input`, and `replace < with <= in send`: as for the terminal host's entries of the
  same names (its "Equivalent mutants"). The code is the same.
- `replace < with <= in above_stdio`: `fcntl(F_DUPFD_CLOEXEC, 3)` returns 3 or more, or -1.
- `replace > with >= in Journal::drop_before`, on `cut > 0`: with a cut of 0 the guarded code cuts nothing and subtracts
  0.
- `replace > with >= in Reader<'a>::list`, on `count > rest / 4`. They differ only when the count is exactly what the
  rest of the body could hold with every item empty. The only lists are the child spec's `argv` and `env`, and both are
  followed by fields of at least 13 bytes, which such a list leaves no room for, so the spec is refused either way; only
  the refusal's message differs.

### Calls that find nothing to do

These make the loop make a call that the original skips. The call finds nothing (a system call that returns EAGAIN), or
does early what the original does later in the same iteration or in the next one; the one outcome that differs is noted,
and the contract allows it. The terminal host's "Calls that find nothing to do" has the same entries for its pty and its
client.

- `replace & with |` and `replace & with ^ in Host::step` on `revents & (POLLIN | POLLHUP | POLLERR)` for stdout and for
  stderr (four mutants). `|` makes the check always true, so the pipe is read even when poll reported nothing: the read
  gets EAGAIN, or reads output that arrived after poll, which the next iteration would have read. `^` skips a read only
  when a pipe reports all three flags at once, and on Linux a pipe's read end never reports POLLERR (the kernel sets it
  only for a write end that lost its readers).
- `replace & with | in Host::step` on the client's `POLLOUT` check and on its `POLLIN` check, and on the listener's
  `POLLIN` check, which make the call run in every iteration. The extra `accept` has no connection to take, or takes one
  that arrived after poll. The extra `write_client` has nothing to send, gets EAGAIN, or sends now what was queued after
  poll (an acknowledgement of input written in this iteration, say). The extra `read_client` reads nothing with the
  client's buffer full, gets EAGAIN, or reads early, with one difference, as for the terminal host's client read check:
  a client that is closing (after `Shutdown` or a refusal) is not polled for reading, and if its peer shut down its
  writing side, the mutant notices at once and drops the client, perhaps before what is queued for it is written, where
  the original drops it when that write fails or completes. Either way the connection ends, and a peer that shut down
  its writing side counts as closed, so the host may send it nothing more (R-P9XSW).

### Performance only

- `replace * with + in receive`, on the 64 KiB chunk, and `replace |= with &= in install_signal_handlers`: as for the
  terminal host's entries of the same names.
- `replace - with / in Journal::trim`, on `excess = cost - cap`. `cost / cap` is at least 1 and never more than the real
  excess for any cap of 2 or more (the smallest cap is far above that), so each pass cuts no more than it should and
  trimming stops at the same byte, in more passes. With a large excess over a large cap that is many more passes, which
  is a real cost, but not a wrong journal.

### Races a test cannot arrange

- `replace != with == in Host::step`, on `poll` failing with EINTR: it needs a signal to arrive during `poll`, as for
  the terminal host's entry.
- `replace > with >= in Host::expire_pending`, on `deadline > now`. The two differ only when a waiting connection's
  deadline is the very instant `Instant::now()` returns. The mutant then keeps that connection for one more iteration,
  and a `Hello` arriving in it is accepted where the original has closed the connection. A test cannot arrange that
  instant, and the contract fixes only a floor for the wait for a `Hello` (at least one second) and otherwise leaves it
  a bounded tunable (R-P9XSW), so accepting one a moment past it stays within the contract.

### System-call failure arms

- `delete match arm Some(libc::EINTR) in Host::read_output` and
  `delete match arm io::ErrorKind::Interrupted in receive`: a non-blocking read or `recv` does not sleep, so a signal
  cannot interrupt it, and the handlers use `SA_RESTART`.
- `delete - in set_cloexec` and `delete - in set_nonblocking`, on the `== -1` checks of `fcntl`'s results: `fcntl`
  getting or setting a flag on a descriptor that is open does not fail.
- `delete - in second_stage` on `setsid() == -1` and `delete - in spawn_child` on `fork`'s result: as for the terminal
  host, setsid returns the host's own pid and a child's pid is never 1, so the mutated check never meets its value.

### A bound only an unusual message reaches

- `replace * with + in start`, on the readiness report's 64 KiB bound (1088 bytes under the mutant): as for the terminal
  host, the second stage reports `ok` or a one-line error, and only an error quoting a very long path could pass 1088
  bytes: `starting <program>: <error>`, or the socket path's refusal as too long for a socket, which quotes the whole
  path. The mutant would then cut that line short. The start has failed either way, and what is lost is the end of a
  message about a path the starter chose itself.

### Peer credentials

- `replace same_user -> bool with true` and `replace && with || in same_user` (the Linux half): they need a connection
  from another user, which needs a second account.

### Not compiled on Linux

The macOS halves of these, which cargo-mutants mutates but a Linux build never compiles; the focused macOS CI job runs
the tests that cover them.

- `replace == with !=` (two mutants) and `replace && with || in same_user`, in `getpeereid`'s check.
- `replace < with ==`, `replace < with >` and `replace < with <= in accept_connection` on `accept`'s result, and
  `replace || with && in accept_connection` on setting the flags.
- `replace != with == in pipe`, on `pipe`'s result.
