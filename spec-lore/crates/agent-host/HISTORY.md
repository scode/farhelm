# History: crates/agent-host

Read before changing or removing a cited rule; nothing here is a current rule.

## Origin

- 2026-12-08 (R-FNSZQ, R-6Z86Z, R-D5JYH, R-TTX9Q): the agent host was added as the terminal host's sibling for directly
  integrated agents, which speak ACP over their standard streams instead of drawing a terminal. Sharing the terminal
  host's connection frames byte for byte was chosen so that `stop-terminal-hosts` and the test state sweep end both
  kinds with their existing client; every other kind number was made distinct so that a mix-up is refused as malformed
  rather than misread. The permanent wire contract lives in `CONTRACT.md` rather than in a separate `SPEC.md` as the
  terminal host's does, because the spec tree refuses an unregistered nested spec; source: plan
  directly-integrated-harnesses-acp, PR 1.
- 2026-12-08 (R-6Z86Z, R-2EFTN): the plan's outline listed `Signal` and `CloseStdin` messages for a clean child exit
  before SIGKILL. Version 1 leaves both out: process-tree cleanup is the client's (it signals the session's process
  group or scope), and `Shutdown` closing the pipes is the pipe analogue of the terminal host's hangup. A later version
  can add either without breaking version 1; source: the plan executor's wire design for PR 1 of plan
  directly-integrated-harnesses-acp.
- 2026-12-08 (R-G7KCV, R-44FSA): the design asked for a journal cap counting output bytes. Implementation added
  `RUN_COST` (32 bytes per retained run of one pipe), charged against the same cap, because the journal has to remember
  where each run starts so an `Output` never mixes the pipes, and a program alternating single bytes between stdout and
  stderr would otherwise make the host hold run records far beyond its cap; source: PR 1 of plan
  directly-integrated-harnesses-acp.

## Review of PR 1, before it shipped

- 2026-12-09 (R-6Z86Z, R-D5JYH): the first draft gave the agent host's own kinds numbers next to the terminal host's
  (0x20s and 0x90s), distinct from every terminal host kind of version 1 only. Review asked for a separation that holds
  for every future version of both hosts, so client kinds moved to 0x40 to 0x5f and host kinds to 0xc0 to 0xdf, ranges
  reserved for the agent host that bind the terminal host too, and the child spec moved to 0x02 so neither host takes
  the other's. The contract also now pins the version-1 shape of the `Hello`-then-`Shutdown` exchange, so the
  supervisor's stop path can offer version 1 whatever version the hosts later speak. Version 1 had not shipped, so the
  golden fixtures were regenerated rather than kept; source: review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-2EFTN, R-P9XSW, R-BEYC2): the first draft tied pending input to the connection that sent it, discarded
  it when that connection ended, and acknowledged input as running per-connection totals. A client that lost its
  connection could not tell whether a message had reached the program, and the next one could see it written anyway.
  Review made accepted input a commitment of the host: it is written whatever happens to the connection, discarded only
  when stdin breaks or the host ends, and acknowledged once per `Input` at a host-lifetime position, with `InfoReply`
  reporting how far input was accepted and written. `MAX_INPUT` grew to 1 MiB and `MAX_PENDING_INPUT` to 2 MiB in the
  same review; source: review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-7ZG3F, R-00SKY, R-G7KCV): checkpoints at an offset below the start of retained output were rejected,
  which left an older checkpoint and a longer gap in place for no benefit; they are accepted now, and the tail then
  starts with a gap. Checkpoints gained sequence numbers, and a client may skip a checkpoint record only when it holds
  that exact one, because an offset alone cannot tell two checkpoints at the same offset apart. `InfoReply`'s `gap`
  field was dropped as redundant with its offsets; source: review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-W8GJX): the stream-closed record was added so a client learns that a pipe ended while the child still
  runs. Review asked for it only while the child may still be running; it is journaled on every pipe end instead,
  because the kernel closes an exiting child's pipes before the host can reap it, which made the record come and go with
  the timing; source: the plan executor's fix of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-B3W16): the first draft looked a bare program name up in the child's `PATH`. Review dropped the lookup:
  the starter resolves the program, so the host has one less rule to keep forever, and `argv[0]` must be absolute;
  source: review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-QKWRB): ending a host only closed the pipes, which does not reach a program that ignores end of file and
  writes nothing. It now also sends SIGHUP to the child's process group while the child is unreaped, as a terminal
  host's child gets one when its pty closes; source: review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-6Z86Z): the reason given for leaving out `delivered_end` was replaced. The terminal host keeps it to
  avoid answering a terminal's queries twice; agent output asks for no answers, and the delivery question that matters
  for an agent is whether its input arrived, which input positions answer; source: review of PR 1 of plan
  directly-integrated-harnesses-acp.
- 2026-12-09 (R-44FSA, R-D5JYH, R-WK4CM): `RUN_COST`, the per-`Input` charge, the outgoing high-water mark, the exit
  drain's bounds and the flush time were contract values in the first draft. They moved to INTERNALS as tunables,
  because none is a number a client must agree on and freezing them would make any later tuning a protocol version; the
  contract keeps the guarantees they serve; source: review of PR 1 of plan directly-integrated-harnesses-acp.

## Second review of PR 1, before it shipped

- 2026-12-09 (R-QKWRB, R-2EFTN): accepting `Shutdown` became the stdin cutoff. The host had gone on writing pending
  input while `Goodbye` flushed, so how much a stopped program saw depended on how fast the stopping client read. Input
  not yet handed to the pipe is now discarded when the `Shutdown` is accepted, and nothing reaches the child after it; a
  connection's close, a take-over and an `Error` still leave accepted input to be written; source: second review of PR 1
  of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-6Z86Z, R-QKWRB): review asked again for a `CloseStdin`, a stop that closes only stdin and lets the agent
  finish. Version 1 still has none, and the contract now says so: no current caller needs it, and a terminal host's stop
  is a hangup too, so both kinds of host stop alike. A later version can add a stdin half-close for hosts started under
  it. The contract also tells a client that signals the child to ask `Info` again immediately before each signal and to
  signal only while it reports the child running, since a remembered pid may be reused once the host reaps the child;
  source: second review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-6Z86Z, R-P9XSW, R-D5JYH): the host decoded `Shutdown` with the data codec of whatever version a
  connection negotiated, so a stop client's `Shutdown` was only as stable as every later version's codec. The lifecycle
  kinds now have a fixed version-1 codec of their own, which the host uses for `Hello` and `Shutdown` whatever the
  version; source: second review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-44FSA, R-D5JYH, R-WK4CM, R-P9XSW, R-2EFTN, R-G7KCV): the contract froze values that are the host's way
  of spending memory and time rather than numbers a client must agree on: the pending-input budget, the journal's block
  storage, the per-loop accept count, and the pre-`Hello` read-ahead, pending count and timeout. They moved to INTERNALS
  as tunables (and out of the crate's `protocol` module, into a hidden `tunables` module). The contract keeps the
  decoder ceilings and the guarantees: bounded backpressure with room for one largest `Input` once nothing is pending, a
  journal promise stated with a run charge of at most 64 bytes instead of "the cap less one run charge" (which depended
  on the tunable charge), and a greeting that is always accepted while silent peers hold bounded resources. The change
  policy now sorts every frozen bound into decoder ceilings (per version), host-wide bounds (which must say what an
  older connection gets) and child spec bounds; source: second review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-00SKY): the contract promised an ordering of a stream's first record against the replies to two `Info`s
  sent around a `Read`. No client needed it, and it constrained how the host queues replies for good. It was replaced by
  the adoption sequence a client does need: `Info`, then `Read` from the stored checkpoint's offset, which replays the
  checkpoint, any gap and the tail; source: second review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-W8GJX, R-02TNB): a stream-closed record was described as a pipe's end of file, while the host also
  records one when reading the pipe fails. It now means that the host will deliver no more bytes from that pipe,
  recorded at the output stream's end when the host saw it, and is not evidence of a clean end of file; source: second
  review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-6Z86Z): the reason for leaving out `delivered_end` said an agent's output asks for no answers, which is
  wrong: ACP permission requests do. The reason now given is that a replay from the checkpoint never skips a request,
  and a client tells answered requests from unanswered ones through its checkpointed intent and the input positions;
  source: second review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-B3W16): the contract said the host reads at most `MAX_SPEC` + 4 bytes of child spec, while it reads one
  byte more to tell a spec past the limit from one exactly at it; the text now says + 5; source: second review of PR 1
  of plan directly-integrated-harnesses-acp.

## Third review of PR 1, before it shipped

- 2026-12-09 (R-6Z86Z, R-D5JYH, R-P9XSW): the contract froze how every lifecycle kind is encoded and decoded in every
  version, `Error` with its codes 1 to 3 among them, while the change policy let a later version add error codes on its
  own connections; `Error` is the only refusal after `Welcome`, so a later version would have met two contradicting
  permanent rules. The freeze now covers three things: everything before a whole `Hello` is read, the version-1 stop
  exchange on a connection that negotiated version 1, and the `Error` layout. A later version may add `Error` codes for
  its own connections, and a `Hello` offering version N gets answers a version-N client understands. The reason given
  for decoding `Shutdown` with the fixed codec was wrong (a stop client offers version 1 and only ever meets version 1's
  codec); routing it there on every connection is now described as this build's choice; source: third review of PR 1 of
  plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-G7KCV, R-P9XSW, R-2EFTN, R-44FSA, R-1V0H3): the contract promised upper sides no client can use: that
  the journal trims no further than its cost requires, that the host reads at most one more maximum frame after a close
  and acts on nothing beyond it, that it stops reading a client past one maximum frame, and an itemized memory budget.
  Those moved to INTERNALS as this build's accounting (R-1V0H3). The contract keeps the floors (the journal's retention
  floor at 64 bytes per run, a whole frame always fits, a `Hello` and `Shutdown` sent just before a close end the host,
  accepted input survives a close) and the caps (at most `journal_cap` bytes of output, bounded memory). Acting on a
  closed connection's other frames became a "may", since promising it would commit every later host to acting on
  `Checkpoint` and `Input` after a disconnect; source: third review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-6Z86Z, R-BEYC2): the contract told a client that signals the child to ask `Info` immediately before each
  signal, as though that settled the pid's identity. It narrows the window but does not close it: `child_pid` is an
  observation made when the host acted on the `Info`, and the host may reap the child before the reply arrives. The
  contract now says so, points at the supervisor's process-cleanup rules for the rest, and tells a client that must be
  sure the program ends to signal it before `Shutdown` or rely on its own containment; source: third review of PR 1 of
  plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-6Z86Z): the reason for leaving out `delivered_end` said a replay from the checkpoint never skips a
  request. That holds only for retained output: output trimmed before the client checkpointed past it is replaced by a
  `Gap`, which can hide a request and which the client must surface and handle; source: third review of PR 1 of plan
  directly-integrated-harnesses-acp.
- 2026-12-09 (R-2EFTN): the advice to send a first `Input` only once `Info` shows `input_written` equal to
  `input_accepted` never comes true once stdin breaks; it now also accepts `stdin` 1; source: third review of PR 1 of
  plan directly-integrated-harnesses-acp.

## Fourth review of PR 1, before it shipped

- 2026-12-09 (R-6Z86Z, R-P9XSW, R-D5JYH): after the third review narrowed the freeze, three sentences still said more
  was shared with the terminal host than the freeze kept: the lifecycle kinds were defined to include every rule before
  `Welcome`, the change policy said the lifecycle frames stay the terminal host's, and R-P9XSW's summary said
  connections negotiate exactly as terminal hosts do. Each now names what is shared for good (the frame header, the
  fixed `Hello`, the version-1 encodings of the lifecycle kinds and the `Error` layout), and a later version's freedom
  is stated as what a host answers to a `Hello` offering it and how its own exchanges look, with the answer kept
  distinguishable from version 1's because a client cannot know the host's version before the answer arrives; source:
  fourth review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-P9XSW, R-D5JYH): the promise that "a `Hello` and `Shutdown` sent just before a close still end the host"
  named no version and no take-over, and was false for a `Hello` without take-over that meets another client (`Busy`)
  and for one offering version 0. It now names the exchange: a `Hello` offering version 1 with take-over, then
  `Shutdown`, sent back to back and both received whole before the close; source: fourth review of PR 1 of plan
  directly-integrated-harnesses-acp.
- 2026-12-09 (R-P9XSW): making a closed connection's other frames a "may" lost an ordering a client checkpointing its
  intent before sending input relies on: a host could drop a `Checkpoint` and still accept a later `Input` from the same
  connection. The contract now says an `Input` accepted from a closed connection follows everything that connection sent
  before it; this build already acted in order; source: fourth review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-6Z86Z): the frozen stop exchange ended "as R-QKWRB says", which froze every detail of ending (the
  hangup, the socket's removal, the flush) along with the exchange. It now says only that the host ends, and R-QKWRB
  stays ordinary contract; source: fourth review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-6Z86Z): the contract still told a client to signal the child only while a fresh `Info` reports it
  running, which would forbid a supervisor that can revalidate a process on its own from cleaning up after the host has
  gone. The contract now says only what an `Info` tells a client about the child and leaves when to signal to the
  client's own process-cleanup rules; source: fourth review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-G7KCV): the sentence that a gap depends only on how much output arrived since the latest checkpoint was
  dropped: once the trim point became this build's accounting, two builds may keep different stretches for the same
  output, and the retained start a client reads is what counts; source: fourth review of PR 1 of plan
  directly-integrated-harnesses-acp.
- 2026-12-09 (R-P9XSW): "in version 1, that is the only `Error` sent before `Welcome`" read as if a later host version
  could send another `Error` to a version-1 `Hello`. It now says that to a `Hello` offering version 0 or 1, `Error` 3 is
  the only one, in every host version; source: fourth review of PR 1 of plan directly-integrated-harnesses-acp.

## Fifth review of PR 1, before it shipped

- 2026-12-09 (R-6Z86Z, R-D5JYH): the fourth review's wording said the frame header, the fixed `Hello`, the version-1
  lifecycle encodings and the `Error` layout stay the terminal host's forever, and that no version of either host gives
  them other bytes. That bound the terminal host beyond its own change policy, and it read as freezing a later agent
  host version's `Welcome`, `Busy`, `Shutdown` and `Goodbye` too, although the contract also said a later version's
  `Shutdown` need not look the same. The contract now separates the two: the frame header, the fixed `Hello` and the
  `Error` layout are invariant across every agent host version, the other lifecycle encodings are fixed for version 1
  (what a version-1 connection and the stop client meet), and a later version may define its own exchanges once
  negotiated. It binds only the agent host and leaves the terminal host's bytes to that host's change policy; that the
  two hosts' version-1 lifecycle frames match byte for byte, which the stop client relies on, stays. The summary now
  also names a later version's freedom over what its own connections exchange; source: fifth review of PR 1 of plan
  directly-integrated-harnesses-acp.
- 2026-12-09 (R-6Z86Z, R-P9XSW, R-D5JYH): "a changed answer stays distinguishable from version 1's" could not hold for
  the freedoms listed beside it (`Busy` has no fields, and a later host that welcomes a later `Hello` with version 1
  gives version 1's bytes). The rule's purpose is now stated instead: an answer a version-1 host could give keeps its
  version-1 meaning, so a later host may give the same bytes, never with another meaning; source: fifth review of PR 1
  of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-6Z86Z, R-D5JYH): new `Error` codes were said to be sent only on connections that negotiated the version
  that adds them, which left out the one `Error` a host can send before any version is negotiated, the answer to a
  `Hello`. They are now sent only in answer to a `Hello` that offers, or on a connection that negotiated, that version;
  source: fifth review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-6Z86Z): the list of what is shared byte for byte included "every rule that applies before a whole
  `Hello` is read". The agent host's pre-`Hello` limits are tunables held to floors and the terminal host's are its own
  constants, so what is shared is the shape of what happens before a whole `Hello` is read, and the text now says so;
  source: fifth review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-P9XSW): the version-0 sentence still read as if a `Hello` offering version 1 could draw `Error` 3. It
  now says a `Hello` offering version 0 gets `Error` 3 and one offering version 1 gets no `Error` before `Welcome`, in
  every host version; source: fifth review of PR 1 of plan directly-integrated-harnesses-acp.
- 2026-12-09 (R-P9XSW, R-1V0H3): the promise that a closed connection's accepted `Input` follows everything it sent
  before now says that acting on a `Checkpoint` includes rejecting it, so a client that pipelines a `Checkpoint` before
  an `Input` relies on it only for a checkpoint it knows will be accepted. The test the rule cites asserted this build's
  drain (both frames acted on), which a later build that drops both would fail while keeping the contract; it now
  asserts only the ordering, and a separate test cited by R-1V0H3 pins this build's drain; source: fifth review of PR 1
  of plan directly-integrated-harnesses-acp.

## Sixth review of PR 1, before it shipped

- 2026-12-09 (R-P9XSW, R-6Z86Z): the greeting rule listed only `Busy` and `Welcome` as the answer to a `Hello` offering
  "version 1 or later", which the change policy contradicts for a later version (its own `Busy` policy, new `Error`
  codes to a `Hello` offering it). The two-branch rule is now this version's, every host version answers a `Hello`
  offering version 1 that way, and a later version's answer to a later offer is that version's; `Busy` and `Welcome` are
  described as what a client offering version 1 meets rather than what a negotiated connection meets; the pre-`Hello`
  item sits apart from the byte-for-byte list; the cross-host `Error` 1 is scoped to version 1, and the terminal-host
  disclaimer excepts the kind ranges this contract reserves for both hosts; source: sixth review of PR 1 of plan
  directly-integrated-harnesses-acp.
- 2026-12-09 (R-P9XSW): its confirm found one more sentence binding later offers: a client the host stopped reading made
  "every newcomer without `take_over`" get `Busy` in every version. That now holds for this version whatever the
  newcomer offers, and for every host version when it offers version 1; source: confirm of the sixth review of PR 1 of
  plan directly-integrated-harnesses-acp.

## Summary clarifications

- 2026-12-12 (R-6338B): the summary now says what the detail always did: the host's own environment is its starter's to
  keep free of secrets, and the socket's directory is the boundary, which the caller creates private. A supervisor
  change that checks that directory before every contact (`crates/farhelm-supervisor/src/hosts`, R-9K9QQ) rests on it,
  and a summary-only reader could not see it. "Creates" rather than "keeps" private, so it reads as no duty to repair
  the directory, which R-9Q4QD forbids; no behavior changed; source: review of PR 01 of plan agent-run-cleanup.

## Testing bar

- 2026-12-18 (R-1JM4B, R-SMCM7): confirmed with the maintainer: the crate takes the terminal host's full testing bar,
  since running agent hosts outlive upgrades the same way. That is at least 95% line coverage, with branch coverage
  reported only and no fault-injection layer for the system-call failure paths no test can reach; mutation testing when
  the crate changes, with every surviving mutant killed by a test or recorded with its reason in
  `crates/agent-host/TESTING.md`; a check that the code's constants are `CONTRACT.md`'s frozen bounds; and the crate's
  suite in the focused macOS CI job. The alternatives were a protocol-only bar (which the report of plan
  directly-integrated-harnesses-acp recommended) and keeping the tests the crate had. The maintainer's reason was that
  the same bar should hold, and that it had been overlooked when the agent host was introduced. This settles the open
  question R-1JM4B carried; source: planning of plan agent-host-wire-compat-testing.
