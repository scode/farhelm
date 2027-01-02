//! Checkpoint format tests: the golden blobs of every format, which every
//! later build must read (R-AE47K), the format this build writes, and
//! blobs a hostile or broken host could hand back (R-HADPJ).

use std::path::PathBuf;

use agent_host::protocol::{Info, InputOutcome, StdinState, Stream};
use farhelm_proto::AgentKind;
use farhelm_proto::direct_agent::{
    AnsweredField, CUT_DIFF_TEXT, ContextUsage, DIRECT_AGENT_MAX_LIST, DirectAgentInput,
    DirectAgentOutput, NoticeKind, PromptRecording, QuestionField, QuestionFieldKind,
    QuestionOption, QuestionOutcome, QuestionValue, ToolBody,
};
use serde_json::json;

use super::*;
use crate::direct_agent::acp::tests::stop;
use crate::direct_agent::runtime::Core;
use crate::direct_agent::transcript::MAX_KEPT_LIST;
use crate::direct_agent::{fixture_driver, initial_checkpoint, restore_driver, take_back};

// ---- Scripted states -------------------------------------------------------------

/// The launch selectors used by the fixtures before any explicit switch.
pub(crate) fn fixture_plan() -> LaunchPlan {
    LaunchPlan {
        cwd: "/home/user/project".to_string(),
        conversation: Some("conv-1".to_string()),
        model: Some("pro".to_string()),
        effort: Some("high".to_string()),
        exact_config_overrides: false,
        guarded_reviewer: None,
        guarded: true,
        synthetic_prompt: false,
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

/// Finish the half line of stdout that [`mid_turn_core`] and every golden
/// mid-turn checkpoint end in, as an update Farhelm has no use for, so a test
/// can feed whole lines after it.
///
/// NOTE: A bare newline would not do. It would leave a damaged message cut
/// before its payload, which counts as lost output: the waiting request is
/// withdrawn, the running calls end and the turn becomes uncertain (R-2G0T3).
fn finish_half_line(core: &mut Core, now: u64) {
    core.take_fresh();
    stdout(
        core,
        b"ate\",\"params\":{\"sessionId\":\"conv-1\",\"update\":\
          {\"sessionUpdate\":\"session_info_update\"}}}\n",
        now,
    );
    let fresh = core.take_fresh();
    assert!(
        fresh.is_empty(),
        "premise: the finished line says nothing: {fresh:?}"
    );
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

/// The checkpoint fixtures open in `default` and confirm `auto` before
/// sending work. Each reply replaces the whole menu. Keeping `flash`
/// current and `pro` available lets `clearing_core` and the runtime tests
/// observe a separate model switch after Guarded.
pub(in crate::direct_agent) fn fixture_options(mode: &str) -> serde_json::Value {
    json!([
        { "id": "mode", "name": "Mode", "type": "select", "currentValue": mode,
          "options": [ { "value": "default", "name": "Default" }, { "value": "auto", "name": "Auto" } ] },
        { "id": "model", "name": "Model", "type": "select", "category": "model", "currentValue": "flash",
          "options": [ { "value": "flash", "name": "Flash" }, { "value": "pro", "name": "Pro" } ] }
    ])
}

/// A core part way through a turn, holding something of every kind of
/// state a checkpoint carries: a resumed conversation, Guarded's mode, a
/// streamed reply, a tool call with a diff, a plan, a pending permission
/// request, a queued prompt, a message given a position and not yet
/// written, half a line of stdout and some stderr.
pub(crate) fn mid_turn_core() -> Core {
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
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
            item_id: "prior".into(),
            revision: 1,
            replace: false,
            observed_at_ms: None,
            text: "carried from the previous run".to_string(),
        }],
    );
    stderr(&mut core, b"Preparing checkout\n", 1_000);
    core.begin(1_000);
    core.assign(0);
    // initialize (0), resume (1), Guarded (2), then the turn (3).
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
            "configOptions": fixture_options("default") } })),
        1_002,
    );
    stdout(
        &mut core,
        &line(json!({ "jsonrpc": "2.0", "id": 2, "result": {
            "configOptions": fixture_options("auto") } })),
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
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "add a test\ntranscribe".to_string(),
            attachments: vec![
                "/tmp/uploads/screenshot.png".to_string(),
                "/tmp/uploads/first.wav".to_string(),
            ],
            recordings: vec![PromptRecording {
                attachment: 1,
                duration_ms: 6_000,
                instruction: Some(11..21),
            }],
            prompt_id: "prompt-1".to_string(),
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
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "then run the tests".to_string(),
            attachments: vec!["/tmp/uploads/second.wav".to_string()],
            recordings: vec![PromptRecording {
                attachment: 0,
                duration_ms: 8_000,
                instruction: Some(0..18),
            }],
            prompt_id: "prompt-2".to_string(),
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
/// turn. The old conversation owns the transcript through both steps.
///
/// The launch is Guarded with model `pro` and an initial prompt, answered
/// in conversation `conv-1` and done. With `configuring` false, the clear's
/// `session/new` is out, given a position and not yet written (the
/// driver's clearing phase and its `new_conversation` request, and an
/// intent of the `new_conversation` kind). With `configuring` true, the
/// agent has named the candidate `conv-2`, the
/// switch to Guarded's `auto` is out and unwritten, the step carrying the
/// model `pro` waits behind it (resolved only when due), and a prompt
/// delivered by another agent waits for whichever conversation survives.
///
/// The golden checkpoints are encoded from this core, so its messages, IDs
/// and positions must not change.
pub(crate) fn clearing_core(configuring: bool) -> Core {
    clearing_core_of(true, configuring)
}

/// [`clearing_core`] for a launch that is Guarded only if `guarded`. A
/// launch that is not has no mode switch, at the start or in the clear: with
/// `configuring` true, the step that is out and unwritten is the one
/// carrying the model `pro`, with nothing behind it.
pub(crate) fn clearing_core_of(guarded: bool, configuring: bool) -> Core {
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            conversation: None,
            effort: None,
            guarded,
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    );
    core.begin(1_000);
    // initialize (0), session/new (1), Guarded (2), the model (3), the
    // initial prompt (4). Without Guarded, each later ID is one lower.
    let model_id = if guarded { 3 } else { 2 };
    let guarded_reply = guarded.then(|| {
        json!({ "jsonrpc": "2.0", "id": 2, "result": { "configOptions": fixture_options("auto") } })
    });
    for (message, at) in [
        json!({ "jsonrpc": "2.0", "id": 0, "result": { "protocolVersion": 1,
            "agentCapabilities": { "loadSession": true,
                                   "sessionCapabilities": { "resume": {} } } } }),
        json!({ "jsonrpc": "2.0", "id": 1, "result": { "sessionId": "conv-1",
            "configOptions": fixture_options("default") } }),
    ]
    .into_iter()
    .chain(guarded_reply)
    .chain([
        json!({ "jsonrpc": "2.0", "id": model_id, "result": {} }),
        json!({ "jsonrpc": "2.0", "method": "session/update", "params": { "sessionId": "conv-1",
            "update": { "sessionUpdate": "agent_message_chunk",
                        "content": { "type": "text", "text": "I fixed the build." } } } }),
        json!({ "jsonrpc": "2.0", "id": model_id + 1, "result": { "stopReason": "end_turn" } }),
    ])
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
                json!({ "jsonrpc": "2.0", "id": model_id + 2, "result": { "sessionId": "conv-2",
                "configOptions": fixture_options("default") } }),
            ),
            1_011,
        );
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "after the clear".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
            1_012,
        )
        .expect("held until the clear finishes");
        core.assign(8_192);
    }
    core.take_fresh();
    core
}

// ---- Golden fixtures ----------------------------------------------------------------

/// Where format `format`'s golden fixtures are: each format's
/// own directory, which a later format never writes into.
fn golden_dir(format: u16) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/direct-agent-checkpoint")
        .join(format!("v{format}"))
}

/// The four states common to every format, as this build writes them.
fn base_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        (
            "initial",
            initial_checkpoint(
                AgentKind::AntigravityAcp,
                None,
                fixture_plan(),
                Vec::new(),
                crate::direct_agent::TEST_RUN_TAG,
            )
            .expect("a direct kind"),
        ),
        (
            "restart-carried",
            initial_checkpoint(
                AgentKind::AntigravityAcp,
                None,
                LaunchPlan {
                    initial_prompt: None,
                    ..fixture_plan()
                },
                vec![
                    DirectAgentOutput::UserPrompt {
                        synthetic: false,
                        text: "earlier prompt".to_string(),
                        attachments: Vec::new(),
                        recordings: Vec::new(),
                        prompt_id: None,
                    },
                    DirectAgentOutput::AssistantTextDelta {
                        item_id: "prior".into(),
                        revision: 1,
                        replace: false,
                        observed_at_ms: None,
                        text: "earlier reply".to_string(),
                    },
                    DirectAgentOutput::Exited {
                        code: Some(0),
                        signal: None,
                    },
                ],
                crate::direct_agent::TEST_RUN_TAG,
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
                None,
                LaunchPlan {
                    initial_prompt: None,
                    restart: true,
                    ..fixture_plan()
                },
                vec![DirectAgentOutput::UserPrompt {
                    synthetic: false,
                    text: "earlier prompt".to_string(),
                    attachments: Vec::new(),
                    recordings: Vec::new(),
                    prompt_id: None,
                }],
                crate::direct_agent::TEST_RUN_TAG,
            )
            .expect("a direct kind"),
        ),
    ]
}

/// The same two points in an ACP clear have been pinned since format 2.
/// From format 20 on, both still have the old conversation.
fn clear_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        (
            "clear-opening",
            encode(clearing_core(false).checkpoint_body()),
        ),
        ("clear-configuring", configuring_fixture(false)),
    ]
}

/// A Restart carrying an exact model ID, followed by an explicit switch.
/// Keeping distinct choices in the plan and driver catches an adoption
/// that reverts the switch to what the run started with.
fn switched_fixture() -> Vec<u8> {
    choice_fixture(ChoicePoint::Accepted)
}

/// Stop on either side of the reply. The pending cases pin the flags
/// needed to interpret the answer after adoption.
enum ChoicePoint {
    Pending,
    Accepted,
    Fallback,
}

/// The fallback case starts with a model the agent no longer offers.
/// The effort is still available, so setup must wait for its answer.
fn choice_fixture(point: ChoicePoint) -> Vec<u8> {
    let fallback = matches!(point, ChoicePoint::Fallback);
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            restart: true,
            exact_config_overrides: true,
            model: Some(if fallback { "retired" } else { "pro" }.into()),
            effort: fallback.then(|| "high".into()),
            guarded: false,
            initial_prompt: None,
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    );
    core.begin(1);
    stdout(
        &mut core,
        &line(json!({"jsonrpc":"2.0", "id":0, "result":{
            "agentCapabilities":{"sessionCapabilities":{"resume":{}}}
        }})),
        2,
    );
    let mut options = vec![json!({"id":"model","name":"Model","category":"model",
        "currentValue":"pro","options":[{"value":"pro","name":"Pro"},{"value":"flash","name":"Flash"}]})];
    if fallback {
        options.push(json!({"id":"thinking","name":"Thinking","category":"thought_level",
            "currentValue":"low","options":[{"value":"low","name":"Low"},{"value":"high","name":"High"}]}));
    }
    stdout(
        &mut core,
        &line(json!({"jsonrpc":"2.0", "id":1, "result":{"configOptions":options}})),
        3,
    );
    if !fallback {
        core.on_input(
            DirectAgentInput::SetConfigOption {
                option_id: "model".into(),
                value: "flash".into(),
            },
            4,
        )
        .expect("the restarted conversation offers Flash");
    }
    if matches!(point, ChoicePoint::Accepted) {
        stdout(
            &mut core,
            &line(json!({"jsonrpc":"2.0","id":2,"result":{}})),
            5,
        );
    }
    // No outstanding input. In particular the version-dependent
    // initialize message must stay out of the golden.
    core.assign(0);
    while let Some((start, bytes)) = core.next_unsent() {
        core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
    }
    let body = core.checkpoint_body();
    match point {
        ChoicePoint::Accepted => assert_eq!(body.driver["persisted_overrides"]["model"], "flash"),
        ChoicePoint::Pending => assert_eq!(
            body.driver["requests"][0]["call"]["explicit_override"],
            true
        ),
        ChoicePoint::Fallback => assert_eq!(body.driver["config_fallback"], true),
    }
    encode(body)
}

/// The state format 7 added: a turn whose agent went on after some of its
/// output was lost. Call `t1` was running at the loss and is reported
/// cancelled, call `t2` started after it, and a permission request about
/// `t2` waits.
fn after_gap_fixture() -> Vec<u8> {
    let mut core = turn_core();
    // As in `clearing_core`, the version-dependent initialize message must
    // stay out of the golden.
    core.assign(0);
    while let Some((start, bytes)) = core.next_unsent() {
        core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
    }
    let start = |id: &str, title: &str| {
        line(json!({ "jsonrpc": "2.0", "method": "session/update",
            "params": { "sessionId": "s1", "update": {
                "sessionUpdate": "tool_call", "toolCallId": id, "title": title,
                "kind": "execute", "status": "in_progress" } } }))
    };
    stdout(&mut core, &start("t1", "git status"), 5);
    let offset = core.offset();
    core.on_gap(offset, offset + 100, 6);
    stdout(&mut core, &start("t2", "cargo test"), 7);
    stdout(
        &mut core,
        &line(
            json!({ "jsonrpc": "2.0", "id": "perm-1", "method": "session/request_permission",
            "params": { "sessionId": "s1", "toolCall": { "toolCallId": "t2" },
                "options": [ { "optionId": "allow-once", "name": "Allow", "kind": "allow_once" },
                             { "optionId": "reject-once", "name": "Reject", "kind": "reject_once" } ] } }),
        ),
        8,
    );
    let body = core.checkpoint_body();
    assert_eq!(body.driver["tool_state_lost"], "gap");
    assert_eq!(body.driver["turn"]["uncertain"], true);
    assert_eq!(body.driver["permissions"].as_array().map(Vec::len), Some(1));
    encode(body)
}

/// The stream ID of the `number`th form a fixture's run showed.
fn question_id(number: u64) -> String {
    format!("q{:016x}-{number}", crate::direct_agent::TEST_RUN_TAG)
}

/// [`turn_core`]'s turn as a checkpoint body, on a connection that has shown
/// `asked` forms, with every message written.
fn asking_body(asked: u64) -> serde_json::Value {
    let mut core = turn_core();
    // As in `clearing_core`, the version-dependent initialize message must
    // stay out of the golden.
    core.assign(0);
    while let Some((start, bytes)) = core.next_unsent() {
        core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
    }
    let mut body = body_of(&encode(core.checkpoint_body()));
    body["driver"]["next_question"] = json!(asked);
    body
}

/// The state format 8 added: two forms waiting beside a permission request,
/// all in one turn, after an earlier form was declined. The first asks for
/// every kind of field with every constraint and default, belongs to call
/// `t1` and has a string ID; the second is the least a form can be and has a
/// number for an ID.
///
/// The forms are put into the state by hand: the fixture is about what a
/// saved form looks like, and how one is read from the agent has its own
/// tests. The driver adopts that state and writes the fixture from it, so
/// the encoding is still its own.
fn questions_fixture() -> Vec<u8> {
    let mut core = adopted(&blob_of(&asking_body(3)));
    stdout(
        &mut core,
        &line(json!({ "jsonrpc": "2.0", "method": "session/update",
            "params": { "sessionId": "s1", "update": {
                "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Ask the user",
                "kind": "other", "status": "in_progress" } } })),
        5,
    );
    let mut body = body_of(&encode(core.checkpoint_body()));
    let call = body["driver"]["calls"][0]["id"].clone();
    let choices = json!([
        { "id": "o1", "value": "csv-v2", "label": "CSV", "description": "Opens in spreadsheets." },
        { "id": "o2", "value": "", "label": "None" }
    ]);
    let field = |id: &str, key: &str, title: &str, required: bool, kind: serde_json::Value| {
        json!({ "id": id, "key": key, "title": title, "description": format!("About {title}"),
                "required": required, "kind": kind })
    };
    body["driver"]["questions"] = json!([
        {
            "rpc_id": "ask-1", "request_id": question_id(1), "turn": body["driver"]["turn"]["turn"],
            "tool_call": call, "message": "How should the export work?", "title": "Export",
            "description": "Used for the reports page.",
            "fields": [
                field("f1", "file_format", "Format", true,
                      json!({ "t": "choice", "options": choices, "default": "o1" })),
                field("f2", "extra", "Extras", false,
                      json!({ "t": "multi_choice", "options": choices, "min_items": 1,
                              "max_items": 2, "default": ["o2"] })),
                field("f3", "contact", "Contact", false,
                      json!({ "t": "text", "min_length": 3, "max_length": 40, "format": "email",
                              "default": "a@b.example" })),
                field("f4", "compress", "Compress", false, json!({ "t": "boolean", "default": false })),
                field("f5", "limit", "Row limit", false,
                      json!({ "t": "integer", "minimum": -1, "maximum": 9_007_199_254_740_993_i64,
                              "default": 0 })),
                field("f6", "scale", "Scale", false,
                      json!({ "t": "number", "minimum": 0.5, "maximum": 5.0, "default": 1.25 })),
            ],
            "requested_at_ms": 7
        },
        {
            "rpc_id": 42, "request_id": question_id(2), "turn": body["driver"]["turn"]["turn"],
            "message": "Anything else?",
            "fields": [{ "id": "f1", "key": "more", "title": "more", "required": false,
                         "kind": { "t": "text" } }]
        }
    ]);
    body["runtime"]["transcript"]
        .as_array_mut()
        .expect("a transcript")
        .push(json!(DirectAgentOutput::QuestionResolved {
            request_id: question_id(0),
            message: "Start with the tests?".to_string(),
            outcome: QuestionOutcome::Declined,
            tool_call: None,
            resolved_at_ms: Some(6),
        }));
    let mut core = adopted(&blob_of(&body));
    stdout(
        &mut core,
        &line(
            json!({ "jsonrpc": "2.0", "id": "perm-1", "method": "session/request_permission",
            "params": { "sessionId": "s1", "toolCall": { "toolCallId": "t2", "title": "cargo test" },
                "options": [ { "optionId": "allow-once", "name": "Allow", "kind": "allow_once" },
                             { "optionId": "reject-once", "name": "Reject", "kind": "reject_once" } ] } }),
        ),
        8,
    );
    let body = core.checkpoint_body();
    assert_eq!(body.driver["questions"].as_array().map(Vec::len), Some(2));
    assert_eq!(body.driver["permissions"].as_array().map(Vec::len), Some(1));
    encode(body)
}

/// The other state only format 8 holds: the user answered a form and the
/// supervisor went away before the agent's host took the answer.
fn question_answer_fixture() -> Vec<u8> {
    let mut body = asking_body(1);
    let field = QuestionField {
        id: "f1".to_string(),
        title: "Format".to_string(),
        description: None,
        required: true,
        kind: QuestionFieldKind::Choice {
            other: false,
            options: vec![QuestionOption {
                id: "o1".to_string(),
                label: "CSV".to_string(),
                description: None,
            }],
            default: None,
        },
    };
    body["runtime"]["transcript"]
        .as_array_mut()
        .expect("a transcript")
        .push(json!(DirectAgentOutput::QuestionResolved {
            request_id: question_id(0),
            message: "Which format?".to_string(),
            outcome: QuestionOutcome::Answered {
                title: None,
                description: None,
                fields: vec![AnsweredField {
                    field,
                    value: Some(QuestionValue::Choice {
                        option: "o1".to_string(),
                    }),
                }],
            },
            tool_call: None,
            resolved_at_ms: Some(6),
        }));
    let answer = line(json!({ "jsonrpc": "2.0", "id": "ask-1",
        "result": { "action": "accept", "content": { "file_format": "csv-v2" } } }));
    body["runtime"]["intents"] = json!([
        { "start": null, "bytes": BASE64.encode(answer), "kind": "question_response" }
    ]);
    let body = adopted(&blob_of(&body)).checkpoint_body();
    assert_eq!(
        body.runtime.intents[0].kind,
        OutboundKind::QuestionResponse,
        "premise: still unsent"
    );
    encode(body)
}

/// Format 7's fixture that pins a waiting prompt's ID in the frozen driver
/// encoding: the `mid-turn` state again, whose sent prompt has an ID too,
/// in the stream's own encoding. Format 7 gained the ID after its other
/// goldens were written and before any release wrote it, so it is a fixture
/// beside them. From format 8 on `mid-turn` itself has the IDs.
const PROMPT_IDS: &str = "prompt-ids";

/// Two written prompts, with the earlier request still unanswered
/// even though the turn ended locally. Include a previous run's loss
/// to pin the list's own encoding independently of transcript events.
fn split_fixture() -> Vec<u8> {
    use crate::direct_agent::prompts::{After, PromptState, Undelivered};
    let mut core = turn_core();
    core.on_input(crate::direct_agent::acp::tests::prompt("also this"), 5)
        .unwrap();
    core.assign(0);
    while let Some((start, bytes)) = core.next_unsent() {
        core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
    }
    let mut body = core.checkpoint_body();
    assert_eq!(body.runtime.record.unread(), 2);
    assert_eq!(body.driver["prompt_requests"][1]["split"], 2);
    let mut record = PromptRecord::new(body.runtime.record.ledger.clone());
    record.accept("lost".into(), 0);
    record.change("lost", PromptState::Undelivered, 0);
    record.accepted += body.runtime.record.accepted;
    record.entries.append(&mut body.runtime.record.entries);
    body.runtime.record = record;
    body.runtime.undelivered.0.push(Undelivered {
        prompt_id: "lost".into(),
        synthetic: false,
        text: Some("edit this".into()),
        attachments: vec!["/uploads/notes".into()],
        missing_files: 0,
        uncertain: false,
        after: After::First,
    });
    encode(body)
}

/// Two steers Codex took while the turn's command ran. It added the first
/// to the conversation and still holds the second. A third is written and
/// unanswered, and a fourth prompt waits for a turn of its own. So the blob
/// has a prompt in each place a Codex prompt can be in format 18.
pub(crate) fn codex_steers() -> Core {
    let mut core = codex_turn();
    let send = |core: &mut Core, id: &str, steer: bool, at: u64| {
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: if steer {
                    farhelm_proto::direct_agent::PromptIntent::Default
                } else {
                    farhelm_proto::direct_agent::PromptIntent::Queue
                },
                steer_turn: steer.then_some(1),
                synthetic: false,
                text: format!("message {id}"),
                attachments: vec![format!("/uploads/{id}")],
                recordings: vec![],
                prompt_id: id.into(),
            },
            at,
        )
        .expect("the turn takes messages");
    };
    for (id, at) in [("read", 1200), ("accepted", 1300)] {
        send(&mut core, id, true, at);
        let rpc = write_one(&mut core);
        assert_eq!(rpc["method"], "turn/steer");
        stdout(
            &mut core,
            &line(json!({"id":rpc["id"],"result":{"turnId":"first"}})),
            at + 50,
        );
        if id == "read" {
            stdout(
                &mut core,
                &line(json!({"method":"item/started","params":{
                    "threadId":rpc["params"]["threadId"],"turnId":"first",
                    "item":{"type":"userMessage","id":"u1","content":[],
                        "clientId":rpc["params"]["clientUserMessageId"]}}})),
                at + 60,
            );
        }
    }
    send(&mut core, "sent", true, 1400);
    assert_eq!(write_one(&mut core)["method"], "turn/steer");
    send(&mut core, "queued", false, 1500);
    let body = core.checkpoint_body();
    assert_eq!(
        body.driver["input"]["accepted"].as_array().unwrap().len(),
        1
    );
    core
}

/// Record Guarded's confirmation while the model is still outstanding.
/// In the second case the agent kept a different asking mode, then
/// contradicted it in a notification. The adopter owes both a warning
/// and another request, even if the model reply says nothing about mode.
fn configuring_fixture(doubt: bool) -> Vec<u8> {
    let mut core = clearing_core(true);
    let (start, bytes) = core.next_unsent().unwrap();
    let mode: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(mode["params"]["value"], "auto");
    core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
    let confirmed = if doubt { "default" } else { "auto" };
    stdout(
        &mut core,
        &line(json!({"id":mode["id"],"result":{"configOptions":fixture_options(confirmed)}})),
        1_013,
    );
    assert!(core.assign(12_288));
    let model: Value = serde_json::from_slice(&core.next_unsent().unwrap().1).unwrap();
    assert_eq!(model["id"], 7);
    assert_eq!(model["params"]["configId"], "model");
    if doubt {
        let mut options = fixture_options("accept-edits");
        options[0]["options"][0] = json!({"value":"accept-edits","name":"Accept edits"});
        for update in [
            json!({"sessionUpdate":"config_option_update","configOptions":options}),
            json!({"sessionUpdate":"available_commands_update",
                "availableCommands":[{"name":"review","description":"Review"}]}),
            json!({"sessionUpdate":"tool_call","toolCallId":"hook","title":"Hook","status":"completed"}),
        ] {
            stdout(
                &mut core,
                &line(json!({"method":"session/update",
                "params":{"sessionId":"conv-2","update":update}})),
                1_014,
            );
        }
    }
    let body = core.checkpoint_body();
    let candidate = &body.driver["clear"]["candidate"];
    assert_eq!(candidate["confirmed_mode"], confirmed);
    if doubt {
        assert_eq!(candidate["doubt"], true);
        assert!(candidate["update"].is_object());
        assert_eq!(candidate["tool_state_lost"], "clear_setup");
        assert_eq!(candidate["commands"].as_array().unwrap().len(), 1);
        assert!(!candidate["warnings"].as_array().unwrap().is_empty());
    }
    encode(body)
}

/// Format 19's two clears straddle the old switch. Adopting the actual
/// bytes keeps these distinct even after a second supervisor takes over.
fn legacy_clear(name: &str) -> Vec<u8> {
    std::fs::read(golden_dir(FORMAT_V19).join(format!("{name}.blob"))).unwrap()
}

/// Format 22 added the Claude adapter that takes prompts mid-turn. Pin it
/// with prompts on both sides of their read: a turn keeps the IDs of those
/// Claude has read, and the only copy of those it hasn't.
fn written_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    let mut fixtures = format_twenty_one_fixtures();
    let [ready, compact] = crate::direct_agent::claude::tests::compact_fixtures(5);
    fixtures.push(("claude-v5-ready", ready));
    fixtures.push(("claude-v5-compact", compact));
    fixtures.push((
        "claude-steered",
        crate::direct_agent::claude::tests::steered_fixture(),
    ));
    fixtures
}

/// Format 21 names the prompts that share a message. Pin one unwritten
/// message of each driver, since each keeps the list in its own state too.
/// It also says when a turn holds back what waits behind it.
fn format_twenty_one_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    let mut fixtures = format_twenty_fixtures();
    fixtures.push(("together", encode(prompts_together().checkpoint_body())));
    fixtures.push((
        "command-waiting",
        encode(command_waiting().checkpoint_body()),
    ));
    fixtures.push((
        "codex-together",
        encode(codex_prompts_together().checkpoint_body()),
    ));
    fixtures.push((
        "claude-together",
        crate::direct_agent::claude::tests::together_fixture(),
    ));
    fixtures
}

/// The prompts waiting behind Antigravity's permission request go out
/// with the answer to it, and split the turn once.
fn prompts_together() -> Core {
    let mut core = answered_with("and commit", &["/tmp/uploads/third.png"]);
    assert_eq!(joined(&mut core), ["prompt-3"]);
    core
}

/// The first waiting prompt goes with the answer. The command behind it has
/// to go by itself, so it waits for the turn that the first one opened.
fn command_waiting() -> Core {
    let core = answered_with("/review lib.rs", &[]);
    assert_eq!(snapshot_of(&core).queued_prompts.len(), 1);
    core
}

/// [`mid_turn_core`] with one more waiting prompt, once the user has answered
/// the permission request.
fn answered_with(text: &str, attachments: &[&str]) -> Core {
    let mut core = mid_turn_core();
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: text.into(),
            attachments: attachments.iter().map(|path| path.to_string()).collect(),
            recordings: vec![],
            prompt_id: "prompt-3".into(),
        },
        1_010,
    )
    .expect("queued");
    let request = snapshot_of(&core).pending_permissions[0].clone();
    core.on_input(
        DirectAgentInput::RespondPermission {
            request_id: request.request_id,
            option_id: request.options[0].id.clone(),
        },
        1_011,
    )
    .expect("answered");
    core.take_fresh();
    core
}

/// Two messages queued during a Codex turn start the next one together
/// with the prompt [`codex_start`] left waiting.
pub(crate) fn codex_prompts_together() -> Core {
    let mut core = codex_turn();
    for id in ["one", "two"] {
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: farhelm_proto::direct_agent::PromptIntent::Queue,
                steer_turn: None,
                synthetic: false,
                text: format!("message {id}"),
                attachments: vec![format!("/uploads/{id}")],
                recordings: vec![],
                prompt_id: id.into(),
            },
            1_200,
        )
        .expect("queued");
    }
    stdout(
        &mut core,
        &line(json!({"method":"turn/completed","params":{
            "threadId":"019435b7-ae5c-7be2-b081-dc2e37731aa7",
            "turn":{"id":"first","status":"completed","items":[]}}})),
        1_300,
    );
    assert_eq!(joined(&mut core), ["one", "two"]);
    core.take_fresh();
    core
}

/// The later prompts of the one unwritten message that carries several.
fn joined(core: &mut Core) -> Vec<String> {
    let intents = core.checkpoint_body().runtime.intents;
    let mut lists = intents.into_iter().map(|i| i.joined);
    let joined = lists.find(|j| !j.is_empty()).expect("a shared message");
    assert!(lists.all(|j| j.is_empty()));
    joined
}

/// Format 20 keeps a clear apart from the conversation it would replace.
/// Pin conversions as well as clears this build can start itself.
fn format_twenty_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    let mut fixtures = format_nineteen_fixtures();
    fixtures.push(("clear-doubt", configuring_fixture(true)));
    for (old, new) in [
        ("clear-opening", "clear-converted"),
        ("clear-configuring", "clear-switched"),
    ] {
        fixtures.push((new, encode(adopted(&legacy_clear(old)).checkpoint_body())));
    }
    fixtures
}

/// Format 19 added the Claude adapter that reports effort.
fn format_nineteen_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    let mut fixtures = format_eighteen_fixtures();
    let [ready, compact] = crate::direct_agent::claude::tests::compact_fixtures(4);
    fixtures.push(("claude-v4-ready", ready));
    fixtures.push(("claude-v4-compact", compact));
    fixtures
}

/// Format 18 keeps what a waiting prompt waits for. It predates the
/// Claude adapter that reports an effort.
fn format_eighteen_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    let mut fixtures = format_seventeen_fixtures();
    fixtures.push(("codex-steers", encode(codex_steers().checkpoint_body())));
    let [ready, compact] = crate::direct_agent::claude::tests::compact_fixtures(3);
    fixtures.push(("claude-v3-ready", ready));
    fixtures.push(("claude-v3-compact", compact));
    fixtures
}

/// The candidate and the published estimate occupy different fields.
/// Pin both sides of the item and turn completion in format 17.
fn format_seventeen_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    let mut fixtures = format_sixteen_fixtures();
    let mut core = codex_compact_staged();
    // These frozen checkpoints predate activity sampling for manual work.
    // Recreate the saved clock on both sides of completion. The runtime
    // tests exercise the live clock and replay directly from this blob.
    let mut staged = core.checkpoint_body();
    staged.runtime.last_activity_ms = 0;
    fixtures.push(("codex-compact-staged", encode(staged)));
    stdout(&mut core, codex_compact_tail().as_bytes(), 1200);
    let reading = snapshot_of(&core).meta.context.expect("published estimate");
    assert_eq!(
        reading.source,
        farhelm_proto::direct_agent::ContextSource::CodexEstimate
    );
    let mut completed = core.checkpoint_body();
    completed.runtime.last_activity_ms = 0;
    fixtures.push(("codex-compact-completed", encode(completed)));
    let [ready, compact] = crate::direct_agent::claude::tests::compact_fixtures(2);
    fixtures.push(("claude-v2-ready", ready));
    fixtures.push(("claude-v2-compact", compact));
    fixtures
}

/// Format 16 predates the manual compact operation.
fn format_sixteen_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    let mut fixtures = format_fifteen_fixtures();
    // Once the host has accepted an opening request the next supervisor
    // owes only its reply. Pin both sides of the change in direction.
    let mut core = adopted(&cold_restart());
    assert!(core.begin(1));
    assert_eq!(write_one(&mut core)["method"], "initialize");
    offer_resume_and_load(&mut core);
    let load = write_one(&mut core);
    assert_eq!(load["method"], "session/load");
    assert_eq!(load["params"]["sessionId"], "conv-1");
    fixtures.push(("restart-loading", encode(core.checkpoint_body())));
    stdout(
        &mut core,
        &line(json!({"jsonrpc":"2.0","id":load["id"],
            "error":{"code":-32000,"message":"cannot replay"}})),
        3,
    );
    let resume = write_one(&mut core);
    assert_eq!(resume["method"], "session/resume");
    assert_eq!(resume["params"]["sessionId"], "conv-1");
    fixtures.push(("restart-resuming", encode(core.checkpoint_body())));
    fixtures
}

/// A Restart after a reboot still has the conversation ID, even though
/// no earlier messages survived locally. Use the launch path that makes
/// the opening decision before the first supervisor adopts the host.
fn cold_restart() -> Vec<u8> {
    initial_checkpoint(
        AgentKind::AntigravityAcp,
        None,
        LaunchPlan {
            initial_prompt: None,
            restart: true,
            ..fixture_plan()
        },
        Vec::new(),
        crate::direct_agent::TEST_RUN_TAG,
    )
    .expect("a direct kind")
}

/// With both methods available the first request identifies the policy
/// that survived adoption.
fn offer_resume_and_load(core: &mut Core) {
    stdout(
        core,
        &line(json!({"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1,
            "agentCapabilities":{"loadSession":true,"sessionCapabilities":{"resume":{}}}}})),
        2,
    );
}

/// The last format without a choice of how to open a cold Restart.
fn format_fifteen_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    let mut fixtures = pre_claude_fixtures();
    fixtures.extend(crate::direct_agent::claude::tests::fixtures());
    fixtures
}

/// Formats 13 and 14 share these cases except for permission history.
/// Claude first appears in format 15.
fn pre_claude_fixtures() -> Vec<(&'static str, Vec<u8>)> {
    let mut fixtures = base_fixtures();
    fixtures.extend(clear_fixtures());
    fixtures.push(("switched", switched_fixture()));
    fixtures.push(("pending", choice_fixture(ChoicePoint::Pending)));
    fixtures.push(("fallback", choice_fixture(ChoicePoint::Fallback)));
    fixtures.push(("after-gap", after_gap_fixture()));
    fixtures.push(("questions", questions_fixture()));
    fixtures.push(("question-answer", question_answer_fixture()));
    fixtures.push(("split", split_fixture()));
    fixtures.push(("codex-initial", codex_initial()));
    fixtures.push(("codex-switch", encode(codex_switch().checkpoint_body())));
    // Pin the failure key as well as its visible warning. An adopter
    // needs both to avoid showing the same failure twice.
    let mut core = codex_switch();
    stdout(
        &mut core,
        &line(json!({"method":"mcpServer/startupStatus/updated","params":{
            "threadId":"019435b7-ae5c-7be2-b081-dc2e37731aa7",
            "status":"failed","name":"search","environmentId":null,
            "failureReason":"reauthenticationRequired","error":null
        }})),
        1200,
    );
    fixtures.push(("codex-mcp", encode(core.checkpoint_body())));
    let mut core = codex_turn();
    stdout(&mut core, &codex_usage(42_000), 1200);
    assert_eq!(
        snapshot_of(&core).meta.context,
        ContextUsage::new(42_000, 100_000)
    );
    fixtures.push(("codex-context", encode(core.checkpoint_body())));
    // Pin the optional history's wire names independently of the reader.
    // An old supervisor can leave this record behind for a newer one.
    let mut saved = mid_turn_core().checkpoint_body();
    saved.runtime.permission_history = Some(PermissionHistory {
        last_request: Some([17; 16]),
        observed_unrestricted: true,
        accepted_unrestricted: false,
        possible_bypass: true,
    });
    fixtures.push(("permission-history", encode(saved)));
    fixtures
}

/// An explicit reviewer distinguishes this launch from the original
/// plan shape even before the first byte goes to the app server.
fn codex_initial() -> Vec<u8> {
    initial_checkpoint(
        AgentKind::CodexDirect,
        None,
        LaunchPlan {
            conversation: None,
            model: None,
            effort: None,
            initial_prompt: None,
            guarded_reviewer: Some(farhelm_proto::GuardedReviewer::AutoReview),
            ..fixture_plan()
        },
        Vec::new(),
        crate::direct_agent::TEST_RUN_TAG,
    )
    .expect("Codex has a direct driver")
}

/// Start with an open thread and an accepted pick. Drive both the
/// outgoing start and the queued prompt through the normal input path so
/// the checkpoint includes their real ledger and delivery state.
pub(crate) fn codex_switch_start() -> Core {
    codex_start(Some(json!({"model":"second","effort":"high"})))
}

/// A normal turn with known settings and no switch read in flight.
/// A silent peer can keep it running across adoption indefinitely.
pub(crate) fn codex_turn() -> Core {
    let mut core = codex_start(None);
    stdout(
        &mut core,
        &line(json!({"id":7,"result":{"turn":{"id":"first"}}})),
        1100,
    );
    assert!(core.checkpoint_body().runtime.intents.is_empty());
    core
}

/// A latest call with one output token and at least one input token.
/// The cumulative count exceeds the window so
/// confusing the two also breaks the saved reading.
pub(crate) fn codex_usage(used: u64) -> Vec<u8> {
    assert!(used >= 2);
    line(json!({"method":"thread/tokenUsage/updated","params":{
        "threadId":"019435b7-ae5c-7be2-b081-dc2e37731aa7","turnId":"first",
        "tokenUsage":{"last":{"totalTokens":used,"inputTokens":used-1,"outputTokens":1},
            "total":{"totalTokens":300000},"modelContextWindow":100000}
    }}))
}

/// Start at the confirmed root, preserving the absence of capability
/// evidence in the fixtures that predate manual compaction.
pub(crate) fn codex_open(pick: Option<Value>, compact: bool) -> Core {
    let mut saved = decode(&codex_initial()).unwrap();
    saved.driver["root"] = json!("019435b7-ae5c-7be2-b081-dc2e37731aa7");
    saved.driver["confirmed"] = json!(true);
    saved.driver["provider"] = json!("openai");
    saved.driver["next_id"] = json!(7);
    saved.driver["settings"] = json!({
        "models":[],"pages":1,"cursor":null,"guarded":true,
        "active":{"model":"first","effort":"low"},"reroute":null,
        "pending":pick,
        "sent":null,"saved":null,"accepted_at":0
    });
    if compact {
        saved.driver["settings"]["compact"] = json!({
            "peer":"V180", "confirmed":true, "goal_inactive":true
        });
    }
    let (driver, protocol) = restore_driver(
        AgentKind::CodexDirect,
        &saved.protocol,
        saved.driver.clone(),
    )
    .unwrap();
    let mut core = Core::restore(saved, 0, driver, protocol).unwrap();
    core.reconcile(&info(0, 0, StdinState::Open));
    core
}

/// Exercise the normal write and reply paths so adoption needs the
/// saved request, turn and item identities to finish the operation.
fn codex_compact_staged() -> Core {
    let mut core = codex_open(None, true);
    crate::direct_agent::runtime::tests::codex::request_fixture_compact(&mut core);
    let call = write_one(&mut core);
    assert_eq!(call["method"], "thread/compact/start");
    let root = call["params"]["threadId"].as_str().unwrap();
    for event in [
        json!({"id":call["id"],"result":{}}),
        json!({"method":"turn/started","params":{"threadId":root,
            "turn":{"id":"compact","items":[],"status":"inProgress","error":null}}}),
        json!({"method":"item/started","params":{"threadId":root,"turnId":"compact",
            "item":{"type":"contextCompaction","id":"replacement"}}}),
        json!({"method":"thread/tokenUsage/updated","params":{"threadId":root,"turnId":"compact",
            "tokenUsage":{"total":{"totalTokens":300000,"inputTokens":290000,"outputTokens":10000,
                "cachedInputTokens":500,"reasoningOutputTokens":100},
                "last":{"totalTokens":34498,"inputTokens":0,"outputTokens":0,
                    "cachedInputTokens":0,"reasoningOutputTokens":0},"modelContextWindow":258400}}}),
    ] {
        stdout(&mut core, &line(event), 1100);
    }
    let meta = snapshot_of(&core).meta;
    assert!(meta.compacting());
    assert!(meta.context.is_none());
    assert_eq!(
        core.checkpoint_body().driver["settings"]["compact"]["pending"]["sample"]["used"],
        34_498
    );
    core
}

/// Replay the same terminal evidence on a real host. There is no
/// second usage report to rescue a reader that lost the staged one.
pub(crate) fn codex_compact_tail() -> String {
    let root = "019435b7-ae5c-7be2-b081-dc2e37731aa7";
    let item = json!({"method":"item/completed","params":{"threadId":root,"turnId":"compact",
        "item":{"type":"contextCompaction","id":"replacement"}}});
    let turn = json!({"method":"turn/completed","params":{"threadId":root,
        "turn":{"id":"compact","items":[],"status":"completed","error":null}}});
    format!("{item}\n{turn}\n")
}

/// Hold the same second prompt in both fixtures. This gives adoption
/// something to preserve even when the driver has no outstanding RPC.
fn codex_start(pick: Option<Value>) -> Core {
    use farhelm_proto::direct_agent::PromptIntent;

    let mut core = codex_open(pick.clone(), false);
    for (id, intent) in [
        ("switch", PromptIntent::Default),
        ("held", PromptIntent::Queue),
    ] {
        core.on_input(
            DirectAgentInput::SendPrompt {
                prompt_id: id.into(),
                intent,
                steer_turn: None,
                synthetic: false,
                text: "go".into(),
                attachments: vec![],
                recordings: vec![],
            },
            1000,
        )
        .unwrap();
    }
    let request = write_one(&mut core);
    assert_eq!(request["method"], "turn/start");
    assert_eq!(request["id"], 7);
    if pick.is_some() {
        assert_eq!(request["params"]["model"], "second");
    }
    core
}

/// Checkpoint after the read reached the peer. An adopter has to keep
/// the original deadline and must not send either message again.
pub(crate) fn codex_switch() -> Core {
    let mut core = codex_switch_start();
    stdout(
        &mut core,
        &line(json!({"id":7,"result":{"turn":{"id":"first"}}})),
        1100,
    );
    let read = write_one(&mut core);
    assert_eq!(read["method"], "thread/read");
    assert_eq!(read["id"], 8);
    assert_eq!(read["params"]["includeTurns"], false);
    core
}

/// With one message at a time there is no outstanding range from a
/// previous write to reconcile. Only the pending RPC survives the ack.
fn write_one(core: &mut Core) -> Value {
    assert!(core.assign(0));
    core.recorded_through(core.input_mark());
    let (at, bytes) = core.next_unsent().expect("one outbound message");
    core.acknowledged(at + bytes.len() as u64, InputOutcome::Written);
    assert!(core.checkpoint_body().runtime.intents.is_empty());
    serde_json::from_slice(&bytes).unwrap()
}

/// The names of format 1's checked-in fixtures.
const V1_NAMES: [&str; 4] = ["initial", "restart-carried", "mid-turn", "restart-plan"];

/// The names of format 2's checked-in fixtures: format 1's, and the clear in
/// flight.
const V2_NAMES: [&str; 6] = [
    "initial",
    "restart-carried",
    "mid-turn",
    "restart-plan",
    "clear-opening",
    "clear-configuring",
];

/// What a restored fixture shows: its snapshot and its status.
fn restored(name: &str, blob: &[u8]) -> (DirectAgentOutput, String) {
    let restored = decode(blob).expect("a golden blob decodes");
    // As on adoption, the launch supplies the expected kind independently
    // of the protocol name the checkpoint claims.
    let kind = if name.starts_with("claude-") {
        AgentKind::ClaudeDirect
    } else if name.starts_with("codex-") {
        AgentKind::CodexDirect
    } else {
        AgentKind::AntigravityAcp
    };
    let (driver, protocol) = restore_driver(kind, &restored.protocol, restored.driver.clone())
        .expect("its driver restores");
    let core = Core::restore(restored, 0, driver, protocol).expect("consistent prompt state");
    let status = core.status();
    (core.snapshot(), format!("{status:?}"))
}

/// [`restored`] as the JSON a `<name>.view.json` holds, so a change in what
/// a blob means fails as clearly as a change in its bytes.
fn restored_view(name: &str, blob: &[u8]) -> serde_json::Value {
    let (snapshot, status) = restored(name, blob);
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

/// A blob's header and body without its [`STREAM_TYPED`] parts:
/// the checkpoint format's own fields, which never change once shipped.
///
/// A delivery intent's `bytes` is compared as the JSON message it
/// holds, not byte for byte. The driver builds those messages with
/// `serde_json` objects, whose key order depends on a crate feature:
/// `preserve_order` keeps insertion order, and without it keys sort. The
/// vendored GPUI crates turn the feature on, so any build that includes
/// the desktop app's crates (`cargo nextest run --workspace`, say) writes
/// the same message with its keys in another order. The agent reads either
/// the same way. The format's own field is the base64 string, which this
/// still requires to hold one JSON message ending in its newline.
fn frozen_part(blob: &[u8]) -> (Vec<u8>, serde_json::Value) {
    use base64::Engine as _;
    let mut body = body_of(blob);
    for (section, field) in STREAM_TYPED {
        body[section]
            .as_object_mut()
            .unwrap_or_else(|| panic!("a {section} section"))
            .remove(field);
    }
    // Candidate menus and commands use the same stream types as meta.
    // The confirmation, setup steps and other driver fields stay frozen.
    if let Some(candidate) = body
        .pointer_mut("/driver/clear/candidate")
        .and_then(Value::as_object_mut)
    {
        candidate.remove("commands");
        for key in ["settings", "update"] {
            if let Some(menu) = candidate.get_mut(key).and_then(Value::as_object_mut) {
                for field in ["modes", "current_mode", "config_options"] {
                    menu.remove(field);
                }
            }
        }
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
                serde_json::from_slice(&bytes).expect("an intent holds one JSON message");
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

/// Check that format `format`'s checked-in goldens named `names` are still
/// adopted as the build that wrote them meant them: each `<name>.blob` has
/// that format's header and decodes and restores to the snapshot and status
/// in `<name>.view.json` (the snapshot compared as decoded values, so a
/// field the stream adds with a default does not fail it; one that shows
/// state the blob already held, as `queued_prompts` shows the held prompts
/// and `phase` (protocol 99) the driver's phase and the run's error, is
/// added to the view by hand, and the blob stays as it is; `run` (protocol
/// 105) reads `unknown` there, since a core restored here never saw its
/// host's tag, which the checkpoint does not hold (format 3's driver state
/// holds the run tag its tool call IDs are minted under, R-5B6V2, which is
/// another thing); `pending` (protocol 118) shows a clear or setting change
/// whose request the blob holds unanswered. The queue shows each held
/// prompt with its original checkpoint cost and a stable ID. An old
/// entry without one uses the fixture ledger `legacy` and its position.
/// Likewise a field `CoreStatus` gains that is derived from the
/// restored state is added to the view's `status` string by hand; and
/// where a later rule changes how adopted state is shown, as R-2G0T3 lists a
/// pending request adopted without its action with its refusing options
/// alone and a warning saying why, or as the transcript stopped keeping the
/// session's meta and plan updates (R-PS4ZX), the view is edited by hand to
/// match); the
/// directory holds exactly
/// those fixtures' files. Returns each golden blob by name.
fn check_adopted(format: u16, names: &[&'static str]) -> Vec<(&'static str, Vec<u8>)> {
    let dir = golden_dir(format);
    let mut expected_files = Vec::new();
    let mut goldens = Vec::new();
    for &name in names {
        let path = dir.join(format!("{name}.blob"));
        let golden = std::fs::read(&path)
            .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()));
        assert_eq!(golden[..6], header(format)[..], "{name}'s golden format");
        let view_path = dir.join(format!("{name}.view.json"));
        let view: serde_json::Value = serde_json::from_slice(
            &std::fs::read(&view_path)
                .unwrap_or_else(|error| panic!("reading {}: {error}", view_path.display())),
        )
        .expect("view JSON");
        let (mut snapshot, status) = restored(name, &golden);
        // The older views predate what a prompt waits for. Nothing in those
        // blobs says when a held prompt was taken, and a sent one can only
        // borrow its turn's start. Check that, then compare the rest.
        if format < FORMAT_V18 {
            let DirectAgentOutput::Snapshot(ref mut state) = snapshot else {
                unreachable!()
            };
            for prompt in &mut state.queued_prompts {
                assert!(
                    prompt
                        .wait
                        .take()
                        .is_none_or(|wait| wait.since_ms.is_none())
                );
            }
            let started = state.turn.map(|turn| turn.started_at_ms);
            for prompt in std::mem::take(&mut state.unread_prompts) {
                assert!(
                    prompt.since_ms.is_none() || prompt.since_ms == started,
                    "{name}"
                );
            }
        }
        // Older unguarded ACP launches already carry the skip flag.
        // Check its new display separately, then compare every original
        // field against the view written by that version.
        // Format 14's own views already show it.
        let skip = format < FORMAT_V14
            && !name.starts_with("codex-")
            && body_of(&golden)["plan"]["guarded"] == false;
        let bypass = farhelm_proto::direct_agent::permissions::PermissionSummary {
            launch_bypass: true,
            possible_bypass: true,
            ..Default::default()
        };
        if skip {
            let DirectAgentOutput::Snapshot(ref mut state) = snapshot else {
                unreachable!()
            };
            let offer = state
                .meta
                .permissions
                .take()
                .expect("known launch override");
            assert_eq!(offer.summary, bypass);
            assert!(offer.current.is_none() && offer.pending.is_none() && offer.binding.is_none());
            assert!(
                offer.choices.is_empty()
                    && offer.restore_on_clear.is_none()
                    && offer.unavailable.is_some()
            );
        }
        // The views through format 10 predate two required wire
        // fields. Among those formats only 10 recorded the count,
        // and only clear-configuring has passed the opening step.
        let mut expected = view["snapshot"].clone();
        // Frozen views predate the required reset flag. None of these
        // conversations reset, so check its value on adoption too.
        if format < FORMAT_V16 {
            expected["unexpected_reset"] = json!(false);
        }
        // Before steering, the only way to accept a message mid-turn
        // was to split the turn. Preserve that promise in old views.
        if expected["meta"]["mid_turn_prompts"] == true {
            expected["meta"]["mid_turn_behavior"] = json!("split");
        } else if name == "codex-initial" && format == FORMAT_V11 {
            // The initial checkpoint predates steering. The restored
            // driver advertises the behavior it now implements.
            expected["meta"]["mid_turn_behavior"] = json!("steer");
        }
        // Old views have one event per reply or thought. Pin the keys
        // from the position in the saved transcript, before any warnings
        // adoption adds. The bytes on disk stay as the writer left them.
        let saved = body_of(&golden);
        let tag = saved["driver"]["run_tag"].as_u64().unwrap_or(0);
        if let Some(events) = expected.get_mut("transcript").and_then(Value::as_array_mut) {
            for event in events {
                if matches!(
                    event["t"].as_str(),
                    Some("assistant_text_delta" | "thought_delta")
                ) && event.get("item_id").is_none()
                {
                    let index = saved["runtime"]["transcript"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .position(|row| row["t"] == event["t"] && row["text"] == event["text"])
                        .expect("text in golden");
                    event["item_id"] = json!(format!("i{tag:016x}-{index}"));
                    event["revision"] = json!(1);
                    event["replace"] = json!(false);
                }
            }
        }
        if format <= FORMAT_V10 {
            let named = name == "clear-configuring";
            expected["conversation"] = json!(u64::from(named && format == FORMAT_V10));
            if matches!(name, "clear-opening" | "clear-configuring") {
                expected["pending"]["kind"]["named"] = json!(named);
            }
        }
        let expected: DirectAgentOutput = serde_json::from_value(expected)
            .unwrap_or_else(|error| panic!("{name}'s view holds a snapshot: {error}"));
        assert_eq!(snapshot, expected, "{name} restores differently");
        if !matches!(
            name,
            "codex-context"
                | "codex-compact-completed"
                | "claude-v2-ready"
                | "claude-v3-ready"
                | "claude-v4-ready"
                | "claude-v5-ready"
                | "claude-together"
                | "claude-steered"
        ) {
            assert!(
                matches!(snapshot, DirectAgentOutput::Snapshot(ref state) if state.meta.context.is_none()),
                "{name}: no reading until the agent reports usage"
            );
        }
        // Only fallback has a restarted run in Starting, waiting on a
        // config reply. Views through format 10 predate this field.
        let mut expected = view["status"].as_str().unwrap().to_owned();
        if format < FORMAT_V11 {
            let before = expected.strip_suffix(" }").unwrap();
            expected = format!("{before}, restart_settling: {} }}", name == "fallback");
        }
        // All frozen views through format 11 predate background activity.
        if format < FORMAT_V12 {
            let before = expected.strip_suffix(" }").unwrap();
            expected =
                format!("{before}, has_background_work: false, background_work_unknown: false }}");
        }
        // Older formats record no permission operation. Pin the
        // absence of evidence rather than trusting a launch default.
        if format < FORMAT_V14 {
            expected = expected.replacen(
                ", ended_before_opening:",
                ", permission_summary: None, ended_before_opening:",
                1,
            );
        }
        // Generation belongs to the session listing, never to a
        // driver's own permission summary. Older views predate it.
        if matches!(format, FORMAT_V14 | FORMAT_V15) {
            expected = expected.replace(
                "PermissionSummary { risk:",
                "PermissionSummary { listed_generation: None, risk:",
            );
        }
        if skip {
            expected = expected.replace(
                "permission_summary: None",
                &format!("permission_summary: Some({bypass:?})"),
            );
        }
        // No earlier format could be in the middle of a manual compact.
        if format < FORMAT_V17 {
            let before = expected.strip_suffix(" }").unwrap();
            expected = format!("{before}, compacting: false }}");
        }
        assert_eq!(expected, status, "{name} restores differently");
        expected_files.push(format!("{name}.blob"));
        expected_files.push(format!("{name}.view.json"));
        goldens.push((name, golden));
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
    goldens
}

/// Why: a running agent host keeps the last checkpoint a supervisor wrote
/// across every later upgrade, so every later build must read format 1's
/// blobs exactly as the build that wrote them meant them (R-AE47K), though
/// no build writes format 1 any more. What they mean is pinned by their
/// views; their bytes are the record of what running hosts hold, and are
/// never written again.
///
/// Despite its name, which R-AE47K cites, this test no longer compares
/// what this build writes with the goldens (only the current format's test does):
/// it checks adoption alone.
///
/// Specified: [`check_adopted`] for format 1's fixtures in `v1/`.
#[test]
fn format_one_blobs_match_the_golden_fixtures() {
    check_adopted(FORMAT_V1, &V1_NAMES);
}

/// Why: as for format 1 (R-AE47K): format 2 is no longer written, and every
/// later build must read it as the build that wrote it meant it, a clear in
/// flight included, whose state format 2 exists to carry.
///
/// Specified: [`check_adopted`] for format 2's fixtures in `v2/`: format
/// 1's states written again, and a clear waiting for the agent's
/// `session/new` answer and one setting up the new conversation. Like
/// format 1's, it checks adoption alone, whatever its name says.
#[test]
fn format_two_blobs_match_the_golden_fixtures() {
    check_adopted(FORMAT_V2, &V2_NAMES);
}

/// Hosts left by a format 3 writer still restore their tool calls, even
/// though they predate the distinction between launch and saved choices.
#[test]
fn format_three_blobs_match_the_golden_fixtures() {
    check_adopted(FORMAT_V3, &V2_NAMES);
}

/// Hosts can hold format 4 indefinitely (R-AE47K). Every fixture must
/// still adopt with its original meaning, including saved choices.
/// Early snapshots omit the reply position, which defaults to zero on adoption.
#[test]
fn format_four_blobs_match_the_golden_fixtures() {
    let mut names = V2_NAMES.to_vec();
    names.extend(["switched", "pending", "fallback"]);
    for (name, blob) in check_adopted(FORMAT_V4, &names) {
        if name == "switched" {
            assert!(body_of(&blob)["driver"].get("accepted_at").is_none());
            assert!(
                adopted(&blob)
                    .checkpoint_body()
                    .driver
                    .get("accepted_at")
                    .is_none()
            );
        }
    }
}

/// A supervisor can restart after saving the old Guarded switch but
/// before the agent answers. Its bare success must still complete that
/// switch, carry the model and release the held prompt in that order.
#[test]
fn a_format_four_clear_finishes_its_pending_set_mode() {
    let blob = std::fs::read(golden_dir(FORMAT_V4).join("clear-configuring.blob")).expect("golden");
    let mut core = adopted(&blob);
    let (start, bytes) = core.next_unsent().expect("the old Guarded switch");
    let request: serde_json::Value = serde_json::from_slice(&bytes).expect("JSON-RPC");
    assert_eq!(request["id"], 6);
    assert_eq!(request["method"], "session/set_mode");
    assert_eq!(request["params"]["modeId"], "auto");
    assert_eq!(
        core.checkpoint_body().driver["requests"],
        json!([{ "id": 6, "call": { "t": "set_mode", "mode_id": "auto", "startup": true } }])
    );
    assert_eq!(
        snapshot_of(&core).meta.current_mode.as_deref(),
        Some("default")
    );
    // The host wrote the saved request during the upgrade. Only the
    // reply is outstanding, so there is no new mode switch to send.
    let end = start + bytes.len() as u64;
    core.reconcile(&info(end, end, StdinState::Open));
    assert!(core.delivered());
    stdout(
        &mut core,
        &line(json!({"jsonrpc":"2.0","id":6,"result":{}})),
        2_000,
    );
    assert_eq!(
        snapshot_of(&core).meta.current_mode.as_deref(),
        Some("auto")
    );
    assert_eq!(snapshot_of(&core).queued_prompts.len(), 1);

    core.assign(end);
    let (start, bytes) = core.next_unsent().expect("the carried model");
    let model: serde_json::Value = serde_json::from_slice(&bytes).expect("JSON-RPC");
    assert_eq!(model["method"], "session/set_config_option");
    assert_eq!(model["params"]["configId"], "model");
    assert_eq!(model["params"]["value"], "pro");
    let end = start + bytes.len() as u64;
    core.acknowledged(end, InputOutcome::Written);
    stdout(
        &mut core,
        &line(json!({"jsonrpc":"2.0","id":model["id"],"result":{}})),
        2_001,
    );
    core.assign(end);
    let (_, bytes) = core.next_unsent().expect("the held prompt");
    let prompt: serde_json::Value = serde_json::from_slice(&bytes).expect("JSON-RPC");
    assert_eq!(prompt["method"], "session/prompt");
    assert_eq!(prompt["params"]["sessionId"], "conv-2");
    assert_eq!(prompt["params"]["prompt"][0]["text"], "after the clear");
    assert!(snapshot_of(&core).queued_prompts.is_empty());
}

/// A format 5 host still reports its permission and turn times after
/// an upgrade, including across the switch to the new mode request.
#[test]
fn format_five_blobs_match_the_golden_fixtures() {
    let mut names = V2_NAMES.to_vec();
    names.extend(["switched", "pending", "fallback"]);
    check_adopted(FORMAT_V5, &names);
}

/// A format 6 host still returns the recordings of its waiting and sent
/// prompts after an upgrade (R-AE47K).
#[test]
fn format_six_blobs_match_the_golden_fixtures() {
    let mut names = V2_NAMES.to_vec();
    names.extend(["switched", "pending", "fallback"]);
    check_adopted(FORMAT_V6, &names);
}

/// A format 7 host still knows after an upgrade that its agent's output was
/// lost, and which prompts are waiting (R-AE47K).
/// [`PROMPT_IDS`] was written after the other goldens, once
/// waiting prompts kept the ID they were sent with.
#[test]
fn format_seven_blobs_match_the_golden_fixtures() {
    let mut names = V2_NAMES.to_vec();
    names.extend(["switched", "pending", "fallback", "after-gap", PROMPT_IDS]);
    check_adopted(FORMAT_V7, &names);
}

/// A format 8 host still holds the questions its agent is waiting on, and an
/// answer not yet sent, after an upgrade (R-AE47K).
#[test]
fn format_eight_blobs_match_the_golden_fixtures() {
    let mut names = V2_NAMES.to_vec();
    names.extend([
        "switched",
        "pending",
        "fallback",
        "after-gap",
        "questions",
        "question-answer",
    ]);
    check_adopted(FORMAT_V8, &names);
}

/// Format 9 introduced the guarantee that a pending permission
/// preserved the action. Its views are still checked on every upgrade.
#[test]
fn format_nine_blobs_match_the_golden_fixtures() {
    let mut names = V2_NAMES.to_vec();
    names.extend([
        "switched",
        "pending",
        "fallback",
        "after-gap",
        "questions",
        "question-answer",
    ]);
    check_adopted(FORMAT_V9, &names);
}

/// The prompt ledger and each split turn's outstanding requests first
/// appeared in format 10. Preserve their views through driver changes.
#[test]
fn format_ten_blobs_match_the_golden_fixtures() {
    let mut names = V2_NAMES.to_vec();
    names.extend([
        "switched",
        "pending",
        "fallback",
        "after-gap",
        "questions",
        "question-answer",
        "split",
    ]);
    check_adopted(FORMAT_V10, &names);
}

/// Format 11 introduced Codex. Upgrades must still adopt the original
/// launch without expecting a switch or its verification state.
#[test]
fn format_eleven_blobs_match_the_golden_fixtures() {
    let mut names = V2_NAMES.to_vec();
    names.extend([
        "switched",
        "pending",
        "fallback",
        "after-gap",
        "questions",
        "question-answer",
        "split",
        "codex-initial",
    ]);
    check_adopted(FORMAT_V11, &names);
}

/// Format 12 saved switch checks and MCP failures before usage was
/// available. Neither implies a reading on adoption.
#[test]
fn format_twelve_blobs_match_the_golden_fixtures() {
    let mut names = V2_NAMES.to_vec();
    names.extend([
        "switched",
        "pending",
        "fallback",
        "after-gap",
        "questions",
        "question-answer",
        "split",
        "codex-initial",
        "codex-switch",
        "codex-mcp",
    ]);
    check_adopted(FORMAT_V12, &names);
}

/// Pin both protocols' frozen fields including Codex's optional pair.
/// Changes to the stream encoding must preserve each saved view.
#[test]
fn format_thirteen_blobs_match_the_golden_fixtures() {
    let written = pre_claude_fixtures();
    let names = written
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| *name != "permission-history")
        .collect::<Vec<_>>();
    check_adopted(FORMAT_V13, &names);
}

/// Hosts upgraded from format 14 must keep their permission history.
#[test]
fn format_fourteen_blobs_match_the_golden_fixtures() {
    let written = pre_claude_fixtures();
    let names = written.iter().map(|(name, _)| *name).collect::<Vec<_>>();
    check_adopted(FORMAT_V14, &names);
}

/// Keep the first Claude checkpoints adoptable along with both older
/// protocols, including ACP runs without an explicit replay policy.
#[test]
fn format_fifteen_blobs_match_the_golden_fixtures() {
    let written = format_fifteen_fixtures();
    let names = written.iter().map(|(name, _)| *name).collect::<Vec<_>>();
    check_adopted(FORMAT_V15, &names);
}

/// Format 16 introduced the Restart opening policy. A host waiting
/// on either method must still be adoptable with that choice intact.
#[test]
fn format_sixteen_blobs_match_the_golden_fixtures() {
    let written = format_sixteen_fixtures();
    let names = written.iter().map(|(name, _)| *name).collect::<Vec<_>>();
    check_adopted(FORMAT_V16, &names);
}

/// Hosts written by format 17 can be in mid-compaction. They must still
/// be adopted after the supervisor moved on to saving waits.
#[test]
fn format_seventeen_blobs_match_the_golden_fixtures() {
    let written = format_seventeen_fixtures();
    let names = written.iter().map(|(name, _)| *name).collect::<Vec<_>>();
    check_adopted(FORMAT_V17, &names);
}

/// Hosts written by format 18 can hold a steer that Codex hasn't read.
/// They must still be adopted after the format moved on for Claude.
#[test]
fn format_eighteen_blobs_match_the_golden_fixtures() {
    let written = format_eighteen_fixtures();
    let names = written.iter().map(|(name, _)| *name).collect::<Vec<_>>();
    check_adopted(FORMAT_V18, &names);
}

/// An upgrade from format 19 can still find a clear past its switch,
/// or a Claude session that already reported an effort.
#[test]
fn format_nineteen_blobs_match_the_golden_fixtures() {
    let written = format_nineteen_fixtures();
    let names = written.iter().map(|(name, _)| *name).collect::<Vec<_>>();
    check_adopted(FORMAT_V19, &names);
}

/// A host that outlives an upgrade from format 20 can have a clear under
/// way in either of its two shapes.
#[test]
fn format_twenty_blobs_match_the_golden_fixtures() {
    let written = format_twenty_fixtures();
    let names = written.iter().map(|(name, _)| *name).collect::<Vec<_>>();
    check_adopted(FORMAT_V20, &names);
}

/// Format 21 wrote the Claude adapters that hold every prompt until the
/// turn ends. A host left by it still has one running.
#[test]
fn format_twenty_one_blobs_match_the_golden_fixtures() {
    let written = format_twenty_one_fixtures();
    let names = written.iter().map(|(name, _)| *name).collect::<Vec<_>>();
    check_adopted(FORMAT_V21, &names);
}

/// Pin the writer as well as adoption. The pending clear and candidate
/// have no representation in the old conversation's visible settings, and
/// nothing visible says which prompts share a message.
#[test]
fn format_22_writes_and_adopts_its_goldens() {
    let written = written_fixtures();
    let names = written.iter().map(|(name, _)| *name).collect::<Vec<_>>();
    let goldens = check_adopted(FORMAT_V22, &names);
    for ((name, blob), (_, golden)) in written.into_iter().zip(goldens) {
        let (written_header, written_body) = frozen_part(&blob);
        let (_, golden_body) = frozen_part(&golden);
        assert_eq!(
            written_header,
            header(FORMAT_V22),
            "this build writes format 22"
        );
        assert_eq!(
            written_body, golden_body,
            "{name} changed the checkpoint format's own fields"
        );
    }
}

/// A valid Claude checkpoint mustn't cause a terminal session or
/// another direct agent to start speaking the adapter's protocol.
#[test]
fn claude_adoption_requires_the_matching_launch_kind() {
    let blob =
        include_bytes!("../../../tests/fixtures/direct-agent-checkpoint/v15/claude-opening.blob");
    let saved = decode(blob).expect("format 15");
    let adopt = |kind| restore_driver(kind, &saved.protocol, saved.driver.clone());
    assert!(adopt(AgentKind::ClaudeDirect).is_ok());
    // A decode error would mean we already handed the saved state
    // to the wrong driver. Reject the mismatch before that point.
    for kind in [
        AgentKind::Claude,
        AgentKind::AntigravityAcp,
        AgentKind::CodexDirect,
    ] {
        assert!(matches!(adopt(kind), Err(Unreadable::Bound(_))), "{kind:?}");
    }
    assert!(matches!(
        restore_driver(AgentKind::ClaudeDirect, "codex", saved.driver),
        Err(Unreadable::Bound(_))
    ));
}

/// Writes format 22's golden fixtures that do not exist yet. Run by hand
/// when adding a fixture or a format; never to make a failing comparison
/// pass. It only creates files: an existing fixture is the record of bytes
/// that running hosts hold. It never writes an older format's directory:
/// this build cannot write them, so a missing fixture there is lost, not
/// regenerated.
#[test]
#[ignore = "writes tests/fixtures/direct-agent-checkpoint; run by hand only when adding fixtures"]
fn write_golden_fixtures() {
    use std::io::Write as _;
    let dir = golden_dir(FORMAT_V22);
    std::fs::create_dir_all(&dir).expect("fixture directory");
    for (name, blob) in written_fixtures() {
        let mut view = serde_json::to_vec_pretty(&restored_view(name, &blob)).expect("encodes");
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
    assert_eq!(restored.stderr_tail, ["agent log line"]);
    let (driver, protocol) = restore_driver(
        AgentKind::AntigravityAcp,
        &restored.protocol,
        restored.driver.clone(),
    )
    .expect("driver");
    let mut again =
        Core::restore(restored, core.offset(), driver, protocol).expect("consistent prompt state");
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
        let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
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

/// When the checkpoint fits exactly without context, adding a reading
/// must cost neither the interrupted load's history nor pending work.
/// Compare the entire body to catch changes to the driver's saved actions
/// that a transcript comparison alone wouldn't see.
#[test]
fn a_full_checkpoint_omits_only_context() {
    let body = mid_turn_core().checkpoint_body();
    assert!(body.driver["meta"].is_object());
    assert!(!body.runtime.transcript.is_empty());
    assert!(!body.runtime.intents.is_empty());
    check_context_omission(body, "meta", json!({"used": u64::MAX, "size": u64::MAX}));
}

/// A reading in Codex's settings has the same priority as one in ACP
/// metadata. Even at the byte limit the prompt record must survive.
#[test]
fn a_full_codex_checkpoint_omits_only_context() {
    let mut core = codex_turn();
    stdout(&mut core, &codex_usage(42_000), 1200);
    let mut body = core.checkpoint_body();
    let pair = body.driver["settings"]
        .as_object_mut()
        .unwrap()
        .remove("context")
        .unwrap();
    assert_eq!(pair, json!({"used":42000, "size":100000}));
    assert!(!body.runtime.transcript.is_empty());
    check_context_omission(body, "settings", pair);
    assert_eq!(
        snapshot_of(&core).meta.context,
        ContextUsage::new(42_000, 100_000)
    );
}

/// Make the serialized body fill the budget before adding the pair.
/// Losing even one event would be visible in the byte comparison.
fn check_context_omission(mut body: CheckpointV1Out, section: &str, pair: Value) {
    // Use the set-aside slot as padding even for Codex. The fallback
    // would discard this history in its entirety.
    let delta = |n| DirectAgentOutput::ThoughtDelta {
        item_id: "prior".into(),
        revision: 1,
        replace: false,
        text: "x".repeat(n),
    };
    body.runtime.set_aside = Some(vec![delta(0)]);
    let padding = CHECKPOINT_BUDGET - 6 - serde_json::to_vec(&body).expect("encodes").len();
    body.runtime.set_aside = Some(vec![delta(padding)]);
    let expected = serde_json::to_vec(&body).expect("encodes");
    assert_eq!(expected.len() + 6, CHECKPOINT_BUDGET);
    body.driver[section]["context"] = pair;
    let blob = encode(body);
    assert!(
        blob[6..] == expected,
        "only the context pair should be omitted"
    );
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
        item_id: "prior".into(),
        revision: 1,
        replace: false,
        observed_at_ms: None,
        text: "x".repeat(120 * 1024),
    };
    body.runtime.transcript = (0..120).map(|_| event.clone()).collect();
    body.runtime
        .transcript
        .push(DirectAgentOutput::ThoughtDelta {
            item_id: "prior".into(),
            revision: 1,
            replace: false,
            text: "newest".to_string(),
        });
    let blob = encode(body);
    assert!(blob.len() <= CHECKPOINT_BUDGET);
    let restored = decode(&blob).expect("decodes");
    assert!(restored.earlier_omitted);
    assert_eq!(
        restored.transcript.last(),
        Some(&DirectAgentOutput::ThoughtDelta {
            item_id: "prior".into(),
            revision: 1,
            replace: false,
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
/// Specified: a core setting up a fresh conversation checkpoints in the
/// format this build writes, and that blob decodes and restores to a core
/// whose own checkpoint is the same blob, still in the old conversation
/// with the held prompt waiting. Under format 1's header, a setup saved
/// after the switch by an older supervisor, the body of a clear whose
/// `session/new` is still unwritten, and a body whose driver is idle but
/// whose record still holds that `session/new`, each with its driver state
/// in format 1's shape otherwise, are refused as an unreadable body, never
/// as a newer format.
#[test]
fn a_clear_in_flight_restores_to_the_same_checkpoint() {
    let mut core = clearing_core(true);
    let blob = encode(core.checkpoint_body());
    assert_eq!(blob[..6], header(FORMAT_V22)[..], "written in format 22");
    let restored = decode(&blob).expect("decodes");
    let (driver, protocol) = restore_driver(
        AgentKind::AntigravityAcp,
        &restored.protocol,
        restored.driver.clone(),
    )
    .expect("driver");
    let mut again =
        Core::restore(restored, core.offset(), driver, protocol).expect("consistent prompt state");
    assert_eq!(encode(again.checkpoint_body()), blob);
    let status = again.status();
    assert_eq!(status.conversation.as_deref(), Some("conv-1"));
    let DirectAgentOutput::Snapshot(snapshot) = again.snapshot() else {
        panic!("a snapshot")
    };
    assert_eq!(
        snapshot.queued_prompts.len(),
        1,
        "the prompt held through the clear"
    );

    let opening = legacy_clear("clear-opening");
    let mut idle_driver = body_of(&opening);
    idle_driver["driver"] = body_of(&encode(mid_turn_core().checkpoint_body()))["driver"].clone();
    let older = |blob: &[u8]| with_older_driver(body_of(blob));
    for (what, v1) in [
        (
            "a clear setting up",
            blob_in(FORMAT_V1, &older(&legacy_clear("clear-configuring"))),
        ),
        ("a clear opening", blob_in(FORMAT_V1, &older(&opening))),
        (
            "a clear's message alone",
            blob_in(FORMAT_V1, &with_older_driver(idle_driver)),
        ),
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

/// Why: R-AE47K refuses a format 1 blob that holds any value only format 2
/// can, and a clear's messages are not the only such value: once its
/// `session/new` or setup step is written, the record holds no message of
/// the clear, and only the driver's state still says one is under way. The
/// refusals in [`a_clear_in_flight_restores_to_the_same_checkpoint`] all
/// keep an unwritten clear message, so the check on the record refuses
/// them first and a format 1 reader that read the clear's driver state
/// would still pass them.
///
/// Specified: under format 1's header, with no write-ahead message in the
/// record and the driver state otherwise in format 1's shape, each of
/// these is refused as an unreadable body (never a newer format), with the
/// driver-state reason that names it: the clearing phase (a clear whose
/// `session/new` is written and unanswered); a pending `new_conversation`
/// request outside that phase; a carried setting outside that phase with
/// no such request (a clear that is setting up). With the clear's values
/// taken out (ready, and neither that request nor the carried setting),
/// each state reads under format 1, so nothing else refuses it.
#[test]
fn format_one_refuses_a_clears_driver_state_without_its_message() {
    let ready = json!({ "t": "ready" });
    // Start from format 19 so the carried model is in the run's own
    // startup steps, where format 2 kept it.
    let older_without_messages = |name| {
        let mut body = with_older_driver(body_of(&legacy_clear(name)));
        body["runtime"]["intents"] = json!([]);
        body
    };
    let refusal = |body: &serde_json::Value| match decode(&blob_in(FORMAT_V1, body)) {
        Err(Unreadable::Body(detail)) => detail,
        other => panic!("a refused body; got {other:?}"),
    };
    let reads = |body: &serde_json::Value| decode(&blob_in(FORMAT_V1, body)).is_ok();

    // The clear's `session/new` is written and its answer pending.
    let opening = older_without_messages("clear-opening");
    assert_eq!(opening["driver"]["phase"], json!({ "t": "clearing" }));
    let is_new_conversation =
        |request: &serde_json::Value| request["call"] == json!({ "t": "new_conversation" });
    assert!(
        opening["driver"]["requests"]
            .as_array()
            .expect("requests")
            .iter()
            .any(is_new_conversation),
        "premise: the clear's request is pending: {opening}"
    );
    assert_eq!(
        opening["driver"]["startup"],
        json!([]),
        "premise: nothing is carried yet"
    );
    let detail = refusal(&opening);
    assert!(
        detail.contains("a fresh conversation is being opened"),
        "{detail}"
    );

    let mut pending = opening.clone();
    pending["driver"]["phase"] = ready.clone();
    let detail = refusal(&pending);
    assert!(
        detail.contains("a fresh conversation's request is pending"),
        "{detail}"
    );
    let mut answered = pending.clone();
    answered["driver"]["requests"]
        .as_array_mut()
        .expect("requests")
        .retain(|request| !is_new_conversation(request));
    assert!(reads(&answered), "premise: only the request refused it");

    // The agent named the new conversation; the model waits to be carried.
    let mut carrying = older_without_messages("clear-configuring");
    carrying["driver"]["phase"] = ready;
    assert!(
        !carrying["driver"]["requests"]
            .as_array()
            .expect("requests")
            .iter()
            .any(is_new_conversation),
        "premise: no clear request is pending: {carrying}"
    );
    let is_carry = |step: &serde_json::Value| step["t"] == json!("carry");
    assert!(
        carrying["driver"]["startup"]
            .as_array()
            .expect("startup")
            .iter()
            .any(is_carry),
        "premise: a setting is carried: {carrying}"
    );
    let detail = refusal(&carrying);
    assert!(
        detail.contains("a setting is carried to a fresh conversation"),
        "{detail}"
    );
    let mut carried = carrying.clone();
    carried["driver"]["startup"]
        .as_array_mut()
        .expect("startup")
        .retain(|step| !is_carry(step));
    assert!(
        reads(&carried),
        "premise: only the carried setting refused it"
    );
}

// ---- ACP clears across the switch to format 20 ------------------------------------

/// Consume the one saved setup request as written, then feed its answer.
/// Checking the request first catches an adoption that repeats an earlier
/// step or applies a carried setting to the old conversation.
fn answer_clear(core: &mut Core, id: u64, option: Option<&str>, result: Value) {
    core.assign(16_384 + id * 1_024);
    let (start, bytes) = core.next_unsent().expect("a clear request");
    let request: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(request["id"], id);
    if let Some(option) = option {
        assert_eq!(request["method"], "session/set_config_option");
        assert_eq!(request["params"]["sessionId"], "conv-2");
        assert_eq!(request["params"]["configId"], option);
    } else {
        assert_eq!(request["method"], "session/new");
    }
    core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
    assert!(core.delivered());
    stdout(core, &line(json!({"id":id,"result":result})), 2_000 + id);
}

/// A second adoption must preserve whether the clear can still go back.
/// In either case the same mode and model requests finish the setup,
/// and the conversation counter advances exactly once across both saves.
#[test]
fn older_clears_finish_on_their_own_side_of_the_switch() {
    for (name, switched) in [("clear-opening", false), ("clear-configuring", true)] {
        let mut first = adopted(&legacy_clear(name));
        let saved = first.checkpoint_body();
        assert_eq!(saved.driver.get("clear").is_none(), switched);
        let mut core = adopted(&encode(saved));
        if !switched {
            assert_eq!(snapshot_of(&core).pending.unwrap().id, 5);
            answer_clear(
                &mut core,
                5,
                None,
                json!({
                    "sessionId":"conv-2","configOptions":fixture_options("default")
                }),
            );
        }
        answer_clear(
            &mut core,
            6,
            Some("mode"),
            json!({"configOptions":fixture_options("auto")}),
        );
        assert_eq!(snapshot_of(&core).conversation, u64::from(switched));
        assert_eq!(
            core.status().conversation.as_deref(),
            Some(if switched { "conv-2" } else { "conv-1" })
        );
        answer_clear(&mut core, 7, Some("model"), json!({}));
        core.recorded_through(core.input_mark());
        assert_eq!(core.status().conversation.as_deref(), Some("conv-2"));
        let snapshot = snapshot_of(&core);
        assert_eq!(snapshot.conversation, 1);
        assert!(snapshot.pending.is_none());
        assert_eq!(snapshot.meta.config_options[0].current, "pro");
        if switched {
            let prompt = write_one(&mut core);
            assert_eq!(prompt["method"], "session/prompt");
            assert_eq!(prompt["params"]["sessionId"], "conv-2");
        }
    }
}

/// A format 19 supervisor already discarded the old conversation.
/// Interrupting the unwritten model step must fail a Guarded run without
/// sending the held prompt. Other launches can still use the new one.
#[test]
fn interrupted_legacy_setup_stays_in_the_new_conversation() {
    use crate::direct_agent::driver::DriverPhase;
    use farhelm_proto::direct_agent::StopTarget;

    let mut core = adopted(&legacy_clear("clear-configuring"));
    answer_clear(
        &mut core,
        6,
        Some("mode"),
        json!({"configOptions":fixture_options("auto")}),
    );
    assert!(core.assign(12_288));
    let mut saved = body_of(&encode(core.checkpoint_body()));
    assert_eq!(saved["driver"]["requests"][0]["call"]["option_id"], "model");
    for guarded in [true, false] {
        // The golden starts Guarded. After the mode step both launches
        // can have the same outstanding call and the same reported mode.
        saved["plan"]["guarded"] = json!(guarded);
        for interruption in ["gap", "closed", "stop"] {
            let mut core = adopted(&blob_of(&saved));
            let pending = snapshot_of(&core).pending.unwrap();
            assert_eq!(pending.id, 7);
            assert_eq!(snapshot_of(&core).queued_prompts.len(), 1);
            let (start, bytes) = core.next_unsent().unwrap();
            match interruption {
                "gap" => core.on_gap(0, 1, 3_000),
                "closed" => {
                    core.reconcile(&info(start + bytes.len() as u64, start, StdinState::Closed))
                }
                "stop" => {
                    core.on_input(
                        DirectAgentInput::Stop {
                            target: StopTarget::Pending { id: pending.id },
                        },
                        3_000,
                    )
                    .unwrap();
                    if guarded {
                        assert_eq!(snapshot_of(&core).pending, Some(pending));
                        assert_eq!(snapshot_of(&core).queued_prompts.len(), 1);
                        continue;
                    }
                }
                _ => unreachable!(),
            }
            let body = core.checkpoint_body();
            assert_eq!(body.driver["session_id"], "conv-2");
            assert!(snapshot_of(&core).pending.is_none());
            if guarded {
                assert!(
                    matches!(core.status().phase, DriverPhase::Failed(_)),
                    "{interruption}"
                );
                assert!(body.runtime.intents.iter().all(|i| i.prompt_id.is_none()));
            } else {
                assert_eq!(core.status().phase, DriverPhase::Ready);
                assert!(
                    core.take_fresh().iter().any(|event| matches!(event,
                        DirectAgentOutput::Notice { text, .. } if text.contains("model or effort")
                    )),
                    "{interruption}"
                );
            }
        }
    }
}

/// Exercise both halves of admission. A driver can reject an impossible
/// combination of fields even when the header admits each separately.
fn accepts_driver(kind: AgentKind, blob: &[u8]) -> bool {
    decode(blob)
        .and_then(|saved| restore_driver(kind, &saved.protocol, saved.driver))
        .is_ok()
}

/// Even an explicit null belongs to the format that introduced the key.
/// The new tool loss cause can outlive the clear, so gate it separately.
#[test]
fn clear_state_requires_format_twenty_and_acp() {
    let opening = body_of(&encode(clearing_core(false).checkpoint_body()));
    let clear = &opening["driver"]["clear"];
    assert_eq!(clear["id"], 5);
    for format in FORMAT_V1..FORMAT_V20 {
        let mut body = golden_mid_turn(format, false);
        assert!(decode(&blob_in(format, &body)).is_ok());
        for value in [Value::Null, clear.clone()] {
            body["driver"]["clear"] = value;
            assert!(decode(&blob_in(format, &body)).is_err(), "format {format}");
        }
        body["driver"].as_object_mut().unwrap().remove("clear");
        // Serde also accepts a unit variant as a one-key object.
        for loss in [json!("clear_setup"), json!({"clear_setup":null})] {
            body["driver"]["tool_state_lost"] = loss;
            assert!(decode(&blob_in(format, &body)).is_err(), "format {format}");
        }
    }
    for (kind, name) in [
        (AgentKind::CodexDirect, "codex-initial"),
        (AgentKind::ClaudeDirect, "claude-initial"),
    ] {
        let mut body =
            body_of(&std::fs::read(golden_dir(FORMAT_V20).join(format!("{name}.blob"))).unwrap());
        assert!(accepts_driver(kind, &blob_of(&body)));
        for value in [Value::Null, clear.clone()] {
            body["driver"]["clear"] = value;
            assert!(!accepts_driver(kind, &blob_of(&body)));
        }
    }
}

/// A list of prompts in an older checkpoint would name messages its writer
/// could only have sent apart, and one that repeats a prompt or belongs to
/// something else would settle prompts nobody sent.
///
/// Spec: the unwritten message of each driver that carries two prompts
/// restores in format 21. The same body under format 20 is refused, and so
/// is one whose message lists nothing, repeats a prompt, lists more than
/// the queue could have held or isn't a prompt.
#[test]
fn shared_messages_require_format_21() {
    use crate::direct_agent::prompts::MAX_JOINED;
    for (kind, name) in [
        (AgentKind::AntigravityAcp, "together"),
        (AgentKind::CodexDirect, "codex-together"),
        (AgentKind::ClaudeDirect, "claude-together"),
    ] {
        let blob = written_fixtures()
            .into_iter()
            .find_map(|(n, blob)| (n == name).then_some(blob))
            .unwrap();
        let body = body_of(&blob);
        assert!(accepts_driver(kind, &blob), "{name}");
        assert!(decode(&blob_in(FORMAT_V20, &body)).is_err(), "{name}");
        let at = body["runtime"]["intents"]
            .as_array()
            .unwrap()
            .iter()
            .position(|i| i.get("joined").is_some())
            .unwrap();
        let first = body["runtime"]["intents"][at]["prompt_id"].clone();
        let many: Vec<String> = (0..=MAX_JOINED).map(|n| format!("p{n}")).collect();
        for (field, value) in [
            ("joined", json!([])),
            ("joined", json!([first])),
            ("joined", json!(["x", "x"])),
            ("joined", json!(many)),
            ("prompt_id", Value::Null),
        ] {
            let mut body = body.clone();
            body["runtime"]["intents"][at][field] = value.clone();
            assert!(
                !accepts_driver(kind, &blob_of(&body)),
                "{name} {field} {value}"
            );
        }
        // The driver's own list needs the newer format even when the
        // message is already written and out of the record.
        // The drivers check that with the record at hand, so restore the
        // whole run.
        let restores = |blob: &[u8]| {
            let saved = decode(blob).unwrap();
            let (driver, protocol) =
                restore_driver(kind, &saved.protocol, saved.driver.clone()).unwrap();
            Core::restore(saved, 0, driver, protocol).map(drop)
        };
        let mut written = body;
        written["runtime"]["intents"] = json!([]);
        assert!(restores(&blob_of(&written)).is_ok(), "{name}");
        let refused = restores(&blob_in(FORMAT_V20, &written));
        assert!(
            matches!(&refused, Err(Unreadable::Body(why)) if why.contains("format 21")),
            "{name}: {refused:?}"
        );
    }
}

/// An older supervisor never held prompts behind a command, so a file that
/// says so under its format is damaged or mislabelled. Reading it anyway
/// would keep the prompts of a run it doesn't describe waiting.
///
/// Spec: a turn that holds back the command behind it restores in format
/// 21. The same run under format 20 is refused, naming the format it needs.
#[test]
fn a_held_command_requires_format_21() {
    let restores = |blob: &[u8]| {
        let saved = decode(blob).unwrap();
        let (driver, protocol) = restore_driver(
            AgentKind::AntigravityAcp,
            &saved.protocol,
            saved.driver.clone(),
        )
        .unwrap();
        Core::restore(saved, 0, driver, protocol).map(drop)
    };
    let blob = encode(command_waiting().checkpoint_body());
    let body = body_of(&blob);
    assert_eq!(body["driver"]["turn"]["holds_rest"], true);
    assert!(restores(&blob).is_ok());
    let refused = restores(&blob_in(FORMAT_V20, &body));
    assert!(
        matches!(&refused, Err(Unreadable::Body(why)) if why.contains("format 21")),
        "{refused:?}"
    );
}

/// The request ID is what Escape names. A stale ID, an aliased
/// conversation or conflicting work would leave adoption unable to tell
/// what it is safe to cancel or where the held prompt can go.
#[test]
fn a_clear_must_match_its_outstanding_request() {
    let accepts = |body: &Value| accepts_driver(AgentKind::AntigravityAcp, &blob_of(body));
    let mut opening = body_of(&encode(clearing_core(false).checkpoint_body()));
    assert!(accepts(&opening));
    opening["driver"]["clear"]["id"] = json!(4);
    assert!(!accepts(&opening));
    opening["driver"].as_object_mut().unwrap().remove("clear");
    assert!(!accepts(&opening));

    let good = body_of(&configuring_fixture(false));
    assert!(accepts(&good));
    let request = &good["driver"]["requests"][0];
    assert_eq!(request["id"], 7);
    let mut extra = request.clone();
    extra["id"] = json!(6);
    let mut user = extra.clone();
    user["call"]["startup"] = json!(false);
    let pending = golden_mid_turn(FORMAT_V19, false);
    let forms = body_of(&questions_fixture());
    for (path, value) in [
        ("/phase/t", json!("ready")),
        ("/requests", json!([])),
        ("/requests", json!([request, extra])),
        ("/requests", json!([request, user])),
        ("/turn", pending["driver"]["turn"].clone()),
        ("/permissions", pending["driver"]["permissions"].clone()),
        ("/questions", forms["driver"]["questions"].clone()),
        ("/clear/id", json!(7)),
        ("/clear/id", json!(8)),
        ("/clear/candidate/session_id", json!("conv-1")),
        ("/clear/candidate/session_id", json!("")),
        ("/clear/candidate/session_id", json!("x".repeat(129))),
        ("/clear/candidate/session_id", json!("bad\nid")),
    ] {
        let mut changed = good.clone();
        if path == "/questions" {
            changed["driver"]["questions"] = value;
        } else {
            *changed["driver"].pointer_mut(path).unwrap() = value;
        }
        assert!(!accepts(&changed), "{path}");
    }
}

/// Future stream fields in both menus and the command list must leave the
/// clear usable. The warning, repeated request and tool guard belong to
/// this candidate even though none appeared in the pre-switch snapshot.
#[test]
fn a_candidates_stream_fields_survive_an_upgrade() {
    let mut body = body_of(&configuring_fixture(true));
    let candidate = &mut body["driver"]["clear"]["candidate"];
    for key in ["settings", "update"] {
        candidate[key]["future"] = json!(true);
        candidate[key]["modes"][0]["future"] = json!(true);
        candidate[key]["config_options"][0]["future"] = json!(true);
    }
    candidate["commands"][0]["future"] = json!(true);
    let mut core = adopted(&blob_of(&body));
    assert!(core.driver_deadline_ms().is_none());
    assert!(snapshot_of(&core).meta.commands.is_empty());
    answer_clear(&mut core, 7, Some("model"), json!({}));
    assert_eq!(snapshot_of(&core).pending.unwrap().id, 5);
    assert!(core.assign(24_576));
    let repeat: Value = serde_json::from_slice(&core.next_unsent().unwrap().1).unwrap();
    assert_eq!(repeat["params"]["value"], "default");
    let mut core = adopted(&encode(core.checkpoint_body()));
    let mut options = fixture_options("default");
    options[1]["currentValue"] = json!("pro");
    answer_clear(&mut core, 8, Some("mode"), json!({"configOptions":options}));
    let snapshot = snapshot_of(&core);
    assert_eq!(snapshot.conversation, 1);
    assert_eq!(snapshot.meta.commands[0].name, "review");
    assert_eq!(snapshot.meta.current_mode.as_deref(), Some("default"));
    assert_eq!(
        core.checkpoint_body().driver["tool_state_lost"],
        "clear_setup"
    );
    let warning = body["driver"]["clear"]["candidate"]["warnings"][0]
        .as_str()
        .unwrap();
    assert!(core.take_fresh().iter().any(|event| matches!(
        event, DirectAgentOutput::Notice { kind: NoticeKind::Warning, text } if text == warning
    )));
    assert_eq!(write_one(&mut core)["params"]["sessionId"], "conv-2");
}

/// Damage to either saved menu costs the clear alone. A reply in the
/// journal cannot repair the evidence, even across another checkpoint
/// before replay finishes. Only settlement can release the waiting prompt.
#[test]
fn unreadable_settings_never_confirm_a_clear() {
    for key in ["settings", "update"] {
        for bad in [
            json!("broken"),
            json!([{"id":"x".repeat(farhelm_proto::direct_agent::DIRECT_AGENT_MAX_ID_BYTES + 1),"name":"bad"}]),
        ] {
            let mut body = body_of(&configuring_fixture(true));
            body["driver"]["clear"]["candidate"][key]["modes"] = bad;
            let mut core = adopted(&blob_of(&body));
            assert_eq!(snapshot_of(&core).queued_prompts.len(), 1);
            assert_eq!(core.driver_deadline_ms(), Some(0));
            answer_clear(
                &mut core,
                7,
                Some("model"),
                json!({"configOptions":fixture_options("auto")}),
            );
            assert!(core.delivered(), "no repeated request or prompt in replay");
            let saved = core.checkpoint_body();
            assert_eq!(saved.driver["requests"][0]["id"], 7);
            let mut core = adopted(&encode(saved));
            assert_eq!(core.driver_deadline_ms(), Some(0));
            assert_eq!(snapshot_of(&core).queued_prompts.len(), 1);
            core.settle_driver_deadline(3_000);
            assert!(core.driver_deadline_ms().is_none());
            assert!(snapshot_of(&core).pending.is_none());
            assert_eq!(core.status().conversation.as_deref(), Some("conv-1"));
            assert!(core.take_fresh().iter().any(|event| matches!(event,
                DirectAgentOutput::Notice {kind:NoticeKind::Warning,text}
                    if text.contains("not cleared") && text.contains("settings")
            )));
            let prompt = write_one(&mut core);
            assert_eq!(prompt["method"], "session/prompt");
            assert_eq!(prompt["params"]["sessionId"], "conv-1");
            assert_eq!(prompt["params"]["prompt"][0]["text"], "after the clear");
        }
    }
}

// ---- Prompt state across upgrades ---------------------------------------------

/// A viewer on an older build could get a prompt into the queue
/// before the new conversation had a name. Even across another
/// adoption only the later relay may reach the old conversation.
#[test]
fn a_failed_opening_keeps_legacy_prompts_out_of_the_old_conversation() {
    let mut body =
        body_of(&std::fs::read(golden_dir(FORMAT_V9).join("clear-opening.blob")).unwrap());
    body["driver"]["queued"] = json!([
        {"text":"keep this","attachments":[],"prompt_id":"old"},
        {"text":"take this back","attachments":[],"prompt_id":"back"}
    ]);
    let mut core = adopted(&blob_in(FORMAT_V9, &body));
    assert_eq!(snapshot_of(&core).queued_prompts.len(), 2);
    core.on_input(take_back("back"), 1011).unwrap();
    core.on_input(crate::direct_agent::acp::tests::prompt("relay"), 1012)
        .unwrap();
    let mut core = adopted(&encode(core.checkpoint_body()));
    assert_eq!(snapshot_of(&core).queued_prompts.len(), 2);
    stdout(
        &mut core,
        &line(json!({"id":5,"error":{"code":-1,"message":"no"}})),
        1013,
    );
    assert!(snapshot_of(&core).queued_prompts.is_empty());
    let state = core.checkpoint_body().runtime;
    assert_eq!(state.undelivered.0.len(), 1);
    assert_eq!(state.undelivered.0[0].text.as_deref(), Some("keep this"));
    assert!(!state.undelivered.0[0].uncertain);
    let prompts: Vec<_> = state
        .intents
        .iter()
        .filter(|i| i.kind == OutboundKind::Prompt)
        .collect();
    assert_eq!(prompts.len(), 1);
    let message: Value =
        serde_json::from_slice(&BASE64.decode(&prompts[0].bytes).unwrap()).unwrap();
    assert_eq!(message["params"]["prompt"][0]["text"], "relay");
    assert_eq!(message["params"]["sessionId"], "conv-1");
}

/// An older echo has no ID. A write and a second checkpoint remove
/// the intent, so the adjacent turn is the last link to its text.
#[test]
fn an_idless_echo_survives_the_write_of_a_migrated_prompt() {
    let mut core = turn_core();
    core.assign(0);
    let mut body = body_of(&encode(core.checkpoint_body()));
    remove_prompt_record(&mut body);
    for event in body["runtime"]["transcript"].as_array_mut().unwrap() {
        event.as_object_mut().unwrap().remove("prompt_id");
    }
    let mut core = adopted(&blob_in(FORMAT_V9, &body));
    core.reconcile(&info(0, 0, StdinState::Open));
    assert!(core.assign(0));
    while let Some((start, bytes)) = core.next_unsent() {
        core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
    }
    assert!(core.delivered());
    let mut core = adopted(&encode(core.checkpoint_body()));
    assert_eq!(core.checkpoint_body().runtime.record.unread(), 1);
    core.on_exited(agent_host::protocol::ChildExit::Code(1), 9, false);
    let list = core.checkpoint_body().runtime.undelivered;
    assert_eq!(list.0.len(), 1);
    assert_eq!(list.0[0].text.as_deref(), Some("go"));
    assert!(list.0[0].uncertain);
    assert_eq!(
        list.0[0].after,
        crate::direct_agent::prompts::After::LastWithoutId
    );
}

/// Formats through 6 could fill every byte of the queue before IDs
/// existed. An upgrade must preserve its measure and give a prompt the
/// same ID each time the same checkpoint is read.
#[test]
fn legacy_queue_at_its_byte_limit_keeps_its_derived_ids() {
    use farhelm_proto::direct_agent::{DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES, queued_prompt_bytes};
    let mut body = golden_mid_turn(FORMAT_V6, false);
    let bytes = DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES - queued_prompt_bytes("", &[], &[], None);
    let text = "x".repeat(bytes);
    assert_eq!(
        queued_prompt_bytes(&text, &[], &[], None),
        DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES
    );
    body["driver"]["queued"] = json!([{"text":text, "attachments":[]}]);
    let old = blob_in(FORMAT_V6, &body);
    let mut first = adopted(&old);
    let saved = first.checkpoint_body();
    let expected = saved.runtime.record.clone();
    let waiting = &expected.entries.last().unwrap().prompt_id;
    assert!(waiting.starts_with("held-"));
    assert!(saved.driver["queued"][0].get("prompt_id").is_none());
    assert_eq!(adopted(&old).checkpoint_body().runtime.record, expected);
    let mut next = adopted(&encode(saved));
    assert_eq!(next.checkpoint_body().runtime.record, expected);
    let queued = snapshot_of(&next).queued_prompts;
    assert_eq!(queued[0].text, text);
    assert_eq!(&queued[0].prompt_id, waiting);
    assert_eq!(
        queued[0].checkpoint_bytes,
        DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES
    );
    next.on_input(take_back(&queued[0].prompt_id), 5).unwrap();
    assert_eq!(
        next.checkpoint_body()
            .runtime
            .record
            .get(waiting)
            .unwrap()
            .state,
        crate::direct_agent::prompts::PromptState::TakenBack
    );
}

/// An older sender could repeat IDs. A second adoption must preserve
/// the distinction between identical waiting prompts, and the original
/// ID on an unwritten prompt that already has an echo.
#[test]
fn old_repeated_ids_keep_distinct_places_in_the_queue() {
    let mut body = golden_mid_turn(FORMAT_V9, false);
    let held = body["driver"]["queued"][0].clone();
    body["driver"]["queued"] = json!([held, held]);
    let mut core = adopted(&blob_in(FORMAT_V9, &body));
    let saved = core.checkpoint_body();
    assert_eq!(
        saved.runtime.intents[0].prompt_id.as_deref(),
        Some("prompt-1")
    );
    let ids = saved
        .runtime
        .record
        .entries
        .iter()
        .map(|e| e.prompt_id.clone())
        .collect::<Vec<_>>();
    assert_eq!(ids[1], "prompt-2");
    assert_ne!(ids[1], ids[2]);
    let mut next = adopted(&encode(saved));
    let held = snapshot_of(&next).queued_prompts;
    assert_eq!(held[0].prompt_id, ids[1]);
    assert_eq!(held[1].prompt_id, ids[2]);
    // The saved slot lost its duplicate ID. The record alone carries
    // the replacement, so only the first slot pays for an ID.
    assert!(held[0].checkpoint_bytes > held[1].checkpoint_bytes);
    // Move the derived ID to the head and add a modern entry. A new
    // adoption must get the ID from the record, not its new position.
    next.on_input(take_back(&held[0].prompt_id), 7).unwrap();
    next.on_input(crate::direct_agent::acp::tests::prompt("later"), 8)
        .unwrap();
    let mut again = adopted(&encode(next.checkpoint_body()));
    let moved = snapshot_of(&again).queued_prompts;
    assert_eq!(moved.len(), 2);
    assert_eq!(moved[0], held[1]);
    assert_eq!(moved[1].text, "later");
    again.on_input(take_back(&held[1].prompt_id), 9).unwrap();
    let record = again.checkpoint_body().runtime.record;
    assert!(!record.get(&ids[1]).unwrap().open());
    assert!(!record.get(&ids[2]).unwrap().open());
    assert!(record.get(&moved[1].prompt_id).unwrap().open());
}

/// An older supervisor can have trimmed the echo before the update.
/// The unanswered request still names two files, one of them a recording.
/// A second adoption must keep that count without needing the echo back.
#[test]
fn a_legacy_prompt_without_its_echo_keeps_the_file_count() {
    let mut body = golden_mid_turn(FORMAT_V9, false);
    let rows = body["runtime"]["transcript"].as_array_mut().unwrap();
    assert!(
        rows.iter().any(|row| row["prompt_id"] == "prompt-1"
            && row["attachments"].as_array().unwrap().len() == 2)
    );
    rows.clear();
    let mut legacy = adopted(&blob_in(FORMAT_V9, &body));
    let mut again = adopted(&encode(legacy.checkpoint_body()));
    let record = again.checkpoint_body().runtime.record;
    assert_eq!(record.entries[0].missing_files, 2);
}

/// A pre-10 checkpoint forgot the first turn when another prompt
/// split it. Even after checkpointing again, text following the second
/// write might belong to the first turn. The second reply settles it.
#[test]
fn a_legacy_split_cannot_prove_a_read_from_text() {
    let mut core = turn_core();
    core.assign(0);
    let mut next = 0;
    while let Some((start, bytes)) = core.next_unsent() {
        next = start + bytes.len() as u64;
        core.acknowledged(next, InputOutcome::Written);
    }
    core.on_input(crate::direct_agent::acp::tests::prompt("also this"), 5)
        .unwrap();
    assert!(core.assign(next));
    let mut body = body_of(&encode(core.checkpoint_body()));
    assert_eq!(body["driver"]["prompt_requests"][1]["split"], 2);
    assert_eq!(body["runtime"]["intents"].as_array().unwrap().len(), 1);
    remove_prompt_record(&mut body);
    let mut legacy = adopted(&blob_in(FORMAT_V9, &body));
    let mut core = adopted(&encode(legacy.checkpoint_body()));
    assert_eq!(
        core.checkpoint_body().runtime.record.entries[0].legacy_turn,
        Some(2)
    );
    core.reconcile(&info(next, next, StdinState::Open));
    assert!(core.assign(next));
    let (start, bytes) = core.next_unsent().unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&bytes).unwrap()["id"], 3);
    core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
    assert_eq!(core.checkpoint_body().runtime.record.unread(), 1);
    stdout(
        &mut core,
        &line(json!({
            "jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":{
                "sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"late"}
            }}
        })),
        6,
    );
    assert_eq!(core.checkpoint_body().runtime.record.unread(), 1);
    stdout(&mut core, &line(json!({"id":3,"result":{}})), 7);
    assert_eq!(core.checkpoint_body().runtime.record.unread(), 0);
}

/// The previous sender could fill the write-ahead record with short
/// prompts. Grandfather those promises, including across a second
/// restart. Even a confirmed write isn't evidence of a read.
#[test]
fn legacy_prompts_survive_a_second_adoption_above_the_read_limit() {
    use crate::direct_agent::prompts::{After, PromptState, Undelivered};
    use farhelm_proto::direct_agent::{DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES, queued_prompt_bytes};
    let mut body = golden_mid_turn(FORMAT_V9, false);
    let count = MAX_INTENTS;
    let size = MAX_INTENT_BYTES / count;
    let intents = (0..count)
        .map(|i| {
            let mut bytes =
                serde_json::to_vec(&json!({"jsonrpc":"2.0","id":i+3,"method":"session/prompt",
            "params":{"sessionId":"conv-1","prompt":[{"type":"text","text":"pending"}]}}))
                .unwrap();
            bytes.resize(size - 1, b' ');
            bytes.push(b'\n');
            json!({"start":i*size,"kind":"prompt","bytes":base64(&bytes)})
        })
        .collect::<Vec<_>>();
    body["runtime"]["intents"] = json!(intents);
    body["runtime"]["transcript"] = json!([]);
    body["driver"]["next_id"] = json!(count + 3);
    body["driver"]["next_turn"] = json!(count + 1);
    body["driver"]["turn"]["turn"] = json!(count);
    body["driver"]["turn"]["rpc_id"] = json!(count + 2);
    body["driver"]["requests"][0] = json!({"call":{"t":"prompt","turn":count},"id":count+2});
    let room = DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES / 16 - queued_prompt_bytes("", &[], &[], None);
    body["driver"]["queued"] = json!(vec![json!({"text":"x".repeat(room),"attachments":[]}); 16]);
    let mut core = adopted(&blob_in(FORMAT_V9, &body));
    core.reconcile(&info(0, 0, StdinState::Open));
    assert!(core.assign(0));
    let mut saved = core.checkpoint_body();
    assert_eq!(saved.runtime.record.unread(), count);
    assert_eq!(saved.runtime.record.entries.len(), count + 16);

    // Fill the other non-sheddable budgets too. This is deliberately
    // larger than the record the new admission check can produce.
    for i in 0..64 {
        let id = format!("old-{i}");
        saved.runtime.record.accept(id.clone(), 0);
        saved.runtime.record.change(&id, PromptState::TakenBack, 0);
    }
    saved.runtime.stdout_partial = base64(&vec![b'x'; MAX_PARTIAL]);
    saved.runtime.stderr_partial = base64(&[b'x'; 4096]);
    let list = &mut saved.runtime.undelivered;
    for i in 0..128 {
        list.0.push(Undelivered {
            prompt_id: format!("lost-{i}"),
            synthetic: false,
            text: Some(String::new()),
            attachments: vec![],
            missing_files: 0,
            uncertain: false,
            after: After::First,
        });
    }
    let padding = 1024 * 1024 - serde_json::to_vec(&list).unwrap().len();
    list.0[0].text = Some("x".repeat(padding));
    assert_eq!(serde_json::to_vec(&list).unwrap().len(), 1024 * 1024);
    let blob = encode(saved);
    assert!(blob.len() <= CHECKPOINT_BUDGET, "{} bytes", blob.len());
    let mut again = adopted(&blob);
    again.reconcile(&info(
        MAX_INTENT_BYTES as u64,
        MAX_INTENT_BYTES as u64,
        StdinState::Open,
    ));
    assert!(again.delivered());
    assert_eq!(again.checkpoint_body().runtime.record.unread(), count);
    let next = encode(again.checkpoint_body());
    let mut still_open = adopted(&next);
    assert_eq!(still_open.checkpoint_body().runtime.record.unread(), count);
    assert_eq!(
        still_open
            .on_input(crate::direct_agent::acp::tests::prompt("one more"), 8)
            .unwrap_err(),
        "the agent is not reading its input"
    );
}

/// None of format 10's evidence can be silently ignored under an old
/// header. Corruption of one ID must not settle another prompt.
#[test]
fn only_format_ten_can_hold_the_prompt_record() {
    let clean = body_of(&encode(mid_turn_core().checkpoint_body()));
    for format in FORMAT_V1..FORMAT_V10 {
        let old = golden_mid_turn(format, false);
        assert!(decode(&blob_in(format, &old)).is_ok());
        for pointer in [
            "/runtime/record",
            "/runtime/undelivered",
            "/runtime/conversation",
            "/runtime/intents/0/prompt_id",
            "/driver/turn/prompt_id",
            "/driver/prompt_requests",
        ] {
            let (path, key) = pointer.rsplit_once('/').unwrap();
            let mut bad = old.clone();
            let field = clean.pointer(pointer).unwrap();
            bad.pointer_mut(path).unwrap()[key] = field.clone();
            assert!(
                decode(&blob_in(format, &bad)).is_err(),
                "{format}: {pointer}"
            );
        }
    }
    let mut bad = clean.clone();
    bad["runtime"]["record"]["entries"][1]["prompt_id"] = json!("prompt-1");
    assert!(decode(&blob_of(&bad)).is_err());
    let mut bad = clean.clone();
    bad["runtime"]["record"]["entries"][0]["unknown"] = json!(false);
    assert!(decode(&blob_of(&bad)).is_err());
    let lost =
        json!({"prompt_id":"lost","text":"a","attachments":[],"uncertain":true,"after":"First"});
    let mut good = clean.clone();
    good["runtime"]["undelivered"] = json!([lost]);
    assert!(decode(&blob_of(&good)).is_ok());
    good["runtime"]["undelivered"] = json!([lost, lost]);
    assert!(decode(&blob_of(&good)).is_err());
    good["runtime"]["undelivered"] = json!([lost]);
    good["runtime"]["undelivered"][0]["text"] = json!("x".repeat(1024 * 1024));
    assert!(decode(&blob_of(&good)).is_err());
}

/// Serde defaults must never make a newer field valid in an old
/// checkpoint. Check null and explicit defaults as well as real IDs,
/// starting from each shipped writer's own readable body.
#[test]
fn older_headers_refuse_codex_state() {
    for format in FORMAT_V1..FORMAT_V11 {
        let original = golden_mid_turn(format, false);
        assert!(decode(&blob_in(format, &original)).is_ok());
        for (path, field, value) in [
            ("", "protocol", json!("codex")),
            ("/plan", "guarded_reviewer", Value::Null),
            ("/plan", "guarded_reviewer", json!("auto_review")),
            ("/runtime/intents/0", "client_user_message_id", Value::Null),
            (
                "/runtime/intents/0",
                "client_user_message_id",
                json!("message"),
            ),
            ("/driver/queued/0", "intent", json!("default")),
            ("/driver/queued/0", "steer_turn", Value::Null),
        ] {
            let mut changed = original.clone();
            changed
                .pointer_mut(path)
                .expect("fixture covers this field")[field] = value;
            assert!(
                decode(&blob_in(format, &changed)).is_err(),
                "{format} admitted {field}"
            );
        }
    }
    let mut body = golden_mid_turn(FORMAT_V10, false);
    body["runtime"]["record"]["entries"][1]["state"] = json!("Refused");
    assert!(decode(&blob_in(FORMAT_V10, &body)).is_err());
    assert!(decode(&blob_in(FORMAT_V11, &body)).is_ok());
}

/// The old writer could save an accepted start, but never a read.
/// Check field presence before defaults make new state look old.
#[test]
fn switch_checks_require_format_twelve() {
    let mut body = body_of(&encode(codex_switch().checkpoint_body()));
    remove_prompt_waits(&mut body);
    let read = body["driver"]["pending"].take();
    body["driver"]["pending"] = json!([]);
    let sent = body["driver"]["settings"]["sent"].as_object_mut().unwrap();
    assert!(sent.remove("before").is_some());
    assert!(sent.remove("check").is_some());
    assert!(decode(&blob_in(FORMAT_V11, &body)).is_ok());
    for format in FORMAT_V12..=FORMAT_V22 {
        assert!(
            decode(&blob_in(format, &body)).is_err(),
            "format {format} must name the check"
        );
    }
    for (path, key) in [
        ("/driver/settings", "unverified"),
        ("/driver/settings", "retry_model"),
        ("/driver/settings/sent", "before"),
        ("/driver/settings/sent", "check"),
    ] {
        for value in [Value::Null, json!(false), json!(0), json!([]), json!("")] {
            let mut changed = body.clone();
            changed.pointer_mut(path).unwrap()[key] = value;
            assert!(decode(&blob_in(FORMAT_V11, &changed)).is_err(), "{key}");
        }
    }
    body["driver"]["pending"] = read;
    for call in [json!("SwitchRead"), json!({"SwitchRead":null})] {
        body["driver"]["pending"][0]["call"] = call;
        assert!(decode(&blob_in(FORMAT_V11, &body)).is_err());
    }
}

/// An old header cannot name even a null reading. With a new header a
/// broken reading must cost only the display, preserving the turn and
/// queued prompt without making the rest of Settings permissive.
#[test]
fn codex_context_requires_format_thirteen() {
    let mut body = body_of(&encode(codex_turn().checkpoint_body()));
    remove_prompt_waits(&mut body);
    assert!(body["driver"]["settings"].get("context").is_none());
    let expected = restored("codex-context", &blob_of(&body));
    assert!(matches!(&expected.0, DirectAgentOutput::Snapshot(s) if s.meta.context.is_none()));
    for format in [FORMAT_V11, FORMAT_V12] {
        assert_eq!(restored("codex-context", &blob_in(format, &body)), expected);
        for flag in [Value::Null, json!(false), json!(true)] {
            let mut changed = body.clone();
            changed["driver"]["settings"]["context_interrupted"] = flag;
            assert!(decode(&blob_in(format, &changed)).is_err());
        }
        for pair in [Value::Null, json!({"used":42000,"size":100000})] {
            let mut changed = body.clone();
            changed["driver"]["settings"]["context"] = pair;
            assert!(decode(&blob_in(format, &changed)).is_err());
        }
    }
    for pair in [
        Value::Null,
        json!([]),
        json!("42%"),
        json!({"used":1}),
        json!({"used":-1,"size":100}),
        json!({"used":42.5,"size":100}),
        json!({"used":1,"size":0}),
        json!({"used":101,"size":100}),
        json!({"used":42,"size":100,"unknown":true}),
    ] {
        body["driver"]["settings"]["context"] = pair;
        assert_eq!(restored("codex-context", &blob_of(&body)), expected);
    }
    body["driver"]["settings"]["unknown"] = Value::Null;
    assert!(restore_driver(AgentKind::CodexDirect, "codex", body["driver"].take()).is_err());
}

/// A read with no owner can block the queue forever. A read owned by
/// a different turn or thread could save the wrong pair for Restart.
#[test]
fn a_switch_read_requires_one_matching_call_and_owner() {
    let saved = codex_switch().checkpoint_body().driver;
    let valid = |driver| restore_driver(AgentKind::CodexDirect, "codex", driver).is_ok();
    assert!(valid(saved.clone()));
    for (key, value) in [
        ("id", json!(6)),
        ("root", json!("other")),
        ("turn", json!(2)),
        ("unknown", Value::Null),
    ] {
        let mut wrong = saved.clone();
        wrong["settings"]["sent"]["check"]["Reading"][key] = value;
        assert!(!valid(wrong), "{key}");
    }
    let mut extra = saved["pending"][0].clone();
    extra["id"] = json!(6);
    for pending in [json!([]), json!([saved["pending"][0], extra])] {
        let mut wrong = saved.clone();
        wrong["pending"] = pending;
        assert!(!valid(wrong));
    }
    let mut orphan = saved;
    orphan["settings"]["sent"] = Value::Null;
    assert!(!valid(orphan));
}

/// Format 11 never wrote either field. Reject their presence even when
/// applying the new reader's defaults would yield the same empty state.
#[test]
fn mcp_failures_require_format_twelve() {
    let original =
        body_of(&std::fs::read(golden_dir(FORMAT_V11).join("codex-initial.blob")).unwrap());
    assert!(decode(&blob_in(FORMAT_V11, &original)).is_ok());
    for key in ["mcp_failures", "early_mcp_failures"] {
        for value in [Value::Null, json!([])] {
            let mut body = original.clone();
            body["driver"][key] = value;
            assert!(decode(&blob_in(FORMAT_V11, &body)).is_err(), "{key}");
        }
    }
}

/// The supervisor cannot silently switch reviewers during adoption.
/// Only Guarded Codex can request automatic review, and this build
/// cannot establish the permissions needed for human review.
#[test]
fn adoption_refuses_an_unsupported_reviewer() {
    let mut body = body_of(&codex_initial());
    assert!(decode(&blob_of(&body)).is_ok());
    body["plan"]["guarded_reviewer"] = json!("user");
    assert!(decode(&blob_of(&body)).is_err());
    body["plan"]["guarded_reviewer"] = json!("auto_review");
    body["plan"]["guarded"] = json!(false);
    assert!(decode(&blob_of(&body)).is_err());
    let mut acp = golden_mid_turn(FORMAT_V10, false);
    assert!(decode(&blob_of(&acp)).is_ok());
    acp["plan"]["guarded_reviewer"] = json!("auto_review");
    assert!(decode(&blob_of(&acp)).is_err());
}

/// An explicit queue request and a held steer can carry identical
/// text. Adoption must preserve which can still start another turn.
#[test]
fn queued_prompt_keeps_its_intent_and_target() {
    use crate::direct_agent::prompts::{PromptIntent, QueuedPrompt};

    for (field, value, intent, target) in [
        ("intent", json!("queue"), PromptIntent::Queue, None),
        ("steer_turn", json!(7), PromptIntent::Default, Some(7)),
    ] {
        let mut saved = json!({"text":"again","attachments":[],"prompt_id":"one"});
        saved[field] = value;
        let prompt: QueuedPrompt = serde_json::from_value(saved.clone()).expect("queued prompt");
        assert_eq!((prompt.intent, prompt.steer_turn), (intent, target));
        assert_eq!(serde_json::to_value(&prompt).unwrap(), saved);
        assert_eq!(prompt.bytes(), serde_json::to_vec(&saved).unwrap().len());
    }
}

/// The launch and the checkpoint must independently agree on the
/// protocol. A wrong protocol could feed saved input to another driver.
/// A newer driver's unknown fields must also leave the host untouched.
#[test]
fn a_codex_checkpoint_requires_the_matching_driver() {
    let saved = decode(&codex_initial()).expect("Codex launch");
    assert_eq!(saved.protocol, "codex");
    assert_eq!(
        saved.plan.guarded_reviewer,
        Some(farhelm_proto::GuardedReviewer::AutoReview)
    );
    assert!(
        restore_driver(
            AgentKind::CodexDirect,
            &saved.protocol,
            saved.driver.clone()
        )
        .is_ok()
    );
    assert!(
        restore_driver(
            AgentKind::AntigravityAcp,
            &saved.protocol,
            saved.driver.clone()
        )
        .is_err()
    );
    assert!(restore_driver(AgentKind::CodexDirect, "acp", saved.driver.clone()).is_err());
    let mut unknown = saved.driver;
    unknown["newer_field"] = Value::Null;
    assert!(restore_driver(AgentKind::CodexDirect, &saved.protocol, unknown).is_err());
}

/// The write-ahead record needs both IDs while the host might still
/// write the prompt. Repeated text is no evidence of identity. Exercise
/// just the shared decoder here, before driver-specific reconciliation.
#[test]
fn codex_prompt_writes_require_distinct_client_message_ids() {
    let mut body = body_of(&codex_initial());
    let intent = json!({
        "start": null, "bytes": base64(b"{}\n"), "kind":"prompt",
        "prompt_id":"one", "client_user_message_id":"abc"
    });
    body["runtime"]["intents"] = json!([intent]);
    let decoded = decode(&blob_of(&body)).expect("both prompt IDs");
    assert_eq!(
        decoded.intents[0].client_user_message_id.as_deref(),
        Some("abc")
    );
    for invalid in [Value::Null, json!(""), json!("one")] {
        body["runtime"]["intents"][0]["client_user_message_id"] = invalid;
        assert!(decode(&blob_of(&body)).is_err());
    }
    body["runtime"]["intents"][0]
        .as_object_mut()
        .unwrap()
        .remove("client_user_message_id");
    assert!(decode(&blob_of(&body)).is_err());
    body["runtime"]["intents"] = json!([intent, intent]);
    body["runtime"]["intents"][1]["prompt_id"] = json!("two");
    assert!(decode(&blob_of(&body)).is_err());
    body["runtime"]["intents"][1]["client_user_message_id"] = json!("def");
    assert!(decode(&blob_of(&body)).is_ok());
}

// ---- Hostile blobs ----------------------------------------------------------------------

/// An older header cannot authorize an interpretation of new history.
/// The round trip keeps distinct reasons for the warning without
/// introducing a viewer identity or a replayable command.
#[test]
fn permission_history_requires_format_fourteen() {
    let mut saved = mid_turn_core().checkpoint_body();
    let history = PermissionHistory {
        last_request: Some([17; 16]),
        observed_unrestricted: true,
        accepted_unrestricted: false,
        possible_bypass: true,
    };
    saved.runtime.permission_history = Some(history);
    let bytes = encode(saved);
    assert_eq!(decode(&bytes).unwrap().permission_history, Some(history));
    let mut body = body_of(&bytes);
    // Isolate the history gate from the driver's own format-14 gate.
    remove_replay_policy(&mut body);
    body["driver"].as_object_mut().unwrap().remove("live_modes");
    assert!(decode(&blob_in(FORMAT_V13, &body)).is_err());
    body["runtime"]["permission_history"] = json!(null);
    assert!(decode(&blob_in(FORMAT_V13, &body)).is_err());
    assert!(decode(&blob_of(&body)).is_err());
    body["runtime"]
        .as_object_mut()
        .unwrap()
        .remove("permission_history");
    assert_eq!(
        decode(&blob_in(FORMAT_V13, &body))
            .unwrap()
            .permission_history,
        None
    );
}

/// A launch's sender first became part of the Claude checkpoint. Older plans
/// must reject even a default value before serde can erase its presence.
#[test]
fn launch_prompt_source_requires_format_fifteen() {
    let mut body = body_of(&encode(mid_turn_core().checkpoint_body()));
    remove_replay_policy(&mut body);
    assert!(decode(&blob_in(FORMAT_V14, &body)).is_ok());
    for value in [false, true] {
        body["plan"]["synthetic_prompt"] = json!(value);
        assert!(decode(&blob_in(FORMAT_V14, &body)).is_err());
    }
    assert!(
        decode(&blob_of(&body)).is_err(),
        "an ACP launch cannot claim a Claude prompt"
    );
    body["plan"]
        .as_object_mut()
        .unwrap()
        .remove("synthetic_prompt");
    assert!(decode(&blob_of(&body)).is_ok());
    body["driver"]["queued"][0]["synthetic"] = json!(true);
    assert!(decode(&blob_of(&body)).is_err());

    let mut claude = body_of(include_bytes!(
        "../../../tests/fixtures/direct-agent-checkpoint/v15/claude-initial.blob"
    ));
    claude["plan"]["synthetic_prompt"] = json!(true);
    assert!(decode(&blob_of(&claude)).unwrap().plan.synthetic_prompt);

    let mut codex = body_of(include_bytes!(
        "../../../tests/fixtures/direct-agent-checkpoint/v15/codex-initial.blob"
    ));
    codex["driver"]["input"]["queue"] = json!([{"text":"hello","attachments":[]}]);
    assert!(decode(&blob_of(&codex)).is_ok());
    codex["driver"]["input"]["queue"][0]["synthetic"] = json!(false);
    assert!(decode(&blob_of(&codex)).is_err());

    let mut old = body_of(&encode(mid_turn_core().checkpoint_body()));
    remove_replay_policy(&mut old);
    old["runtime"]["undelivered"] =
        json!([{"prompt_id":"lost","text":"a","attachments":[],"uncertain":true,"after":"First"}]);
    assert!(decode(&blob_in(FORMAT_V14, &old)).is_ok());
    old["runtime"]["undelivered"][0]["synthetic"] = json!(false);
    assert!(decode(&blob_in(FORMAT_V14, &old)).is_err());
}

/// The old opening order is part of the run, even on a host that
/// hasn't yet sent initialize. A new supervisor must not infer a
/// different policy from the empty transcript of an older run.
#[test]
fn adopting_an_old_cold_restart_still_prefers_resume() {
    let mut body = body_of(&cold_restart());
    remove_replay_policy(&mut body);
    let mut core = adopted(&blob_in(FORMAT_V15, &body));
    assert!(core.begin(1));
    assert_eq!(write_one(&mut core)["method"], "initialize");
    offer_resume_and_load(&mut core);
    let request = write_one(&mut core);
    assert_eq!(request["method"], "session/resume");
    assert_eq!(request["params"]["sessionId"], "conv-1");
}

/// Pin the format 16 spelling independently of the current writer.
/// The interrupted policy must survive before initialize, when there
/// is no pending opening call to show which method to try first.
#[test]
fn format_16_remembers_an_interruption_before_initialize() {
    let mut body = body_of(&cold_restart());
    body["driver"]["replay_policy"] = json!("interrupted");
    body["driver"]["interrupted_load"] = json!("conv-1");
    let mut core = adopted(&blob_in(FORMAT_V16, &body));
    // A warm retry also resumes first. Only a cold one asks for a
    // notice if the fallback replay comes back empty.
    assert_eq!(
        core.checkpoint_body().driver["replay_policy"],
        "interrupted"
    );
    assert!(core.begin(1));
    assert_eq!(write_one(&mut core)["method"], "initialize");
    offer_resume_and_load(&mut core);
    let request = write_one(&mut core);
    assert_eq!(request["method"], "session/resume");
    assert_eq!(request["params"]["sessionId"], "conv-1");
    // Confirm Guarded without offering a model switch that would keep
    // setup pending. The warning belongs to readiness, not the RPC.
    stdout(
        &mut core,
        &line(json!({"jsonrpc":"2.0","id":request["id"],"result":{
            "configOptions":[fixture_options("auto")[0]]
        }})),
        3,
    );
    assert_eq!(
        core.status().phase,
        crate::direct_agent::driver::DriverPhase::Ready
    );
    assert!(warned(&core.take_fresh(), "interrupted"));
}

/// A default, null or positional field still claims a newer format.
/// Start with a readable blob of each version so another field cannot
/// account for the rejection.
#[test]
fn restart_history_fields_require_format_16() {
    for format in FORMAT_V1..FORMAT_V16 {
        let blob = std::fs::read(golden_dir(format).join("initial.blob")).unwrap();
        let original = body_of(&blob);
        assert!(decode(&blob_in(format, &original)).is_ok());
        for (field, value) in [
            ("replay_policy", json!("ordinary")),
            ("replay_policy", json!(false)),
            ("interrupted_load", Value::Null),
        ] {
            let mut body = original.clone();
            body["driver"][field] = value;
            assert!(
                decode(&blob_in(format, &body)).is_err(),
                "{format}: {field}"
            );
        }
        let mut body = original;
        body["driver"]["requests"] = json!([{"id":1,"call":{"t":"resume_session"}}]);
        assert!(decode(&blob_in(format, &body)).is_ok());
        for request in [
            json!({"id":1,"call":{"t":"resume_session","after_load":null}}),
            json!([1,{"t":"resume_session","after_load":null}]),
            json!([1, ["resume_session", null]]),
        ] {
            body["driver"]["requests"][0] = request;
            assert!(
                decode(&blob_in(format, &body)).is_err(),
                "{format}: after_load"
            );
        }
    }
}

/// Advancing the shared header doesn't let ACP fields into the other
/// drivers. Their frozen state must still refuse unknown fields.
#[test]
fn only_acp_can_hold_restart_history_state() {
    for (kind, name) in [
        (AgentKind::CodexDirect, "codex-initial"),
        (AgentKind::ClaudeDirect, "claude-initial"),
    ] {
        let blob = std::fs::read(golden_dir(FORMAT_V16).join(format!("{name}.blob"))).unwrap();
        let saved = decode(&blob).unwrap();
        assert!(restore_driver(kind, &saved.protocol, saved.driver.clone()).is_ok());
        for (field, value) in [
            ("replay_policy", json!("ordinary")),
            ("interrupted_load", Value::Null),
        ] {
            let mut driver = saved.driver.clone();
            driver[field] = value;
            assert!(restore_driver(kind, &saved.protocol, driver).is_err());
        }
    }
}

/// A blob's body as JSON (every format's body is one JSON object).
fn body_of(blob: &[u8]) -> serde_json::Value {
    serde_json::from_slice(&blob[6..]).expect("a JSON body")
}

/// `body` under the header of the format this build writes.
fn blob_of(body: &serde_json::Value) -> Vec<u8> {
    blob_in(FORMAT_V22, body)
}

/// `body` under format `format`'s header, whatever the body holds.
fn blob_in(format: u16, body: &serde_json::Value) -> Vec<u8> {
    let mut blob = MAGIC.to_vec();
    blob.extend_from_slice(&format.to_be_bytes());
    blob.extend_from_slice(&serde_json::to_vec(body).expect("encodes"));
    blob
}

/// `body` as a supervisor that wrote `format` would have saved it. Only the
/// state that came with format 18 is taken out. A caller whose body holds
/// anything else newer than `format` removes it first.
pub(crate) fn encode_before_waits(format: u16, body: CheckpointV1Out) -> Vec<u8> {
    assert!(format < FORMAT_V18, "format 18 keeps these fields");
    let mut body = body_of(&encode(body));
    remove_prompt_waits(&mut body);
    blob_in(format, &body)
}

/// Before format 18 nothing said when the host took a prompt or whether an
/// ACP prompt went into an open turn.
fn remove_prompt_waits(body: &mut Value) {
    if let Some(entries) = body
        .pointer_mut("/runtime/record/entries")
        .and_then(Value::as_array_mut)
    {
        for entry in entries {
            entry.as_object_mut().unwrap().remove("taken_at_ms");
        }
    }
    if let Some(requests) = body
        .pointer_mut("/driver/prompt_requests")
        .and_then(Value::as_array_mut)
    {
        for request in requests {
            request.as_object_mut().unwrap().remove("into_open_turn");
        }
    }
}

/// Older writers didn't save the choice of opening method. The tests
/// using this helper never have a fallback resume outstanding.
fn remove_replay_policy(body: &mut Value) {
    remove_prompt_waits(body);
    let driver = body["driver"].as_object_mut().unwrap();
    driver.remove("replay_policy");
    driver.remove("interrupted_load");
}

/// Older permission fixtures predate both live mode tracking and
/// the choice of opening method. Their prompt support varies by header.
fn remove_permission_history(body: &mut Value) {
    remove_replay_policy(body);
    body["driver"].as_object_mut().unwrap().remove("live_modes");
    body["runtime"]
        .as_object_mut()
        .unwrap()
        .remove("permission_history");
}

/// Remove only the fields a pre-10 checkpoint couldn't contain, so
/// testing an older format's constraints still reaches those checks.
fn remove_prompt_record(body: &mut Value) {
    remove_permission_history(body);
    let runtime = body["runtime"].as_object_mut().unwrap();
    for field in ["record", "undelivered", "conversation"] {
        runtime.remove(field);
    }
    for intent in runtime["intents"].as_array_mut().unwrap() {
        intent.as_object_mut().unwrap().remove("prompt_id");
    }
    body["driver"]
        .as_object_mut()
        .unwrap()
        .remove("prompt_requests");
    if let Some(turn) = body["driver"]["turn"].as_object_mut() {
        turn.remove("prompt_id");
    }
}

/// These ACP writers saved the prompt record but neither permission
/// history nor an opening policy. Strip both before changing the header.
pub(in crate::direct_agent) fn before_permission_history(
    body: CheckpointV1Out,
    format: u16,
) -> Vec<u8> {
    assert!(matches!(format, FORMAT_V10 | FORMAT_V11));
    let mut saved = body_of(&encode(body));
    remove_permission_history(&mut saved);
    blob_in(format, &saved)
}

/// Write the same run as formats 8 and 9 would have, so adoption tests
/// can exercise choices older writers accepted without changing goldens.
pub(in crate::direct_agent) fn before_prompt_record(body: CheckpointV1Out, format: u16) -> Vec<u8> {
    assert!(matches!(format, FORMAT_V8 | FORMAT_V9));
    let mut saved = body_of(&encode(body));
    remove_prompt_record(&mut saved);
    blob_in(format, &saved)
}

/// Take the IDs off a driver state's waiting prompts, as a state written
/// before prompts had IDs holds them.
fn remove_waiting_ids(driver: &mut serde_json::Value) {
    for prompt in driver["queued"].as_array_mut().expect("a prompt queue") {
        prompt
            .as_object_mut()
            .expect("a prompt")
            .remove("prompt_id");
    }
}

/// Take the forms offer off a driver state, as every state written before
/// format 8 holds it: no older build offered forms, and an older header
/// over the mark is refused.
fn remove_forms_offer(driver: &mut serde_json::Value) {
    driver
        .as_object_mut()
        .expect("a driver object")
        .remove("forms_offered")
        .expect("premise: this build offers forms");
}

/// `body` (as this build writes it) with its ACP driver state in the shape
/// formats 1 and 2 wrote: its running calls listed in `open_tools` by
/// stream ID, no permission details or times, neither recordings nor IDs on
/// waiting prompts, and no forms offer (a body read from an older golden
/// has none to take off). Leave transcript fields for the reader to judge.
fn with_older_driver(mut body: serde_json::Value) -> serde_json::Value {
    remove_prompt_record(&mut body);
    remove_waiting_ids(&mut body["driver"]);
    let driver = body["driver"].as_object_mut().expect("a driver object");
    driver.remove("forms_offered");
    for prompt in driver
        .get_mut("queued")
        .and_then(Value::as_array_mut)
        .expect("a prompt queue")
    {
        prompt
            .as_object_mut()
            .expect("a prompt")
            .remove("recordings");
    }
    if let Some(permissions) = driver
        .get_mut("permissions")
        .and_then(serde_json::Value::as_array_mut)
    {
        for permission in permissions {
            if let Some(permission) = permission.as_object_mut() {
                permission.remove("details");
                permission.remove("requested_at_ms");
            }
        }
    }
    let calls = driver.remove("calls").expect("format 3 writes calls");
    driver.remove("run_tag").expect("format 3 writes run_tag");
    driver
        .remove("next_call")
        .expect("format 3 writes next_call");
    let running: Vec<serde_json::Value> = calls
        .as_array()
        .expect("a list")
        .iter()
        .filter(|call| call["running"] == json!(true))
        .map(|call| call["id"].clone())
        .collect();
    driver.insert("open_tools".to_string(), json!(running));
    body
}

/// The supervisor logs the diagnostic verbatim. An unexpected field can
/// contain private text, so log which decoder failed and where, even when
/// the bad field is in the separately decoded launch plan. The driver
/// restores from a JSON value, which has no source position to report.
#[test]
fn checkpoint_diagnostics_keep_positions_without_quoting_input() {
    let good = body_of(&encode(mid_turn_core().checkpoint_body()));
    assert!(decode(&blob_of(&good)).is_ok());
    for (part, decoder) in [("runtime", "checkpoint body"), ("plan", "launch plan")] {
        let mut body = good.clone();
        body[part]["private message"] = json!(true);
        let diagnostic = decode(&blob_of(&body)).unwrap_err().to_string();
        assert!(
            diagnostic.contains(&format!("{decoder} JSON error (Data) at line 1, column ")),
            "{diagnostic}"
        );
        assert!(!diagnostic.contains("private message"), "{diagnostic}");
    }
    let mut driver = good["driver"].clone();
    let restore = |driver| restore_driver(AgentKind::AntigravityAcp, "acp", driver);
    assert!(restore(driver.clone()).is_ok());
    driver["private message"] = json!(true);
    let diagnostic = restore(driver)
        .err()
        .expect("unknown driver field")
        .to_string();
    assert!(
        diagnostic.contains("ACP state JSON error (Data)"),
        "{diagnostic}"
    );
    assert!(!diagnostic.contains("private message"), "{diagnostic}");

    let mut codex = codex_switch().checkpoint_body().driver;
    assert!(restore_driver(AgentKind::CodexDirect, "codex", codex.clone()).is_ok());
    codex["next_id"] = json!("private message");
    let diagnostic = restore_driver(AgentKind::CodexDirect, "codex", codex)
        .err()
        .expect("invalid counter")
        .to_string();
    assert!(
        diagnostic.contains("Codex state JSON error (Data)"),
        "{diagnostic}"
    );
    assert!(!diagnostic.contains("private message"), "{diagnostic}");
}

/// One way to break a checkpoint body, applied to its JSON.
type Break = Box<dyn Fn(&mut serde_json::Value)>;

/// Why: a restored blob is untrusted (R-N3SAM, R-VTYRT, R-4QTDA); a blob
/// this build cannot read must be refused as unreadable, never half-read,
/// never a panic.
///
/// Specified: short, foreign, newer-format, non-object, unknown-field,
/// over-bound, overlapping and non-base64 blobs are each `Unreadable`; only
/// a format past 22 counts as a newer Farhelm's (format 0 is corruption).
#[test]
fn malformed_blobs_are_unreadable() {
    let good = encode(mid_turn_core().checkpoint_body());
    let good_body = body_of(&good);
    assert!(matches!(decode(b"FHD"), Err(Unreadable::Short(3))));
    assert!(matches!(decode(b"FHTS\x00\x01{}"), Err(Unreadable::Magic)));
    let mut newer = good.clone();
    newer[5] = 23;
    let Err(refusal) = decode(&newer) else {
        panic!("format 23 is unknown");
    };
    assert_eq!(refusal, Unreadable::Format(23));
    assert!(refusal.is_newer_format(), "format 23 is a newer writer's");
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
    // Collecting the plan as a JSON value before decoding its fields
    // would silently keep only the last model in this object.
    let plan = serde_json::to_string(&good_body["plan"]).expect("plan JSON");
    assert!(decode_plan(FORMAT_V4, &plan).is_ok());
    let duplicate = plan.replacen('{', r#"{"model":"other","#, 1);
    assert!(matches!(
        decode_plan(FORMAT_V4, &duplicate),
        Err(Unreadable::Body(_))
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
    let snapshot = json!({ "t": "snapshot", "phase": "starting", "run": "unknown", "conversation": 0, "meta": {}, "unexpected_reset": false });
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
        { "t": "turn_uncertain", "turn": 1 },
        // A damaged keyed event must not turn into a new legacy item.
        { "t": "assistant_text_delta", "item_id": "partial", "text": "broken" },
        { "t": "thought_delta", "text": "also kept" },
        { "t": "assistant_text_delta", "text": "y".repeat(3 * MAX_EVENT_BYTES) },
    ]);
    let restored = decode(&blob_of(&body)).expect("decodes");
    assert_eq!(
        restored.transcript[0],
        DirectAgentOutput::AssistantTextDelta {
            item_id: "i0123456789abcdef-0".into(),
            revision: 1,
            replace: false,
            observed_at_ms: None,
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
            item_id: "i0123456789abcdef-6".into(),
            revision: 1,
            replace: false,
            text: "also kept".to_string()
        }
    );
    assert!(restored.transcript.len() > 4, "the long event was split");
    for event in &restored.transcript {
        assert!(encoded_len(event) <= MAX_EVENT_BYTES);
        event.validate().expect("valid");
    }
}

/// A load can fail after adoption, putting back the set-aside history.
/// Neither history may borrow the other's item IDs. Continue the last
/// reply after adoption, then give a new thought its own key. A second
/// adoption must preserve the new keys and content revisions too.
#[test]
fn legacy_text_continues_across_adoption() {
    let mut body = body_of(&encode(turn_core().checkpoint_body()));
    let old = json!([
        {"t":"thought_delta", "text":"checking"},
        {"t":"assistant_text_delta", "text":"a"},
        {"t":"assistant_text_delta", "text":"b"}
    ]);
    let transcript = body["runtime"]["transcript"]
        .as_array_mut()
        .expect("turn has a transcript");
    let start = transcript.len();
    transcript.extend(old.as_array().unwrap().iter().cloned());
    body["runtime"]["set_aside"] = old;
    let blob = blob_of(&body);
    let restored = decode(&blob).expect("both histories decode");
    let aside = restored.set_aside.unwrap();
    assert_ne!(restored.transcript[start], aside[0]);
    assert_ne!(restored.transcript[start + 1], aside[1]);
    assert_eq!(restored.transcript, decode(&blob).unwrap().transcript);
    body["runtime"]["set_aside"] = Value::Null;
    let mut core = adopted(&blob_of(&body));
    let update = |role, text| {
        line(json!({
            "jsonrpc": "2.0", "method": "session/update",
            "params": {
                "sessionId": "s1",
                "update": {"sessionUpdate": role, "content": {"type": "text", "text": text}}
            }
        }))
    };
    stdout(&mut core, &update("agent_message_chunk", "c"), 5);
    stdout(&mut core, &update("agent_thought_chunk", "done"), 6);
    let events = snapshot_of(&core).transcript;
    let [
        DirectAgentOutput::ThoughtDelta { item_id: first, .. },
        DirectAgentOutput::AssistantTextDelta {
            item_id: reply,
            text,
            revision: 3,
            ..
        },
        DirectAgentOutput::ThoughtDelta {
            item_id: last,
            revision: 1,
            ..
        },
    ] = &events[start..]
    else {
        panic!("expected a continued reply between two thoughts: {events:?}");
    };
    assert_eq!(text, "abc");
    assert!(first != reply && first != last && reply != last);
    assert_eq!(
        events,
        snapshot_of(&adopted(&encode(core.checkpoint_body()))).transcript
    );
}

/// Why: a refusal of one viewer's input is never saved, but a checkpoint is
/// untrusted, and an `InputRefused` notice is a valid event on its own. In a
/// snapshot it is not (R-6A50T), so one that came back from a damaged
/// checkpoint would make every viewer refuse every attach to the session,
/// for good (R-HADPJ).
///
/// Specified: a core adopted from a checkpoint whose transcript holds one
/// between two pieces of a reply gives a snapshot that encodes, holds the
/// whole reply and no such notice.
#[test]
fn a_saved_input_refusal_never_reaches_a_snapshot() {
    let mut body = body_of(&encode(mid_turn_core().checkpoint_body()));
    body["runtime"]["transcript"] = json!([
        { "t": "assistant_text_delta", "text": "one ", "item_id":"prior", "revision":1, "replace":false },
        { "t": "notice", "kind": "input_refused", "text": "refused" },
        { "t": "assistant_text_delta", "text": "piece", "item_id":"prior", "revision":2, "replace":false },
    ]);
    let core = adopted(&blob_of(&body));
    core.snapshot().encode().expect("a viewer can read it");
    let transcript = snapshot_of(&core).transcript;
    assert!(
        transcript.contains(&DirectAgentOutput::AssistantTextDelta {
            item_id: "prior".into(),
            revision: 2,
            replace: false,
            observed_at_ms: None,
            text: "one piece".to_string(),
        }),
        "{transcript:?}"
    );
    assert!(!transcript.iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice {
            kind: NoticeKind::InputRefused,
            ..
        }
    )));
}

/// Why: a driver state is untrusted too; its lists must stay within the
/// bounds the driver keeps, and what it would show a viewer must validate.
///
/// Specified: too many pending requests, a pending permission request
/// with an invalid id, or a tool call count past the driver's bound (one
/// no writer reaches; at the top of the range the count would stop
/// advancing and repeat one ID, R-5B6V2) makes the checkpoint unreadable,
/// while a count at the bound restores; a checkpoint for another protocol, or for a kind
/// that runs in a terminal, is refused.
#[test]
fn a_hostile_driver_state_is_refused() {
    let good = body_of(&encode(mid_turn_core().checkpoint_body()));
    assert!(
        restore_driver(AgentKind::AntigravityAcp, "acp", good["driver"].clone()).is_ok(),
        "premise"
    );
    let counted = |count: u64| {
        let mut driver = good["driver"].clone();
        driver["next_call"] = json!(count);
        restore_driver(AgentKind::AntigravityAcp, "acp", driver)
    };
    use crate::direct_agent::acp::MAX_NEXT_CALL;
    assert!(counted(MAX_NEXT_CALL).is_ok(), "the bound itself");
    assert!(counted(MAX_NEXT_CALL + 1).is_err());
    assert!(counted(u64::MAX).is_err());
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
            good["driver"].clone(),
        )
        .is_err()
    );
    assert!(restore_driver(AgentKind::Claude, "acp", good["driver"].clone()).is_err());
}

/// All four earlier formats have pending requests but no request time.
/// Check the field itself, including null, against each real writer's
/// bytes so a refusal can't be explained by other changes to the format.
#[test]
fn permission_times_require_format_five() {
    for format in FORMAT_V1..=FORMAT_V4 {
        let golden = std::fs::read(golden_dir(format).join("mid-turn.blob")).expect("golden");
        let pending = snapshot_of(&adopted(&golden)).pending_permissions;
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].requested_at_ms, None);
        let mut body = body_of(&golden);
        for value in [Value::Null, json!(1006)] {
            body["driver"]["permissions"][0]["requested_at_ms"] = value;
            assert!(
                matches!(decode(&blob_in(format, &body)), Err(Unreadable::Body(_))),
                "format {format}"
            );
        }
    }
    // The transcript may no longer contain the request at adoption.
    let mut body = body_of(&encode(mid_turn_core().checkpoint_body()));
    assert_eq!(body["driver"]["permissions"][0]["requested_at_ms"], 1006);
    body["runtime"]["transcript"] = json!([]);
    let pending = snapshot_of(&adopted(&blob_of(&body))).pending_permissions;
    assert_eq!(pending[0].requested_at_ms, Some(1006));
}

/// A waiting prompt can still go to the agent. Reject a list that
/// couldn't have come from this writer, even if a serde default could
/// make an older queue entry with the field look like one without it.
#[test]
fn waiting_recordings_require_format_six_and_valid_metadata() {
    for format in FORMAT_V1..FORMAT_V6 {
        let golden = std::fs::read(golden_dir(format).join("mid-turn.blob")).expect("golden");
        let queued = snapshot_of(&adopted(&golden)).queued_prompts;
        assert_eq!(queued.len(), 1);
        assert!(queued[0].recordings.is_empty());
        for list in [
            Value::Null,
            json!([]),
            json!([{"attachment":0,"duration_ms":10}]),
        ] {
            let mut body = body_of(&golden);
            body["driver"]["queued"][0]["recordings"] = list.clone();
            assert!(
                matches!(decode(&blob_in(format, &body)), Err(Unreadable::Body(_))),
                "format {format}: {list}"
            );
            // Serde accepts positional structs too.
            body["driver"]["queued"][0] = json!(["then run the tests", [], list]);
            assert!(
                matches!(decode(&blob_in(format, &body)), Err(Unreadable::Body(_))),
                "positional format {format}: {list}"
            );
        }
    }

    let mut body = body_of(&encode(mid_turn_core().checkpoint_body()));
    assert_eq!(
        body["driver"]["queued"][0]["recordings"],
        json!([{"attachment":0,"duration_ms":8000,"instruction":{"start":0,"end":18}}])
    );
    let restore = |body: &Value| {
        let restored = decode(&blob_of(body))?;
        restore_driver(
            AgentKind::AntigravityAcp,
            &restored.protocol,
            restored.driver,
        )
    };
    assert!(restore(&body).is_ok());
    for list in [
        Value::Null,
        json!([{"attachment":0,"duration_ms":8000,"unknown":1}]),
        json!([{"attachment":1,"duration_ms":8000}]),
        json!([{"attachment":0,"duration_ms":8000,"instruction":{"start":0,"end":1000}}]),
    ] {
        body["driver"]["queued"][0]["recordings"] = list.clone();
        assert!(restore(&body).is_err(), "accepted {list}");
    }
}

/// Why: only format 7 records that Farhelm lost track of the agent's tool
/// calls (R-AE47K). An older format's blob holding that record came from no
/// writer there ever was, and serde alone would read a null one as absent.
/// The record keeps a request from being approved unseen (R-2G0T3), so a
/// cause this build cannot read must not be dropped either.
///
/// Specified: each older format's golden mid-turn checkpoint is refused as
/// an unreadable body once it holds the field, null included. Under format
/// 7 each cause restores and is written again as it was, while a cause this
/// build does not know leaves the driver unrestored.
#[test]
fn a_lost_tool_state_record_requires_format_seven() {
    for format in FORMAT_V1..FORMAT_V7 {
        let golden = std::fs::read(golden_dir(format).join("mid-turn.blob")).expect("golden");
        for value in [Value::Null, json!("gap")] {
            let mut body = body_of(&golden);
            assert!(decode(&blob_in(format, &body)).is_ok(), "premise");
            body["driver"]["tool_state_lost"] = value.clone();
            assert!(
                matches!(decode(&blob_in(format, &body)), Err(Unreadable::Body(_))),
                "format {format}: {value}"
            );
        }
    }

    let mut body = body_of(&encode(mid_turn_core().checkpoint_body()));
    assert!(
        body["driver"].get("tool_state_lost").is_none(),
        "premise: nothing lost"
    );
    remove_forms_offer(&mut body["driver"]);
    remove_prompt_record(&mut body);
    for cause in ["gap", "dropped_notification", "evicted_running"] {
        body["driver"]["tool_state_lost"] = json!(cause);
        let mut core = adopted(&blob_in(FORMAT_V7, &body));
        assert_eq!(core.checkpoint_body().driver["tool_state_lost"], cause);
    }
    body["driver"]["tool_state_lost"] = json!("solar_flare");
    let restored = decode(&blob_in(FORMAT_V7, &body)).expect("the body itself reads");
    assert!(
        restore_driver(
            AgentKind::AntigravityAcp,
            &restored.protocol,
            restored.driver,
        )
        .is_err()
    );
}

/// Why: only format 7 keeps the ID a waiting prompt was sent with
/// (R-AE47K). A header must not claim a format its body breaks, and serde
/// alone would read a null ID, or a fourth positional field, as an older
/// entry without one (R-HADPJ).
///
/// Specified: each older format's golden mid-turn checkpoint restores its
/// waiting prompt with a derived ID, and is refused as an unreadable body once
/// the prompt holds one, null included, by name and by position.
#[test]
fn a_waiting_prompts_id_requires_format_seven() {
    for format in FORMAT_V1..FORMAT_V7 {
        let golden = std::fs::read(golden_dir(format).join("mid-turn.blob")).expect("golden");
        let queued = snapshot_of(&adopted(&golden)).queued_prompts;
        assert_eq!(queued.len(), 1);
        assert!(queued[0].prompt_id.starts_with("held-"));
        for id in [Value::Null, json!("prompt-2")] {
            let mut body = body_of(&golden);
            body["driver"]["queued"][0]["prompt_id"] = id.clone();
            assert!(
                matches!(decode(&blob_in(format, &body)), Err(Unreadable::Body(_))),
                "format {format}: {id}"
            );
            // Format 6 alone allows the third field, so only there does this
            // refusal rest on the fourth.
            body["driver"]["queued"][0] = json!(["then run the tests", [], [], id]);
            assert!(
                matches!(decode(&blob_in(format, &body)), Err(Unreadable::Body(_))),
                "positional format {format}: {id}"
            );
        }
    }
    let mut body = body_of(&encode(mid_turn_core().checkpoint_body()));
    body["driver"]["queued"][0] = json!(["then run the tests", [], []]);
    assert_eq!(
        snapshot_of(&adopted(&blob_of(&body))).queued_prompts[0].prompt_id,
        "prompt-2",
        "the prompt record supplies the ID for a positional entry without one"
    );
}

/// A forged intent mustn't replay a command an older writer couldn't
/// have issued. Even in the current format two compacts cannot share
/// a journal, and ACP must refuse even one.
#[test]
fn compact_intents_require_format_seventeen_and_a_supporting_driver() {
    for format in FORMAT_V1..=FORMAT_V22 {
        let golden = std::fs::read(golden_dir(format).join("mid-turn.blob")).unwrap();
        let mut body = body_of(&golden);
        body["runtime"]["intents"] =
            json!([{"start": null, "bytes": "e30K", "kind": "permission_answer"}]);
        decode(&blob_in(format, &body)).expect("a valid write-ahead record");
        body["runtime"]["intents"][0]["kind"] = json!("compact");
        let decoded = decode(&blob_in(format, &body));
        if format < FORMAT_V17 {
            assert!(
                matches!(decoded, Err(Unreadable::Body(detail)) if detail.contains("requires format 17"))
            );
        } else {
            let saved = decoded.expect("the current format knows the intent");
            let intent = body["runtime"]["intents"][0].clone();
            body["runtime"]["intents"] = json!([intent, intent]);
            assert!(
                matches!(decode(&blob_in(format, &body)), Err(Unreadable::Body(detail)) if detail.contains("more than one outstanding compact"))
            );
            let (driver, protocol) = restore_driver(
                AgentKind::AntigravityAcp,
                &saved.protocol,
                saved.driver.clone(),
            )
            .unwrap();
            assert!(
                matches!(Core::restore(saved, 0, driver, protocol), Err(Unreadable::Body(detail)) if detail.contains("compaction write"))
            );
        }
    }
}

/// Why: an older supervisor never wrote these fields, so a blob that has
/// one under an older header is corrupt or forged (R-AE47K). Reading one
/// anyway could date a prompt by a time nobody recorded, or list a steer
/// that the older format already counted as read.
///
/// Specified: each field alone is accepted under format 18 and refused
/// under format 17, whose error names the newer format. Without any of
/// them the same states read under both.
#[test]
fn waiting_prompt_fields_require_format_eighteen() {
    let codex = body_of(&encode(codex_steers().checkpoint_body()));
    let acp = body_of(&split_fixture());
    let mut plain_codex = codex.clone();
    remove_prompt_waits(&mut plain_codex);
    plain_codex["driver"]["input"]
        .as_object_mut()
        .unwrap()
        .remove("accepted");
    let mut plain_acp = acp.clone();
    remove_prompt_waits(&mut plain_acp);
    for plain in [&plain_codex, &plain_acp] {
        for format in [FORMAT_V17, FORMAT_V18] {
            decode(&blob_in(format, plain)).expect("the state without the new fields");
        }
    }
    for (path, plain, full) in [
        ("/driver/input", &plain_codex, &codex),
        ("/runtime/record/entries/1", &plain_codex, &codex),
        ("/driver/prompt_requests/1", &plain_acp, &acp),
        ("/runtime/record/entries/1", &plain_acp, &acp),
    ] {
        let mut body = plain.clone();
        let whole = full.pointer(path).expect("the fixture has it");
        assert_ne!(whole, body.pointer(path).unwrap(), "premise: {path}");
        *body.pointer_mut(path).unwrap() = whole.clone();
        decode(&blob_in(FORMAT_V18, &body)).expect("format 18 has the field");
        assert!(
            matches!(
                decode(&blob_in(FORMAT_V17, &body)),
                Err(Unreadable::Body(detail)) if detail.contains("format 18")
            ),
            "{path}"
        );
    }
}

/// Why: a session from before the upgrade can have a prompt in the middle
/// of Antigravity's turn right now, and its user needs the same answer as
/// anyone else. The saved state doesn't say that the prompt went into an
/// open turn, and no later event will.
///
/// Specified: of format 17's two unread prompts only the second split an
/// open turn, so adoption reports that one alone as unread, by an agent
/// that reports no reads and without a time, since none was saved.
#[test]
fn a_format_17_split_still_says_it_is_unconfirmed() {
    let golden = std::fs::read(golden_dir(FORMAT_V17).join("split.blob")).unwrap();
    let body = body_of(&golden);
    let requests = body["driver"]["prompt_requests"].as_array().unwrap();
    assert_eq!(requests.len(), 2, "premise: two unread prompts");
    assert!(requests[0].get("split").is_none_or(Value::is_null));
    assert!(requests[1]["split"].is_u64());
    let unread = snapshot_of(&adopted(&golden)).unread_prompts;
    assert_eq!(
        unread,
        [farhelm_proto::direct_agent::UnreadPrompt {
            prompt_id: requests[1]["prompt_id"].as_str().unwrap().into(),
            since_ms: None,
            reports_reads: false,
        }]
    );
}

/// Why: only a format 8 writer ever offered an agent forms, so an older
/// checkpoint is of a connection that must not be sent an answer, and one
/// that says otherwise is corrupt or forged (R-AE47K). Serde alone would
/// read a null or default field as absent.
///
/// Specified: each older format's golden mid-turn checkpoint restores with
/// no form waiting and is written again without a word about forms. It is
/// refused as an unreadable body once its driver state holds any of the
/// three fields, null and each field's default included, or its record of
/// unwritten messages an answer to a form; the same message recorded as a
/// permission answer still reads.
#[test]
fn questions_require_format_eight() {
    for format in FORMAT_V1..FORMAT_V8 {
        let golden = std::fs::read(golden_dir(format).join("mid-turn.blob")).expect("golden");
        let mut core = adopted(&golden);
        assert_eq!(snapshot_of(&core).pending_questions, []);
        let written = core.checkpoint_body().driver;
        let good = body_of(&golden);
        let refused = |body: &Value, what: &str| {
            assert!(
                matches!(decode(&blob_in(format, body)), Err(Unreadable::Body(_))),
                "format {format}: {what}"
            );
        };
        for (field, values) in [
            ("forms_offered", [Value::Null, json!(false), json!(true)]),
            ("next_question", [Value::Null, json!(0), json!(1)]),
            ("questions", [Value::Null, json!([]), json!([{}])]),
        ] {
            assert!(written.get(field).is_none(), "format {format}: {field}");
            for value in values {
                let mut body = good.clone();
                body["driver"][field] = value.clone();
                refused(&body, &format!("{field}: {value}"));
            }
        }
        let recorded = |kind: &str| {
            let mut body = good.clone();
            body["runtime"]["intents"] = json!([{ "start": null, "bytes": "e30K", "kind": kind }]);
            body
        };
        assert!(
            decode(&blob_in(format, &recorded("permission_answer"))).is_ok(),
            "premise"
        );
        refused(&recorded("question_response"), "an answer to a form");
    }
}

/// Why: a waiting form is shown to every viewer whole and answered to the
/// agent by the IDs saved with it, and a checkpoint is untrusted input
/// (R-HADPJ). A form that breaks the stream's bounds would make every
/// snapshot unencodable (R-ZE9PQ), and one that contradicts the rest of the
/// state could send the user's answer to a request it was not written for.
///
/// Specified: the driver state of the `questions` golden restores as it is
/// and is refused with any one of these: a form too many; forms together
/// over the stream's budget, or over the saved state's with property names
/// alone; an unknown field; a field handle, a property name or an option
/// value given twice; a JSON-RPC ID that is null, a boolean or oversized,
/// or shared with the other form or the permission request; a stream ID that
/// is another run's, not yet given out, written differently or used twice; a
/// connection never offered forms; no open turn, another turn, one already
/// cancelled, or a session that is not ready; and a form count no driver
/// reaches. Each refusal gives the reason expected of it, so a case that
/// some other check happens to catch does not pass for its own.
#[test]
fn a_hostile_waiting_question_is_refused() {
    let good = body_of(&questions_fixture())["driver"].clone();
    let refusal = |driver: Value| {
        restore_driver(AgentKind::AntigravityAcp, "acp", driver)
            .err()
            .map(|error| error.to_string())
    };
    assert_eq!(refusal(good.clone()), None, "premise");
    let first = |path: &'static str, value: Value| -> Break {
        Box::new(move |driver: &mut Value| {
            *driver["questions"][0]
                .pointer_mut(path)
                .unwrap_or_else(|| panic!("premise: {path} is there")) = value.clone();
        })
    };
    const TWICE: &str = "names one answer twice";
    const UNBOUNDED: &str = "a pending question with an unbounded id";
    const SHARED: &str = "two pending requests of the agent share an id";
    const FOREIGN: &str = "whose id this run did not give it";
    const OUTSIDE: &str = "a pending question outside its turn";
    let broken: Vec<(&str, &str, Break)> = vec![
        (
            "a form too many",
            "9 pending questions, over 8",
            Box::new(|d| {
                let form = d["questions"][1].clone();
                let forms = d["questions"].as_array_mut().expect("forms");
                for number in 3..10 {
                    let mut form = form.clone();
                    form["rpc_id"] = json!(100 + number);
                    form["request_id"] = json!(question_id(number));
                    forms.push(form);
                }
                assert_eq!(forms.len(), 9);
                d["next_question"] = json!(10);
            }),
        ),
        (
            "forms over the stream's budget",
            "a pending question: ",
            first("/message", json!("x".repeat(64 * 1024))),
        ),
        (
            "property names over the state's budget",
            "bytes of saved questions, over",
            first("/fields/0/key", json!("x".repeat(128 * 1024))),
        ),
        (
            "an unknown field",
            "ACP state JSON error (Data)",
            Box::new(|d| d["questions"][0]["pattern"] = json!(".*")),
        ),
        (
            "a repeated handle",
            "a pending question: ",
            first("/fields/1/id", json!("f1")),
        ),
        (
            "a repeated property name",
            TWICE,
            first("/fields/1/key", json!("file_format")),
        ),
        (
            "a repeated option value",
            TWICE,
            first("/fields/0/kind/options/1/value", json!("csv-v2")),
        ),
        ("a null rpc id", UNBOUNDED, first("/rpc_id", Value::Null)),
        ("a boolean rpc id", UNBOUNDED, first("/rpc_id", json!(true))),
        (
            "an oversized rpc id",
            UNBOUNDED,
            first("/rpc_id", json!("x".repeat(1024))),
        ),
        (
            "the other form's rpc id",
            SHARED,
            first("/rpc_id", json!(42)),
        ),
        (
            "the permission's rpc id",
            SHARED,
            first("/rpc_id", json!("perm-1")),
        ),
        (
            "another run's id",
            FOREIGN,
            first("/request_id", json!("q0000000000000000-1")),
        ),
        (
            "an id not yet given out",
            FOREIGN,
            first("/request_id", json!(question_id(3))),
        ),
        (
            "an id written differently",
            FOREIGN,
            first("/request_id", json!(question_id(1).replace("-1", "-01"))),
        ),
        (
            "an id used twice",
            FOREIGN,
            first("/request_id", json!(question_id(2))),
        ),
        (
            "a connection never offered forms",
            "a connection that was not offered forms",
            Box::new(|d| {
                d.as_object_mut().expect("object").remove("forms_offered");
            }),
        ),
        (
            "no open turn",
            OUTSIDE,
            Box::new(|d| {
                d.as_object_mut().expect("object").remove("turn");
                d["permissions"] = json!([]);
            }),
        ),
        ("another turn", OUTSIDE, first("/turn", json!(99))),
        (
            "a cancelled turn",
            OUTSIDE,
            Box::new(|d| {
                d["turn"]["cancel_sent"] = json!(true);
                d["permissions"] = json!([]);
            }),
        ),
        (
            "a session that is not ready",
            OUTSIDE,
            Box::new(|d| {
                d["phase"] = json!({ "t": "failed", "detail": "gone" });
                d["permissions"] = json!([]);
                d["requests"] = json!([]);
            }),
        ),
        (
            "an impossible count",
            "a question count of",
            Box::new(|d| d["next_question"] = json!(u64::MAX)),
        ),
    ];
    for (what, reason, edit) in broken {
        let mut driver = good.clone();
        edit(&mut driver);
        let refused = refusal(driver).unwrap_or_else(|| panic!("{what} was restored"));
        assert!(refused.contains(reason), "{what}: {refused}");
    }
}

/// A saved suggestion must already be safe to submit unchanged. Even a
/// CRLF pair is suspect here because the reader would have stored one LF.
/// Only an unformatted field may carry that LF (R-FW5K0).
#[test]
fn saved_suggestions_must_already_have_normalized_line_breaks() {
    let good = body_of(&questions_fixture())["driver"].clone();
    let restore = |format: Option<&str>, default: &str| {
        let mut driver = good.clone();
        let kind = &mut driver["questions"][1]["fields"][0]["kind"];
        assert_eq!(kind["t"], "text");
        kind["default"] = json!(default);
        if let Some(format) = format {
            kind["format"] = json!(format);
        }
        restore_driver(AgentKind::AntigravityAcp, "acp", driver)
    };
    restore(None, "Subject\n\nBody").expect("plain text keeps its blank line");
    let refused = |format, separator| {
        let error = restore(format, &format!("a{separator}b"))
            .err()
            .expect("unsafe suggestion restored");
        assert!(
            error
                .to_string()
                .contains("a pending question whose default holds hidden characters"),
            "{format:?} {separator:?}: {error}"
        );
    };
    for separator in [
        "\t", "\r", "\r\n", "\u{2028}", "\u{2029}", "\u{202e}", "\u{200b}",
    ] {
        refused(None, separator);
    }
    for format in ["date", "date_time", "email", "uri"] {
        for separator in ["\n", "\r", "\r\n"] {
            refused(Some(format), separator);
        }
    }
}

/// Why: the user answers after a supervisor restart exactly what they were
/// asked before it (R-AE47K), so nothing about a waiting form may change on
/// the way through a checkpoint, and no viewer is sent a name or value that
/// only the agent needs (R-5B6V2).
///
/// Specified: a checkpoint with two waiting forms restores to a core whose
/// own checkpoint is the same blob. Its snapshot encodes, lists both forms in
/// the order they were asked, the first with its call, time, constraints and
/// defaults, and holds no JSON-RPC ID and no property name or option value
/// of a field or option that has a title of its own.
#[test]
fn waiting_questions_survive_a_checkpoint() {
    let blob = questions_fixture();
    let mut core = adopted(&blob);
    assert_eq!(encode(core.checkpoint_body()), blob);
    let snapshot = snapshot_of(&core);
    let [first, second] = &snapshot.pending_questions[..] else {
        panic!("two forms: {:?}", snapshot.pending_questions)
    };
    assert_eq!(first.request_id, question_id(1));
    assert_eq!(first.tool_call.as_deref(), Some("c0123456789abcdef-0"));
    assert_eq!(first.requested_at_ms, Some(7));
    assert_eq!(first.fields.len(), 6);
    assert_eq!(
        first.fields[4].kind,
        QuestionFieldKind::Integer {
            minimum: Some(-1),
            maximum: Some(9_007_199_254_740_993),
            default: Some(0),
        }
    );
    assert_eq!(second.request_id, question_id(2));
    assert_eq!(second.message, "Anything else?");
    let shown = core.snapshot().encode().expect("the snapshot encodes");
    let shown = String::from_utf8(shown).expect("JSON");
    for secret in ["file_format", "csv-v2", "ask-1"] {
        assert!(!shown.contains(secret), "a viewer was sent {secret}");
    }
}

/// Why: the app that sent a waiting prompt recognizes it after a supervisor
/// restart by its ID alone (R-A70GF).
/// Its later echo has to name the same prompt.
///
/// Specified: a checkpoint of a turn with one prompt waiting restores to a
/// core that lists that prompt with the ID it was sent with, and shows the
/// sent prompt's ID in its transcript. Once the turn ends, the waiting
/// prompt is echoed with that ID.
#[test]
fn a_queued_prompts_id_survives_adoption() {
    let mut before = mid_turn_core();
    let mut core = adopted(&encode(before.checkpoint_body()));
    let snapshot = snapshot_of(&core);
    assert_eq!(snapshot.queued_prompts.len(), 1);
    assert_eq!(snapshot.queued_prompts[0].prompt_id.as_str(), "prompt-2");
    let echoed = |core: &Core| -> Vec<Option<String>> {
        snapshot_of(core)
            .transcript
            .into_iter()
            .filter_map(|event| match event {
                DirectAgentOutput::UserPrompt { prompt_id, .. } => Some(prompt_id),
                _ => None,
            })
            .collect()
    };
    assert_eq!(echoed(&core), [Some("prompt-1".to_string())]);
    core.on_input(stop(1), 2_000)
        .expect("cancels the turn and its request");
    // The half line the checkpoint holds ends here, then the prompt's answer.
    stdout(&mut core, b"ate\"}\n", 2_001);
    stdout(
        &mut core,
        &line(json!({ "jsonrpc": "2.0", "id": 3, "result": { "stopReason": "cancelled" } })),
        2_002,
    );
    assert!(snapshot_of(&core).queued_prompts.is_empty());
    assert_eq!(
        echoed(&core),
        [Some("prompt-1".to_string()), Some("prompt-2".to_string())]
    );
}

/// Why: every ID is checked when it arrives, so a bad one means a damaged or
/// hostile checkpoint (R-HADPJ). In the transcript it may cost that event
/// and nothing else. On a waiting prompt it can't be dropped: the app would
/// then call a prompt that is about to run unsent.
///
/// Specified, for an ID that is too long and one that isn't a string: a
/// transcript event holding it becomes one warning notice and the events
/// around it stay, in the transcript and in the set-aside one alike; a
/// waiting prompt holding it makes the checkpoint unreadable.
#[test]
fn a_damaged_prompt_id_costs_one_event_or_the_checkpoint() {
    let clean = body_of(&encode(mid_turn_core().checkpoint_body()));
    let restore = |body: &Value| {
        let restored = decode(&blob_of(body))?;
        restore_driver(
            AgentKind::AntigravityAcp,
            &restored.protocol,
            restored.driver,
        )
    };
    assert!(restore(&clean).is_ok(), "premise");
    let too_long = "x".repeat(farhelm_proto::direct_agent::DIRECT_AGENT_MAX_ID_BYTES + 1);
    for bad in [json!(too_long), json!(7)] {
        let events = json!([
            { "t": "assistant_text_delta", "text": "before" },
            { "t": "user_prompt", "text": "damaged", "prompt_id": bad },
            { "t": "user_prompt", "text": "whole", "prompt_id": "prompt-1" },
        ]);
        let mut body = clean.clone();
        body["runtime"]["transcript"] = events.clone();
        body["runtime"]["set_aside"] = events;
        let restored = decode(&blob_of(&body)).expect("a readable checkpoint");
        for kept in [&restored.transcript, &restored.set_aside.expect("saved")] {
            assert!(
                matches!(
                    kept.as_slice(),
                    [
                        DirectAgentOutput::AssistantTextDelta { .. },
                        DirectAgentOutput::Notice { kind: NoticeKind::Warning, .. },
                        DirectAgentOutput::UserPrompt { text, prompt_id: Some(id), .. },
                    ] if text == "whole" && id == "prompt-1"
                ),
                "{bad}: {kept:?}"
            );
        }

        let mut body = clean.clone();
        body["driver"]["queued"][0]["prompt_id"] = bad.clone();
        assert!(restore(&body).is_err(), "accepted {bad}");
    }
}

/// Losing the evidence that some text was generated should leave that
/// text visible. A failed session/load can bring back the set-aside
/// history, so both copies must keep the prompt under the same rules.
#[test]
fn transcript_recordings_require_format_six_and_valid_metadata() {
    let recording = PromptRecording {
        attachment: 0,
        duration_ms: 5_000,
        instruction: Some(0..2),
    };
    let prompt = |recordings| DirectAgentOutput::UserPrompt {
        synthetic: false,
        text: "é test".into(),
        attachments: vec!["/uploads/voice.wav".into()],
        recordings,
        prompt_id: None,
    };
    for format in FORMAT_V1..=FORMAT_V22 {
        let golden = std::fs::read(golden_dir(format).join("mid-turn.blob")).expect("golden");
        let mut body = body_of(&golden);
        let mut check = |list: Value, expected| {
            let mut event = json!(prompt(Vec::new()));
            event["recordings"] = list;
            body["runtime"]["transcript"] = json!([event]);
            body["runtime"]["set_aside"] = json!([event]);
            let restored = decode(&blob_in(format, &body)).expect("readable checkpoint");
            let expected = [prompt(expected)];
            assert_eq!(restored.transcript, expected, "format {format}");
            assert_eq!(
                restored.set_aside.expect("saved history"),
                expected,
                "format {format}"
            );
        };
        let known = if format >= FORMAT_V6 {
            vec![recording.clone()]
        } else {
            Vec::new()
        };
        check(json!([recording]), known);
        check(json!("unreadable"), Vec::new());
        check(json!([recording, recording]), Vec::new());
        check(
            json!([{"attachment":0,"duration_ms":10,"instruction":{"start":0,"end":1}}]),
            Vec::new(),
        );
    }
}

/// Older supervisors could date a finish at reconnect. A failed load
/// must restore the carried history with the same rules for finish
/// times as the ordinary transcript, even after a supervisor restart.
#[test]
fn a_failed_load_restores_only_known_finish_times() {
    use farhelm_proto::direct_agent::StopReason;
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let finish = |turn, finished_at_ms| DirectAgentOutput::TurnFinished {
        turn,
        stop_reason: StopReason::EndTurn,
        finished_at_ms,
    };
    let mut core = Core::fresh(
        LaunchPlan {
            restart: true,
            initial_prompt: None,
            ..fixture_plan()
        },
        protocol,
        driver,
        vec![finish(1, Some(42))],
    );
    core.begin(50);
    stdout(
        &mut core,
        &line(json!({"jsonrpc":"2.0", "id":0, "result":{
            "agentCapabilities":{"loadSession":true}
        }})),
        51,
    );
    let mut body = body_of(&encode(core.checkpoint_body()));
    assert_eq!(body["runtime"]["set_aside"], json!([finish(1, Some(42))]));
    // Give the two histories different turn IDs so the replacement
    // stays observable even when both timestamps disappear.
    body["runtime"]["transcript"] = json!([finish(2, Some(61))]);
    for format in FORMAT_V1..=FORMAT_V22 {
        let mut body = body.clone();
        if format < FORMAT_V16 {
            remove_replay_policy(&mut body);
        }
        if format < FORMAT_V10 {
            remove_prompt_record(&mut body);
        }
        if format < FORMAT_V8 {
            remove_forms_offer(&mut body["driver"]);
        }
        if format < FORMAT_V3 {
            body = with_older_driver(body);
        }
        let blob = blob_in(format, &body);
        let mut restored = adopted(&blob);
        let observed = format >= FORMAT_V5;
        assert_eq!(
            snapshot_of(&restored).transcript,
            [finish(2, observed.then_some(61))]
        );
        stdout(
            &mut restored,
            &line(json!({"jsonrpc":"2.0", "id":1,
                "error":{"code":-32000,"message":"no such conversation"}
            })),
            70,
        );
        let events = snapshot_of(&restored).transcript;
        assert_eq!(events[0], finish(1, observed.then_some(42)));
        assert!(matches!(
            events.last(),
            Some(DirectAgentOutput::Notice {
                kind: NoticeKind::Error,
                ..
            })
        ));
    }
}

/// A checkpoint can hold exactly 256 KiB of requests. Charging the
/// snapshot array's punctuation too would strand such a host at adoption or
/// after the next supervisor checkpoint. The requests are this build's own:
/// an older format's lose their details, and so their size, on adoption.
/// They have no start times, which don't count toward the bound and would
/// leave a few bytes spare.
#[test]
fn an_exact_fit_pair_survives_adoption() {
    let mut body = body_of(&encode(mid_turn_core().checkpoint_body()));
    // Two questions about the same call with distinct answer targets.
    // As with a trimmed transcript, only the driver's copy survives.
    body["runtime"]["transcript"] = json!([]);
    body["driver"]["permissions"][0]
        .as_object_mut()
        .expect("a request")
        .remove("requested_at_ms")
        .expect("premise: this build dates requests");
    let mut second = body["driver"]["permissions"][0].clone();
    second["request_id"] = json!("p1");
    second["rpc_id"] = json!("perm-2");
    body["driver"]["permissions"]
        .as_array_mut()
        .expect("requests")
        .push(second);
    body["driver"]["next_permission"] = json!(2);
    let mut expected = snapshot_of(&adopted(&blob_of(&body))).pending_permissions;
    assert_eq!(expected.len(), 2);
    for (index, request) in expected.iter_mut().enumerate() {
        let padding = 128 * 1024 - serde_json::to_vec(request).expect("request").len();
        let ToolBody::Diff { new_text, .. } = &mut request.body[0] else {
            panic!("the request carries a diff")
        };
        new_text.push_str(&"x".repeat(padding));
        body["driver"]["permissions"][index]["details"]["body"][0]["new_text"] = json!(new_text);
        assert_eq!(
            serde_json::to_vec(request).expect("padded request").len(),
            128 * 1024
        );
    }
    assert_eq!(
        serde_json::to_vec(&expected).expect("array").len(),
        256 * 1024 + 3
    );
    let mut core = adopted(&blob_of(&body));
    assert_eq!(snapshot_of(&core).pending_permissions, expected);
    let next = encode(core.checkpoint_body());
    assert_eq!(next[..6], header(FORMAT_V22)[..]);
    assert_eq!(snapshot_of(&adopted(&next)).pending_permissions, expected);
}

/// An older writer could never emit an override field, even with its
/// default value. Check each independently against a real older blob so
/// no other format difference can account for the refusal.
#[test]
fn override_fields_require_format_four() {
    for format in [FORMAT_V1, FORMAT_V2, FORMAT_V3] {
        let golden = std::fs::read(golden_dir(format).join("mid-turn.blob")).expect("golden");
        let restored = decode(&golden).expect("older checkpoint");
        assert!(!restored.plan.exact_config_overrides);
        let (driver, _) = restore_driver(
            AgentKind::AntigravityAcp,
            &restored.protocol,
            restored.driver,
        )
        .expect("older driver");
        assert_eq!(driver.settled_config_overrides(), None);
        let mut pending = body_of(&golden);
        pending["driver"]["requests"] = json!([{"id":9,"call":{"t":"set_config","option_id":"model","value":"flash","startup":false}}]);
        assert!(decode(&blob_in(format, &pending)).is_ok());
        for field in ["explicit_override", "effort_override"] {
            let mut pending = pending.clone();
            pending["driver"]["requests"][0]["call"][field] = json!(false);
            assert!(matches!(
                decode(&blob_in(format, &pending)),
                Err(Unreadable::Body(_))
            ));
        }
        for (section, field, value) in [
            ("plan", "exact_config_overrides", json!(false)),
            ("driver", "persisted_overrides", Value::Null),
            ("driver", "config_fallback", json!(false)),
        ] {
            let mut body = body_of(&golden);
            body[section][field] = value;
            assert!(
                matches!(decode(&blob_in(format, &body)), Err(Unreadable::Body(_))),
                "format {format} accepted {field}"
            );
        }
    }
    let mut body = body_of(&switched_fixture());
    assert!(decode(&blob_of(&body)).is_ok());
    let mut partial = body.clone();
    partial["driver"]["persisted_overrides"] = json!({"model":"flash"});
    assert!(matches!(
        decode(&blob_of(&partial)),
        Err(Unreadable::Body(_))
    ));
    body["driver"]["open_tools"] = json!([]);
    assert!(matches!(decode(&blob_of(&body)), Err(Unreadable::Body(_))));
}

/// A restored choice can be echoed to the agent. Refuse an oversized ID
/// in either copy of the pair, while leaving the launch's own selectors
/// alone since a label may be longer than an ID. Also reject fallback
/// state that would invent a pair or leak into the next clear.
#[test]
fn override_ids_must_fit_the_stream() {
    let good = body_of(&switched_fixture());
    let restore = |body: &Value| {
        let restored = decode(&blob_of(body))?;
        restore_driver(
            AgentKind::AntigravityAcp,
            &restored.protocol,
            restored.driver,
        )
    };
    assert!(restore(&good).is_ok());
    let mut stale = good.clone();
    stale["driver"]["config_fallback"] = json!(true);
    assert!(restore(&stale).is_err());
    let mut missing = body_of(&choice_fixture(ChoicePoint::Fallback));
    assert!(restore(&missing).is_ok());
    missing["driver"]
        .as_object_mut()
        .unwrap()
        .remove("persisted_overrides");
    assert!(restore(&missing).is_err());
    let long = "x".repeat(farhelm_proto::direct_agent::DIRECT_AGENT_MAX_ID_BYTES + 1);
    for field in ["model", "effort"] {
        let mut changed = good.clone();
        changed["plan"][field] = json!(long);
        assert!(
            matches!(restore(&changed), Err(Unreadable::Bound(_))),
            "plan {field}"
        );
        changed["plan"]["exact_config_overrides"] = json!(false);
        assert!(restore(&changed).is_ok(), "launch selector {field}");

        let mut changed = good.clone();
        changed["driver"]["persisted_overrides"][field] = json!(long);
        assert!(restore(&changed).is_err(), "driver {field}");
    }
}

/// Why: a header names the format its body was written in (R-AE47K).
/// Format 3 replaced the driver's list of running tool calls with minted
/// call IDs, which no format 1 or 2 writer produced, and its writer never
/// writes the old list; a body that breaks its header's format is corrupt
/// or forged, never a newer Farhelm's. Every tool call ID a restored state
/// holds goes out on the stream again, so it must be one the stream can
/// carry (R-77XBE).
///
/// Specified: format 3's mid-turn body decodes under format 3's header
/// and is refused under format 2's and format 1's; the same body with its
/// driver state in format 2's shape decodes under format 2's and format
/// 1's headers and is refused under format 3's. Refused too: that older
/// state without `open_tools` under format 1 or 2, and the format 3 state
/// without any one of `run_tag`, `next_call` and `calls`, and the older
/// state with a permission request's `details` under format 1 or 2. No
/// refusal is a newer format. A format 3 driver state whose remembered call has an ID
/// or a key with a control character, a format 2 state listing an empty
/// running call ID, and a state remembering more calls than the driver
/// keeps, do not restore.
#[test]
fn a_driver_state_must_fit_its_headers_format() {
    let body =
        body_of(&std::fs::read(golden_dir(FORMAT_V3).join("mid-turn.blob")).expect("golden"));
    let older = with_older_driver(body.clone());
    assert!(decode(&blob_in(FORMAT_V3, &body)).is_ok(), "premise");
    assert!(decode(&blob_in(FORMAT_V2, &older)).is_ok(), "premise");
    assert!(decode(&blob_in(FORMAT_V1, &older)).is_ok(), "premise");
    let without = |body: &Value, field: &str| {
        let mut body = body.clone();
        body["driver"]
            .as_object_mut()
            .expect("a driver state")
            .remove(field)
            .expect("premise: the field is there");
        body
    };
    let mut cases = vec![
        (
            "format 3's fields under format 2".to_string(),
            blob_in(FORMAT_V2, &body),
        ),
        (
            "format 3's fields under format 1".to_string(),
            blob_in(FORMAT_V1, &body),
        ),
        (
            "format 2's list under format 3".to_string(),
            blob_in(FORMAT_V3, &older),
        ),
    ];
    for format in [FORMAT_V1, FORMAT_V2] {
        cases.push((
            format!("no `open_tools` under format {format}"),
            blob_in(format, &without(&older, "open_tools")),
        ));
    }
    for field in ["run_tag", "next_call", "calls"] {
        cases.push((
            format!("no `{field}` under format 3"),
            blob_in(FORMAT_V3, &without(&body, field)),
        ));
    }
    // A permission request's action first appeared in format 3. An older writer
    // never wrote one, so one under an older header is forged or corrupt.
    let mut older_with_details = older.clone();
    older_with_details["driver"]["permissions"][0]["details"] =
        body["driver"]["permissions"][0]["details"].clone();
    assert!(
        older_with_details["driver"]["permissions"][0]["details"].is_object(),
        "premise: this build's request carries its action"
    );
    for format in [FORMAT_V1, FORMAT_V2] {
        cases.push((
            format!("a request's `details` under format {format}"),
            blob_in(format, &older_with_details),
        ));
    }
    for (what, blob) in cases {
        let Err(refusal) = decode(&blob) else {
            panic!("{what} was read");
        };
        assert!(
            matches!(refusal, Unreadable::Body(_)),
            "{what}: {refusal:?}"
        );
        assert!(!refusal.is_newer_format(), "{what}");
    }

    assert!(
        restore_driver(AgentKind::AntigravityAcp, "acp", older["driver"].clone()).is_ok(),
        "premise"
    );
    for field in ["id", "key"] {
        let mut bad = body["driver"].clone();
        bad["calls"][0][field] = json!("call\u{1}");
        assert!(
            restore_driver(AgentKind::AntigravityAcp, "acp", bad).is_err(),
            "a call's {field}"
        );
    }
    let mut bad_legacy = older["driver"].clone();
    bad_legacy["open_tools"] = json!([""]);
    assert!(restore_driver(AgentKind::AntigravityAcp, "acp", bad_legacy).is_err());
    let mut too_many = body["driver"].clone();
    too_many["calls"] = json!(vec![
        json!({ "key": "k", "id": "i", "running": false });
        257
    ]);
    assert!(restore_driver(AgentKind::AntigravityAcp, "acp", too_many).is_err());
}

/// Why: a running agent host outlives the supervisor that wrote its
/// checkpoint (R-AE47K), and the plan's own approach for distinct tool
/// call identities is to keep old references on adoption: a call running
/// in a format 1 or 2 checkpoint, whose drawer viewers show under its old
/// stream ID, must keep reaching that drawer once a later supervisor
/// adopts the host, and a permission request pending about it keeps naming
/// it.
///
/// Specified: format 2's golden mid-turn checkpoint, its edit `call-1`
/// running and a permission request pending about it, restores with the
/// request still naming `call-1`; the agent's update completing `call-1`
/// then finishes it under `call-1`; and the checkpoint this build writes
/// next is in format 20 and remembers `call-1` under its own ID, ended.
#[test]
fn a_running_call_in_an_older_checkpoint_keeps_its_stream_id() {
    let golden = std::fs::read(golden_dir(FORMAT_V2).join("mid-turn.blob")).expect("golden");
    let restored = decode(&golden).expect("decodes");
    let (driver, protocol) = restore_driver(
        AgentKind::AntigravityAcp,
        &restored.protocol,
        restored.driver.clone(),
    )
    .expect("driver");
    let mut core = Core::restore(restored, 0, driver, protocol).expect("consistent prompt state");
    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        panic!("a snapshot")
    };
    assert_eq!(
        snapshot.pending_permissions[0].tool_call.as_deref(),
        Some("call-1")
    );
    finish_half_line(&mut core, 2_000);
    stdout(
        &mut core,
        &line(json!({ "jsonrpc": "2.0", "method": "session/update",
            "params": { "sessionId": "conv-1", "update": {
                "sessionUpdate": "tool_call_update", "toolCallId": "call-1",
                "status": "completed" } } })),
        2_001,
    );
    let finished: Vec<_> = core
        .take_fresh()
        .into_iter()
        .filter_map(|event| match event {
            DirectAgentOutput::ToolCallFinished { id, outcome, .. } => Some((id, outcome)),
            _ => None,
        })
        .collect();
    assert_eq!(
        finished,
        [(
            "call-1".to_string(),
            farhelm_proto::direct_agent::ToolOutcome::Completed
        )]
    );
    let written = encode(core.checkpoint_body());
    assert_eq!(written[..6], header(FORMAT_V22)[..]);
    assert_eq!(
        body_of(&written)["driver"]["calls"],
        json!([{ "key": "call-1", "id": "call-1", "running": false }])
    );
}

/// Why: a permission request pending in a checkpoint written before
/// requests kept their action (format 1 or 2, or a format 3 state from
/// before) holds its title alone, so nobody can be shown what an Allow
/// would approve. R-2G0T3 refuses approving it, and viewers must be offered
/// only the refusals (R-6A50T), or the ask bar would wait on an answer that
/// can only fail. This checks both at the supervisor's boundary, from real
/// checkpoint bytes, as an adopted host hands them back.
///
/// Specified: format 2's golden mid-turn checkpoint, and this build's own
/// mid-turn checkpoint with its request's action removed, each restore to a
/// snapshot whose pending request shows its title alone and lists only its
/// reject-once option `o1`; answering with the allow-once option `o0` is
/// refused and leaves it pending, and answering `o1` resolves it.
#[test]
fn a_request_adopted_without_its_action_offers_only_a_refusal() {
    let v2 = std::fs::read(golden_dir(FORMAT_V2).join("mid-turn.blob")).expect("golden");
    let mut current = body_of(&encode(mid_turn_core().checkpoint_body()));
    current["driver"]["permissions"][0]
        .as_object_mut()
        .expect("a pending request")
        .remove("details")
        .expect("premise: this build keeps the action");
    for (what, blob) in [
        ("format 2's golden", v2),
        ("this build's format without the action", blob_of(&current)),
    ] {
        let restored = decode(&blob).expect("decodes");
        let (driver, protocol) = restore_driver(
            AgentKind::AntigravityAcp,
            &restored.protocol,
            restored.driver.clone(),
        )
        .expect("driver");
        let mut core =
            Core::restore(restored, 0, driver, protocol).expect("consistent prompt state");
        let pending = |core: &Core| {
            let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
                panic!("a snapshot")
            };
            snapshot.pending_permissions
        };
        let [request] = pending(&core).try_into().expect("one pending request");
        assert_eq!(request.title, "Edit lib.rs", "{what}");
        assert!(
            request.locations.is_empty() && request.body.is_empty(),
            "{what}"
        );
        let listed: Vec<&str> = request
            .options
            .iter()
            .map(|option| option.id.as_str())
            .collect();
        assert_eq!(listed, ["o1"], "{what}: only the refusal is offered");

        let answer = |option: &str| DirectAgentInput::RespondPermission {
            request_id: request.request_id.clone(),
            option_id: option.to_string(),
        };
        assert!(
            core.on_input(answer("o0"), 2_000).is_err(),
            "{what}: an approval is refused"
        );
        assert_eq!(pending(&core).len(), 1, "{what}: still pending");
        core.on_input(answer("o1"), 2_001)
            .unwrap_or_else(|refusal| panic!("{what}: {refusal}"));
        assert!(pending(&core).is_empty(), "{what}: refused");
    }
}

/// Why: formats 1 and 2 kept no tool call's action, so a call one of them
/// left running is adopted without its own title (R-AE47K). A request about
/// it could then retitle it with a summary while the command it approves is
/// shown nowhere, and the driver cannot tell (R-2G0T3), so the request is
/// cancelled with a warning rather than held. This is the upgrade case: a
/// call still running when a release that wrote format 1 or 2 hands its
/// host to this build.
///
/// Specified: format 2's golden mid-turn checkpoint, its edit `call-1`
/// running, restores; a new request about `call-1` giving a title, paths
/// and a body is shown to nobody, leaves only the adopted request pending,
/// and brings the warning naming details Farhelm did not keep.
#[test]
fn a_request_about_a_call_running_across_adoption_is_cancelled() {
    let golden = std::fs::read(golden_dir(FORMAT_V2).join("mid-turn.blob")).expect("golden");
    let restored = decode(&golden).expect("decodes");
    let (driver, protocol) = restore_driver(
        AgentKind::AntigravityAcp,
        &restored.protocol,
        restored.driver.clone(),
    )
    .expect("driver");
    let mut core = Core::restore(restored, 0, driver, protocol).expect("consistent prompt state");
    let pending = |core: &Core| {
        let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
            panic!("a snapshot")
        };
        snapshot.pending_permissions
    };
    let adopted = pending(&core);
    assert_eq!(adopted.len(), 1, "premise: the adopted request");
    assert_eq!(adopted[0].tool_call.as_deref(), Some("call-1"));
    finish_half_line(&mut core, 2_000);
    stdout(
        &mut core,
        &line(json!({ "jsonrpc": "2.0", "id": "ask-new",
            "method": "session/request_permission",
            "params": { "sessionId": "conv-1",
                "toolCall": { "toolCallId": "call-1", "title": "Edit", "locations": [],
                    "content": [ { "type": "content",
                                   "content": { "type": "text", "text": "an edit" } } ] },
                "options": [ { "optionId": "allow", "name": "Allow", "kind": "allow_once" } ] } })),
        2_001,
    );
    let fresh = core.take_fresh();
    assert!(
        !fresh
            .iter()
            .any(|event| matches!(event, DirectAgentOutput::PermissionRequested(_))),
        "{fresh:?}"
    );
    assert!(
        fresh.iter().any(|event| matches!(event,
            DirectAgentOutput::Notice { kind: NoticeKind::Warning, text }
                if text.contains("earlier details Farhelm did not keep"))),
        "{fresh:?}"
    );
    assert_eq!(pending(&core), adopted, "only the adopted request waits");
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

// ---- Large tool events and pending details across recovery ------------------------

/// A fresh core whose agent opened conversation `s1` and is in its first
/// turn, with nothing else said.
fn turn_core() -> Core {
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            conversation: None,
            model: None,
            effort: None,
            guarded: false,
            initial_prompt: None,
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    );
    core.begin(1);
    stdout(
        &mut core,
        &line(json!({ "jsonrpc": "2.0", "id": 0, "result": { "agentCapabilities": {} } })),
        2,
    );
    stdout(
        &mut core,
        &line(json!({ "jsonrpc": "2.0", "id": 1, "result": { "sessionId": "s1" } })),
        3,
    );
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "go".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        },
        4,
    )
    .expect("prompt");
    core.take_fresh();
    core
}

/// `core` rebuilt from `blob`, as an adopting runtime rebuilds it.
fn adopted(blob: &[u8]) -> Core {
    let restored = decode(blob).expect("decodes");
    let (driver, protocol) = restore_driver(
        AgentKind::AntigravityAcp,
        &restored.protocol,
        restored.driver.clone(),
    )
    .expect("driver");
    Core::restore(restored, 0, driver, protocol).expect("consistent prompt state")
}

/// The snapshot a viewer attaching to `core` starts from.
fn snapshot_of(core: &Core) -> farhelm_proto::direct_agent::DirectAgentSnapshot {
    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        panic!("a core's catch-up is a snapshot")
    };
    *snapshot
}

/// Why: a tool call's drawer event can encode past the transcript's event
/// bound while it fits the stream (many long paths, text that escapes six
/// to a byte). Saving cut only body text, and a restore skipped such an
/// event without a word, so after a supervisor restart the call vanished
/// from its drawer or showed what an earlier update said (the trailing
/// review's checkpoint finding, R-PS4ZX, R-HADPJ). And the permission
/// request about it must still show its whole action after the restart,
/// whatever history the checkpoint kept (R-2G0T3).
///
/// Specified: call `wide` starts with 48 paths of about 2.9 KiB and a
/// diff, call `loud` is updated with 25 KiB of control characters, both
/// events past the bound as given, and a request about `wide` is held.
/// Every drawer event viewers were shown live is within the bound. A
/// checkpoint of the core restores to a snapshot whose transcript holds
/// both drawer events exactly as shown live, with no notice of anything
/// unreadable, and whose pending request is the request as shown live, all
/// 48 paths whole. With the transcript shed from the checkpoint, the
/// restored request is still the same.
#[test]
fn large_tool_events_and_their_request_survive_a_checkpoint_as_shown() {
    let mut core = turn_core();
    let update = |update: serde_json::Value| {
        line(json!({ "jsonrpc": "2.0", "method": "session/update",
                     "params": { "sessionId": "s1", "update": update } }))
    };
    let paths: Vec<serde_json::Value> = (0..48)
        .map(|index| json!({ "path": format!("/work/{index:02}/{}", "x".repeat(2900)) }))
        .collect();
    stdout(
        &mut core,
        &update(
            json!({ "sessionUpdate": "tool_call", "toolCallId": "wide", "title": "Edit",
            "kind": "edit", "status": "pending", "locations": paths,
            "content": [ { "type": "diff", "path": "/work/notes.txt",
                           "oldText": "Draft", "newText": "Approved" } ] }),
        ),
        5,
    );
    stdout(
        &mut core,
        &update(
            json!({ "sessionUpdate": "tool_call", "toolCallId": "loud", "title": "Run",
            "kind": "execute", "status": "in_progress" }),
        ),
        6,
    );
    stdout(
        &mut core,
        &update(
            json!({ "sessionUpdate": "tool_call_update", "toolCallId": "loud",
            "content": [ { "type": "content",
                           "content": { "type": "text", "text": "\u{1}".repeat(25 * 1024) } } ] }),
        ),
        7,
    );
    stdout(
        &mut core,
        &line(
            json!({ "jsonrpc": "2.0", "id": "ask", "method": "session/request_permission",
            "params": { "sessionId": "s1", "toolCall": { "toolCallId": "wide", "title": "Edit" },
                "options": [ { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                             { "optionId": "reject", "name": "Reject", "kind": "reject_once" } ] } }),
        ),
        8,
    );
    let shown = core.take_fresh();
    let drawers: Vec<DirectAgentOutput> = shown
        .iter()
        .filter(|event| {
            matches!(
                event,
                DirectAgentOutput::ToolCallStarted { .. }
                    | DirectAgentOutput::ToolCallUpdated { .. }
            )
        })
        .cloned()
        .collect();
    assert_eq!(drawers.len(), 3, "{drawers:.200?}");
    for event in &drawers {
        assert!(encoded_len(event) <= MAX_EVENT_BYTES, "{event:.200?}");
    }
    let asked: Vec<_> = shown
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::PermissionRequested(request) => Some(request.clone()),
            _ => None,
        })
        .collect();
    let [asked] = asked.try_into().expect("the request is held");
    assert_eq!(asked.locations.len(), 48, "premise: the request is whole");
    assert!(
        serde_json::to_vec(&asked.locations).expect("encodes").len() > MAX_EVENT_BYTES,
        "premise: its paths alone are past the event bound"
    );

    let mut body = core.checkpoint_body();
    let restored = snapshot_of(&adopted(&encode(core.checkpoint_body())));
    for event in &drawers {
        assert!(
            restored.transcript.contains(event),
            "kept as shown: {event:.200?}"
        );
    }
    assert!(
        !restored.transcript.iter().any(|event| matches!(event,
            DirectAgentOutput::Notice { text, .. } if text.contains("could not be read"))),
        "nothing was unreadable"
    );
    assert_eq!(restored.pending_permissions, std::slice::from_ref(&asked));

    body.runtime.transcript.clear();
    body.runtime.earlier_omitted = true;
    let shed = snapshot_of(&adopted(&encode(body)));
    assert!(shed.transcript.is_empty(), "premise: no history is left");
    assert_eq!(
        shed.pending_permissions,
        [asked],
        "the request is still whole"
    );
}

/// Why: a supervisor that wrote format 1 or 2 fitted a tool event's body
/// text alone, as this build did until it bounded the whole event, so the
/// checkpoint a running host hands over at an upgrade can hold readable
/// tool events past the event bound. Restoring must keep them, fitted as
/// this build fits its own, rather than skip them (R-AE47K, R-HADPJ). The
/// session's meta and plan, which earlier builds kept in the transcript
/// uncut, can be past the bound too; they come back fitted like a live
/// update, and the transcript a core rebuilds from them then leaves them
/// out (`transcript::Transcript::push`), so none is lost from a snapshot,
/// which carries the driver's own meta and plan.
///
/// Specified: a format 2 checkpoint whose transcript holds, between two
/// text deltas, a start with 48 paths of about 2.9 KiB, an update with 25
/// KiB of control characters, an advertised session meta of 200 modes
/// with 200 control characters in each name and a plan of 100 entries
/// with 300 control characters in each restores with the start and the
/// update fitted within the bound (the start keeping its first path and
/// saying how many it left out), the meta and the plan fitted within it
/// too, and both deltas.
#[test]
fn an_older_checkpoints_large_tool_events_are_kept_fitted() {
    let mut body = with_older_driver(body_of(&encode(mid_turn_core().checkpoint_body())));
    let first = format!("/work/00/{}", "x".repeat(2900));
    let paths: Vec<serde_json::Value> = (0..48)
        .map(|index| json!({ "path": format!("/work/{index:02}/{}", "x".repeat(2900)) }))
        .collect();
    let modes: Vec<serde_json::Value> = (0..200)
        .map(|index| json!({ "id": format!("m{index}"), "name": "\u{1}".repeat(200) }))
        .collect();
    let entries: Vec<serde_json::Value> = (0..100)
        .map(|_| json!({ "content": "\u{1}".repeat(300), "status": "pending" }))
        .collect();
    let started = json!({ "t": "tool_call_started", "id": "wide", "kind": "edit",
                          "title": "Edit", "locations": paths });
    let updated = json!({ "t": "tool_call_updated", "id": "loud",
                          "body": [ { "t": "text", "text": "\u{1}".repeat(25 * 1024) } ] });
    let meta = json!({ "t": "session_meta_updated", "modes": modes });
    let plan = json!({ "t": "plan_updated", "entries": entries });
    for event in [&started, &updated, &meta, &plan] {
        let event: DirectAgentOutput =
            serde_json::from_value(event.clone()).expect("premise: readable");
        event.validate().expect("premise: valid");
        assert!(
            encoded_len(&event) > MAX_EVENT_BYTES,
            "premise: past the bound"
        );
    }
    body["runtime"]["transcript"] = json!([
        { "t": "assistant_text_delta", "text": "before" },
        started,
        updated,
        meta.clone(),
        plan.clone(),
        { "t": "assistant_text_delta", "text": "after" },
    ]);
    let restored = decode(&blob_in(FORMAT_V2, &body)).expect("decodes");
    let transcript = &restored.transcript;
    assert_eq!(transcript.len(), 6, "{transcript:.200?}");
    for event in transcript {
        event.validate().expect("valid");
    }
    for event in &transcript[..5] {
        assert!(encoded_len(event) <= MAX_EVENT_BYTES, "{event:.200?}");
    }
    let DirectAgentOutput::ToolCallStarted {
        id,
        locations,
        body,
        ..
    } = &transcript[1]
    else {
        panic!("the start is kept: {:.200?}", transcript[1])
    };
    assert_eq!(id, "wide");
    assert_eq!(locations[0].path, first);
    assert!(
        matches!(body.last(), Some(ToolBody::Text { text })
            if text.contains(&format!("{} paths", 48 - locations.len()))),
        "{body:?}"
    );
    assert!(
        matches!(&transcript[2], DirectAgentOutput::ToolCallUpdated { id, body: Some(_), .. }
            if id == "loud"),
        "the update is kept: {:.200?}",
        transcript[2]
    );
    assert!(
        matches!(&transcript[3], DirectAgentOutput::SessionMetaUpdated(_)),
        "the meta is kept, fitted: {:.200?}",
        transcript[3]
    );
    assert!(
        matches!(&transcript[4], DirectAgentOutput::PlanUpdated { entries } if !entries.is_empty()),
        "the plan is kept, cut: {:.200?}",
        transcript[4]
    );
    assert_eq!(
        transcript[5],
        DirectAgentOutput::AssistantTextDelta {
            item_id: "i0000000000000000-5".into(),
            revision: 1,
            replace: false,
            observed_at_ms: None,
            text: "after".to_string()
        }
    );
}

/// Why: the stream bounds a tool call's body at 512 parts (R-77XBE), and an
/// older checkpoint can hold a start with all 512 of them, short, beside
/// paths past the event bound. Fitting such an event once kept every part
/// and then added the part saying what it left out, the 513th: the
/// restored event broke the stream's list bound, so the snapshot holding
/// it failed every viewer's attach. Fitting must leave room for that part,
/// and a restore must check the fitted event as well as the saved one, so
/// that any mistake in fitting becomes the unreadable notice (R-HADPJ)
/// rather than a snapshot no viewer can read.
///
/// Specified: a format 2 checkpoint whose transcript holds a start with 48
/// paths of about 2.9 KiB and 512 one-letter text parts restores with that
/// start kept, valid on the stream and within the event bound, its first
/// path and first part kept, at most the drivers' 64 parts kept, and its
/// separate counts for paths and parts left out.
#[test]
fn an_older_checkpoints_full_tool_body_is_fitted_valid() {
    let mut body = with_older_driver(body_of(&encode(mid_turn_core().checkpoint_body())));
    let paths: Vec<serde_json::Value> = (0..48)
        .map(|index| json!({ "path": format!("/work/{index:02}/{}", "x".repeat(2900)) }))
        .collect();
    let parts: Vec<serde_json::Value> = (0..DIRECT_AGENT_MAX_LIST)
        .map(|_| json!({ "t": "text", "text": "p" }))
        .collect();
    let started = json!({ "t": "tool_call_started", "id": "full", "kind": "edit",
                          "title": "Edit", "locations": paths, "body": parts });
    let event: DirectAgentOutput =
        serde_json::from_value(started.clone()).expect("premise: readable");
    event.validate().expect("premise: valid as saved");
    assert!(
        encoded_len(&event) > MAX_EVENT_BYTES,
        "premise: past the bound"
    );
    body["runtime"]["transcript"] = json!([started]);

    let restored = decode(&blob_in(FORMAT_V2, &body)).expect("decodes");
    let [fitted] = restored.transcript.as_slice() else {
        panic!("one event: {:.200?}", restored.transcript)
    };
    fitted.validate().expect("valid on the stream");
    assert!(encoded_len(fitted) <= MAX_EVENT_BYTES, "{fitted:.200?}");
    let DirectAgentOutput::ToolCallStarted {
        id,
        locations,
        body,
        omitted_parts,
        diff_totals: None,
        ..
    } = fitted
    else {
        panic!("the start is kept: {fitted:.200?}")
    };
    assert_eq!(id, "full");
    assert!(!locations.is_empty() && locations.len() < 48);
    let kept = body.len() - 1;
    assert!((1..=MAX_KEPT_LIST).contains(&kept), "{kept} parts kept");
    assert_eq!(body[0], ToolBody::Text { text: "p".into() });
    let Some(ToolBody::Text { text: marker }) = body.last() else {
        panic!("the body ends with the marker")
    };
    assert_eq!(
        marker,
        &format!("… [{} paths not shown]", 48 - locations.len())
    );
    assert_eq!(*omitted_parts as usize, DIRECT_AGENT_MAX_LIST - kept);
}

/// A full body in an older checkpoint once gained a 513th part when
/// fitted, invalidating the whole event (R-77XBE, R-HADPJ). Keep the
/// full list if shortening the text suffices and never infer totals from
/// an older checkpoint, even when all the saved parts are diffs.
#[test]
fn an_older_checkpoints_full_body_of_cut_diffs_is_fitted_valid() {
    let mut body = with_older_driver(body_of(&encode(mid_turn_core().checkpoint_body())));
    let parts: Vec<serde_json::Value> = (0..DIRECT_AGENT_MAX_LIST)
        .map(|index| {
            json!({ "t": "diff", "path": format!("/w/{index}"),
                    "old_text": format!("old {}", "x".repeat(256)),
                    "new_text": format!("new {}", "y".repeat(256)) })
        })
        .collect();
    let started = json!({ "t": "tool_call_started", "id": "full", "kind": "edit",
                          "title": "Edit", "locations": [], "body": parts });
    let event: DirectAgentOutput =
        serde_json::from_value(started.clone()).expect("premise: readable");
    event.validate().expect("premise: valid as saved");
    assert!(
        encoded_len(&event) > MAX_EVENT_BYTES,
        "premise: past the bound"
    );
    body["runtime"]["transcript"] = json!([started]);

    let restored = decode(&blob_in(FORMAT_V2, &body)).expect("decodes");
    let [
        fitted @ DirectAgentOutput::ToolCallStarted {
            id,
            body,
            diff_totals: None,
            omitted_parts,
            ..
        },
    ] = restored.transcript.as_slice()
    else {
        panic!("the start is kept: {:.200?}", restored.transcript)
    };
    fitted.validate().expect("valid on the stream");
    assert_eq!(id, "full");
    assert!(encoded_len(fitted) <= MAX_EVENT_BYTES);
    assert_eq!(body.len(), DIRECT_AGENT_MAX_LIST);
    assert_eq!(*omitted_parts, 0);
    assert!(body.iter().all(|part| matches!(
        part,
        ToolBody::Diff {
            truncated: true,
            ..
        }
    )));
}

/// A saved marker might be the only record that anything was omitted.
/// Recognize its exact spelling on restore even in a small event, keep
/// the old sentence last and leave identical live output alone (R-PS4ZX).
#[test]
fn only_a_restore_recognizes_the_old_part_count() {
    for (text, remaining, count) in [
        ("… [6 parts not shown]", None, 6),
        (
            "… [1 path and 1 part not shown]",
            Some("… [1 path not shown]"),
            1,
        ),
        ("… [1 parts not shown]", Some("… [1 parts not shown]"), 0),
    ] {
        for sentence in [false, true] {
            let mut body = vec![ToolBody::Text { text: text.into() }];
            if sentence {
                body.push(ToolBody::Text {
                    text: CUT_DIFF_TEXT.into(),
                });
            }
            let event = DirectAgentOutput::ToolCallUpdated {
                id: "c".into(),
                title: None,
                locations: None,
                body: Some(body),
                diff_totals: None,
                omitted_parts: 0,
            };
            event.validate().expect("valid as saved");
            assert!(encoded_len(&event) <= MAX_EVENT_BYTES);
            assert_eq!(fit_event(event.clone()), std::slice::from_ref(&event));
            let restored = restore_events(
                FORMAT_V2,
                vec![serde_json::to_value(event).expect("saved")],
                0,
                0,
            );
            let [
                DirectAgentOutput::ToolCallUpdated {
                    body: Some(parts),
                    diff_totals: None,
                    omitted_parts,
                    ..
                },
            ] = restored.as_slice()
            else {
                panic!("restored update: {restored:?}")
            };
            assert_eq!(*omitted_parts, count);
            let expected: Vec<_> = remaining
                .into_iter()
                .chain(sentence.then_some(CUT_DIFF_TEXT))
                .map(|text| ToolBody::Text { text: text.into() })
                .collect();
            assert_eq!(*parts, expected);
        }
    }
}

/// Earlier supervisors put one sentence after all the diffs. Keep it
/// outside both the part allowance and omitted count, even with a full
/// list, long paths or a saved counter that cannot grow (R-HADPJ).
#[test]
fn an_older_checkpoints_cut_sentence_stays_last() {
    for (n, long_paths, count) in [
        (MAX_KEPT_LIST, false, 0),
        (DIRECT_AGENT_MAX_LIST - 1, false, 0),
        (MAX_KEPT_LIST, true, 0),
        (DIRECT_AGENT_MAX_LIST - 1, true, u32::MAX),
    ] {
        let path = if long_paths {
            "p".repeat(4096)
        } else {
            "p".into()
        };
        let mut parts = vec![json!({"t": "diff", "path": path, "new_text": "x".repeat(2500)}); n];
        parts.push(json!({"t": "text", "text": CUT_DIFF_TEXT}));
        let saved =
            json!({"t": "tool_call_updated", "id": "t", "omitted_parts": count, "body": parts});
        let event: DirectAgentOutput = serde_json::from_value(saved.clone()).expect("readable");
        event.validate().expect("valid as saved");
        assert!(encoded_len(&event) > MAX_EVENT_BYTES);
        let restored = restore_events(FORMAT_V2, vec![saved], 0, 0);
        let [
            event @ DirectAgentOutput::ToolCallUpdated {
                body: Some(body),
                diff_totals: None,
                omitted_parts,
                ..
            },
        ] = restored.as_slice()
        else {
            panic!("kept the call")
        };
        event.validate().expect("valid after fitting");
        assert!(encoded_len(event) <= MAX_EVENT_BYTES);
        let Some((ToolBody::Text { text }, kept)) = body.split_last() else {
            panic!("closing sentence")
        };
        assert_eq!(text, CUT_DIFF_TEXT);
        assert!(
            kept.iter()
                .all(|part| matches!(part, ToolBody::Diff { .. }))
        );
        if long_paths {
            assert!(!kept.is_empty() && kept.len() < MAX_KEPT_LIST);
        } else {
            assert_eq!(kept.len(), n);
        }
        assert_eq!(
            *omitted_parts,
            count.saturating_add((n - kept.len()) as u32)
        );
    }
}

/// Why: a request held from a format 1 or 2 checkpoint kept its title
/// alone, so its ask bar can offer only a refusal (R-2G0T3); shown without
/// a reason, that reads as a broken question. The restore says why once:
/// restores repeat on every adoption, and a second warning for the same
/// request, after the state was saved again, would be noise
/// (`DirectAgentDriver::on_restored`).
///
/// Specified: format 2's golden mid-turn checkpoint restores to a
/// transcript ending in one warning that the request can only be refused;
/// that core's own checkpoint restores with that one warning still there
/// and no second. With the request's refusing option turned into an
/// allowing one, the warning says any answer cancels it.
#[test]
fn a_request_adopted_without_its_action_says_why_once() {
    let golden = std::fs::read(golden_dir(FORMAT_V2).join("mid-turn.blob")).expect("golden");
    let why = |core: &Core| -> Vec<String> {
        snapshot_of(core)
            .transcript
            .into_iter()
            .filter_map(|event| match event {
                DirectAgentOutput::Notice {
                    kind: NoticeKind::Warning,
                    text,
                } if text.contains("without the details of what it asks to do") => Some(text),
                _ => None,
            })
            .collect()
    };
    let mut core = adopted(&golden);
    let said = why(&core);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].ends_with("You can only refuse this request."),
        "{}",
        said[0]
    );
    let again = adopted(&encode(core.checkpoint_body()));
    assert_eq!(why(&again), said, "said once, and kept");

    let mut body = body_of(&golden);
    body["driver"]["permissions"][0]["options"][1]["kind"] = json!("allow_always");
    let core = adopted(&blob_in(FORMAT_V2, &body));
    let said = why(&core);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].ends_with("choosing any option cancels it instead of approving it."),
        "{}",
        said[0]
    );
}

// ---- Lost output before format 7 -------------------------------------------------

/// Format `format`'s golden mid-turn checkpoint, with its open turn marked
/// uncertain when `uncertain`: what a build of that format saved once the
/// agent's output was lost during the turn. No golden before format 7
/// holds such a turn or any other sign of a loss, and they are never
/// regenerated.
fn golden_mid_turn(format: u16, uncertain: bool) -> serde_json::Value {
    let golden = std::fs::read(golden_dir(format).join("mid-turn.blob")).expect("golden");
    let mut body = body_of(&golden);
    let turn = body["driver"]["turn"]
        .as_object_mut()
        .expect("an open turn");
    if uncertain {
        turn.insert("uncertain".to_string(), json!(true));
    }
    body
}

/// Add `events` to the saved transcript in `body`, behind its first event,
/// which stands for an earlier run's.
fn insert_after_carried(body: &mut serde_json::Value, events: &[DirectAgentOutput]) {
    let transcript = body["runtime"]["transcript"]
        .as_array_mut()
        .expect("a transcript");
    let events = events
        .iter()
        .map(|event| serde_json::to_value(event).expect("encodes"));
    transcript.splice(1..1, events);
}

fn notice(kind: NoticeKind, text: &str) -> DirectAgentOutput {
    DirectAgentOutput::Notice {
        kind,
        text: text.to_string(),
    }
}

/// The warnings in `core`'s transcript that say a waiting request lost its
/// details, whichever reason they give.
fn lost_details_warnings(core: &Core) -> Vec<String> {
    snapshot_of(core)
        .transcript
        .into_iter()
        .filter_map(|event| match event {
            DirectAgentOutput::Notice {
                kind: NoticeKind::Warning,
                text,
            } if text.contains("a waiting permission request") => Some(text),
            _ => None,
        })
        .collect()
}

/// The finish time and outcome of every tool call `core`'s transcript shows
/// as ended, in order.
fn finishes(core: &Core) -> Vec<(Option<u64>, farhelm_proto::direct_agent::ToolOutcome)> {
    snapshot_of(core)
        .transcript
        .into_iter()
        .filter_map(|event| match event {
            DirectAgentOutput::ToolCallFinished {
                finished_at_ms,
                outcome,
                ..
            } => Some((finished_at_ms, outcome)),
            _ => None,
        })
        .collect()
}

/// The golden mid-turn checkpoint's waiting request, after checking that
/// `core` offers no approval of it: it has its title alone and lists only
/// its refusal, and one warning says that the details an earlier version
/// saved can't be trusted. `case` names the case in a failure.
fn withheld_request(core: &Core, case: &str) -> farhelm_proto::direct_agent::PermissionRequest {
    let said = lost_details_warnings(core);
    assert_eq!(said.len(), 1, "{case}: {said:?}");
    assert!(
        said[0].starts_with("An earlier version of Farhelm saved a waiting permission request")
            && said[0].contains("may be incomplete or outdated")
            && said[0].ends_with("You can only refuse this request."),
        "{case}: {}",
        said[0]
    );
    let [request] = snapshot_of(core)
        .pending_permissions
        .try_into()
        .expect("still waiting");
    assert_eq!(request.title, "Edit lib.rs", "{case}");
    assert!(
        request.locations.is_empty() && request.body.is_empty(),
        "{case}"
    );
    let listed: Vec<&str> = request.options.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(listed, ["o1"], "{case}: only the refusal");
    request
}

/// Check that `core`, restored from an older golden mid-turn checkpoint, is
/// not treated as having lost output: its edit still runs, and a new request
/// about an unseen call is held. Its waiting request can only be refused all
/// the same ([`withheld_request`]), as every older one.
fn no_loss_is_assumed(core: &mut Core, case: &str) {
    assert!(finishes(core).is_empty(), "{case}");
    withheld_request(core, case);
    assert!(unseen_call_is_held(core), "{case}");
}

/// Have the agent ask, under the JSON-RPC ID `id`, about `tool_call`, with an
/// allowing and a refusing option. Returns whether the request was held and
/// the events it caused. The agent's output must stand at a line start
/// ([`finish_half_line`]).
fn ask(core: &mut Core, id: &str, tool_call: Value) -> (bool, Vec<DirectAgentOutput>) {
    let waiting = snapshot_of(core).pending_permissions.len();
    core.take_fresh();
    stdout(
        core,
        &line(json!({ "jsonrpc": "2.0", "id": id,
            "method": "session/request_permission",
            "params": { "sessionId": "conv-1",
                "toolCall": tool_call,
                "options": [ { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                             { "optionId": "no", "name": "No", "kind": "reject_once" } ] } })),
        2_001,
    );
    let held = snapshot_of(core).pending_permissions.len() > waiting;
    (held, core.take_fresh())
}

/// Have the agent ask about a call it never reported, giving a summary
/// title alone, and return whether the request was held. One that was not
/// must say that lost output is why.
fn unseen_call_is_held(core: &mut Core) -> bool {
    finish_half_line(core, 2_000);
    let (held, fresh) = ask(
        core,
        "ask-new",
        json!({ "toolCallId": "unseen", "title": "Run command" }),
    );
    assert_eq!(
        !held,
        warned(&fresh, "after some of its output may have been lost"),
        "{fresh:?}"
    );
    held
}

/// Whether one of `events` is a warning that holds `words`.
fn warned(events: &[DirectAgentOutput], words: &str) -> bool {
    events.iter().any(|event| {
        matches!(event,
            DirectAgentOutput::Notice { kind: NoticeKind::Warning, text } if text.contains(words))
    })
}

/// Why: a build before format 7 kept a call's action across lost output,
/// and could show it on a request that arrived afterwards. Its checkpoint
/// says only that the turn is uncertain, so a turn it left open must count
/// as one that lost output now, or an upgrade would carry the very approval
/// format 7's guard withholds into this build (R-AE47K, R-2G0T3). A restore
/// cannot answer the agent, so a request already waiting stays, open to
/// refusal only, and the user has to be told why its details went.
///
/// Specified, for the golden mid-turn checkpoint of formats 3 to 6 with its
/// turn uncertain: the running edit is reported cancelled with no finish
/// time, and the waiting request about it shows its title alone and lists
/// only its refusal, with one warning saying that its saved details may be
/// incomplete or outdated. A new request about an unseen call is cancelled.
/// After the next adoption all of that still holds, with no second warning,
/// and refusing the waiting request resolves it. When that request offers
/// nothing that refuses, the warning says any answer cancels it.
#[test]
fn an_older_uncertain_turn_counts_as_lost_output() {
    for format in FORMAT_V3..=FORMAT_V6 {
        let mut body = golden_mid_turn(format, true);
        assert!(
            body["driver"]["permissions"][0].get("details").is_some(),
            "premise: format {format}'s waiting request kept its action"
        );
        let mut first = adopted(&blob_in(format, &body));
        assert_eq!(
            finishes(&first),
            [(None, farhelm_proto::direct_agent::ToolOutcome::Cancelled)],
            "format {format}"
        );
        let mut second = adopted(&encode(first.checkpoint_body()));
        for core in [&mut first, &mut second] {
            let request = withheld_request(core, &format!("format {format}"));
            assert!(!unseen_call_is_held(core), "format {format}");
            core.on_input(
                DirectAgentInput::RespondPermission {
                    request_id: request.request_id,
                    option_id: "o1".to_string(),
                },
                2_002,
            )
            .expect("a refusal");
            assert!(snapshot_of(core).pending_permissions.is_empty());
        }

        body["driver"]["permissions"][0]["options"][1]["kind"] = json!("allow_always");
        let said = lost_details_warnings(&adopted(&blob_in(format, &body)));
        assert_eq!(said.len(), 1, "format {format}: {said:?}");
        assert!(
            said[0].ends_with("choosing any option cancels it instead of approving it."),
            "{}",
            said[0]
        );
    }
}

/// Why: a request from format 1 or 2 has no details to drop, and the
/// restore already says why. A second warning about the same request would
/// give the user two different reasons for one loss. Their running calls are
/// also stored differently (`open_tools`), so that they are retired too
/// needs its own check.
///
/// Specified: the golden mid-turn checkpoints of formats 1 and 2 with their
/// turn uncertain restore with the older warning alone, the running edit is
/// reported cancelled with no finish time, and a new request about an unseen
/// call is cancelled.
#[test]
fn an_older_uncertain_turn_explains_a_request_without_details_once() {
    for format in [FORMAT_V1, FORMAT_V2] {
        let mut core = adopted(&blob_in(format, &golden_mid_turn(format, true)));
        let said = lost_details_warnings(&core);
        assert_eq!(said.len(), 1, "format {format}: {said:?}");
        assert!(
            said[0].contains("without the details of what it asks to do"),
            "{}",
            said[0]
        );
        assert_eq!(
            finishes(&core),
            [(None, farhelm_proto::direct_agent::ToolOutcome::Cancelled)],
            "format {format}"
        );
        assert!(!unseen_call_is_held(&mut core), "format {format}");
    }
}

/// Why: builds before format 9 could misread, shorten or lose part of what a
/// request or a tool call message said, and their checkpoint can't say
/// whether they did. An Allow on such details could approve what nobody was
/// shown, so honest requests lose theirs too, once (R-AE47K, R-2G0T3). The
/// same goes for the action kept for a running call, which a later request
/// that gives only the call's ID would show. No output is missing, though,
/// so the call must not be reported ended, and requests about other calls
/// must not be refused for nothing.
///
/// Specified, for the golden mid-turn checkpoint of formats 3 to 8 with its
/// turn certain, and again after the next adoption, with no second warning:
/// the edit still runs, and the waiting request about it can only be refused
/// ([`withheld_request`]). A new request that names the edit by its ID alone
/// is cancelled with a warning, and one about an unseen call is held. Once
/// the agent reports the edit's title, paths and content again, a request
/// that names it by its ID alone is held and shows that content. Format 9's
/// golden keeps the waiting request's details and both options, with no
/// warning, and a request that names the edit by its ID alone shows its diff.
#[test]
fn an_older_certain_turn_keeps_its_calls_without_their_saved_actions() {
    for format in FORMAT_V3..=FORMAT_V8 {
        let body = golden_mid_turn(format, false);
        assert!(
            body["driver"]["calls"][0].get("action").is_some(),
            "premise: format {format}'s running call kept its action"
        );
        let mut first = adopted(&blob_in(format, &body));
        let mut second = adopted(&encode(first.checkpoint_body()));
        for (core, when) in [(&mut first, "adopted"), (&mut second, "adopted again")] {
            let case = format!("format {format}, {when}");
            no_loss_is_assumed(core, &case);

            let (held, fresh) = ask(core, "ask-early", json!({ "toolCallId": "call-1" }));
            assert!(!held, "{case}");
            assert!(
                warned(
                    &fresh,
                    "about a tool call whose earlier details Farhelm did not keep"
                ),
                "{case}: {fresh:?}"
            );

            stdout(
                core,
                &line(json!({ "jsonrpc": "2.0", "method": "session/update",
                    "params": { "sessionId": "conv-1", "update": {
                        "sessionUpdate": "tool_call_update", "toolCallId": "call-1",
                        "title": "Edit main.rs", "locations": [ { "path": "/w/main.rs" } ],
                        "content": [ { "type": "diff", "path": "/w/main.rs",
                            "oldText": "a", "newText": "b" } ] } } })),
                2_002,
            );
            let (held, fresh) = ask(core, "ask-late", json!({ "toolCallId": "call-1" }));
            assert!(held, "{case}: {fresh:?}");
            let asked = snapshot_of(core).pending_permissions;
            let asked = asked.last().expect("the new request");
            assert_eq!(asked.title, "Edit main.rs", "{case}");
            assert!(
                matches!(&asked.body[..],
                    [ToolBody::Diff { new_text, .. }] if new_text == "b"),
                "{case}: {asked:?}"
            );
            assert_eq!(asked.options.len(), 2, "{case}");
        }
    }

    let mut core = adopted(&blob_in(FORMAT_V9, &golden_mid_turn(FORMAT_V9, false)));
    assert!(finishes(&core).is_empty());
    assert_eq!(lost_details_warnings(&core), [""; 0]);
    let [request] = snapshot_of(&core)
        .pending_permissions
        .try_into()
        .expect("still waiting");
    assert_eq!(request.options.len(), 2);
    assert!(matches!(&request.body[..], [ToolBody::Diff { .. }]));
    finish_half_line(&mut core, 2_000);
    let (held, fresh) = ask(&mut core, "ask-again", json!({ "toolCallId": "call-1" }));
    assert!(held, "{fresh:?}");
    let asked = snapshot_of(&core).pending_permissions;
    assert_eq!(asked[1].body, request.body, "the call's kept action");
}

/// Why: builds between the context reading and format 10 saved the reading
/// in format 9, which no golden shows. An update from one must drop neither
/// the reading nor the prompt still waiting for a sign of a read (R-ACCKR).
///
/// Spec: the golden mid-turn checkpoint of format 9 with a reading added is
/// adopted with that reading and its one sent prompt still unread, and both
/// survive a second adoption, now from format 20.
#[test]
fn a_format_9_context_reading_survives_beside_an_open_prompt() {
    let mut body = golden_mid_turn(FORMAT_V9, false);
    body["driver"]["meta"]["context"] = json!({"used": 42, "size": 100});
    let mut first = adopted(&blob_in(FORMAT_V9, &body));
    let again = adopted(&encode(first.checkpoint_body()));
    for core in [&first, &again] {
        assert_eq!(snapshot_of(core).meta.context, ContextUsage::new(42, 100));
        assert_eq!(core.record.unread(), 1);
    }
}

/// Why: the uncertain mark goes with the turn that had it, and a session
/// that lost output between turns never had one. What was lost may have
/// ended or changed its tool calls, or started one that a request names
/// next. The loss itself is in the saved transcript, and when a long
/// conversation has dropped its oldest part, a loss can no longer be ruled
/// out (R-AE47K, R-2G0T3).
///
/// Specified, for the golden mid-turn checkpoint of formats 3 to 6, whose
/// turn is certain, with one of these: a gap in its output, with or without
/// a Restart separator before it, the warning about lost output, that
/// warning as builds before format 5 saved it (a plain one), or its earlier
/// events dropped with no Restart separator left. The running edit is
/// reported cancelled with no finish time, the waiting request can only be
/// refused ([`withheld_request`]), and a new request about an unseen call
/// is cancelled. The turn stays certain. After the next adoption all of
/// that still holds, with no second warning. The warning's words are
/// written out here because released builds saved them.
#[test]
fn an_older_run_that_may_have_lost_output_withholds_approval() {
    let lost = "some of the agent's output was lost; if the turn seems stuck, cancel it";
    let signs = [
        (
            "a gap",
            vec![DirectAgentOutput::OutputGap { omitted: None }],
        ),
        (
            "a lost-output warning",
            vec![notice(NoticeKind::OutputLost, lost)],
        ),
        (
            "an old lost-output warning",
            vec![notice(NoticeKind::Warning, lost)],
        ),
        (
            "a gap after a Restart",
            vec![
                notice(
                    NoticeKind::Info,
                    farhelm_proto::direct_agent::RESTART_SEPARATOR,
                ),
                DirectAgentOutput::OutputGap { omitted: None },
            ],
        ),
        ("dropped events", Vec::new()),
    ];
    for format in FORMAT_V3..=FORMAT_V6 {
        for (sign, events) in &signs {
            let case = format!("format {format}, {sign}");
            let mut body = golden_mid_turn(format, false);
            if events.is_empty() {
                body["runtime"]["earlier_omitted"] = json!(true);
            } else {
                insert_after_carried(&mut body, events);
            }
            let mut first = adopted(&blob_in(format, &body));
            assert_eq!(
                finishes(&first),
                [(None, farhelm_proto::direct_agent::ToolOutcome::Cancelled)],
                "{case}"
            );
            let mut second = adopted(&encode(first.checkpoint_body()));
            for core in [&mut first, &mut second] {
                withheld_request(core, &case);
                let turn = snapshot_of(core).turn.expect("the turn goes on");
                assert!(!turn.uncertain, "{case}");
                assert!(!unseen_call_is_held(core), "{case}");
            }
        }
    }
}

/// Why: a Restart starts a new agent process, so what an earlier run lost
/// says nothing about this one's tool calls, and neither do dropped events
/// once the separator shows that the run is saved whole. Format 7 and later
/// record a loss themselves and clear it once the agent has answered, while
/// the gap stays in the transcript. Reading a loss into any of these would
/// report running calls ended and refuse requests about new ones for
/// nothing, at every update or every supervisor restart.
///
/// Specified: no loss is assumed ([`no_loss_is_assumed`]) for format 6's
/// golden mid-turn checkpoint with a gap and a lost-output warning before a
/// Restart separator and its earlier events dropped, nor for the same run
/// saved in format 7 with a gap in it, its earlier events dropped, no
/// separator and no loss on record.
#[test]
fn a_loss_that_is_not_this_older_runs_ends_no_tool_call() {
    let gap = DirectAgentOutput::OutputGap { omitted: None };
    let mut body = golden_mid_turn(FORMAT_V6, false);
    insert_after_carried(
        &mut body,
        &[
            gap.clone(),
            notice(NoticeKind::OutputLost, "lost by the run before"),
            notice(
                NoticeKind::Info,
                farhelm_proto::direct_agent::RESTART_SEPARATOR,
            ),
        ],
    );
    body["runtime"]["earlier_omitted"] = json!(true);
    no_loss_is_assumed(&mut adopted(&blob_in(FORMAT_V6, &body)), "an earlier run's");

    let mut body = golden_mid_turn(FORMAT_V7, false);
    insert_after_carried(&mut body, &[gap]);
    body["runtime"]["earlier_omitted"] = json!(true);
    no_loss_is_assumed(&mut adopted(&blob_in(FORMAT_V7, &body)), "format 7's");
}
