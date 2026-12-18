//! The wire format's tests: golden fixtures, round trips, malformed input,
//! and the frames shared with the terminal host (CONTRACT.md, "Protocol").
//!
//! The golden fixtures are the permanent record of version 1's bytes. A host
//! started by one release is talked to by every later release's client, so
//! once a release ships them these files must never change: a test that
//! fails here means the encoding changed, which the change policy forbids.
//! New versions add new fixture directories beside `v1`, never edit it.

use agent_host::protocol::{
    CheckpointRejection, ChildExit, ClientMessage, ErrorCode, HostMessage, Info, InputOutcome,
    MAX_CHECKPOINT, MAX_ERROR_MESSAGE, MAX_FRAME, MAX_INPUT, MAX_OUTPUT_CHUNK, MAX_SPEC, MAX_TAG,
    Malformed, RawFrame, Spawn, StdinState, Stream, decode_client, decode_host, decode_spawn,
    encode_client, encode_host, encode_spawn, kind, lifecycle, split_frame,
};
use proptest::prelude::*;
use std::path::PathBuf;

fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/v1")
}

/// One example of every version-1 message and of the child spec, each with
/// fields chosen to exercise every encoding (options both ways, signed
/// values, empty and nonempty bytes, both output streams).
fn fixtures() -> Vec<(&'static str, Vec<u8>)> {
    let offset = 0x0102_0304_0506_0708;
    vec![
        (
            "spawn",
            encode_spawn(&Spawn {
                argv: vec![b"/usr/bin/agent".to_vec(), b"acp".to_vec()],
                cwd: b"/home/user".to_vec(),
                env: vec![b"PATH=/usr/bin:/bin".to_vec(), b"EMPTY=".to_vec()],
                journal_cap: 16 * 1024 * 1024,
                tag: b"opaque tag".to_vec(),
                initial_checkpoint: None,
            }),
        ),
        (
            "spawn-with-checkpoint",
            encode_spawn(&Spawn {
                argv: vec![b"/opt/agent".to_vec()],
                cwd: b"/".to_vec(),
                env: vec![],
                journal_cap: 64 * 1024,
                tag: vec![],
                initial_checkpoint: Some(b"history".to_vec()),
            }),
        ),
        (
            "hello",
            encode_client(&ClientMessage::Hello {
                version: 1,
                take_over: true,
            }),
        ),
        ("info", encode_client(&ClientMessage::Info)),
        ("read", encode_client(&ClientMessage::Read(offset))),
        (
            "checkpoint",
            encode_client(&ClientMessage::Checkpoint {
                offset,
                blob: b"blob".to_vec(),
            }),
        ),
        (
            "input",
            encode_client(&ClientMessage::Input(b"{\"id\":1}\n".to_vec())),
        ),
        ("shutdown", encode_client(&ClientMessage::Shutdown)),
        ("welcome", encode_host(&HostMessage::Welcome { version: 1 })),
        ("busy", encode_host(&HostMessage::Busy)),
        (
            "info-reply-running",
            encode_host(&HostMessage::InfoReply(Info {
                host_pid: 100,
                child_pid: 101,
                child_exit: None,
                checkpoint_seq: 0,
                checkpoint_offset: 0,
                tail_start: 0,
                end: 42,
                input_accepted: 12,
                input_written: 10,
                stdin: StdinState::Open,
                tag: b"tag".to_vec(),
            })),
        ),
        (
            "info-reply-exited",
            encode_host(&HostMessage::InfoReply(Info {
                host_pid: 100,
                child_pid: 101,
                child_exit: Some(ChildExit::Signal(9)),
                checkpoint_seq: 3,
                checkpoint_offset: offset,
                tail_start: offset + 1,
                end: 0x0102_0304_0506_0800,
                input_accepted: offset,
                input_written: 2,
                stdin: StdinState::Closed,
                tag: vec![],
            })),
        ),
        (
            "checkpoint-record",
            encode_host(&HostMessage::CheckpointRecord {
                seq: 2,
                offset,
                blob: b"blob".to_vec(),
            }),
        ),
        (
            "output-stdout",
            encode_host(&HostMessage::Output {
                offset: 7,
                stream: Stream::Stdout,
                data: b"hello\n".to_vec(),
            }),
        ),
        (
            "output-stderr",
            encode_host(&HostMessage::Output {
                offset: 13,
                stream: Stream::Stderr,
                data: b"warning\n".to_vec(),
            }),
        ),
        ("gap", encode_host(&HostMessage::Gap { from: 1, to: 1000 })),
        (
            "exited-code",
            encode_host(&HostMessage::Exited {
                offset: 9,
                exit: ChildExit::Code(0),
            }),
        ),
        (
            "exited-signal",
            encode_host(&HostMessage::Exited {
                offset: 9,
                exit: ChildExit::Signal(9),
            }),
        ),
        (
            "stream-closed",
            encode_host(&HostMessage::StreamClosed {
                offset: 21,
                stream: Stream::Stderr,
            }),
        ),
        (
            "checkpoint-accepted",
            encode_host(&HostMessage::CheckpointAccepted { seq: 4, offset }),
        ),
        (
            "checkpoint-rejected",
            encode_host(&HostMessage::CheckpointRejected {
                offset,
                reason: CheckpointRejection::AfterEnd,
            }),
        ),
        (
            "input-ack-written",
            encode_host(&HostMessage::InputAck {
                end: 9,
                outcome: InputOutcome::Written,
            }),
        ),
        (
            "input-ack-discarded",
            encode_host(&HostMessage::InputAck {
                end: offset,
                outcome: InputOutcome::Discarded,
            }),
        ),
        (
            "error",
            encode_host(&HostMessage::Error {
                code: ErrorCode::NotAllowed,
                message: "Hello after Welcome".into(),
            }),
        ),
        ("goodbye", encode_host(&HostMessage::Goodbye)),
    ]
}

fn hex(bytes: &[u8]) -> String {
    let mut text = String::new();
    for chunk in bytes.chunks(16) {
        let line: Vec<String> = chunk.iter().map(|b| format!("{b:02x}")).collect();
        text.push_str(&line.join(" "));
        text.push('\n');
    }
    text
}

/// Version 1's bytes are exactly the checked-in fixtures, and every fixture
/// decodes back to the message it came from.
///
/// Why: hosts outlive the clients that started them, so a client of any
/// later release must speak exactly these bytes (CONTRACT.md, "Change
/// policy"). Spec: each message and the child spec encode to the bytes in
/// `tests/golden/v1/<name>.hex`, and those bytes decode to an equal value.
#[test]
fn version_one_bytes_match_the_golden_fixtures() {
    for (name, bytes) in fixtures() {
        let path = golden_dir().join(format!("{name}.hex"));
        let golden = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()));
        assert_eq!(hex(&bytes), golden, "{name} changed its encoding");
        let frame = split_frame(&bytes, usize::MAX)
            .unwrap()
            .expect("a whole frame");
        assert_eq!(frame.consumed, bytes.len(), "{name}");
        let reencoded = match frame.kind {
            kind::SPAWN => encode_spawn(&decode_spawn(&bytes).unwrap()),
            0x00..=0x7f => encode_client(&decode_client(frame, 1).unwrap()),
            _ => encode_host(&decode_host(frame, 1).unwrap()),
        };
        assert_eq!(reencoded, bytes, "{name} decodes to the same message");
    }
}

/// Writes the golden fixtures that do not exist yet. Run it by hand when
/// adding fixtures; never to make a failing comparison pass.
///
/// It only ever creates files: an existing fixture is the permanent record
/// of what a shipped host sends, so rewriting one from the current encoder
/// would hide exactly the drift the fixtures exist to catch.
#[test]
#[ignore = "writes tests/golden; run by hand only when adding fixtures"]
fn write_golden_fixtures() {
    use std::io::Write as _;
    std::fs::create_dir_all(golden_dir()).unwrap();
    for (name, bytes) in fixtures() {
        let path = golden_dir().join(format!("{name}.hex"));
        match std::fs::File::create_new(&path) {
            Ok(mut file) => file.write_all(hex(&bytes).as_bytes()).unwrap(),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => panic!("writing {}: {error}", path.display()),
        }
    }
}

/// Which client message `message` is, numbered from 0 to
/// [`CLIENT_VARIANTS`] - 1. The match has no catch-all arm, so a new
/// message does not compile until it is numbered here, and
/// [`every_message_has_a_golden_fixture_and_every_fixture_a_message`] then
/// fails until it has a fixture.
fn client_variant(message: &ClientMessage) -> usize {
    match message {
        ClientMessage::Hello { .. } => 0,
        ClientMessage::Info => 1,
        ClientMessage::Read(_) => 2,
        ClientMessage::Checkpoint { .. } => 3,
        ClientMessage::Input(_) => 4,
        ClientMessage::Shutdown => 5,
    }
}
const CLIENT_VARIANTS: usize = 6;

/// As [`client_variant`], for host messages.
fn host_variant(message: &HostMessage) -> usize {
    match message {
        HostMessage::Welcome { .. } => 0,
        HostMessage::Busy => 1,
        HostMessage::InfoReply(_) => 2,
        HostMessage::CheckpointRecord { .. } => 3,
        HostMessage::Output { .. } => 4,
        HostMessage::Gap { .. } => 5,
        HostMessage::Exited { .. } => 6,
        HostMessage::CheckpointAccepted { .. } => 7,
        HostMessage::CheckpointRejected { .. } => 8,
        HostMessage::InputAck { .. } => 9,
        HostMessage::Error { .. } => 10,
        HostMessage::Goodbye => 11,
        HostMessage::StreamClosed { .. } => 12,
    }
}
const HOST_VARIANTS: usize = 13;

/// Every message of version 1 has a golden fixture, and every fixture file
/// is one the golden test reads.
///
/// Why: the golden test checks only the fixtures it is given. A message
/// added without one, or a fixture dropped from the list while its file
/// stays (in a cleanup, say), would pass it, and the permanent record of
/// version 1's bytes (CONTRACT.md, "Change policy") would silently have a
/// hole. Spec: the files in `tests/golden/v1/` are exactly the fixtures'
/// names with `.hex`; the fixtures decode to every client message, every
/// host message and the child spec at least once.
#[test]
fn every_message_has_a_golden_fixture_and_every_fixture_a_message() {
    let mut files: Vec<String> = std::fs::read_dir(golden_dir())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    let mut names: Vec<String> = fixtures()
        .iter()
        .map(|(name, _)| format!("{name}.hex"))
        .collect();
    names.sort();
    assert_eq!(files, names, "fixture files and fixtures");
    let (mut clients, mut hosts, mut spawns) = (Vec::new(), Vec::new(), 0);
    for (_, bytes) in fixtures() {
        let frame = split_frame(&bytes, usize::MAX).unwrap().unwrap();
        match frame.kind {
            kind::SPAWN => spawns += 1,
            0x00..=0x7f => clients.push(client_variant(&decode_client(frame, 1).unwrap())),
            _ => hosts.push(host_variant(&decode_host(frame, 1).unwrap())),
        }
    }
    for (seen, count, what) in [
        (&mut clients, CLIENT_VARIANTS, "client"),
        (&mut hosts, HOST_VARIANTS, "host"),
    ] {
        seen.sort();
        seen.dedup();
        assert_eq!(
            *seen,
            (0..count).collect::<Vec<_>>(),
            "{what} messages with a fixture"
        );
    }
    assert!(spawns > 0, "the child spec has a fixture");
}

// ---- Shared with the terminal host ---------------------------------------------

/// The connection-level frames are the terminal host's, byte for byte.
///
/// Why: `farhelm internal stop-terminal-hosts`, the test-state sweep and
/// the supervisor's host client stop an agent host with the terminal host's
/// `Hello` and `Shutdown` and read its `Welcome`, `Busy`, `Error` and
/// `Goodbye` (CONTRACT.md, "Relation to the terminal host"). A drift in any
/// of them would leave agent hosts that nothing can stop. Spec: `Hello`
/// (both take-over values, versions 0, 1 and a large one), `Shutdown`,
/// `Welcome`, `Busy`, `Goodbye` and `Error` (every code, an empty and a long
/// multi-byte message) encode to exactly the terminal host's bytes, and the
/// terminal host's encodings of them decode here to the same messages.
#[test]
fn connection_frames_are_the_terminal_hosts_byte_for_byte() {
    use terminal_host::protocol as th;
    for version in [0, 1, u32::MAX] {
        for take_over in [false, true] {
            let ours = encode_client(&ClientMessage::Hello { version, take_over });
            let theirs = th::encode_client(&th::ClientMessage::Hello { version, take_over });
            assert_eq!(ours, theirs, "Hello {version} {take_over}");
            let frame = split_frame(&theirs, MAX_FRAME).unwrap().unwrap();
            assert_eq!(
                decode_client(frame, 1),
                Ok(ClientMessage::Hello { version, take_over })
            );
        }
    }
    assert_eq!(
        encode_client(&ClientMessage::Shutdown),
        th::encode_client(&th::ClientMessage::Shutdown)
    );
    for version in [1, u32::MAX] {
        assert_eq!(
            encode_host(&HostMessage::Welcome { version }),
            th::encode_host(&th::HostMessage::Welcome { version })
        );
    }
    assert_eq!(
        encode_host(&HostMessage::Busy),
        th::encode_host(&th::HostMessage::Busy)
    );
    assert_eq!(
        encode_host(&HostMessage::Goodbye),
        th::encode_host(&th::HostMessage::Goodbye)
    );
    for (ours, theirs) in [
        (ErrorCode::Malformed, th::ErrorCode::Malformed),
        (ErrorCode::NotAllowed, th::ErrorCode::NotAllowed),
        (
            ErrorCode::UnsupportedVersion,
            th::ErrorCode::UnsupportedVersion,
        ),
    ] {
        for message in [String::new(), "version 0".into(), "é".repeat(700)] {
            let bytes = encode_host(&HostMessage::Error {
                code: ours,
                message: message.clone(),
            });
            assert_eq!(
                bytes,
                th::encode_host(&th::HostMessage::Error {
                    code: theirs,
                    message
                }),
                "{ours:?}"
            );
        }
    }
    // The terminal host's frames decode here as the same messages, so a
    // client that hears one kind of host's reply to its Hello reads it right.
    for theirs in [
        th::HostMessage::Welcome { version: 1 },
        th::HostMessage::Busy,
        th::HostMessage::Goodbye,
    ] {
        let bytes = th::encode_host(&theirs);
        let frame = split_frame(&bytes, MAX_FRAME).unwrap().unwrap();
        assert_eq!(encode_host(&decode_host(frame, 1).unwrap()), bytes);
    }
}

/// The fixed lifecycle codec speaks exactly version 1's lifecycle frames,
/// and nothing else.
///
/// Why: the host decodes every `Hello` with this codec, before any version
/// is agreed, and routes `Shutdown` to it too; stop clients, which offer
/// version 1, are written once against these bytes (CONTRACT.md, "Relation
/// to the terminal host"). If it drifted from version 1's golden bytes, a
/// stop client written against either would fail on hosts speaking the
/// other; if it accepted a data message, a later version's data codec
/// could no longer be told apart from it. Spec:
/// its version is 1; for every golden fixture of a lifecycle kind, its
/// decoder gives the message the general version-1 decoder gives and its
/// encoder for that message gives back the fixture's bytes; for every other
/// fixture (data messages both ways), its decoders refuse the frame and its
/// kind predicates say no.
#[test]
fn the_lifecycle_codec_is_version_ones_lifecycle_frames_only() {
    assert_eq!(lifecycle::VERSION, 1);
    let mut seen = 0;
    for (name, bytes) in fixtures() {
        let frame = split_frame(&bytes, usize::MAX).unwrap().unwrap();
        if frame.kind == kind::SPAWN {
            continue;
        }
        if frame.kind < 0x80 {
            let decoded = lifecycle::decode_client(frame);
            if !lifecycle::is_client_kind(frame.kind) {
                assert!(decoded.is_err(), "{name} decoded as a lifecycle message");
                continue;
            }
            let decoded = decoded.unwrap_or_else(|error| panic!("{name}: {error}"));
            assert_eq!(decoded, decode_client(frame, 1).unwrap(), "{name}");
            let encoded = match decoded {
                ClientMessage::Hello { version, take_over } => lifecycle::hello(version, take_over),
                ClientMessage::Shutdown => lifecycle::shutdown(),
                other => panic!("{name} decoded as {other:?}"),
            };
            assert_eq!(encoded, bytes, "{name}");
        } else {
            let decoded = lifecycle::decode_host(frame);
            if !lifecycle::is_host_kind(frame.kind) {
                assert!(decoded.is_err(), "{name} decoded as a lifecycle message");
                continue;
            }
            let decoded = decoded.unwrap_or_else(|error| panic!("{name}: {error}"));
            assert_eq!(decoded, decode_host(frame, 1).unwrap(), "{name}");
            let encoded = match decoded {
                HostMessage::Welcome { version } => lifecycle::welcome(version),
                HostMessage::Busy => lifecycle::busy(),
                HostMessage::Error { code, message } => lifecycle::error(code, &message),
                HostMessage::Goodbye => lifecycle::goodbye(),
                other => panic!("{name} decoded as {other:?}"),
            };
            assert_eq!(encoded, bytes, "{name}");
        }
        seen += 1;
    }
    assert_eq!(seen, 6, "Hello, Shutdown, Welcome, Busy, Error and Goodbye");
}

/// One golden fixture: its file name and its bytes.
type Fixture = (String, Vec<u8>);

/// The terminal host's golden fixtures, every version: each directory
/// `vN` under its `tests/golden`, with N and its fixtures.
fn terminal_host_fixtures() -> Vec<(u32, Vec<Fixture>)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../terminal-host/tests/golden")
        .canonicalize()
        .expect("the terminal host's golden fixtures");
    let mut versions = Vec::new();
    for dir in std::fs::read_dir(root).unwrap() {
        let dir = dir.unwrap();
        let name = dir.file_name().to_string_lossy().into_owned();
        let version: u32 = name
            .strip_prefix('v')
            .and_then(|number| number.parse().ok())
            .unwrap_or_else(|| panic!("an unexpected fixture directory {name}"));
        let mut fixtures = Vec::new();
        for entry in std::fs::read_dir(dir.path()).unwrap() {
            let entry = entry.unwrap();
            let text = std::fs::read_to_string(entry.path()).unwrap();
            let bytes: Vec<u8> = text
                .split_whitespace()
                .map(|byte| u8::from_str_radix(byte, 16).unwrap())
                .collect();
            fixtures.push((entry.file_name().to_string_lossy().into_owned(), bytes));
        }
        versions.push((version, fixtures));
    }
    assert!(
        versions.iter().any(|(version, _)| *version == 1),
        "premise: the terminal host's version 1 fixtures are there"
    );
    versions
}

/// Every kind that is not shared with the terminal host lies in the agent
/// host's reserved ranges, which no terminal host fixture of any version
/// uses, and each host refuses the other's.
///
/// Why: a client of one kind of host that reaches the other must be told
/// its frame is malformed, never have a body read as some other message,
/// and that must keep holding as either host adds versions (CONTRACT.md,
/// "Relation to the terminal host"). Spec: every agent host fixture other
/// than the shared lifecycle frames and the child spec has a client kind in
/// 0x40 to 0x5f or a host kind in 0xc0 to 0xdf, and the terminal host's
/// version 1 decoders refuse it; every terminal host fixture, in every
/// `golden/vN` directory, decodes with the terminal host's own decoders at
/// version N, its kind (unless shared) lies outside both reserved ranges,
/// and the agent host's decoders refuse it; each host's child spec is
/// refused by the other's spec decoder.
#[test]
fn every_other_kind_is_distinct_from_the_terminal_hosts() {
    use terminal_host::protocol as th;
    let shared = [
        kind::HELLO,
        kind::SHUTDOWN,
        kind::WELCOME,
        kind::BUSY,
        kind::ERROR,
        kind::GOODBYE,
    ];
    let reserved =
        |kind: u8| kind::CLIENT_RANGE.contains(&kind) || kind::HOST_RANGE.contains(&kind);
    for (name, bytes) in fixtures() {
        let frame = split_frame(&bytes, usize::MAX).unwrap().unwrap();
        if frame.kind == kind::SPAWN {
            assert!(
                th::decode_spawn(&bytes).is_err(),
                "the terminal host reads {name}"
            );
            continue;
        }
        if shared.contains(&frame.kind) {
            continue;
        }
        let range = if frame.kind < 0x80 {
            kind::CLIENT_RANGE
        } else {
            kind::HOST_RANGE
        };
        assert!(
            range.contains(&frame.kind),
            "{name}'s kind is outside its range"
        );
        let theirs = th::split_frame(&bytes, usize::MAX).unwrap().unwrap();
        assert!(
            th::decode_client(theirs, 1).is_err() && th::decode_host(theirs, 1).is_err(),
            "the terminal host reads {name}"
        );
    }
    for (version, fixtures) in terminal_host_fixtures() {
        for (name, bytes) in fixtures {
            let frame = split_frame(&bytes, usize::MAX).unwrap().unwrap();
            if frame.kind == th::kind::SPAWN {
                assert!(th::decode_spawn(&bytes).is_ok(), "v{version} {name}");
                assert!(decode_spawn(&bytes).is_err(), "the agent host reads {name}");
                continue;
            }
            let theirs = th::split_frame(&bytes, usize::MAX).unwrap().unwrap();
            assert!(
                th::decode_client(theirs, version).is_ok()
                    || th::decode_host(theirs, version).is_ok(),
                "v{version} {name} does not decode as the terminal host's"
            );
            if shared.contains(&frame.kind) {
                continue;
            }
            assert!(
                !reserved(frame.kind),
                "the terminal host's v{version} {name} uses the agent host's kind {:#x}",
                frame.kind
            );
            assert!(
                decode_client(frame, 1).is_err() && decode_host(frame, 1).is_err(),
                "the agent host reads the terminal host's v{version} {name}"
            );
        }
    }
}

// ---- Round trips and refusals ----------------------------------------------------

fn exit() -> impl Strategy<Value = ChildExit> {
    prop_oneof![
        any::<i32>().prop_map(ChildExit::Code),
        any::<i32>().prop_map(ChildExit::Signal)
    ]
}

fn stream() -> impl Strategy<Value = Stream> {
    prop_oneof![Just(Stream::Stdout), Just(Stream::Stderr)]
}

fn bytes(max: usize) -> impl Strategy<Value = Vec<u8>> {
    proptest::collection::vec(any::<u8>(), 0..max)
}

fn client_message() -> impl Strategy<Value = ClientMessage> {
    prop_oneof![
        (any::<u32>(), any::<bool>())
            .prop_map(|(version, take_over)| ClientMessage::Hello { version, take_over }),
        Just(ClientMessage::Info),
        any::<u64>().prop_map(ClientMessage::Read),
        (any::<u64>(), bytes(512))
            .prop_map(|(offset, blob)| ClientMessage::Checkpoint { offset, blob }),
        proptest::collection::vec(any::<u8>(), 1..512).prop_map(ClientMessage::Input),
        Just(ClientMessage::Shutdown),
    ]
}

fn host_message() -> impl Strategy<Value = HostMessage> {
    let info = (
        (any::<u32>(), any::<u32>(), proptest::option::of(exit())),
        (any::<u64>(), any::<u64>(), any::<u64>(), any::<u64>()),
        (any::<u64>(), any::<u64>(), any::<bool>()),
        bytes(64),
    )
        .prop_map(
            |(
                (host_pid, child_pid, child_exit),
                (checkpoint_seq, checkpoint_offset, tail_start, end),
                (input_accepted, input_written, closed),
                tag,
            )| {
                HostMessage::InfoReply(Info {
                    host_pid,
                    child_pid,
                    child_exit,
                    checkpoint_seq,
                    checkpoint_offset,
                    tail_start,
                    end,
                    input_accepted,
                    input_written,
                    stdin: if closed {
                        StdinState::Closed
                    } else {
                        StdinState::Open
                    },
                    tag,
                })
            },
        );
    prop_oneof![
        any::<u32>().prop_map(|version| HostMessage::Welcome { version }),
        Just(HostMessage::Busy),
        info,
        (any::<u64>(), any::<u64>(), bytes(512))
            .prop_map(|(seq, offset, blob)| HostMessage::CheckpointRecord { seq, offset, blob }),
        (
            any::<u64>(),
            stream(),
            proptest::collection::vec(any::<u8>(), 1..512)
        )
            .prop_map(|(offset, stream, data)| HostMessage::Output {
                offset,
                stream,
                data
            }),
        (any::<u64>(), any::<u64>()).prop_map(|(from, to)| HostMessage::Gap { from, to }),
        (any::<u64>(), exit()).prop_map(|(offset, exit)| HostMessage::Exited { offset, exit }),
        (any::<u64>(), stream())
            .prop_map(|(offset, stream)| HostMessage::StreamClosed { offset, stream }),
        (any::<u64>(), any::<u64>())
            .prop_map(|(seq, offset)| HostMessage::CheckpointAccepted { seq, offset }),
        (any::<u64>(), 1u8..=3).prop_map(|(offset, reason)| HostMessage::CheckpointRejected {
            offset,
            reason: match reason {
                1 => CheckpointRejection::TooLarge,
                2 => CheckpointRejection::BeforeCurrent,
                _ => CheckpointRejection::AfterEnd,
            },
        }),
        (any::<u64>(), any::<bool>()).prop_map(|(end, written)| HostMessage::InputAck {
            end,
            outcome: if written {
                InputOutcome::Written
            } else {
                InputOutcome::Discarded
            },
        }),
        ("[ -~]{0,200}", 1u16..=3).prop_map(|(message, code)| HostMessage::Error {
            code: match code {
                1 => ErrorCode::Malformed,
                2 => ErrorCode::NotAllowed,
                _ => ErrorCode::UnsupportedVersion,
            },
            message,
        }),
        Just(HostMessage::Goodbye),
    ]
}

proptest! {
    /// Every client and host message survives encoding, splitting and
    /// decoding unchanged, even when its frame arrives one byte at a time
    /// behind other frames.
    ///
    /// Why: a stream reader sees frames cut at arbitrary points; the
    /// splitter must neither return a frame early nor lose the boundary.
    /// Spec: split_frame returns nothing until a frame is complete, then the
    /// frame, and decoding gives back the original message.
    #[test]
    fn messages_round_trip_through_a_byte_stream(
        client in proptest::collection::vec(client_message(), 1..8),
        host in proptest::collection::vec(host_message(), 1..8),
    ) {
        let stream: Vec<u8> = client.iter().flat_map(encode_client).collect();
        let mut buf = Vec::new();
        let mut decoded = Vec::new();
        for byte in stream {
            buf.push(byte);
            if let Some(frame) = split_frame(&buf, MAX_FRAME).unwrap() {
                decoded.push(decode_client(frame, 1).unwrap());
                let consumed = frame.consumed;
                buf.drain(..consumed);
            }
        }
        prop_assert!(buf.is_empty());
        prop_assert_eq!(decoded, client);

        let stream: Vec<u8> = host.iter().flat_map(encode_host).collect();
        let mut rest = &stream[..];
        let mut decoded = Vec::new();
        while let Some(frame) = split_frame(rest, MAX_FRAME).unwrap() {
            decoded.push(decode_host(frame, 1).unwrap());
            rest = &rest[frame.consumed..];
        }
        prop_assert!(rest.is_empty());
        prop_assert_eq!(decoded, host);
    }

    /// Any byte string is either a valid message, an incomplete frame or
    /// malformed, and decoding never panics.
    ///
    /// Why: the host decodes whatever a peer sends; a panic there would end
    /// the host and its program. Spec: split_frame and both decoders return
    /// a value or an error for arbitrary input, never a panic.
    #[test]
    fn arbitrary_bytes_never_panic_the_decoders(input in bytes(256)) {
        if let Ok(Some(frame)) = split_frame(&input, MAX_FRAME) {
            let _ = decode_client(frame, 1);
            let _ = decode_host(frame, 1);
        }
        let _ = decode_spawn(&input);
    }
}

/// Malformed frames are refused for each reason CONTRACT.md names, and an
/// oversized length is refused before its body arrives.
///
/// Why: strictness is what keeps every byte this version accepts something
/// a later version can still rely on; a lenient decoder would let peers
/// depend on accidents. Spec: a frame of exactly the length limit splits;
/// an empty frame, a length above the limit, a body with trailing bytes, a
/// body cut short, a flag other than 0 or 1, empty input, input above the
/// limit, unknown kinds and the terminal host's other kinds are all
/// malformed. The one exception CONTRACT.md makes is not: a `Checkpoint`
/// whose blob is `MAX_CHECKPOINT + 1` bytes, or as large as `MAX_FRAME`
/// lets a frame hold, splits under `MAX_FRAME` and decodes with its blob
/// whole, so that the journal can answer it with "too large" on a
/// connection that stays open rather than the host closing it as malformed.
#[test]
fn malformed_frames_are_refused() {
    let refused = |bytes: &[u8]| -> Malformed {
        let frame = split_frame(bytes, MAX_FRAME)
            .expect("the frame itself splits")
            .expect("whole frame");
        decode_client(frame, 1).expect_err("malformed")
    };
    assert_eq!(
        split_frame(&[0, 0, 0, 0], MAX_FRAME),
        Err(Malformed("empty frame"))
    );
    assert_eq!(
        split_frame(&[0x7f, 0xff, 0xff, 0xff], MAX_FRAME),
        Err(Malformed("frame too long")),
        "refused from the length alone"
    );
    assert_eq!(
        split_frame(&[0, 0, 0, 5, kind::INFO], MAX_FRAME),
        Ok(None),
        "incomplete"
    );
    assert_eq!(
        split_frame(&[0, 0, 0, 3, kind::INFO, 1, 2], 3).map(|frame| frame.map(|f| f.consumed)),
        Ok(Some(7)),
        "a frame of exactly the limit is accepted"
    );
    assert_eq!(
        split_frame(&[0, 0, 0, 4, kind::INFO, 1, 2, 3], 3),
        Err(Malformed("frame too long")),
        "one byte over the limit is refused"
    );
    // Info with a trailing byte.
    refused(&[0, 0, 0, 2, kind::INFO, 0]);
    // Read cut short.
    refused(&[0, 0, 0, 5, kind::READ, 0, 0, 0, 0]);
    // Hello with take_over = 2.
    refused(&[0, 0, 0, 6, kind::HELLO, 0, 0, 0, 1, 2]);
    // Empty input.
    refused(&[0, 0, 0, 5, kind::INPUT, 0, 0, 0, 0]);
    // Input above the limit.
    let big = encode_client(&ClientMessage::Input(vec![b'x'; MAX_INPUT + 1]));
    assert_eq!(refused(&big), Malformed("field too long"));
    // Unknown kinds (the rest of the reserved range among them), a host
    // kind sent by a client, the child spec's kind, and the terminal host's
    // Info, Read, Snapshot, Input and Resize.
    for kind in [
        0x17, 0x20, 0x23, 0x44, 0x5f, 0x80, 0xc0, 0x02, 0x11, 0x12, 0x13, 0x14, 0x15,
    ] {
        refused(&[0, 0, 0, 1, kind]);
    }
    // The exception: a checkpoint over its limit is the journal's to reject.
    // The decoder bounds its blob by the frame alone; a decoder that applied
    // `MAX_CHECKPOINT` here would turn the "too large" reply into an `Error`
    // that ends the connection. The largest blob a frame holds is the frame
    // limit less the kind, the offset and the blob's length field.
    for size in [MAX_CHECKPOINT + 1, MAX_FRAME - 1 - 8 - 4] {
        let bytes = encode_client(&ClientMessage::Checkpoint {
            offset: 7,
            blob: vec![b'c'; size],
        });
        let frame = split_frame(&bytes, MAX_FRAME)
            .expect("an oversized checkpoint is a frame within the limit")
            .expect("whole frame");
        match decode_client(frame, 1) {
            Ok(ClientMessage::Checkpoint { offset: 7, blob }) => {
                assert_eq!(blob.len(), size, "the blob decodes whole")
            }
            // Not printed whole: the message holds megabytes.
            Ok(_) => panic!("a checkpoint of {size} bytes decoded as another message"),
            Err(refusal) => panic!("a checkpoint of {size} bytes was refused: {refusal}"),
        }
    }
}

/// The child spec is checked for everything CONTRACT.md requires of it.
///
/// Why: the host must refuse a spec it cannot honor at start, while the
/// caller is still waiting, rather than fail later with nobody watching.
/// Spec: an empty argv, a program that is not an absolute path (a bare name
/// or a relative path: the host does no `PATH` lookup), a NUL byte, a
/// relative working directory, an environment entry without `=` (or with an
/// empty name), a cap out of range, another spec version, a tag or
/// checkpoint over its limit, and bytes after the frame are all refused.
#[test]
fn invalid_child_specs_are_refused() {
    let valid = Spawn {
        argv: vec![b"/bin/sh".to_vec()],
        cwd: b"/".to_vec(),
        env: vec![b"A=1".to_vec()],
        journal_cap: 64 * 1024,
        tag: vec![],
        initial_checkpoint: None,
    };
    assert_eq!(decode_spawn(&encode_spawn(&valid)), Ok(valid.clone()));
    // Each case is refused for its own reason, not some other check's.
    let refused = |change: &dyn Fn(&mut Spawn), reason: &'static str| {
        let mut spawn = valid.clone();
        change(&mut spawn);
        assert_eq!(
            decode_spawn(&encode_spawn(&spawn)),
            Err(Malformed(reason)),
            "{spawn:?}"
        );
    };
    refused(&|s| s.argv.clear(), "empty argv");
    refused(&|s| s.argv = vec![vec![]], "empty argv");
    for program in [b"sh".as_slice(), b"bin/sh", b"./sh"] {
        refused(
            &|s| s.argv = vec![program.to_vec(), b"/arg".to_vec()],
            "program is not an absolute path",
        );
    }
    refused(
        &|s| s.argv = vec![b"/a\0b".to_vec()],
        "NUL byte in argv, env or cwd",
    );
    refused(
        &|s| s.cwd = b"relative".to_vec(),
        "working directory is not absolute",
    );
    refused(
        &|s| s.env = vec![b"NOEQUALS".to_vec()],
        "environment entry is not NAME=value",
    );
    refused(
        &|s| s.env = vec![b"=value".to_vec()],
        "environment entry is not NAME=value",
    );
    refused(
        &|s| s.journal_cap = 64 * 1024 - 1,
        "journal cap out of range",
    );
    refused(
        &|s| s.journal_cap = 1024 * 1024 * 1024 + 1,
        "journal cap out of range",
    );
    refused(&|s| s.tag = vec![0; 4 * 1024 + 1], "field too long");
    refused(
        &|s| s.initial_checkpoint = Some(vec![0; 16 * 1024 * 1024 + 1]),
        "field too long",
    );
    let mut trailing = encode_spawn(&valid);
    trailing.push(0);
    assert_eq!(
        decode_spawn(&trailing),
        Err(Malformed("bytes after the child spec"))
    );
    let mut other_version = encode_spawn(&valid);
    other_version[8] = 2; // the spec version's low byte, after length and kind
    assert_eq!(
        decode_spawn(&other_version),
        Err(Malformed("unsupported child spec version"))
    );
}

/// A long error message is cut at a character boundary, so the limit never
/// turns a message into invalid text.
///
/// Why: the host builds error text from its own diagnostics, which may
/// contain any character; a cut mid-character would make the client's
/// strict decoder refuse the very message meant to explain a refusal.
/// Spec: 1000 two-byte characters encode to at most 1024 bytes of valid
/// UTF-8 and decode; 1000 three-byte characters back off to 1023 bytes.
#[test]
fn long_error_messages_are_cut_at_a_character_boundary() {
    for (message, expected) in [("é".repeat(1000), 1024), ("€".repeat(1000), 1023)] {
        let bytes = encode_host(&HostMessage::Error {
            code: ErrorCode::Malformed,
            message,
        });
        let frame = split_frame(&bytes, MAX_FRAME).unwrap().unwrap();
        let HostMessage::Error { message, .. } = decode_host(frame, 1).unwrap() else {
            panic!("an error");
        };
        assert_eq!(message.len(), expected);
    }
}

/// Every refusal the decoders make for a well-framed but invalid body.
///
/// Why: each is a promise that a version-1 peer never relies on that byte
/// pattern; a refusal path that silently accepted would become one. Spec:
/// an unknown exit kind, a running child with a nonzero exit field, an
/// unknown child state, an unknown stdin state, an output stream other than
/// 0 or 1 (in `Output` and in `StreamClosed`), empty output, an unknown
/// rejection reason, an unknown input outcome, an unknown error code, a
/// non-UTF-8 error message, an unknown host kind, a child spec whose list
/// count its body cannot hold, one beyond its total limit, and a host frame
/// or the terminal host's spec kind given as a child spec are all
/// malformed. So is a host message with a field one byte over its version-1
/// ceiling (a `CheckpointRecord` blob over `MAX_CHECKPOINT`, `Output` data
/// over `MAX_OUTPUT_CHUNK`, an `InfoReply` tag over `MAX_TAG`, an `Error`
/// message over `MAX_ERROR_MESSAGE`), refused as "field too long" while the
/// same message at exactly the ceiling decodes. Those ceilings belong to
/// version 1 (CONTRACT.md, "Change policy"), and checking each at its edge
/// is what keeps a decoder from silently letting one more byte through.
#[test]
fn invalid_bodies_are_refused() {
    let host = |kind: u8, body: &[u8]| -> Result<HostMessage, Malformed> {
        let mut bytes = ((body.len() + 1) as u32).to_be_bytes().to_vec();
        bytes.push(kind);
        bytes.extend_from_slice(body);
        decode_host(split_frame(&bytes, MAX_FRAME).unwrap().unwrap(), 1)
    };
    let u64s =
        |values: &[u64]| -> Vec<u8> { values.iter().flat_map(|v| v.to_be_bytes()).collect() };
    // Exited with an unknown status kind.
    let mut body = u64s(&[1]);
    body.extend([7, 0, 0, 0, 0]);
    assert!(host(kind::EXITED, &body).is_err());
    // InfoReply: running with a nonzero exit value, an unknown child state,
    // and an unknown stdin state.
    let info = |state: u8, status: u8, value: i32, stdin: u8| {
        let mut body = vec![0, 0, 0, 1, 0, 0, 0, 2, state, status];
        body.extend(value.to_be_bytes());
        body.extend(u64s(&[0, 0, 0, 0, 0, 0]));
        body.push(stdin);
        body.extend([0, 0, 0, 0]);
        body
    };
    assert!(
        host(kind::INFO_REPLY, &info(0, 0, 0, 1)).is_ok(),
        "the well-formed variant decodes"
    );
    assert!(host(kind::INFO_REPLY, &info(0, 0, 1, 0)).is_err());
    assert!(host(kind::INFO_REPLY, &info(2, 0, 0, 0)).is_err());
    assert_eq!(
        host(kind::INFO_REPLY, &info(0, 0, 0, 2)),
        Err(Malformed("unknown stdin state"))
    );
    // Output from a third stream, and empty output.
    let output = |stream: u8, data: &[u8]| {
        let mut body = u64s(&[0]);
        body.push(stream);
        body.extend((data.len() as u32).to_be_bytes());
        body.extend(data);
        body
    };
    assert!(
        host(kind::OUTPUT, &output(1, b"x")).is_ok(),
        "the well-formed variant decodes"
    );
    assert_eq!(
        host(kind::OUTPUT, &output(2, b"x")),
        Err(Malformed("unknown output stream"))
    );
    assert_eq!(
        host(kind::OUTPUT, &output(0, b"")),
        Err(Malformed("empty output"))
    );
    // StreamClosed from a third stream.
    let mut body = u64s(&[0]);
    body.push(2);
    assert_eq!(
        host(kind::STREAM_CLOSED, &body),
        Err(Malformed("unknown output stream"))
    );
    // Unknown rejection reason, including the terminal host's 4.
    for reason in [0, 4, 9] {
        let mut body = u64s(&[0]);
        body.push(reason);
        assert!(
            host(kind::CHECKPOINT_REJECTED, &body).is_err(),
            "reason {reason}"
        );
    }
    // Unknown input outcome.
    for outcome in [2, 0xff] {
        let mut body = u64s(&[0]);
        body.push(outcome);
        assert_eq!(
            host(kind::INPUT_ACK, &body),
            Err(Malformed("unknown input outcome")),
            "outcome {outcome}"
        );
    }
    // Unknown error code, and a non-UTF-8 message.
    assert!(host(kind::ERROR, &[0, 9, 0, 0, 0, 0]).is_err());
    assert!(host(kind::ERROR, &[0, 1, 0, 0, 0, 1, 0xff]).is_err());
    // Unknown host kinds: the terminal host's InfoReply, the kinds of an
    // earlier draft of this protocol, and the rest of the reserved range.
    for kind in [0x83, 0x90, 0x97, 0xc9, 0xdf] {
        assert!(host(kind, &[]).is_err(), "kind {kind:#x}");
    }
    // A child spec whose argv count is larger than its body could hold.
    let mut spec = vec![0, 0, 0, 1];
    spec.extend([0xff, 0xff, 0xff, 0xff]);
    let mut bytes = ((spec.len() + 1) as u32).to_be_bytes().to_vec();
    bytes.push(kind::SPAWN);
    bytes.extend(&spec);
    assert_eq!(
        decode_spawn(&bytes),
        Err(Malformed("list count exceeds the body"))
    );
    // A valid spec under the terminal host's spec kind.
    let mut theirs = encode_spawn(&Spawn {
        argv: vec![b"/bin/sh".to_vec()],
        cwd: b"/".to_vec(),
        env: vec![],
        journal_cap: 64 * 1024,
        tag: vec![],
        initial_checkpoint: None,
    });
    theirs[4] = 0x01;
    assert_eq!(decode_spawn(&theirs), Err(Malformed("not a child spec")));
    // A child spec whose environment is larger than the spec allows in total.
    let big = Spawn {
        argv: vec![b"/bin/sh".to_vec()],
        cwd: b"/".to_vec(),
        env: vec![vec![b'A'; 9 * 1024 * 1024]; 4]
            .into_iter()
            .map(|mut entry| {
                entry[1] = b'=';
                entry
            })
            .collect(),
        journal_cap: 64 * 1024,
        tag: vec![],
        initial_checkpoint: None,
    };
    assert!(
        decode_spawn(&encode_spawn(&big)).is_err(),
        "a spec beyond its limit"
    );
    // A host frame given as a child spec.
    assert_eq!(
        decode_spawn(&encode_host(&HostMessage::Busy)),
        Err(Malformed("not a child spec"))
    );
    // Host fields at and one byte over their ceilings. The encoder does not
    // check them (a host never builds such a message), which is what lets
    // these frames be made here. `Error` is the exception: its encoder cuts
    // the message to the ceiling, so the oversized one is built by hand.
    let decoded = |bytes: Vec<u8>| -> Result<HostMessage, Malformed> {
        decode_host(split_frame(&bytes, MAX_FRAME).unwrap().unwrap(), 1)
    };
    let checkpoint_record = |size: usize| {
        encode_host(&HostMessage::CheckpointRecord {
            seq: 1,
            offset: 0,
            blob: vec![b'c'; size],
        })
    };
    let output = |size: usize| {
        encode_host(&HostMessage::Output {
            offset: 0,
            stream: Stream::Stdout,
            data: vec![b'o'; size],
        })
    };
    let info_reply = |size: usize| {
        encode_host(&HostMessage::InfoReply(Info {
            host_pid: 1,
            child_pid: 2,
            child_exit: None,
            checkpoint_seq: 0,
            checkpoint_offset: 0,
            tail_start: 0,
            end: 0,
            input_accepted: 0,
            input_written: 0,
            stdin: StdinState::Open,
            tag: vec![b't'; size],
        }))
    };
    let error = |size: usize| {
        let mut body = 1u16.to_be_bytes().to_vec();
        body.extend((size as u32).to_be_bytes());
        body.extend(vec![b'e'; size]);
        let mut bytes = ((body.len() + 1) as u32).to_be_bytes().to_vec();
        bytes.push(kind::ERROR);
        bytes.extend(body);
        bytes
    };
    let at_and_over =
        |frame: &dyn Fn(usize) -> Vec<u8>, ceiling: usize| (frame(ceiling), frame(ceiling + 1));
    for (field, (at, over)) in [
        (
            "CheckpointRecord blob",
            at_and_over(&checkpoint_record, MAX_CHECKPOINT),
        ),
        ("Output data", at_and_over(&output, MAX_OUTPUT_CHUNK)),
        ("InfoReply tag", at_and_over(&info_reply, MAX_TAG)),
        ("Error message", at_and_over(&error, MAX_ERROR_MESSAGE)),
    ] {
        assert!(decoded(at).is_ok(), "{field} at its ceiling");
        assert_eq!(
            decoded(over).err(),
            Some(Malformed("field too long")),
            "{field} one byte over its ceiling"
        );
    }
}

/// A list whose item count the rest of the body cannot hold is refused from
/// the count alone, before anything is allocated or read for it.
///
/// Why: the count is a u32 from the peer; allocating for it first would let
/// one small frame ask the host for gigabytes. The check in
/// `invalid_bodies_are_refused` uses a count no body could hold, which any
/// bound refuses; this one sits just past the real bound. Spec: a child spec
/// whose argv count (3) is one more than the remaining 8 bytes could hold
/// (each item needs at least its four-byte length) is refused with "list
/// count exceeds the body", not by running out of bytes partway through the
/// items.
#[test]
fn a_list_count_the_body_cannot_hold_is_refused_from_the_count() {
    // kind, spec version 1, argv count 3, then only 8 more bytes (room for
    // two empty items).
    let mut body = vec![kind::SPAWN];
    body.extend(1u32.to_be_bytes());
    body.extend(3u32.to_be_bytes());
    body.extend([0u8; 8]);
    let mut input = (body.len() as u32).to_be_bytes().to_vec();
    input.extend(body);
    assert_eq!(
        decode_spawn(&input),
        Err(Malformed("list count exceeds the body"))
    );
}

/// A refusal's text says it is a malformed frame and why.
///
/// Why: the host writes it to stderr or into an `Error` message, where it is
/// the only diagnostic a refused peer gets. Spec: `Malformed("x")` displays
/// as "malformed frame: x".
#[test]
fn a_refusal_displays_its_reason() {
    assert_eq!(Malformed("x").to_string(), "malformed frame: x");
}

/// Every rejection reason, error code, stream, input outcome and stdin
/// state has the number CONTRACT.md gives it, on the wire as well as in the
/// enum.
///
/// Why: these numbers are permanent, and the round-trip property test cannot
/// see a renumbering made consistently in the enum and the decoder; only one
/// value of most has a golden fixture. Spec: CONTRACT.md, "Host messages":
/// rejection reasons 1 too large, 2 before the current checkpoint, 3 after
/// the end of the output stream; error codes 1 malformed, 2 not allowed, 3
/// unsupported version; streams 0 stdout, 1 stderr; input outcomes 0
/// written, 1 discarded; stdin states 0 open, 1 closed.
#[test]
fn rejection_reasons_error_codes_and_streams_have_their_permanent_numbers() {
    for (outcome, number) in [(InputOutcome::Written, 0u8), (InputOutcome::Discarded, 1)] {
        let bytes = encode_host(&HostMessage::InputAck { end: 0, outcome });
        assert_eq!(*bytes.last().unwrap(), number, "{outcome:?}");
    }
    for (stdin, number) in [(StdinState::Open, 0u8), (StdinState::Closed, 1)] {
        let bytes = encode_host(&HostMessage::InfoReply(Info {
            host_pid: 0,
            child_pid: 0,
            child_exit: None,
            checkpoint_seq: 0,
            checkpoint_offset: 0,
            tail_start: 0,
            end: 0,
            input_accepted: 0,
            input_written: 0,
            stdin,
            tag: vec![],
        }));
        // The stdin state sits right before the tag's four-byte length.
        assert_eq!(bytes[bytes.len() - 5], number, "{stdin:?}");
    }
    for (reason, number) in [
        (CheckpointRejection::TooLarge, 1u8),
        (CheckpointRejection::BeforeCurrent, 2),
        (CheckpointRejection::AfterEnd, 3),
    ] {
        let bytes = encode_host(&HostMessage::CheckpointRejected { offset: 0, reason });
        assert_eq!(*bytes.last().unwrap(), number, "{reason:?}");
    }
    for (code, number) in [
        (ErrorCode::Malformed, 1u16),
        (ErrorCode::NotAllowed, 2),
        (ErrorCode::UnsupportedVersion, 3),
    ] {
        let bytes = encode_host(&HostMessage::Error {
            code,
            message: String::new(),
        });
        // length, kind, then the code.
        assert_eq!(u16::from_be_bytes([bytes[5], bytes[6]]), number, "{code:?}");
    }
    for (stream, number) in [(Stream::Stdout, 0u8), (Stream::Stderr, 1)] {
        let bytes = encode_host(&HostMessage::Output {
            offset: 0,
            stream,
            data: b"x".to_vec(),
        });
        // length, kind, offset, then the stream.
        assert_eq!(bytes[13], number, "{stream:?}");
    }
}

/// Any frame body, under every kind byte, is decoded or refused without a
/// panic, by every decoder.
///
/// Why: the decoders face a peer that may be broken or hostile, and a panic
/// would end a host its program depends on. Random bytes alone almost never
/// get past the length check, so this frames each body correctly first.
/// Spec: CONTRACT.md, "Framing": a malformed frame is refused, never
/// anything worse.
#[test]
fn any_framed_body_never_panics_the_decoders() {
    proptest!(|(kind in any::<u8>(), body in bytes(300))| {
        let mut input = (body.len() as u32 + 1).to_be_bytes().to_vec();
        input.push(kind);
        input.extend(&body);
        let frame = split_frame(&input, MAX_FRAME).unwrap().unwrap();
        let _ = decode_client(frame, 1);
        let frame = split_frame(&input, MAX_FRAME).unwrap().unwrap();
        let _ = decode_host(frame, 1);
        let _ = decode_spawn(&input);
    });
}

/// The decoders refuse a protocol version they do not know, and kind 0x82
/// is refused in version 1.
///
/// Why: what a frame may hold, and its limits, belong to the version that
/// states them (CONTRACT.md, "Change policy"), so a decoder must never apply
/// version 1's rules to another version's frames; and 0x82 is reserved in
/// both kinds of host. Spec: a well-formed `Info` and `Goodbye` decode as
/// version 1 and are refused as versions 0 and 2; a frame of kind 0x82 with
/// an empty body is malformed for both decoders.
#[test]
fn unknown_versions_and_the_reserved_kind_are_refused() {
    let info = encode_client(&ClientMessage::Info);
    let goodbye = encode_host(&HostMessage::Goodbye);
    fn frame(bytes: &[u8]) -> RawFrame<'_> {
        split_frame(bytes, MAX_FRAME).unwrap().unwrap()
    }
    assert_eq!(decode_client(frame(&info), 1), Ok(ClientMessage::Info));
    assert_eq!(decode_host(frame(&goodbye), 1), Ok(HostMessage::Goodbye));
    for version in [0, 2] {
        assert!(
            decode_client(frame(&info), version).is_err(),
            "client v{version}"
        );
        assert!(
            decode_host(frame(&goodbye), version).is_err(),
            "host v{version}"
        );
    }
    let reserved = [0, 0, 0, 1, 0x82];
    assert!(decode_host(frame(&reserved), 1).is_err());
    assert!(decode_client(frame(&reserved), 1).is_err());
}

/// A child spec frame of exactly `MAX_SPEC` decodes, and one byte more is
/// refused from its length.
///
/// Why: `MAX_SPEC` is the limit on the spec's length field, not on the
/// bytes read (CONTRACT.md, "Command line and child spec"); a decoder off by
/// one either way would refuse the largest spec a caller may send, or
/// accept one the host is not obliged to read. Spec: a valid spec padded
/// with an environment entry to a length field of exactly `MAX_SPEC`
/// decodes to that spec; the same with one more byte of padding is refused
/// as too long.
#[test]
fn a_child_spec_of_exactly_its_limit_decodes() {
    let spec = |padding: usize| {
        let mut entry = b"PAD=".to_vec();
        entry.resize(4 + padding, b'x');
        Spawn {
            argv: vec![b"/bin/sh".to_vec()],
            cwd: b"/".to_vec(),
            env: vec![entry],
            journal_cap: 64 * 1024,
            tag: vec![],
            initial_checkpoint: None,
        }
    };
    let base = encode_spawn(&spec(0)).len() - 4;
    let at_limit = spec(MAX_SPEC - base);
    let bytes = encode_spawn(&at_limit);
    assert_eq!(bytes.len(), MAX_SPEC + 4);
    assert_eq!(decode_spawn(&bytes), Ok(at_limit));
    let over = encode_spawn(&spec(MAX_SPEC - base + 1));
    assert_eq!(decode_spawn(&over), Err(Malformed("frame too long")));
}
