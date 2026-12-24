# No test checks that a reconnecting client shares the agent's input limit with earlier input

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Farhelm reconnects to a running agent, input queued by the previous connection still counts toward how much the
agent's background process may hold. A test says it covers this but never looks at it. Nothing is wrong for users today.

## Details

Bucket: `other`. A test claim without a check; the shipped code is right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-4/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/agent-host/src/host.rs:2782-2784`, `accepted_input_outlives_its_connection`.

`R-2EFTN` (`crates/agent-host/CONTRACT.md`) says the pending-input budget is host-wide ("A new client therefore sees
backpressure from input its predecessor left queued"). The test's docstring opens with the claim that the newcomer "sees
its room under the bound", but the second client sends no `Input`, and nothing reads `input_cost` or a held frame after
the take-over. The lifecycle test of the same name (`tests/host_lifecycle.rs:119`) has later clients send about 256 KiB
in all against a 2 MiB budget, so nothing is held.

Every test that reaches the bound fills it from one connection:
`frames_held_back_by_the_input_bound_are_handled_once_it_drains`,
`an_input_that_does_not_fit_waits_with_everything_after_it`, `a_client_whose_held_frames_fill_its_buffer_is_not_polled`
and `a_close_is_acted_on_beyond_the_buffer_limit`. A build that counted the budget per connection, as the terminal host
this code was copied from does, would pass them. One crude form is caught by accident: zeroing `input_cost` at take-over
would underflow when the old `Input` is written, which panics in a debug build.

The shipped code is right: `act_on_buffered` (`host.rs:1177`) compares the host-wide `input_cost`. If it regressed, each
reconnect during a stuck program could add another budget's worth, so the host's memory bound (`R-44FSA`) would grow.
The shipped supervisor client sends its first `Input` only once `Info` shows nothing pending, so it would not do this
itself.

Fix: fill the bound from one client, take over, send an `Input` from the newcomer that does not fit, assert it is held,
then drain and assert it is accepted.

Confidence: confirmed by source; nothing was run.
