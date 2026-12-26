//! Process-level tests of a running host (CONTRACT.md, "Lifecycle",
//! "Protocol", "Input"): the crate's own binary with a real child on real
//! pipes, driven through its socket.
//!
//! These are the tests the "almost never changes" promise rests on: each
//! pins one behavior a client of any later release relies on. They follow
//! the terminal host's `tests/host_lifecycle.rs` case for case where the
//! behavior is shared, and add the pipe-specific ones (two tagged pipes on
//! one offset, input to a closed stdin, the pipes closing at the end).

mod common;

use agent_host::protocol::{
    CheckpointRejection, ChildExit, ClientMessage, ErrorCode, HostMessage, InputOutcome,
    StdinState, Stream, encode_client, encode_spawn,
};
use common::*;
use std::time::Duration;

/// Output written before the first Hello is kept and read from the start,
/// each pipe's bytes tagged with it; the child's exit arrives after its
/// output, with its status.
///
/// Why: a client may connect long after the child started, or after it
/// exited, and must still get every byte from the right pipe. Spec: a child
/// prints to stdout and stderr and exits 3 before the first Hello. A read
/// from 0 yields exactly its stdout bytes tagged stdout and its stderr bytes
/// tagged stderr, on one contiguous offset, and then an exit record with
/// code 3. Info reports the same exit and the spec's tag.
#[test]
fn output_before_a_client_connects_is_kept_and_the_exit_follows_it() {
    let fixture = tempfile::tempdir().expect("fixture directory");
    let child_pid = fixture.path().join("child.pid");
    let host = start(&spec(&[
        "/bin/sh",
        "-c",
        "printf 'early output'; printf 'on stderr' >&2; printf ' and last fragment'; printf '%s\\n' \"$$\" > \"$1\"; exit 3",
        "sh",
        child_pid.to_str().expect("fixture path is UTF-8"),
    ]));
    // The marker follows every write. The startup helper connects only to
    // learn the host's pid for cleanup. The first Hello must come later.
    eventually("the child exits", || {
        std::fs::read_to_string(&child_pid)
            .ok()
            .and_then(|pid| pid.trim().parse::<u32>().ok())
            .is_some_and(|pid| !running(pid))
    });
    let mut client = host.connect(true);
    let got = client.output_to_exit();
    assert_eq!(got.stdout, "early output and last fragment");
    assert_eq!(got.stderr, "on stderr");
    assert_eq!(got.exit, ChildExit::Code(3));
    let info = client.info();
    assert_eq!(info.child_exit, Some(ChildExit::Code(3)));
    assert_eq!(info.tag, b"test tag");
    assert_eq!(info.end, 39, "one offset counts both pipes");
}

/// Input reaches the program's stdin, is acknowledged once written, and the
/// program's answer comes back in the stream.
///
/// Why: talking to the program is the whole point of the host; the
/// acknowledgement is what lets a client know not to resend. Spec: an
/// `Input` to a `cat` is acknowledged as written at its end position,
/// `cat`'s copy arrives as stdout, a second `Input` is acknowledged at the
/// position after it, and Info then counts both as accepted and written
/// with stdin open.
#[test]
fn input_is_written_acknowledged_and_answered() {
    let host = start(&spec(&["/bin/cat"]));
    let mut client = host.connect(false);
    client.read_all();
    client.send(&ClientMessage::Input(b"hello cat\n".to_vec()));
    let ack = client.until(|m| matches!(m, HostMessage::InputAck { .. }));
    assert_eq!(
        ack,
        HostMessage::InputAck {
            end: 10,
            outcome: InputOutcome::Written
        }
    );
    client.output_until(Stream::Stdout, "hello cat");
    client.send(&ClientMessage::Input(b"x".to_vec()));
    let ack = client.until(|m| matches!(m, HostMessage::InputAck { .. }));
    assert_eq!(
        ack,
        HostMessage::InputAck {
            end: 11,
            outcome: InputOutcome::Written
        },
        "positions count on"
    );
    let info = client.info();
    assert_eq!(
        (info.input_accepted, info.input_written, info.stdin),
        (11, 11, StdinState::Open)
    );
}

/// Input accepted from a connection that is then taken over, or that
/// closes, is still written, whole and in order, ahead of the newcomer's.
///
/// Why: accepted input is the host's commitment, not the connection's
/// (CONTRACT.md, "Input"). A supervisor that restarts mid-message must not
/// find half of a JSON line delivered and the rest dropped, which would
/// corrupt the agent's input stream for good. Spec: with a program that
/// reads nothing until released and then copies its stdin, a first client
/// sends more than the stdin pipe holds and then "first ", and closes; a
/// second sends "second " and is taken over by a third, which sends
/// "third". So "first " and "second " are still pending, not yet in the
/// pipe, when their connections end: Info, asked just before each end,
/// shows every byte so far accepted and no more written than the filler
/// (the premise each end relies on). Once the program is released, its
/// output is exactly the filler and "first second third"; the third client
/// receives an acknowledgement only for its own `Input`, at the end of all
/// of it; and Info counts every byte as accepted and written.
///
/// The filler is printable text in which each byte depends on its position,
/// repeating every 89 bytes (a prime, so that being off by a pipe page or a
/// power of two never lands on equal bytes). A part delivered twice, left
/// out or swapped then shows even when the length is right. It has no space,
/// so it cannot hold the words the test waits for.
#[test]
fn accepted_input_outlives_its_connection() {
    let files = tempfile::tempdir().expect("fixture: a directory for the FIFO");
    let go = files.path().join("go");
    make_fifo(&go);
    let script = format!("read x < '{}'; exec /bin/cat", go.display());
    let host = start(&spec(&["/bin/sh", "-c", &script]));
    let filler: Vec<u8> = (0..256 * 1024usize)
        .map(|index| b'!' + (index % 89) as u8)
        .collect();
    let total = (filler.len() + 18) as u64;
    let mut first = host.connect(false);
    first.send(&ClientMessage::Input(filler.clone()));
    first.send(&ClientMessage::Input(b"first ".to_vec()));
    // An Info answered after the Input means the Input was acted on. Each
    // end below is only a test of accepted input outliving its connection
    // while that connection's own input is still wholly unwritten: a pipe
    // that took it would pass whatever the host does with pending input.
    // Written bytes are a prefix of accepted ones, so nothing past the
    // filler written means none of "first " (or "second ") is.
    let info = first.info();
    assert_eq!(info.input_accepted, (filler.len() + 6) as u64);
    assert!(
        info.input_written <= filler.len() as u64,
        "premise: \"first \" is not in the pipe when the first connection closes ({} written)",
        info.input_written
    );
    drop(first);
    let mut second = host.connect(false);
    second.send(&ClientMessage::Input(b"second ".to_vec()));
    let info = second.info();
    assert_eq!(info.input_accepted, (filler.len() + 13) as u64);
    assert!(
        info.input_written <= filler.len() as u64,
        "premise: \"second \" is not in the pipe when the second connection is taken over ({} written)",
        info.input_written
    );
    let mut third = host.connect(true);
    assert_eq!(
        second.try_recv(WAIT),
        None,
        "the second client is taken over"
    );
    third.read_all();
    third.send(&ClientMessage::Input(b"third".to_vec()));
    release(&go);
    let (text, others) = third.output_until(Stream::Stdout, "first second third");
    let mut expected = String::from_utf8(filler).unwrap();
    expected.push_str("first second third");
    assert!(text == expected, "the input arrived whole and in order");
    let mut acks: Vec<_> = others
        .into_iter()
        .filter(|m| matches!(m, HostMessage::InputAck { .. }))
        .collect();
    if acks.is_empty() {
        acks.push(third.until(|m| matches!(m, HostMessage::InputAck { .. })));
    }
    assert_eq!(
        acks,
        vec![HostMessage::InputAck {
            end: total,
            outcome: InputOutcome::Written
        }]
    );
    let info = third.info();
    assert_eq!((info.input_accepted, info.input_written), (total, total));
}

/// Input to a stdin nobody reads any more is discarded, and the output goes
/// on.
///
/// Why: a write to a pipe without a reader fails with `EPIPE`, and no later
/// write can succeed; the host must resolve that input rather than hold it,
/// and must stay up (SIGPIPE is ignored) with the other pipes unaffected
/// (CONTRACT.md, "Input"). Spec: with a child that closes its stdin, says
/// so on stdout and keeps running, two `Input`s are acknowledged as
/// discarded at their end positions; Info then reports stdin closed, five
/// bytes accepted and none written; a line the child then prints on stderr
/// still arrives, and Info still answers with the child running.
#[test]
fn input_to_a_closed_stdin_is_discarded_and_the_output_goes_on() {
    let files = tempfile::tempdir().expect("fixture: a directory for the FIFO");
    let go = files.path().join("go");
    make_fifo(&go);
    let script = format!(
        "exec 0<&-; echo closed; read x < '{}'; echo still-here >&2; exec /bin/sleep 1000",
        go.display()
    );
    let host = start(&spec(&["/bin/sh", "-c", &script]));
    let mut client = host.connect(false);
    client.read_all();
    client.output_until(Stream::Stdout, "closed");
    let child = client.info().child_pid;
    let _child = KillOnDrop(child);
    client.send(&ClientMessage::Input(b"abc".to_vec()));
    assert_eq!(
        client.until(|m| matches!(m, HostMessage::InputAck { .. })),
        HostMessage::InputAck {
            end: 3,
            outcome: InputOutcome::Discarded
        }
    );
    client.send(&ClientMessage::Input(b"de".to_vec()));
    assert_eq!(
        client.until(|m| matches!(m, HostMessage::InputAck { .. })),
        HostMessage::InputAck {
            end: 5,
            outcome: InputOutcome::Discarded
        }
    );
    let info = client.info();
    assert_eq!(
        (info.input_accepted, info.input_written, info.stdin),
        (5, 0, StdinState::Closed)
    );
    release(&go);
    client.output_until(Stream::Stderr, "still-here");
    assert!(client.info().child_exit.is_none());
}

/// A second client is told the host is busy unless it takes over, and
/// taking over displaces the first.
///
/// Why: exactly one client at a time; a restarted client must be able to
/// take over from a stale connection, and anything else must be refused
/// distinctly so it can tell busy from gone. Spec: a second Hello without
/// take_over gets Busy and is closed while the first keeps working; with
/// take_over the first's stream ends, with nothing more sent to it, and the
/// newcomer is the client.
#[test]
fn a_second_client_is_busy_unless_it_takes_over() {
    let host = start(&spec(&["/bin/cat"]));
    let mut first = host.connect(false);
    let mut second = Client::raw(&host.socket);
    second.send(&ClientMessage::Hello {
        version: 1,
        take_over: false,
    });
    assert_eq!(second.recv(), HostMessage::Busy);
    assert!(second.closed(), "a busy reply closes the connection");
    assert!(first.info().host_pid > 0, "the first client still works");
    let mut third = host.connect(true);
    assert_eq!(first.try_recv(WAIT), None, "the first client's stream ends");
    assert!(third.info().child_exit.is_none());
}

/// Shutdown says goodbye, ends the host, removes its socket and closes the
/// child's pipes.
///
/// Why: Shutdown is how a client deletes a program; nothing may be left
/// behind, and the child must learn its host is gone. Spec: after Shutdown
/// the client gets Goodbye and the connection closes; the host process and
/// its socket are gone; a `cat` child, which exits at end of file on its
/// stdin, is gone too.
#[test]
fn shutdown_ends_the_host_and_closes_the_pipes() {
    let host = start(&spec(&["/bin/cat"]));
    let mut client = host.connect(false);
    let info = client.info();
    client.send(&ClientMessage::Shutdown);
    assert_eq!(
        client.until(|m| matches!(m, HostMessage::Goodbye)),
        HostMessage::Goodbye
    );
    assert!(client.closed());
    eventually("the host exits", || !running(info.host_pid));
    assert!(!host.socket.exists(), "the socket is removed");
    eventually("the child sees end of file", || !running(info.child_pid));
}

/// SIGTERM ends the host at once, like Shutdown.
///
/// Why: a service manager stopping everything sends SIGTERM; the host must
/// end and clean up rather than linger. Spec: after SIGTERM to the host its
/// process and socket are gone and a `cat` child sees end of file and ends.
#[test]
fn sigterm_ends_the_host() {
    let host = start(&spec(&["/bin/cat"]));
    let info = host.connect(false).info();
    // A pid of 0 or 1 would signal this test's own process group or init:
    // never act on one, whatever a broken host reports.
    assert!(info.host_pid > 1, "implausible host pid {}", info.host_pid);
    // SAFETY: signalling the host this test started.
    unsafe { libc::kill(info.host_pid as libc::pid_t, libc::SIGTERM) };
    eventually("the host exits", || !running(info.host_pid));
    assert!(!host.socket.exists());
    eventually("the child sees end of file", || !running(info.child_pid));
}

/// The terminal host's own client stops an agent host.
///
/// Why: `farhelm internal stop-terminal-hosts`, the test-state sweep and
/// the supervisor stop agent hosts with the client they already have for
/// terminal hosts (CONTRACT.md, "Relation to the terminal host"); if that
/// stopped working, uninstall and test cleanup would leave agent hosts
/// running. Spec: a `Hello` with take-over and a `Shutdown` encoded by the
/// terminal host's codec, written in one go, get a `Welcome` and a
/// `Goodbye` that the terminal host's codec decodes, and the host ends.
#[test]
fn the_terminal_hosts_client_stops_an_agent_host() {
    use std::io::{Read as _, Write as _};
    use terminal_host::protocol as th;
    let host = start(&spec(&["/bin/cat"]));
    let mut stream = std::os::unix::net::UnixStream::connect(&host.socket).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_millis(100)))
        .unwrap();
    let mut bytes = th::encode_client(&th::ClientMessage::Hello {
        version: 1,
        take_over: true,
    });
    bytes.extend(th::encode_client(&th::ClientMessage::Shutdown));
    stream.write_all(&bytes).unwrap();
    let mut received = Vec::new();
    let deadline = std::time::Instant::now() + WAIT;
    loop {
        assert!(std::time::Instant::now() < deadline, "no end of stream");
        let mut chunk = [0u8; 1024];
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => received.extend_from_slice(&chunk[..n]),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(error) => panic!("{error}"),
        }
    }
    let mut messages = Vec::new();
    let mut rest = &received[..];
    while let Some(frame) = th::split_frame(rest, th::MAX_FRAME).unwrap() {
        messages.push(th::decode_host(frame, 1).unwrap());
        rest = &rest[frame.consumed..];
    }
    assert_eq!(
        messages,
        vec![
            th::HostMessage::Welcome { version: 1 },
            th::HostMessage::Goodbye
        ]
    );
    eventually("the host exits", || !running(host.pid));
}

/// The host keeps running after its child exits, until told to stop.
///
/// Why: a client may not be connected when the child exits and must still
/// learn how it ended later. Spec: half a second after the child exits, the
/// host still answers Info with the exit.
#[test]
fn the_host_outlives_its_child() {
    let host = start(&spec(&["/bin/sh", "-c", "exit 0"]));
    eventually("the child exits", || {
        host.connect(true).info().child_exit.is_some()
    });
    // sleep-ok: the property is that nothing ends the host after its child's exit within a while.
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(
        host.connect(true).info().child_exit,
        Some(ChildExit::Code(0))
    );
}

/// The child's exit is reported while a descendant still holds its output
/// pipes, and what the descendant prints after it still arrives, after the
/// exit record.
///
/// Why: child exit and end of output are different events (CONTRACT.md,
/// "Child exit and end of output"); a host that waited for end of output
/// would report the exit only when the last descendant let go, which can be
/// never. The helper records its pid in a file before anything can fail,
/// and the guard on that file is armed before the host starts. Spec: a
/// child starts a helper (inheriting its stdout and stderr), waits until
/// the helper reports its pid, prints that pid and exits 4. The exit record
/// with code 4 arrives while the helper still runs; a line the helper
/// prints on stderr when told to after that arrives after the exit record.
#[test]
fn the_exit_is_reported_while_a_descendant_holds_the_pipes() {
    let files = tempfile::tempdir().expect("fixture: a directory for the helper");
    let ready = files.path().join("ready");
    let go = files.path().join("go");
    let pid_file = files.path().join("helper.pid");
    let _helper = KillByPidFile(pid_file.clone());
    make_fifo(&ready);
    make_fifo(&go);
    let helper = files.path().join("helper.sh");
    std::fs::write(
        &helper,
        format!(
            "echo $$ > '{}'\necho $$ > '{}'\nread x < '{}'\necho helper-after-exit >&2\nexec /bin/sleep 1000\n",
            pid_file.display(),
            ready.display(),
            go.display()
        ),
    )
    .unwrap();
    let parent = format!(
        "/bin/sh '{}' & read pid < '{}'; echo helper=$pid; exit 4",
        helper.display(),
        ready.display()
    );
    let host = start(&spec(&["/bin/sh", "-c", &parent]));
    let mut client = host.connect(false);
    let got = client.output_to_exit();
    let pid: u32 = got
        .stdout
        .split("helper=")
        .nth(1)
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|pid| pid.parse().ok())
        .unwrap_or_else(|| panic!("no helper pid in {:?}", got.stdout));
    assert_eq!(got.exit, ChildExit::Code(4));
    assert!(running(pid), "the helper still runs at the exit record");
    release(&go);
    let (_, before) = client.output_until(Stream::Stderr, "helper-after-exit");
    assert!(
        !before
            .iter()
            .any(|m| matches!(m, HostMessage::Exited { .. })),
        "the exit is sent once"
    );
}

/// Each output pipe a live child closes is journaled as ended on its own,
/// once, while the other pipe goes on streaming and the child keeps
/// running.
///
/// Why: a pipe's end and the child's exit are separate events (CONTRACT.md,
/// "Child exit and end of output"), and a client reads a stream-closed
/// record while the child runs as "no more output can come on it": the
/// supervisor's direct-agent runtime relies on it to tell a closed stdout
/// from an exit. Only this test sees the record come from the host reading
/// end of file on a real pipe; the codec and journal tests make it by hand.
/// FIFOs hold the child at each step, so the child is known to be alive
/// whenever the test looks. Spec: a child prints a line on stdout, closes
/// stdout and waits. The host sends `StreamClosed` for stdout at the offset
/// just past that line, and `Info` then reports the child running. Released,
/// the child prints a line on stderr, which arrives as output after the
/// stdout record, then closes stderr and waits again: `StreamClosed` for
/// stderr follows at the offset just past both lines, with the child still
/// running. Released again, it exits 0, and the exit record comes with no
/// further stream-closed record: one per pipe, two in all.
#[test]
fn each_pipe_ends_on_its_own_while_the_child_runs() {
    let files = tempfile::tempdir().expect("fixture: a directory for the FIFOs");
    let stdout_closed = files.path().join("stdout-closed");
    let stderr_closed = files.path().join("stderr-closed");
    make_fifo(&stdout_closed);
    make_fifo(&stderr_closed);
    let script = format!(
        "echo on-stdout; exec 1>&-; read x < '{}'; echo on-stderr >&2; exec 2>&-; read x < '{}'",
        stdout_closed.display(),
        stderr_closed.display()
    );
    let host = start(&spec(&["/bin/sh", "-c", &script]));
    let mut client = host.connect(false);
    client.read_all();
    // Every stream-closed record the stream carries is collected wherever
    // the test meets it, so that a second record for a pipe cannot hide
    // among the messages a wait skips.
    let mut closed: Vec<(Stream, u64)> = Vec::new();
    fn note(closed: &mut Vec<(Stream, u64)>, message: &HostMessage) {
        if let HostMessage::StreamClosed { offset, stream } = message {
            closed.push((*stream, *offset));
        }
    }
    /// Whether the host had reaped the child when it acted on an `Info`,
    /// noting the records skipped on the way to the reply.
    fn reaped(client: &mut Client, closed: &mut Vec<(Stream, u64)>) -> bool {
        client.send(&ClientMessage::Info);
        match client.until(|message| {
            note(closed, message);
            matches!(message, HostMessage::InfoReply(_))
        }) {
            HostMessage::InfoReply(info) => info.child_exit.is_some(),
            _ => unreachable!("until returns a match"),
        }
    }
    let stdout_end = "on-stdout\n".len() as u64;
    let stderr_end = stdout_end + "on-stderr\n".len() as u64;

    let (_, others) = client.output_until(Stream::Stdout, "on-stdout\n");
    others.iter().for_each(|message| note(&mut closed, message));
    client.until(|message| {
        note(&mut closed, message);
        matches!(message, HostMessage::StreamClosed { .. })
    });
    assert!(
        !reaped(&mut client, &mut closed),
        "the child runs after closing stdout"
    );
    assert_eq!(closed, [(Stream::Stdout, stdout_end)], "stdout ended alone");

    release(&stdout_closed);
    let (stderr, others) = client.output_until(Stream::Stderr, "on-stderr\n");
    assert_eq!(stderr, "on-stderr\n");
    others.iter().for_each(|message| note(&mut closed, message));
    client.until(|message| {
        note(&mut closed, message);
        matches!(
            message,
            HostMessage::StreamClosed {
                stream: Stream::Stderr,
                ..
            }
        )
    });
    assert!(
        !reaped(&mut client, &mut closed),
        "the child runs after closing stderr"
    );
    assert_eq!(
        closed,
        [(Stream::Stdout, stdout_end), (Stream::Stderr, stderr_end)],
        "stderr ended after its output, and stdout's end was not repeated"
    );

    release(&stderr_closed);
    let exit = client.until(|message| {
        note(&mut closed, message);
        matches!(message, HostMessage::Exited { .. })
    });
    assert!(
        matches!(
            exit,
            HostMessage::Exited {
                exit: ChildExit::Code(0),
                ..
            }
        ),
        "the child exits 0 once released: {exit:?}"
    );
    assert_eq!(closed.len(), 2, "one record per pipe: {closed:?}");
}

/// Collect messages until `predicate` matches one, failing if the
/// acknowledgement of the last of `total` input bytes comes first or the
/// host discards input. Either could make a drained queue look stalled.
fn until_before_ack(
    client: &mut Client,
    total: u64,
    mut predicate: impl FnMut(&HostMessage) -> bool,
) -> HostMessage {
    client.until(|message| {
        if let HostMessage::InputAck { end, outcome } = message {
            assert!(*end < total, "all the input was written after all");
            assert_eq!(
                *outcome,
                InputOutcome::Written,
                "the stalled input was discarded"
            );
        }
        predicate(message)
    })
}

/// A program that does not read its stdin holds back neither `Info`,
/// `Checkpoint` nor `Shutdown` on the connection whose input it did not
/// take.
///
/// Why: the host must stay controllable however its program behaves
/// (CONTRACT.md, "Input"); a host that queued control messages behind
/// unwritten input would hang the client's next checkpoint or teardown.
/// Spec: with a program that never reads and 512 KiB of input sent (more
/// than a pipe takes, within the host's pending-input budget), an `Info` is
/// answered, a `Checkpoint` at its end is accepted, and `Shutdown` gets
/// `Goodbye` and ends the host; no acknowledgement of the full 512 KiB
/// arrives before any of them, so the input stayed unwritten throughout.
#[test]
fn stuck_input_does_not_block_control_messages() {
    let host = start(&spec(&[
        "/bin/sh",
        "-c",
        "echo ready; exec /bin/sleep 1000",
    ]));
    let mut client = host.connect(false);
    client.read_all();
    client.output_until(Stream::Stdout, "ready");
    let child = client.info().child_pid;
    let _child = KillOnDrop(child);
    const CHUNK: usize = 64 * 1024;
    let total = 8 * CHUNK as u64;
    for _ in 0..8 {
        client.send(&ClientMessage::Input(vec![b'x'; CHUNK]));
    }
    client.send(&ClientMessage::Info);
    let HostMessage::InfoReply(info) = until_before_ack(&mut client, total, |m| {
        matches!(m, HostMessage::InfoReply(_))
    }) else {
        unreachable!()
    };
    assert!(
        info.child_exit.is_none() && running(info.child_pid),
        "the program must stay alive while input is pending"
    );
    client.send(&ClientMessage::Checkpoint {
        offset: info.end,
        blob: b"state".to_vec(),
    });
    assert_eq!(
        until_before_ack(&mut client, total, |m| matches!(
            m,
            HostMessage::CheckpointAccepted { .. } | HostMessage::CheckpointRejected { .. }
        )),
        HostMessage::CheckpointAccepted {
            seq: 1,
            offset: info.end
        }
    );
    client.send(&ClientMessage::Shutdown);
    until_before_ack(&mut client, total, |m| matches!(m, HostMessage::Goodbye));
    eventually("the host exits", || !running(host.pid));
}

/// A malformed frame gets an error and the connection is closed, and the
/// host goes on serving; so does a terminal host's frame.
///
/// Why: a bad peer, or a client that took this host for a terminal host,
/// must not take the host or its program down, and must never have its
/// frame misread as another message. Spec: a frame of an unknown kind, a
/// frame of a kind in the agent host's reserved range that version 1 does
/// not use, and a terminal host `Resize` (kind 0x15, a well-formed body
/// there), after Welcome each yield Error (malformed) and end of stream; a
/// new client then connects normally.
#[test]
fn a_malformed_frame_closes_only_that_connection() {
    use std::io::Write as _;
    let host = start(&spec(&["/bin/cat"]));
    for frame in [
        vec![0, 0, 0, 1, 0x7e],
        vec![0, 0, 0, 1, 0x5f],
        vec![0, 0, 0, 5, 0x15, 0, 80, 0, 24],
    ] {
        let mut client = host.connect(true);
        client.stream.write_all(&frame).unwrap();
        let error = client.recv();
        assert!(
            matches!(
                error,
                HostMessage::Error {
                    code: ErrorCode::Malformed,
                    ..
                }
            ),
            "{error:?}"
        );
        assert!(client.closed());
    }
    assert!(host.connect(false).info().child_exit.is_none());
}

/// An accepted checkpoint is what a later client starts from, followed only
/// by the output after it; an earlier one is rejected.
///
/// Why: this is the recovery path: a restarted client rebuilds from the
/// checkpoint plus the tail. Spec: after output "one", a checkpoint at the
/// end, then output "two", a fresh read gets the checkpoint record and then
/// only "two"; a checkpoint at 0 after that is rejected as before the
/// current one.
#[test]
fn a_new_client_starts_from_the_accepted_checkpoint() {
    let host = start(&spec(&["/bin/cat"]));
    let mut client = host.connect(false);
    client.read_all();
    client.send(&ClientMessage::Input(b"one\n".to_vec()));
    client.output_until(Stream::Stdout, "one");
    let end = client.info().end;
    client.send(&ClientMessage::Checkpoint {
        offset: end,
        blob: b"state after one".to_vec(),
    });
    client.until(|m| matches!(m, HostMessage::CheckpointAccepted { .. }));
    client.send(&ClientMessage::Checkpoint {
        offset: 0,
        blob: vec![],
    });
    assert_eq!(
        client.until(|m| matches!(m, HostMessage::CheckpointRejected { .. })),
        HostMessage::CheckpointRejected {
            offset: 0,
            reason: CheckpointRejection::BeforeCurrent
        }
    );
    client.send(&ClientMessage::Input(b"two\n".to_vec()));
    client.output_until(Stream::Stdout, "two");
    let mut fresh = host.connect(true);
    fresh.read_all();
    assert_eq!(
        fresh.recv(),
        HostMessage::CheckpointRecord {
            seq: 1,
            offset: end,
            blob: b"state after one".to_vec()
        }
    );
    let (text, _) = fresh.output_until(Stream::Stdout, "two");
    assert!(
        !text.contains("one"),
        "only what followed the checkpoint: {text:?}"
    );
}

/// A host spawned with an initial checkpoint starts every rebuild from it.
///
/// Why: a client restarting a program hands the new host the state it had,
/// at offset 0 of the new journal (CONTRACT.md, "Command line and child
/// spec"). Spec: with an initial checkpoint "history", Info reports
/// checkpoint number 1 at 0, and a read from 0 begins with that checkpoint
/// record and then the program's output.
#[test]
fn an_initial_checkpoint_starts_the_stream() {
    let mut spawn = spec(&["/bin/sh", "-c", "echo hello; exec /bin/sleep 1000"]);
    spawn.initial_checkpoint = Some(b"history".to_vec());
    let host = start(&spawn);
    let mut client = host.connect(false);
    let child = client.info().child_pid;
    let _child = KillOnDrop(child);
    let info = client.info();
    assert_eq!((info.checkpoint_seq, info.checkpoint_offset), (1, 0));
    client.read_all();
    assert_eq!(
        client.recv(),
        HostMessage::CheckpointRecord {
            seq: 1,
            offset: 0,
            blob: b"history".to_vec()
        }
    );
    client.output_until(Stream::Stdout, "hello");
}

/// Output beyond the journal cap trims the oldest output and leaves a gap.
///
/// Why: memory is bounded however much a program prints; the client must
/// be told what it lost. Spec: with a 64 KiB cap, after a program prints
/// well over that, Info reports a retained start past its checkpoint offset
/// (what a gap is), and a fresh read begins with a Gap record from 0 and
/// ends with the last line.
#[test]
fn output_beyond_the_cap_leaves_a_gap() {
    let mut spawn = spec(&[
        "/bin/sh",
        "-c",
        "i=0; while [ $i -lt 4000 ]; do echo line-$i-padding-padding; i=$((i+1)); done; echo done-printing",
    ]);
    spawn.journal_cap = 64 * 1024;
    let host = start(&spawn);
    let mut client = host.connect(false);
    eventually("the program finishes", || {
        client.info().child_exit.is_some()
    });
    let info = client.info();
    assert!(info.tail_start > info.checkpoint_offset, "{info:?}");
    client.read_all();
    assert!(matches!(client.recv(), HostMessage::Gap { from: 0, .. }));
    client.output_until(Stream::Stdout, "done-printing");
}

/// The host refuses a child it cannot start, and leaves nothing behind.
///
/// Why: a caller waiting on the first stage must learn of the failure then,
/// not find a host whose child never ran. Spec: a nonexistent program makes
/// the first stage exit 1 with one line naming it, and no socket exists.
#[test]
fn a_child_that_cannot_start_refuses_the_start() {
    let (dir, started) = start_raw(
        &encode_spawn(&spec(&["/nonexistent/program"])),
        &["--socket", "{dir}/h"],
    );
    assert_eq!(started.status, 1, "{}", started.stderr);
    assert!(
        started.stderr.contains("/nonexistent/program"),
        "{}",
        started.stderr
    );
    assert!(!dir.path().join("h").exists());
}

/// The first stage reports the socket path limit in one line and exits 1
/// (CONTRACT.md, "Start and readiness"). A client showing just that line
/// needs the reason even when the socket path contains a newline.
#[test]
fn a_long_socket_path_does_not_hide_the_reason_for_refusal() {
    let socket = format!("{{dir}}/\n{}", "x".repeat(128));
    let (_dir, started) = start_raw(&encode_spawn(&spec(&["/bin/sh"])), &["--socket", &socket]);
    assert_eq!(started.status, 1, "{}", started.stderr);
    assert_eq!(started.stderr, "the agent socket path is too long\n");
}

/// Usage errors and an existing socket path are refused before anything
/// starts.
///
/// Why: the host never replaces a file it did not create. Spec: no
/// arguments exits 2, and so does a relative socket path; an existing socket
/// path exits 1, reports the collision without printing the path, and
/// leaves the file alone. A malformed child spec and a terminal host's
/// child spec exit 1.
#[test]
fn bad_starts_are_refused() {
    let (_, started) = start_raw(b"", &[]);
    assert_eq!(started.status, 2);
    let (_, started) = start_raw(b"", &["--socket", "relative/h"]);
    assert_eq!(started.status, 2);
    let (dir, _) = start_raw(b"", &[]);
    std::fs::write(dir.path().join("taken"), b"x").unwrap();
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_agent-host"));
    let output = command
        .args(["--socket"])
        .arg(dir.path().join("taken"))
        .stdin(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write as _;
            child
                .stdin
                .take()
                .unwrap()
                .write_all(&encode_spawn(&spec(&["/bin/sh"])))?;
            child.wait_with_output()
        })
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stderr, b"the agent socket already exists\n");
    assert_eq!(std::fs::read(dir.path().join("taken")).unwrap(), b"x");
    let (_, started) = start_raw(b"not a spec", &["--socket", "{dir}/h"]);
    assert_eq!(started.status, 1);
    let terminal_spec = terminal_host::protocol::encode_spawn(&terminal_host::protocol::Spawn {
        argv: vec![b"/bin/cat".to_vec()],
        cwd: b"/".to_vec(),
        env: vec![],
        size: terminal_host::protocol::Size { cols: 80, rows: 24 },
        journal_cap: 64 * 1024,
        tag: vec![],
        initial_snapshot: None,
    });
    let (dir, started) = start_raw(&terminal_spec, &["--socket", "{dir}/h"]);
    assert_eq!(started.status, 1, "a terminal host's spec is refused");
    assert!(!dir.path().join("h").exists());
}

/// A `Hello` offering version 1 with take-over, then `Shutdown`, sent just
/// before a close still end the host.
///
/// Why: a client tearing a program down may send Shutdown and close
/// without waiting; losing that Shutdown would leave the host running
/// forever (CONTRACT.md, "Connections and version negotiation"). Spec: a
/// `Hello` offering version 1 with take-over and a `Shutdown`, written in
/// one go and followed at once by a close, end the host.
#[test]
fn a_shutdown_sent_just_before_closing_still_ends_the_host() {
    use std::io::Write as _;
    let host = start(&spec(&["/bin/cat"]));
    let mut bytes = encode_client(&ClientMessage::Hello {
        version: 1,
        take_over: true,
    });
    bytes.extend(encode_client(&ClientMessage::Shutdown));
    std::os::unix::net::UnixStream::connect(&host.socket)
        .unwrap()
        .write_all(&bytes)
        .unwrap();
    eventually("the host exits", || !running(host.pid));
}

/// A client that reads only after the program is done still gets every
/// byte of both pipes, in order, and the program never waited for it.
///
/// Why: a slow client must cost the program nothing, and lose nothing that
/// the journal still holds (CONTRACT.md, "Reading"). Spec: with several
/// megabytes of output on stdout and a line on stderr every thousand lines,
/// journaled while nobody read and the program exited meanwhile, a read from
/// 0 yields contiguous output up to its last line, within one bounded wait,
/// and every stderr line among it.
#[test]
fn a_slow_client_loses_nothing() {
    let mut spawn = spec(&[
        "/bin/sh",
        "-c",
        "i=0; while [ $i -lt 120000 ]; do echo line-$i-padding-padding; if [ $((i % 1000)) -eq 0 ]; then echo err-$i >&2; fi; i=$((i+1)); done; echo last-line",
    ]);
    spawn.journal_cap = 64 * 1024 * 1024;
    let host = start(&spawn);
    let mut client = host.connect(false);
    eventually("the program finishes", || {
        client.info().child_exit.is_some()
    });
    let got = client.output_to_exit();
    assert!(got.stdout.ends_with("last-line\n"), "the last line came");
    assert_eq!(got.stderr.lines().count(), 120, "every stderr line came");
}

/// A second `Read` on a connection is refused, and the client re-reads by
/// reconnecting.
///
/// Why: version 1 has one stream per connection (CONTRACT.md, "Client
/// messages"); a client that wants to start over must not get a mix of two
/// streams it cannot tell apart. Spec: a second `Read` yields `Error` with
/// code 2 (`NotAllowed`) and end of stream; a new connection reads from 0 as
/// usual.
#[test]
fn a_second_read_is_refused() {
    let host = start(&spec(&[
        "/bin/sh",
        "-c",
        "echo hello; exec /bin/sleep 1000",
    ]));
    let mut client = host.connect(false);
    let _child = KillOnDrop(client.info().child_pid);
    client.read_all();
    client.output_until(Stream::Stdout, "hello");
    client.read_all();
    let error = client.until(|m| matches!(m, HostMessage::Error { .. }));
    assert!(
        matches!(
            error,
            HostMessage::Error {
                code: ErrorCode::NotAllowed,
                ..
            }
        ),
        "{error:?}"
    );
    assert!(client.closed());
    let mut again = host.connect(false);
    again.read_all();
    again.output_until(Stream::Stdout, "hello");
}

/// A host killed with SIGKILL closes its child's pipes, and leaves only its
/// socket file behind.
///
/// Why: anything can kill a host (the OOM killer, a user); its program must
/// learn it, and what is left must be plainly dead (CONTRACT.md, "Ending").
/// Spec: after SIGKILL to a host running `cat`, the host is gone, `cat`
/// (which exits at end of file on stdin) is gone too, and the socket file is
/// still there but refuses connections.
#[test]
fn a_host_killed_with_sigkill_closes_its_childs_pipes() {
    let host = start(&spec(&["/bin/cat"]));
    let info = host.connect(false).info();
    // SAFETY: killing the host this test started (its pid is above 1).
    unsafe { libc::kill(host.pid as libc::pid_t, libc::SIGKILL) };
    eventually("the host is gone", || !running(host.pid));
    eventually("the child sees end of file", || !running(info.child_pid));
    assert!(
        host.socket.exists(),
        "a killed host cannot remove its socket"
    );
    assert!(std::os::unix::net::UnixStream::connect(&host.socket).is_err());
}

/// `Shutdown` ends the host promptly even when its child ignores its closed
/// pipes.
///
/// Why: the host's end must not depend on its program (CONTRACT.md,
/// "Ending": it exits without waiting for anything), and cleaning up a
/// process tree is the client's business. Spec: with a child that never
/// reads or writes and ignores SIGHUP, `Shutdown` gets `Goodbye`, and the
/// host and its socket are gone within the usual wait while the child
/// still runs.
#[test]
fn shutdown_does_not_wait_for_the_child() {
    let host = start(&spec(&[
        "/bin/sh",
        "-c",
        "trap '' HUP; echo ready; exec /bin/sleep 1000",
    ]));
    let mut client = host.connect(false);
    client.read_all();
    client.output_until(Stream::Stdout, "ready");
    let child = client.info().child_pid;
    let _child = KillOnDrop(child);
    client.send(&ClientMessage::Shutdown);
    client.until(|m| matches!(m, HostMessage::Goodbye));
    eventually("the host exits", || !running(host.pid));
    assert!(!host.socket.exists());
    assert!(running(child), "premise: the child outlived its pipes");
}

/// The pid a process of a test's own recorded in `path`, once it has.
///
/// The process must write the file whole, by a rename, so that a read never
/// sees half a number.
fn recorded_pid(path: &std::path::Path) -> u32 {
    let mut recorded = None;
    eventually(&format!("a pid is recorded in {}", path.display()), || {
        recorded = std::fs::read_to_string(path)
            .ok()
            .and_then(|pid| pid.trim().parse::<u32>().ok());
        recorded.is_some()
    });
    let pid = recorded.expect("just read");
    assert!(pid > 1, "implausible pid {pid}");
    pid
}

/// The process group `pid` is in.
fn group_of(pid: u32) -> libc::pid_t {
    // SAFETY: getpgid only reads the process's group.
    unsafe { libc::getpgid(pid as libc::pid_t) }
}

/// `Shutdown` and SIGTERM hang up the child's process group: a program that
/// ignores end of file on stdin, but not SIGHUP, ends with its host, and so
/// does a helper it left running in its group.
///
/// Why: closing the pipes reaches only a program that reads its stdin or
/// writes its output; one waiting on something else (a timer, a network
/// call) would otherwise outlive its host with nobody serving it, where a
/// terminal host's child gets SIGHUP from its closing pty (R-QKWRB). A
/// signal to the child's pid alone would leave its helpers behind, which a
/// child without any cannot show. Spec: with a child that starts a
/// background job in its own process group (as a shell without job control
/// does), records both pids and then sleeps, neither of them reading or
/// writing a pipe of the host's, ending the host by `Shutdown`, and in a
/// second run by SIGTERM, ends both within the usual wait.
#[test]
fn ending_the_host_hangs_up_the_child() {
    for by_signal in [false, true] {
        let files = tempfile::tempdir().expect("fixture: a directory for the pid files");
        let child_file = files.path().join("child.pid");
        let job_file = files.path().join("job.pid");
        let _child = KillByPidFile(child_file.clone());
        let _job = KillByPidFile(job_file.clone());
        let script = format!(
            "/bin/sleep 1000 > /dev/null 2>&1 & \
             echo $! > '{job}.tmp'; mv '{job}.tmp' '{job}'; \
             echo $$ > '{child}.tmp'; mv '{child}.tmp' '{child}'; \
             exec /bin/sleep 1000",
            job = job_file.display(),
            child = child_file.display(),
        );
        let host = start(&spec(&["/bin/sh", "-c", &script]));
        let child = recorded_pid(&child_file);
        let job = recorded_pid(&job_file);
        assert!(
            running(child) && running(job),
            "premise: the child and its job run"
        );
        assert_eq!(
            group_of(job),
            child as libc::pid_t,
            "premise: the job is in the child's process group"
        );
        if by_signal {
            assert!(host.pid > 1, "implausible host pid {}", host.pid);
            // SAFETY: signalling the host this test started.
            unsafe { libc::kill(host.pid as libc::pid_t, libc::SIGTERM) };
        } else {
            let mut client = host.connect(false);
            client.send(&ClientMessage::Shutdown);
            client.until(|m| matches!(m, HostMessage::Goodbye));
        }
        eventually("the host exits", || !running(host.pid));
        eventually("the child is hung up", || !running(child));
        eventually("the child's job is hung up", || !running(job));
    }
}

/// Ending the host signals nothing once the child is reaped, even while a
/// helper of the child lives on in its process group.
///
/// Why: the group's number is certain to be the child's only until the
/// child is reaped; after that it can come to belong to processes the host
/// never started, and a hangup would end those (R-QKWRB). Whether a helper
/// that outlives the child should end is the client's business (R-W8GJX).
/// Spec: a child starts a helper in its own process group, which holds none
/// of the host's pipes, and exits. With the exit reported and the helper
/// still in the child's group (the premise, and what makes this safe to run
/// against a host that signals wrongly: a group with a member keeps its
/// number), `Shutdown` ends the host; the helper, released only then,
/// writes its marker file. The marker is what counts: a helper merely seen
/// running just after the host exited could still have a hangup on its way.
#[test]
fn ending_the_host_spares_the_group_of_a_reaped_child() {
    let files = tempfile::tempdir().expect("fixture: a directory for the helper's files");
    let go = files.path().join("go");
    make_fifo(&go);
    let helper_file = files.path().join("helper.pid");
    let marker = files.path().join("survived");
    let _helper = KillByPidFile(helper_file.clone());
    // A shell of its own rather than a subshell, whose `$$` would name the
    // child instead of the helper.
    let helper_script = format!(
        "echo $$ > '{pid}.tmp'; mv '{pid}.tmp' '{pid}'; read x < '{go}'; : > '{marker}'",
        pid = helper_file.display(),
        go = go.display(),
        marker = marker.display(),
    );
    let host = start(&spec(&[
        "/bin/sh",
        "-c",
        "/bin/sh -c \"$1\" > /dev/null 2>&1 & exit 0",
        "sh",
        &helper_script,
    ]));
    let mut client = host.connect(false);
    client.read_all();
    client.until(|m| matches!(m, HostMessage::Exited { .. }));
    let child = client.info().child_pid;
    let helper = recorded_pid(&helper_file);
    assert_eq!(
        group_of(helper),
        child as libc::pid_t,
        "premise: the helper lives on in the exited child's process group"
    );
    client.send(&ClientMessage::Shutdown);
    client.until(|m| matches!(m, HostMessage::Goodbye));
    eventually("the host exits", || !running(host.pid));
    // Only for a clearer failure: a hangup still on its way passes here, and
    // the marker below catches it.
    assert!(running(helper), "the helper was hung up with its host");
    release(&go);
    eventually("the helper goes on after its host ended", || {
        marker.exists()
    });
}

/// After its child exits, the host lives on and leaves no zombie.
///
/// Why: a host lives for weeks; a child it never reaped would stay a zombie
/// as long, holding its pid (CONTRACT.md, "Child exit and end of output").
/// The child's start time is taken while it runs, so that another process
/// given the same pid since cannot pass for the zombie. Spec: once the exit
/// record arrives, the host still runs and no process with the child's pid
/// and start time exists, not even as a zombie.
#[test]
fn the_exited_child_is_reaped() {
    let files = tempfile::tempdir().expect("fixture: a directory for the FIFO");
    let go = files.path().join("go");
    make_fifo(&go);
    let script = format!("read x < '{}'; exit 0", go.display());
    let host = start(&spec(&["/bin/sh", "-c", &script]));
    let mut client = host.connect(false);
    let child = client.info().child_pid;
    let started = start_time(child).expect("premise: the child runs");
    client.read_all();
    release(&go);
    client.until(|m| matches!(m, HostMessage::Exited { .. }));
    assert_ne!(
        start_time(child),
        Some(started),
        "the child {child} is left as a zombie"
    );
    assert!(running(host.pid));
}
