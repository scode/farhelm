# The test of the agent host cleanup can fail under load because it does not wait for the exit

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

One test of the cleanup that ends leftover agent processes can fail on a busy machine although nothing is wrong. Nobody
using Farhelm is affected; it costs maintainers time on a false failure.

## Details

Bucket: `other`. A possible false test failure; nobody using Farhelm is affected.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-5/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `FLAKES.md` and `deflake/known-flakes.txt` do not mention this test.

Location: `crates/farhelm/tests/agent_host_entry.rs:315`, `the_test_state_sweep_ends_agent_hosts`.

The test calls `stop_hosts_within` and then at once asserts `!exists(host.pid)` ("the agent host outlived the sweep").
`stop_host` returns `Ended` as soon as the stream ended and the socket file is gone
(`crates/farhelm-teststate/src/hosts.rs`, `stop_host` and `HostStop::Ended`); it never looks at the process. The host
unlinks its socket in `Host::run` (`crates/agent-host/src/host.rs:344-352`) and only afterwards returns, drops its state
and calls `process::exit` (`crates/agent-host/src/spawn.rs`, `start()`). Between the two, the sweep can return and
`exists()` can still find a live process that is not a zombie. `exists()` runs `ps` after `kill(pid, 0)`, which usually
gives the host a few more milliseconds, so it takes a host descheduled for longer than that.

The docstring states the stronger claim too ("when it returns the host process is gone"), which neither the sweep's own
docs nor `R-B7SE2` (`crates/INTERNALS.md`) promise.

Verify: compare the order of the unlink and the exit with what `stop_host` waits for. Fix: poll for the process's end
for a bounded time, as `crates/agent-host/tests/host_lifecycle.rs` does with `eventually(... !running ...)`, and correct
the docstring.

Confidence: likely. The window is established from source; that load ever makes it long enough was not observed.
