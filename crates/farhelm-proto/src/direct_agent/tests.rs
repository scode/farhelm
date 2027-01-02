//! Tests of the direct-agent stream format: the wire shape a viewer and the supervisor agree on, the decode hardening
//! R-29ZYE asks of every stream, and the size bounds R-4DZA6 sets for what a viewer may send.

use super::*;

// ---- Fixtures --------------------------------------------------------------------------------------------------------

/// A permission request with one option of each kind and an action with a location and a body, as the ask bar renders
/// it.
fn request() -> PermissionRequest {
    PermissionRequest {
        child: false,
        request_id: "perm-1".into(),
        requested_at_ms: Some(1_500),
        tool_call: Some("tool-1".into()),
        title: "cargo test -p farhelm-proto".into(),
        locations: vec![ToolLocation {
            path: "/work/Cargo.toml".into(),
            line: Some(3),
        }],
        body: vec![ToolBody::Text {
            text: "cargo test -p farhelm-proto".into(),
        }],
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

/// A form with one field of every kind, each with a default and every constraint its kind has, and one field with
/// none of them, so a round trip meets every optional part of a form both present and absent.
pub(super) fn question() -> QuestionRequest {
    let option = |id: &str, label: &str, description: Option<&str>| QuestionOption {
        id: id.into(),
        label: label.into(),
        description: description.map(Into::into),
    };
    let field = |id: &str, title: &str, required, kind| QuestionField {
        id: id.into(),
        title: title.into(),
        description: Some(format!("About {title}")),
        required,
        kind,
    };
    QuestionRequest {
        blocking: true,
        submit_only: false,
        consequential: false,
        request_id: "q1".into(),
        message: "How should the export work?".into(),
        title: Some("Export".into()),
        description: Some("Used for the reports page.".into()),
        fields: vec![
            field(
                "f1",
                "Format",
                true,
                QuestionFieldKind::Choice {
                    other: false,
                    options: vec![
                        option("o1", "CSV", Some("Opens in spreadsheets.")),
                        option("o2", "JSON", None),
                    ],
                    default: Some("o1".into()),
                },
            ),
            field(
                "f2",
                "Columns",
                false,
                QuestionFieldKind::MultiChoice {
                    options: vec![option("o1", "Date", None), option("o2", "Total", None)],
                    min_items: Some(1),
                    max_items: Some(2),
                    default: Some(vec!["o2".into()]),
                },
            ),
            field(
                "f3",
                "File name",
                false,
                QuestionFieldKind::Text {
                    min_length: Some(1),
                    max_length: Some(40),
                    format: Some(QuestionTextFormat::Uri),
                    default: Some("file:report".into()),
                },
            ),
            field(
                "f4",
                "Compress",
                false,
                QuestionFieldKind::Boolean {
                    default: Some(false),
                },
            ),
            field(
                "f5",
                "Rows",
                false,
                QuestionFieldKind::Integer {
                    minimum: Some(0),
                    maximum: Some(1_000),
                    default: Some(0),
                },
            ),
            field(
                "f6",
                "Scale",
                false,
                QuestionFieldKind::Number {
                    minimum: serde_json::Number::from_f64(0.5),
                    maximum: Some(10.into()),
                    default: serde_json::Number::from_f64(1.5),
                },
            ),
            QuestionField {
                id: "f7".into(),
                title: "Anything else".into(),
                description: None,
                required: false,
                kind: QuestionFieldKind::Text {
                    min_length: None,
                    max_length: None,
                    format: None,
                    default: None,
                },
            },
        ],
        tool_call: Some("tool-1".into()),
        requested_at_ms: Some(1_700),
    }
}

/// An answer to every field of [`question`] but the last, which stays skipped.
pub(super) fn answers() -> Vec<QuestionAnswer> {
    let answer = |field: &str, value| QuestionAnswer {
        field: field.into(),
        value,
    };
    vec![
        answer(
            "f1",
            QuestionValue::Choice {
                option: "o2".into(),
            },
        ),
        answer(
            "f2",
            QuestionValue::MultiChoice {
                options: vec!["o1".into(), "o2".into()],
            },
        ),
        answer(
            "f3",
            QuestionValue::Text {
                text: "file:orders".into(),
            },
        ),
        answer("f4", QuestionValue::Boolean { value: false }),
        answer("f5", QuestionValue::Integer { value: 0 }),
        answer(
            "f6",
            QuestionValue::Number {
                value: serde_json::Number::from_f64(2.25).unwrap(),
            },
        ),
    ]
}

/// The answered outcome the supervisor would record for `content` submitted to `request`.
pub(super) fn answered(request: &QuestionRequest, content: &[QuestionAnswer]) -> QuestionOutcome {
    QuestionOutcome::Answered {
        title: request.title.clone(),
        description: request.description.clone(),
        fields: request
            .fields
            .iter()
            .map(|field| AnsweredField {
                field: field.clone(),
                value: content
                    .iter()
                    .find(|answer| answer.field == field.id)
                    .map(|answer| answer.value.clone()),
            })
            .collect(),
    }
}

/// Session metadata with a context reading alongside the choices and command an older viewer still needs.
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
                pending: None,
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
                pending: None,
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
        mid_turn_behavior: MidTurnBehavior::Split,
        audio_supported: false,
        compact_supported: false,
        compact: None,
        context: ContextUsage::new(42, 100),
        selection_phase: None,
        unverified: None,
        permissions: None,
    }
}

/// One of every output event a snapshot's transcript may hold (all but the snapshot and the [`live_only_events`]), so
/// a test that walks them misses no variant. The match in [`every_output_variant_is_covered`] fails to compile when a
/// variant is added without a case, and the tag check fails until it has a fixture here or in [`live_only_events`].
fn every_event() -> Vec<DirectAgentOutput> {
    vec![
        DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "fix the build".into(),
            attachments: vec!["/tmp/upload/screen.png".into()],
            recordings: vec![],
            prompt_id: Some("prompt-1".into()),
        },
        DirectAgentOutput::AssistantTextDelta {
            item_id: "reply-1".into(),
            revision: 1,
            replace: false,
            text: "Looking.".into(),
            observed_at_ms: Some(1_100),
        },
        DirectAgentOutput::ThoughtDelta {
            item_id: "thought-1".into(),
            revision: 1,
            replace: false,
            text: "The error is in lib.rs".into(),
        },
        DirectAgentOutput::ToolCallStarted {
            started_at_ms: Some(1_200),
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
                truncated: false,
            }],
            diff_totals: None,
            omitted_parts: 0,
        },
        DirectAgentOutput::ToolCallUpdated {
            id: "tool-1".into(),
            title: None,
            locations: None,
            body: Some(vec![ToolBody::Text { text: "ok".into() }]),
            diff_totals: None,
            omitted_parts: 0,
        },
        DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            finished_at_ms: Some(1_300),
            id: "tool-1".into(),
            outcome: ToolOutcome::Completed,
            body: None,
            diff_totals: None,
            omitted_parts: 0,
        },
        DirectAgentOutput::PlanUpdated {
            entries: vec![PlanEntry {
                content: "Fix the build".into(),
                status: PlanStatus::InProgress,
            }],
        },
        DirectAgentOutput::PermissionRequested(request()),
        DirectAgentOutput::PermissionResolved {
            resolved_at_ms: Some(1_600),
            request_id: "perm-1".into(),
            outcome: PermissionOutcome::Selected {
                option_id: "allow".into(),
            },
        },
        DirectAgentOutput::QuestionResolved {
            request_id: "q1".into(),
            message: question().message,
            outcome: answered(&question(), &answers()),
            tool_call: Some("tool-1".into()),
            resolved_at_ms: Some(1_800),
        },
        DirectAgentOutput::TurnStarted {
            turn: 1,
            started_at_ms: 1_000,
        },
        DirectAgentOutput::TurnFinished {
            turn: 1,
            stop_reason: StopReason::EndTurn,
            finished_at_ms: Some(2_000),
        },
        DirectAgentOutput::SessionMetaUpdated(meta()),
        DirectAgentOutput::Notice {
            kind: NoticeKind::CheckoutPrep,
            text: "Cloning into 'repo'...".into(),
        },
        DirectAgentOutput::Notice {
            kind: NoticeKind::OutputLost,
            text: "Lost output".into(),
        },
        DirectAgentOutput::OutputGap { omitted: Some(3) },
        DirectAgentOutput::Exited {
            code: Some(0),
            signal: None,
        },
    ]
}

/// A waiting child can coexist with another worker even when only the waiting row fits.
fn subagents() -> Subagents {
    Subagents {
        rows: vec![Subagent {
            key: 1,
            label: "Reviewer".into(),
            assignment: Some("Check the examples".into()),
            state: SubagentState::Waiting,
            started_at_ms: Some(123),
        }],
        overflow: 1,
        background_count: 1,
        incomplete: false,
    }
}

/// One of every live-only output event: those that describe the session's state as it changes and never sit in a
/// snapshot's transcript, so [`snapshot`] cannot carry them the way it carries [`every_event`].
fn live_only_events() -> Vec<DirectAgentOutput> {
    vec![
        DirectAgentOutput::SubagentsUpdated(subagents()),
        DirectAgentOutput::Prompts {
            ledger: "session".into(),
            accepted: 2,
            record: vec![PromptEntry {
                prompt_id: "prompt-2".into(),
                state: PromptState::Waiting,
                turn: None,
                read: false,
                saved: false,
            }],
            undelivered: vec![],
            last: true,
        },
        DirectAgentOutput::PromptsSaved {
            prompt_ids: vec!["prompt-2".into()],
            accepted: 2,
        },
        DirectAgentOutput::TurnUncertain { turn: 1 },
        DirectAgentOutput::PhaseChanged {
            phase: DirectAgentPhase::SessionLost,
        },
        DirectAgentOutput::QueueUpdated {
            prompts: vec![QueuedPrompt {
                prompt_id: "prompt-2".into(),
                synthetic: false,
                text: "and then the tests".into(),
                attachments: vec!["/home/u/.farhelm/uploads/log.txt".into()],
                recordings: vec![],
                checkpoint_bytes: 103,
                wait: None,
            }],
            retracted: Some("prompt-4".into()),
        },
        DirectAgentOutput::UnreadUpdated {
            prompts: vec![UnreadPrompt {
                prompt_id: "prompt-1".into(),
                since_ms: Some(1_000),
                reports_reads: true,
            }],
        },
        DirectAgentOutput::PendingChanged {
            pending: Some(PendingChange {
                id: 12,
                kind: PendingKind::Clear {
                    can_give_up: true,
                    named: false,
                },
            }),
        },
        DirectAgentOutput::PromptRefused {
            prompt_id: "prompt-3".into(),
            text: "too many prompts are waiting for the agent".into(),
        },
        DirectAgentOutput::Notice {
            kind: NoticeKind::InputRefused,
            text: "this request is no longer waiting for an answer".into(),
        },
        DirectAgentOutput::QuestionRequested(question()),
        DirectAgentOutput::QuestionResponseRefused {
            request_id: "q1".into(),
            submission_id: "submission-1".into(),
            text: "this question was already answered".into(),
        },
        DirectAgentOutput::ClearRefused {
            text: clear_refused(ClearObstacle::Working.reason()),
        },
        DirectAgentOutput::CompactRefused {
            request_id: "compact-1".into(),
            text: "A prompt is waiting.".into(),
        },
    ]
}

/// A snapshot holding every transcript event in its transcript, a pending permission and a pending question.
pub(super) fn snapshot() -> DirectAgentOutput {
    DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
        conversation: 0,
        unexpected_reset: false,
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
            uncertain: true,
        }),
        pending_permissions: vec![request()],
        pending_questions: vec![question()],
        subagents: subagents(),
        unread_prompts: Vec::new(),
        queued_prompts: vec![QueuedPrompt {
            prompt_id: "prompt-2".into(),
            synthetic: false,
            text: "and then the tests".into(),
            attachments: vec!["/home/u/.farhelm/uploads/log.txt".into()],
            recordings: vec![],
            checkpoint_bytes: 103,
            wait: None,
        }],
        pending: None,
        transcript: every_event(),
        earlier_omitted: true,
    }))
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

/// Every stop reason has a fixed spelling. A viewer that doesn't know one loses the whole stream, even if
/// the turn only appears in a snapshot. Pin the omitted finish time too, since supersession dates no end.
#[test]
fn every_stop_reason_has_a_pinned_wire_tag() {
    use StopReason::*;
    // Add each new match arm's variant here too. Only the variants in this array get a round trip.
    for stop_reason in [
        EndTurn,
        Blocked,
        Superseded,
        MaxTokens,
        MaxTurnRequests,
        Refusal,
        Cancelled,
        Error,
    ] {
        let tag = match stop_reason {
            EndTurn => "end_turn",
            Blocked => "blocked",
            Superseded => "superseded",
            MaxTokens => "max_tokens",
            MaxTurnRequests => "max_turn_requests",
            Refusal => "refusal",
            Cancelled => "cancelled",
            Error => "error",
        };
        let event = DirectAgentOutput::TurnFinished {
            turn: 1,
            stop_reason,
            finished_at_ms: None,
        };
        let bytes = event.encode().expect("encode");
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
            serde_json::json!({"t":"turn_finished","turn":1,"stop_reason":tag})
        );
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
            intent: PromptIntent::Default,
            steer_turn: None,
            synthetic: false,
            text: "hello".into(),
            attachments: vec!["/tmp/upload/a.txt".into()],
            recordings: vec![],
            prompt_id: "prompt-1".to_string(),
        },
        DirectAgentInput::HoldPrompt {
            prompt: HeldPrompt {
                intent: PromptIntent::Queue,
                steer_turn: None,
                synthetic: true,
                text: "first".into(),
                attachments: vec!["/tmp/upload/b.txt".into()],
                recordings: vec![],
                prompt_id: "prompt-0".to_string(),
            },
        },
        DirectAgentInput::Stop {
            target: StopTarget::Prompt {
                prompt_id: "prompt-1".into(),
                if_waiting: Some(IfWaiting::Turn(3)),
            },
        },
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
        DirectAgentInput::Compact {
            request_id: "compact-1".into(),
            run: FailedRun::Id([0x5a; 16]),
            conversation: 0,
        },
        DirectAgentInput::RespondQuestion {
            request_id: "q1".into(),
            submission_id: "submission-1".into(),
            action: QuestionAction::Submit,
            content: answers(),
        },
    ];
    for input in &all {
        match input {
            DirectAgentInput::SendPrompt { .. }
            | DirectAgentInput::HoldPrompt { .. }
            | DirectAgentInput::Stop { .. }
            | DirectAgentInput::RespondPermission { .. }
            | DirectAgentInput::SetConfigOption { .. }
            | DirectAgentInput::SetMode { .. }
            | DirectAgentInput::NewConversation
            | DirectAgentInput::Compact { .. }
            | DirectAgentInput::RespondQuestion { .. } => {}
        }
    }
    all
}

/// Every output variant's wire tag, one per variant. The exhaustive match in [`every_output_variant_is_covered`] maps
/// each variant to its tag, so a new variant fails to compile there until it has one, and its tag must then be listed
/// here for the fixture check to pass.
const OUTPUT_TAGS: [&str; 30] = [
    "subagents_updated",
    "snapshot",
    "prompts",
    "prompts_saved",
    "user_prompt",
    "assistant_text_delta",
    "thought_delta",
    "tool_call_started",
    "tool_call_updated",
    "tool_call_finished",
    "plan_updated",
    "permission_requested",
    "permission_resolved",
    "question_requested",
    "question_resolved",
    "question_response_refused",
    "turn_started",
    "turn_uncertain",
    "turn_finished",
    "session_meta_updated",
    "notice",
    "output_gap",
    "exited",
    "phase_changed",
    "queue_updated",
    "unread_updated",
    "pending_changed",
    "prompt_refused",
    "clear_refused",
    "compact_refused",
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
            DirectAgentOutput::SubagentsUpdated(_) => "subagents_updated",
            DirectAgentOutput::Prompts { .. } => "prompts",
            DirectAgentOutput::PromptsSaved { .. } => "prompts_saved",
            DirectAgentOutput::UserPrompt { .. } => "user_prompt",
            DirectAgentOutput::AssistantTextDelta { .. } => "assistant_text_delta",
            DirectAgentOutput::ThoughtDelta { .. } => "thought_delta",
            DirectAgentOutput::ToolCallStarted { .. } => "tool_call_started",
            DirectAgentOutput::ToolCallUpdated { .. } => "tool_call_updated",
            DirectAgentOutput::ToolCallFinished { .. } => "tool_call_finished",
            DirectAgentOutput::PlanUpdated { .. } => "plan_updated",
            DirectAgentOutput::PermissionRequested(_) => "permission_requested",
            DirectAgentOutput::PermissionResolved { .. } => "permission_resolved",
            DirectAgentOutput::QuestionRequested(_) => "question_requested",
            DirectAgentOutput::QuestionResolved { .. } => "question_resolved",
            DirectAgentOutput::QuestionResponseRefused { .. } => "question_response_refused",
            DirectAgentOutput::TurnStarted { .. } => "turn_started",
            DirectAgentOutput::TurnUncertain { .. } => "turn_uncertain",
            DirectAgentOutput::TurnFinished { .. } => "turn_finished",
            DirectAgentOutput::SessionMetaUpdated(_) => "session_meta_updated",
            DirectAgentOutput::Notice { .. } => "notice",
            DirectAgentOutput::OutputGap { .. } => "output_gap",
            DirectAgentOutput::Exited { .. } => "exited",
            DirectAgentOutput::PhaseChanged { .. } => "phase_changed",
            DirectAgentOutput::QueueUpdated { .. } => "queue_updated",
            DirectAgentOutput::UnreadUpdated { .. } => "unread_updated",
            DirectAgentOutput::PendingChanged { .. } => "pending_changed",
            DirectAgentOutput::PromptRefused { .. } => "prompt_refused",
            DirectAgentOutput::ClearRefused { .. } => "clear_refused",
            DirectAgentOutput::CompactRefused { .. } => "compact_refused",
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
        intent: PromptIntent::Default,
        steer_turn: None,
        synthetic: false,
        text: "hi".into(),
        attachments: vec![],
        recordings: vec![],
        prompt_id: "prompt-1".to_string(),
    };
    assert_eq!(
        String::from_utf8(prompt.encode().unwrap()).unwrap(),
        r#"{"t":"send_prompt","text":"hi","prompt_id":"prompt-1"}"#
    );
    for (target, wire) in [
        (
            StopTarget::Compact {
                request_id: "c".into(),
            },
            r#"{"t":"stop","target":{"t":"compact","request_id":"c"}}"#,
        ),
        (
            StopTarget::Turn { turn: 3 },
            r#"{"t":"stop","target":{"t":"turn","turn":3}}"#,
        ),
        (
            StopTarget::Prompt {
                prompt_id: "p".into(),
                if_waiting: None,
            },
            r#"{"t":"stop","target":{"t":"prompt","prompt_id":"p"}}"#,
        ),
        (
            StopTarget::Prompt {
                prompt_id: "p".into(),
                if_waiting: Some(IfWaiting::Turn(2)),
            },
            r#"{"t":"stop","target":{"t":"prompt","prompt_id":"p","if_waiting":{"turn":2}}}"#,
        ),
        (
            StopTarget::Prompt {
                prompt_id: "p".into(),
                if_waiting: Some(IfWaiting::TakeBack),
            },
            r#"{"t":"stop","target":{"t":"prompt","prompt_id":"p","if_waiting":"take_back"}}"#,
        ),
        (
            StopTarget::Queued {
                prompt_id: "p".into(),
            },
            r#"{"t":"stop","target":{"t":"queued","prompt_id":"p"}}"#,
        ),
        (
            StopTarget::Request {
                request_id: "r".into(),
            },
            r#"{"t":"stop","target":{"t":"request","request_id":"r"}}"#,
        ),
        (
            StopTarget::Pending { id: 9 },
            r#"{"t":"stop","target":{"t":"pending","id":9}}"#,
        ),
    ] {
        let stop = DirectAgentInput::Stop { target };
        let bytes = stop.encode().unwrap();
        assert_eq!(String::from_utf8(bytes.clone()).unwrap(), wire);
        assert_eq!(DirectAgentInput::decode(&bytes).unwrap(), stop);
    }
    for (pending, wire) in [
        (None, r#"{"t":"pending_changed"}"#),
        (
            Some(PendingChange {
                id: 9,
                kind: PendingKind::Settings,
            }),
            r#"{"t":"pending_changed","pending":{"id":9,"kind":{"t":"settings"}}}"#,
        ),
        (
            Some(PendingChange {
                id: 9,
                kind: PendingKind::Clear {
                    can_give_up: false,
                    named: false,
                },
            }),
            r#"{"t":"pending_changed","pending":{"id":9,"kind":{"t":"clear","can_give_up":false,"named":false}}}"#,
        ),
    ] {
        let event = DirectAgentOutput::PendingChanged { pending };
        assert_eq!(String::from_utf8(event.encode().unwrap()).unwrap(), wire);
    }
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
    let queued = QueuedPrompt {
        prompt_id: "prompt-1".into(),
        synthetic: false,
        text: "next".into(),
        attachments: vec![],
        recordings: vec![],
        checkpoint_bytes: 55,
        wait: None,
    };
    let update = DirectAgentOutput::QueueUpdated {
        prompts: vec![queued.clone()],
        retracted: None,
    };
    assert_eq!(
        String::from_utf8(update.encode().unwrap()).unwrap(),
        r#"{"t":"queue_updated","prompts":[{"prompt_id":"prompt-1","text":"next","checkpoint_bytes":55}]}"#
    );
    // Even a slot saved before IDs has a name on the wire.
    let restored = DirectAgentOutput::QueueUpdated {
        prompts: vec![QueuedPrompt {
            checkpoint_bytes: 32,
            ..queued
        }],
        retracted: None,
    };
    assert_eq!(
        String::from_utf8(restored.encode().unwrap()).unwrap(),
        r#"{"t":"queue_updated","prompts":[{"prompt_id":"prompt-1","text":"next","checkpoint_bytes":32}]}"#
    );
    let echo = |prompt_id| DirectAgentOutput::UserPrompt {
        synthetic: false,
        text: "hi".into(),
        attachments: vec![],
        recordings: vec![],
        prompt_id,
    };
    assert_eq!(
        String::from_utf8(echo(Some("prompt-1".into())).encode().unwrap()).unwrap(),
        r#"{"t":"user_prompt","text":"hi","prompt_id":"prompt-1"}"#
    );
    assert_eq!(
        String::from_utf8(echo(None).encode().unwrap()).unwrap(),
        r#"{"t":"user_prompt","text":"hi"}"#
    );
    let refused = DirectAgentOutput::PromptRefused {
        prompt_id: "prompt-1".into(),
        text: "no".into(),
    };
    assert_eq!(
        String::from_utf8(refused.encode().unwrap()).unwrap(),
        r#"{"t":"prompt_refused","prompt_id":"prompt-1","text":"no"}"#
    );
    let retraction = DirectAgentOutput::QueueUpdated {
        prompts: vec![],
        retracted: Some("prompt-1".into()),
    };
    assert_eq!(
        String::from_utf8(retraction.encode().unwrap()).unwrap(),
        r#"{"t":"queue_updated","prompts":[],"retracted":"prompt-1"}"#
    );
    let finished = DirectAgentOutput::TurnFinished {
        turn: 2,
        stop_reason: StopReason::MaxTokens,
        finished_at_ms: Some(5),
    };
    assert_eq!(
        String::from_utf8(finished.encode().unwrap()).unwrap(),
        r#"{"t":"turn_finished","turn":2,"stop_reason":"max_tokens","finished_at_ms":5}"#
    );
    let body = ToolBody::Diff {
        path: "/a".into(),
        old_text: None,
        new_text: "x".into(),
        truncated: false,
    };
    assert_eq!(
        serde_json::to_string(&body).unwrap(),
        r#"{"t":"diff","path":"/a","new_text":"x"}"#
    );
}

/// A rewrite may arrive after unrelated output. Both kinds of text need the same unambiguous
/// target and revision, including when the rewrite removes all the text.
#[test]
fn text_changes_require_a_key_revision_and_operation() {
    for tag in ["assistant_text_delta", "thought_delta"] {
        let wire = serde_json::json!({
            "t":tag, "item_id":"item-1", "revision":2, "replace":true, "text":""
        });
        let event = DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()).unwrap();
        assert_eq!(serde_json::to_value(event).unwrap(), wire);
        for field in ["item_id", "revision", "replace"] {
            let mut missing = wire.clone();
            missing.as_object_mut().unwrap().remove(field);
            assert!(DirectAgentOutput::decode(&serde_json::to_vec(&missing).unwrap()).is_err());
        }
        for (field, value) in [
            ("item_id", serde_json::json!("")),
            ("item_id", serde_json::json!("bad\nid")),
            (
                "item_id",
                serde_json::json!("x".repeat(DIRECT_AGENT_MAX_ID_BYTES + 1)),
            ),
            ("revision", serde_json::json!(0)),
        ] {
            let mut invalid = wire.clone();
            invalid[field] = value;
            assert!(matches!(
                DirectAgentOutput::decode(&serde_json::to_vec(&invalid).unwrap()),
                Err(DirectAgentError::Bound(_))
            ));
        }
    }
}

/// The viewer uses a documented nonzero exit to open a command drawer. Completion alone
/// must not imply a zero, and both zero and a failure code must survive when reported.
#[test]
fn command_completion_preserves_unknown_exit() {
    for code in [None, Some(0), Some(2)] {
        let event = DirectAgentOutput::ToolCallFinished {
            id: "command".into(),
            finished_at_ms: None,
            outcome: ToolOutcome::Completed,
            exit_code: code,
            body: None,
            diff_totals: None,
            omitted_parts: 0,
        };
        let encoded = event.encode().unwrap();
        let wire: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(
            wire.get("exit_code").cloned(),
            code.map(serde_json::Value::from)
        );
        assert_eq!(DirectAgentOutput::decode(&encoded).unwrap(), event);
    }
}

/// A tool reports one patch per file. Keep the operation and its result even for a failed
/// move, and never count the unified diff's file headers as added and removed lines.
#[test]
fn file_changes_keep_the_patch_and_its_status() {
    for (kind, status, patch, added, removed) in [
        (PatchKind::Add, PatchStatus::Proposed, "a\nb\n", 2, 0),
        (PatchKind::Delete, PatchStatus::Applied, "a", 0, 1),
        (
            PatchKind::Update {
                move_path: Some("/b".into()),
            },
            PatchStatus::Failed,
            "--- a\n+++ b\n@@ -1 +1 @@\n---gone\n+++here\n@@ -9 +9,2 @@\n context\n+new\n",
            2,
            1,
        ),
    ] {
        assert_eq!(
            patch_line_counts(&kind, patch),
            ToolDiffTotals { added, removed }
        );
        let event = DirectAgentOutput::ToolCallUpdated {
            id: "edit".into(),
            title: None,
            locations: None,
            body: Some(vec![ToolBody::Patch {
                path: "/a".into(),
                kind,
                status,
                patch: patch.into(),
                truncated: false,
            }]),
            diff_totals: None,
            omitted_parts: 0,
        };
        let encoded = event.encode().unwrap();
        assert_eq!(DirectAgentOutput::decode(&encoded).unwrap(), event);
        let wire: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
        let body = &wire["body"][0];
        assert_eq!(body["t"], "patch");
        assert_eq!(body["patch"], patch);
        assert!(body.get("old_text").is_none() && body.get("new_text").is_none());
    }
}

/// A move is an action on two paths. Check both, and never let a pending approval
/// ask about a shortened patch or one already reported as applied or failed.
#[test]
fn approval_requires_a_complete_proposed_patch() {
    let mut wire = serde_json::to_value(DirectAgentOutput::PermissionRequested(request())).unwrap();
    wire["body"] = serde_json::json!([{
        "t":"patch", "path":"/a", "kind":{"t":"update","move_path":"/b"},
        "patch":"@@ -1 +1 @@\n-before\n+after", "status":"proposed"
    }]);
    DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()).unwrap();
    for (pointer, value) in [
        ("/body/0/path", serde_json::json!("")),
        ("/body/0/kind/move_path", serde_json::json!("/a\0b")),
        ("/body/0/status", serde_json::json!("applied")),
        ("/body/0/status", serde_json::json!("failed")),
    ] {
        let mut invalid = wire.clone();
        *invalid.pointer_mut(pointer).unwrap() = value;
        assert!(matches!(
            DirectAgentOutput::decode(&serde_json::to_vec(&invalid).unwrap()),
            Err(DirectAgentError::Bound(_))
        ));
    }
    wire["body"][0]["truncated"] = true.into();
    assert!(matches!(
        DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()),
        Err(DirectAgentError::Bound(_))
    ));
}

/// Every event that supplies a body can replace the previous edit. Losing even one field on any of the
/// three paths could make a viewer present a shortened edit as complete or give the wrong counts.
#[test]
fn shortened_edits_round_trip() {
    for mut wire in [
        serde_json::json!({"t":"tool_call_started","id":"a","kind":"edit","title":"edit"}),
        serde_json::json!({"t":"tool_call_updated","id":"a"}),
        serde_json::json!({"t":"tool_call_finished","id":"a","outcome":"completed"}),
    ] {
        wire["body"] =
            serde_json::json!([{"t":"diff","path":"/a","new_text":"x","truncated":true}]);
        wire["diff_totals"] = serde_json::json!({"added":u64::MAX,"removed":2});
        wire["omitted_parts"] = serde_json::json!(u32::MAX);
        let event = DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()).unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&event.encode().unwrap()).unwrap(),
            wire
        );
    }
}

/// Whole edits keep their old checkpoint representation. Even zero counts would take room from the transcript.
#[test]
fn whole_edits_omit_default_fields() {
    let wire = serde_json::to_value(snapshot()).unwrap();
    let events = wire["transcript"].as_array().unwrap();
    for tag in [
        "tool_call_started",
        "tool_call_updated",
        "tool_call_finished",
    ] {
        let event = events.iter().find(|event| event["t"] == tag).unwrap();
        assert!(event.get("diff_totals").is_none());
        assert!(event.get("omitted_parts").is_none());
        if tag == "tool_call_started" {
            assert_eq!(event["body"][0]["t"], "diff");
            assert!(event["body"][0].get("truncated").is_none());
        }
    }
}

/// An update or finish without a body must leave the previous counts alone. A supplied empty body
/// can carry counts because all the parts could have been left out.
#[test]
fn bodyless_events_reject_diff_totals_and_omitted_parts() {
    for event in [
        serde_json::json!({"t":"tool_call_updated","id":"a"}),
        serde_json::json!({"t":"tool_call_finished","id":"a","outcome":"completed"}),
    ] {
        for (key, value) in [
            ("diff_totals", serde_json::json!({"added":1,"removed":0})),
            ("omitted_parts", serde_json::json!(1)),
        ] {
            let mut wire = event.clone();
            wire[key] = value;
            assert!(matches!(
                DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()),
                Err(DirectAgentError::Bound(_))
            ));
            wire["body"] = serde_json::json!([]);
            DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()).unwrap();
        }
    }
}

/// Both live and pending requests must show every change before the user can approve. The transcript
/// separately keeps a record without the action, which must still decode beside the pending request.
#[test]
fn permission_requests_reject_shortened_diffs() {
    let mut live = serde_json::to_value(DirectAgentOutput::PermissionRequested(request())).unwrap();
    let mut replay = serde_json::to_value(snapshot()).unwrap();
    let record = replay["transcript"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|event| event["t"] == "permission_requested")
        .unwrap();
    record.as_object_mut().unwrap().remove("body");
    record.as_object_mut().unwrap().remove("locations");
    for truncated in [false, true] {
        let diff =
            serde_json::json!([{"t":"diff","path":"/a","new_text":"x","truncated":truncated}]);
        live["body"] = diff.clone();
        replay["pending_permissions"][0]["body"] = diff;
        for wire in [&live, &replay] {
            let result = DirectAgentOutput::decode(&serde_json::to_vec(wire).unwrap());
            if truncated {
                assert!(matches!(result, Err(DirectAgentError::Bound(_))));
            } else {
                result.unwrap();
            }
        }
    }
}

/// A replay can lack any observation. Each timestamp travels as a number when known and disappears entirely
/// when unknown, including on requests carried separately from the bounded transcript.
#[test]
fn observation_times_are_optional_on_the_wire() {
    let mut wire = serde_json::to_value(snapshot()).unwrap();
    let events = wire["transcript"].as_array_mut().unwrap();
    for (tag, field, time) in [
        ("assistant_text_delta", "observed_at_ms", 1_100),
        ("tool_call_started", "started_at_ms", 1_200),
        ("tool_call_finished", "finished_at_ms", 1_300),
        ("permission_requested", "requested_at_ms", 1_500),
        ("permission_resolved", "resolved_at_ms", 1_600),
        ("turn_finished", "finished_at_ms", 2_000),
    ] {
        let event = events.iter_mut().find(|event| event["t"] == tag).unwrap();
        assert_eq!(
            event.as_object_mut().unwrap().remove(field),
            Some(serde_json::json!(time)),
            "{tag}"
        );
    }
    let pending = wire["pending_permissions"][0].as_object_mut().unwrap();
    assert_eq!(
        pending.remove("requested_at_ms"),
        Some(serde_json::json!(1_500))
    );
    let decoded = DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()).unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&decoded.encode().unwrap()).unwrap(),
        wire
    );
}

/// A snapshot must say whether the active turn lost output, since even a gap can fall out of its transcript.
/// Replaying a live update could apply a previous run's loss to the same turn number in the new run.
#[test]
fn turn_uncertainty_is_live_only_and_required_on_the_active_turn() {
    let mut wire = serde_json::to_value(snapshot()).unwrap();
    assert_eq!(
        wire["turn"],
        serde_json::json!({"turn":1, "started_at_ms":1000, "uncertain":true})
    );
    wire["turn"].as_object_mut().unwrap().remove("uncertain");
    assert!(DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()).is_err());

    let update = DirectAgentOutput::TurnUncertain { turn: 1 };
    assert_eq!(
        serde_json::to_value(&update).unwrap(),
        serde_json::json!({"t":"turn_uncertain","turn":1})
    );
    let DirectAgentOutput::Snapshot(mut inner) = snapshot() else {
        unreachable!()
    };
    inner.transcript.push(update);
    let nested = DirectAgentOutput::Snapshot(inner);
    assert!(nested.validate().is_err());
    assert!(nested.encode().is_err());
    assert!(DirectAgentOutput::decode(&serde_json::to_vec(&nested).unwrap()).is_err());
}

/// A highlight can survive a missing wait time, but carrying it over a different requester, action or option order
/// could approve something the user never chose.
#[test]
fn ask_content_excludes_only_the_observation() {
    let original = request();
    let mut undated = original.clone();
    undated.requested_at_ms = None;
    assert_ne!(original, undated);
    assert!(original.same_ask_content(&undated));
    undated.options.swap(0, 2);
    assert!(!original.same_ask_content(&undated));
    let mut changed = original.clone();
    changed.body.clear();
    assert!(!original.same_ask_content(&changed));
    let mut child = original.clone();
    child.child = true;
    assert!(!original.same_ask_content(&child));
    let event = DirectAgentOutput::PermissionRequested(child);
    assert_eq!(
        DirectAgentOutput::decode(&event.encode().unwrap()).unwrap(),
        event
    );
}

/// A split ends a turn and a steer keeps it open. The viewer must be able to tell
/// them apart before sending, and assume neither with no policy or audio evidence.
#[test]
fn mid_turn_policy_and_audio_are_explicit() {
    for (mid_turn_behavior, audio_supported, wire) in [
        (
            MidTurnBehavior::Wait,
            false,
            r#"{"t":"session_meta_updated"}"#,
        ),
        (
            MidTurnBehavior::Split,
            false,
            r#"{"t":"session_meta_updated","mid_turn_behavior":"split"}"#,
        ),
        (
            MidTurnBehavior::Steer,
            true,
            r#"{"t":"session_meta_updated","mid_turn_behavior":"steer","audio_supported":true}"#,
        ),
    ] {
        let message = DirectAgentOutput::SessionMetaUpdated(SessionMeta {
            mid_turn_behavior,
            audio_supported,
            ..SessionMeta::default()
        });
        assert_eq!(message.encode().unwrap(), wire.as_bytes());
        assert_eq!(DirectAgentOutput::decode(wire.as_bytes()).unwrap(), message);
    }
}

/// A next-turn choice must survive reattachment independently of the active choice.
/// Either metadata path could otherwise hand the viewer an invalid ID.
#[test]
fn pending_choices_have_the_same_bounds_as_current_choices() {
    for (message, path) in [
        (snapshot(), "/meta/config_options/0"),
        (
            DirectAgentOutput::SessionMetaUpdated(meta()),
            "/config_options/0",
        ),
    ] {
        let mut wire = serde_json::to_value(message).unwrap();
        let too_long = "m".repeat(DIRECT_AGENT_MAX_ID_BYTES + 1);
        for pending in ["next", "", "line\nbreak", &too_long] {
            wire.pointer_mut(path).unwrap()["pending"] = pending.into();
            let decoded = DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap());
            if pending == "next" {
                assert_eq!(serde_json::to_value(decoded.unwrap()).unwrap(), wire);
            } else {
                assert!(decoded.is_err(), "{path} accepted {pending:?}");
            }
        }
    }
}

/// A queued message can outlive a turn. A steer is valid only for the named turn,
/// so accepting both instructions would force the receiver to guess which to honor.
#[test]
fn queue_and_steer_are_mutually_exclusive() {
    for (intent, steer_turn, wire) in [
        (
            PromptIntent::Default,
            Some(7),
            r#"{"t":"send_prompt","text":"hi","prompt_id":"p","steer_turn":7}"#,
        ),
        (
            PromptIntent::Queue,
            None,
            r#"{"t":"send_prompt","text":"hi","prompt_id":"p","intent":"queue"}"#,
        ),
    ] {
        let input = DirectAgentInput::SendPrompt {
            synthetic: false,
            text: "hi".into(),
            prompt_id: "p".into(),
            recordings: vec![],
            attachments: vec![],
            intent,
            steer_turn,
        };
        assert_eq!(input.encode().unwrap(), wire.as_bytes());
        assert_eq!(DirectAgentInput::decode(wire.as_bytes()).unwrap(), input);
    }
    let both =
        br#"{"t":"send_prompt","text":"hi","prompt_id":"p","intent":"queue","steer_turn":7}"#;
    assert!(DirectAgentInput::decode(both).is_err());
}

/// A reconnect may have missed the refusal or lost a steer's row to trimming. The
/// prompt record still distinguishes a steer to return from one in the running turn.
#[test]
fn the_record_names_an_accepted_steers_turn_and_keeps_refusals() {
    let wire = br#"{"t":"prompts","ledger":"run","accepted":2,"record":[
        {"prompt_id":"p","state":"sent","turn":4,"read":true,"saved":true},
        {"prompt_id":"q","state":"refused","read":false,"saved":true}
    ],"undelivered":[],"last":true}"#;
    let event = DirectAgentOutput::decode(wire).unwrap();
    let DirectAgentOutput::Prompts { record, .. } = &event else {
        unreachable!()
    };
    assert_eq!(record[0].turn, Some(4));
    assert_eq!(record[1].state, PromptState::Refused);
    assert_eq!(record[1].turn, None);
    assert_eq!(
        DirectAgentOutput::decode(&event.encode().unwrap()).unwrap(),
        event
    );
}

/// A retained snapshot can predate either peer. New viewers must still read pending IDs without a phase, and
/// viewers that only know the options must never see an unverified attempt as a pending or current value.
#[test]
fn selection_labels_are_optional_on_snapshots_and_live_updates() {
    #[derive(Deserialize)]
    struct EarlierMeta {
        config_options: Vec<ConfigOption>,
    }
    for (mut message, path) in [
        (snapshot(), "/meta"),
        (DirectAgentOutput::SessionMetaUpdated(meta()), ""),
    ] {
        let metadata = match &mut message {
            DirectAgentOutput::Snapshot(snapshot) => &mut snapshot.meta,
            DirectAgentOutput::SessionMetaUpdated(meta) => meta,
            _ => unreachable!(),
        };
        metadata.config_options[0].pending = Some("next".into());
        let old = message.encode().unwrap();
        let retained: serde_json::Value = serde_json::from_slice(&old).unwrap();
        let earlier = retained.pointer(path).unwrap();
        assert!(earlier.get("selection_phase").is_none() && earlier.get("unverified").is_none());
        assert_eq!(DirectAgentOutput::decode(&old).unwrap(), message);

        for phase in ["next_start", "checking"] {
            let mut wire = retained.clone();
            let fields = wire.pointer_mut(path).unwrap();
            fields["selection_phase"] = phase.into();
            fields["unverified"] = serde_json::json!({"model":"attempt","effort":"low"});
            let old_view: EarlierMeta = serde_json::from_value(fields.clone()).unwrap();
            assert_eq!(
                serde_json::to_value(old_view.config_options).unwrap(),
                earlier["config_options"]
            );
            let decoded = DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()).unwrap();
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&decoded.encode().unwrap()).unwrap(),
                wire
            );
        }
    }
}

/// Both metadata paths feed host text into the same controls. A missing model, empty ID, control character or
/// oversized ID is invalid even though the attempted pair is only a display hint.
#[test]
fn unverified_ids_have_the_same_bounds_as_choices() {
    for (message, path) in [
        (snapshot(), "/meta"),
        (DirectAgentOutput::SessionMetaUpdated(meta()), ""),
    ] {
        let mut wire = serde_json::to_value(message).unwrap();
        for attempt in [
            serde_json::json!({}),
            serde_json::json!({"model":""}),
            serde_json::json!({"model":"m","effort":""}),
            serde_json::json!({"model":"m","effort":"a\nb"}),
            serde_json::json!({"model":"x".repeat(DIRECT_AGENT_MAX_ID_BYTES+1)}),
            serde_json::json!({"model":"m","effort":"x".repeat(DIRECT_AGENT_MAX_ID_BYTES+1)}),
        ] {
            wire.pointer_mut(path).unwrap()["unverified"] = attempt;
            assert!(DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()).is_err());
        }
        wire.pointer_mut(path).unwrap()["unverified"] = serde_json::json!({"model":"m"});
        DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()).unwrap();
    }
}

/// Compact is deliberate input even when refused. Pin its attention tag and both parts of the target.
/// Conversation zero names the initial conversation, but an unknown run can never name a target.
#[test]
fn compact_requires_a_known_target() {
    let request = DirectAgentInput::Compact {
        request_id: "c".into(),
        run: FailedRun::Id([0xab; 16]),
        conversation: 0,
    };
    let wire = serde_json::json!({
        "t":"compact", "request_id":"c", "run":"abababababababababababababababab", "conversation":0
    });
    assert_eq!(serde_json::to_value(&request).unwrap(), wire);
    assert_eq!(
        DirectAgentInput::decode(&request.encode().unwrap()).unwrap(),
        request
    );
    for key in ["request_id", "run", "conversation"] {
        let mut missing = wire.clone();
        missing.as_object_mut().unwrap().remove(key);
        assert!(DirectAgentInput::decode(&serde_json::to_vec(&missing).unwrap()).is_err());
    }
    let mut unknown = wire;
    unknown["run"] = "unknown".into();
    assert!(DirectAgentInput::decode(&serde_json::to_vec(&unknown).unwrap()).is_err());
}

/// A valid request ID must fit in every reply. Check the same byte boundary on the request, Stop,
/// the viewer's refusal, the live result and the snapshot a reconnect would use in its place.
#[test]
fn compact_id_is_bounded_everywhere() {
    for (id, valid) in [
        ("é".repeat(32), true),
        (format!("{}x", "é".repeat(32)), false),
        (String::new(), false),
        ("c\n".into(), false),
    ] {
        for input in [
            DirectAgentInput::Compact {
                request_id: id.clone(),
                run: FailedRun::Id([1; 16]),
                conversation: 9,
            },
            DirectAgentInput::Stop {
                target: StopTarget::Compact {
                    request_id: id.clone(),
                },
            },
        ] {
            assert_eq!(input.encode().is_ok(), valid);
            assert_eq!(
                DirectAgentInput::decode(&serde_json::to_vec(&input).unwrap()).is_ok(),
                valid
            );
        }
        let meta = SessionMeta {
            compact: Some(CompactOperation {
                request_id: id.clone(),
                status: CompactStatus::Succeeded,
            }),
            ..Default::default()
        };
        let DirectAgentOutput::Snapshot(mut state) = snapshot() else {
            unreachable!()
        };
        state.meta = meta.clone();
        for output in [
            DirectAgentOutput::CompactRefused {
                request_id: id,
                text: "Busy".into(),
            },
            DirectAgentOutput::SessionMetaUpdated(meta),
            DirectAgentOutput::Snapshot(state),
        ] {
            assert_eq!(output.encode().is_ok(), valid);
            assert_eq!(
                DirectAgentOutput::decode(&serde_json::to_vec(&output).unwrap()).is_ok(),
                valid
            );
        }
    }
}

/// A reconnect may have missed every update since submission. Give it the same operation and reading
/// as an attached viewer, including a success with no reading. Neither may see stale usage while busy.
#[test]
fn compact_state_and_context_travel_together() {
    for (status, name) in [
        (CompactStatus::Running, "running"),
        (CompactStatus::Succeeded, "succeeded"),
        (CompactStatus::Failed, "failed"),
        (CompactStatus::Uncertain, "uncertain"),
        (CompactStatus::Stopped, "stopped"),
    ] {
        for (mut message, path) in [
            (snapshot(), "/meta"),
            (DirectAgentOutput::SessionMetaUpdated(meta()), ""),
        ] {
            let current = match &mut message {
                DirectAgentOutput::Snapshot(state) => &mut state.meta,
                DirectAgentOutput::SessionMetaUpdated(meta) => meta,
                _ => unreachable!(),
            };
            current.compact_supported = true;
            current.compact = Some(CompactOperation {
                request_id: "c".into(),
                status,
            });
            current.context = None;
            assert_eq!(current.compacting(), status == CompactStatus::Running);
            let bytes = message.encode().unwrap();
            assert_eq!(DirectAgentOutput::decode(&bytes).unwrap(), message);
            let mut wire: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            let metadata = wire.pointer(path).unwrap();
            assert_eq!(metadata["compact_supported"], true);
            assert_eq!(
                metadata["compact"],
                serde_json::json!({"request_id":"c","status":name})
            );
            assert!(metadata.get("context").is_none());
            if !matches!(status, CompactStatus::Running | CompactStatus::Succeeded) {
                continue;
            }
            let mut unknown = wire.clone();
            unknown.pointer_mut(path).unwrap()["compact"]["status"] = "unknown".into();
            assert!(DirectAgentOutput::decode(&serde_json::to_vec(&unknown).unwrap()).is_err());
            for (source, tag) in [
                (ContextSource::CodexEstimate, "codex_estimate"),
                (ContextSource::ClaudeEstimate, "claude_estimate"),
            ] {
                wire.pointer_mut(path).unwrap()["context"] =
                    serde_json::json!({"used":u64::MAX,"size":u64::MAX,"source":tag});
                let decoded = DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap());
                if status == CompactStatus::Running {
                    assert!(decoded.is_err());
                    continue;
                }
                let decoded = decoded.unwrap();
                let current = match &decoded {
                    DirectAgentOutput::Snapshot(state) => &state.meta,
                    DirectAgentOutput::SessionMetaUpdated(meta) => meta,
                    _ => unreachable!(),
                };
                assert_eq!(current.context.unwrap().source, source);
                assert_eq!(serde_json::to_value(decoded).unwrap(), wire);
            }
            wire.pointer_mut(path).unwrap()["context"]["source"] = "unknown".into();
            assert!(DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()).is_err());
        }
    }
}

/// A reading that fits at this size must still fit after either count grows or the source changes.
#[test]
fn largest_context_includes_the_longest_source() {
    let largest = ContextUsage::largest();
    let bound = serde_json::to_vec(&largest).unwrap().len();
    for source in [
        ContextSource::Reported,
        ContextSource::CodexEstimate,
        ContextSource::ClaudeEstimate,
    ] {
        let reading = ContextUsage {
            used: u64::MAX,
            size: u64::MAX,
            source,
        };
        assert!(serde_json::to_vec(&reading).unwrap().len() <= bound);
    }
}

/// A replayed result or refusal could settle the wrong draft. Both must encode and decode live,
/// and fail both checks as transcript events.
#[test]
fn compact_operations_and_refusals_stay_out_of_history() {
    for event in [
        DirectAgentOutput::CompactRefused {
            request_id: "c".into(),
            text: "Busy".into(),
        },
        DirectAgentOutput::SessionMetaUpdated(SessionMeta {
            compact: Some(CompactOperation {
                request_id: "c".into(),
                status: CompactStatus::Succeeded,
            }),
            ..Default::default()
        }),
    ] {
        assert_eq!(
            DirectAgentOutput::decode(&event.encode().unwrap()).unwrap(),
            event
        );
        let DirectAgentOutput::Snapshot(mut state) = snapshot() else {
            unreachable!()
        };
        state.transcript.push(event);
        let nested = DirectAgentOutput::Snapshot(state);
        assert!(nested.encode().is_err());
        assert!(DirectAgentOutput::decode(&serde_json::to_vec(&nested).unwrap()).is_err());
    }
}

/// A command with the same name as Compact carries no adapter capability. An ordinary usage report
/// keeps the original wire shape and its omission clears the reading without losing any commands.
#[test]
fn context_is_additive_in_snapshots_and_live_metadata() {
    // The part of a same-version viewer's metadata decoder that reads the command menu.
    #[derive(Deserialize)]
    struct EarlierMeta {
        commands: Vec<CommandInfo>,
    }

    for (message, path) in [
        (snapshot(), "/meta"),
        (DirectAgentOutput::SessionMetaUpdated(meta()), ""),
    ] {
        let mut wire: serde_json::Value =
            serde_json::from_slice(&message.encode().unwrap()).unwrap();
        let metadata = wire.pointer_mut(path).unwrap();
        assert!(metadata.get("compact_supported").is_none());
        assert!(metadata.get("compact").is_none());
        assert_eq!(
            metadata["context"],
            serde_json::json!({"used":42,"size":100})
        );
        let earlier: EarlierMeta = serde_json::from_value(metadata.clone()).unwrap();
        assert_eq!(earlier.commands, meta().commands);

        metadata.as_object_mut().unwrap().remove("context");
        let decoded = DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap()).unwrap();
        let current = match &decoded {
            DirectAgentOutput::Snapshot(snapshot) => &snapshot.meta,
            DirectAgentOutput::SessionMetaUpdated(meta) => meta,
            _ => unreachable!(),
        };
        assert_eq!(current.context, None);
        assert!(!current.compact_supported);
        assert!(current.compact.is_none());
        assert_eq!(serde_json::to_value(decoded).unwrap(), wire);
    }
}

/// A viewer can compute a percentage as soon as either message arrives. Refuse impossible readings at
/// the stream boundary, but preserve exact counts even for a full window at the limit of u64.
#[test]
fn context_is_checked_on_both_metadata_paths() {
    for (message, path) in [
        (snapshot(), "/meta/context"),
        (DirectAgentOutput::SessionMetaUpdated(meta()), "/context"),
    ] {
        let mut wire = serde_json::to_value(message).unwrap();
        for (used, size, valid) in [
            (0, 1, true),
            (u64::MAX, u64::MAX, true),
            (0, 0, false),
            (2, 1, false),
        ] {
            *wire.pointer_mut(path).unwrap() = serde_json::json!({"used":used,"size":size});
            let result = DirectAgentOutput::decode(&serde_json::to_vec(&wire).unwrap());
            if valid {
                assert_eq!(serde_json::to_value(result.unwrap()).unwrap(), wire);
            } else {
                assert!(result.is_err(), "{path}: {used} of {size}");
            }
        }
    }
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
    let snapshot = DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
        conversation: 0,
        unexpected_reset: false,
        phase: DirectAgentPhase::Starting,
        run: FailedRun::Unknown,
        meta: SessionMeta::default(),
        plan: vec![],
        turn: None,
        pending_permissions: vec![],
        pending_questions: Vec::new(),
        subagents: Subagents::default(),
        unread_prompts: Vec::new(),
        queued_prompts: vec![],
        pending: None,
        transcript: vec![],
        earlier_omitted: false,
    }));
    assert_eq!(
        String::from_utf8(snapshot.encode().unwrap()).unwrap(),
        r#"{"t":"snapshot","phase":"starting","run":"unknown","conversation":0,"unexpected_reset":false,"meta":{}}"#
    );
    assert!(
        DirectAgentOutput::decode(
            br#"{"t":"snapshot","run":"unknown","conversation":0,"unexpected_reset":false,"meta":{}}"#
        )
        .is_err()
    );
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
    let snapshot = DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
        conversation: 0,
        unexpected_reset: false,
        phase: DirectAgentPhase::Ready,
        run,
        meta: SessionMeta::default(),
        plan: vec![],
        turn: None,
        pending_permissions: vec![],
        pending_questions: Vec::new(),
        subagents: Subagents::default(),
        unread_prompts: Vec::new(),
        queued_prompts: vec![],
        pending: None,
        transcript: vec![],
        earlier_omitted: false,
    }));
    let wire = r#"{"t":"snapshot","phase":"ready","run":"000102030405060708090a0b0c0d0e0f","conversation":0,"unexpected_reset":false,"meta":{}}"#;
    assert_eq!(String::from_utf8(snapshot.encode().unwrap()).unwrap(), wire);
    assert_eq!(
        DirectAgentOutput::decode(wire.as_bytes()).unwrap(),
        snapshot
    );
    assert!(
        DirectAgentOutput::decode(
            br#"{"t":"snapshot","phase":"ready","conversation":0,"unexpected_reset":false,"meta":{}}"#
        )
        .is_err()
    );
    assert!(
        DirectAgentOutput::decode(
            br#"{"t":"snapshot","phase":"ready","run":"restart-2","conversation":0,"unexpected_reset":false,"meta":{}}"#
        )
        .is_err()
    );
}

/// A viewer cannot guess which conversation a held draft would enter. An older peer that omits
/// the count, reset origin or naming state must fail decode before that viewer can release the draft.
#[test]
fn a_clear_names_the_conversation_boundary() {
    let mut wire = serde_json::to_value(snapshot()).unwrap();
    wire["conversation"] = 2.into();
    wire["pending"] =
        serde_json::json!({"id":1,"kind":{"t":"clear","can_give_up":true,"named":true}});
    let decode =
        |wire: &serde_json::Value| DirectAgentOutput::decode(&serde_json::to_vec(wire).unwrap());
    let DirectAgentOutput::Snapshot(s) = decode(&wire).unwrap() else {
        unreachable!()
    };
    assert_eq!(s.conversation, 2);
    assert_eq!(
        s.pending.unwrap().kind,
        PendingKind::Clear {
            can_give_up: true,
            named: true
        }
    );
    let mut no_origin = wire.clone();
    no_origin
        .as_object_mut()
        .unwrap()
        .remove("unexpected_reset");
    assert!(decode(&no_origin).is_err());
    let mut no_counter = wire.clone();
    no_counter.as_object_mut().unwrap().remove("conversation");
    assert!(decode(&no_counter).is_err());
    wire["pending"]["kind"]
        .as_object_mut()
        .unwrap()
        .remove("named");
    assert!(decode(&wire).is_err());
}

/// A migrated record can outgrow a single frame without a single prompt waiting. Spend the
/// identifier bound on JSON escapes, fill the undelivered list too, and recover both in order.
#[test]
fn prompt_catch_up_fits_whole_entries_in_bounded_frames() {
    let record: Vec<_> = (0..DIRECT_AGENT_MAX_PROMPT_RECORD)
        .map(|i| PromptEntry {
            prompt_id: format!("{i:0>4}{}", "\"".repeat(DIRECT_AGENT_MAX_ID_BYTES - 4)),
            state: PromptState::Sent,
            turn: Some(u64::MAX),
            read: i < DIRECT_AGENT_SETTLED_PROMPTS,
            saved: true,
        })
        .collect();
    let mut kept: Vec<_> = (0..DIRECT_AGENT_MAX_UNDELIVERED)
        .map(|i| Undelivered {
            prompt_id: format!("held-{i}"),
            synthetic: false,
            text: Some("x".repeat(7500)),
            attachments: vec!["/file".into()],
            missing_files: 0,
            uncertain: true,
            after: After::Prompt(record[i].prompt_id.clone()),
        })
        .collect();
    // Fill the actual JSON budget, including the anchors. A full list needs room for an envelope too.
    let spare = DIRECT_AGENT_MAX_UNDELIVERED_BYTES - serde_json::to_vec(&kept).unwrap().len();
    kept[0].text.as_mut().unwrap().push_str(&"x".repeat(spare));
    assert_eq!(
        serde_json::to_vec(&kept).unwrap().len(),
        DIRECT_AGENT_MAX_UNDELIVERED_BYTES
    );
    let ledger = "\\".repeat(DIRECT_AGENT_MAX_ID_BYTES);
    let parts = prompt_messages(&ledger, u64::MAX, record.clone(), kept.clone()).unwrap();
    assert!(parts.len() > 1);
    let mut seen = Vec::new();
    let mut listed = Vec::new();
    let mut bytes = 0;
    for (i, part) in parts.iter().enumerate() {
        let encoded = part.encode().unwrap();
        bytes += encoded.len();
        let DirectAgentOutput::Prompts {
            ledger: id,
            accepted,
            record,
            undelivered,
            last,
        } = DirectAgentOutput::decode(&encoded).unwrap()
        else {
            unreachable!()
        };
        assert_eq!(id, ledger);
        assert_eq!(accepted, u64::MAX);
        assert_eq!(last, i + 1 == parts.len());
        seen.extend(record);
        listed.extend(undelivered);
    }
    assert_eq!(seen, record);
    assert_eq!(listed, kept);
    assert!(bytes + DIRECT_AGENT_MAX_OUTPUT_MESSAGE <= 16 * 1024 * 1024);
    kept[0].text.as_mut().unwrap().push('x');
    assert!(prompt_messages(&ledger, 1, vec![], kept).is_err());
}

/// Adding B can evict A even if B itself is evicted on adding C and A would fit beside C.
/// A viewer must see the additions in order, including B, to retain exactly what the host did.
/// An exit can exceed either bound, and each update must stand alone once the viewer is live.
#[test]
fn live_additions_preserve_the_whole_eviction_order() {
    let entry = |i: usize, text: String| Undelivered {
        prompt_id: format!("p{i}"),
        synthetic: false,
        text: Some(text),
        attachments: vec![],
        missing_files: 0,
        uncertain: false,
        after: After::LastWithoutId,
    };
    let by_count: Vec<_> = (0..=DIRECT_AGENT_MAX_UNDELIVERED)
        .map(|i| entry(i, "next".into()))
        .collect();
    let by_size = vec![
        entry(0, "a".repeat(1024)),
        entry(1, "\u{1}".repeat(174_600)),
        entry(2, "c".repeat(1024)),
    ];
    // The middle entry fits with its envelope but the escaped text leaves no room for either neighbour.
    assert!(undelivered_bytes(&by_size[..2]) > DIRECT_AGENT_MAX_UNDELIVERED_BYTES);
    assert!(undelivered_bytes(&by_size[1..]) > DIRECT_AGENT_MAX_UNDELIVERED_BYTES);
    for additions in [by_count, by_size] {
        assert!(prompt_messages("session", 129, vec![], additions.clone()).is_err());
        let messages = prompt_additions("session", 129, additions.clone()).unwrap();
        assert!(messages.len() > 1);
        let mut seen = Vec::new();
        for message in messages {
            let DirectAgentOutput::Prompts {
                ledger,
                accepted,
                record,
                undelivered,
                last,
            } = DirectAgentOutput::decode(&message.encode().unwrap()).unwrap()
            else {
                unreachable!()
            };
            assert_eq!(ledger, "session");
            assert_eq!(accepted, 129);
            assert!(last && record.is_empty() && !undelivered.is_empty());
            seen.extend(undelivered);
        }
        assert_eq!(seen, additions);
    }
    assert!(prompt_additions("session", 129, vec![]).unwrap().is_empty());
}

/// An empty record still closes catch-up. Replaying an old save from history could tell the
/// editor to drop a draft whose only copy is local, so neither message belongs in the transcript.
#[test]
fn prompt_settlement_is_outside_the_transcript() {
    let empty = prompt_messages("session", 0, vec![], vec![]).unwrap();
    assert!(matches!(
        empty.as_slice(),
        [DirectAgentOutput::Prompts { last: true, .. }]
    ));
    for event in live_only_events() {
        let DirectAgentOutput::Snapshot(mut inner) = snapshot() else {
            unreachable!()
        };
        inner.transcript.push(event);
        let bytes = serde_json::to_vec(&DirectAgentOutput::Snapshot(inner)).unwrap();
        assert!(DirectAgentOutput::decode(&bytes).is_err());
    }
}

/// Prompt state can release the editor's only copy. Check the nested IDs, paths and list
/// bounds before using them, including those supplied in an update after catch-up.
#[test]
fn prompt_updates_obey_the_same_bounds_as_catch_up() {
    let update = |id: &str, path: &str| DirectAgentOutput::Prompts {
        ledger: "session".into(),
        accepted: 1,
        record: vec![],
        last: true,
        undelivered: vec![Undelivered {
            prompt_id: "p".into(),
            synthetic: false,
            text: None,
            attachments: vec![path.into()],
            missing_files: 0,
            uncertain: false,
            after: After::Prompt(id.into()),
        }],
    };
    let decode = |event| DirectAgentOutput::decode(&serde_json::to_vec(&event).unwrap());
    let valid = update("old", "/file");
    assert_eq!(decode(valid.clone()).unwrap(), valid);
    assert!(decode(update("", "/file")).is_err());
    assert!(decode(update("old", "relative")).is_err());
    assert!(
        decode(DirectAgentOutput::PromptsSaved {
            prompt_ids: vec!["bad\nid".into()],
            accepted: 1
        })
        .is_err()
    );
    let entry = PromptEntry {
        prompt_id: "x".into(),
        state: PromptState::Sent,
        turn: None,
        read: false,
        saved: false,
    };
    assert!(check_prompt_record(&vec![entry; DIRECT_AGENT_MAX_PROMPT_RECORD + 1], &[]).is_err());
}

/// A count replaces all paths only after the host has dropped the text. Pin both JSON spellings
/// because a viewer measuring different bytes could evict a prompt still available on reconnect.
#[test]
fn missing_files_replace_the_paths_of_an_undelivered_prompt() {
    let mut entry = Undelivered {
        prompt_id: "p".into(),
        synthetic: false,
        text: None,
        attachments: vec![],
        missing_files: 0,
        uncertain: false,
        after: After::First,
    };
    let update = |entry: &Undelivered| DirectAgentOutput::Prompts {
        ledger: "session".into(),
        accepted: 1,
        record: vec![],
        undelivered: vec![entry.clone()],
        last: true,
    };
    let decode = |entry: &Undelivered| {
        DirectAgentOutput::decode(&serde_json::to_vec(&update(entry)).unwrap())
    };
    assert_eq!(
        serde_json::to_string(&entry).unwrap(),
        r#"{"prompt_id":"p","text":null,"attachments":[],"uncertain":false,"after":"First"}"#
    );
    assert_eq!(decode(&entry).unwrap(), update(&entry));
    entry.missing_files = 32;
    assert_eq!(
        serde_json::to_string(&entry).unwrap(),
        r#"{"prompt_id":"p","text":null,"attachments":[],"missing_files":32,"uncertain":false,"after":"First"}"#
    );
    assert_eq!(decode(&entry).unwrap(), update(&entry));

    entry.missing_files = 33;
    assert!(decode(&entry).is_err());
    entry.missing_files = 1;
    entry.attachments.push("/file".into());
    assert!(decode(&entry).is_err());
    entry.attachments.clear();
    entry.text = Some(String::new());
    assert!(decode(&entry).is_err());
}

/// An unknown field is tolerated, as the grid stream tolerates one.
///
/// A compatible peer may extend even a nested object. Keep the known fields intact (R-W3HK1).
#[test]
fn unknown_fields_are_tolerated() {
    let input = DirectAgentInput::decode(br#"{"t":"new_conversation","extra":1}"#).unwrap();
    assert_eq!(input, DirectAgentInput::NewConversation);

    // A nested extension must leave the known bounds intact (R-W3HK1).
    let (prompt, _) = recorded_prompts(vec![PromptRecording {
        attachment: 0,
        duration_ms: 1000,
        instruction: Some(0..2),
    }]);
    let mut extended = serde_json::to_value(&prompt).unwrap();
    extended["recordings"][0]["instruction"]["extra"] = serde_json::json!(1);
    assert_eq!(
        DirectAgentInput::decode(&serde_json::to_vec(&extended).unwrap()).unwrap(),
        prompt
    );
}

// ---- Decode hardening (R-29ZYE) ----------------------------------------------------------------------------------------

/// A message that is not a JSON object, has an unknown or missing `t`, or is malformed is refused.
///
/// Why: serde reads an internally tagged enum from a JSON array, and a lenient decoder here would let a peer reach the
/// supervisor's handling with a shape no viewer sends.
#[test]
fn malformed_messages_are_refused() {
    for bytes in [
        &br#"["new_conversation"]"#[..],
        br#""new_conversation""#,
        br#"{"t":"launch_missiles"}"#,
        br#"{"text":"hi"}"#,
        br#"{"t":"send_prompt"}"#,
        // A stop that names no target may not be taken for a stop of whatever runs.
        br#"{"t":"stop"}"#,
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
            exit_code: None,
            id: id.into(),
            outcome: ToolOutcome::Failed,
            finished_at_ms: None,
            body: None,
            diff_totals: None,
            omitted_parts: 0,
        };
        assert_eq!(output.validate().is_ok(), ok, "{id:?}");
    }
}

/// Why: a viewer settles each prompt it sent by the ID that comes back (R-A70GF), so a send without one would leave the
/// user unable to learn what became of it. The ID crosses to the host and back and lands in checkpoints, so it is held
/// to the same bound as every other identifier (R-77XBE), wherever it appears.
///
/// Specified: a send without an ID, or with a null one, is refused at decode. An ID that is empty, over the bound or
/// holds a control character is refused in the send, stop, echo, refusal, queue update and a snapshot's queue and
/// transcript, by `validate` and by `decode`. One exactly at the bound is accepted everywhere. A replayed echo
/// can lack an ID, even though a waiting prompt must have one.
#[test]
fn a_prompt_id_is_required_on_a_send_and_bounded_everywhere() {
    for bytes in [
        &br#"{"t":"send_prompt","text":"hi"}"#[..],
        br#"{"t":"send_prompt","text":"hi","prompt_id":null}"#,
    ] {
        assert!(matches!(
            DirectAgentInput::decode(bytes),
            Err(DirectAgentError::Json(_))
        ));
    }
    let messages = |id: &str| {
        let echo = DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "hi".into(),
            attachments: vec![],
            recordings: vec![],
            prompt_id: Some(id.into()),
        };
        let held = QueuedPrompt {
            prompt_id: id.into(),
            synthetic: false,
            text: "hi".into(),
            attachments: vec![],
            recordings: vec![],
            checkpoint_bytes: queued_prompt_bytes("hi", &[], &[], Some(id)),
            wait: None,
        };
        let DirectAgentOutput::Snapshot(mut queue) = snapshot() else {
            unreachable!()
        };
        let mut transcript = queue.clone();
        queue.queued_prompts = vec![held.clone()];
        transcript.transcript = vec![echo.clone()];
        vec![
            echo,
            DirectAgentOutput::QueueUpdated {
                prompts: vec![held],
                retracted: None,
            },
            DirectAgentOutput::QueueUpdated {
                prompts: vec![],
                retracted: Some(id.into()),
            },
            DirectAgentOutput::Snapshot(queue),
            DirectAgentOutput::Snapshot(transcript),
        ]
    };
    let check = |output: &DirectAgentOutput, ok: bool| {
        assert_eq!(output.validate().is_ok(), ok, "{output:?}");
        // Straight from serde, so the encoder's own check can't be what refuses it.
        let bytes = serde_json::to_vec(output).unwrap();
        assert_eq!(DirectAgentOutput::decode(&bytes).is_ok(), ok, "{output:?}");
    };
    check(
        &DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "history".into(),
            attachments: vec![],
            recordings: vec![],
            prompt_id: None,
        },
        true,
    );
    let long = "x".repeat(DIRECT_AGENT_MAX_ID_BYTES + 1);
    for (id, ok) in [
        ("", false),
        ("a\u{1b}[2J", false),
        (&long[..], false),
        (&long[1..], true),
    ] {
        let mut outputs = messages(id);
        outputs.push(DirectAgentOutput::PromptRefused {
            prompt_id: id.into(),
            text: "no".into(),
        });
        for output in &outputs {
            check(output, ok);
        }
        let input = DirectAgentInput::SendPrompt {
            intent: PromptIntent::Default,
            steer_turn: None,
            synthetic: false,
            text: "hi".into(),
            attachments: vec![],
            recordings: vec![],
            prompt_id: id.into(),
        };
        for input in [
            input,
            DirectAgentInput::Stop {
                target: StopTarget::Queued {
                    prompt_id: id.into(),
                },
            },
            DirectAgentInput::Stop {
                target: StopTarget::Prompt {
                    prompt_id: id.into(),
                    if_waiting: Some(IfWaiting::TakeBack),
                },
            },
        ] {
            assert_eq!(input.validate().is_ok(), ok, "{id:?}");
            let bytes = serde_json::to_vec(&input).unwrap();
            assert_eq!(DirectAgentInput::decode(&bytes).is_ok(), ok, "{id:?}");
        }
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

/// Replaying a roster would bring finished workers back to life. Only the snapshot's own bounded,
/// uniquely keyed list and subsequent live replacements can name them.
#[test]
fn subagents_are_bounded_live_state() {
    let DirectAgentOutput::Snapshot(mut inner) = snapshot() else {
        unreachable!()
    };
    let update = DirectAgentOutput::SubagentsUpdated(subagents());
    update.validate().unwrap();
    inner.transcript.push(update);
    let nested = DirectAgentOutput::Snapshot(inner.clone());
    assert!(DirectAgentOutput::decode(&serde_json::to_vec(&nested).unwrap()).is_err());
    inner.transcript.pop();
    let mut roster = subagents();
    let mut row = roster.rows[0].clone();
    roster.rows.push(row.clone());
    let mut invalid = vec![roster.clone()];
    let mut zero = subagents();
    zero.rows[0].key = 0;
    invalid.push(zero);
    roster.rows.pop();
    for key in 2..=4 {
        row.key = key;
        roster.rows.push(row.clone());
    }
    invalid.push(roster);
    let mut long = subagents();
    long.rows[0].label = "x".repeat(DIRECT_AGENT_MAX_LABEL_BYTES + 1);
    invalid.push(long);
    let mut long_assignment = subagents();
    long_assignment.rows[0].assignment = Some("x".repeat(DIRECT_AGENT_MAX_LABEL_BYTES + 1));
    invalid.push(long_assignment);
    for roster in invalid {
        inner.subagents = roster.clone();
        for event in [
            DirectAgentOutput::Snapshot(inner.clone()),
            DirectAgentOutput::SubagentsUpdated(roster),
        ] {
            assert!(event.encode().is_err());
            assert!(DirectAgentOutput::decode(&serde_json::to_vec(&event).unwrap()).is_err());
        }
    }
}

/// Why: a queue update is live-only (R-6A50T). The snapshot's `queued_prompts` is the queue as of the attach; an update
/// replayed from a transcript would put back prompts that have since been sent, taken back or dropped, and a viewer
/// would show them as still waiting.
///
/// Specified: a snapshot whose transcript holds a queue update is refused by `validate`, by `encode` and by `decode`,
/// while the same event outside a snapshot is valid.
#[test]
fn snapshot_transcript_refuses_a_queue_update() {
    let DirectAgentOutput::Snapshot(mut inner) = snapshot() else {
        unreachable!()
    };
    let update = DirectAgentOutput::QueueUpdated {
        prompts: inner.queued_prompts.clone(),
        retracted: None,
    };
    assert!(update.validate().is_ok());
    inner.transcript.push(update);
    let nested = DirectAgentOutput::Snapshot(inner);
    assert!(nested.validate().is_err());
    assert!(nested.encode().is_err());
    let bytes = serde_json::to_vec(&nested).unwrap();
    assert!(DirectAgentOutput::decode(&bytes).is_err());
}

/// Why: the words under a prompt come only from these facts, so their encoding is pinned. An old supervisor's prompt has
/// no time, and one held for another reason has no wait at all. Neither may turn into a made-up value.
///
/// Specified: both waits round-trip with and without a time, an absent wait stays off the wire, and only the current
/// step makes a listed prompt accepted.
#[test]
fn a_listed_prompts_wait_is_pinned() {
    let prompt = |wait| QueuedPrompt {
        prompt_id: "p".into(),
        synthetic: false,
        text: "next".into(),
        attachments: vec![],
        recordings: vec![],
        checkpoint_bytes: 32,
        wait,
    };
    for (wait, json, accepted) in [
        (None, "", false),
        (
            Some(PromptWait {
                on: WaitsOn::TurnEnd,
                since_ms: Some(5),
            }),
            r#","wait":{"on":"turn_end","since_ms":5}"#,
            false,
        ),
        (
            Some(PromptWait {
                on: WaitsOn::CurrentStep,
                since_ms: None,
            }),
            r#","wait":{"on":"current_step"}"#,
            true,
        ),
    ] {
        let prompt = prompt(wait);
        let text = serde_json::to_string(&prompt).unwrap();
        assert_eq!(
            text,
            format!(r#"{{"prompt_id":"p","text":"next","checkpoint_bytes":32{json}}}"#)
        );
        assert_eq!(serde_json::from_str::<QueuedPrompt>(&text).unwrap(), prompt);
        assert_eq!(prompt.accepted(), accepted);
    }
}

/// Why: the unread list decides which rows say the agent hasn't picked a prompt up (R-7KWMV, R-77XBE). Replayed from a
/// transcript it would mark an answered prompt as unread again (R-6A50T).
///
/// Specified: 80 distinct prompts are valid, live and in a snapshot. One more, a repeated ID, an empty or oversized ID
/// or a missing `reports_reads` is refused in both places, and so is the update inside a transcript.
#[test]
fn the_unread_list_is_bounded_distinct_and_live_only() {
    let unread = |id: String| UnreadPrompt {
        prompt_id: id,
        since_ms: None,
        reports_reads: false,
    };
    let full: Vec<_> = (0..DIRECT_AGENT_MAX_UNREAD_PROMPTS)
        .map(|n| unread(format!("p{n}")))
        .collect();
    assert_eq!(full.len(), 80);
    let DirectAgentOutput::Snapshot(inner) = snapshot() else {
        unreachable!()
    };
    let both = |prompts: Vec<UnreadPrompt>| {
        let mut inner = inner.clone();
        inner.unread_prompts = prompts.clone();
        [
            DirectAgentOutput::Snapshot(inner),
            DirectAgentOutput::UnreadUpdated { prompts },
        ]
    };
    for message in both(full.clone()) {
        assert_eq!(
            DirectAgentOutput::decode(&message.encode().unwrap()).unwrap(),
            message
        );
    }
    let mut over = full.clone();
    over.push(unread("one-more".into()));
    for refused in [
        over,
        vec![unread("same".into()), unread("same".into())],
        vec![unread(String::new())],
        vec![unread("x".repeat(DIRECT_AGENT_MAX_ID_BYTES + 1))],
    ] {
        for message in both(refused) {
            assert!(message.encode().is_err());
            assert!(DirectAgentOutput::decode(&serde_json::to_vec(&message).unwrap()).is_err());
        }
    }
    assert!(
        DirectAgentOutput::decode(br#"{"t":"unread_updated","prompts":[{"prompt_id":"p"}]}"#)
            .is_err()
    );
    let mut nested = inner.clone();
    nested
        .transcript
        .push(DirectAgentOutput::UnreadUpdated { prompts: full });
    assert!(DirectAgentOutput::Snapshot(nested).validate().is_err());
}

/// Why: a pending change is live-only (R-6A50T). Replayed from a transcript, it would show an idle agent as waiting for
/// an answer it gave long ago, and offer a stop for nothing.
///
/// Specified: a snapshot whose transcript holds a pending change is refused by `validate`, by `encode` and by `decode`,
/// while the same event outside a snapshot is valid. The snapshot's own `pending` round-trips.
#[test]
fn snapshot_transcript_refuses_a_pending_change() {
    let DirectAgentOutput::Snapshot(mut inner) = snapshot() else {
        unreachable!()
    };
    inner.pending = Some(PendingChange {
        id: 5,
        kind: PendingKind::Settings,
    });
    let whole = DirectAgentOutput::Snapshot(inner.clone());
    assert_eq!(
        DirectAgentOutput::decode(&whole.encode().unwrap()).unwrap(),
        whole
    );
    let change = DirectAgentOutput::PendingChanged {
        pending: inner.pending.clone(),
    };
    assert!(change.validate().is_ok());
    inner.transcript.push(change);
    let nested = DirectAgentOutput::Snapshot(inner);
    assert!(nested.validate().is_err());
    assert!(nested.encode().is_err());
    let bytes = serde_json::to_vec(&nested).unwrap();
    assert!(DirectAgentOutput::decode(&bytes).is_err());
}

/// Why: a refusal answers the one viewer that sent the prompt, about a prompt that never joined the conversation
/// (R-6A50T). In a transcript it would show every later viewer a warning about someone else's input, and could settle a
/// prompt that viewer still has on its way.
///
/// Specified: a snapshot whose transcript holds a prompt refusal is refused by `validate`, by `encode` and by `decode`,
/// while the same event outside a snapshot is valid.
#[test]
fn snapshot_transcript_refuses_a_prompt_refusal() {
    let DirectAgentOutput::Snapshot(mut inner) = snapshot() else {
        unreachable!()
    };
    let refusal = DirectAgentOutput::PromptRefused {
        prompt_id: "prompt-1".into(),
        text: "no".into(),
    };
    assert!(refusal.validate().is_ok());
    inner.transcript.push(refusal);
    let nested = DirectAgentOutput::Snapshot(inner);
    assert!(nested.validate().is_err());
    assert!(nested.encode().is_err());
    let bytes = serde_json::to_vec(&nested).unwrap();
    assert!(DirectAgentOutput::decode(&bytes).is_err());
}

/// Why: the refusal of an input without an ID is a notice like any other but for its kind. In a transcript it would show
/// every later viewer a refusal of someone else's input, and the viewers rely on it never being there when they join
/// the text around one (R-6A50T).
///
/// Specified: a snapshot whose transcript holds an `InputRefused` notice is refused by `validate`, by `encode` and by
/// `decode`, while the same notice outside a snapshot is valid. A warning in the same place is fine.
#[test]
fn snapshot_transcript_refuses_an_input_refusal() {
    let holding = |kind| {
        let DirectAgentOutput::Snapshot(mut inner) = snapshot() else {
            unreachable!()
        };
        let notice = DirectAgentOutput::Notice {
            kind,
            text: "no".into(),
        };
        assert!(notice.validate().is_ok());
        inner.transcript.push(notice);
        DirectAgentOutput::Snapshot(inner)
    };
    assert!(holding(NoticeKind::Warning).encode().is_ok());
    let nested = holding(NoticeKind::InputRefused);
    assert!(nested.validate().is_err());
    assert!(nested.encode().is_err());
    let bytes = serde_json::to_vec(&nested).unwrap();
    assert!(DirectAgentOutput::decode(&bytes).is_err());
}

/// Why: a refused `/clear` answers one viewer. In a transcript it would tell every later viewer that a command they
/// never gave did nothing (R-6A50T).
///
/// Specified: a snapshot whose transcript holds a clear refusal is refused by `validate`, by `encode` and by `decode`,
/// while the same event outside a snapshot is valid.
#[test]
fn snapshot_transcript_refuses_a_clear_refusal() {
    let DirectAgentOutput::Snapshot(mut inner) = snapshot() else {
        unreachable!()
    };
    let refusal = DirectAgentOutput::ClearRefused { text: "no".into() };
    assert!(refusal.validate().is_ok());
    inner.transcript.push(refusal);
    let nested = DirectAgentOutput::Snapshot(inner);
    assert!(nested.validate().is_err());
    assert!(nested.encode().is_err());
    let bytes = serde_json::to_vec(&nested).unwrap();
    assert!(DirectAgentOutput::decode(&bytes).is_err());
}

/// A snapshot whose transcript holds a question request or a response refusal is refused, encoding and decoding, though
/// each is a valid message on its own.
///
/// Why: a viewer takes the snapshot's `pending_questions` as the only forms it may answer. A request replayed from
/// history would put live controls on a form that is over (R-6A50T).
#[test]
fn snapshot_transcript_refuses_live_question_events() {
    let refusal = DirectAgentOutput::QuestionResponseRefused {
        request_id: "q1".into(),
        submission_id: "submission-1".into(),
        text: "no".into(),
    };
    for event in [DirectAgentOutput::QuestionRequested(question()), refusal] {
        let DirectAgentOutput::Snapshot(mut inner) = snapshot() else {
            unreachable!()
        };
        assert!(event.validate().is_ok());
        inner.transcript.push(event);
        let nested = DirectAgentOutput::Snapshot(inner);
        assert!(nested.encode().is_err());
        let bytes = serde_json::to_vec(&nested).unwrap();
        assert!(DirectAgentOutput::decode(&bytes).is_err());
    }
}

/// Why: a viewer retracts a waiting prompt by quoting its id back (R-6A50T, R-HCKBW). A peer that left the id out
/// would decode as some default, and a retraction built on it could take back a prompt the user never chose, so the
/// field must be required rather than defaulted. A queue update must also hold to the same bounds a snapshot's queue
/// does, since it carries the same list.
///
/// Specified: a queued prompt without `prompt_id` is refused at decode, in a snapshot and in a queue update alike; a queue
/// update listing more prompts than the list bound, or a prompt with a relative attachment path, is refused.
#[test]
fn a_queued_prompts_id_is_required_and_a_queue_update_is_bounded() {
    assert!(
        DirectAgentOutput::decode(
            br#"{"t":"queue_updated","prompts":[{"text":"next","checkpoint_bytes":32}]}"#
        )
        .is_err()
    );
    assert!(
        DirectAgentOutput::decode(
            br#"{"t":"snapshot","phase":"ready","run":"unknown","conversation":0,"unexpected_reset":false,"meta":{},"queued_prompts":[{"text":"next","checkpoint_bytes":32}]}"#
        )
        .is_err()
    );
    assert!(
        DirectAgentOutput::decode(
            br#"{"t":"queue_updated","prompts":[{"prompt_id":"p","text":"next","checkpoint_bytes":32}]}"#
        )
        .is_ok()
    );
    let prompt = |id| QueuedPrompt {
        prompt_id: format!("prompt-{id}"),
        synthetic: false,
        text: "p".into(),
        attachments: vec![],
        recordings: vec![],
        checkpoint_bytes: 52,
        wait: None,
    };
    let too_many = DirectAgentOutput::QueueUpdated {
        prompts: (1..=DIRECT_AGENT_MAX_LIST as u64 + 1).map(prompt).collect(),
        retracted: None,
    };
    assert!(too_many.validate().is_err());
    let relative = DirectAgentOutput::QueueUpdated {
        prompts: vec![QueuedPrompt {
            attachments: vec!["relative.txt".into()],
            ..prompt(1)
        }],
        retracted: None,
    };
    assert!(relative.validate().is_err());
}

/// Why: R-2G0T3 and R-N40W8: the ask bar shows the action a request carries, not a transcript row, so the action's
/// locations and body travel with the request and are held to the same bounds as a tool call's. A request without an
/// action (one a supervisor adopted from an older checkpoint) must encode as requests always did, so the fields stay
/// off the wire when empty.
///
/// Specified: a request with no locations or body encodes without either field; one with them carries them under
/// `locations` and `body` in the tool call's own shapes; a location or diff path holding NUL, or more locations or
/// body parts than the list bound, is refused; a title past the label bound is not, being bounded by the message size
/// alone.
#[test]
fn a_permission_requests_action_is_pinned_and_bounded() {
    let bare = PermissionRequest {
        requested_at_ms: None,
        locations: Vec::new(),
        body: Vec::new(),
        options: vec![request().options[0].clone()],
        ..request()
    };
    assert_eq!(
        serde_json::to_string(&bare).unwrap(),
        r#"{"request_id":"perm-1","tool_call":"tool-1","title":"cargo test -p farhelm-proto","options":[{"id":"allow","label":"Allow once","kind":"allow_once"}]}"#
    );
    let full = PermissionRequest {
        locations: vec![ToolLocation {
            path: "/a".into(),
            line: None,
        }],
        body: vec![ToolBody::Diff {
            path: "/a".into(),
            old_text: Some("x".into()),
            new_text: "y".into(),
            truncated: false,
        }],
        ..bare.clone()
    };
    let encoded = serde_json::to_value(&full).unwrap();
    assert_eq!(encoded["locations"], serde_json::json!([{ "path": "/a" }]));
    assert_eq!(
        encoded["body"],
        serde_json::json!([{ "t": "diff", "path": "/a", "old_text": "x", "new_text": "y" }])
    );
    assert!(
        DirectAgentOutput::PermissionRequested(full.clone())
            .validate()
            .is_ok()
    );

    let refused = |request: PermissionRequest| {
        DirectAgentOutput::PermissionRequested(request)
            .validate()
            .is_err()
    };
    let mut bad_location = full.clone();
    bad_location.locations[0].path = "/a\0b".into();
    assert!(refused(bad_location));
    let mut bad_diff = full.clone();
    bad_diff.body = vec![ToolBody::Diff {
        path: "/a\0b".into(),
        old_text: None,
        new_text: String::new(),
        truncated: false,
    }];
    assert!(refused(bad_diff));
    let mut many_locations = full.clone();
    many_locations.locations = vec![full.locations[0].clone(); DIRECT_AGENT_MAX_LIST + 1];
    assert!(refused(many_locations));
    let mut many_parts = full.clone();
    many_parts.body = vec![full.body[0].clone(); DIRECT_AGENT_MAX_LIST + 1];
    assert!(refused(many_parts));

    let long_title = PermissionRequest {
        title: "x".repeat(DIRECT_AGENT_MAX_LABEL_BYTES + 1),
        ..full
    };
    assert!(
        DirectAgentOutput::PermissionRequested(long_title)
            .validate()
            .is_ok()
    );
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
    let event = DirectAgentOutput::AssistantTextDelta {
        item_id: "reply".into(),
        revision: 1,
        replace: false,
        text,
        observed_at_ms: None,
    };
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
        intent: PromptIntent::Default,
        steer_turn: None,
        synthetic: false,
        text: String::new(),
        attachments: vec![],
        recordings: vec![],
        prompt_id: "prompt-1".to_string(),
    }
    .encode()
    .unwrap()
    .len();
    let fits = DirectAgentInput::SendPrompt {
        intent: PromptIntent::Default,
        steer_turn: None,
        synthetic: false,
        text: "x".repeat(DIRECT_AGENT_MAX_PROMPT_MESSAGE - overhead),
        attachments: vec![],
        recordings: vec![],
        prompt_id: "prompt-1".to_string(),
    };
    let bytes = fits.encode().unwrap();
    assert_eq!(bytes.len(), DIRECT_AGENT_MAX_PROMPT_MESSAGE);
    assert_eq!(DirectAgentInput::decode(&bytes).unwrap(), fits);

    let over = DirectAgentInput::SendPrompt {
        intent: PromptIntent::Default,
        steer_turn: None,
        synthetic: false,
        text: "x".repeat(DIRECT_AGENT_MAX_PROMPT_MESSAGE - overhead + 1),
        attachments: vec![],
        recordings: vec![],
        prompt_id: "prompt-1".to_string(),
    };
    assert!(matches!(
        over.encode(),
        Err(DirectAgentError::TooLarge { .. })
    ));

    // A text short in characters but long once escaped: each control character encodes as six bytes.
    let escaped = DirectAgentInput::SendPrompt {
        intent: PromptIntent::Default,
        steer_turn: None,
        synthetic: false,
        text: "\u{1}".repeat(DIRECT_AGENT_MAX_PROMPT_MESSAGE / 6 + 1),
        attachments: vec![],
        recordings: vec![],
        prompt_id: "prompt-1".to_string(),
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
    let mut prompt = br#"{"t":"send_prompt","text":"x","prompt_id":"p"}"#.to_vec();
    prompt.resize(DIRECT_AGENT_MAX_PROMPT_MESSAGE + 1, b' ');
    assert!(matches!(
        DirectAgentInput::decode(&prompt),
        Err(DirectAgentError::TooLarge { .. })
    ));
    let mut stop = br#"{"t":"stop","target":{"t":"turn","turn":1}}"#.to_vec();
    stop.resize(DIRECT_AGENT_MAX_PROMPT_MESSAGE + 1, b' ');
    assert_eq!(
        DirectAgentInput::decode(&stop).unwrap(),
        DirectAgentInput::Stop {
            target: StopTarget::Turn { turn: 1 }
        }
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
            intent: PromptIntent::Default,
            steer_turn: None,
            synthetic: false,
            text: "see attached".into(),
            attachments,
            recordings: vec![],
            prompt_id: "prompt-1".to_string(),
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

// ---- How a viewer draws a diff ---------------------------------------------------------------------------------------

/// Why: every viewer escapes the control characters left in a line, so a `\r` taken out here is one the user never sees,
/// in a command they are asked to approve too (R-TVR0D). The end of the text is where that is easy to get wrong: a `\r`
/// there looks like half of a line break.
///
/// Specified: a `\r` goes only with the `\n` right after it. One that ends the text stays, on a line of its own too,
/// and a diff that only adds one reaches the request with both sides whole.
#[test]
fn a_carriage_return_that_ends_the_text_stays() {
    assert_eq!(layout_lines("a\r"), ["a\r"]);
    assert_eq!(layout_lines("a\r\n"), ["a"]);
    assert_eq!(layout_lines("a\n\r"), ["a", "\r"]);
    assert_eq!(
        diff_as_drawn(Some("KEY=val"), "KEY=val\r"),
        (Some("KEY=val".to_owned()), "KEY=val\r".to_owned())
    );
}

/// A supervisor counting whole files and a viewer counting reduced changes must agree. Empty text
/// contributes no lines, and even a change to the final line break counts as a replacement.
#[test]
fn diff_line_counts_match_the_reduction() {
    for (old, new, added, removed) in [
        (None, "", 0, 0),
        (None, "a\nb", 2, 0),
        (Some(""), "\n", 1, 0),
        (Some("a\n"), "", 0, 1),
        (Some("a\nb\n"), "a\nb\n", 0, 0),
        (Some("a\nb\nc\n"), "a\nx\nb\nc\n", 1, 0),
        (Some("a\nb\nc\n"), "a\nc\n", 0, 1),
        (Some("a\nb\nc\n"), "a\nx\ny\nc\n", 2, 1),
        (Some("a\nb"), "a\nb\n", 1, 1),
        (Some("a\r\nb"), "a\nb", 1, 1),
        (Some("\t"), "        ", 1, 1),
    ] {
        let expected = ToolDiffTotals { added, removed };
        assert_eq!(diff_line_counts(old, new), expected, "{old:?} -> {new:?}");
        let (before, after) = diff_as_drawn(old, new);
        assert_eq!(
            diff_line_counts(before.as_deref(), &after),
            expected,
            "{old:?} -> {new:?}"
        );
    }
}

/// The removed and added lines a viewer that compares lines as laid out draws for a diff: its changed region
/// (R-BGGMT). The desktop compares lines as written; the GUI's own test ties that comparison to the reduction.
fn drawn(old_text: Option<&str>, new_text: &str) -> (Vec<String>, Vec<String>) {
    let old = old_text.map(layout_lines).unwrap_or_default();
    let new = layout_lines(new_text);
    let (prefix, suffix) = diff_common_lines(&old, &new);
    (
        old[prefix..old.len() - suffix].to_vec(),
        new[prefix..new.len() - suffix].to_vec(),
    )
}

/// Whether `old_cut` and `new_cut` are `old` and `new` with only byte-identical text taken off both ends: the same
/// bytes before each cut, and the same bytes after. A reduction that passes keeps every byte that differs.
fn cut_only_identical_ends(old: &str, new: &str, old_cut: &str, new_cut: &str) -> bool {
    let (old, new, old_cut, new_cut) = (
        old.as_bytes(),
        new.as_bytes(),
        old_cut.as_bytes(),
        new_cut.as_bytes(),
    );
    (0..=old.len().min(new.len())).any(|before| {
        old[..before] == new[..before]
            && old[before..].starts_with(old_cut)
            && new[before..].starts_with(new_cut)
            && old[before + old_cut.len()..] == new[before + new_cut.len()..]
    })
}

/// Why: the supervisor sends a permission request's diff without the lines around its change, so that an ordinary
/// edit to a large file is not turned down for the size of lines nobody is shown (R-BGGMT, R-2G0T3). That is safe only
/// if a viewer draws exactly the same removed and added lines from the reduced diff as from the whole one, and if the
/// reduction drops only lines identical to the byte: a change the viewer's comparison cannot see (a tab against
/// spaces, a line ending) must still reach the request, so a later viewer can show it.
///
/// Specified: for thousands of generated diffs (lines that are equal, equal only once laid out (a tab against spaces, a
/// `\r\n` against a `\n`), empty, repeated; insertions, deletions, identical texts, a missing or added final line break,
/// and an empty old text), the reduced diff draws the same removed and added lines as the whole one, and is the whole
/// diff with only byte-identical text taken off both ends. A new file stays whole.
#[test]
fn a_diff_reduced_to_what_is_drawn_draws_the_same() {
    const LINES: [&str; 7] = ["a", "b", "\tx", "        x", "c\r", "", "a\tb"];
    // A small deterministic generator, so every run checks the same cases and a failure names one.
    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::try_from(state % below as u64).expect("small")
    };
    let text = |next: &mut dyn FnMut(usize) -> usize| {
        let count = next(7);
        let mut lines: Vec<&str> = (0..count).map(|_| LINES[next(LINES.len())]).collect();
        if lines.is_empty() && next(2) == 0 {
            lines.push("");
        }
        let mut text = lines.join(if next(4) == 0 { "\r\n" } else { "\n" });
        if next(2) == 0 {
            text.push('\n');
        }
        text
    };
    for case in 0..5000 {
        let old = text(&mut next);
        // Most new texts are edits of the old one, so they share lines at either end.
        let new = if next(3) == 0 {
            text(&mut next)
        } else {
            let mut lines: Vec<&str> = old.split('\n').collect();
            let at = next(lines.len() + 1);
            match next(3) {
                0 => lines.insert(at, LINES[next(LINES.len())]),
                1 if at < lines.len() => {
                    lines.remove(at);
                }
                _ if at < lines.len() => lines[at] = LINES[next(LINES.len())],
                _ => lines.push("z"),
            }
            lines.join("\n")
        };
        let (old_drawn, new_drawn) = diff_as_drawn(Some(&old), &new);
        assert_eq!(
            drawn(old_drawn.as_deref(), &new_drawn),
            drawn(Some(&old), &new),
            "case {case}: {old:?} -> {new:?} reduced to {old_drawn:?} -> {new_drawn:?}"
        );
        let old_cut = old_drawn.as_deref().expect("an old text stays");
        assert!(
            cut_only_identical_ends(&old, &new, old_cut, &new_drawn),
            "case {case}: {old:?} -> {new:?} reduced to {old_cut:?} -> {new_drawn:?}"
        );
    }
    assert_eq!(
        diff_as_drawn(None, "new\nfile\n"),
        (None, "new\nfile\n".to_owned())
    );
}

/// Why: a viewer that compares lines as laid out draws a change of only a tab against spaces, a line ending, or a
/// final line break as no change. The request must still carry such a change (R-BGGMT), or no later viewer could show
/// it; and where the viewer would count more lines as shared than exact equality does, the reduction must keep what
/// its comparison needs to draw the same lines in the same order.
///
/// Specified: a tab against the spaces it lays out as, a `\r\n` against a `\n`, and a dropped final line break each
/// reduce to the differing line on both sides, with the identical lines around it gone. A diff whose old first line
/// differs from the new one only by its `\r`, and whose new text inserts a line that repeats the old last line, keeps
/// that last line and draws the inserted lines in their order.
#[test]
fn a_change_only_in_layout_stays_in_the_reduced_diff() {
    for (old, new, old_cut, new_cut) in [
        ("a\nb\tc\nd\n", "a\nb       c\nd\n", "b\tc\n", "b       c\n"),
        ("a\nb\r\nc\n", "a\nb\nc\n", "b\r\n", "b\n"),
        ("a\nb\n", "a\nb", "b\n", "b"),
    ] {
        assert_eq!(
            diff_as_drawn(Some(old), new),
            (Some(old_cut.to_owned()), new_cut.to_owned()),
            "{old:?} -> {new:?}"
        );
        assert_eq!(drawn(Some(old_cut), new_cut), (Vec::new(), Vec::new()));
    }

    let (old, new) = ("A\r\nB\n", "A\nB\nC\nB\n");
    let (old_cut, new_cut) = diff_as_drawn(Some(old), new);
    assert_eq!(
        (old_cut.as_deref(), new_cut.as_str()),
        (Some(old), new),
        "nothing it may drop"
    );
    assert_eq!(
        drawn(old_cut.as_deref(), &new_cut),
        (Vec::new(), vec!["C".to_owned(), "B".to_owned()])
    );
}

/// Why: whole-file diffs are what ACP agents commonly send, and a request for a one-line edit to a large source file
/// must fit the supervisor's pending budget (R-2G0T3) because what the user is shown of it is small.
///
/// Specified: a one-line edit in the middle of a 300 KiB file reduces to the changed line with no shared line around
/// it, and draws the same.
#[test]
fn a_small_edit_to_a_large_file_reduces_to_the_changed_lines() {
    let line =
        |index: usize| format!("line {index} of a large file, padded to a realistic width\n");
    let old: String = (0..6500).map(line).collect();
    let new = old.replace(&line(2500), "the edited line\n");
    assert!(old.len() > 300 * 1024, "premise: a large file");
    let (old_drawn, new_drawn) = diff_as_drawn(Some(&old), &new);
    assert_eq!(old_drawn.as_deref(), Some(line(2500).as_str()));
    assert_eq!(new_drawn, "the edited line\n");
    assert_eq!(
        drawn(old_drawn.as_deref(), &new_drawn),
        drawn(Some(&old), &new)
    );

    // A pure insertion keeps one shared line beside it, which the viewer takes out again.
    let inserted = old.replace(&line(2500), &format!("{}inserted\n", line(2500)));
    let (old_drawn, new_drawn) = diff_as_drawn(Some(&old), &inserted);
    assert_eq!(old_drawn.as_deref(), Some(line(2500).as_str()));
    assert_eq!(new_drawn, format!("{}inserted\n", line(2500)));
    assert_eq!(
        drawn(old_drawn.as_deref(), &new_drawn),
        (Vec::new(), vec!["inserted".to_owned()])
    );
}

/// Exercise the same recording list everywhere a viewer might encounter it, including both parts of
/// a reconnect snapshot. The two-byte character makes byte offsets distinguishable from character counts.
fn recorded_prompts(
    recordings: Vec<PromptRecording>,
) -> (DirectAgentInput, Vec<DirectAgentOutput>) {
    let prompt = QueuedPrompt {
        prompt_id: "prompt-1".into(),
        synthetic: false,
        text: "éab".into(),
        attachments: vec!["/a".into(), "/b".into(), "/c".into()],
        recordings,
        checkpoint_bytes: 182,
        wait: None,
    };
    let input = DirectAgentInput::SendPrompt {
        intent: PromptIntent::Default,
        steer_turn: None,
        synthetic: false,
        text: prompt.text.clone(),
        attachments: prompt.attachments.clone(),
        recordings: prompt.recordings.clone(),
        prompt_id: "prompt-1".to_string(),
    };
    let echo = DirectAgentOutput::UserPrompt {
        synthetic: false,
        text: prompt.text.clone(),
        attachments: prompt.attachments.clone(),
        recordings: prompt.recordings.clone(),
        prompt_id: Some(prompt.prompt_id.clone()),
    };
    let update = DirectAgentOutput::QueueUpdated {
        prompts: vec![prompt.clone()],
        retracted: None,
    };
    let DirectAgentOutput::Snapshot(mut held) = snapshot() else {
        unreachable!()
    };
    let mut sent = held.clone();
    held.queued_prompts = vec![prompt];
    sent.transcript = vec![echo.clone()];
    (
        input,
        vec![
            echo,
            update,
            DirectAgentOutput::Snapshot(held),
            DirectAgentOutput::Snapshot(sent),
        ],
    )
}

/// A viewer can recover each recording and its own intact instruction even when attachment order differs
/// from text order. Adjacent ranges share no text, and an edited instruction has no range (R-Q6JN1).
#[test]
fn prompt_recordings_round_trip() {
    let (input, outputs) = recorded_prompts(vec![
        PromptRecording {
            attachment: 0,
            duration_ms: 600_000,
            instruction: Some(2..4),
        },
        PromptRecording {
            attachment: 1,
            duration_ms: 0,
            instruction: None,
        },
        PromptRecording {
            attachment: 2,
            duration_ms: 1234,
            instruction: Some(0..2),
        },
    ]);
    let bytes = input.encode().unwrap();
    assert_eq!(DirectAgentInput::decode(&bytes).unwrap(), input);
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        json["recordings"],
        serde_json::json!([
            {"attachment":0,"duration_ms":600000,"instruction":{"start":2,"end":4}},
            {"attachment":1,"duration_ms":0},
            {"attachment":2,"duration_ms":1234,"instruction":{"start":0,"end":2}}
        ])
    );
    for output in outputs {
        assert_eq!(
            DirectAgentOutput::decode(&output.encode().unwrap()).unwrap(),
            output
        );
    }
}

/// No decoder may hand a viewer an invalid slice or let two recordings claim the same attachment or text.
/// Bypass the encoder's validation to exercise each receiving end independently.
#[test]
fn malformed_recordings_are_refused() {
    let recording = |attachment, duration_ms, instruction| PromptRecording {
        attachment,
        duration_ms,
        instruction,
    };
    for invalid in [
        recording(usize::MAX, 1, None),
        recording(0, 1, None),
        recording(2, 600_001, None),
        recording(2, 1, Some(2..2)),
        recording(2, 1, Some(std::ops::Range { start: 4, end: 3 })),
        recording(2, 1, Some(3..usize::MAX)),
        recording(2, 1, Some(1..2)),
        recording(2, 1, Some(0..1)),
        recording(2, 1, Some(0..4)),
    ] {
        let (input, outputs) = recorded_prompts(vec![
            recording(0, 1, Some(2..3)),
            recording(1, 1, None),
            invalid,
        ]);
        assert!(
            matches!(
                DirectAgentInput::decode(&serde_json::to_vec(&input).unwrap()),
                Err(DirectAgentError::Bound(_))
            ),
            "{input:?}"
        );
        for output in outputs {
            assert!(
                matches!(
                    DirectAgentOutput::decode(&serde_json::to_vec(&output).unwrap()),
                    Err(DirectAgentError::Bound(_))
                ),
                "{output:?}"
            );
        }
    }
}

/// Recording metadata alone can push a valid draft past the 60 KiB limit. The composer and supervisor
/// must agree on that refusal before the composer clears the draft.
#[test]
fn recordings_count_toward_the_prompt_bound() {
    let (mut input, _) = recorded_prompts(vec![]);
    let remaining = DIRECT_AGENT_MAX_PROMPT_MESSAGE - input.encode().unwrap().len();
    let DirectAgentInput::SendPrompt { text, .. } = &mut input else {
        unreachable!()
    };
    text.push_str(&"x".repeat(remaining));
    assert_eq!(
        input.encode().unwrap().len(),
        DIRECT_AGENT_MAX_PROMPT_MESSAGE
    );
    let DirectAgentInput::SendPrompt { recordings, .. } = &mut input else {
        unreachable!()
    };
    recordings.push(PromptRecording {
        attachment: 0,
        duration_ms: 1,
        instruction: None,
    });
    let bytes = serde_json::to_vec(&input).unwrap();
    assert!(bytes.len() < DIRECT_AGENT_MAX_INPUT_MESSAGE);
    assert!(matches!(
        input.encode(),
        Err(DirectAgentError::TooLarge { .. })
    ));
    assert!(matches!(
        DirectAgentInput::decode(&bytes),
        Err(DirectAgentError::TooLarge { .. })
    ));
}

/// Why: the desktop app refuses a prompt the supervisor's queue would refuse before it clears the editor, so the two
/// must measure a held prompt the same way; the supervisor measures its checkpoint's queue entry, which always writes
/// its attachments. A measure that skipped an empty list, or counted text bytes rather than escaped ones, would let the
/// app clear a draft the supervisor then refuses.
///
/// Count text escapes and the attachment list even when empty. Count recordings and the sender's ID only when present.
#[test]
fn a_held_prompt_is_measured_as_the_checkpoint_encodes_it() {
    assert_eq!(
        queued_prompt_bytes("a", &[], &[], None),
        r#"{"text":"a","attachments":[]}"#.len()
    );
    assert_eq!(
        queued_prompt_bytes("\u{1}", &["/p".to_owned()], &[], None),
        r#"{"text":"\u0001","attachments":["/p"]}"#.len()
    );
    let recording = PromptRecording {
        attachment: 0,
        duration_ms: 2,
        instruction: Some(0..1),
    };
    assert_eq!(
        queued_prompt_bytes("a", &["/p".into()], &[recording], None),
        r#"{"text":"a","attachments":["/p"],"recordings":[{"attachment":0,"duration_ms":2,"instruction":{"start":0,"end":1}}]}"#.len()
    );
    assert_eq!(
        queued_prompt_bytes("a", &[], &[], Some("p-1")),
        r#"{"text":"a","attachments":[],"prompt_id":"p-1"}"#.len()
    );
    // The held target and Queue choice are mutually exclusive. Count the field each actually writes.
    assert_eq!(
        queued_prompt_bytes_with_intent(
            "a",
            &[],
            &[],
            Some("p-1"),
            PromptIntent::Queue,
            None,
            false
        ),
        r#"{"text":"a","attachments":[],"prompt_id":"p-1","intent":"queue"}"#.len()
    );
    assert_eq!(
        queued_prompt_bytes_with_intent(
            "a",
            &[],
            &[],
            Some("p-1"),
            PromptIntent::Default,
            Some(17),
            true
        ),
        r#"{"text":"a","attachments":[],"prompt_id":"p-1","steer_turn":17,"synthetic":true}"#.len()
    );
    // The decoder checks the reported bound independently of the ID's length (R-7KWMV).
    let mut held = QueuedPrompt {
        prompt_id: "restored-1".into(),
        synthetic: false,
        text: "a".into(),
        attachments: vec![],
        recordings: vec![],
        checkpoint_bytes: queued_prompt_bytes("a", &[], &[], Some("p-1")),
        wait: None,
    };
    held.validate().unwrap();
    assert_eq!(held.checkpoint_bytes(), 47);
    for invalid in [0, DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES + 1] {
        held.checkpoint_bytes = invalid;
        assert!(held.validate().is_err());
    }
}

/// A typed label need not identify a single setting. Even in that case a
/// viewer can select the exact row, but never reuse it across a takeover,
/// a different run, a clear or a newer offer with the same labels.
#[farhelm_testtrace::test]
fn permission_choices_belong_to_one_live_offer() {
    use permissions::*;
    let binding = PermissionBinding {
        viewer: [1; 16],
        run: [2; 16],
        conversation: 3,
        revision: 4,
    };
    let mut offer = PermissionOffer {
        binding: Some(binding),
        scope: PermissionScope::NextTurn,
        choices: ["a", "b"]
            .map(|id| PermissionChoice {
                id: id.into(),
                name: "Shared".into(),
                explanation: None,
                risk: PermissionRisk::Unknown,
            })
            .into(),
        current: Some("a".into()),
        pending: None,
        summary: PermissionSummary::default(),

        restore_on_clear: None,
        clear_unavailable: None,
        unavailable: None,
    };
    let mut change = PermissionChange {
        request: [5; 16],
        binding,
        target: PermissionTarget::Choose("b".into()),
    };
    let message = |offer: &PermissionOffer| {
        DirectAgentOutput::SessionMetaUpdated(SessionMeta {
            permissions: Some(Box::new(offer.clone())),
            ..Default::default()
        })
    };
    let update = message(&offer);
    assert_eq!(
        DirectAgentOutput::decode(&update.encode().unwrap()).unwrap(),
        update
    );
    assert!(offer.permits(&change));
    for other in [
        PermissionBinding {
            viewer: [6; 16],
            ..binding
        },
        PermissionBinding {
            run: [7; 16],
            ..binding
        },
        PermissionBinding {
            conversation: 4,
            ..binding
        },
        PermissionBinding {
            revision: 5,
            ..binding
        },
    ] {
        change.binding = other;
        assert!(!offer.permits(&change));
    }
    change.binding = binding;
    offer.pending = Some(PendingPermissionChange {
        request: [8; 16],
        choice: "b".into(),
        dispatched: false,
    });
    assert!(!offer.permits(&change));
    change.target = PermissionTarget::Choose("a".into());
    assert!(offer.permits(&change));
    offer.pending.as_mut().unwrap().dispatched = true;
    assert!(!offer.permits(&change));
    offer.pending = None;
    // Background work can hold back a choice but not a clear. The two reasons
    // must stay independent in both directions.
    let restore = PermissionChange {
        target: PermissionTarget::RestoreOnClear,
        ..change.clone()
    };
    change.target = PermissionTarget::Choose("b".into());
    offer.restore_on_clear = Some(offer.choices[0].clone());
    offer.unavailable = Some("background work".into());
    assert!(offer.actionable() && offer.permits(&restore));
    assert!(!offer.permits(&change));
    offer.clear_unavailable = Some("a turn runs".into());
    assert!(!offer.actionable() && !offer.permits(&restore));
    offer.unavailable = None;
    assert!(offer.permits(&change) && !offer.permits(&restore));
    offer.choices.push(offer.choices[0].clone());
    assert!(message(&offer).encode().is_err());
    let bytes = serde_json::to_vec(&message(&offer)).unwrap();
    assert!(DirectAgentOutput::decode(&bytes).is_err());
}

/// A restricted current setting cannot make the shield green when a
/// bypass, a run-long warning or an outstanding elevation still applies.
#[farhelm_testtrace::test]
fn a_restriction_alone_does_not_establish_guarded_permissions() {
    use permissions::*;
    let known = PermissionSummary {
        risk: PermissionRisk::Restricted,
        source: PermissionEvidence::Reported,
        ..Default::default()
    };
    assert!(known.guarded(false));
    assert!(!known.guarded(true));
    for unsafe_summary in [
        PermissionSummary {
            source: PermissionEvidence::Unknown,
            ..known
        },
        PermissionSummary {
            observed_unrestricted: true,
            ..known
        },
        PermissionSummary {
            accepted_unrestricted: true,
            ..known
        },
        PermissionSummary {
            possible_bypass: true,
            ..known
        },
        PermissionSummary {
            pending_elevation: true,
            ..known
        },
    ] {
        assert!(!unsafe_summary.guarded(false));
    }
}
