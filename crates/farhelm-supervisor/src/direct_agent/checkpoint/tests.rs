//! Checkpoint format tests: the golden blobs of every format, which every
//! later build must read (R-AE47K), the format this build writes, and
//! blobs a hostile or broken host could hand back (R-HADPJ).

use std::path::PathBuf;

use agent_host::protocol::{Info, InputOutcome, StdinState, Stream};
use farhelm_proto::AgentKind;
use farhelm_proto::direct_agent::{DirectAgentInput, DirectAgentOutput, NoticeKind};
use serde_json::json;

use super::*;
use crate::direct_agent::runtime::Core;
use crate::direct_agent::{initial_checkpoint, new_driver, restore_driver};

// ---- Scripted states -------------------------------------------------------------

/// The launch plan every fixture uses, with every field set.
pub(crate) fn fixture_plan() -> LaunchPlan {
    LaunchPlan {
        cwd: "/home/user/project".to_string(),
        conversation: Some("conv-1".to_string()),
        model: Some("pro".to_string()),
        effort: Some("high".to_string()),
        guarded: true,
        initial_prompt: Some("fix the build".to_string()),
        system_prompt_append: Some("Farhelm instructions pointer".to_string()),
        restart: false,
    }
}

/// One NDJSON line of stdout, newline included.
fn line(value: serde_json::Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(&value).expect("encodes");
    bytes.push(b'\n');
    bytes
}

/// Feed `bytes` to `core` as stdout at its current offset.
pub(crate) fn stdout(core: &mut Core, bytes: &[u8], now: u64) {
    let offset = core.offset();
    core.on_output(offset, Stream::Stdout, bytes, now);
}

fn stderr(core: &mut Core, bytes: &[u8], now: u64) {
    let offset = core.offset();
    core.on_output(offset, Stream::Stderr, bytes, now);
}

/// An `Info` as a fresh host's, with the given input positions.
pub(crate) fn info(accepted: u64, written: u64, stdin: StdinState) -> Info {
    Info {
        host_pid: 1,
        child_pid: 2,
        child_exit: None,
        checkpoint_seq: 1,
        checkpoint_offset: 0,
        tail_start: 0,
        end: 0,
        input_accepted: accepted,
        input_written: written,
        stdin,
        tag: Vec::new(),
    }
}

/// A core part way through a turn, holding something of every kind of
/// state a checkpoint carries: a resumed conversation, Guarded's mode, a
/// streamed reply, a tool call with a diff, a plan, a pending permission
/// request, a queued prompt, a message given a position and not yet
/// written, half a line of stdout and some stderr.
pub(crate) fn mid_turn_core() -> Core {
    let (driver, protocol) = new_driver(AgentKind::AntigravityAcp).expect("a direct kind");
    let mut core = Core::fresh(
        LaunchPlan {
            model: None,
            effort: None,
            initial_prompt: None,
            ..fixture_plan()
        },
        protocol,
        driver,
        vec![DirectAgentOutput::AssistantTextDelta {
            text: "carried from the previous run".to_string(),
        }],
    );
    stderr(&mut core, b"Preparing checkout\n", 1_000);
    core.begin(1_000);
    core.assign(0);
    // initialize (0), resume (1), set_mode (2), then the turn (3).
    stdout(
        &mut core,
        &line(
            json!({ "jsonrpc": "2.0", "id": 0, "result": { "protocolVersion": 1,
            "agentCapabilities": { "sessionCapabilities": { "resume": {} } } } }),
        ),
        1_001,
    );
    stdout(
        &mut core,
        &line(json!({ "jsonrpc": "2.0", "id": 1, "result": {
            "modes": { "currentModeId": "default", "availableModes": [
                { "id": "default", "name": "Default" }, { "id": "auto", "name": "Auto" } ] },
            "configOptions": [ { "id": "model", "name": "Model", "category": "model",
                "currentValue": "flash", "options": [ { "value": "flash", "name": "Flash" } ] } ] } })),
        1_002,
    );
    stdout(
        &mut core,
        &line(json!({ "jsonrpc": "2.0", "id": 2, "result": {} })),
        1_003,
    );

    // The fixture starts the turn after the host has written the setup
    // messages. The initialize message includes this build's version, so its
    // byte count must not determine the golden checkpoint's input position.
    core.assign(0);
    while let Some((start, bytes)) = core.next_unsent() {
        core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
    }

    core.on_input(
        DirectAgentInput::SendPrompt {
            text: "add a test".to_string(),
            attachments: vec!["/tmp/uploads/screenshot.png".to_string()],
        },
        1_004,
    )
    .expect("prompt");
    for update in [
        json!({ "sessionUpdate": "agent_thought_chunk", "content": { "type": "text", "text": "Looking" } }),
        json!({ "sessionUpdate": "agent_message_chunk", "content": { "type": "text", "text": "I'll edit lib.rs." } }),
        json!({ "sessionUpdate": "tool_call", "toolCallId": "call-1", "title": "Edit lib.rs",
                "kind": "edit", "status": "pending", "locations": [ { "path": "/home/user/project/lib.rs" } ],
                "content": [ { "type": "diff", "path": "/home/user/project/lib.rs",
                               "oldText": "fn a() {}", "newText": "fn a() {}\nfn b() {}" } ] }),
        json!({ "sessionUpdate": "plan", "entries": [
                { "content": "Edit lib.rs", "status": "in_progress", "priority": "high" },
                { "content": "Run tests", "status": "pending", "priority": "medium" } ] }),
    ] {
        stdout(
            &mut core,
            &line(json!({ "jsonrpc": "2.0", "method": "session/update",
                          "params": { "sessionId": "conv-1", "update": update } })),
            1_005,
        );
    }
    stdout(
        &mut core,
        &line(
            json!({ "jsonrpc": "2.0", "id": "perm-1", "method": "session/request_permission",
            "params": { "sessionId": "conv-1", "toolCall": { "toolCallId": "call-1", "title": "Edit lib.rs" },
                "options": [ { "optionId": "allow-once", "name": "Allow", "kind": "allow_once" },
                             { "optionId": "reject-once", "name": "Reject", "kind": "reject_once" } ] } }),
        ),
        1_006,
    );
    core.on_input(
        DirectAgentInput::SendPrompt {
            text: "then run the tests".to_string(),
            attachments: Vec::new(),
        },
        1_007,
    )
    .expect("queued");
    // Use the host position captured in the golden fixture. The prompt is
    // assigned but still unwritten, so restoring has to recover its position.
    core.assign(539);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"method\":\"session/upd",
        1_008,
    );
    stderr(&mut core, b"agent log line\n", 1_009);
    core.take_fresh();
    core
}

/// A core whose user cleared the conversation (`/clear`) after its first
/// turn, with the fresh conversation not yet ready: format 2's own state.
///
/// The launch is Guarded with model `pro` and an initial prompt, answered
/// in conversation `conv-1` and done. With `configuring` false, the clear's
/// `session/new` is out, given a position and not yet written (the
/// driver's clearing phase and its `new_conversation` request, and an
/// intent of the `new_conversation` kind). With `configuring` true, the
/// agent has named the new conversation `conv-2` (transcript cleared), the
/// switch to Guarded's `auto` is out and unwritten, the step carrying the
/// model `pro` waits behind it (resolved only when due), and a prompt sent
/// meanwhile is held.
pub(crate) fn clearing_core(configuring: bool) -> Core {
    let (driver, protocol) = new_driver(AgentKind::AntigravityAcp).expect("a direct kind");
    let mut core = Core::fresh(
        LaunchPlan {
            conversation: None,
            effort: None,
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    );
    core.begin(1_000);
    // initialize (0), session/new (1), set_mode (2), the model (3), the
    // initial prompt (4).
    let modes = json!({ "currentModeId": "default", "availableModes": [
        { "id": "default", "name": "Default" }, { "id": "auto", "name": "Auto" } ] });
    let options = json!([ { "id": "model", "name": "Model", "category": "model",
        "currentValue": "flash",
        "options": [ { "value": "flash", "name": "Flash" }, { "value": "pro", "name": "Pro" } ] } ]);
    for (message, at) in [
        json!({ "jsonrpc": "2.0", "id": 0, "result": { "protocolVersion": 1,
            "agentCapabilities": { "loadSession": true,
                                   "sessionCapabilities": { "resume": {} } } } }),
        json!({ "jsonrpc": "2.0", "id": 1, "result": { "sessionId": "conv-1",
            "modes": modes, "configOptions": options } }),
        json!({ "jsonrpc": "2.0", "id": 2, "result": {} }),
        json!({ "jsonrpc": "2.0", "id": 3, "result": {} }),
        json!({ "jsonrpc": "2.0", "method": "session/update", "params": { "sessionId": "conv-1",
            "update": { "sessionUpdate": "agent_message_chunk",
                        "content": { "type": "text", "text": "I fixed the build." } } } }),
        json!({ "jsonrpc": "2.0", "id": 4, "result": { "stopReason": "end_turn" } }),
    ]
    .into_iter()
    .zip(1_001..)
    {
        stdout(&mut core, &line(message), at);
    }
    // Every launch message is written, so none is in the record: the
    // initialize message carries this build's version, which must not
    // decide the golden bytes.
    core.assign(0);
    while let Some((start, bytes)) = core.next_unsent() {
        core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
    }
    core.on_input(DirectAgentInput::NewConversation, 1_010)
        .expect("an idle session clears");
    // A fixed host position, as `mid_turn_core` uses: what the record
    // holds must not depend on the version-dependent bytes written before.
    core.assign(4_096);
    if configuring {
        let (start, bytes) = core.next_unsent().expect("the clear's session/new");
        core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
        stdout(
            &mut core,
            &line(
                json!({ "jsonrpc": "2.0", "id": 5, "result": { "sessionId": "conv-2",
                "modes": modes, "configOptions": options } }),
            ),
            1_011,
        );
        core.on_input(
            DirectAgentInput::SendPrompt {
                text: "after the clear".to_string(),
                attachments: Vec::new(),
            },
            1_012,
        )
        .expect("held for the new conversation");
        core.assign(8_192);
    }
    core.take_fresh();
    core
}

// ---- Golden fixtures ----------------------------------------------------------------

/// Where format `format`'s golden fixtures are (`v1`, `v2`): each format's
/// own directory, which a later format never writes into.
fn golden_dir(format: u16) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/direct-agent-checkpoint")
        .join(format!("v{format}"))
}

/// The fixtures checked in when format 1 was written: a name and the blob
/// this build writes for it (in format 2, whose body is format 1's).
fn v1_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        (
            "initial",
            initial_checkpoint(AgentKind::AntigravityAcp, fixture_plan(), Vec::new())
                .expect("a direct kind"),
        ),
        (
            "restart-carried",
            initial_checkpoint(
                AgentKind::AntigravityAcp,
                LaunchPlan {
                    initial_prompt: None,
                    ..fixture_plan()
                },
                vec![
                    DirectAgentOutput::UserPrompt {
                        text: "earlier prompt".to_string(),
                        attachments: Vec::new(),
                    },
                    DirectAgentOutput::AssistantTextDelta {
                        text: "earlier reply".to_string(),
                    },
                    DirectAgentOutput::Exited {
                        code: Some(0),
                        signal: None,
                    },
                ],
            )
            .expect("a direct kind"),
        ),
        ("mid-turn", encode(mid_turn_core().checkpoint_body())),
        // A Restart's initial checkpoint as the supervisor writes it: the
        // plan marked as a Restart (added to format 1 after the fixtures
        // above were checked in, which never change), so the field's
        // encoding is pinned too.
        (
            "restart-plan",
            initial_checkpoint(
                AgentKind::AntigravityAcp,
                LaunchPlan {
                    initial_prompt: None,
                    restart: true,
                    ..fixture_plan()
                },
                vec![DirectAgentOutput::UserPrompt {
                    text: "earlier prompt".to_string(),
                    attachments: Vec::new(),
                }],
            )
            .expect("a direct kind"),
        ),
    ]
}

/// Format 2's fixtures: format 1's again, in the format this build writes,
/// and the states only format 2 holds, a clear in flight
/// ([`clearing_core`]).
fn v2_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    let mut fixtures = v1_fixtures();
    fixtures.push((
        "clear-opening",
        encode(clearing_core(false).checkpoint_body()),
    ));
    fixtures.push((
        "clear-configuring",
        encode(clearing_core(true).checkpoint_body()),
    ));
    fixtures
}

/// What a restored fixture shows: its snapshot and its status.
fn restored(blob: &[u8]) -> (DirectAgentOutput, String) {
    let restored = decode(blob).expect("a golden blob decodes");
    let (driver, protocol) = restore_driver(
        AgentKind::AntigravityAcp,
        &restored.protocol,
        restored.driver.clone(),
    )
    .expect("its driver restores");
    let core = Core::restore(restored, 0, driver, protocol);
    let status = core.status();
    (core.snapshot(), format!("{status:?}"))
}

/// [`restored`] as the JSON a `<name>.view.json` holds, so a change in what
/// a blob means fails as clearly as a change in its bytes.
fn restored_view(blob: &[u8]) -> serde_json::Value {
    let (snapshot, status) = restored(blob);
    json!({
        "snapshot": serde_json::to_value(snapshot).expect("encodes"),
        "status": status,
    })
}

/// The parts of a format 1 body written in the stream's own encoding
/// (`farhelm_proto::direct_agent`), as (section, field). That encoding may
/// grow under R-FTVTY without a new checkpoint format, so the golden
/// comparison of freshly written blobs leaves them out; what they mean is
/// still pinned, through the checked-in blobs' views.
const STREAM_TYPED: [(&str, &str); 4] = [
    ("runtime", "transcript"),
    ("runtime", "set_aside"),
    ("driver", "meta"),
    ("driver", "plan"),
];

/// A format 1 blob's header and body without its [`STREAM_TYPED`] parts:
/// the checkpoint format's own fields, which never change once shipped.
///
/// A delivery intent's `bytes` is compared as the JSON-RPC message it
/// holds, not byte for byte. The driver builds those messages with
/// `serde_json` objects, whose key order depends on a crate feature:
/// `preserve_order` keeps insertion order, and without it keys sort. The
/// vendored GPUI crates turn the feature on, so any build that includes
/// the desktop app's crates (`cargo nextest run --workspace`, say) writes
/// the same message with its keys in another order. The agent reads either
/// the same way. The format's own field is the base64 string, which this
/// still requires to hold one JSON-RPC message ending in its newline.
fn frozen_part(blob: &[u8]) -> (Vec<u8>, serde_json::Value) {
    use base64::Engine as _;
    let mut body = body_of(blob);
    for (section, field) in STREAM_TYPED {
        body[section]
            .as_object_mut()
            .unwrap_or_else(|| panic!("a {section} section"))
            .remove(field);
    }
    if let Some(intents) = body["runtime"]["intents"].as_array_mut() {
        for intent in intents {
            let encoded = intent["bytes"].as_str().expect("an intent's bytes");
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(encoded)
                .expect("an intent's bytes are base64");
            let line = bytes
                .strip_suffix(b"\n")
                .expect("an intent is one whole line ending in LF");
            assert!(
                !line.contains(&b'\n') && !line.ends_with(b"\r"),
                "an intent is one whole line ending in LF"
            );
            intent["bytes"] =
                serde_json::from_slice(&bytes).expect("an intent holds one JSON-RPC message");
        }
    }
    (blob[..6].to_vec(), body)
}

/// The header of a blob in format `format`.
fn header(format: u16) -> Vec<u8> {
    let mut header = MAGIC.to_vec();
    header.extend_from_slice(&format.to_be_bytes());
    header
}

/// Check format `format`'s checked-in goldens against `fixtures`: each
/// `<name>.blob` has that format's header and decodes and restores to the
/// snapshot and status in `<name>.view.json` (the snapshot compared as
/// decoded values, so a field the stream adds with a default does not fail
/// it; one that shows state the blob already held, as `queued_prompts`
/// shows the held prompts and `phase` (protocol 99) the driver's phase and
/// the run's error, is added to the view by hand, and the blob stays as it
/// is; `run` (protocol 105) reads `unknown` there, since a core restored
/// here never saw its host's tag, which the checkpoint does not hold;
/// likewise a field `CoreStatus` gains that is derived from the restored
/// state is added to the view's `status` string by hand); the blob this
/// build writes for each fixture is in format 2 and has the same body as the
/// golden outside [`STREAM_TYPED`]; the directory holds exactly the
/// fixtures' files.
fn check_goldens(format: u16, fixtures: Vec<(&'static str, Vec<u8>)>) {
    let dir = golden_dir(format);
    let mut expected_files = Vec::new();
    for (name, blob) in fixtures {
        let path = dir.join(format!("{name}.blob"));
        let golden = std::fs::read(&path)
            .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()));
        let (written_header, written_body) = frozen_part(&blob);
        let (golden_header, golden_body) = frozen_part(&golden);
        assert_eq!(golden_header, header(format), "{name}'s golden format");
        assert_eq!(
            written_header,
            header(FORMAT_V2),
            "this build writes format 2"
        );
        assert_eq!(
            written_body, golden_body,
            "{name} changed the checkpoint format's own fields"
        );
        let view_path = dir.join(format!("{name}.view.json"));
        let view: serde_json::Value = serde_json::from_slice(
            &std::fs::read(&view_path)
                .unwrap_or_else(|error| panic!("reading {}: {error}", view_path.display())),
        )
        .expect("view JSON");
        let (snapshot, status) = restored(&golden);
        let expected: DirectAgentOutput = serde_json::from_value(view["snapshot"].clone())
            .unwrap_or_else(|error| panic!("{name}'s view holds a snapshot: {error}"));
        assert_eq!(snapshot, expected, "{name} restores differently");
        assert_eq!(view["status"], json!(status), "{name} restores differently");
        expected_files.push(format!("{name}.blob"));
        expected_files.push(format!("{name}.view.json"));
    }
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .expect("fixture directory")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    files.sort();
    expected_files.sort();
    assert_eq!(files, expected_files, "fixture files and fixtures");
}

/// Why: a running agent host keeps the last checkpoint a supervisor wrote
/// across every later upgrade, so every later build must read format 1's
/// blobs exactly as the build that wrote them meant them (R-AE47K), though
/// no build writes format 1 any more. Format 2 changed no field of the
/// body, so what this build writes for the same states must still be
/// format 1's body under format 2's header: a failure in the format's own
/// fields means a shipped format changed, which it never may; a change is a
/// new format instead. The stream's own events and session metadata are
/// compared by meaning only, since R-FTVTY lets that encoding grow without
/// a new checkpoint format.
///
/// Specified: [`check_goldens`] for format 1's fixtures in `v1/`.
#[test]
fn format_one_blobs_match_the_golden_fixtures() {
    check_goldens(FORMAT_V1, v1_fixtures());
}

/// Why: as for format 1 (R-AE47K): format 2 is what this build writes, and
/// every later build must read it as this one means it, a clear in flight
/// included, whose state format 2 exists to carry.
///
/// Specified: [`check_goldens`] for format 2's fixtures in `v2/`: format
/// 1's states written again, and a clear waiting for the agent's
/// `session/new` answer and one setting up the new conversation.
#[test]
fn format_two_blobs_match_the_golden_fixtures() {
    check_goldens(FORMAT_V2, v2_fixtures());
}

/// Writes format 2's golden fixtures that do not exist yet. Run by hand
/// when adding a fixture or a format; never to make a failing comparison
/// pass. It only creates files: an existing fixture is the record of bytes
/// that running hosts hold. It never writes format 1's directory: this
/// build cannot write format 1, so a missing format 1 fixture is lost, not
/// regenerated.
#[test]
#[ignore = "writes tests/fixtures/direct-agent-checkpoint; run by hand only when adding fixtures"]
fn write_golden_fixtures() {
    use std::io::Write as _;
    let dir = golden_dir(FORMAT_V2);
    std::fs::create_dir_all(&dir).expect("fixture directory");
    for (name, blob) in v2_fixtures() {
        let mut view = serde_json::to_vec_pretty(&restored_view(&blob)).expect("encodes");
        // dprint checks the views as JSON files, and it wants a final newline; the comparison parses them, so the
        // newline changes nothing there.
        view.push(b'\n');
        for (file, bytes) in [
            (format!("{name}.blob"), blob),
            (format!("{name}.view.json"), view),
        ] {
            let path = dir.join(file);
            match std::fs::File::create_new(&path) {
                Ok(mut out) => out.write_all(&bytes).expect("writes"),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("writing {}: {error}", path.display()),
            }
        }
    }
}

// ---- Round trips ----------------------------------------------------------------------

/// Why: everything the runtime keeps must survive a checkpoint, or a
/// supervisor restart loses part of the session (a pending request, a
/// half-read line, an unwritten message).
///
/// Specified: a mid-turn core's checkpoint decodes and restores to a core
/// whose own checkpoint is the same blob.
#[test]
fn a_checkpoint_restores_to_the_same_checkpoint() {
    let mut core = mid_turn_core();
    let blob = encode(core.checkpoint_body());
    let restored = decode(&blob).expect("decodes");
    assert_eq!(
        restored.stdout_partial,
        b"{\"jsonrpc\":\"2.0\",\"method\":\"session/upd".to_vec(),
        "the half-read line"
    );
    assert_eq!(restored.stderr_tail.len(), 2);
    let (driver, protocol) = restore_driver(
        AgentKind::AntigravityAcp,
        &restored.protocol,
        restored.driver.clone(),
    )
    .expect("driver");
    let mut again = Core::restore(restored, core.offset(), driver, protocol);
    assert_eq!(encode(again.checkpoint_body()), blob);
    let status = again.status();
    assert!(status.waiting, "the permission request survived");
    assert_eq!(status.conversation.as_deref(), Some("conv-1"));
}

/// Why: R-650Q4's reconciliation is what makes a restart neither drop nor
/// duplicate a message; each of its outcomes must hold.
///
/// Specified: against `Info`, an intent written in full is dropped; one
/// never accepted loses its position (to be sent again); one accepted and
/// still unwritten is watched; one accepted while stdin is closed is lost
/// with a notice.
#[test]
fn reconciliation_settles_each_message_against_the_hosts_positions() {
    let fresh = || {
        let (driver, protocol) = new_driver(AgentKind::AntigravityAcp).expect("direct");
        let mut core = Core::fresh(fixture_plan(), protocol, driver, Vec::new());
        core.begin(1);
        core.assign(100);
        core
    };
    let len = {
        let mut core = fresh();
        let body = core.checkpoint_body();
        BASE64
            .decode(&body.runtime.intents[0].bytes)
            .expect("b64")
            .len() as u64
    };

    let mut written = fresh();
    written.reconcile(&info(100 + len, 100 + len, StdinState::Open));
    assert!(written.delivered());

    let mut unaccepted = fresh();
    unaccepted.reconcile(&info(100, 100, StdinState::Open));
    assert_eq!(unaccepted.checkpoint_body().runtime.intents[0].start, None);
    assert!(
        unaccepted.assign(100),
        "sent again from the host's position"
    );

    let mut pending = fresh();
    pending.reconcile(&info(100 + len, 100, StdinState::Open));
    assert!(pending.has_inherited());
    pending.settle_inherited(&info(100 + len, 100 + len, StdinState::Open));
    assert!(pending.delivered());

    let mut lost = fresh();
    lost.reconcile(&info(100 + len, 100, StdinState::Closed));
    assert!(lost.delivered());
    assert!(lost.take_fresh().iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice { kind: NoticeKind::Warning, text } if text.contains("not delivered")
    )));
}

/// Why: a checkpoint must always fit the host's bound; a budget bug must
/// cost the oldest transcript, never the checkpoint.
///
/// Specified: a body over the budget encodes within it, keeping the newest
/// events and marking the drop.
#[test]
fn an_oversized_body_sheds_its_oldest_transcript() {
    let mut core = mid_turn_core();
    let mut body = core.checkpoint_body();
    let event = DirectAgentOutput::AssistantTextDelta {
        text: "x".repeat(120 * 1024),
    };
    body.runtime.transcript = (0..120).map(|_| event.clone()).collect();
    body.runtime
        .transcript
        .push(DirectAgentOutput::ThoughtDelta {
            text: "newest".to_string(),
        });
    let blob = encode(body);
    assert!(blob.len() <= CHECKPOINT_BUDGET);
    let restored = decode(&blob).expect("decodes");
    assert!(restored.earlier_omitted);
    assert_eq!(
        restored.transcript.last(),
        Some(&DirectAgentOutput::ThoughtDelta {
            text: "newest".to_string()
        })
    );
}

/// Why: format 2 exists so that a supervisor restart in the middle of a
/// `/clear` resumes it instead of losing it (R-AE47K); a clear's own state
/// must survive a checkpoint like any other. A header names the format its
/// body was written in, so format 1's must not pass a clear, which no
/// format-1 writer could have produced.
///
/// Specified: a core setting up a fresh conversation checkpoints in format
/// 2, and that blob decodes and restores to a core whose own checkpoint is
/// the same blob, still in the new conversation with the held prompt
/// waiting. Under format 1's header, that body, the body of a clear whose
/// `session/new` is still unwritten, and a body whose driver is idle but
/// whose record still holds that `session/new` are each refused as an
/// unreadable body, never as a newer format.
#[test]
fn a_clear_in_flight_restores_to_the_same_checkpoint() {
    let mut core = clearing_core(true);
    let blob = encode(core.checkpoint_body());
    assert_eq!(blob[..6], header(FORMAT_V2)[..], "written in format 2");
    let restored = decode(&blob).expect("decodes");
    let (driver, protocol) = restore_driver(
        AgentKind::AntigravityAcp,
        &restored.protocol,
        restored.driver.clone(),
    )
    .expect("driver");
    let mut again = Core::restore(restored, core.offset(), driver, protocol);
    assert_eq!(encode(again.checkpoint_body()), blob);
    let status = again.status();
    assert_eq!(status.conversation.as_deref(), Some("conv-2"));
    let DirectAgentOutput::Snapshot(snapshot) = again.snapshot() else {
        panic!("a snapshot")
    };
    assert_eq!(
        snapshot.queued_prompts.len(),
        1,
        "the prompt held through the clear"
    );

    let opening = encode(clearing_core(false).checkpoint_body());
    let mut idle_driver = body_of(&opening);
    idle_driver["driver"] = body_of(&encode(mid_turn_core().checkpoint_body()))["driver"].clone();
    for (what, v1) in [
        ("a clear setting up", blob_of(&body_of(&blob))),
        ("a clear opening", blob_of(&body_of(&opening))),
        ("a clear's message alone", blob_of(&idle_driver)),
    ] {
        let Err(refusal) = decode(&v1) else {
            panic!("{what}: format 1 holds no clear");
        };
        assert!(
            matches!(refusal, Unreadable::Body(_)),
            "{what}: {refusal:?}"
        );
        assert!(!refusal.is_newer_format(), "{what}");
    }
}

// ---- Hostile blobs ----------------------------------------------------------------------

fn body_of(blob: &[u8]) -> serde_json::Value {
    serde_json::from_slice(&blob[6..]).expect("format 1 body")
}

fn blob_of(body: &serde_json::Value) -> Vec<u8> {
    let mut blob = MAGIC.to_vec();
    blob.extend_from_slice(&FORMAT_V1.to_be_bytes());
    blob.extend_from_slice(&serde_json::to_vec(body).expect("encodes"));
    blob
}

/// One way to break a checkpoint body, applied to its JSON.
type Break = Box<dyn Fn(&mut serde_json::Value)>;

/// Why: a restored blob is untrusted (R-N3SAM, R-VTYRT, R-4QTDA); a blob
/// this build cannot read must be refused as unreadable, never half-read,
/// never a panic.
///
/// Specified: short, foreign, newer-format, non-object, unknown-field,
/// over-bound, overlapping and non-base64 blobs are each `Unreadable`; only
/// a format past 2 counts as a newer Farhelm's (format 0 is corruption).
#[test]
fn malformed_blobs_are_unreadable() {
    let good = encode(mid_turn_core().checkpoint_body());
    let good_body = body_of(&good);
    assert!(matches!(decode(b"FHD"), Err(Unreadable::Short(3))));
    assert!(matches!(decode(b"FHTS\x00\x01{}"), Err(Unreadable::Magic)));
    let mut newer = good.clone();
    newer[5] = 3;
    let Err(refusal) = decode(&newer) else {
        panic!("format 3 is unknown");
    };
    assert_eq!(refusal, Unreadable::Format(3));
    assert!(refusal.is_newer_format(), "format 3 is a newer writer's");
    let mut ancient = good.clone();
    ancient[5] = 0;
    let Err(refusal) = decode(&ancient) else {
        panic!("format 0 was never written");
    };
    assert!(!refusal.is_newer_format(), "format 0 is no newer writer's");
    assert!(matches!(
        decode(b"FHDA\x00\x01[]"),
        Err(Unreadable::Body(_))
    ));
    assert!(matches!(
        decode(&vec![0; agent_host::protocol::MAX_CHECKPOINT + 1]),
        Err(Unreadable::TooLarge { .. })
    ));

    let broken: Vec<(&str, Break)> = vec![
        ("unknown field", Box::new(|b| b["extra"] = json!(1))),
        (
            "unknown runtime field",
            Box::new(|b| b["runtime"]["extra"] = json!(1)),
        ),
        (
            "unknown plan field",
            Box::new(|b| b["plan"]["extra"] = json!(1)),
        ),
        (
            "missing driver",
            Box::new(|b| {
                b.as_object_mut().expect("object").remove("driver");
            }),
        ),
        (
            "bad base64",
            Box::new(|b| b["runtime"]["stdout_partial"] = json!("!!!")),
        ),
        (
            "too many events",
            Box::new(|b| {
                b["runtime"]["transcript"] = json!(vec![
                    json!({"t": "thought_delta", "text": ""});
                    TRANSCRIPT_EVENTS + 1
                ]);
            }),
        ),
        (
            "too many stderr lines",
            Box::new(|b| {
                b["runtime"]["stderr_tail"] = json!(vec!["x"; MAX_STDERR_TAIL + 1]);
            }),
        ),
        (
            "empty message",
            Box::new(|b| {
                b["runtime"]["intents"] = json!([{ "start": 0, "bytes": "", "kind": "prompt" }]);
            }),
        ),
        (
            "overlapping messages",
            Box::new(|b| {
                b["runtime"]["intents"] = json!([
                { "start": 10, "bytes": "YWJj", "kind": "prompt" },
                { "start": 11, "bytes": "YWJj", "kind": "prompt" } ]);
            }),
        ),
        (
            "overflowing position",
            Box::new(|b| {
                b["runtime"]["intents"] =
                    json!([{ "start": u64::MAX, "bytes": "YWJj", "kind": "prompt" }]);
            }),
        ),
        (
            "unknown message kind",
            Box::new(|b| {
                b["runtime"]["intents"] =
                    json!([{ "start": 0, "bytes": "YWJj", "kind": "telegram" }]);
            }),
        ),
    ];
    for (what, edit) in broken {
        let mut body = good_body.clone();
        edit(&mut body);
        assert!(decode(&blob_of(&body)).is_err(), "{what} was read");
    }
}

/// Why: the stream's own types change with the helm protocol, so a
/// restored transcript event this build cannot read must cost that event,
/// not the session; and an event that would break the stream's bounds must
/// never reach a viewer.
///
/// Specified: unreadable, invalid and snapshot events are replaced by one
/// warning notice per run of them; readable events around them are kept;
/// an oversized text event is split to the event bound.
#[test]
fn unreadable_events_become_one_notice_and_the_rest_are_kept() {
    let mut body = body_of(&encode(mid_turn_core().checkpoint_body()));
    // A snapshot that is valid on its own, so that it is the transcript's
    // rule against snapshots that turns it into a notice, not a decode error.
    let snapshot = json!({ "t": "snapshot", "phase": "starting", "run": "unknown", "meta": {} });
    let decoded: DirectAgentOutput =
        serde_json::from_value(snapshot.clone()).expect("the snapshot decodes on its own");
    decoded
        .validate()
        .expect("the snapshot is valid on its own");
    body["runtime"]["transcript"] = json!([
        { "t": "assistant_text_delta", "text": "kept" },
        { "t": "from_the_future", "x": 1 },
        { "t": "tool_call_started", "id": "", "kind": "edit", "title": "empty id is invalid" },
        snapshot,
        { "t": "thought_delta", "text": "also kept" },
        { "t": "assistant_text_delta", "text": "y".repeat(3 * MAX_EVENT_BYTES) },
    ]);
    let restored = decode(&blob_of(&body)).expect("decodes");
    assert_eq!(
        restored.transcript[0],
        DirectAgentOutput::AssistantTextDelta {
            text: "kept".to_string()
        }
    );
    assert!(matches!(
        &restored.transcript[1],
        DirectAgentOutput::Notice {
            kind: NoticeKind::Warning,
            ..
        }
    ));
    assert_eq!(
        restored.transcript[2],
        DirectAgentOutput::ThoughtDelta {
            text: "also kept".to_string()
        }
    );
    assert!(restored.transcript.len() > 4, "the long event was split");
    for event in &restored.transcript {
        assert!(encoded_len(event) <= MAX_EVENT_BYTES);
        event.validate().expect("valid");
    }
}

/// Why: a driver state is untrusted too; its lists must stay within the
/// bounds the driver keeps, and what it would show a viewer must validate.
///
/// Specified: too many pending requests, or a pending permission request
/// with an invalid id, makes the checkpoint unreadable; a checkpoint for
/// another protocol, or for a kind that runs in a terminal, is refused.
#[test]
fn a_hostile_driver_state_is_refused() {
    let good = body_of(&encode(mid_turn_core().checkpoint_body()));
    let mut too_many = good["driver"].clone();
    too_many["queued"] = json!(vec![json!({ "text": "x", "attachments": [] }); 1000]);
    assert!(restore_driver(AgentKind::AntigravityAcp, "acp", too_many).is_err());
    let mut bad_request = good["driver"].clone();
    bad_request["permissions"][0]["request_id"] = json!("");
    assert!(restore_driver(AgentKind::AntigravityAcp, "acp", bad_request).is_err());
    assert!(
        restore_driver(
            AgentKind::AntigravityAcp,
            "codex-app-server",
            good["driver"].clone()
        )
        .is_err()
    );
    assert!(restore_driver(AgentKind::Claude, "acp", good["driver"].clone()).is_err());
}

/// Why: whatever a host hands back, decoding must end in a result, not a
/// panic or an unbounded allocation: the restore runs on the blocking pool
/// of the supervisor that every session shares.
///
/// Specified: every single-byte corruption and every truncation of a real
/// blob decodes to `Ok` or `Err` (deterministic, no randomness).
#[test]
fn corrupted_and_truncated_blobs_never_panic() {
    let good = encode(mid_turn_core().checkpoint_body());
    let step = (good.len() / 512).max(1);
    for at in (0..good.len()).step_by(step) {
        for value in [0u8, b'"', b'{', b'}', b'9', 0xff] {
            let mut bad = good.clone();
            bad[at] = value;
            let _ = decode(&bad);
        }
        let _ = decode(&good[..at]);
    }
    // Deep nesting is refused by the parser's recursion limit, not by the
    // stack.
    let mut deep = MAGIC.to_vec();
    deep.extend_from_slice(&FORMAT_V1.to_be_bytes());
    deep.extend_from_slice(b"{\"plan\":");
    deep.extend(std::iter::repeat_n(b'[', 100_000));
    assert!(decode(&deep).is_err());
}
