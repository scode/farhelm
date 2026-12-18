# Agent host: changing the crate

Rules for changing `crates/agent-host/` itself and for how tests start its hosts. Its contract,
`crates/agent-host/CONTRACT.md`, holds the change policy every change follows (R-D5JYH).

## Summary

- R-TTX9Q: The agent-host crate is self-contained: no dependency on any other Farhelm crate, no Farhelm concepts in its
  code, `libc` its only runtime dependency (the terminal host is a test-only dependency).
- R-1JM4B: The agent host crate has a higher test bar than the rest of the workspace: built binary on real pipes, golden
  frames of every protocol version, spec-bounds check, property tests of codec and journal, at least 95% line coverage
  (branches reported only), mutation testing recorded in TESTING.md, the focused macOS CI job, and one test thread under
  libtest.
- R-TWWZA: Tests start agent hosts from built binaries because a host forks; in-process tests drive the event loop on
  descriptors they made and never run the two-stage start.
- R-WK4CM: The pending-input budget and per-`Input` charge, the run charge, the journal's block storage, the outgoing
  high-water mark, the pre-`Hello` allowances, the exit drain's bounds and the flush time are tunables a build may
  change, within the guarantees the contract states.
- R-1V0H3: This build trims the journal exactly as far as its cost (bytes plus `RUN_COST` per run) requires, buffers at
  most one maximum frame from the client, acts on everything a closed connection sent up to one more such read, and
  holds memory against the bounds this rule lists; none of it is contract.

## Rules

### R-TTX9Q: A self-contained crate

The crate depends on no other Farhelm crate and carries no Farhelm concept in its code (sessions, harnesses, helms,
supervisors); `libc` is its only runtime dependency. `scripts/check-crate-layering.py` enforces the first half for
`[dependencies]` and `[build-dependencies]`. Its tests may depend on `terminal-host`, only to prove that the shared
connection frames are the terminal host's bytes (R-6Z86Z); nothing of it reaches a host.

Why: running hosts outlive every update, and every dependency is another reason to rebuild a program that must almost
never change.

enforced_by: check:scripts/check-crate-layering.py, review

### R-1JM4B: Testing

The crate is held to the terminal host's kind of bar, since it outlives releases the same way:

- `tests/host_lifecycle.rs` and `tests/host_process.rs` run the built `agent-host` binary with a real child on real
  pipes, driven through its socket. They are the behavioral specification; each test's docstring says which promise of
  `CONTRACT.md` it pins. Some are per platform, where Linux and macOS show a process's state differently.
- `tests/protocol_codec.rs` checks the golden fixtures in `tests/golden/v1/` (the exact bytes of every version-1 frame
  and the child spec, never edited; a new version adds a directory beside it), that every message has a fixture and
  every fixture a message, that the shared connection frames equal the terminal host's and the fixed lifecycle codec
  speaks exactly them, that every other kind lies in the agent host's reserved ranges and means nothing to any terminal
  host version, and every refusal the decoders make.
- `tests/spec_bounds.rs` reads the resource bounds (R-44FSA) and the `Error` message bound (R-BEYC2) out of
  `CONTRACT.md` and checks that the code's constants are those numbers, so neither side can change alone.
- `tests/journal_model.rs` checks the journal against a model that keeps every event, under random operation sequences
  that cross trims, checkpoints, pipe changes and block boundaries, with fixed cases for what the model cannot see.
- The in-crate unit tests run the event loop and the start in-process for the paths a client cannot observe exactly.

The crate takes the terminal host's numbers too. Its tests cover at least 95% of its lines; branch coverage is reported
only, and the system-call failure paths no test can reach stay uncovered rather than gaining a fault-injection layer.
When the crate changes, mutation testing runs on what changed, and every surviving mutant is killed by a test or
recorded with its reason. `crates/agent-host/TESTING.md` holds the measured baseline, the `coverage(off)` exclusions,
how to run the mutation tool contained, and the accepted survivors. The focused macOS CI job (`uninstall-macos`) runs
the crate's suite together with `farhelm`'s `agent_host_entry` test, the only place the macOS-only tests run.

Under libtest (`cargo test`, coverage and mutation tools) the crate's tests need one test thread
(`-- --test-threads=1`): a child one test thread forks holds a copy of every descriptor of the test process until it
execs, and macOS has no atomic close-on-exec form of `pipe`, `socket` or `accept`, so another test can wait on an end of
file or a close that comes late or never. `cargo nextest run -p agent-host`, which runs each test in a process of its
own, needs nothing. The host itself is single-threaded and is not affected.

Why: a running host outlives every release that could fix it.

enforced_by: test:tests/protocol_codec.rs::every_message_has_a_golden_fixture_and_every_fixture_a_message,
test:tests/protocol_codec.rs::version_one_bytes_match_the_golden_fixtures,
test:tests/spec_bounds.rs::the_resource_bounds_in_contract_md_are_the_ones_the_code_uses,
test:tests/spec_bounds.rs::the_error_message_bound_in_contract_md_is_the_one_the_code_uses, review

### R-TWWZA: Tests start hosts in separate processes

The crate's tests start hosts from its own `agent-host` binary, and the Rust e2e suite from the built `farhelm`
(`farhelm internal agent-host`). The in-crate unit tests drive the event loop on descriptors and a child they started
themselves, and never run the two-stage start inside a test process.

Why: a host forks, and a fork from a multi-threaded process may only run async-signal-safe code until it execs, which
the host's second stage does not.

enforced_by: review

### R-WK4CM: Tunable internals

These values shape how the host spends memory and time. The contract does not freeze them (R-D5JYH): a later build may
change any of them, as long as the guarantees in `CONTRACT.md` still hold. They live in `src/tunables.rs`, with the
reasoning for each; the module is public only for the crate's own tests, and no client may depend on it.

| Constant                  | Value     | What it does                                                                               |
| ------------------------- | --------- | ------------------------------------------------------------------------------------------ |
| `MAX_PENDING_INPUT`       | 2 MiB     | The pending-input budget, host-wide, counting unwritten bytes plus `INPUT_COST` each.      |
| `INPUT_COST`              | 64        | Charge per pending `Input` against `MAX_PENDING_INPUT`, beyond its data (R-2EFTN).         |
| `RUN_COST`                | 32        | Charge per retained run against the journal cap, beyond its bytes (R-G7KCV).               |
| `RUN_CHARGE_LIMIT`        | 64        | The most `RUN_COST` may be: the charge the contract's journal promise is stated with.      |
| `OUTGOING_HIGH_WATER`     | 256 KiB   | Unsent replies and stream records past which the host stops acting on the client.          |
| `GOODBYE_FLUSH`           | 1 second  | How long `Goodbye` or an `Error` is written before the host gives up on a non-reader.      |
| `EXIT_DRAIN_TIME`         | 200 ms    | How long the host reads output after reaping its child before it journals the exit.        |
| `EXIT_DRAIN_BYTES`        | 4 MiB     | How much output the host reads after reaping its child before it journals the exit.        |
| `MAX_PENDING_CONNECTIONS` | 8         | Connections that may wait for `Hello` at once (the oldest is closed), and per-loop accept. |
| `MAX_BEFORE_HELLO`        | 64 bytes  | What the host reads from a connection before its `Hello`; without a whole frame, closed.   |
| `HELLO_TIMEOUT`           | 5 seconds | How long a new connection may take to send `Hello`.                                        |

The journal's storage is tunable too: retained output sits in blocks of up to `MAX_OUTPUT_CHUNK` bytes that small reads
fill together, whichever pipe they came from, so its bookkeeping stays small next to the cap however the program writes;
since only the first block can be partly trimmed and only the last partly filled, the blocks hold less than two blocks
beyond the retained output (`src/journal.rs`).

What a change must keep (compile-time assertions in `src/tunables.rs` check the first, third and fourth):

- `MAX_INPUT` plus `INPUT_COST` fits `MAX_PENDING_INPUT`, so the largest `Input` always fits once nothing is pending
  (R-2EFTN).
- `RUN_COST` and `INPUT_COST` cover what a run's record and a pending `Input`'s bookkeeping really cost, so that memory
  stays within a small multiple of the cap and the budget however small the runs and `Input`s are. At the values above,
  pending input takes less than twice its budget.
- `RUN_COST` stays at most `RUN_CHARGE_LIMIT` (64), the charge the contract states the journal's floor with (R-G7KCV),
  so that trimming as far as the cost requires (R-1V0H3) never trims below the floor, whatever storage the journal uses
  (`tests/journal_model.rs` checks the floor directly, apart from this build's exact trimming).
- `MAX_BEFORE_HELLO` holds a whole `Hello` (10 bytes) and `HELLO_TIMEOUT` is at least one second, so the greeting is
  always accepted (R-P9XSW); every pre-`Hello` value stays bounded.

Why not contract: none of them is visible on the wire as a number a client must agree on, and freezing them would turn
any later tuning into a protocol version. The pending-input budget is host-wide, so freezing it per version would not
even have a meaning: every connection shares it with whatever its predecessors left queued.

enforced_by: test:tests/journal_model.rs::the_journal_agrees_with_a_model_that_keeps_everything, review

### R-1V0H3: This build's accounting

The contract states floors and caps (R-G7KCV, R-P9XSW, R-2EFTN, R-44FSA); this is where this build sits between them. A
later build may do any of it differently while the contract's guarantees hold.

- **Journal.** The tail's cost is its retained output bytes plus `RUN_COST` for each retained run; a run whose bytes are
  all dropped stops counting. The cost never exceeds `journal_cap`. When new output would take it past the cap, the
  oldest output is dropped, partially from the front of a run if need be, until the rest fits, and no further. Since
  `RUN_COST` is at most the contract's 64, that keeps at least the contract's floor; since the cost counts every byte,
  it keeps at most the cap's worth of output.
- **What the host reads from its client.** It buffers at most `RECEIVE_LIMIT`, one maximum frame with its length field
  (`MAX_FRAME` + 4 bytes, `src/host.rs`). Below that the socket is always read, so a close is noticed; at it, the host
  stops reading the client until a held frame can be acted on, and a client whose held `Input`s fill the buffer while
  nothing is queued for it is not polled at all.
- **A closed connection.** Once the host observes a close, it acts on every whole frame it had buffered, in order, up to
  one that draws an `Error`, whatever the bounds of R-2EFTN would hold back. It then reads at most `RECEIVE_LIMIT` more
  bytes from the connection and acts on those frames the same way; frames beyond them are not acted on. `Input` among
  them is accepted while it fits the pending-input budget, and from the first that does not, that `Input` and every
  later one from the connection are dropped unaccepted (`Client::input_cut`).
- **Memory.** The host holds:
  - the journal: retained output and its bookkeeping, which `RUN_COST` keeps within a small multiple of the cap however
    the program writes (each retained run costs a record of its own), plus the block storage's slack (R-WK4CM);
  - the checkpoint;
  - the client's unacted frames: at most `RECEIVE_LIMIT` bytes, and up to twice that during the one iteration in which
    the host takes in the rest of a closed connection;
  - `MAX_BEFORE_HELLO` bytes for each of at most `MAX_PENDING_CONNECTIONS` connections waiting for their `Hello`;
  - the pending input: `MAX_PENDING_INPUT` from all connections together, closed ones included, where `INPUT_COST`
    stands for what holding an `Input` costs beyond its data, so that however small the `Input`s are, they take a small
    multiple of the budget;
  - the outgoing queue: at most `OUTGOING_HIGH_WATER` plus one frame of replies and stream records, plus one `InputAck`
    per pending `Input`. Acknowledgements come from the pipe taking input, so they are queued whatever the high-water
    mark says, but no new `Input` is accepted while the queue is past it, so they number at most the `Input`s pending at
    once. Each frame also costs its queue entry and allocation, so a queue of tiny frames can take several times its
    byte count, a few MiB at most;
  - the sockets' and pipes' own buffers.

Why not contract: a client needs to know what the host keeps at least (the journal's floor, a whole frame always fits, a
version-1 `Hello` with take-over and a `Shutdown` sent before a close end the host, a closed connection's accepted
`Input` follows everything it sent before) and that the host is bounded. Freezing where it stops (the exact trim point,
how much of a closed connection it still acts on) would forbid a later build from storing output more compactly or from
dropping a closed connection's leftovers sooner, for no client's benefit.

enforced_by: test:tests/journal_model.rs::the_journal_agrees_with_a_model_that_keeps_everything,
test:src/host.rs::one_receive_call_reads_up_to_its_limit_and_no_further,
test:src/host.rs::a_closed_connections_held_frames_are_acted_on_in_this_build, review
