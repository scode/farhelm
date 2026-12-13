+++
summary = "A tiny long-lived process that keeps one program on plain pipes alive and journals its output for one client; the terminal host's sibling for programs that speak a protocol over stdio. Holds the permanent wire, journal and process contract and its change policy."
implements = ["direct-agents","durability-and-upgrades","hosts-provisioning"]

[[owns]]
path = "crates/farhelm/tests/agent_host_entry.rs"
tag = "permanent"
reason = "process-level test of this crate's entry point through the real farhelm binary; stays in the CLI crate's tests"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "the permanent wire, journal and process contract of a program that outlives every release, kept whole in one place as crates/terminal-host/SPEC.md is; not folded to fit"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "one summary line per section of the permanent contract (20 rules), over the 2.5 KB module cap; left for summary maintenance"
+++

# Agent host: the contract

NOTE: This is the contract for a program that is meant to almost never change. A running agent host outlives every
update of the program that talks to it, so everything below that a client can observe (the wire protocol, the journal's
behavior, the child's process setup) is permanent once shipped. Read R-D5JYH ("Change policy") before changing anything
in this crate, and read this whole file, not only its summary, before changing the crate or code that starts or talks to
an agent host. The rule titles double as the section names the crate's code cites (`CONTRACT.md, "Journal"`).

## Summary

**What it is**

- R-FNSZQ: An agent host owns one program on three plain pipes, journals its stdout and stderr in memory, and serves the
  journal and input to one client at a time over a unix socket; it does not interpret output.
- R-6Z86Z: Version 1's lifecycle frames are the terminal host's byte for byte; no agent host version changes the frame
  header, the fixed `Hello` or the `Error` layout, and the other lifecycle encodings are fixed for version 1; what
  happens before a whole `Hello` is read and the version-1 stop exchange on a version-1 connection are frozen; a later
  version changes only what it answers to a `Hello` offering it and what its own connections exchange, and an answer a
  version-1 host could give keeps its version-1 meaning; every other kind lies in ranges reserved for the agent host,
  which no terminal host kind uses; version 1 has no stop that only closes stdin, and `child_pid` is a sample, so a
  fresh `Info` narrows the pid-reuse window but does not close it, and when to signal is the client's own cleanup rules'
  business.
- R-02TNB: One output stream with one offset covers both pipes in the host's read order; a checkpoint is the client's
  opaque blob at an offset.

**Lifecycle**

- R-7T27V: The host runs as `farhelm internal agent-host`, takes no version lock, and runs before anything starts a
  thread.
- R-B3W16: The command line is the two arguments `--socket` and an absolute path; everything about the child arrives on
  stdin as one `Spawn` frame, whose program is an absolute path.
- R-Q3EPQ: The start is two-stage with a synchronous readiness report and leaves nothing behind when it fails.
- R-ZS64S: The child gets exactly the given argv, cwd and env, its own session with no controlling terminal, three
  pipes, default signals, an empty mask and no other descriptor.
- R-W8GJX: Child exit (reaped, output drained, exit journaled) and each pipe's end (no more bytes from it, journaled as
  a stream-closed record) are separate events, and neither ends the host.
- R-QKWRB: Only `Shutdown`, a fatal signal or the machine stopping end a host; ending by `Shutdown` or SIGTERM closes
  the pipes, hangs up an unreaped child's process group (no hangup after SIGKILL), and does not wait for the child.

**Journal**

- R-G7KCV: The journal is the latest checkpoint plus the newest output after it: never more than `journal_cap` bytes of
  it, and at least what fits the cap at 64 bytes per run besides its bytes; exit and stream-closed records are never
  trimmed.
- R-7ZG3F: A checkpoint is accepted unless too large, before the current one, or after the end, in that order; each
  acceptance takes the next sequence number.
- R-00SKY: A read continues within the retained tail and otherwise rebuilds from the checkpoint, gap and whole tail; an
  `Output` never mixes the pipes; a client adopts a host with `Info`, then `Read` from the checkpoint's offset.

**Protocol**

- R-WBBN6: Every message is one length-prefixed, kind-tagged frame with big-endian fields and strict decoding.
- R-P9XSW: Connections negotiate with the terminal host's fixed `Hello`, which version 1 answers as terminal hosts do:
  one client, `Busy` or take-over, a `Hello` read the same way in every version and answered in the offered version's
  terms; the greeting is always accepted, silent peers hold bounded resources, a `Hello` offering version 1 with
  take-over, then `Shutdown`, sent back to back and both received whole before the close, still end the host, and an
  `Input` accepted from a closed connection follows everything that connection sent before it.
- R-R745N: Version 1's client messages are `Hello`, `Info`, `Read`, `Checkpoint`, `Input` and `Shutdown`.
- R-BEYC2: Version 1's host messages and their fields, the `Error` codes and the checkpoint rejection reasons are fixed;
  an `InfoReply` reports the host's state when it acted on the `Info`.
- R-2EFTN: Accepted input is written to stdin in order whichever connection sent it, discarded only when stdin breaks, a
  `Shutdown` is accepted (the stdin cutoff) or the host ends, and acknowledged per `Input` at its host-lifetime
  position; control messages never wait behind input while the client keeps its unacknowledged input and unread replies
  within the bounds.
- R-44FSA: Version 1's decoder ceilings are fixed, and the host's memory and descriptors are bounded by tunables held to
  the contract's guarantees.
- R-6338B: The host trusts its own user, refuses other users where it can tell, and keeps secrets off its command line,
  its own environment being the starter's to keep free of them; its socket's directory is the boundary, and creating it
  private is the caller's job.
- R-D5JYH: The protocol only grows; nothing before a whole `Hello` depends on a version, and a `Hello` offering N gets
  only answers a version-N client understands; decoder ceilings belong to a version, host-wide bounds say what an older
  connection gets; the journal and process setup are contract too, the tunable internals are not; golden fixtures stay
  for good.

## Rules

### R-FNSZQ: What it is

An agent host is one small, long-lived process that owns one child process whose standard streams are plain pipes, no
pseudo-terminal. It keeps a bounded, in-memory journal of everything the child writes to stdout and stderr, and serves
it, along with input to the child's stdin and lifecycle control, to one client at a time over a unix socket.

It does not interpret output. It never parses what the program prints, frames no messages inside it and answers nothing
on the program's behalf; all of that belongs to the client, which also gives the host an opaque checkpoint of its own
state now and then so the journal can be trimmed. A client that crashes or restarts can therefore rebuild its view from
the host's latest checkpoint plus the raw output after it, while the program keeps running undisturbed.

What it is not:

- Not a multiplexer. It serves exactly one program, and one client connection at a time.
- Not a supervisor. It does not restart its child, signal it on request, or track its descendants. It reports the
  child's exit and keeps serving until it is told to stop.
- Not persistent. Nothing it holds is ever written to disk; when the host ends, the journal is gone.
- Not an access-control boundary between processes of the same user. See R-6338B ("Security").

Why: a program that speaks a protocol over its standard streams (an ACP agent, say) needs what a terminal host gives a
terminal program, a process that outlives the supervisor and keeps what the program said, without a pty in the way.

enforced_by: review

### R-6Z86Z: Relation to the terminal host

The agent host is the terminal host's sibling (`crates/terminal-host/SPEC.md`). Shared with it byte for byte, so that a
client that only greets a host and shuts it down (`farhelm internal stop-terminal-hosts`, the test state sweep) ends
either kind without knowing which it reached: the frame header and field encodings (R-WBBN6), the version-1 encodings of
`Hello` 0x10, `Shutdown` 0x16, `Welcome` 0x80, `Busy` 0x81, `Error` 0x8c and `Goodbye` 0x8d, the reserved kind 0x82;
and, in shape rather than bytes, what happens before a whole `Hello` is read (R-P9XSW). These kinds are the **lifecycle
kinds**. That the agent host's version-1 lifecycle frames equal the terminal host's byte for byte is what the stop
client relies on, and the crate's tests compare them with the terminal host's own encodings.

How long those bytes hold differs. The frame header, the fixed `Hello` and the `Error` layout are invariant across every
version of this host: no version of the agent host gives them other bytes. The other lifecycle encodings (`Welcome`,
`Busy`, `Shutdown` and `Goodbye`) are fixed for version 1: they are what a client that offers version 1, and so the stop
client, meets; a later version may define its own answers to a `Hello` offering it and its own exchanges once
negotiated. The terminal host's bytes are kept by its own change policy (`crates/terminal-host/SPEC.md`, "Change
policy"); beyond the kind ranges reserved below, this contract claims nothing for it.

Three things about the lifecycle kinds hold in every version, forever:

- Everything that happens on a connection before the host has read a whole `Hello`: how `Hello` is encoded, and what
  R-P9XSW promises about a connection until one arrives.
- The stop exchange, on a connection that negotiated version 1: a client that offers version 1 in `Hello` with take-over
  and then sends `Shutdown` receives `Welcome` for version 1, then `Goodbye` or `Error`, with nothing in between, all in
  their version-1 encodings, and the host ends (R-QKWRB). A stop client that knows only that exchange therefore stops an
  agent host of any version.
- The layout of `Error`: a u16 code, then the message as `bytes`.

What a later version may change is what a host answers to a `Hello` that offers that version (which version it welcomes
with, when it answers `Busy`, new `Error` codes) and what a connection that negotiated it exchanges; never the frame
header, the fixed `Hello` or the `Error` layout. An answer a version-1 host could give keeps its version-1 meaning: a
later host may give the same bytes, never with another meaning, because a client cannot know the host's version before
the answer arrives, and one that offers a later version may meet a version-1 host, which answers as version 1 does. New
`Error` codes, like any new value of an enumerated field (R-D5JYH), are sent only in answer to a `Hello` that offers, or
on a connection that negotiated, the version that adds them, so a client that offered version 1, a stop client included,
only ever sees codes 1 to 3.

The host decodes `Hello` with a fixed codec, version 1's, because no version is agreed before it. A stop client offers
version 1, so it meets only version 1's codec, whatever the host's newest version is. This host also routes `Shutdown`
on every connection to that fixed codec rather than to the negotiated version's: a choice of this build, which keeps one
definition of those bytes, not a promise that a later version's `Shutdown` looks the same.

Every other kind lies in ranges reserved for the agent host in all its versions: client kinds 0x40 to 0x5f, host kinds
0xc0 to 0xdf. The agent host never allocates a kind outside them other than the lifecycle kinds, and no terminal host
version has used a kind inside them. In version 1, a client that sends a terminal host message to an agent host, or the
other way round, gets "unknown kind, malformed" (`Error` 1) and never a body read as some other message. That separation
is part of this contract and binds both hosts: a later terminal host version must not give a kind in these ranges a
meaning, and a later agent host version must not give one outside them a meaning. The child spec's kind is 0x02, not the
terminal host's 0x01, so one host's spec handed to the other is refused at start.

What the agent host leaves out on purpose: the pty, sizes and `Resize`, snapshot positions with resize indices,
`delivered_end`, `ATOMIC_INPUT`, and any message to signal the child or close its stdin.

- `delivered_end`: in the terminal host it exists only to suppress side effects of replaying output a client already
  processed. Answering a terminal's queries a second time would put a second copy of the answers into the program's
  input and corrupt it (the supervisor's R-XKKMQ). An agent's output does ask for answers (an ACP permission request,
  say), but a replay from the checkpoint never skips one the journal still retains: a client that rebuilds sees every
  retained request after the state its checkpoint holds, and tells the ones it already answered from the rest by what it
  recorded in that checkpoint (the replies it meant to send, and the input positions they took) and by `input_accepted`
  and `input_written` (R-2EFTN), which say whether a reply reached the host and the program. Output the journal trimmed
  before the client checkpointed past it is not replayed but replaced by a `Gap` (R-G7KCV), and a request may be among
  it; the client must surface that gap and handle the degraded state it leaves, as R-G7KCV says. Processing other output
  again costs duplicate alerts and the like, which a client avoids the same way. And "written to a socket" never meant
  "processed".
- Signalling the child, and closing only its stdin: version 1 has no stop that closes stdin alone and waits for the
  program to finish. Ending the host by `Shutdown` closes all three pipes and hangs up the child's process group
  together (R-QKWRB), the pipe analogue of a terminal host's hangup, whose stop is a hangup too. A later version can add
  a stdin half-close, for hosts started under it, if a client ever needs one. A client that signals the program does so
  itself, to the child's process group. What an `Info` tells it is a sample: `child_pid` and `child` are what the host
  observed when it acted on the `Info` (R-BEYC2). `child` 0 means the host had not reaped the child then, so the pid,
  and the process group's number with it, still named the child at that moment; once the host reaps it, both may come to
  belong to other processes, and the host may reap it before the reply arrives. A fresh `Info` therefore narrows the
  window in which a pid can be stale but does not close it; a process group's number is not reused while the group has
  members. When a client signals, and how it makes sure the process it signals is still the program's, are its own
  process-cleanup rules' business (the supervisor's are in `CONTRACT/process-cleanup.md` and
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md`), not this host's. A client that wants the host's word on the child
  asks before it sends `Shutdown`: after it there is no host left to ask.

Why: one stop client for both kinds of host, with no way for a mix-up to be misread as valid traffic.

enforced_by: test:tests/protocol_codec.rs::connection_frames_are_the_terminal_hosts_byte_for_byte,
test:tests/protocol_codec.rs::the_lifecycle_codec_is_version_ones_lifecycle_frames_only,
test:tests/protocol_codec.rs::every_other_kind_is_distinct_from_the_terminal_hosts,
test:tests/host_lifecycle.rs::the_terminal_hosts_client_stops_an_agent_host, review

### R-02TNB: Terms

- **Output stream**: every byte the host reads from the child's stdout and stderr pipes, in the order the host read
  them. A byte's **offset** is its position in the output stream, counting from 0 at spawn. Both pipes share the one
  offset. The interleaving between the two pipes is the host's read order, not the order the program wrote in: bytes
  written to stdout and then stderr can be read the other way round, and nothing in the stream says otherwise.
- **Pipe**: which of the two a byte came from, stdout (0) or stderr (1). Every `Output` names one, and never mixes them.
- **Run**: a stretch of the output stream read from one pipe with no byte from the other between.
- **Record**: an entry in the journal. There are four kinds: output (bytes from one pipe at an offset), gap (output was
  trimmed, or lies before a checkpoint taken below retained output), exit (the child was reaped) and stream-closed (the
  host will deliver no more bytes from one output pipe).
- **Checkpoint**: an opaque blob the client hands the host, together with the offset it reflects. The host stores the
  latest accepted one and never looks inside it.
- **Tail**: the records after the checkpoint's offset that the host still retains.
- **Client tag**: opaque bytes given at spawn and returned verbatim in `InfoReply`. The host attaches no meaning to
  them.
- **Input position**: a count of the input bytes the host accepted (R-2EFTN) since spawn, from every connection,
  starting at 0. The `Input`s a host accepts take consecutive positions in the order it accepts them; written bytes are
  always a prefix of the accepted ones.

enforced_by: review

### R-7T27V: How the host is started

The host ships inside the `farhelm` binary as `farhelm internal agent-host --socket <path>`. That command takes no
version lock, and it runs before anything starts a thread (no async runtime, no logging thread).

Why: a host lives for weeks and must keep neither pruning nor uninstall waiting, and the host forks.

enforced_by: test:/crates/farhelm/tests/agent_host_entry.rs::an_agent_host_holds_no_version_of_farhelm,
test:/crates/farhelm/tests/agent_host_entry.rs::an_agent_host_starts_while_its_version_is_held_exclusively, review

### R-B3W16: Command line and child spec

```
<program> --socket <path>
```

`<program>` stands for whatever program runs the host; the contract is what follows it: exactly two arguments,
`--socket` and the path, as separate elements of argv. The path must be absolute. The joined form `--socket=<path>` is
not supported, and it and anything else is a usage error (exit status 2, one line on stderr). (The host changes to `/`
before it binds, so a relative path would name a different place than the caller meant.) Stopping clients recognize a
host's process by argv ending in these two elements, which is why the form is pinned.

The command line deliberately carries nothing else. A host lives for weeks and its argv is readable by any process on
the machine, while the child's environment may hold credentials. Everything about the child arrives on the host's stdin
as the **child spec**: exactly one `Spawn` frame (kind 0x02, see R-WBBN6), after which stdin must reach end of file. It
is the one frame not limited by `MAX_FRAME`: its length field may be up to `MAX_SPEC`, so the host reads at most
`MAX_SPEC` + 5 bytes from stdin: the four of the length field, the frame, and one byte more that tells a spec past the
limit from one exactly at it.

`Spawn` fields, in order:

| Field                | Encoding        | Meaning                                                                         |
| -------------------- | --------------- | ------------------------------------------------------------------------------- |
| `spec_version`       | u32             | 1. Any other value is refused.                                                  |
| `argv`               | list of bytes   | The child's argv, at least one entry; `argv[0]` is the program's absolute path. |
| `cwd`                | bytes           | The child's working directory, absolute.                                        |
| `env`                | list of bytes   | The child's complete environment, each entry `NAME=value` with a nonempty name. |
| `journal_cap`        | u64             | Tail budget in bytes (R-G7KCV), `MIN_JOURNAL_CAP` to `MAX_JOURNAL_CAP`.         |
| `tag`                | bytes           | The client tag, at most `MAX_TAG` bytes.                                        |
| `initial_checkpoint` | option of bytes | A checkpoint at offset 0, at most `MAX_CHECKPOINT` bytes. Absent means none.    |

No entry of `argv` or `env`, and not `cwd`, contains a NUL byte. A spec that breaks any of these rules is refused at
start.

The program is `argv[0]` exactly, and it must be an absolute path: the host does no `PATH` lookup, so a bare name or a
relative path is refused at start, and the starter resolves the program first. The file is executed as it is: one the
kernel cannot execute (a script without a `#!` line, say) is refused at start, with no retry through `/bin/sh` as
`execvp` does.

The child's environment is exactly `env`; the host adds and removes nothing, and its own environment never reaches the
child. The host's own environment is irrelevant to its behavior.

enforced_by: test:tests/protocol_codec.rs::invalid_child_specs_are_refused,
test:tests/protocol_codec.rs::a_child_spec_of_exactly_its_limit_decodes,
test:tests/host_process.rs::the_command_line_takes_only_a_socket_path,
test:tests/host_process.rs::an_oversized_child_spec_is_refused,
test:tests/host_process.rs::a_program_that_is_not_an_absolute_path_is_refused,
test:/crates/farhelm/tests/agent_host_entry.rs::the_joined_socket_argument_is_refused,
test:tests/host_process.rs::the_childs_environment_is_exact_and_stays_off_the_host, review

### R-Q3EPQ: Start and readiness

The host starts in two stages, so that the process that started it learns synchronously whether the host and its child
are running, and never has to reap a long-lived process:

1. The **first stage** reads and validates the child spec, then forks the second stage and waits.
2. The **second stage** calls `setsid` (it leads a new session and has no controlling terminal), installs its signal
   handlers, binds and listens on the socket, creates the child's pipes, and starts the child (R-ZS64S). When the child
   has exec'd its program, the second stage tells the first stage it is ready.
3. The first stage exits 0 on readiness. On any failure it prints one line to stderr and exits 1, and nothing is left
   behind: the second stage reports its error and exits, after reaping a child that failed to start and removing the
   socket if it had bound it. A SIGTERM during the start leaves nothing behind either: before the handlers are installed
   there is no socket yet; once they are, the start checks for one at fixed points up to its last step before readiness:
   one seen at a check fails the start (a child already started is killed and reaped first), and one that arrives after
   the last check lets the start be reported and then ends the host at once (R-QKWRB), removing the socket.
4. When the second stage cannot tell the first stage it is ready, because the first stage is gone (killed by a starter
   that gave up waiting, say), the start fails the same way: the child's process group is killed, the child reaped, the
   socket removed, and the second stage exits. Its starter was not told that the host started, so a host that ran on
   would serve a program nobody knows about. Once the report is written the host runs, even if the first stage dies
   before it exits: a starter that sees the first stage killed by a signal cannot tell which happened, and ends whatever
   answers at the socket.

The socket path must not exist; the host never removes or replaces an existing file there. Its parent directory is the
caller's to create and protect.

After readiness, the second stage (the host proper) has stdin, stdout and stderr on `/dev/null` (whether or not its
starter left them open), its working directory is `/` (so it never keeps a directory busy), and it holds no file
descriptor except its listening socket, its ends of the child's three pipes, its client connections and an internal
signal pipe. Every descriptor it inherited is closed. SIGHUP, SIGINT and SIGPIPE are ignored, and its signal mask is
empty whatever its starter's was: a mask survives fork and exec, and a blocked SIGTERM or SIGCHLD would keep it from
ending or from noticing its child's exit. SIGTERM ends it at once (R-QKWRB).

enforced_by: test:tests/host_lifecycle.rs::a_child_that_cannot_start_refuses_the_start,
test:tests/host_lifecycle.rs::bad_starts_are_refused,
test:tests/host_process.rs::a_failure_after_binding_leaves_no_socket,
test:tests/host_process.rs::the_host_clears_its_starters_signal_mask,
test:tests/host_process.rs::descriptors_are_not_inherited_and_the_host_does_not_pin_a_directory, review

### R-ZS64S: The child

The child runs `argv` in `cwd` with exactly `env`, as the leader of a new session and process group with no controlling
terminal. Its stdin, stdout and stderr are three pipes: the host holds stdin's write end and the read ends of stdout and
stderr, each non-blocking and close-on-exec on the host's side; the child's ends are ordinary blocking pipe ends. It
starts with every signal at its default disposition and an empty signal mask: ignored dispositions survive `exec`, so a
child started with SIGPIPE ignored would never die of a broken pipe, and neither would anything it runs. It inherits no
other descriptor.

Why: a program that talks over its standard streams expects pipes it can read and write in the ordinary way, and its own
process group is what lets a client end the program and everything it started with one signal.

enforced_by: test:tests/host_process.rs::the_childs_stdio_are_pipes_and_it_has_no_terminal,
test:tests/host_process.rs::the_child_starts_with_default_signals_and_an_empty_mask,
test:tests/host_process.rs::descriptors_are_not_inherited_and_the_host_does_not_pin_a_directory, review

### R-W8GJX: Child exit and end of output

Two events that are easy to conflate are kept apart:

- **Child exit**: the host reaps its direct child (it waits only for that one process; descendants it started are not
  its to reap). It then reads whatever output is already available on either pipe, for a bounded time and amount (a
  tunable internal), appends an exit record with the child's exit status or terminating signal at the current offset,
  and goes on.
- **End of output**: the end of both the stdout and the stderr pipe, which comes once every process holding their write
  ends (the child and whatever inherited them) has closed them. Output that arrives after the exit record is journaled
  after it like any other. Nothing ends a pipe when the child exits: a descendant that still holds one can go on writing
  for as long as it likes, on every platform. A live child that closes one of its output pipes, with nothing else
  holding it, ends that pipe's output while it runs; the other pipe is not affected.
- **Stream closed**: when the host will deliver no more bytes from a pipe, because it read end of file there or reading
  it failed, it journals a stream-closed record naming the pipe, at the end of the output stream as it stood when the
  host saw that, at most once per pipe, so at most two exist. The record is not evidence of a clean end of file: a read
  error ends a pipe the same way. It is recorded whether or not the child was reaped by then: the kernel closes an
  exiting child's pipes before the child can be reaped, so which of the two the host sees first is a race, and a record
  that depended on it would come and go with the timing. A client that sees stdout's record while the child still runs
  knows no more output can come on it.

None of these events ends the host. It keeps serving the journal until it is told to stop. Process-tree cleanup is the
client's business; the host offers no signal message.

Input written once nothing holds stdin's read end is discarded (R-2EFTN).

enforced_by: test:tests/host_lifecycle.rs::the_host_outlives_its_child,
test:tests/host_lifecycle.rs::the_exit_is_reported_while_a_descendant_holds_the_pipes,
test:tests/host_lifecycle.rs::output_before_a_client_connects_is_kept_and_the_exit_follows_it,
test:tests/host_lifecycle.rs::the_exited_child_is_reaped, test:tests/host_process.rs::a_signal_exit_is_reported_as_such,
test:tests/journal_model.rs::stream_ends_are_replayed_like_the_exit, review

### R-QKWRB: Ending

Only three things end a host: a `Shutdown` message, SIGTERM (or any other signal that kills it), and the machine
stopping. It has no idle timeout. On `Shutdown` or SIGTERM it closes its ends of the child's pipes (the child then reads
end of file on stdin, and its next write to stdout or stderr fails with `EPIPE`, or kills it with SIGPIPE), sends SIGHUP
to the child's process group if it has not reaped the child, removes its socket file if the file at that path is still
the socket it bound (one that something else put there since is left alone), and exits 0 without waiting for anything:
not for the child, nor for anything it started. Pending input is discarded, and not acknowledged; after `Shutdown` none
is left by then, since accepting the `Shutdown` discarded it (the stdin cutoff, R-2EFTN).

No ending closes stdin alone and leaves the program to finish on its own: the pipes close and the group is hung up
together, as a terminal host's stop is a hangup (R-6Z86Z).

The SIGHUP is what reaches a program that ignores end of file on stdin and writes nothing (one waiting on a timer or the
network, say), as a terminal host's child gets one when its pty closes. It goes only to a child not yet reaped: until
then the child's pid, and so its process group's number, cannot belong to anything else, and after it they can. A
program that ignores SIGHUP as well outlives its host, and ending it is the client's business (R-6Z86Z).

After `Shutdown` it first sends `Goodbye` to the client that asked: frames queued for the client and not started yet
(replies and stream records alike) are dropped, except a `Welcome` not written yet, which always comes first. So
`Goodbye` follows at most that `Welcome` and the rest of a frame already partly written. A client that wants the replies
to what it sent before `Shutdown` waits for them before sending it. From then on the host takes no new connection,
closes the connections still waiting for their `Hello`, and acts on nothing more the client sends. It ends as soon as
`Goodbye` is written, and after a bounded flush time (a tunable internal) without it if the client does not read. A
client whose connection closed before `Goodbye` could be sent (R-P9XSW) gets none, and the host ends at once.

A host killed by a signal it cannot handle (SIGKILL) cannot remove its socket file, which stays behind and refuses
connections. The kernel still closes the host's pipe ends, so the child gets its end of file and broken pipe all the
same, but no SIGHUP.

enforced_by: test:tests/host_lifecycle.rs::shutdown_ends_the_host_and_closes_the_pipes,
test:tests/host_lifecycle.rs::sigterm_ends_the_host, test:tests/host_lifecycle.rs::shutdown_does_not_wait_for_the_child,
test:tests/host_lifecycle.rs::ending_the_host_hangs_up_the_child,
test:tests/host_lifecycle.rs::a_shutdown_sent_just_before_closing_still_ends_the_host,
test:tests/host_lifecycle.rs::a_host_killed_with_sigkill_closes_its_childs_pipes, review

### R-G7KCV: Journal

The journal is the latest checkpoint plus the tail after it, all in memory:

- The **checkpoint** is the initial checkpoint from the child spec (at offset 0), or none, until a client's `Checkpoint`
  is accepted.
- The **tail** holds output and gap records after the checkpoint's offset, in the order they happened, and the exit and
  stream-closed records (which a later checkpoint does not drop, so they can lie before the checkpoint's offset).
- The tail's retained output is a contiguous stretch that ends at the end of the output stream: the host only ever drops
  the oldest output, partially from the front of a run if need be. It never holds more than `journal_cap` bytes of
  output. And it holds at least the latest output after the checkpoint whose bytes plus 64 for each run any of them
  belongs to add up to at most `journal_cap`, or all of it when there is less. That floor holds whatever the host
  charges for a run and however it stores the output. Where between the floor and the cap the host trims, and when, is
  this build's accounting (INTERNALS.md, R-1V0H3), not contract. Exit and stream-closed records are never dropped.

The tail starts with a **gap** exactly when retained output starts after the checkpoint's offset: output after the
checkpoint was trimmed, or the checkpoint was taken below the start of retained output (R-7ZG3F). The gap runs from the
checkpoint's offset to where retained output starts. A client that reads across the gap cannot rebuild what the missing
bytes did; that is a degraded state the client must handle.

Output is discarded only by trimming or by an accepted checkpoint, never because a client read it.

Why 64 bytes per run in the floor: the journal must remember where each run starts so that an `Output` never mixes the
pipes, and a program alternating single bytes between stdout and stderr makes one run per byte. The host charges each
retained run against the cap, which keeps what it holds within a small multiple of the cap however the program writes,
as the terminal host's charge for each resize record does. That charge is a tunable internal (INTERNALS.md, R-WK4CM),
held to at most 64 bytes so that the floor above can be stated once for every build.

enforced_by: test:tests/journal_model.rs::a_small_journal_streams_and_checkpoints_exactly,
test:tests/journal_model.rs::a_cursor_behind_the_trim_jumps_with_one_gap,
test:tests/journal_model.rs::the_journal_agrees_with_a_model_that_keeps_everything,
test:tests/host_lifecycle.rs::output_beyond_the_cap_leaves_a_gap, review

### R-7ZG3F: Checkpoints

A client sends `Checkpoint` with an offset and a blob. The host accepts it when all of these hold, and otherwise rejects
it and keeps the journal as it was. The first condition that fails, in this order, gives the rejection reason:

1. the blob is at most `MAX_CHECKPOINT` bytes (a larger one is rejected, not a malformed frame, up to what `MAX_FRAME`
   lets a frame hold);
2. the offset is at or after the current checkpoint's offset (0 when none is stored);
3. the offset is at or before the end of the output stream.

Accepting replaces the stored checkpoint and drops every output record before the offset. An offset before the start of
retained output is accepted too: nothing retained lies before it, and the tail then starts with a gap from the
checkpoint's offset to the start of retained output (R-G7KCV). A client that rebuilt its state from an older position
still holds the best state a later reader can start from, and refusing it would leave an older checkpoint, and so a
longer gap, in place. Exit and stream-closed records stay.

Each stored checkpoint has a **sequence number**. The initial checkpoint is 1, each acceptance takes the next number (so
the first accepted checkpoint is 1 without an initial checkpoint and 2 with one), and 0 means none is stored.
`CheckpointAccepted` returns it with the offset, and `CheckpointRecord` and `InfoReply` carry it. Within one host, a
sequence number names one checkpoint: two records with the same number hold the same state.

enforced_by: test:tests/journal_model.rs::checkpoint_rejections_come_in_order,
test:tests/journal_model.rs::a_checkpoint_below_the_retained_output_leaves_a_gap,
test:tests/host_lifecycle.rs::a_new_client_starts_from_the_accepted_checkpoint, review

### R-00SKY: Reading

`Read` names the offset the client has already processed. The host then sends what lies after it, and keeps streaming
new records as they happen:

- If the offset is within the retained tail (at or after the start of retained output and at or before the end), the
  host sends the records after it.
- Otherwise (the client has nothing, or what it needs was trimmed or replaced by a checkpoint), the host sends the
  stored checkpoint record if there is one, then the gap record if there is one, then the whole tail. A client rebuilds
  from the checkpoint record, unless it already holds the state of that exact sequence number (R-7ZG3F): only then may
  it skip the record and treat what follows as continuing from it.
- A read at exactly the stored checkpoint's offset counts as "otherwise" when a checkpoint is stored. A client with
  nothing reads from 0, which is the initial checkpoint's offset; one that already has the checkpoint just receives it
  again.

Exit and stream-closed records are each sent once in a `Read`'s stream, in the order they were journaled, after the
records before them, whether or not the client's offset is past them; a client reading from a later offset still learns
that the child exited and which pipes ended.

A stream that sent a checkpoint record and finds a newer checkpoint accepted before it went on sends a gap from the
checkpoint it sent to where the tail now starts, because what lay between is gone. So does a stream whose next records
an accepted checkpoint dropped (a client that checkpoints past what it has been sent): it receives a gap to where the
tail now starts.

The host never blocks on a slow client. It writes as much as the socket accepts and keeps the rest in the journal; a
client that falls behind far enough to have its next records trimmed receives the gap and continues after it.

A client adopting a host (after its own restart, say) asks `Info` first, then sends `Read` with the `checkpoint_offset`
the reply gave, which is 0 when `checkpoint_seq` is 0 (no checkpoint is stored). With a checkpoint stored, that read is
a rebuild by the rules above: the stream starts with the checkpoint record, then the gap if there is one, then the whole
tail, then live records. With none stored it reads from 0: the gap if output was trimmed, then the tail. Either way
nothing after the stored state is skipped, so the client may rebuild from that stream alone.

An `Output` never mixes the pipes: it ends at the end of its run at the latest. Beyond that, where one `Output` ends and
the next begins carries no meaning: it falls where the host's storage, a change of pipe, the exit or a pipe's end
happens to divide the output, not where the program's writes or the host's reads did. A client that frames messages
inside the output (lines of JSON, say) reassembles them across `Output`s of the same pipe.

There is no delivered-output watermark (R-6Z86Z says why): a client that rebuilds after a crash reads again from the
offset its own last checkpoint names, and processes the output after it again.

enforced_by: test:tests/journal_model.rs::a_small_journal_streams_and_checkpoints_exactly,
test:tests/journal_model.rs::a_cursor_behind_the_trim_jumps_with_one_gap,
test:tests/host_lifecycle.rs::a_slow_client_loses_nothing,
test:tests/host_lifecycle.rs::an_initial_checkpoint_starts_the_stream, review

### R-WBBN6: Framing

Every message in both directions, and the child spec, is one frame:

| Part     | Encoding | Meaning                                                                      |
| -------- | -------- | ---------------------------------------------------------------------------- |
| `length` | u32      | Bytes after this field: 1 to `MAX_FRAME` (to `MAX_SPEC` for the child spec). |
| `kind`   | u8       | The message kind.                                                            |
| `body`   | bytes    | The message's fields, in order, with nothing left over.                      |

All integers are big-endian. Field encodings:

- `u8`, `u16`, `u32`, `u64`, `i32`: fixed width.
- `bytes`: a u32 length, then that many bytes.
- `list of bytes`: a u32 count, then that many `bytes`.
- `option of X`: a u8 that is 0 (absent) or 1 (present, followed by X). Any other value is malformed.

The child spec's limit is `MAX_SPEC`; every other frame's is `MAX_FRAME`. A frame whose length is out of range, whose
kind is unknown for the negotiated version, whose body is too short or too long, or whose fields break a stated limit
(an `Output` stream value other than 0 or 1 included) is **malformed**, with one exception: a `Checkpoint` blob over
`MAX_CHECKPOINT` is rejected by the journal (reason 1), not malformed.

enforced_by: test:tests/protocol_codec.rs::version_one_bytes_match_the_golden_fixtures,
test:tests/protocol_codec.rs::malformed_frames_are_refused, test:tests/protocol_codec.rs::invalid_bodies_are_refused,
test:tests/protocol_codec.rs::any_framed_body_never_panics_the_decoders, review

### R-P9XSW: Connections and version negotiation

The host accepts every connection. A connection must send `Hello` first; the host closes one that sends anything else
first, sends a malformed frame, or stays silent too long, without a reply. The greeting is always accepted: the host
reads at least a whole `Hello` (10 bytes in every version) before it judges a connection, and gives it at least one
second to arrive. Beyond that, how long the host waits, how much it reads before the `Hello` and how many connections
may wait for theirs at once are tunable internals (INTERNALS.md, R-WK4CM), each bounded, so that silent and slow peers
hold bounded memory and descriptors: a connection that sent the read-ahead without a whole frame sent something else
first and is closed, and past the pending count the oldest waiting connection is closed. The host also closes, without
replying, a connection whose peer runs as a different user than the host (on platforms that report peer credentials).

`Hello` carries the highest protocol version the client speaks and a `take_over` flag. A `Hello` offering version 0 gets
`Error` 3 before the close, and a `Hello` offering version 1 gets no `Error` before `Welcome`, in every host version.
This version answers a `Hello` offering version 1 or later as follows, and every host version answers a `Hello` offering
version 1 this way; what a later version answers to a `Hello` offering it is that version's (below):

- `Busy`, then closes the connection, when another client is connected and `take_over` is 0. A busy host is alive and
  well; the newcomer should retry later or not at all. A client the host has stopped watching (see R-2EFTN) can keep a
  host busy after it is gone; a client recovering a program it owns, after its own restart, uses `take_over`.
- otherwise `Welcome` with the version both will use: the lower of the client's and the host's. If another client was
  connected (and `take_over` was 1), that client is closed first: a frame partly written to it stays cut short, and the
  rest of what was queued for it and whatever it sent that was not acted on yet are dropped. Input it sent that the host
  accepted stays, and is written (R-2EFTN). Nothing else tells it. (Kind 0x82 is reserved, as in the terminal host: no
  version may use it.) A client must therefore take an end of stream, or a reset, even one inside a frame, as possibly
  just that. A connection refused with `Busy` that sent more than its `Hello` may likewise see a reset rather than an
  end of stream.

A `Hello` offering version 1 with take-over, then `Shutdown`, sent back to back and both received whole before the
close, still end the host (R-QKWRB), so a stop client may send them and close without waiting for the replies. Take-over
is what makes that hold whatever else is connected: without it, a `Hello` that meets another client draws `Busy` and the
close, and the `Shutdown` after it is never acted on. The host observes a close as an end of stream, a hangup or a
failed write to the connection. A connection whose peer shut down only its writing side counts as closed, and the host
may send it nothing more, no reply and no `Goodbye`. Input the host accepted from a connection stays pending after the
connection closes, and is written (R-2EFTN). Other frames a closed connection sent that the host had not acted on yet,
it may act on, in order (up to one that draws an `Error`, see R-BEYC2), or drop. Of one connection's `Input`s, the host
accepts a prefix: once it drops one without accepting it, it accepts none after it. If the host accepts an `Input` from
a closed connection, it has acted on every frame that connection sent before it, so a client that sends a `Checkpoint`
and then an `Input` never has the `Input` accepted without the `Checkpoint` acted on. Acting on a `Checkpoint` includes
rejecting it (R-7ZG3F), so a client that sends one ahead of an `Input` without waiting for the answer relies on this
only for a checkpoint it knows will be accepted. How much of a closed connection's data this build still reads and acts
on is its own (INTERNALS.md, R-1V0H3).

The host observes only a close of a connection it watches. A client the host stopped reading (R-2EFTN) may never be
observed closing: then the frames it sent and the host holds, a `Shutdown` among them, may never be acted on, the input
it sent may still be written once the program reads again, and for as long as it stays the client, a newcomer without
`take_over` gets `Busy`: from this version whatever it offers, and from every host version when it offers version 1.

`Hello` is read before a version is agreed, so its encoding is the one given here in every version, forever, and the
host decodes it with the fixed lifecycle codec (R-6Z86Z); nothing the host does before it has read a whole `Hello`
depends on a version. The answer to a `Hello` that offers version N is one a client of version N understands (in version
1: `Welcome`, `Busy`, or the `Error` for version 0). To a `Hello` offering version 1, it is the answer given here, in
version 1's encodings, in every host version; what a later version answers to a `Hello` that offers it is that version's
to define, within the limits R-6Z86Z sets (the frame header, the fixed `Hello` and the `Error` layout keep their bytes,
and an answer a version-1 host could give keeps its version-1 meaning).

From `Welcome` on, the connection is **the client**, and both sides use only messages of the negotiated version. This is
version 1.

enforced_by: test:tests/host_lifecycle.rs::a_second_client_is_busy_unless_it_takes_over,
test:tests/host_process.rs::silent_and_broken_connections_do_not_block_a_client,
test:tests/protocol_codec.rs::unknown_versions_and_the_reserved_kind_are_refused,
test:tests/host_lifecycle.rs::a_shutdown_sent_just_before_closing_still_ends_the_host,
test:src/host.rs::a_closed_connections_input_follows_everything_it_sent_before, review

### R-R745N: Client messages

Version 1:

| Kind | Name         | Fields                                 | Host's response                                |
| ---- | ------------ | -------------------------------------- | ---------------------------------------------- |
| 0x10 | `Hello`      | `version` u32, `take_over` u8 (0 or 1) | `Welcome` or `Busy` (R-P9XSW)                  |
| 0x16 | `Shutdown`   | none                                   | `Goodbye`, then the host ends                  |
| 0x40 | `Info`       | none                                   | `InfoReply`                                    |
| 0x41 | `Read`       | `offset` u64                           | records from that offset on, then live records |
| 0x42 | `Checkpoint` | `offset` u64, `blob` bytes             | `CheckpointAccepted` or `CheckpointRejected`   |
| 0x43 | `Input`      | `data` bytes (1 to `MAX_INPUT` bytes)  | `InputAck` once resolved (R-2EFTN)             |

Records reach the client only after a `Read`, and a connection has one stream: a second `Read` is not allowed (`Error`
2), and a client that wants to start over reconnects. `Hello` after `Welcome` is not allowed either (`Error` 2).

enforced_by: test:tests/protocol_codec.rs::version_one_bytes_match_the_golden_fixtures,
test:tests/host_lifecycle.rs::a_second_read_is_refused, review

### R-BEYC2: Host messages

Version 1:

| Kind | Name                 | Fields                                                             |
| ---- | -------------------- | ------------------------------------------------------------------ |
| 0x80 | `Welcome`            | `version` u32                                                      |
| 0x81 | `Busy`               | none                                                               |
| 0x82 | (reserved)           | never sent; no version may use this kind                           |
| 0x8c | `Error`              | `code` u16, `message` bytes (at most 1024 bytes of UTF-8 text)     |
| 0x8d | `Goodbye`            | none                                                               |
| 0xc0 | `InfoReply`          | see below                                                          |
| 0xc1 | `CheckpointRecord`   | `seq` u64, `offset` u64, `blob` bytes                              |
| 0xc2 | `Output`             | `offset` u64, `stream` u8 (0 = stdout, 1 = stderr), `data` bytes   |
| 0xc3 | `Gap`                | `from` u64, `to` u64                                               |
| 0xc4 | `Exited`             | `offset` u64, `status` (u8 0 = exit code, 1 = signal), `value` i32 |
| 0xc5 | `CheckpointAccepted` | `seq` u64, `offset` u64                                            |
| 0xc6 | `CheckpointRejected` | `offset` u64, `reason` u8                                          |
| 0xc7 | `InputAck`           | `end` u64, `outcome` u8 (0 = written, 1 = discarded)               |
| 0xc8 | `StreamClosed`       | `offset` u64, `stream` u8 (0 = stdout, 1 = stderr)                 |

`Output` data is never empty and never longer than `MAX_OUTPUT_CHUNK`. A `Gap`'s `to` is the offset where retained
output resumes. `seq` is the checkpoint's sequence number (R-7ZG3F). An `InputAck`'s `end` is the input position just
past its `Input` (R-2EFTN).

`InfoReply` fields, in order: `host_pid` u32, `child_pid` u32, `child` (u8 0 = running, 1 = exited: from the moment the
host reaps the child, which can be before the `Exited` record is in the stream, since that waits for the last output;
once reaped, the pid may belong to another process), `exit_status` and `exit_value` (u8 and i32, as in `Exited`; 0 and 0
while running), `checkpoint_seq` u64 (0 when none is stored), `checkpoint_offset` u64 (0 when none is stored),
`tail_start` u64 (offset where retained output starts: `end` when none is retained), `end` u64 (offset of the next
output byte), `input_accepted` u64 (input positions taken so far), `input_written` u64 (input bytes written to stdin so
far), `stdin` u8 (0 open, 1 closed for good: a write to it failed, or the host closed it), `tag` bytes. Whether the tail
starts with a gap is not a field of its own: it does exactly when `tail_start` is greater than `checkpoint_offset`
(R-G7KCV). `Info` may be sent at any time after `Welcome`, also while a stream is running; the reply is placed in the
stream in order. Its values are the host's state when it acted on the `Info`, so stream records that follow it can lie
below its `end`: they were journaled before it and not sent yet. `child_pid` and `child` are such an observation too: by
the time the reply arrives, the host may have reaped a child it reported running (R-6Z86Z says what that means for a
client that signals it).

`CheckpointRejected` reasons: 1 too large, 2 offset before the current checkpoint, 3 offset after the end of the output
stream (the numbered conditions in R-7ZG3F).

`Error` codes: 1 malformed frame after `Welcome`, 2 message not allowed in this state (`Hello` after `Welcome`, a second
`Read`), 3 unsupported version (the client offered 0). A read offset is never an error: any offset the tail cannot
continue from is answered by rebuilding (R-00SKY).

An `Error` after `Welcome` ends the connection the way `Goodbye` ends the host. Frames queued for the client and not
started yet are dropped (a `Welcome` not written yet stays, and comes first), so the `Error` follows at most the rest of
a frame already partly written, and nothing follows it: no reply, no stream record, no `InputAck`. Input the host
accepted from the client stays pending and is written (R-2EFTN), unacknowledged, and nothing the client sent after the
frame that drew the `Error` is acted on, whether or not the host observed its close. The host closes the connection once
the `Error` is written, and after a bounded flush time (a tunable internal) without it if the client does not read, so a
refused client cannot keep newcomers on `Busy`. The host itself keeps running.

enforced_by: test:tests/protocol_codec.rs::version_one_bytes_match_the_golden_fixtures,
test:tests/protocol_codec.rs::every_message_has_a_golden_fixture_and_every_fixture_a_message,
test:tests/protocol_codec.rs::rejection_reasons_error_codes_and_streams_have_their_permanent_numbers,
test:tests/protocol_codec.rs::long_error_messages_are_cut_at_a_character_boundary,
test:tests/host_lifecycle.rs::a_malformed_frame_closes_only_that_connection, review

### R-2EFTN: Input

An `Input` the host acts on is **accepted**: it takes the next stretch of input positions (R-02TNB) and is queued for
the child's stdin. Accepted input is a commitment of the host, not of the connection that sent it. Every accepted
`Input` is written to the stdin pipe whole and in the order accepted, whichever connection sent it and whether or not
that connection is still the client: a connection that closes, is taken over, or is refused with `Error` only stops
receiving the acknowledgements for what it sent. Accepted input is discarded only when stdin breaks (a write to it fails
with `EPIPE` or any other error than "try again", or it is already closed), when a `Shutdown` is accepted, or when the
host ends otherwise (SIGTERM). So an `Input` is written whole or not at all unless one of those cuts it off, and a
client that keeps each message it frames inside the input (a line of JSON, say) within one `Input` never has a message
torn by a connection change. Once stdin breaks, every later byte is discarded.

Accepting `Shutdown` is the **stdin cutoff**: every byte of pending input not yet handed to the stdin pipe is discarded
at once, without an `InputAck` (the client is sent `Goodbye` instead), and nothing reaches the child's stdin after it.
Bytes already handed to the pipe stay handed over, for the program to read or not. A connection's close, a take-over and
an `Error` are not cutoffs: input accepted before them is still written.

Each `Input` is **resolved** once: written whole, or discarded. The client that sent it gets one `InputAck` for it, in
the order the `Input`s were sent, as long as that connection is still the client and has not been sent `Goodbye` or
`Error`: `end`, the input position just past that `Input`, and `outcome`, 0 when every byte was written and 1 when not.
Bytes written before stdin broke stay written, and `input_written` in `InfoReply` says how far they reach: the written
bytes are exactly the input positions below it. An `Input` accepted while stdin is already closed is resolved as
discarded at once.

The host makes no promise about how its writes divide an `Input`: a pipe may take part of one and the rest follows in
later writes. How the program's reads divide the bytes is up to the program.

A client that reconnects must not resend input it never saw acknowledged without first asking `Info`: whatever the host
accepted will still be written, and `input_accepted` and `input_written` say how far the input stream got.

A program that stops reading its stdin must not wedge its host. `Checkpoint`, `Info`, `Read` and `Shutdown` take effect
when they arrive, never queued behind input the pipe has not taken, as long as the client stays within two bounds:

- The host holds a bounded amount of pending input, its **pending-input budget**, counting the unwritten bytes of every
  queued `Input`, whichever connection sent it, plus a fixed charge per `Input`. The budget and the charge are tunable
  internals (INTERNALS.md, R-WK4CM), and the budget is the host's, not a connection's or a version's: every connection,
  whatever version it negotiated, shares it with the input its predecessors left queued. One `Input` of the connection's
  version's `MAX_INPUT` bytes always fits once nothing is pending. An `Input` that does not fit with what is pending
  waits, and everything the client sent after it waits behind it, until the pipe has taken enough. A new client
  therefore sees backpressure from input its predecessor left queued. A client that keeps at most one `Input`
  unacknowledged, and sends its first only once `Info` shows nothing pending (`input_written` equal to `input_accepted`,
  or `stdin` 1), never has a message held back by this bound. It is a backstop against a misbehaving client.
- While more than a bounded amount of replies and stream records waits unsent (a tunable internal), the host acts on
  none of the client's messages, so a client must keep reading its socket.

Frames that wait are still read from the socket, at least until one maximum frame's worth (`MAX_FRAME` + 4 bytes) is
buffered, so a whole frame always fits. Past a bound of its own (INTERNALS.md, R-1V0H3), the host may stop reading the
client until they can be acted on. A client that gets there through the input bound alone (by sending far more input
than its acknowledgements allow) may then not be watched at all, and the host may never observe it close (R-P9XSW says
what follows from that). The host goes on reading the pipes and writing the stream throughout.

enforced_by: test:tests/host_lifecycle.rs::input_is_written_acknowledged_and_answered,
test:tests/host_lifecycle.rs::accepted_input_outlives_its_connection,
test:tests/host_lifecycle.rs::input_to_a_closed_stdin_is_discarded_and_the_output_goes_on,
test:tests/host_lifecycle.rs::stuck_input_does_not_block_control_messages,
test:tests/host_process.rs::input_after_the_child_exited_is_acknowledged_as_discarded,
test:src/host.rs::a_held_input_released_by_a_broken_stdin_is_resolved_at_once,
test:src/host.rs::shutdown_cuts_off_input_not_yet_written, review

### R-44FSA: Resource bounds

| Constant           | Value           | What happens at the limit                           |
| ------------------ | --------------- | --------------------------------------------------- |
| `MAX_FRAME`        | 16 MiB + 64 KiB | A longer frame is malformed.                        |
| `MAX_SPEC`         | 32 MiB + 64 KiB | A child spec frame with a longer length is refused. |
| `MAX_CHECKPOINT`   | 16 MiB          | A larger checkpoint is rejected (reason 1).         |
| `MAX_TAG`          | 4 KiB           | A longer tag is refused at start.                   |
| `MIN_JOURNAL_CAP`  | 64 KiB          | A smaller cap is refused at start.                  |
| `MAX_JOURNAL_CAP`  | 1 GiB           | A larger cap is refused at start.                   |
| `MAX_INPUT`        | 1 MiB           | A longer `Input` is malformed.                      |
| `MAX_OUTPUT_CHUNK` | 64 KiB          | Output is sent in chunks of at most this size.      |

These are version 1's decoder ceilings and child spec bounds (R-D5JYH). How the host spends memory and time within them
is tunable, not contract (INTERNALS.md, R-WK4CM): the pending-input budget and its per-`Input` charge, the run charge
(at most 64, R-G7KCV), how retained output is stored, the outgoing high-water mark, the read-ahead, count and timeout
for connections waiting for their `Hello`, how many connections one turn of the loop accepts, the exit drain's bounds
and the flush time for `Goodbye` and `Error`. The contract promises the guarantees they serve: bounded backpressure that
always has room for one `Input` of `MAX_INPUT` once nothing is pending (R-2EFTN), the journal's retained output
(R-G7KCV), and a greeting that is always accepted while silent peers hold bounded resources (R-P9XSW).

The host's memory is bounded whatever the program and its peers do: by the journal cap (within a small multiple of it,
however the program writes), the checkpoint, and the bounds of its tunable internals, beside the sockets' and pipes' own
buffers. INTERNALS.md (R-1V0H3) lists what this build holds against each.

File descriptors are bounded by the fixed set in R-Q3EPQ plus one client and the pending connections; when the host runs
out of descriptors, it stops accepting connections for a moment rather than retrying at once. No peer can keep the host
from the rest of its work: each turn of its loop accepts a bounded number of connections and reads a bounded amount from
each source.

enforced_by: test:tests/protocol_codec.rs::malformed_frames_are_refused,
test:tests/journal_model.rs::a_small_journal_streams_and_checkpoints_exactly,
test:tests/journal_model.rs::the_journal_agrees_with_a_model_that_keeps_everything, review

### R-6338B: Security

The host trusts every process of its own user, as any process of that user can already read its memory. Its socket's
directory is the boundary, and creating it with private permissions is the caller's job. The host additionally refuses
connections from other users where the platform reports peer credentials. Output is data: the host never interprets it,
so nothing a program prints can change what the host does.

Nothing secret is on the host's command line, and its own environment is not the child's. The host's own environment is
its starter's, readable by processes of the same user for as long as the host lives; keeping secrets out of it is the
starter's job.

enforced_by: test:tests/host_process.rs::the_childs_environment_is_exact_and_stays_off_the_host, review

### R-D5JYH: Change policy

- The protocol only grows. A message, field or behavior of a shipped version is never changed or removed. New messages
  and fields come with a new version number, used only when both sides negotiate it; a host never sends a version-N
  message to a client that negotiated less than N. A new value of an enumerated field (an error code, a rejection
  reason, an exit status kind, a child state, a stream) is a new field: a version-1 decoder refuses a value it does not
  know, so the value is sent only on connections that negotiated the version that adds it (and a new `Error` code also
  in answer to a `Hello` that offers that version).
- Version 1's lifecycle frames are the terminal host's byte for byte (R-6Z86Z). The frame header, the fixed `Hello` and
  the `Error` layout are invariant across every version of the agent host; the other lifecycle encodings (`Welcome`,
  `Busy`, `Shutdown` and `Goodbye`) are fixed for version 1. The terminal host's bytes are its own change policy's to
  keep. Every other kind of every version lies in the agent host's reserved ranges. Three things about the lifecycle
  kinds are frozen (R-6Z86Z): what happens before a whole `Hello` is read, the stop exchange in version-1 encodings on a
  connection that negotiated version 1, and the `Error` layout. A later version may change what a host answers to a
  `Hello` offering it (which version, its `Busy` policy, new `Error` codes, sent only in answer to a `Hello` that
  offers, or on a connection that negotiated, the version that adds them) and what its own negotiated connections
  exchange, never the frame header, the fixed `Hello` or the `Error` layout; an answer a version-1 host could give keeps
  its version-1 meaning.
- Every frozen bound is one of three kinds, and changes only as its kind allows:
  - **Decoder ceilings belong to a version.** Every bound on what one frame may hold or one connection may send
    (`MAX_FRAME`, `MAX_INPUT`, `MAX_OUTPUT_CHUNK` and the ranges in the message tables) is the bound of the version that
    states it: a later version may raise one only for connections that negotiated that version, and each side applies
    the bounds of the version negotiated.
  - **Host-wide bounds are the host's, one for every connection.** What a host keeps and later sends to whichever client
    reads it (`MAX_CHECKPOINT`, `MAX_TAG`) and the guarantees of the pending-input budget (R-2EFTN) apply to every
    connection whatever version it negotiated. A later version can change one only by also saying what an older
    connection gets instead: never a frame its own version's decoder refuses (a checkpoint or tag past its version's
    bound), and always room for one `Input` of its own version's `MAX_INPUT` once nothing is pending.
  - **Child spec bounds belong to the spec version.** `MAX_SPEC`, `MIN_JOURNAL_CAP` and `MAX_JOURNAL_CAP`, and `MAX_TAG`
    and `MAX_CHECKPOINT` as limits on the spec's fields, change only with a new `spec_version`; the command line and
    child spec bullet below says why the old one must stay accepted.
- Nothing that happens before the host has read a whole `Hello` depends on a version, since none is offered yet: the
  greeting is always accepted (a whole `Hello` read, at least one second to send it) and silent peers hold bounded
  resources (R-P9XSW), and a change to the read-ahead, the pending count or the timeout must still accept every shipped
  client's `Hello`. A `Hello` offering version N gets only answers a client of version N understands, and a `Hello`
  offering version 1 with take-over, followed by `Shutdown`, is answered as R-6Z86Z states.
- The tunable internals and this build's accounting (INTERNALS.md, R-WK4CM and R-1V0H3) are not contract: a later build
  may change any of them, as long as the guarantees this document states still hold. Those are that backpressure is
  bounded and one `Input` of `MAX_INPUT` bytes fits once nothing is pending (R-2EFTN), that the journal keeps at least
  the floor R-G7KCV states and never more than the cap's worth of output, that exit and stream-closed records are never
  trimmed, that the greeting is always accepted while silent peers hold bounded resources, that a `Hello` offering
  version 1 with take-over, then `Shutdown`, sent back to back and both received whole before the close, still end the
  host, and that an `Input` accepted from a closed connection follows everything that connection sent before it
  (R-P9XSW).
- Every client must keep working with every host version ever shipped, because hosts outlive the programs that start
  them. Golden fixtures (the exact bytes of every message of every version) stay in the test suite for good once a
  release ships them, added to and never regenerated.
- The journal's behavior and the child's process setup are part of the contract too: a newer client relies on an older
  running host behaving as this document says.
- Every change to this crate needs a written justification in its pull request saying which client need it serves and
  why it cannot be met without changing the host. Fixing a bug that breaks this contract is such a need; adding a
  convenience is not.
- The host's command line and child spec stay stable across builds. A host started while Update replaces the program at
  the supervisor's path must accept the command line and child spec from the still-running supervisor for any supported
  Update. The tag and initial checkpoint also reach the wire unchanged (in `InfoReply` and as a checkpoint record), so
  `MAX_TAG` and `MAX_CHECKPOINT` are wire bounds too.

Why: a running host outlives every release.

enforced_by: test:tests/protocol_codec.rs::version_one_bytes_match_the_golden_fixtures,
test:tests/protocol_codec.rs::every_message_has_a_golden_fixture_and_every_fixture_a_message, review
