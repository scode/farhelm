# No test would notice if a host never woke up to give up on a client that stopped reading

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a terminal's or agent's background process is told to end, or refuses a client, and that client has stopped
reading, the process must give up after one second. It does so today. The step that wakes a real process at that moment
is not tested, so losing it could leave such a process running, or keep new clients out, with every test still passing.

## Details

Bucket: `other`. A missing check; the shipped code is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/terminal-host/src/host.rs:426-429` and `crates/agent-host/src/host.rs:553`.

Terminal host: `Host::poll_timeout` adds the client's `flush_deadline` to the deadlines poll waits for. In a real host
(`signals` is `Some`) with nothing else due, that is the only wakeup: the closing client is polled for writing only and
its socket is full, and after `Shutdown` the listener is not polled at all. Without that line poll would wait with -1,
and the check at the top of `step` would not run until an unrelated event, for example the program printing something.
`SPEC.md` "Ending" and "Host messages" promise the end after `GOODBYE_FLUSH`.

The tests of the bound are `the_shutdown_flush_serves_nobody_new` (deadline forced at `host.rs:4060`) and
`a_refused_client_that_does_not_read_is_dropped_at_its_deadline` (`host.rs:4574`). Both set `flush_deadline` to now and
call `step`, which acts on it before polling. Both run a stepped host without a signal pipe, where `poll_timeout` never
exceeds 20 ms while the child runs. `poll_waits_until_the_nearest_deadline_or_indefinitely` claims "otherwise until the
nearest deadline" but checks only the `Hello` deadline and the accept pause. The real-binary tests always read `Goodbye`
or close the connection. `TESTING.md` does not list this as knowingly uncovered.

Agent host: it has the same line and the same gap. Only two of its unit tests set a signal pipe (`host.rs:3519`, the
poll-deadline test, and `3775`, the signal drain test), and neither has a client with a flush deadline. Its tests of the
bound (`host.rs:4883` and `5023`) set the deadline to now and step, without a signal pipe. Its other uses of
`flush_deadline` in tests (`4762`, `4804`, `4865`, `5012`, `5104`) move it an hour out. A text search of
`crates/agent-host/tests` for a client that does not read found none.

Verify: delete the `deadlines.extend` for `flush_deadline` and follow these tests; by reading, none changes result. Fix:
in each poll-deadline test, with the signal pipe set and a client whose `flush_deadline` is a known time away, assert
that `poll_timeout` is within it.

Confidence: likely from source. The change was not applied and the suites were not run.
