//! Tests of the direct-agent stream format: the wire shape a viewer and the supervisor agree on, the decode hardening
//! R-29ZYE asks of every stream, and the size bounds R-4DZA6 sets for what a viewer may send.

use super::*;

// ---- Fixtures --------------------------------------------------------------------------------------------------------

/// A permission request with one option of each kind, as the ask bar renders it.
fn request() -> PermissionRequest {
    PermissionRequest {
        request_id: "perm-1".into(),
        tool_call: Some("tool-1".into()),
        title: "cargo test -p farhelm-proto".into(),
        options: vec![
            PermissionOption {
                id: "allow".into(),
                label: "Allow once".into(),
                kind: PermissionOptionKind::AllowOnce,
            },
            PermissionOption {
                id: "always".into(),
                label: "Always allow".into(),
                kind: PermissionOptionKind::AllowAlways,
            },
            PermissionOption {
                id: "reject".into(),
                label: "Reject".into(),
                kind: PermissionOptionKind::RejectOnce,
            },
            PermissionOption {
                id: "never".into(),
                label: "Never".into(),
                kind: PermissionOptionKind::RejectAlways,
            },
        ],
    }
}

/// Session metadata advertising a mode, a model and an effort choice, and a command.
fn meta() -> SessionMeta {
    SessionMeta {
        modes: vec![ModeInfo {
            id: "auto".into(),
            name: "Auto".into(),
            description: Some("Asks before risky tools".into()),
        }],
        current_mode: Some("auto".into()),
        config_options: vec![
            ConfigOption {
                id: "model".into(),
                name: "Model".into(),
                category: ConfigCategory::Model,
                current: "gemini-4-neon".into(),
                choices: vec![ConfigChoice {
                    id: "gemini-4-neon".into(),
                    name: "Gemini 4 Neon".into(),
                }],
            },
            ConfigOption {
                id: "effort".into(),
                name: "Effort".into(),
                category: ConfigCategory::Effort,
                current: "high".into(),
                choices: vec![ConfigChoice {
                    id: "high".into(),
                    name: "High".into(),
                }],
            },
        ],
        commands: vec![CommandInfo {
            name: "compact".into(),
            description: None,
        }],
        mid_turn_prompts: true,
    }
}

/// One of every output event a snapshot's transcript may hold (all but the snapshot and the [`live_only_events`]), so
/// a test that walks them misses no variant. The match in [`every_output_variant_is_covered`] fails to compile when a
/// variant is added without a case, and the tag check fails until it has a fixture here or in [`live_only_events`].
fn every_event() -> Vec<DirectAgentOutput> {
    vec![
        DirectAgentOutput::UserPrompt {
            text: "fix the build".into(),
            attachments: vec!["/tmp/upload/screen.png".into()],
        },
        DirectAgentOutput::AssistantTextDelta {
            text: "Looking.".into(),
        },
        DirectAgentOutput::ThoughtDelta {
            text: "The error is in lib.rs".into(),
        },
        DirectAgentOutput::ToolCallStarted {
            id: "tool-1".into(),
            kind: ToolKind::Edit,
            title: "Edit lib.rs".into(),
            locations: vec![ToolLocation {
                path: "/src/lib.rs".into(),
                line: Some(12),
            }],
            body: vec![ToolBody::Diff {
                path: "/src/lib.rs".into(),
                old_text: Some("a".into()),
                new_text: "b".into(),
            }],
        },
        DirectAgentOutput::ToolCallUpdated {
            id: "tool-1".into(),
            title: None,
            locations: None,
            body: Some(vec![ToolBody::Text { text: "ok".into() }]),
        },
        DirectAgentOutput::ToolCallFinished {
            id: "tool-1".into(),
            outcome: ToolOutcome::Completed,
            body: None,
        },
        DirectAgentOutput::PlanUpdated {
            entries: vec![PlanEntry {
                content: "Fix the build".into(),
                status: PlanStatus::InProgress,
            }],
        },
        DirectAgentOutput::PermissionRequested(request()),
        DirectAgentOutput::PermissionResolved {
            request_id: "perm-1".into(),
            outcome: PermissionOutcome::Selected {
                option_id: "allow".into(),
            },
        },
        DirectAgentOutput::TurnStarted {
            turn: 1,
            started_at_ms: 1_000,
        },
        DirectAgentOutput::TurnFinished {
            turn: 1,
            stop_reason: StopReason::EndTurn,
            finished_at_ms: 2_000,
        },
        DirectAgentOutput::SessionMetaUpdated(meta()),
        DirectAgentOutput::Notice {
            kind: NoticeKind::CheckoutPrep,
            text: "Cloning into 'repo'...".into(),
        },
        DirectAgentOutput::OutputGap { omitted: Some(3) },
        DirectAgentOutput::Exited {
            code: Some(0),
            signal: None,
        },
    ]
}

/// One of every live-only output event: those that describe the session's state as it changes and never sit in a
/// snapshot's transcript, so [`snapshot`] cannot carry them the way it carries [`every_event`].
fn live_only_events() -> Vec<DirectAgentOutput> {
    vec![DirectAgentOutput::PhaseChanged {
        phase: DirectAgentPhase::SessionLost,
    }]
}

/// A snapshot holding every transcript event in its transcript and a pending permission.
fn snapshot() -> DirectAgentOutput {
    DirectAgentOutput::Snapshot(DirectAgentSnapshot {
        phase: DirectAgentPhase::Ready,
        run: FailedRun::Id([0x5a; 16]),
        meta: meta(),
        plan: vec![PlanEntry {
            content: "Fix the build".into(),
            status: PlanStatus::Pending,
        }],
        turn: Some(ActiveTurn {
            turn: 1,
            started_at_ms: 1_000,
        }),
        pending_permissions: vec![request()],
        queued_prompts: vec![QueuedPrompt {
            text: "and then the tests".into(),
            attachments: vec!["/home/u/.farhelm/uploads/log.txt".into()],
        }],
        transcript: every_event(),
        earlier_omitted: true,
    })
}

// ---- Wire shape --------------------------------------------------------------------------------------------------------

/// Every output variant survives encode then decode unchanged, including a snapshot that nests all the transcript
/// events and the live-only events outside one.
///
/// Why: the viewer and the supervisor are separate builds sharing these types, and a variant that does not round-trip
/// (a `skip_serializing_if` without a matching `default`, say) would break the stream for that event only, in a way
/// that no other test would notice until a real agent produced it.
#[test]
fn every_output_variant_round_trips() {
    let mut events = every_event();
    events.extend(live_only_events());
    events.push(snapshot());
    for event in events {
        let bytes = event.encode().expect("encode");
        assert_eq!(DirectAgentOutput::decode(&bytes).expect("decode"), event);
    }
}

/// Every input variant survives encode then decode unchanged.
///
/// Why: the same build-skew reasoning as for output, for the messages the supervisor acts on.
#[test]
fn every_input_variant_round_trips() {
    for input in every_input() {
        let bytes = input.encode().expect("encode");
        assert_eq!(DirectAgentInput::decode(&bytes).expect("decode"), input);
    }
}

/// One of every input variant. The match makes a new variant a compile error here until it has a case.
fn every_input() -> Vec<DirectAgentInput> {
    let all = vec![
        DirectAgentInput::SendPrompt {
            text: "hello".into(),
            attachments: vec!["/tmp/upload/a.txt".into()],
        },
        DirectAgentInput::CancelTurn,
        DirectAgentInput::RespondPermission {
            request_id: "perm-1".into(),
            option_id: "allow".into(),
        },
        DirectAgentInput::SetConfigOption {
            option_id: "model".into(),
            value: "gemini-4-neon".into(),
        },
        DirectAgentInput::SetMode {
            mode_id: "auto".into(),
        },
        DirectAgentInput::NewConversation,
    ];
    for input in &all {
        match input {
            DirectAgentInput::SendPrompt { .. }
            | DirectAgentInput::CancelTurn
            | DirectAgentInput::RespondPermission { .. }
            | DirectAgentInput::SetConfigOption { .. }
            | DirectAgentInput::SetMode { .. }
            | DirectAgentInput::NewConversation => {}
        }
    }
    all
}

/// Every output variant's wire tag, one per variant. The exhaustive match in [`every_output_variant_is_covered`] maps
/// each variant to its tag, so a new variant fails to compile there until it has one, and its tag must then be listed
/// here for the fixture check to pass.
const OUTPUT_TAGS: [&str; 17] = [
    "snapshot",
    "user_prompt",
    "assistant_text_delta",
    "thought_delta",
    "tool_call_started",
    "tool_call_updated",
    "tool_call_finished",
    "plan_updated",
    "permission_requested",
    "permission_resolved",
    "turn_started",
    "turn_finished",
    "session_meta_updated",
    "notice",
    "output_gap",
    "exited",
    "phase_changed",
];

/// The fixtures cover exactly the output variants in [`OUTPUT_TAGS`], and each fixture's `t` on the wire is its
/// variant's tag; adding a variant without a match arm fails to compile, and one without a fixture or a listed tag
/// fails here.
///
/// Why: [`every_output_variant_round_trips`] is only as complete as [`every_event`], and comparing against a count
/// would let one variant's missing fixture hide behind another's duplicate.
#[test]
fn every_output_variant_is_covered() {
    let mut seen = std::collections::BTreeSet::new();
    let mut events = every_event();
    events.extend(live_only_events());
    events.push(snapshot());
    for event in &events {
        let tag = match event {
            DirectAgentOutput::Snapshot(_) => "snapshot",
            DirectAgentOutput::UserPrompt { .. } => "user_prompt",
            DirectAgentOutput::AssistantTextDelta { .. } => "assistant_text_delta",
            DirectAgentOutput::ThoughtDelta { .. } => "thought_delta",
            DirectAgentOutput::ToolCallStarted { .. } => "tool_call_started",
            DirectAgentOutput::ToolCallUpdated { .. } => "tool_call_updated",
            DirectAgentOutput::ToolCallFinished { .. } => "tool_call_finished",
            DirectAgentOutput::PlanUpdated { .. } => "plan_updated",
            DirectAgentOutput::PermissionRequested(_) => "permission_requested",
            DirectAgentOutput::PermissionResolved { .. } => "permission_resolved",
            DirectAgentOutput::TurnStarted { .. } => "turn_started",
            DirectAgentOutput::TurnFinished { .. } => "turn_finished",
            DirectAgentOutput::SessionMetaUpdated(_) => "session_meta_updated",
            DirectAgentOutput::Notice { .. } => "notice",
            DirectAgentOutput::OutputGap { .. } => "output_gap",
            DirectAgentOutput::Exited { .. } => "exited",
            DirectAgentOutput::PhaseChanged { .. } => "phase_changed",
        };
        let wire: serde_json::Value = serde_json::from_slice(&event.encode().unwrap()).unwrap();
        assert_eq!(wire["t"], tag, "{event:?}");
        seen.insert(tag);
    }
    assert_eq!(
        seen,
        OUTPUT_TAGS
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>(),
        "one fixture per variant"
    );
}

/// The `t` tag and field names are pinned for representative input and output messages, and the input tags the helm
/// counts as the user's attention are all among them.
///
/// Why: the helm reads the input `t` tag without decoding the rest (R-QFDQ8), and the desktop app's renderer is
/// written against these names; a serde attribute change would silently rename them on the wire.
#[test]
fn json_shape_is_pinned() {
    let prompt = DirectAgentInput::SendPrompt {
        text: "hi".into(),
        attachments: vec![],
    };
    assert_eq!(
        String::from_utf8(prompt.encode().unwrap()).unwrap(),
        r#"{"t":"send_prompt","text":"hi"}"#
    );
    assert_eq!(
        String::from_utf8(DirectAgentInput::CancelTurn.encode().unwrap()).unwrap(),
        r#"{"t":"cancel_turn"}"#
    );
    let respond = DirectAgentInput::RespondPermission {
        request_id: "r".into(),
        option_id: "o".into(),
    };
    assert_eq!(
        String::from_utf8(respond.encode().unwrap()).unwrap(),
        r#"{"t":"respond_permission","request_id":"r","option_id":"o"}"#
    );
    assert_eq!(
        String::from_utf8(DirectAgentInput::NewConversation.encode().unwrap()).unwrap(),
        r#"{"t":"new_conversation"}"#
    );
    let finished = DirectAgentOutput::TurnFinished {
        turn: 2,
        stop_reason: StopReason::MaxTokens,
        finished_at_ms: 5,
    };
    assert_eq!(
        String::from_utf8(finished.encode().unwrap()).unwrap(),
        r#"{"t":"turn_finished","turn":2,"stop_reason":"max_tokens","finished_at_ms":5}"#
    );
    let body = ToolBody::Diff {
        path: "/a".into(),
        old_text: None,
        new_text: "x".into(),
    };
    assert_eq!(
        serde_json::to_string(&body).unwrap(),
        r#"{"t":"diff","path":"/a","new_text":"x"}"#
    );
}

/// Why: whether an agent takes a prompt mid-turn joined the session metadata after its protocol version shipped, as an
/// additive field (R-GHG95). That holds only while a false flag stays off the wire, so the metadata every older build
/// sends and expects is byte for byte what it was, and while metadata without the flag decodes as false, which is the
/// queueing every older peer does.
///
/// Specified: metadata with the flag set encodes it as `mid_turn_prompts: true`; with it clear, the field is absent;
/// metadata without the field decodes with it clear.
#[test]
fn the_mid_turn_flag_is_pinned_and_absent_when_clear() {
    let set = DirectAgentOutput::SessionMetaUpdated(SessionMeta {
        mid_turn_prompts: true,
        ..SessionMeta::default()
    });
    assert_eq!(
        String::from_utf8(set.encode().unwrap()).unwrap(),
        r#"{"t":"session_meta_updated","mid_turn_prompts":true}"#
    );
    let clear = DirectAgentOutput::SessionMetaUpdated(SessionMeta::default());
    assert_eq!(
        String::from_utf8(clear.encode().unwrap()).unwrap(),
        r#"{"t":"session_meta_updated"}"#
    );
    let older: SessionMeta = serde_json::from_str(r#"{"current_mode":"auto"}"#).unwrap();
    assert!(!older.mid_turn_prompts);
}

/// Why: R-MG4R6. A Restart's separator is the one mark of where the current run's transcript starts, and checkpoints
/// keep the separators of runs carried long ago. A changed text would leave those unrecognized, and a viewer would
/// then read an earlier run's checkout notices as the current run's while it starts. The literal is pinned here, so a
/// change to the constant fails a test that names why it must not change.
///
/// Specified: `RESTART_SEPARATOR` reads exactly `Restarted: the conversation continues below`.
#[test]
fn the_restart_separator_text_is_pinned() {
    assert_eq!(
        RESTART_SEPARATOR,
        "Restarted: the conversation continues below"
    );
}

/// Why: the phase joined the stream with protocol 99 as a required snapshot field and a new tagged event (R-6A50T,
/// R-MG4R6), and the desktop app matches on these exact strings. A serde attribute change would rename them on the
/// wire without any other test noticing, and a snapshot that decoded without a phase would leave a viewer guessing
/// whether the agent can take a prompt.
///
/// Specified: each phase encodes as its snake_case name in a `phase_changed` event; a snapshot carries its phase as a
/// `phase` field; a snapshot without one is refused at decode.
#[test]
fn the_phase_is_pinned_and_required() {
    for (phase, name) in [
        (DirectAgentPhase::Starting, "starting"),
        (DirectAgentPhase::Ready, "ready"),
        (DirectAgentPhase::Failed, "failed"),
        (DirectAgentPhase::SessionLost, "session_lost"),
    ] {
        let event = DirectAgentOutput::PhaseChanged { phase };
        assert_eq!(
            String::from_utf8(event.encode().unwrap()).unwrap(),
            format!(r#"{{"t":"phase_changed","phase":"{name}"}}"#)
        );
    }
    let snapshot = DirectAgentOutput::Snapshot(DirectAgentSnapshot {
        phase: DirectAgentPhase::Starting,
        run: FailedRun::Unknown,
        meta: SessionMeta::default(),
        plan: vec![],
        turn: None,
        pending_permissions: vec![],
        queued_prompts: vec![],
        transcript: vec![],
        earlier_omitted: false,
    });
    assert_eq!(
        String::from_utf8(snapshot.encode().unwrap()).unwrap(),
        r#"{"t":"snapshot","phase":"starting","run":"unknown","meta":{}}"#
    );
    assert!(DirectAgentOutput::decode(br#"{"t":"snapshot","run":"unknown","meta":{}}"#).is_err());
}

/// The run a snapshot shows is pinned on the wire and required.
///
/// Why: a viewer sends the prompts waiting in it only to the run they were typed for (R-6A50T, R-A70GF), and the run
/// is the one thing that tells a reattachment from a replacement once the transcript no longer shows a Restart
/// separator. A snapshot that decoded without one would leave the viewer to guess, and the guess that keeps the queue
/// is the one that sends it to the wrong run. The run joined the stream with protocol 105.
///
/// Specified: the run encodes as a `run` field holding the same scalar a direct Error carries (32 lowercase hex digits,
/// or `unknown`) and decodes back to the same value; a snapshot without the field, or with any other string, is
/// refused at decode.
#[test]
fn the_snapshot_run_is_pinned_and_required() {
    let run = FailedRun::Id(std::array::from_fn(|i| i as u8));
    let snapshot = DirectAgentOutput::Snapshot(DirectAgentSnapshot {
        phase: DirectAgentPhase::Ready,
        run,
        meta: SessionMeta::default(),
        plan: vec![],
        turn: None,
        pending_permissions: vec![],
        queued_prompts: vec![],
        transcript: vec![],
        earlier_omitted: false,
    });
    let wire =
        r#"{"t":"snapshot","phase":"ready","run":"000102030405060708090a0b0c0d0e0f","meta":{}}"#;
    assert_eq!(String::from_utf8(snapshot.encode().unwrap()).unwrap(), wire);
    assert_eq!(
        DirectAgentOutput::decode(wire.as_bytes()).unwrap(),
        snapshot
    );
    assert!(DirectAgentOutput::decode(br#"{"t":"snapshot","phase":"ready","meta":{}}"#).is_err());
    assert!(
        DirectAgentOutput::decode(
            br#"{"t":"snapshot","phase":"ready","run":"restart-2","meta":{}}"#
        )
        .is_err()
    );
}

/// An unknown field is tolerated, as the grid stream tolerates one.
///
/// Why: within one protocol version both sides are the same build, but a tolerated field keeps an additive change
/// from needing a lockstep edit of every fixture; an unknown `t` stays an error (next test).
#[test]
fn unknown_fields_are_tolerated() {
    let input = DirectAgentInput::decode(br#"{"t":"cancel_turn","extra":1}"#).unwrap();
    assert_eq!(input, DirectAgentInput::CancelTurn);
}

// ---- Decode hardening (R-29ZYE) ----------------------------------------------------------------------------------------

/// A message that is not a JSON object, has an unknown or missing `t`, or is malformed is refused.
///
/// Why: serde reads an internally tagged enum from a JSON array, and a lenient decoder here would let a peer reach the
/// supervisor's handling with a shape no viewer sends.
#[test]
fn malformed_messages_are_refused() {
    for bytes in [
        &br#"["cancel_turn"]"#[..],
        br#""cancel_turn""#,
        br#"{"t":"launch_missiles"}"#,
        br#"{"text":"hi"}"#,
        br#"{"t":"send_prompt"}"#,
        b"not json",
    ] {
        assert!(
            DirectAgentInput::decode(bytes).is_err(),
            "{}",
            String::from_utf8_lossy(bytes)
        );
        assert!(DirectAgentOutput::decode(bytes).is_err());
    }
}

/// Identifiers that are empty, too long, or carry control characters are refused in both directions.
///
/// Why: identifiers are echoed back verbatim and may be shown, so an escape sequence or a megabyte ID from a hostile
/// agent must stop at decode.
#[test]
fn identifiers_are_bounded() {
    let long = "x".repeat(DIRECT_AGENT_MAX_ID_BYTES + 1);
    let at_limit = "x".repeat(DIRECT_AGENT_MAX_ID_BYTES);
    for (id, ok) in [
        ("", false),
        ("a\u{1b}[2J", false),
        ("a\nb", false),
        (long.as_str(), false),
        (at_limit.as_str(), true),
    ] {
        let input = DirectAgentInput::SetMode { mode_id: id.into() };
        assert_eq!(input.validate().is_ok(), ok, "{id:?}");
        let output = DirectAgentOutput::ToolCallFinished {
            id: id.into(),
            outcome: ToolOutcome::Failed,
            body: None,
        };
        assert_eq!(output.validate().is_ok(), ok, "{id:?}");
    }
}

/// A snapshot whose transcript holds another snapshot, or more events than the bound, is refused.
///
/// Why: nesting would make the catch-up message recursive, so its size and decode cost would no longer follow from
/// the transcript bound.
#[test]
fn snapshot_transcript_is_flat_and_bounded() {
    let DirectAgentOutput::Snapshot(mut inner) = snapshot() else {
        unreachable!()
    };
    inner.transcript = vec![snapshot()];
    assert!(
        DirectAgentOutput::Snapshot(inner.clone())
            .validate()
            .is_err()
    );

    inner.transcript =
        vec![DirectAgentOutput::OutputGap { omitted: None }; DIRECT_AGENT_MAX_SNAPSHOT_EVENTS];
    assert!(
        DirectAgentOutput::Snapshot(inner.clone())
            .validate()
            .is_ok()
    );
    inner
        .transcript
        .push(DirectAgentOutput::OutputGap { omitted: None });
    assert!(DirectAgentOutput::Snapshot(inner).validate().is_err());
}

/// Why: a phase change is live-only (R-6A50T). A viewer reads the phase from the snapshot and then from live changes;
/// one replayed from a transcript would set a stale phase over the snapshot's current one, so a viewer attaching to a
/// ready agent could show it as still starting.
///
/// Specified: a snapshot whose transcript holds a phase change is refused by `validate`, by `encode` and by `decode`,
/// while the same event outside a snapshot is valid.
#[test]
fn snapshot_transcript_refuses_a_phase_change() {
    let DirectAgentOutput::Snapshot(mut inner) = snapshot() else {
        unreachable!()
    };
    let change = DirectAgentOutput::PhaseChanged {
        phase: DirectAgentPhase::Ready,
    };
    assert!(change.validate().is_ok());
    inner.transcript.push(change);
    let nested = DirectAgentOutput::Snapshot(inner);
    assert!(nested.validate().is_err());
    assert!(nested.encode().is_err());
    let bytes = serde_json::to_vec(&nested).unwrap();
    assert!(DirectAgentOutput::decode(&bytes).is_err());
}

/// A permission request with no option, or more options than the list bound, is refused.
///
/// Why: a request with nothing to choose would hold the session Waiting with no way out but cancelling the turn.
#[test]
fn permission_options_are_bounded() {
    let mut empty = request();
    empty.options.clear();
    assert!(
        DirectAgentOutput::PermissionRequested(empty)
            .validate()
            .is_err()
    );
    let mut many = request();
    many.options = vec![many.options[0].clone(); DIRECT_AGENT_MAX_LIST + 1];
    assert!(
        DirectAgentOutput::PermissionRequested(many)
            .validate()
            .is_err()
    );
}

/// An output message over the outbound frame bound is refused before parsing.
///
/// Why: the length check must come before allocation-heavy parsing, and a supervisor must never encode a message the
/// helm would drop.
#[test]
fn output_size_is_bounded() {
    let text = "x".repeat(DIRECT_AGENT_MAX_OUTPUT_MESSAGE);
    let event = DirectAgentOutput::AssistantTextDelta { text };
    assert!(matches!(
        event.encode(),
        Err(DirectAgentError::TooLarge { .. })
    ));
    let mut bytes = br#"{"t":"exited"}"#.to_vec();
    bytes.resize(DIRECT_AGENT_MAX_OUTPUT_MESSAGE + 1, b' ');
    assert!(matches!(
        DirectAgentOutput::decode(&bytes),
        Err(DirectAgentError::TooLarge { .. })
    ));
}

// ---- Prompt bounds (R-4DZA6) -------------------------------------------------------------------------------------------

/// The prompt bound sits strictly below the client frame ceiling, and it is measured on the encoded message.
///
/// Why: the helm ends an attachment whose client frame passes 64 KiB (R-4DZA6). A prompt that encodes to 64 KiB
/// would end the user's attachment instead of drawing the composer's own refusal; escaping makes the encoded size
/// the only safe measure.
#[test]
fn prompt_bound_is_below_the_frame_ceiling() {
    const { assert!(DIRECT_AGENT_MAX_PROMPT_MESSAGE < DIRECT_AGENT_MAX_INPUT_MESSAGE) };

    let overhead = DirectAgentInput::SendPrompt {
        text: String::new(),
        attachments: vec![],
    }
    .encode()
    .unwrap()
    .len();
    let fits = DirectAgentInput::SendPrompt {
        text: "x".repeat(DIRECT_AGENT_MAX_PROMPT_MESSAGE - overhead),
        attachments: vec![],
    };
    let bytes = fits.encode().unwrap();
    assert_eq!(bytes.len(), DIRECT_AGENT_MAX_PROMPT_MESSAGE);
    assert_eq!(DirectAgentInput::decode(&bytes).unwrap(), fits);

    let over = DirectAgentInput::SendPrompt {
        text: "x".repeat(DIRECT_AGENT_MAX_PROMPT_MESSAGE - overhead + 1),
        attachments: vec![],
    };
    assert!(matches!(
        over.encode(),
        Err(DirectAgentError::TooLarge { .. })
    ));

    // A text short in characters but long once escaped: each control character encodes as six bytes.
    let escaped = DirectAgentInput::SendPrompt {
        text: "\u{1}".repeat(DIRECT_AGENT_MAX_PROMPT_MESSAGE / 6 + 1),
        attachments: vec![],
    };
    assert!(matches!(
        escaped.encode(),
        Err(DirectAgentError::TooLarge { .. })
    ));
}

/// A prompt-sized frame between the prompt bound and the frame ceiling is refused on decode, while a non-prompt
/// message of the same size is not refused for size.
///
/// Why: the supervisor enforces the same bound the composer does, so a viewer that skipped the composer check still
/// cannot send a prompt past it.
#[test]
fn decode_holds_prompts_to_their_bound() {
    let mut prompt = br#"{"t":"send_prompt","text":"x"}"#.to_vec();
    prompt.resize(DIRECT_AGENT_MAX_PROMPT_MESSAGE + 1, b' ');
    assert!(matches!(
        DirectAgentInput::decode(&prompt),
        Err(DirectAgentError::TooLarge { .. })
    ));
    let mut cancel = br#"{"t":"cancel_turn"}"#.to_vec();
    cancel.resize(DIRECT_AGENT_MAX_PROMPT_MESSAGE + 1, b' ');
    assert_eq!(
        DirectAgentInput::decode(&cancel).unwrap(),
        DirectAgentInput::CancelTurn
    );
}

/// Attachments are absolute host paths, bounded in number and length, without NUL or control characters.
///
/// Why: a prompt carries only a path, never contents; which file it names is the trusted helm's choice (R-MQ6EB).
/// Anything that is not a plain absolute path (file contents, a relative path, a path smuggling a terminal escape) must
/// not reach the agent.
#[test]
fn attachments_are_host_paths() {
    let send = |attachments: Vec<String>| {
        DirectAgentInput::SendPrompt {
            text: "see attached".into(),
            attachments,
        }
        .validate()
    };
    assert!(send(vec!["/tmp/upload/a.png".into()]).is_ok());
    assert!(send(vec!["relative/a.png".into()]).is_err());
    assert!(send(vec!["".into()]).is_err());
    assert!(send(vec!["/tmp/a\0b".into()]).is_err());
    assert!(send(vec!["/tmp/a\u{1b}b".into()]).is_err());
    assert!(
        send(vec![format!(
            "/{}",
            "x".repeat(DIRECT_AGENT_MAX_PATH_BYTES)
        )])
        .is_err()
    );
    assert!(send(vec!["/a".into(); DIRECT_AGENT_MAX_ATTACHMENTS]).is_ok());
    assert!(send(vec!["/a".into(); DIRECT_AGENT_MAX_ATTACHMENTS + 1]).is_err());
}
