# Tests that a long agent message arrives in order fill it with one repeated letter

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A long message to an agent goes into its input in several pieces. The tests that say it arrives complete and in the
right order fill it with one repeated letter. A future mistake that resumed at the wrong place would garble the agent's
input and still pass. The shipped code is correct.

## Details

Bucket: `other`. A gap in what the tests claim; the current code resumes correctly.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-4/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/agent-host/src/host.rs:2795` and `crates/agent-host/tests/host_lifecycle.rs:119-165`, both named
`accepted_input_outlives_its_connection`.

`R-2EFTN` (`crates/agent-host/CONTRACT.md`) promises every accepted `Input` is written whole and in order. The pipe
usually takes a large one in parts, and `Host::write_input` (`crates/agent-host/src/host.rs:707-716`) resumes from
`segment.data[segment.written..]`. The tests that cross a partial write are:

- the unit test above: 1 MiB of "f", which asserts `got == filler` with the message "the input arrived whole and in
  order";
- the lifecycle test of the same name: 256 KiB of "f", then short distinct Inputs;
- `shutdown_cuts_off_input_not_yet_written`: all "i", checks count and letter;
- `stuck_input_does_not_block_control_messages` (`tests/host_lifecycle.rs:586`): all "x".

The step-driven bound tests use "x" and discard what the pipe yields (`Stepped::read_stdin`). A resume that sent the
right number of bytes from the wrong place, say the segment's front, would satisfy all of them. Order between separate
Inputs is covered by the lifecycle test; position within one `Input` is not. `crates/agent-host/TESTING.md` lists no
surviving mutant for this, as expected, since its mutation operators do not change a slice's start.

A pattern search, not a full read, of the agent-host tests, `farhelm/tests/agent_host_entry.rs`,
`farhelm/tests/e2e/direct_agents.rs` and the supervisor's hosts and `direct_agent` modules found no large
position-dependent `Input` sent through a real agent host. The one patterned payload found
(`hosts/terminal/tests.rs:2249`) is in the supervisor's terminal client tests.

Fix: make both fillers position-dependent, for example `byte = at % 251`, which has no period aligned with a pipe page,
and keep the equality checks.

Confidence: confirmed by source for the agent-host suites; likely for the wider workspace. Nothing was executed.
