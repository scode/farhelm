//! The runtime: its core against scripted host records, and the whole
//! runtime against real agent hosts (started from this test binary,
//! `crate::hosts::test_program`) running scripted protocol peers.

use std::os::unix::fs::OpenOptionsExt;
use std::time::Duration;

use agent_host::protocol::{ChildExit, Stream};
use farhelm_proto::direct_agent::{
    ContextUsage, DirectAgentInput, DirectAgentOutput, DirectAgentPhase, MidTurnBehavior,
    NoticeKind, PendingKind, PermissionOutcome, RESTART_SEPARATOR, StopReason,
};
use farhelm_proto::{AgentKind, SessionStatus};
use tokio::sync::broadcast;

use super::*;
use crate::direct_agent::acp::tests::stop;
use crate::direct_agent::checkpoint::tests::{fixture_options, fixture_plan, stdout};
use crate::direct_agent::{fixture_driver, initial_checkpoint, take_back};
use crate::hosts::agent_client::AgentConnection;
use crate::hosts::{AgentChildSpec, DEFAULT_AGENT_JOURNAL_CAP, HostRole, spawn_agent_host};

// ---- The core ---------------------------------------------------------------------

/// An empty repaint should neither consume a notice nor displace an
/// error. The cut marker itself must not overwrite a line ending in CR.
#[test]
fn stderr_cleans_progress_before_marking_a_cut() {
    let mut run = core();
    run.begin(1);
    run.on_stderr_line(b"\x1b[31m\x1b[m");
    run.on_cut_stderr_line(b"\x1b[2K");
    assert!(run.stderr_tail.is_empty());
    assert!(!run.take_fresh().iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice {
            kind: NoticeKind::CheckoutPrep,
            ..
        }
    )));
    run.on_stderr_line(b"\x1b[31merror\x1b[m");
    assert_eq!(run.stderr_tail.back().unwrap(), "error");
    assert!(run.take_fresh().iter().any(|event| matches!(event,DirectAgentOutput::Notice{kind:NoticeKind::CheckoutPrep,text} if text=="error")));
    run.on_stderr_line("fatal\u{c}\u{85}".as_bytes());
    assert_eq!(run.stderr_tail.back().unwrap(), "fatal\u{c}\u{85}");
    run.on_cut_stderr_line(b"10%\r20%\r");
    assert_eq!(run.stderr_tail.back().unwrap(), &format!("20%{STDERR_CUT}"));
}

fn core() -> Core {
    core_with_initial_prompt(None)
}

/// Launch prompts enter the record when the core is created, before
/// the driver gets a chance to open a session.
fn core_with_initial_prompt(initial_prompt: Option<String>) -> Core {
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    Core::fresh(
        LaunchPlan {
            initial_prompt,
            model: None,
            effort: None,
            guarded: false,
            conversation: None,
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    )
}

/// Why: the host divides output wherever its storage does, not at the
/// agent's message boundaries (agent host R-00SKY); the runtime must
/// reassemble lines exactly, and must not hand the driver half a line
/// after output was lost.
///
/// Specified: a message split across records is one line; CRLF endings
/// are accepted; after a gap the rest of the interrupted line is skipped
/// up to its newline; a line past the bound is dropped with a notice.
#[test]
fn output_is_reassembled_into_whole_lines() {
    let mut core = core();
    core.begin(1);
    let reply = b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\r\n";
    stdout(&mut core, &reply[..10], 2);
    assert_eq!(core.status().phase, DriverPhase::Starting);
    stdout(&mut core, &reply[10..], 3);
    // The session/new request went out once initialize was answered.
    let body = core.checkpoint_body();
    assert_eq!(body.runtime.intents.len(), 2);

    stdout(&mut core, b"{\"jsonrpc\":\"2.0\",\"id\":1,\"res", 5);
    let at = core.offset();
    core.on_gap(at, at + 100, 6);
    assert!(
        core.take_fresh()
            .contains(&DirectAgentOutput::OutputGap { omitted: None })
    );
    stdout(&mut core, b"ult\":{\"sessionId\":\"s1\"}}\n", 7);
    assert_eq!(
        core.status().phase,
        DriverPhase::Failed(
            "the agent's output was lost while its session was starting".to_string()
        )
    );

    let mut overlong = vec![b'x'; MAX_PARTIAL + 1];
    overlong.push(b'\n');
    stdout(&mut core, &overlong, 8);
    assert!(core.take_fresh().iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice { kind: NoticeKind::Warning, text } if text.contains("longer than")
    )));
}

/// A Guarded run with no launch prompt. Only protocol messages can be
/// in flight, so an extra write after failure is visible in the count.
fn guarded_codex_core() -> Core {
    let (driver, protocol) = fixture_driver(AgentKind::CodexDirect);
    Core::fresh(
        LaunchPlan {
            conversation: None,
            model: None,
            effort: None,
            initial_prompt: None,
            guarded_reviewer: Some(farhelm_proto::GuardedReviewer::AutoReview),
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    )
}

/// Rebuild from the same bytes a replacement supervisor would read.
/// The caller supplies the host's input and replay positions separately.
fn restored_codex_core(body: CheckpointV1Out, offset: u64) -> Core {
    restored_codex_blob(&checkpoint::encode(body), offset)
}

/// Keep the writer's header intact for adoption across format changes.
fn restored_codex_blob(blob: &[u8], offset: u64) -> Core {
    let saved = checkpoint::decode(blob).expect("saved");
    let (driver, protocol) = crate::direct_agent::restore_driver(
        AgentKind::CodexDirect,
        &saved.protocol,
        saved.driver.clone(),
    )
    .expect("driver");
    Core::restore(saved, offset, driver, protocol).expect("restored")
}

/// Keep setup independent of the handshake sequence. An adopted
/// unsolicited turn has no user row to infer membership from.
fn steering_session() -> DirectAgentHandle {
    let mut body = guarded_codex_core().checkpoint_body();
    body.driver["root"] = "019435b7-ae5c-7be2-b081-dc2e37731aa7".into();
    body.driver["next_id"] = 6.into();
    body.driver["provider"] = "openai".into();
    body.driver["active_turn"] = "active".into();
    let mut core = restored_codex_core(body, 0);
    core.reconcile(&adoption_info(0, None));
    assert_eq!(core.direct_agent_phase(), DirectAgentPhase::Ready);
    serving(core)
}

/// Same words for every send. The one written steer and the one
/// still held must settle independently, even on the same step.
fn steer(id: &str) -> DirectAgentInput {
    DirectAgentInput::SendPrompt {
        synthetic: false,
        text: "again".into(),
        attachments: vec!["/file".into()],
        recordings: vec![],
        prompt_id: id.into(),
        intent: Default::default(),
        steer_turn: Some(1),
    }
}

/// A rejection racing takeover must never go to the new viewer's
/// editor. Losing the private refusal after the decision is different:
/// the sender can recover its copy from the saved Refused state.
/// Generate both orders of turn completion and a steer's answer,
/// with a held steer and explicit Queue competing for release. A
/// rejected start after Queue must go back to the same sender too.
#[test]
fn one_prompt_has_one_fate_with_steering() {
    use farhelm_proto::direct_agent::{PromptIntent, PromptState as State};
    use serde_json::json;

    for reject in [false, true] {
        for early_end in [false, true] {
            for takeover in [false, true] {
                let handle = steering_session();
                let (_, _, seen, _) = handle.attach().unwrap();
                let (tx, mut rx) = mpsc::channel(4);
                let send = |input| {
                    handle
                        .viewer_input_with_refusals(seen, input, tx.downgrade())
                        .unwrap()
                };
                send(steer("first"));
                send(DirectAgentInput::SendPrompt {
                    prompt_id: "later".into(),
                    synthetic: false,
                    text: "again".into(),
                    attachments: vec![],
                    recordings: vec![],
                    intent: PromptIntent::Queue,
                    steer_turn: None,
                });
                if early_end {
                    send(steer("held"));
                }
                let request = with_core(&handle, |core| {
                    assert_eq!(core.intents.len(), 1);
                    let request: serde_json::Value =
                        serde_json::from_slice(&core.intents[0].bytes).unwrap();
                    assert_eq!(request["method"], "turn/steer");
                    assert!(core.driver.queued("later"));
                    assert_eq!(core.driver.queued("held"), early_end);
                    core.assign(0);
                    core.recorded_through(core.input_mark());
                    all_written(core);
                    assert!(core.record.get("first").unwrap().open());
                    request
                });
                if takeover {
                    // Keep the displaced sender alive through the reply.
                    handle.attach().unwrap();
                }
                with_core(&handle, |core| {
                    let before = core.input_mark();
                    if early_end {
                        let end = json!({"method":"turn/completed","params":{
                            "threadId":"019435b7-ae5c-7be2-b081-dc2e37731aa7",
                            "turn":{"id":"active","status":"completed"}
                        }});
                        stdout(core, format!("{end}\n").as_bytes(), now_ms());
                        assert!(!core.driver.queued("held"));
                    }
                    let reply = if reject {
                        json!({"id":request["id"],"error":{"code":-32600,"message":"refused"}})
                    } else {
                        json!({"id":request["id"],"result":{"turnId":"active"}})
                    };
                    stdout(core, format!("{reply}\n").as_bytes(), now_ms());
                    if !reject && !early_end {
                        assert!(!core.record.get("first").unwrap().read);
                        let item = json!({"method":"item/started","params":{
                            "threadId":"019435b7-ae5c-7be2-b081-dc2e37731aa7","turnId":"active",
                            "item":{"type":"userMessage","id":"u","content":[],
                                "clientId":request["params"]["clientUserMessageId"]}}});
                        stdout(core, format!("{item}\n").as_bytes(), now_ms());
                    }
                    assert_eq!(core.driver.queued("later"), !early_end);
                    core.recorded_through(before);
                });
                publish(&handle);
                assert!(rx.try_recv().is_err(), "older checkpoint");
                with_core(&handle, |core| {
                    core.assign(0);
                    core.recorded_through(core.input_mark());
                });
                publish(&handle);
                let saved = with_core(&handle, |core| {
                    if early_end {
                        let start: serde_json::Value =
                            serde_json::from_slice(&core.intents[0].bytes).unwrap();
                        assert_eq!(start["method"], "turn/start");
                        all_written(core);
                        let rejection =
                            json!({"id":start["id"],"error":{"code":-32602,"message":"refused"}});
                        stdout(core, format!("{rejection}\n").as_bytes(), now_ms());
                        core.recorded_through(core.input_mark());
                    }
                    (core.checkpoint_body(), core.offset())
                });
                publish(&handle);
                let mut refused = Vec::new();
                while let Ok(event) = rx.try_recv() {
                    let DirectAgentOutput::PromptRefused { prompt_id, .. } = event else {
                        panic!("unexpected private event")
                    };
                    refused.push(prompt_id);
                }
                // Discard the live channel. Only the replacement
                // supervisor's snapshot is available to the app now.
                let restored = restored_codex_core(saved.0, saved.1);
                let (_, _, _, frames) = serving(restored).attach().unwrap();
                let [
                    DirectAgentOutput::Prompts {
                        record,
                        undelivered,
                        ..
                    },
                ] = frames.as_slice()
                else {
                    panic!("expected one record")
                };
                assert_eq!(record.len(), 2 + usize::from(early_end));
                let first = &record[0];
                // Codex took this one after its turn was over, so it was
                // never read. Otherwise its item came before the restart.
                let left = !reject && early_end;
                assert_eq!(first.read, !reject && !early_end);
                assert_eq!(first.turn, (!reject && !early_end).then_some(1));
                if left {
                    assert_eq!(first.state, State::Uncertain);
                } else if !reject {
                    assert_eq!(first.state, State::Sent);
                }
                if !early_end {
                    assert_eq!(record[1].state, State::Waiting);
                }
                let count = usize::from(reject) + 2 * usize::from(early_end);
                assert_eq!(refused.len(), if takeover { 0 } else { count });
                let listed = if takeover { count } else { 0 };
                assert_eq!(undelivered.len(), listed + usize::from(left));
                if left {
                    let loss = undelivered.iter().find(|u| u.prompt_id == "first");
                    let loss = loss.expect("an accepted message left unread");
                    assert!(loss.uncertain);
                    assert_eq!(loss.text.as_deref(), Some("again"));
                    assert_eq!(loss.attachments, ["/file"]);
                }
                for entry in record.iter().filter(|e| {
                    if e.prompt_id == "first" {
                        reject
                    } else {
                        early_end
                    }
                }) {
                    assert!(entry.saved);
                    if takeover {
                        assert_eq!(entry.state, State::Undelivered);
                        let loss = undelivered
                            .iter()
                            .find(|u| u.prompt_id == entry.prompt_id)
                            .unwrap();
                        assert!(!loss.uncertain);
                        assert_eq!(loss.text.as_deref(), Some("again"));
                        if entry.prompt_id == "later" {
                            assert!(loss.attachments.is_empty());
                        } else {
                            assert_eq!(loss.attachments, ["/file"]);
                        }
                    } else {
                        assert_eq!(entry.state, State::Refused);
                        assert!(refused.contains(&entry.prompt_id));
                    }
                }
            }
        }
    }
}

/// A slow attachment can fill its private queue before a reply.
/// The runtime must force a fresh snapshot in that case. A sender
/// already gone at the decision needs the host's copy instead.
#[test]
fn a_refusal_survives_a_full_or_closed_private_channel() {
    use farhelm_proto::direct_agent::PromptState as State;

    for detached in [false, true] {
        let handle = steering_session();
        let (_, mut public, seen, _) = handle.attach().unwrap();
        let (tx, rx) = mpsc::channel(1);
        handle
            .viewer_input_with_refusals(seen, steer("first"), tx.downgrade())
            .unwrap();
        tx.try_send(DirectAgentOutput::PromptRefused {
            prompt_id: "earlier".into(),
            text: "busy".into(),
        })
        .unwrap();
        if detached {
            drop(tx);
        }
        with_core(&handle, |core| {
            let request: serde_json::Value =
                serde_json::from_slice(&core.intents[0].bytes).unwrap();
            assert_eq!(request["method"], "turn/steer");
            core.assign(0);
            core.recorded_through(core.input_mark());
            all_written(core);
            let rejection =
                serde_json::json!({"id":request["id"],"error":{"code":-32600,"message":"refused"}});
            stdout(core, format!("{rejection}\n").as_bytes(), now_ms());
            core.recorded_through(core.input_mark());
        });
        publish(&handle);
        assert_eq!(rx.len(), 1);
        assert_eq!(public.is_closed(), !detached);
        while let Ok(batch) = public.try_recv() {
            assert!(
                !batch
                    .iter()
                    .any(|event| matches!(event, DirectAgentOutput::PromptRefused { .. }))
            );
        }
        let (_, _, _, frames) = handle.attach().unwrap();
        let [
            DirectAgentOutput::Prompts {
                record,
                undelivered,
                ..
            },
        ] = frames.as_slice()
        else {
            panic!("expected one record")
        };
        assert!(record[0].saved);
        assert_eq!(
            record[0].state,
            if detached {
                State::Undelivered
            } else {
                State::Refused
            }
        );
        assert_eq!(undelivered.len(), usize::from(detached));
    }
}

/// An unanswered steer has no transcript row. A local failure
/// proves it never arrived, while a lost reply leaves that in doubt.
/// Both cases require the original text and files for recall.
#[test]
fn an_unanswered_steer_is_recoverable_on_either_side_of_handoff() {
    for written in [false, true] {
        let handle = steering_session();
        let (_, _, seen, _) = handle.attach().unwrap();
        handle.viewer_input(seen, steer("pending")).unwrap();
        with_core(&handle, |core| {
            assert!(core.assign(0));
            core.recorded_through(core.input_mark());
            if written {
                all_written(core);
                core.settle_prompts();
            } else {
                core.refused_input(0, now_ms());
            }
            let [loss] = core.undelivered.0.as_slice() else {
                panic!("expected one loss")
            };
            assert_eq!(loss.prompt_id, "pending");
            assert_eq!(loss.text.as_deref(), Some("again"));
            assert_eq!(loss.attachments, ["/file"]);
            assert_eq!(loss.uncertain, written);
        });
    }
}

/// Adoption must neither restart the timeout nor give up before a
/// possible reply in the journal. If the agent stays silent after
/// replay, the original deadline wakes the runtime and ends startup
/// once, withdrawing even an initialize still waiting to go out.
#[test]
fn an_unanswered_handshake_expires_after_replay_at_its_original_deadline() {
    let mut core = guarded_codex_core();
    let start = 1_700_000_000_000;
    assert!(core.begin(start));
    assert_eq!(core.intents.len(), 1);
    let deadline = core.driver_deadline_ms().expect("initialize is pending");
    assert!(deadline > start);

    core.settle_driver_deadline(deadline - 1);
    assert_eq!(
        core.wake_after(deadline - 1, true),
        Some(Duration::from_millis(1))
    );
    let mut core = restored_codex_core(core.checkpoint_body(), 0);
    core.reconcile(&adoption_info(1, None));
    assert_eq!(core.wake_after(deadline, true), None, "one byte left");
    core.settle_driver_deadline(deadline);
    assert_eq!(core.status().phase, DriverPhase::Starting);
    core.on_output(0, Stream::Stderr, b"\n", deadline);
    assert!(core.begin(deadline));
    assert_eq!(core.driver_deadline_ms(), Some(deadline));
    assert_eq!(core.wake_after(deadline, true), Some(Duration::ZERO));
    core.take_urgent();
    core.settle_driver_deadline(deadline);
    assert!(matches!(core.status().phase, DriverPhase::Failed(_)));
    assert!(core.intents.is_empty());
    assert!(core.take_urgent());
    assert!(
        core.take_fresh()
            .contains(&DirectAgentOutput::PhaseChanged {
                phase: DirectAgentPhase::Failed,
            })
    );
    assert_eq!(core.wake_after(deadline, true), None);
    core.settle_driver_deadline(deadline + 1);
    assert!(core.take_fresh().is_empty());
}

/// Widening permissions during a turn loses an established session.
/// A viewer must never read this as a failed startup, even when the
/// supervisor reconnects before the host accepts the interrupt.
#[test]
fn widening_permissions_loses_the_session_and_interrupts_the_active_turn() {
    let root = "019435b7-ae5c-7be2-b081-dc2e37731aa7";
    // Start just after the handshake and the root's turn/started.
    let mut body = guarded_codex_core().checkpoint_body();
    body.driver["root"] = root.into();
    body.driver["next_id"] = 6.into();
    body.driver["provider"] = "openai".into();
    body.driver["active_turn"] = "active".into();
    let mut core = restored_codex_core(body, 0);
    core.reconcile(&adoption_info(0, None));
    assert_eq!(core.direct_agent_phase(), DirectAgentPhase::Ready);
    let update = serde_json::json!({
        "method":"thread/settings/updated",
        "params":{"threadId":root,"threadSettings":{
            "cwd":core.plan.cwd,"modelProvider":"openai","activePermissionProfile":null,
            "approvalPolicy":"on-request","approvalsReviewer":"auto_review",
            "sandboxPolicy":{"type":"dangerFullAccess"}
        }}
    });
    stdout(&mut core, format!("{update}\n").as_bytes(), 1);
    assert!(
        core.take_fresh()
            .contains(&DirectAgentOutput::PhaseChanged {
                phase: DirectAgentPhase::SessionLost,
            })
    );
    assert_eq!(core.intents.len(), 1);
    assert!(core.assign(0));
    let mut restored = restored_codex_core(core.checkpoint_body(), core.offset());
    restored.reconcile(&adoption_info(core.offset(), None));
    assert_eq!(restored.direct_agent_phase(), DirectAgentPhase::SessionLost);
    assert_eq!(restored.intents.len(), 1);
    assert!(restored.assign(0));
    let (_, bytes) = restored.next_unsent().expect("interrupt is still pending");
    let message: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(message["method"], "turn/interrupt");
    assert_eq!(
        message["params"],
        serde_json::json!({"threadId":root,"turnId":"active"})
    );
}

/// A failure may overtake a checkpoint that already gave a prompt
/// and an approval their host positions. The host still owns the
/// handed-off prefix. The interrupt needs a new checkpoint at the
/// first withdrawn position, and the prompt is definitely unsent.
#[test]
fn withdrawing_unsent_messages_preserves_the_handoff_and_the_interrupt() {
    let mut core = ready_core();
    all_written(&mut core);
    assert_eq!(core.wake_after(3, true), None, "ACP has no deadline");
    stdout(&mut core, &unserved_request("first"), 3);
    core.on_input(identified("pending"), 4).unwrap();
    let mut approval = Effects::default();
    approval.send(
        OutboundKind::PermissionAnswer,
        &serde_json::json!({"allow":true}),
    );
    core.apply(approval, 5);
    assert_eq!(core.intents.len(), 3);
    assert!(core.assign(100));
    core.recorded_through(core.input_mark());
    let (start, bytes) = core.next_unsent().unwrap();
    core.mark_sent(start);
    let next = start + bytes.len() as u64;
    assert_eq!(core.next_unsent().unwrap().0, next);

    let mut failure = Effects {
        withdraw_unsent: true,
        ..Effects::default()
    };
    failure.send(OutboundKind::Cancel, &serde_json::json!({"interrupt":true}));
    core.apply(failure, 6);
    assert_eq!(core.intents.len(), 2);
    assert_eq!(core.intents[0].delivery, Delivery::Sent { start });
    assert_eq!(core.intents[1].kind, OutboundKind::Cancel);
    assert_eq!(core.next_unsent(), None);
    assert!(core.take_urgent());
    assert!(core.assign(next));
    assert_eq!(
        core.next_unsent(),
        Some((next, b"{\"interrupt\":true}\n".to_vec()))
    );
    assert_eq!(core.undelivered.0.len(), 1);
    assert_eq!(core.undelivered.0[0].prompt_id, "pending");
    assert!(!core.undelivered.0[0].uncertain);
}

/// Why: a reply the runtime drops for running past its bound is lost
/// output; a start waiting on it would otherwise wait for an answer that
/// never comes, showing the session as starting for good (R-2G0T3).
///
/// Specified: with the start waiting on its `session/new` answer, that
/// answer arriving past the bound warns that a message was ignored and
/// fails the start as lost output, without an `OutputGap` in the
/// transcript.
#[test]
fn an_overlong_reply_during_startup_fails_the_start() {
    let mut core = core();
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n",
        2,
    );
    assert_eq!(
        core.status().phase,
        DriverPhase::Starting,
        "premise: still starting"
    );
    let session_new = core
        .intents
        .iter()
        .map(|intent| serde_json::from_slice::<serde_json::Value>(&intent.bytes))
        .find_map(|message| message.ok().filter(|m| m["method"] == "session/new"))
        .expect("premise: the session/new is out");
    assert_eq!(session_new["id"], 1, "premise: the answer below is to it");
    core.take_fresh();
    stdout(&mut core, &overlong_reply(1, "\"sessionId\":\"s1\""), 3);
    let events = core.take_fresh();
    assert!(
        warnings(&events)
            .iter()
            .any(|text| text.contains("longer than"))
    );
    assert!(!events.contains(&DirectAgentOutput::OutputGap { omitted: None }));
    assert_eq!(
        core.status().phase,
        DriverPhase::Failed(
            "the agent's output was lost while its session was starting".to_string()
        )
    );
}

/// Why: output lost from the agent host's shared journal before the
/// protocol starts (a noisy checkout preparation can overflow it,
/// `crates/agent-host/CONTRACT.md`, R-02TNB, R-G7KCV) used to fail the run
/// before its handshake began, for good: a failed run is never begun. The user
/// should still learn that output was lost (`CONTRACT/direct-agents.md`,
/// R-VVYHG).
///
/// Specified: a fresh core told of a gap before `begin` shows an output
/// gap and stays starting; `begin` then sends `initialize`, and the
/// answers to it and to `session/new` open the session.
#[test]
fn a_gap_before_begin_is_shown_and_the_handshake_still_runs() {
    let mut core = core();
    core.on_gap(0, 4_096, 1);
    assert!(
        core.take_fresh()
            .contains(&DirectAgentOutput::OutputGap { omitted: None })
    );
    assert_eq!(core.status().phase, DriverPhase::NotStarted);

    core.begin(2);
    assert_eq!(core.status().phase, DriverPhase::Starting);
    assert_eq!(
        core.checkpoint_body().runtime.intents.len(),
        1,
        "begin queued initialize"
    );
    let at = core.offset();
    assert_eq!(at, 4_096, "premise: the gap moved the read position on");
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        3,
    );
    assert_eq!(core.status().phase, DriverPhase::Ready);
}

/// Why: what a launch prints on stderr before the agent speaks (a managed
/// checkout's progress) is the user's only view of it, while the agent's
/// own stderr logging later must not flood the transcript; and a run that
/// fails needs the last of it as its excerpt (R-XSS0B).
///
/// Specified: stderr before the handshake is answered becomes checkout
/// notices; after, it only feeds the excerpt; an agent that exits before
/// its session opened is an error whose detail ends with its last stderr
/// lines.
#[test]
fn stderr_is_shown_while_starting_and_excerpted_on_failure() {
    let mut core = core();
    core.begin(1);
    let at = core.offset();
    core.on_output(at, Stream::Stderr, b"cloning repository\n", 2);
    assert!(core.take_fresh().iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice { kind: NoticeKind::CheckoutPrep, text } if text == "cloning repository"
    )));
    let at = core.offset();
    core.on_output(at, Stream::Stderr, b"error: not signed in\n", 3);
    core.on_exited(ChildExit::Code(1), 4, false);
    let status = DirectStatus {
        link: Link::Connected,
        core: Some(core.status()),
        refused_before: false,
    };
    match status.session_status() {
        SessionStatus::Error { detail, .. } => {
            assert_eq!(
                detail,
                "The agent quit while starting. Use Restart if it's available, or Replace to start over. Last error output: cloning repository | error: not signed in"
            );
        }
        other => panic!("expected an error, got {other:?}"),
    }
}

/// Why: a re-adoption rebuilds the core from the host's stored checkpoint,
/// so whatever the user did that no accepted checkpoint holds is gone; the
/// user must be told rather than find a prompt silently missing
/// (R-650Q4).
///
/// Specified: a message counts as unrecorded until a checkpoint taken after
/// it was made is accepted, and one taken before it does not record it; a
/// prompt queued after the stored checkpoint was taken is one the core
/// rebuilt from it does not hold; a core rebuilt from a later checkpoint
/// holds it under the same ID, and is not counted as missing it.
#[test]
fn a_replacement_learns_what_no_accepted_checkpoint_holds() {
    let mut core = core();
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n",
        2,
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        3,
    );
    assert_eq!(core.status().phase, DriverPhase::Ready);
    let before = core.input_mark();
    let prompt = |text: &str| DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        synthetic: false,
        text: text.to_string(),
        attachments: Vec::new(),
        recordings: Vec::new(),
        prompt_id: text.into(),
    };
    core.on_input(prompt("first"), 4).expect("prompt");
    core.recorded_through(before);
    assert_eq!(
        core.unrecorded_user_messages(),
        [OutboundKind::Prompt],
        "a checkpoint taken before the prompt does not record it"
    );
    let mark = core.input_mark();
    let body = core.checkpoint_body();
    core.recorded_through(mark);
    assert!(core.unrecorded_user_messages().is_empty());

    // Antigravity takes a prompt mid-turn, so the second prompt is held only
    // because the agent waits on a permission answer.
    stdout(&mut core, PERMISSION_REQUEST, 5);
    core.on_input(prompt("second"), 5)
        .expect("held behind the permission request");
    let mut replacement = from_checkpoint(body, core.offset());
    assert!(replacement.record.get("second").is_none());
    replacement.warn_about_lost_input(&core);
    assert_eq!(
        replacement.record.get("second").unwrap().state,
        PromptState::Undelivered
    );
    assert_eq!(replacement.undelivered.0[0].text.as_deref(), Some("second"));

    // The replacement names the same prompt even after re-adoption.
    let mut holding = from_checkpoint(core.checkpoint_body(), core.offset());
    assert_eq!(
        holding.driver.queued_prompts(),
        core.driver.queued_prompts()
    );
    holding.warn_about_lost_input(&core);
    assert!(holding.undelivered.0.is_empty());
}

/// What a closed runtime leaves behind when the host hasn't saved its
/// first prompt. Use the real close so the test also checks that it
/// preserves the information a later Restart needs.
pub(crate) fn recovery_with_prompt(id: &str, text: &str) -> Recovery {
    let handle = serving(waiting_for_start(id, text));
    handle.close();
    handle.known_run().recovery
}

/// An exit before the close has already settled the prompt. Its
/// warning lives in the transcript when Restart chooses what to carry.
pub(crate) fn closed_after_exit(id: &str, text: &str) -> CarriedRun {
    let mut core = waiting_for_start(id, text);
    core.on_exited(ChildExit::Code(1), 2, false);
    assert_eq!(core.undelivered.0[0].prompt_id, id);
    assert!(
        warnings(&core.transcript_events())
            .iter()
            .any(|w| w.contains(text))
    );
    let handle = serving(core);
    handle.close();
    handle.carried_run()
}

/// The agent has had no chance to take this prompt yet.
fn waiting_for_start(id: &str, text: &str) -> Core {
    let mut core = core();
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: text.into(),
            attachments: vec![],
            recordings: vec![],
            prompt_id: id.into(),
        },
        1,
    )
    .unwrap();
    assert_eq!(snapshot_queue(&core), [text]);
    core
}

/// The prompts a core's catch-up snapshot lists as held for the agent.
fn snapshot_queue(core: &Core) -> Vec<String> {
    match core.snapshot() {
        DirectAgentOutput::Snapshot(snapshot) => snapshot
            .queued_prompts
            .into_iter()
            .map(|prompt| prompt.text)
            .collect(),
        other => panic!("expected a snapshot, got {other:?}"),
    }
}

/// A permission request from the agent, which holds prompts back even from
/// an agent that takes them mid-turn (`CONTRACT.md`, R-S4ME6).
const PERMISSION_REQUEST: &[u8] = b"{\"jsonrpc\":\"2.0\",\"id\":\"ask-1\",\"method\":\"session/request_permission\",\"params\":{\"sessionId\":\"s1\",\"options\":[{\"optionId\":\"yes\",\"name\":\"Yes\",\"kind\":\"allow_once\"}]}}\n";

/// Queue updates are live only. A viewer that attaches or reconnects
/// needs the snapshot's queue to show which prompts still wait for the
/// agent. The transcript shows a prompt only once it goes to the agent
/// (R-6A50T).
///
/// Specified: a prompt sent while the turn waits on a permission answer
/// (Antigravity takes prompts mid-turn otherwise) is announced only by a
/// live queue update listing it, and is listed in the next snapshot's
/// queued prompts and nowhere in its transcript; once the request is
/// answered, the prompt goes to the agent in that step: the queue update
/// that empties the queue (taken off it before sending, which is what
/// supersedes the old turn), the old turn's `TurnFinished`, the prompt's
/// `UserPrompt`, then its `TurnStarted`, leaving the status on the new turn
/// and the next snapshot no longer listing it. The live answer dates the
/// permission resolution. It releases the prompt that supersedes the old
/// turn without establishing when the old work finished (R-MG4R6).
#[test]
fn a_prompt_held_behind_a_turn_is_in_the_snapshot_until_it_is_sent() {
    let mut core = core();
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n",
        2,
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        3,
    );
    let prompt = |text: &str| DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        synthetic: false,
        text: text.to_string(),
        attachments: Vec::new(),
        recordings: Vec::new(),
        prompt_id: text.into(),
    };
    core.on_input(prompt("first"), 4).expect("first prompt");
    assert!(core.status().turn.is_some(), "the first prompt's turn runs");
    stdout(&mut core, PERMISSION_REQUEST, 5);
    let request_id = core
        .take_fresh()
        .into_iter()
        .find_map(|event| match event {
            DirectAgentOutput::PermissionRequested(request) => Some(request.request_id),
            _ => None,
        })
        .expect("the request is shown");
    core.on_input(prompt("second"), 5)
        .expect("held behind the permission request");
    let fresh = core.take_fresh();
    assert!(
        matches!(
            fresh.as_slice(),
            [DirectAgentOutput::QueueUpdated { prompts, retracted: None }]
                if prompts.len() == 1 && prompts[0].text == "second"
        ),
        "a held prompt's only event is the queue update listing it: {fresh:?}"
    );
    assert_eq!(snapshot_queue(&core), ["second"]);
    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        unreachable!("checked above");
    };
    assert!(
        !snapshot.transcript.iter().any(|event| matches!(
            event,
            DirectAgentOutput::UserPrompt { text, .. } if text == "second"
        )),
        "a held prompt is not in the transcript"
    );

    core.on_input(
        DirectAgentInput::RespondPermission {
            request_id,
            option_id: "o0".to_string(),
        },
        6,
    )
    .expect("answer");
    let fresh = core.take_fresh();
    assert!(fresh.iter().any(|event| matches!(
        event,
        DirectAgentOutput::PermissionResolved {
            resolved_at_ms: Some(6),
            ..
        }
    )));
    let sent = fresh
        .iter()
        .position(
            |event| matches!(event, DirectAgentOutput::UserPrompt { text, .. } if text == "second"),
        )
        .expect("the held prompt went to the agent");
    assert!(
        sent >= 2
            && matches!(
                &fresh[sent - 2],
                DirectAgentOutput::QueueUpdated { prompts, retracted: None } if prompts.is_empty()
            )
            && matches!(
                fresh[sent - 1],
                DirectAgentOutput::TurnFinished {
                    turn: 1,
                    stop_reason: StopReason::Superseded,
                    finished_at_ms: None,
                }
            ),
        "the queue empties and the old turn is superseded right before the new prompt: {fresh:?}"
    );
    assert!(
        matches!(
            fresh.get(sent + 1),
            Some(DirectAgentOutput::TurnStarted { turn: 2, .. })
        ),
        "its turn starts right after it: {fresh:?}"
    );
    assert_eq!(core.status().turn.map(|turn| turn.turn), Some(2));
    assert!(snapshot_queue(&core).is_empty());
}

/// Why: R-2G0T3: the ask bar shows what the user approves from the request
/// alone, so a request whose action is larger than the transcript's event
/// bound (a long command, a large diff) must still reach viewers whole,
/// live and in every snapshot. Only the transcript's copy, the record of
/// what was asked, may be cut to that bound, or the transcript and the
/// checkpoint would grow past their own.
///
/// Specified: a request with a 30 KiB title and a 150 KiB body, larger
/// than `MAX_EVENT_BYTES`, is shown live whole and listed whole among the
/// snapshot's pending requests, while the snapshot's transcript holds it
/// with its title cut and no body. A small request with a path, beside it,
/// is in the transcript exactly as shown live.
#[test]
fn a_request_past_the_event_bound_reaches_viewers_whole() {
    let mut core = core();
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n",
        2,
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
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
    let request = |id: &str, tool_call: serde_json::Value| {
        let mut line = serde_json::to_vec(&serde_json::json!({
            "jsonrpc": "2.0", "id": id, "method": "session/request_permission",
            "params": { "sessionId": "s1", "toolCall": tool_call,
                        "options": [ { "optionId": "yes", "name": "Yes", "kind": "allow_once" } ] }
        }))
        .expect("encodes");
        line.push(b'\n');
        line
    };
    let title = "t".repeat(30 * 1024);
    let text = "x".repeat(150 * 1024);
    stdout(
        &mut core,
        &request(
            "big",
            serde_json::json!({ "toolCallId": "c1", "title": title, "locations": [],
                "content": [ { "type": "content", "content": { "type": "text", "text": text } } ] }),
        ),
        5,
    );
    stdout(
        &mut core,
        &request(
            "small",
            serde_json::json!({ "toolCallId": "c2", "title": "Read it",
                                "locations": [ { "path": "/work/notes.txt" } ] }),
        ),
        6,
    );
    let shown: Vec<_> = core
        .take_fresh()
        .into_iter()
        .filter_map(|event| match event {
            DirectAgentOutput::PermissionRequested(request) => Some(request),
            _ => None,
        })
        .collect();
    assert_eq!(shown.len(), 2, "both held");
    let (big, small) = (&shown[0], &shown[1]);
    assert_eq!(big.title, title, "live: the title whole");
    assert_eq!(
        big.body,
        [farhelm_proto::direct_agent::ToolBody::Text { text }],
        "live: the body whole"
    );
    assert!(
        serde_json::to_vec(&DirectAgentOutput::PermissionRequested(big.clone()))
            .expect("encodes")
            .len()
            > crate::direct_agent::transcript::MAX_EVENT_BYTES,
        "premise: past the event bound"
    );

    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        unreachable!("a core's catch-up is a snapshot");
    };
    assert_eq!(snapshot.pending_permissions, shown, "listed whole");
    let recorded: Vec<_> = snapshot
        .transcript
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::PermissionRequested(request) => Some(request.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(recorded.len(), 2);
    assert!(recorded[0].body.is_empty(), "the record keeps no body");
    assert!(
        recorded[0].title.len() < title.len() && title.starts_with(&recorded[0].title[..100]),
        "the record's title is cut"
    );
    assert_eq!(&recorded[1], small, "a small request is recorded whole");
}

/// The agent can fill the record with replies even before the first
/// prompt. Refuse that prompt as soon as another driver step could
/// overflow the message count, even with room left under the byte limit.
#[test]
fn input_is_refused_before_unwritten_messages_outgrow_a_checkpoint() {
    let mut core = ready_core();
    let bound = core.driver.step_bound();
    // One more request would defer output. While deferred the runtime
    // refuses viewer input even if the record has room again.
    let replies = MAX_INTENTS - bound.messages + 1 - core.intents.len();
    stdout(&mut core, &flood("r", replies), 3);
    assert!(!core.deferred());
    assert_eq!(core.intents.len() + bound.messages, MAX_INTENTS + 1);
    assert!(core.intent_bytes() + bound.bytes <= MAX_INTENT_BYTES);
    assert_eq!(core.record.unread(), 0);
    assert_eq!(
        core.on_input(identified("first"), 4).unwrap_err(),
        NOT_READING_INPUT
    );
    assert!(core.record.get("first").is_none());
    checkpoint::decode(&checkpoint::encode(core.checkpoint_body()))
        .expect("the checkpoint is still readable");
}

// ---- Prompt receipt and delivery (R-ACCKR) -------------------------------------

/// An agent that takes messages mid-turn can have many unanswered
/// prompts without a single one waiting. The unread limit must stop a
/// flood at 64, with every accepted prompt still checkpointable.
#[test]
fn input_is_refused_after_64_unread_prompts() {
    let mut core = ready_core();
    for n in 0..64 {
        core.on_input(identified(&format!("prompt-{n}")), 4)
            .unwrap();
    }
    assert_eq!(core.record.unread(), 64);
    assert!(core.step_room());
    assert_eq!(
        core.on_input(identified("extra"), 5).unwrap_err(),
        "the agent is not reading its input"
    );
    assert!(core.record.get("extra").is_none());
    checkpoint::decode(&checkpoint::encode(core.checkpoint_body()))
        .expect("the checkpoint is still readable");
}

/// Use the same text throughout. A test comparing echoes by text would
/// not catch the driver settling the wrong prompt on a split turn.
fn identified(id: &str) -> DirectAgentInput {
    DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        prompt_id: id.into(),
        synthetic: false,
        text: "go".into(),
        attachments: vec![],
        recordings: vec![],
    }
}

/// A waiting prompt has no echo, and an echo alone cannot prove
/// delivery. An exit reports both together, excluding a take-back.
/// The checkpoint has to keep the full texts even after losing the
/// transcript, where the warnings quote only the start. Count the files
/// without assuming which ones the viewer can restore (R-ATSYP).
#[test]
fn an_exit_keeps_the_unwritten_prompt_and_the_whole_waiting_queue() {
    let mut core = idle_with_history();
    queue_behind_question(&mut core);
    let long = "a long prompt\n".repeat(100);
    for (id, text) in [
        ("long", long.as_str()),
        ("files", ""),
        ("back", "omit this"),
    ] {
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: text.into(),
                attachments: if id == "files" {
                    vec!["/three".into()]
                } else {
                    vec![]
                },
                recordings: vec![],
                prompt_id: id.into(),
            },
            8,
        )
        .unwrap();
    }
    core.on_input(take_back("back"), 9).unwrap();
    assert_eq!(snapshot_queue(&core), ["held", long.as_str(), ""]);
    assert_eq!(core.record.unread(), 1);
    assert_eq!(core.intents.len(), 1);
    core.recorded_through(core.input_mark());
    core.take_fresh();
    core.on_exited(ChildExit::Code(1), 10, false);
    let entries = &core.undelivered.0;
    assert_eq!(
        entries
            .iter()
            .map(|p| p.text.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["working", "held", long.as_str(), ""]
    );
    assert_eq!(entries[1].attachments, ["/one", "/two"]);
    assert_eq!(entries[3].attachments, ["/three"]);
    assert!(
        entries
            .iter()
            .all(|p| !p.uncertain && p.after == After::Prompt("working".into()))
    );
    let expected = core.undelivered.clone();
    let events = core.take_fresh();
    let notes = warnings(&events);
    assert_eq!(notes.len(), 5, "{notes:?}");
    assert!(notes[1].contains("2 attachments"), "{notes:?}");
    assert!(notes[3].contains("1 attachment"), "{notes:?}");
    assert!(
        notes[1].ends_with("re-attach any missing files."),
        "{notes:?}"
    );
    assert!(
        notes[3].ends_with("re-attach the file if it's missing."),
        "{notes:?}"
    );
    assert!(notes[4].contains("4 prompts with 3 files"));
    assert!(events.iter().any(
        |event| matches!(event,DirectAgentOutput::Prompts{record,undelivered,last:true,..}
        if record.is_empty() && undelivered.len()==4 && undelivered[2].text.as_ref()==Some(&long))
    ));
    let mut body = core.checkpoint_body();
    body.runtime.transcript.clear();
    let restored = from_checkpoint(body, core.offset());
    assert_eq!(restored.undelivered, expected);
    assert_eq!(
        restored.record.get("back").unwrap().state,
        PromptState::TakenBack
    );
}

/// A files-only prompt can lose its entire echo before the agent answers.
/// Restart must still count its files individually and in the total,
/// even if a new supervisor adopted the run.
#[test]
fn restart_counts_files_after_the_unanswered_prompts_have_trimmed_out() {
    let mut core = ready_core();
    all_written(&mut core);
    core.on_input(identified("first"), 3).unwrap();
    all_written(&mut core);
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            prompt_id: "files".into(),
            synthetic: false,
            text: String::new(),
            attachments: vec!["/one".into(), "/two".into()],
            recordings: vec![],
        },
        4,
    )
    .unwrap();
    all_written(&mut core);
    assert_eq!(core.record.unread(), 2);
    assert!(core.transcript_events().iter().any(|event| matches!(
        event,
        DirectAgentOutput::UserPrompt { prompt_id: Some(id), text, attachments, .. }
            if id == "files" && text.is_empty() && attachments.len() == 2
    )));

    // Notices push the echoes out without supplying any evidence of a read.
    for i in 0..=crate::direct_agent::transcript::TRANSCRIPT_EVENTS {
        core.emit(DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: format!("line {i}"),
        });
    }
    assert!(
        !core
            .transcript_events()
            .iter()
            .any(|event| matches!(event, DirectAgentOutput::UserPrompt { .. }))
    );
    let adopted = from_checkpoint(core.checkpoint_body(), core.offset());
    assert_eq!(adopted.record.unread(), 2);
    let next = restart_from(adopted.carried_run());
    let entries = &next.undelivered.0;
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|entry| entry.uncertain));
    assert_eq!(entries[0].missing_files, 0);
    assert_eq!(entries[1].prompt_id, "files");
    assert_eq!(entries[1].missing_files, 2);
    let notes = warnings(&next.transcript_events());
    assert_eq!(notes.len(), 3, "{notes:?}");
    assert!(notes[1].contains("2 attachments"), "{notes:?}");
    assert!(
        notes[1].ends_with("re-attach any missing files."),
        "{notes:?}"
    );
    assert!(notes[2].contains("2 prompts with 2 files"), "{notes:?}");

    // With the host gone even those warnings have to come from the list.
    let handle = serving(next);
    retire(&handle.shared, Link::Gone);
    let run = handle.carried_run();
    assert!(run.transcript.is_empty());
    assert_eq!(warnings(&restart_from(run).transcript_events()), notes);
}

/// The queue and the unread set have independent checkpoint bounds.
/// A single exit can exceed the settled window. The viewer needs a
/// save for every newly listed prompt, even one trimmed from the record.
#[test]
fn every_loss_in_a_full_run_gets_its_own_saved_id() {
    let mut core = ready_core();
    all_written(&mut core);
    for n in 0..64 {
        core.on_input(identified(&format!("sent-{n}")), 4).unwrap();
        all_written(&mut core);
    }
    core.on_input(stop(64), 5).unwrap();
    all_written(&mut core);
    // Older versions could already have a full queue at the unread limit.
    let mut body = core.checkpoint_body();
    for n in 0..16 {
        let id = format!("held-{n}");
        body.runtime.record.accept(id.clone(), 0);
        body.driver["queued"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"text":"held","attachments":[],"prompt_id":id}));
    }
    let mut core = from_checkpoint(body, core.offset());
    assert_eq!(core.record.unread(), 64);
    assert_eq!(snapshot_queue(&core).len(), 16);
    core.on_exited(ChildExit::Code(1), 6, false);
    assert_eq!(core.record.entries.len(), 64);
    assert_eq!(core.undelivered.0.len(), 80);
    assert!(core.undelivered.0[..64].iter().all(|p| p.uncertain));
    assert!(core.undelivered.0[64..].iter().all(|p| !p.uncertain));
    let saved = core.prompt_acknowledgement();
    assert!(
        matches!(&saved,Some(DirectAgentOutput::PromptsSaved{prompt_ids,accepted:80})
        if prompt_ids.len()==80 && core.undelivered.0.iter().all(|p|prompt_ids.contains(&p.prompt_id)))
    );
    core.checkpoint_accepted(core.input_mark(), saved);
    assert!(core.prompt_acknowledgement().is_none());
    assert_eq!(
        from_checkpoint(core.checkpoint_body(), core.offset()).undelivered,
        core.undelivered
    );
}

/// Count and byte pressure evict the oldest entries, with one
/// warning. Duplicate text must not merge distinct sends.
#[test]
fn undelivered_prompts_age_out_in_order_with_a_warning() {
    for (count, text) in [(129, "small".to_string()), (3, "\n".repeat(200_000))] {
        let mut core = ready_core();
        let losses = (0..count)
            .map(|i| Undelivered {
                prompt_id: i.to_string(),
                synthetic: false,
                text: Some(text.clone()),
                attachments: vec![],
                missing_files: 0,
                uncertain: false,
                after: After::First,
            })
            .collect();
        let notes = warnings(&core.recover_prompts(losses));
        assert!(notes.last().unwrap().contains("dropped the oldest"));
        assert_eq!(core.undelivered.0.len(), count - 1);
        assert_eq!(core.undelivered.0[0].prompt_id, "1");
        core.undelivered.validate().unwrap();
        let before = core.undelivered.clone();
        assert!(core.recover_prompts(before.0.clone()).is_empty());
        assert_eq!(core.undelivered, before);
    }
}

/// The old host and the closed runtime can each hold the only copy of
/// a message. A different agent gets both for recall, with their delivery
/// evidence, but only its own launch prompt may go out on the new stream.
#[test]
fn a_replacement_keeps_only_undelivered_prompts() {
    let mut core = idle_with_history();
    assert!(core.record.get("history").unwrap().read);
    core.on_input(identified("uncertain"), 5).unwrap();
    all_written(&mut core);
    assert_eq!(core.record.unread(), 1);
    let mut run = core.carried_run();
    assert!(!run.transcript.is_empty());
    assert_eq!(run.conversation.as_deref(), Some("s1"));
    run.interrupted_load = Some("earlier".into());
    run.warnings.push(DirectAgentOutput::Notice {
        kind: NoticeKind::Warning,
        text: "old setup warning".into(),
    });
    let missing = recovery_with_prompt("unsaved", "later");
    // The second read must count even the unsaved message only once.
    run.include_missing(&missing);
    run.include_missing(&missing);
    let (_, list) = run.prompts.as_ref().unwrap();
    assert_eq!(list.0.len(), 2);
    assert_eq!(list.0[0].prompt_id, "uncertain");
    assert!(list.0[0].uncertain);
    assert_eq!(list.0[1].prompt_id, "unsaved");
    assert!(!list.0[1].uncertain);
    let expected = list.clone();

    let fallback = run.undelivered_only();
    assert!(fallback.unsaved.prompts.is_empty());
    let carried = fallback.run;
    let (record, list) = carried.prompts.as_ref().unwrap();
    assert_ne!(record.ledger, core.record.ledger);
    assert_eq!(record.accepted, 0);
    assert!(record.entries.is_empty());
    assert_eq!(list, &expected);
    assert!(carried.transcript.is_empty());
    assert_eq!(carried.conversation, None);
    assert_eq!(carried.interrupted_load, None);
    let notes = warnings(&carried.warnings);
    assert_eq!(notes.len(), 3);
    assert!(notes[0].contains("may not have been delivered") && notes[0].contains("go"));
    assert!(notes[1].contains("was not delivered") && notes[1].contains("later"));
    assert!(notes[2].contains("2 prompts"));

    let initial = record.initial_id();
    assert!(!list.contains(&initial));
    // Use the host's actual initial checkpoint. Adoption must agree
    // with the ledger on the ID the driver will echo.
    let blob = initial_checkpoint(
        AgentKind::AntigravityAcp,
        None,
        LaunchPlan {
            conversation: None,
            initial_prompt: Some("new message".into()),
            model: None,
            effort: None,
            guarded: false,
            ..fixture_plan()
        },
        carried,
        crate::direct_agent::TEST_RUN_TAG,
    )
    .unwrap();
    let mut next = from_checkpoint_blob(&blob, 0);
    assert_eq!(next.undelivered, expected);
    assert_eq!(next.record.accepted, 1);
    assert_eq!(
        next.record.get(&initial).unwrap().state,
        PromptState::Waiting
    );
    assert_eq!(warnings(&next.transcript_events()), notes);
    assert!(next.begin(1));
    stdout(&mut next, OPENED, 2);
    assert_eq!(prompts_in_record(&next), ["new message"]);
    assert_eq!(next.record.get(&initial).unwrap().state, PromptState::Sent);
    assert!(snapshot_queue(&next).is_empty());
    assert_eq!(next.undelivered, expected);
}

/// An eviction during the close, journal replay or recovery of an
/// unsaved prompt has no surviving entry to generate its warning from.
/// Rebuilding the warnings for the new chat must still report it once.
#[test]
fn a_replacement_warns_when_settling_drops_older_prompts() {
    let mut full = core();
    let losses = (0..128)
        .map(|i| Undelivered {
            prompt_id: i.to_string(),
            synthetic: false,
            text: Some(format!("old {i}")),
            attachments: vec![],
            missing_files: 0,
            uncertain: false,
            after: After::First,
        })
        .collect();
    full.recover_prompts(losses);
    assert_eq!(full.undelivered.0.len(), 128);
    assert!(!full.carried_run().evicted);
    let mut recovered = full.carried_run();
    recovered.include_missing(&recovery_with_prompt("last", "go"));
    full.on_input(identified("last"), 1).unwrap();
    assert_eq!(snapshot_queue(&full), ["go"]);
    let closed = full.carried_run();
    full.prompt_warnings = Some(LossWarnings::default());
    full.on_exited(ChildExit::Code(1), 2, false);
    assert!(full.undelivered.contains("last"));
    let replayed = full.finish_host_read(None);
    for run in [closed, recovered, replayed] {
        let carried = run.undelivered_only().run;
        let (_, list) = carried.prompts.unwrap();
        assert_eq!(list.0.len(), 128);
        assert_eq!(list.0[0].prompt_id, "1");
        assert_eq!(list.0.last().unwrap().prompt_id, "last");
        list.validate().unwrap();
        let notes = warnings(&carried.warnings);
        assert_eq!(notes.len(), 130);
        assert!(notes[128].contains("128 prompts"));
        assert!(notes[129].contains("dropped the oldest"));
    }
}

/// A discard can arrive long after the checkpoint that saved the
/// prompt. Tell viewers immediately that it was lost, then once more
/// when the host holds its text. An exit must not add it again.
#[test]
fn a_live_discard_lists_a_prompt_once_and_saves_it_again() {
    let mut core = ready_core();
    all_written(&mut core);
    core.on_input(identified("discard"), 4).unwrap();
    assert!(core.assign(100));
    let (start, bytes) = core.next_unsent().unwrap();
    core.recorded_through(core.input_mark());
    core.mark_sent(start);
    assert!(core.record.get("discard").unwrap().saved);
    core.take_fresh();
    core.acknowledged(start + bytes.len() as u64, InputOutcome::Discarded);
    assert!(!core.ended());
    assert_eq!(core.undelivered.0.len(), 1);
    assert!(!core.undelivered.0[0].uncertain);
    assert!(core.take_fresh().iter().any(|event| matches!(event,
        DirectAgentOutput::Prompts { last: true, undelivered, .. }
            if undelivered.len() == 1 && undelivered[0].prompt_id == "discard"
    )));
    let saved = core.prompt_acknowledgement();
    assert!(
        matches!(&saved, Some(DirectAgentOutput::PromptsSaved { prompt_ids, .. })
            if prompt_ids.as_slice() == ["discard"])
    );
    core.checkpoint_accepted(core.input_mark(), saved);
    core.on_exited(ChildExit::Code(1), 5, false);
    assert_eq!(core.undelivered.0.len(), 1);
    assert!(core.prompt_acknowledgement().is_none());
}

/// Losing a host in the middle of publishing a clear takes the
/// opening with it. Only a checkpoint holding the opening lets
/// Restart forget the previous list.
#[test]
fn an_opening_clears_the_list_only_when_saved() {
    let mut core = idle_with_history();
    core.recover_prompts(vec![Undelivered {
        prompt_id: "lost".into(),
        synthetic: false,
        text: Some("recover".into()),
        attachments: vec![],
        missing_files: 0,
        uncertain: false,
        after: After::First,
    }]);
    core.recorded_through(core.input_mark());
    assert!(core.undelivered.contains("lost"));
    core.on_input(DirectAgentInput::NewConversation, 5).unwrap();
    all_written(&mut core);
    let old_mark = core.input_mark();
    // A reconnect can recover an unsaved relay just before it replays
    // the answer to the clear. A second rollback still needs that text.
    core.recover_prompts(vec![Undelivered {
        prompt_id: "relay".into(),
        synthetic: false,
        text: Some("later".into()),
        attachments: vec![],
        missing_files: 0,
        uncertain: false,
        after: After::First,
    }]);
    stdout(&mut core, first_clear_answer(true), 6);
    assert!(core.opening_unsaved());
    let pending = core.before_clear_unsaved_prompts();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].prompt_id, "relay");
    core.recorded_through(old_mark);
    assert!(core.settled_copy().1.contains("lost"));
    let saved = from_checkpoint(core.checkpoint_body(), core.offset());
    assert!(saved.undelivered.0.is_empty());
    assert_eq!(saved.conversation, 1);
    core.recorded_through(core.input_mark());
    let (_, list, _) = core.settled_copy();
    assert!(list.0.is_empty());
    assert!(core.before_clear_unsaved_prompts().is_empty());
}

/// Unanswered prompts all remain open even when the driver locally
/// finished their turns. A late answer to a split request proves the
/// agent read its successor and every prompt before it, but no later one.
#[test]
fn an_unanswered_prompt_stays_open_across_turn_splits() {
    for count in [2, 3] {
        let mut core = ready_core();
        all_written(&mut core);
        for id in &["a", "b", "c"][..count] {
            core.on_input(identified(id), 4).unwrap();
            all_written(&mut core);
        }
        assert_eq!(core.record.unread(), count);
        let mut silent = from_checkpoint(core.checkpoint_body(), core.offset());
        silent.on_exited(ChildExit::Code(1), 5, false);
        assert_eq!(silent.record.entries.len(), count);
        assert!(
            silent
                .record
                .entries
                .iter()
                .all(|p| p.state == PromptState::Uncertain)
        );

        let mut answered = from_checkpoint(core.checkpoint_body(), core.offset());
        stdout(&mut answered, b"{\"id\":2,\"result\":{}}\n", 6);
        assert!(answered.record.get("a").unwrap().read);
        assert!(answered.record.get("b").unwrap().read);
        assert_eq!(answered.record.unread(), count - 2);
    }
}

/// The unread list as an attaching viewer gets it, checked against the
/// list a connected viewer would have from the live events in `fresh`.
fn unread(
    core: &Core,
    seen: &mut Vec<UnreadPrompt>,
    fresh: &[DirectAgentOutput],
) -> Vec<UnreadPrompt> {
    for event in fresh {
        if let DirectAgentOutput::UnreadUpdated { prompts } = event {
            seen.clone_from(prompts);
        }
    }
    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        panic!("expected a snapshot");
    };
    assert_eq!(&snapshot.unread_prompts, seen, "live and snapshot agree");
    assert!(!core.transcript_events().iter().any(|e| matches!(
        e,
        DirectAgentOutput::UnreadUpdated { .. } | DirectAgentOutput::QueueUpdated { .. }
    )));
    snapshot.unread_prompts
}

/// Why: Antigravity never says when it reads a message, so the user has to
/// be told that Farhelm can't know. Saying so about a prompt that started
/// its own turn would be noise, since that turn's output follows it.
///
/// Specified: a prompt sent while idle is never in the unread list. Each one
/// sent into an open turn is, from when the host took it, until evidence
/// that it was read: the text proves only the first prompt, and the answer
/// to the turn a message split proves that message, even while an earlier
/// command still runs. The list is the same after an adoption.
#[test]
fn a_prompt_sent_into_an_open_turn_is_listed_until_it_is_read() {
    let mut core = ready_core();
    all_written(&mut core);
    core.take_fresh();
    let mut seen = Vec::new();
    core.on_input(identified("first"), 4).unwrap();
    all_written(&mut core);
    let fresh = core.take_fresh();
    assert!(unread(&core, &mut seen, &fresh).is_empty());
    let entry = |id: &str, at| UnreadPrompt {
        prompt_id: id.into(),
        since_ms: Some(at),
        reports_reads: false,
    };
    let command = serde_json::json!({"method":"session/update","params":{"sessionId":"s1",
        "update":{"sessionUpdate":"tool_call","toolCallId":"t","title":"build","status":"in_progress"}}});
    stdout(&mut core, &agent_line(command), 5);
    for (id, at) in [("second", 10), ("third", 20)] {
        core.on_input(identified(id), at).unwrap();
        all_written(&mut core);
    }
    let fresh = core.take_fresh();
    let both = [entry("second", 10), entry("third", 20)];
    assert_eq!(unread(&core, &mut seen, &fresh), both);
    let mut adopted = from_checkpoint(core.checkpoint_body(), core.offset());
    assert_eq!(unread(&adopted, &mut seen, &[]), both);
    assert!(adopted.take_fresh().is_empty(), "nothing changed");

    // The split turn's own answer: the agent got to the message after it.
    stdout(&mut core, b"{\"id\":2,\"result\":{}}\n", 30);
    let fresh = core.take_fresh();
    assert_eq!(unread(&core, &mut seen, &fresh), both[1..]);
    stdout(&mut core, b"{\"id\":3,\"result\":{}}\n", 40);
    let fresh = core.take_fresh();
    assert!(unread(&core, &mut seen, &fresh).is_empty());
}

/// Why: stopping a turn changes what a held message waits for without
/// touching the queue. A viewer already attached would otherwise never
/// learn it, and one attaching later would.
///
/// Specified: a message held behind a permission request has no wait of the
/// turn's. Once the turn is asked to stop it waits for the turn to end, from
/// when the host took it, and the listing goes out again exactly once.
#[test]
fn a_changed_wait_is_told_without_a_queue_change() {
    let mut core = ready_core();
    all_written(&mut core);
    core.on_input(identified("first"), 4).unwrap();
    all_written(&mut core);
    stdout(&mut core, PERMISSION_REQUEST, 5);
    core.on_input(identified("held"), 6).unwrap();
    let waits = |core: &mut Core| {
        let fresh = core.take_fresh();
        let mut listings = fresh.into_iter().filter_map(|event| match event {
            DirectAgentOutput::QueueUpdated { prompts, .. } => Some(prompts),
            _ => None,
        });
        let prompts = listings.next().expect("one listing");
        assert_eq!(listings.next(), None);
        let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
            panic!("expected a snapshot");
        };
        assert_eq!(snapshot.queued_prompts, prompts);
        let [held] = prompts.as_slice() else {
            panic!("one held prompt")
        };
        held.wait
    };
    assert_eq!(waits(&mut core), None);
    core.on_input(stop(1), 7).unwrap();
    assert_eq!(
        waits(&mut core),
        Some(PromptWait {
            on: WaitsOn::TurnEnd,
            since_ms: Some(6),
        })
    );
    assert!(core.take_fresh().is_empty());
}

/// Why: Codex drops a message it accepted when the turn is interrupted. The
/// message must not look delivered, and its words must not be lost.
///
/// Specified: with one message accepted, one on its way and one queued, each
/// says what it waits for and since when. When the turn ends, both steers
/// become uncertain with their text and files, the warnings come before the
/// turn's end, and the queued messages start the next turn together.
#[test]
fn a_steer_left_unread_is_uncertain_before_the_turn_ends() {
    use serde_json::json;
    let mut core = super::checkpoint::tests::codex_steers();
    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        panic!("expected a snapshot");
    };
    let waits: Vec<_> = snapshot
        .queued_prompts
        .iter()
        .map(|p| (p.prompt_id.as_str(), p.wait.unwrap()))
        .collect();
    let wait = |on, at| PromptWait {
        on,
        since_ms: Some(at),
    };
    assert_eq!(
        waits,
        [
            ("accepted", wait(WaitsOn::CurrentStep, 1300)),
            ("held", wait(WaitsOn::TurnEnd, 1000)),
            ("queued", wait(WaitsOn::TurnEnd, 1500)),
        ]
    );
    let steer = core.driver.save()["pending"][0]["id"].clone();
    stdout(
        &mut core,
        &agent_line(json!({"id":steer,"result":{"turnId":"first"}})),
        1600,
    );
    core.take_fresh();
    stdout(
        &mut core,
        &agent_line(json!({"method":"turn/completed","params":{
            "threadId":"019435b7-ae5c-7be2-b081-dc2e37731aa7",
            "turn":{"id":"first","status":"interrupted"}}})),
        1700,
    );
    let fresh = core.take_fresh();
    let warned = fresh
        .iter()
        .rposition(|e| {
            matches!(
                e,
                DirectAgentOutput::Notice {
                    kind: NoticeKind::Warning,
                    ..
                }
            )
        })
        .expect("a warning");
    let ended = fresh
        .iter()
        .position(|e| matches!(e, DirectAgentOutput::TurnFinished { .. }))
        .expect("the turn ended");
    assert!(warned < ended, "{fresh:?}");
    assert!(core.record.get("read").unwrap().read);
    for id in ["accepted", "sent"] {
        assert_eq!(core.record.get(id).unwrap().state, PromptState::Uncertain);
        let lost = core.undelivered.0.iter().find(|u| u.prompt_id == id);
        let lost = lost.expect("listed");
        assert!(lost.uncertain);
        assert_eq!(lost.text, Some(format!("message {id}")));
        assert_eq!(lost.attachments, [format!("/uploads/{id}")]);
    }
    let next = core.status().turn.expect("the next turn started").turn;
    for id in ["held", "queued"] {
        assert_eq!(core.record.get(id).unwrap().state, PromptState::Sent);
        assert_eq!(core.driver.prompt_turn(id), Some(next), "{id}");
    }
}

/// Why: a supervisor can be replaced while it reads the history of a turn
/// that already ended. Refusing that checkpoint would cost the whole session.
///
/// Specified: after lost output, a finished turn whose accepted messages wait
/// for the history stays open with both still listed, and nothing is reported
/// lost. Its checkpoint restores to the same state. The same checkpoint with
/// no accepted message left to wait for is refused.
#[test]
fn a_finished_turn_waiting_for_history_survives_adoption() {
    use serde_json::json;
    let mut core = super::checkpoint::tests::codex_steers();
    let steer = core.driver.save()["pending"][0]["id"].clone();
    stdout(
        &mut core,
        &agent_line(json!({"id":steer,"result":{"turnId":"first"}})),
        1600,
    );
    let at = core.offset();
    core.on_gap(at, at + 100, 1650);
    stdout(&mut core, b"cut off\n", 1660);
    stdout(
        &mut core,
        &agent_line(json!({"method":"turn/completed","params":{
            "threadId":"019435b7-ae5c-7be2-b081-dc2e37731aa7",
            "turn":{"id":"first","status":"completed"}}})),
        1700,
    );
    let body = core.checkpoint_body();
    assert!(
        !body.driver["input"]["turn"]["finish"].is_null(),
        "the premise: Codex ended the turn"
    );
    let adopted = restored_codex_core(body, core.offset());
    for core in [&core, &adopted] {
        assert_eq!(core.status().turn.expect("still open").turn, 1);
        assert!(core.undelivered.0.is_empty());
        for id in ["accepted", "sent"] {
            assert_eq!(core.record.get(id).unwrap().state, PromptState::Sent);
            assert_eq!(core.driver.prompt_wait(id), Some(WaitsOn::CurrentStep));
        }
    }

    let mut bare = core.checkpoint_body();
    bare.driver["input"]["accepted"] = json!([]);
    let saved = checkpoint::decode(&checkpoint::encode(bare)).expect("decodes");
    let (driver, protocol) = crate::direct_agent::restore_driver(
        AgentKind::CodexDirect,
        &saved.protocol,
        saved.driver.clone(),
    )
    .expect("the driver alone can't tell");
    assert!(Core::restore(saved, core.offset(), driver, protocol).is_err());
}

/// Why: one step can show that the agent read one message and left another
/// unread. The warning about the second belongs below the first, where the
/// user sent it. Reported at the first listing, it would land above.
///
/// Specified: events keep their order. The warning comes right before the
/// listing that leaves the lost message out. Until then it is still listed
/// as accepted, never as a queued one.
#[test]
fn a_loss_follows_what_the_step_settled_before_it() {
    let mut core = super::checkpoint::tests::codex_steers();
    let before = core.driver.queued_prompts();
    let lost = before[0].clone();
    assert_eq!(lost.prompt_id, "accepted");
    core.take_fresh();
    let mut out = Effects::observed(1700);
    let listing = |prompts| DirectAgentOutput::QueueUpdated {
        prompts,
        retracted: None,
    };
    out.event(listing(vec![lost.clone()]));
    out.event(DirectAgentOutput::UserPrompt {
        synthetic: false,
        text: "message sent".into(),
        attachments: vec![],
        recordings: vec![],
        prompt_id: Some("sent".into()),
    });
    out.event(listing(vec![]));
    out.read_prompts.push("sent".into());
    out.abandoned_prompts.push(lost);
    core.apply(out, 1700);
    let fresh = core.take_fresh();
    let place = |what: &dyn Fn(&DirectAgentOutput) -> bool| {
        fresh
            .iter()
            .position(what)
            .unwrap_or_else(|| panic!("{fresh:?}"))
    };
    let listed = place(&|e| {
        matches!(e, DirectAgentOutput::QueueUpdated { prompts, .. }
            if prompts.len() == 1 && prompts[0].accepted())
    });
    let row = place(&|e| matches!(e, DirectAgentOutput::UserPrompt { .. }));
    let warning = place(&|e| {
        matches!(
            e,
            DirectAgentOutput::Notice {
                kind: NoticeKind::Warning,
                ..
            }
        )
    });
    let emptied = place(
        &|e| matches!(e, DirectAgentOutput::QueueUpdated { prompts, .. } if prompts.is_empty()),
    );
    assert!(
        listed < row && row < warning && warning < emptied,
        "{fresh:?}"
    );
    assert_eq!(
        core.record.get("accepted").unwrap().state,
        PromptState::Uncertain
    );
}

/// A second send ends the first turn locally. The first text still
/// proves the agent got at least the first prompt. It could have
/// produced the text without ever reading the second one.
#[test]
fn work_after_a_split_proves_only_the_first_prompt_read() {
    let mut core = ready_core();
    all_written(&mut core);
    for id in ["first", "second"] {
        core.on_input(identified(id), 4).unwrap();
        all_written(&mut core);
    }
    assert_eq!(core.record.unread(), 2);
    let mut message = agent_says("reply");
    message.push(b'\n');
    stdout(&mut core, &message, 5);
    assert!(core.record.get("first").unwrap().read);
    assert!(!core.record.get("second").unwrap().read);
}

/// An agent can answer Stop while its command is still winding down.
/// Neither a permission request nor a final update about that command
/// can vouch for the next prompt if the agent exits without answering it.
#[test]
fn a_late_tool_update_does_not_prove_a_new_prompt_read() {
    use serde_json::json;
    let mut permission = serde_json::from_slice::<serde_json::Value>(PERMISSION_REQUEST).unwrap();
    permission["params"]["toolCall"] = json!({"toolCallId":"old","title":"build"});
    let update = |kind: &str, status: &str| {
        json!({
            "jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":{
                "sessionUpdate":kind,"toolCallId":"old","title":"build","status":status
            }}
        })
    };
    for late in [permission, update("tool_call_update", "failed")] {
        let mut core = ready_core();
        all_written(&mut core);
        core.on_input(identified("first"), 4).unwrap();
        all_written(&mut core);
        stdout(
            &mut core,
            &agent_line(update("tool_call", "in_progress")),
            5,
        );
        assert_eq!(core.checkpoint_body().driver["calls"][0]["running"], true);
        assert!(core.record.get("first").unwrap().read);
        core.on_input(stop(1), 6).unwrap();
        all_written(&mut core);
        stdout(
            &mut core,
            &agent_line(json!({"id":2,"result":{"stopReason":"cancelled"}})),
            7,
        );
        assert_eq!(core.checkpoint_body().driver["calls"][0]["running"], false);
        core.on_input(identified("second"), 8).unwrap();
        all_written(&mut core);
        assert_eq!(core.record.get("second").unwrap().state, PromptState::Sent);
        stdout(&mut core, &agent_line(late), 9);
        core.on_exited(ChildExit::Code(1), 10, false);
        assert_eq!(
            core.record.get("second").unwrap().state,
            PromptState::Uncertain
        );
    }
}

/// Work on a command that predates a write can still produce output.
/// Neither that output nor a list of commands proves the prompt was read.
#[test]
fn only_new_work_counts_as_reading_a_prompt() {
    for earlier in [false, true] {
        let mut core = ready_core();
        all_written(&mut core);
        if earlier {
            stdout(&mut core, b"{\"method\":\"session/update\",\"params\":{\"sessionId\":\"s1\",\"update\":{\"sessionUpdate\":\"tool_call\",\"toolCallId\":\"background\",\"title\":\"build\",\"status\":\"in_progress\"}}}\n", 3);
            assert_eq!(core.checkpoint_body().driver["calls"][0]["running"], true);
        }
        core.on_input(identified("first"), 4).unwrap();
        all_written(&mut core);
        stdout(&mut core, b"{\"method\":\"session/update\",\"params\":{\"sessionId\":\"s1\",\"update\":{\"sessionUpdate\":\"available_commands_update\",\"availableCommands\":[]}}}\n", 5);
        assert_eq!(core.record.unread(), 1);
        let mut work = agent_says("hello");
        work.push(b'\n');
        stdout(&mut core, &work, 6);
        assert_eq!(core.record.get("first").unwrap().read, !earlier);
    }
}

/// The adopting Info can report a write newer than the output it says
/// to replay. Only a reply to that prompt itself is proof in this tail.
#[test]
fn replayed_output_can_predate_a_write_found_at_adoption() {
    for own in [false, true] {
        let mut before = ready_core();
        all_written(&mut before);
        before.on_input(identified("first"), 4).unwrap();
        assert!(before.assign(100));
        let end = before.intents[0].end().unwrap();
        let mut core = from_checkpoint(before.checkpoint_body(), before.offset());
        let mut message = if own {
            b"{\"id\":2,\"result\":{}}".to_vec()
        } else {
            agent_says("late")
        };
        message.push(b'\n');
        let replay_end = core.offset() + message.len() as u64;
        core.reconcile(&info_with_output(end, end, replay_end));
        assert!(core.delivered());
        stdout(&mut core, &message, 5);
        assert_eq!(core.offset(), replay_end);
        assert_eq!(core.record.get("first").unwrap().read, own);
        if !own {
            stdout(&mut core, &message, 6);
            assert!(core.record.get("first").unwrap().read);
        }
    }
}

/// An acknowledgement can overtake output held back by a full record.
/// Neither work nor an answer to the split turn proves a read then,
/// even if we adopt the saved checkpoint instead of resuming in place.
/// Fresh work and the prompt's own answer still count.
#[test]
fn deferred_output_can_predate_a_live_acknowledgement() {
    for split in [false, true] {
        let mut core = ready_core();
        all_written(&mut core);
        let mut line = if split {
            core.on_input(identified("first"), 4).unwrap();
            all_written(&mut core);
            b"{\"id\":2,\"result\":{}}".to_vec()
        } else {
            agent_says("late")
        };
        line.push(b'\n');
        core.on_input(identified("new"), 5).unwrap();
        assert!(core.assign(1_000));
        let end = core.intents[0].end().unwrap();
        core.mark_sent(1_000);
        let at = core.offset();
        core.defer_at(at);
        stdout(&mut core, &line, 6);
        assert_eq!(core.offset(), at, "output still awaits replay");
        core.acknowledged(end, InputOutcome::Written);
        assert!(core.delivered());
        if !split {
            core = from_checkpoint(core.checkpoint_body(), at);
        }
        let tail = at + line.len() as u64;
        core.reconcile(&info_with_output(end, end, tail));
        core.resume_output();
        stdout(&mut core, &line, 7);
        assert_eq!(core.offset(), tail);
        assert!(!core.record.get("new").unwrap().read);
        if split {
            assert!(core.record.get("first").unwrap().read);
            stdout(&mut core, b"{\"id\":3,\"result\":{}}\n", 8);
        } else {
            stdout(&mut core, &line, 8);
        }
        assert!(core.record.get("new").unwrap().read);
    }
}

/// A lost reply needn't leave a prompt open forever. A later prompt's
/// answer and a successful clear both prove the agent read that far.
#[test]
fn later_replies_cover_an_answer_lost_in_a_gap() {
    for another in [false, true] {
        let mut core = ready_core();
        all_written(&mut core);
        core.on_input(identified("first"), 4).unwrap();
        all_written(&mut core);
        let at = core.offset();
        core.on_gap(at, at + 10, 5);
        core.on_input(stop(1), 6).unwrap();
        all_written(&mut core);
        assert_eq!(core.record.unread(), 1);
        if another {
            core.on_input(identified("second"), 7).unwrap();
            all_written(&mut core);
            stdout(&mut core, b"{\"id\":3,\"result\":{}}\n", 8);
            assert_eq!(core.record.unread(), 0);
        }
        core.on_input(DirectAgentInput::NewConversation, 9).unwrap();
        let clear = core.intents.back().unwrap();
        assert_eq!(clear.kind, OutboundKind::NewConversation);
        let id = serde_json::from_slice::<serde_json::Value>(&clear.bytes).unwrap()["id"].clone();
        all_written(&mut core);
        stdout(
            &mut core,
            &agent_line(serde_json::json!({"id": id, "result": {"sessionId": "s2"}})),
            10,
        );
        assert_eq!(core.conversation, 1);
        core.on_exited(ChildExit::Code(0), 11, false);
        assert!(core.record.entries.iter().all(|p| p.read));
    }
}

/// A prompt that waits through 65 take-backs cannot disappear. When
/// it finally settles, it can't evict a newer acceptance either.
#[test]
fn a_waiting_prompt_outlives_the_settled_window() {
    let mut core = core();
    core.on_input(identified("oldest"), 1).unwrap();
    let first = oldest_held_id(&core);
    for i in 0..65 {
        core.on_input(identified(&i.to_string()), 2).unwrap();
        let id = core.driver.queued_prompts()[1].prompt_id.clone();
        core.on_input(take_back(&id), 3).unwrap();
    }
    assert!(core.on_input(identified("oldest"), 4).is_err());
    assert_eq!(core.record.accepted, 66);
    assert_eq!(core.record.entries.len(), 65);
    assert!(core.record.get("oldest").unwrap().open());
    core.on_input(take_back(&first), 5).unwrap();
    assert_eq!(core.record.entries.len(), 64);
    for i in 1..65 {
        assert_eq!(
            core.record.get(&i.to_string()).unwrap().state,
            PromptState::TakenBack
        );
    }
}

/// Losing the session leaves the same evidence as an exit. The agent
/// may have read the first prompt and the host may still write the
/// second, even when the supervisor learned of it only at adoption.
/// Only the third prompt is safe to send again.
#[test]
fn exit_and_session_loss_settle_prompts_by_handoff() {
    #[derive(Debug)]
    enum End {
        Exit,
        BrokenProtocol,
        ClosedOutput,
    }

    for end in [End::Exit, End::BrokenProtocol, End::ClosedOutput] {
        for adopted in [false, true] {
            let mut core = ready_core();
            all_written(&mut core);
            for id in ["written", "out", "unsent"] {
                core.on_input(identified(id), 4).unwrap();
            }
            assert!(core.assign(100));
            assert_eq!(core.intents.len(), 3);
            let written = core.intents[0].end().unwrap();
            let accepted = core.intents[1].end().unwrap();
            if adopted {
                core = from_checkpoint(core.checkpoint_body(), core.offset());
                core.reconcile(&info_with_output(accepted, written, core.offset()));
                assert!(core.has_inherited());
            } else {
                core.mark_sent(100);
                core.acknowledged(written, InputOutcome::Written);
                core.mark_sent(written);
            }
            assert_eq!(core.intents.len(), 2);
            assert!(!core.intents[0].delivery.waits_to_send());
            assert!(core.intents[1].delivery.waits_to_send());
            assert_eq!(core.record.unread(), 3);

            match end {
                End::Exit => core.on_exited(ChildExit::Code(1), 5, false),
                End::BrokenProtocol => core.break_protocol("duplicate request".into(), 5),
                End::ClosedOutput => {
                    core.on_stream_closed(Stream::Stdout, 5);
                    assert_eq!(core.record.unread(), 3, "still in the exit grace");
                    core.settle_closed_output(5 + CLOSED_OUTPUT_GRACE_MS);
                }
            }
            for (id, expected) in [
                ("written", PromptState::Uncertain),
                ("out", PromptState::Uncertain),
                ("unsent", PromptState::Undelivered),
            ] {
                assert_eq!(
                    core.record.get(id).unwrap().state,
                    expected,
                    "{end:?}, adopted={adopted}, {id}"
                );
            }
        }
    }
}

/// A close between the lock release and the actual send may race an
/// accepted frame. Only a prompt left behind is definitely undelivered.
#[test]
fn a_restart_sees_each_handoff_atomically() {
    let mut core = ready_core();
    all_written(&mut core);
    for id in ["out", "in"] {
        core.on_input(identified(id), 4).unwrap();
    }
    core.assign(100);
    let handle = serving(core);
    let Ok(Some((start, bytes))) = take_input(&handle.shared, 100) else {
        panic!("no handoff")
    };
    handle.close();
    assert!(matches!(
        take_input(&handle.shared, start + bytes.len() as u64),
        Err(Ended::Closed)
    ));
    with_core(&handle, |core| {
        core.settle_prompts();
        assert_eq!(
            core.record.get("out").unwrap().state,
            PromptState::Uncertain
        );
        assert_eq!(
            core.record.get("in").unwrap().state,
            PromptState::Undelivered
        );
    });
}

/// The last answer could release a held prompt into a transcript
/// Restart is about to copy. Ignore that answer and remember the unread
/// output even when the next record is the agent's exit.
#[test]
fn a_closed_runtime_never_releases_a_waiting_prompt() {
    let mut core = ready_core();
    all_written(&mut core);
    queue_behind_question(&mut core);
    let handle = serving(core);
    handle.close();
    let offset = with_core(&handle, |core| core.offset());
    let event = AgentEvent::Output {
        offset,
        stream: Stream::Stdout,
        data: b"{\"id\":2,\"result\":{}}\n".to_vec(),
    };
    assert!(matches!(
        on_event(&handle.shared, event, 0),
        Some(Ended::Closed)
    ));
    let ended = AgentEvent::Exited {
        offset: offset + 21,
        exit: ChildExit::Code(0),
    };
    assert!(matches!(
        on_event(&handle.shared, ended, 0),
        Some(Ended::Closed)
    ));
    let state = handle.shared.state.lock().unwrap();
    assert!(state.unread);
    let core = state.core.as_ref().unwrap();
    assert_eq!(core.offset(), offset);
    assert_eq!(snapshot_queue(core), ["held"]);
}

/// A local refusal or host discard proves non-delivery even after
/// handoff. A new prompt must still go out at the host's next position.
#[test]
fn a_refused_handoff_never_becomes_an_uncertain_delivery() {
    for local in [false, true] {
        let mut core = ready_core();
        all_written(&mut core);
        core.on_input(identified("refused"), 4).unwrap();
        core.on_input(identified("next"), 5).unwrap();
        core.assign(100);
        let end = core.intents[0].end().unwrap();
        core.mark_sent(100);
        if local {
            core.refused_input(100, 6);
            assert!(core.assign(100));
            assert_eq!(core.next_unsent().unwrap().0, 100);
        } else {
            core.acknowledged(end, InputOutcome::Discarded);
        }
        assert_eq!(
            core.record.get("refused").unwrap().state,
            PromptState::Undelivered
        );
        core.on_exited(ChildExit::Code(1), 6, false);
        assert_eq!(
            core.record.get("next").unwrap().state,
            PromptState::Undelivered
        );
    }
}

/// Even a refusal unrelated to size settles before a lost connection
/// takes effect. A closed run is the exception. Restart may have copied
/// it already, with the handoff still uncertain.
#[test]
fn a_refusal_after_close_leaves_the_run_frozen() {
    for closed in [false, true] {
        let mut core = ready_core();
        all_written(&mut core);
        core.on_input(identified("out"), 4).unwrap();
        assert!(core.assign(100));
        let handle = serving(core);
        let Ok(Some((start, _))) = take_input(&handle.shared, 100) else {
            panic!("no handoff")
        };
        let mut feed = Feed::new(&handle.shared, 1);
        feed.take(AgentEvent::Checkpoint {
            seq: 2,
            offset: 0,
            blob: vec![],
        });
        assert!(matches!(feed.ended, Some(Ended::Lost(..))));
        if closed {
            handle.close();
        }
        let result = finish_input(
            feed,
            start,
            &Err(ClientError::InvalidRequest("input pending")),
        );
        if closed {
            assert!(matches!(result, Err(Ended::Closed)));
        } else {
            assert!(matches!(result, Err(Ended::Lost(..))));
        }
        with_core(&handle, |core| {
            assert_eq!(core.intents.len(), usize::from(closed));
            core.settle_prompts();
            assert_eq!(
                core.record.get("out").unwrap().state,
                if closed {
                    PromptState::Uncertain
                } else {
                    PromptState::Undelivered
                }
            );
        });
    }
}

// ---- Deferring the agent's output (R-PS4ZX) -------------------------------------
//
// These drive the core the way the task does around a deferral: the host's
// records while deferred, acknowledgements draining the record, then the
// stream read again from the deferred offset (`resume_deferred_output`
// stores a checkpoint there and reads anew, and the host's replay of a
// record that began before that offset starts with the whole record).

/// A core whose session is open in `s1`, its handshake and opening still
/// unwritten: two messages in the record.
fn ready_core() -> Core {
    let mut core = core();
    core.begin(1);
    stdout(&mut core, OPENED, 2);
    assert_eq!(core.status().phase, DriverPhase::Ready, "premise");
    assert_eq!(core.intents.len(), 2, "premise");
    core
}

/// A request the driver answers "method not found" (file system requests,
/// which its capabilities never offered): one reply per line, no event,
/// nothing a viewer must do. What an agent flooding its client sends.
fn unserved_request(id: &str) -> Vec<u8> {
    let mut line = serde_json::to_vec(&serde_json::json!({
        "jsonrpc": "2.0", "id": id, "method": "fs/read_text_file", "params": {},
    }))
    .expect("encodes");
    line.push(b'\n');
    line
}

/// One line of the agent saying `text` in conversation `s1`, without its
/// newline.
fn agent_says(text: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "jsonrpc": "2.0", "method": "session/update",
        "params": { "sessionId": "s1", "update": {
            "sessionUpdate": "agent_message_chunk", "content": { "type": "text", "text": text } } },
    }))
    .expect("encodes")
}

/// The ids of the agent's requests that the record answers, oldest first.
fn answered(core: &Core) -> Vec<String> {
    core.intents
        .iter()
        .filter_map(|intent| {
            let message: serde_json::Value = serde_json::from_slice(&intent.bytes).ok()?;
            message.get("error")?;
            message["id"].as_str().map(str::to_string)
        })
        .collect()
}

/// The text of every `session/prompt` in the record, oldest first.
fn prompts_in_record(core: &Core) -> Vec<String> {
    core.intents
        .iter()
        .filter_map(|intent| {
            let message: serde_json::Value = serde_json::from_slice(&intent.bytes).ok()?;
            (message["method"] == "session/prompt").then(|| {
                let blocks = message["params"]["prompt"].as_array().expect("blocks");
                blocks.iter().filter_map(|b| b["text"].as_str()).collect()
            })
        })
        .collect()
}

/// Settle every unwritten message as written, as the host's
/// acknowledgements do once the agent reads its input.
fn all_written(core: &mut Core) {
    core.assign(0);
    if let Some(end) = core.intents.iter().filter_map(Intent::end).max() {
        core.acknowledged(end, agent_host::protocol::InputOutcome::Written);
    }
    assert!(core.intents.is_empty(), "premise: everything written");
}

/// `count` requests the driver answers, ids `{prefix}{n:05}`, as one stretch
/// of stdout.
fn flood(prefix: &str, count: usize) -> Vec<u8> {
    (0..count)
        .flat_map(|n| unserved_request(&format!("{prefix}{n:05}")))
        .collect()
}

/// Why: an agent that sends requests faster than it reads its stdin makes
/// the driver's replies pile up unwritten, and a checkpoint recording more
/// than `MAX_INTENTS` of them, or more than `MAX_INTENT_BYTES`, is one the
/// next runtime cannot read: the session goes Unknown until deleted
/// (R-HADPJ). The runtime must stop taking the agent's output before that
/// happens, at a point it can resume from exactly, without losing or
/// repeating a reply, and keep settling acknowledgements meanwhile, since
/// those are what make room (R-PS4ZX).
///
/// Specified, once for many short replies (the count bound) and once for
/// fewer replies that each echo a 255-byte id escaped to twice its length
/// (the byte bound): a stretch of requests, its first line split across two
/// records, is answered line by line until the next line would leave less
/// room than the driver's declared step bound under the bound in question
/// (the other bound still has room); the output is deferred at that line's
/// first byte, every line before it answered once, in order. A checkpoint
/// taken then decodes, and the core it rebuilds holds those answers. While
/// deferred, later output and the agent's exit change nothing, a viewer's
/// prompt is refused as the agent not reading its input, and
/// acknowledgements still drain the record. The deferral may end only once
/// the record is down to half the room a step leaves under each bound: one
/// reply written does not end it, and room for a step comes back before it
/// may. Once drained, the stream read again from the deferred offset,
/// starting with the record that held it whole, answers exactly the
/// remaining requests, in order; so does the core rebuilt from the
/// checkpoint.
#[test]
fn agent_output_waits_at_the_first_line_without_room_under_either_bound() {
    let costly_id = "\"".repeat(farhelm_proto::direct_agent::DIRECT_AGENT_MAX_ID_BYTES - 6);
    for (what, prefix, count) in [("count", "r", 4200), ("bytes", costly_id.as_str(), 2000)] {
        let frame = flood(prefix, count);
        let id = |n: usize| format!("{prefix}{n:05}");
        let mut core = ready_core();
        let bound = core.driver.step_bound();
        let base = core.offset();
        stdout(&mut core, &frame[..10], 3);
        core.on_output(base + 10, Stream::Stdout, &frame[10..], 4);
        assert!(core.deferred(), "{what}: deferred");
        let at = (core.offset() - base) as usize;
        assert!(
            at > 10 && frame[at - 1] == b'\n',
            "{what}: deferred at the first byte of a line"
        );
        let done = frame[..at].iter().filter(|byte| **byte == b'\n').count();
        let before = answered(&core);
        assert_eq!(before, (0..done).map(id).collect::<Vec<_>>(), "{what}");
        let (messages, bytes) = (core.intents.len(), core.intent_bytes());
        assert!(
            messages <= MAX_INTENTS && bytes <= MAX_INTENT_BYTES,
            "{what}"
        );
        let count_full = messages + bound.messages > MAX_INTENTS;
        let bytes_full = bytes + bound.bytes > MAX_INTENT_BYTES;
        assert_eq!(
            (count_full, bytes_full),
            (what == "count", what == "bytes"),
            "{what}: the bound in question stopped it, the other had room"
        );

        let restored = from_checkpoint(core.checkpoint_body(), core.offset());
        assert_eq!(
            answered(&restored),
            before,
            "{what}: the checkpoint holds them"
        );

        let end = base + frame.len() as u64;
        core.on_output(end, Stream::Stdout, &unserved_request("late"), 5);
        core.on_exited(ChildExit::Code(0), 5, false);
        assert_eq!(core.offset(), base + at as u64, "{what}");
        assert!(core.exit.is_none(), "{what}: the exit waits too");
        let prompt = DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "more".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        };
        assert_eq!(
            core.on_input(prompt, 5),
            Err("the agent is not reading its input".to_string()),
            "{what}"
        );

        // Acknowledged one reply at a time: room for a step comes back
        // before the output may be read again, which waits for half the
        // room a step leaves. Under the byte bound the step's own share is
        // more than half of `MAX_INTENT_BYTES`, where half the bound itself
        // would be no margin at all.
        core.assign(0);
        let ends: Vec<u64> = core.intents.iter().filter_map(Intent::end).collect();
        core.acknowledged(ends[0], agent_host::protocol::InputOutcome::Written);
        assert!(
            !core.deferral_can_end(),
            "{what}: one reply written does not end the deferral"
        );
        let mut written = 1;
        let mut room_at = None;
        while !core.deferral_can_end() {
            if room_at.is_none() && core.step_room() {
                room_at = Some(written);
            }
            assert!(written < ends.len(), "{what}: the deferral never ends");
            core.acknowledged(ends[written], agent_host::protocol::InputOutcome::Written);
            written += 1;
        }
        // `room_at` is only ever set while the deferral could not yet end.
        assert!(
            room_at.is_some(),
            "{what}: a step fit before the deferral could end (ended after {written})"
        );
        assert!(
            core.intents.len() <= (MAX_INTENTS - bound.messages) / 2
                && core.intent_bytes() <= (MAX_INTENT_BYTES - bound.bytes) / 2,
            "{what}: the deferral ends at half the room a step leaves"
        );
        all_written(&mut core);
        assert!(core.deferral_can_end(), "{what}");
        core.resume_output();
        core.on_output(base + 10, Stream::Stdout, &frame[10..], 6);
        assert!(!core.deferred(), "{what}");
        let after = answered(&core);
        assert_eq!(after, (done..count).map(id).collect::<Vec<_>>(), "{what}");

        let mut restored = restored;
        all_written(&mut restored);
        restored.on_output(base + 10, Stream::Stdout, &frame[10..], 6);
        assert_eq!(answered(&restored), after, "{what}: the adopted core too");
    }
}

/// Why: one driver step can let every held prompt go at once (the session
/// opening, a permission answer, a gap), and they need a message each when
/// they are commands of the agent's. So the room a step needs is its
/// whole worst case, not one message; a line admitted on less could take
/// the record past the bound a later runtime reads (R-PS4ZX, R-HADPJ). And
/// held prompts were accepted, so deferring the step must keep them, not
/// drop them.
///
/// Specified: with sixteen prompts held while the session opens and the
/// record filled to one message past the room for the driver's step bound,
/// the agent's answer to `session/new` (a conversation ID of the longest
/// size Farhelm sends, which every held prompt repeats) is deferred at its
/// first byte, the session still starting and all sixteen still held. Once
/// the record drains and the stream is read again from there, that one
/// step opens the session and sends all sixteen in one message, in order,
/// within the step bound, and the checkpoint holding them still decodes.
#[test]
fn a_step_that_lets_every_held_prompt_go_waits_for_room_for_all_of_them() {
    let mut core = core();
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n",
        2,
    );
    let held: Vec<String> = (0..16).map(|n| format!("held {n}")).collect();
    for text in &held {
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: text.clone(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: text.clone(),
            },
            3,
        )
        .expect("held while the session opens");
    }
    let bound = core.driver.step_bound();
    let mut frame = flood("r", MAX_INTENTS - bound.messages + 1 - core.intents.len());
    let opening = frame.len();
    let conversation = "s".repeat(crate::direct_agent::acp::MAX_SENT_CONVERSATION_ID);
    frame.extend_from_slice(
        format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{{\"sessionId\":\"{conversation}\"}}}}\n"
        )
        .as_bytes(),
    );
    let base = core.offset();
    core.on_output(base, Stream::Stdout, &frame, 4);
    assert!(core.deferred());
    assert_eq!(
        core.offset(),
        base + opening as u64,
        "deferred at the answer"
    );
    assert_eq!(core.status().phase, DriverPhase::Starting);
    assert_eq!(snapshot_queue(&core), held);

    all_written(&mut core);
    core.resume_output();
    core.on_output(base, Stream::Stdout, &frame, 5);
    assert_eq!(core.status().phase, DriverPhase::Ready);
    assert!(snapshot_queue(&core).is_empty());
    assert_eq!(prompts_in_record(&core), [held.join("\n\n")]);
    assert!(core.intents.len() <= bound.messages && core.intent_bytes() <= bound.bytes);
    checkpoint::decode(&checkpoint::encode(core.checkpoint_body()))
        .expect("the checkpoint holding the whole batch is readable");
}

/// Why: while the output is deferred the host keeps the agent's output in
/// its bounded journal, which can trim what the core has not read; that
/// loss must reach the driver as an ordinary gap (R-2G0T3) exactly once,
/// when the output is read again, not be taken out of order while earlier
/// output still waits.
///
/// Specified: a gap the host reports while the output is deferred changes
/// nothing (no offset, no `OutputGap`). Read again from the deferred
/// offset, the host's gap over what it trimmed is one `OutputGap`, the
/// requests lost in it get no answer, and the whole message after it is
/// read.
#[test]
fn a_gap_while_output_is_deferred_comes_again_when_it_resumes() {
    let mut core = ready_core();
    let base = core.offset();
    let frame = flood("r", 4200);
    core.on_output(base, Stream::Stdout, &frame, 3);
    assert!(core.deferred());
    let at = core.offset();
    let end = base + frame.len() as u64;
    core.take_fresh();
    core.on_gap(at, end, 4);
    assert_eq!(core.offset(), at);
    assert!(
        !core
            .take_fresh()
            .contains(&DirectAgentOutput::OutputGap { omitted: None })
    );

    all_written(&mut core);
    core.resume_output();
    core.on_gap(at, end, 5);
    let mut after = agent_says("after the gap");
    after.push(b'\n');
    core.on_output(end, Stream::Stdout, &after, 5);
    let fresh = core.take_fresh();
    assert_eq!(
        fresh
            .iter()
            .filter(|event| matches!(event, DirectAgentOutput::OutputGap { .. }))
            .count(),
        1
    );
    assert_eq!(said(&fresh), "after the gap");
    assert!(
        answered(&core).is_empty(),
        "the requests in the gap are gone"
    );
}

/// Why: when the agent's stdout closes, its last line, unterminated, is
/// one more driver step, which may need room the record does not have; it
/// must wait like any other line, and so must the exit behind it, which
/// would otherwise end the driver before that line is read (R-PS4ZX).
///
/// Specified: with the record filled to just past the room for one step by
/// whole lines (all read), an unterminated last line is held without a
/// step; stdout's closing then defers the output, leaving the stream open
/// and the line unread, and the agent's exit changes nothing. Once the
/// record drains and the stream is read again, the host's repeated closing
/// hands over the line, and the repeated exit ends the run.
#[test]
fn a_last_line_without_room_waits_with_the_closing_and_the_exit_behind_it() {
    let mut core = ready_core();
    let bound = core.driver.step_bound();
    let base = core.offset();
    let frame = flood("r", MAX_INTENTS - bound.messages + 1 - core.intents.len());
    core.on_output(base, Stream::Stdout, &frame, 3);
    assert!(!core.deferred(), "every whole line fit");
    stdout(&mut core, &agent_says("bye"), 4);
    assert!(!core.deferred(), "an unfinished line is no step yet");
    core.take_fresh();
    core.on_stream_closed(Stream::Stdout, 5);
    assert!(core.deferred() && !core.stdout_closed);
    core.on_exited(ChildExit::Code(0), 5, false);
    assert!(core.exit.is_none());
    assert_eq!(said(&core.take_fresh()), "");

    all_written(&mut core);
    core.resume_output();
    core.on_stream_closed(Stream::Stdout, 6);
    core.on_exited(ChildExit::Code(0), 6, false);
    assert_eq!(said(&core.take_fresh()), "bye");
    assert!(core.stdout_closed && core.exit.is_some());
}

/// Why: a session saved by a build that opened conversations of any length
/// must stay readable (R-AE47K) yet send nothing that carries an ID past
/// the 128-byte bound (R-PS4ZX, R-A6JEC); prompts it held were accepted,
/// so the user must see which will not go, in the transcript every viewer
/// and a Restart carry, not silently lose them.
///
/// Specified: a ready core rebuilt from a checkpoint whose conversation ID
/// is 200 bytes, holding one prompt, holds none; its transcript has a
/// warning quoting that prompt and naming the bound; the change is due for
/// the next checkpoint; and a viewer's prompt is refused naming the bound.
#[test]
fn a_restored_conversation_past_the_id_bound_names_its_held_prompts_in_the_transcript() {
    let mut core = idle_with_history();
    let mut body = core.checkpoint_body();
    body.driver["session_id"] = serde_json::json!("x".repeat(200));
    body.driver["queued"] = serde_json::json!([{ "text": "still waiting", "attachments": [] }]);
    body.runtime.record.accept("still-waiting".into(), 0);
    let mut restored = from_checkpoint(body, core.offset());
    assert!(snapshot_queue(&restored).is_empty());
    let notes = warnings(&restored.transcript_events());
    assert!(
        notes
            .iter()
            .any(|text| text.contains("(\"still waiting\")") && text.contains("128 bytes")),
        "{notes:?}"
    );
    assert!(restored.dirty());
    let refused = restored
        .on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "more".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
            9,
        )
        .expect_err("refused");
    assert!(refused.contains("128 bytes"), "{refused}");
}

/// Why: a prompt held while the session opens can never be sent once the
/// session fails to open; left in the queue it would sit in every snapshot
/// for good, looking as if it were still on its way (R-6A50T).
///
/// Specified: a prompt sent while the session is starting is listed in the
/// snapshot; when opening the session fails, it leaves the list with a
/// warning that it was not delivered. The launch prompt never went
/// through that queue. Both must settle even if the agent stays alive.
#[test]
fn a_prompt_held_while_starting_is_dropped_with_a_warning_when_the_session_fails() {
    let mut core = core_with_initial_prompt(Some("launch".into()));
    // Exercise the shared loss path before any driver has echoed the launch prompt.
    core.plan.synthetic_prompt = true;
    let launch_id = core.record.initial_id();
    core.begin(1);
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "early".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        },
        2,
    )
    .expect("held while starting");
    assert_eq!(snapshot_queue(&core), ["early"]);
    for id in [launch_id.as_str(), "prompt-1"] {
        assert_eq!(core.record.get(id).unwrap().state, PromptState::Waiting);
    }
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"error\":{\"code\":-32603,\"message\":\"broken\"}}\n",
        3,
    );
    assert!(matches!(core.status().phase, DriverPhase::Failed(_)));
    for id in [launch_id.as_str(), "prompt-1"] {
        assert_eq!(core.record.get(id).unwrap().state, PromptState::Undelivered);
    }
    assert!(
        core.undelivered.0.iter().any(|p| p.prompt_id == launch_id
            && p.synthetic
            && p.text.as_deref() == Some("launch"))
    );
    assert!(
        core.undelivered
            .0
            .iter()
            .any(|p| p.prompt_id == "prompt-1" && !p.synthetic)
    );
    assert!(snapshot_queue(&core).is_empty());
    assert!(core.take_fresh().iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice { kind: NoticeKind::Warning, text }
            if text.contains("queued prompt was not delivered")
    )));
}

/// What a session's error quotes of a stderr line that was cut, and the
/// number of bytes the cut marker at its end says are missing.
fn quoted_and_cut(detail: &str) -> (&str, usize) {
    let quote = detail.find("fatal: ").expect("the line is quoted");
    let (kept, marker) = detail[quote..]
        .split_once(" … [")
        .expect("the quote ends in a marker");
    let cut = marker
        .strip_suffix(" bytes cut]")
        .expect("nothing follows the marker");
    (kept, cut.parse().expect("a number"))
}

/// Why: the newest stderr line is usually the error itself; an excerpt
/// that dropped it for being long would leave the user an error with no
/// cause (R-XSS0B).
///
/// Specified: a newest stderr line longer than the excerpt's budget is cut
/// to fit rather than left out, and one exactly the budget's length is
/// kept whole (the separator only comes between lines, so the first line
/// has the whole budget). The bytes quoted of a cut line and the number in
/// its marker add up to the line as it reads, also for one of bytes that
/// aren't text, which is longer once decoded than even a notice may be: it
/// is cut from the line itself, not from a copy already shortened.
#[test]
fn an_overlong_last_stderr_line_is_cut_into_the_excerpt() {
    let error_detail = |line: &[u8]| {
        let mut core = core();
        core.begin(1);
        let at = core.offset();
        core.on_output(at, Stream::Stderr, &[line, b"\n"].concat(), 2);
        core.on_exited(ChildExit::Code(1), 3, false);
        let status = DirectStatus {
            link: Link::Connected,
            core: Some(core.status()),
            refused_before: false,
        };
        match status.session_status() {
            SessionStatus::Error { detail, .. } => detail,
            other => panic!("expected an error, got {other:?}"),
        }
    };
    for rest in [
        vec![b'e'; EXCERPT_BYTES * 2],
        vec![b'e'; 3000],
        vec![0xff; 3000],
    ] {
        let line = [b"fatal: ".as_slice(), &rest].concat();
        let reads = String::from_utf8_lossy(&line);
        let detail = error_detail(&line);
        let (kept, cut) = quoted_and_cut(&detail);
        assert!(kept.len() > "fatal: ".len(), "{detail}");
        assert!(reads.starts_with(kept), "{detail}");
        assert_eq!(kept.len() + cut, reads.len(), "{detail}");
        let quote = &detail[detail.find("fatal: ").expect("the line is quoted")..];
        assert!(quote.len() <= EXCERPT_BYTES, "{detail}");
    }

    let exact = format!("fatal: {}", "x".repeat(EXCERPT_BYTES - "fatal: ".len()));
    assert_eq!(exact.len(), EXCERPT_BYTES);
    let detail = error_detail(exact.as_bytes());
    assert!(detail.ends_with(&exact), "{detail}");
}

/// Why: an agent can print its whole reason for failing as one very long
/// line. Farhelm dropped such a line without a word, so the session's error
/// quoted an older, unrelated line, or none (R-8SQ2T, R-XSS0B).
///
/// Specified: a 5 KiB stderr line followed by a short one, printed while the
/// agent starts, gives two notices in that order: the long line's beginning
/// marked as cut, then the short line whole. The error of the failed start
/// quotes both in that order, and its mark names no length. The same holds
/// when the long line arrives split over two records, where it still counts
/// as one line. A beginning of multi-byte text is never cut inside a
/// character. A 3 KiB line, which is a notice whole, is in the error with the
/// short line too, cut once, its mark naming what is left out. A line that
/// begins with 5 KiB of spaces is a blank line: it gives no notice, and the
/// error quotes the reason before it.
#[test]
fn a_stderr_line_past_the_line_bound_is_kept_as_its_marked_beginning() {
    let started = |records: &[&str]| {
        let mut core = core();
        core.begin(1);
        for record in records {
            let at = core.offset();
            core.on_output(at, Stream::Stderr, record.as_bytes(), 2);
        }
        let notices: Vec<String> = core
            .take_fresh()
            .into_iter()
            .filter_map(|event| match event {
                DirectAgentOutput::Notice {
                    kind: NoticeKind::CheckoutPrep,
                    text,
                } => Some(text),
                _ => None,
            })
            .collect();
        core.on_exited(ChildExit::Code(1), 3, false);
        let status = DirectStatus {
            link: Link::Connected,
            core: Some(core.status()),
            refused_before: false,
        };
        match status.session_status() {
            SessionStatus::Error { detail, .. } => (notices, detail),
            other => panic!("expected an error, got {other:?}"),
        }
    };

    let long = format!("fatal: {}", "e".repeat(5 * 1024));
    let whole = format!("{long}\nbye\n");
    let (first, second) = whole.split_at(4500);
    for records in [vec![whole.as_str()], vec![first, second]] {
        let (notices, detail) = started(&records);
        let [cut, short] = notices.as_slice() else {
            panic!("two lines, two notices: {notices:?}");
        };
        assert!(cut.starts_with("fatal: eeee"), "{cut}");
        assert!(cut.ends_with("e … [cut]"), "{cut}");
        assert_eq!(short, "bye");
        assert!(detail.ends_with(&format!(": {cut} | bye")), "{detail}");
        assert!(!detail.contains("bytes cut"), "{detail}");
    }

    let (notices, _) = started(&[&format!("{}\n", "é".repeat(3 * 1024))]);
    assert!(notices[0].ends_with("é … [cut]"), "{}", notices[0]);
    assert!(!notices[0].contains('\u{fffd}'), "{}", notices[0]);

    let line = format!("fatal: {}", "e".repeat(3 * 1024));
    let (notices, detail) = started(&[&format!("{line}\nbye\n")]);
    assert_eq!(notices, [line.clone(), "bye".to_owned()]);
    let quoted = detail.strip_suffix(" | bye").expect("the short line last");
    let (kept, cut) = quoted_and_cut(quoted);
    assert!(kept.starts_with("fatal: eeee"), "{detail}");
    assert_eq!(kept.len() + cut, line.len(), "{detail}");

    let (notices, detail) = started(&[&format!("the reason\n{}\n", " ".repeat(5 * 1024))]);
    assert_eq!(notices, ["the reason"]);
    assert!(detail.ends_with(": the reason"), "{detail}");
}

/// A failed Stop leaves the agent running. Only a committed Stop can
/// account for a signal delivered after the request finishes.
#[test]
fn only_a_committed_stop_suppresses_the_crash_notice() {
    for committed in [true, false] {
        let mut run = idle_with_history();
        run.on_output(run.offset(), Stream::Stderr, b"interrupted\n", 4);
        let offset = run.offset();
        let handle = serving(run);
        let guard = handle.begin_stop(|_| true).1.expect("running");
        if committed {
            guard.commit();
        } else {
            drop(guard);
        }
        assert!(
            on_event(
                &handle.shared,
                AgentEvent::Exited {
                    offset,
                    exit: ChildExit::Signal(15)
                },
                0
            )
            .is_none()
        );
        with_core(&handle, |core| {
            assert_eq!(core.transcript_events().iter().any(|event| matches!(event,
                DirectAgentOutput::Notice {kind: NoticeKind::Error, text} if text.contains("interrupted"))), !committed);
        });
    }
}

/// A fresh launch can already have a conversation to resume. Offer both
/// ways out, quoting only post-handshake output after the advice, and
/// don't repeat the failure when the agent finally exits.
#[test]
fn a_closed_ready_stream_reports_its_tail_only_once() {
    let mut run = core();
    run.begin(1);
    run.on_output(
        run.offset(),
        Stream::Stderr,
        b"startup banner\nstartup banner",
        1,
    );
    stdout(
        &mut run,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"sessionCapabilities\":{\"resume\":{}}}}}\n\
          {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        2,
    );
    assert_eq!(run.plan.conversation, None);
    assert_eq!(run.status().conversation.as_deref(), Some("s1"));
    run.on_output(run.offset(), Stream::Stderr, b"connection gone\nbye\n", 3);
    run.on_stream_closed(Stream::Stdout, 4);
    run.settle_closed_output(4 + CLOSED_OUTPUT_GRACE_MS);
    let detail = run.status().error.expect("closed stdout");
    let advice = "The agent stopped communicating while still running. Use Restart if it's available, or Replace to start over.";
    assert_eq!(
        detail,
        format!("{advice} Last error output: connection gone | bye")
    );
    assert_eq!(
        errors(&run.take_fresh()),
        [format!("{advice}\nconnection gone\nbye")]
    );
    run.on_exited(ChildExit::Code(2), 5 + CLOSED_OUTPUT_GRACE_MS, false);
    assert!(!run.take_fresh().iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice {
            kind: NoticeKind::Error,
            ..
        }
    )));
}

/// Check the error rows independently of startup rows quoting the same
/// stderr. Seeing a line somewhere doesn't prove the failure reported it.
fn errors(events: &[DirectAgentOutput]) -> Vec<&str> {
    events
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::Notice {
                kind: NoticeKind::Error,
                text,
            } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// A named create can fail before the agent confirms the conversation.
/// Restart is conditional, and the transcript already shows the output
/// that the session list has to include in its failure report.
#[test]
fn a_named_start_losing_stdout_does_not_repeat_startup_output() {
    let mut run = core();
    run.plan.conversation = Some("requested".into());
    run.begin(1);
    assert!(!run.plan.restart);
    assert_eq!(run.status().phase, DriverPhase::Starting);
    assert_eq!(run.status().conversation, None);
    run.on_output(run.offset(), Stream::Stderr, b"sign in first\n", 2);
    assert!(run.take_fresh().iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice { kind: NoticeKind::CheckoutPrep, text } if text == "sign in first"
    )));
    run.on_stream_closed(Stream::Stdout, 3);
    run.settle_closed_output(3 + CLOSED_OUTPUT_GRACE_MS);
    let advice = "The agent stopped communicating while still running. Use Restart if it's available, or Replace to start over.";
    assert_eq!(errors(&run.take_fresh()), [advice]);
    assert_eq!(
        run.status().error.unwrap(),
        format!("{advice} Last error output: sign in first")
    );
    assert_eq!(
        run.checkpoint_body().runtime.error.as_deref(),
        Some(CLOSED_OUTPUT_RUNNING)
    );
}

/// The status separator costs two bytes more than the transcript's.
/// At the bound, only the status must drop the older line (R-J2H06).
#[test]
fn the_excerpt_budget_includes_the_whole_separator() {
    let mut run = core();
    let last = "x".repeat(EXCERPT_BYTES - 2);
    run.stderr_tail = ["a".to_owned(), last.clone()].into();
    assert_eq!(run.stderr_excerpt("\n"), Some(format!("a\n{last}")));
    assert_eq!(run.stderr_excerpt(" | "), Some(last));
}

/// Once a session opens, only its own error output explains a crash.
/// The exit stays last even when the supervisor had to replay the run.
#[test]
fn a_ready_crash_quotes_only_post_handshake_output() {
    for (exit, stopped, existing, stderr, expected) in [
        (ChildExit::Code(2), false, false, true, true),
        (ChildExit::Signal(9), false, false, true, true),
        (ChildExit::Signal(15), true, false, true, false),
        (ChildExit::Code(0), false, false, true, false),
        (ChildExit::Code(1), false, true, true, false),
        (ChildExit::Code(1), false, false, false, false),
    ] {
        let mut core = core();
        core.begin(1);
        core.on_output(core.offset(), Stream::Stderr, b"checkout banner\n", 2);
        // Fill the assembly buffer without a newline. If startup
        // leaks across Ready, the next line loses the actual error.
        core.on_output(core.offset(), Stream::Stderr, &[b'x'; MAX_STDERR_LINE], 2);
        stdout(&mut core, OPENED, 3);
        assert_eq!(core.status().phase, DriverPhase::Ready);
        assert!(core.stderr_tail.is_empty());
        assert!(core.stderr.partial.is_empty());
        if stderr {
            core.on_output(core.offset(), Stream::Stderr, b"lost connection\n", 4);
        }
        let mut core = from_checkpoint(core.checkpoint_body(), core.offset());
        if existing {
            core.error = Some("already explained".into());
        }
        core.take_fresh();
        core.on_exited(exit, 5, stopped);
        let events = core.take_fresh();
        assert!(matches!(
            events.last(),
            Some(DirectAgentOutput::Exited { .. })
        ));
        let notes: Vec<_> = events
            .iter()
            .enumerate()
            .filter_map(|(i, event)| match event {
                DirectAgentOutput::Notice {
                    kind: NoticeKind::Error,
                    text,
                } if text.contains("lost connection") => Some((i, text)),
                _ => None,
            })
            .collect();
        assert_eq!(notes.len(), usize::from(expected), "{events:?}");
        if expected {
            assert_eq!(notes[0].0 + 2, events.len());
            assert!(!notes[0].1.contains("checkout banner"));
        }
    }
}

/// A noisy checkout can fail after forty lines. Show every line as it
/// arrives and never repeat them on failure or adoption.
#[test]
fn startup_output_continues_past_forty_lines() {
    let checkout_notices = |events: &[DirectAgentOutput]| -> Vec<String> {
        events
            .iter()
            .filter_map(|event| match event {
                DirectAgentOutput::Notice {
                    kind: NoticeKind::CheckoutPrep,
                    text,
                } => Some(text.clone()),
                _ => None,
            })
            .collect()
    };
    let failed_after = |lines: usize, readopt: bool| {
        let mut core = core();
        core.begin(1);
        for n in 1..=lines {
            let at = core.offset();
            core.on_output(at, Stream::Stderr, format!("line {n}\n").as_bytes(), 2);
        }
        let before = checkout_notices(&core.take_fresh());
        if readopt {
            core = from_checkpoint(core.checkpoint_body(), core.offset());
            assert_eq!(
                core.status().phase,
                DriverPhase::Starting,
                "the premise: re-adopted while starting"
            );
        }
        assert_eq!(
            before,
            (1..=lines).map(|n| format!("line {n}")).collect::<Vec<_>>(),
            "all lines show while starting"
        );
        core.on_exited(ChildExit::Code(1), 3, false);
        assert!(
            matches!(core.status().phase, DriverPhase::Failed(_)),
            "the premise: the start failed: {:?}",
            core.status().phase
        );
        let fresh = core.take_fresh();
        let failed_at = fresh
            .iter()
            .position(|event| {
                *event
                    == DirectAgentOutput::PhaseChanged {
                        phase: DirectAgentPhase::Failed,
                    }
            })
            .expect("the move to failed is told");
        let added = checkout_notices(&fresh);
        assert_eq!(
            checkout_notices(&fresh[failed_at..]),
            added,
            "every added notice follows the move to failed"
        );
        let kept = checkout_notices(&core.transcript_events());
        assert_eq!(kept[before.len()..], added, "the transcript keeps them too");
        let mut again = from_checkpoint(core.checkpoint_body(), core.offset());
        assert!(
            matches!(again.status().phase, DriverPhase::Failed(_)),
            "the premise: re-adopted after the start failed"
        );
        assert!(
            checkout_notices(&again.take_fresh()).is_empty(),
            "a re-adopted failed run adds nothing"
        );
        assert_eq!(checkout_notices(&again.transcript_events()), kept);
        added
    };

    for readopt in [false, true] {
        assert!(failed_after(47, readopt).is_empty());
        assert!(failed_after(40, readopt).is_empty());
    }
}

/// Why: gate review of PR 3: a `session/load` replay replaces the
/// transcript (the carried one is set aside, the agent's replay takes its
/// place, and a failed load puts the carried one back). A viewer that
/// attached before it holds the old transcript, which the live events
/// alone cannot turn into the new one, so it must attach again, as after a
/// re-adoption.
///
/// Specified: once the driver starts a replay, bringing viewers up to date
/// ends every attached receiver instead of publishing to it, a viewer
/// attaching afterwards is served normally, and the replay finishing does
/// not end that viewer again.
#[test]
fn a_transcript_replay_ends_the_viewers_attached_before_it() {
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded: false,
            conversation: Some("c-1".to_string()),
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    );
    core.begin(1);
    let (viewers, _) = broadcast::channel(VIEWER_BACKLOG);
    let mut state = SharedState {
        core: Some(core),
        viewers,
        install: CoreInstall::default(),
        closed: false,
        stopping: false,
        user_ended: false,
        checkpoint_stored: false,
        host: None,
        child: None,
        continues_none: false,
        recovery: Recovery::default(),
        followed: true,
        replaced_launch: false,
        dropped_config_overrides: None,
        last_named: LastConversation::default(),
        unread: false,
        dropped_stderr_tail: None,
    };
    sync_viewers(&mut state);
    let mut before = state.viewers.subscribe();
    let core = state.core.as_mut().expect("core");
    stdout(
        core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
        2,
    );
    sync_viewers(&mut state);
    assert!(matches!(
        before.try_recv(),
        Err(broadcast::error::TryRecvError::Closed)
    ));
    let mut after = state.viewers.subscribe();
    let core = state.core.as_mut().expect("core");
    stdout(
        core,
        b"{\"jsonrpc\":\"2.0\",\"method\":\"session/update\",\"params\":{\"sessionId\":\"c-1\",\"update\":{\"sessionUpdate\":\"agent_message_chunk\",\"content\":{\"type\":\"text\",\"text\":\"earlier\"}}}}\n",
        3,
    );
    sync_viewers(&mut state);
    assert!(
        after.try_recv().is_ok(),
        "a viewer attached after it is served"
    );

    // The load's answer (request 1) finishes the replay. It only drops the
    // carried transcript set aside at the start, which no viewer was shown,
    // so the viewer attached during the replay keeps its receiver.
    let core = state.core.as_mut().expect("core");
    stdout(core, b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n", 4);
    assert_eq!(core.status().phase, DriverPhase::Ready);
    sync_viewers(&mut state);
    loop {
        match after.try_recv() {
            Ok(_) => continue,
            Err(broadcast::error::TryRecvError::Empty) => break,
            Err(other) => panic!("a finished replay ended the viewer: {other:?}"),
        }
    }
}

/// Why: a Restart that cannot continue its conversation must fail rather
/// than start a new one (R-75ND8), and must not take the conversation's
/// visible history with it: the user still needs the earlier transcript,
/// and a failed `session/load` has already set it aside for a replay that
/// never came. The status must read as a failed start, so the session list
/// says the Restart did not resume.
///
/// Specified: a Restart's core carrying a transcript, whose agent advertises
/// only load and fails it, ends with the carried events in its transcript
/// (in order, ahead of the error notice), a `Failed` phase whose error says
/// Replace starts the session over, the session status Error with that
/// error, and no conversation reported for capture.
#[test]
fn a_restart_that_cannot_continue_keeps_its_carried_transcript() {
    let carried = vec![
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
            text: "earlier reply".to_string(),
            observed_at_ms: None,
        },
    ];
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded: false,
            conversation: Some("c-1".to_string()),
            restart: true,
            ..fixture_plan()
        },
        protocol,
        driver,
        carried.clone(),
    );
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
        2,
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-32000,\"message\":\"no such conversation\"}}\n",
        3,
    );
    let events = core.transcript_events();
    assert_eq!(
        events[..2],
        carried[..],
        "the carried transcript is back first"
    );
    let error = match events.last() {
        Some(DirectAgentOutput::Notice {
            kind: NoticeKind::Error,
            text,
        }) => text.clone(),
        other => panic!("the transcript ends with the error: {other:?}"),
    };
    assert!(error.contains("Replace starts the session over"), "{error}");
    let status = core.status();
    assert_eq!(status.phase, DriverPhase::Failed(error.clone()));
    assert!(status.conversation.is_none());
    assert_eq!(
        DirectStatus {
            link: Link::Connected,
            core: Some(status),
            refused_before: false
        }
        .session_status(),
        SessionStatus::Error {
            detail: error,
            failed_run: None,
            agent_ended: false,
        }
    );
}

/// Why: a failed Restart leaves its agent running, so the user's Stop, or
/// the agent dying later, ends that process after the run already failed.
/// The session list's Error is the first place the user looks for the
/// conversation's ID, which R-A6JEC says the failed Restart's error gives;
/// the exit once replaced that error with "the agent ended before its
/// session opened", which loses the ID and is false, since the run refused
/// to open a session rather than never getting to.
///
/// Specified: a Restart's core whose agent advertises neither resume nor
/// load fails with an error naming the conversation; after the agent's
/// process then exits, whether hung up by a signal or exiting with a code,
/// the listed status is still Error with exactly that error, and now says
/// the agent ended, which it did not while the agent still ran.
#[test]
fn a_failed_restarts_error_outlives_its_agents_exit() {
    for exit in [ChildExit::Signal(1), ChildExit::Code(1)] {
        let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
        let mut core = Core::fresh(
            LaunchPlan {
                initial_prompt: None,
                model: None,
                effort: None,
                guarded: false,
                conversation: Some("c-1".to_string()),
                restart: true,
                ..fixture_plan()
            },
            protocol,
            driver,
            Vec::new(),
        );
        core.begin(1);
        stdout(
            &mut core,
            b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n",
            2,
        );
        let listed = |core: &Core| {
            DirectStatus {
                link: Link::Connected,
                core: Some(core.status()),
                refused_before: false,
            }
            .session_status()
        };
        let failed = match listed(&core) {
            SessionStatus::Error { detail, .. } => detail,
            other => panic!("the premise: the Restart failed, got {other:?}"),
        };
        assert!(
            failed.starts_with("Restart could not continue conversation c-1:"),
            "the premise: the error names the conversation: {failed}"
        );
        assert!(core.exit.is_none(), "the premise: the agent still runs");

        assert!(
            matches!(
                listed(&core),
                SessionStatus::Error {
                    agent_ended: false,
                    ..
                }
            ),
            "the premise: the listing does not yet say the agent ended"
        );

        core.on_exited(exit, 3, false);
        assert_eq!(
            listed(&core),
            SessionStatus::Error {
                detail: failed,
                failed_run: None,
                agent_ended: true,
            },
            "after {exit:?}"
        );
    }
}

/// A Restart's core that carried `carried` and whose `session/load` is still
/// out, so that transcript is set aside, which is asserted.
fn loading_core(carried: &[DirectAgentOutput]) -> Core {
    let mut core = continuing_core(carried, false);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
        2,
    );
    assert!(core.set_aside.is_some());
    core
}

/// Leave initialize outstanding so the test can choose resume or load,
/// or let the agent die before either request.
fn continuing_core(carried: &[DirectAgentOutput], guarded: bool) -> Core {
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded,
            conversation: Some("c-1".to_string()),
            restart: true,
            ..fixture_plan()
        },
        protocol,
        driver,
        carried.to_vec(),
    );
    core.begin(1);
    core
}

/// Give the load some history distinguishable from the transcript it
/// set aside. Only a successful replay may keep this reply.
fn replay_reply(core: &mut Core, text: &str) {
    assert!(core.set_aside.is_some());
    let reply = agent_line(serde_json::json!({
        "jsonrpc": "2.0", "method": "session/update",
        "params": {"sessionId": "c-1", "update": {
            "sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": text}
        }}
    }));
    stdout(core, &reply, 3);
    assert_eq!(said(&core.transcript_events()), text);
}

/// Once the failed run restores its history, it looks much like an
/// ordinary run. A second failure must still leave both warnings for
/// the successful replay, without moving any older ones or leaking a
/// partial reply. Exercise both the live and restored failed state.
#[test]
fn failed_continuations_keep_warnings_until_ready() {
    for exit in [false, true] {
        let history = interrupted_history();
        let mut core = loading_core(&history);
        replay_reply(&mut core, "partial");
        core.notice(NoticeKind::Warning, "during reload".into());
        let interrupt = |core: &mut Core| {
            if exit {
                core.on_exited(ChildExit::Code(1), 4, false);
            } else {
                stdout(core, OPEN_FAILED, 4);
                assert!(matches!(core.driver.phase(), DriverPhase::Failed(_)));
            }
        };
        interrupt(&mut core);
        let run = core.carried_run();
        assert!(run.transcript.starts_with(&history[..3]));
        assert!(said(&run.transcript).is_empty());
        assert_eq!(warnings(&run.transcript), ["an earlier run's warning"]);
        assert_eq!(
            warnings(&run.warnings),
            ["a prompt was not delivered", "during reload"]
        );
        let mut second = loading_core(&[history[..3].to_vec(), run.warnings.clone()].concat());
        interrupt(&mut second);
        let saved = from_checkpoint(second.checkpoint_body(), second.offset());
        assert_eq!(saved.carried_run().warnings, run.warnings);
        let loaded = restart_from(saved.carried_run());
        assert_eq!(
            warnings(&loaded.transcript_events()),
            warnings(&run.warnings)
        );
        assert!(loaded.carried_run().warnings.is_empty());
        assert_eq!(
            warnings(&loaded.carried_run().transcript),
            warnings(&run.warnings)
        );
    }
}

/// Resume and load each follow initialize as request 1 in these runs.
const OPEN_FAILED: &[u8] =
    b"{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-1,\"message\":\"failed\"}}\n";

/// A failed resume without a load never sets the transcript aside.
/// Even then, a later load would erase the warning if Restart left
/// it in that history.
#[test]
fn a_failed_resume_keeps_its_warning_without_a_load() {
    let mut core = continuing_core(&interrupted_history(), false);
    stdout(&mut core, b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"sessionCapabilities\":{\"resume\":{}}}}}\n", 2);
    stdout(&mut core, OPEN_FAILED, 3);
    assert!(matches!(core.driver.phase(), DriverPhase::Failed(_)));
    assert!(core.set_aside.is_none());
    let restored = from_checkpoint(core.checkpoint_body(), core.offset());
    let run = restored.carried_run();
    assert_eq!(warnings(&run.transcript), ["an earlier run's warning"]);
    assert_eq!(warnings(&run.warnings), ["a prompt was not delivered"]);
    assert_eq!(
        warnings(&restart_from(run).transcript_events()),
        ["a prompt was not delivered"]
    );
}

/// If Guarded fails after a successful load, its replay is history
/// and only the warning goes below the next separator. A later clear
/// that can't apply Guarded leaves the warning in the transcript, even
/// when an older supervisor already switched and the run fails. Some
/// checkpoints lack the conversation counter, so the ID must suffice.
#[test]
fn only_the_initial_setup_carries_warnings_after_failure() {
    let mut core = continuing_core(&interrupted_history(), true);
    stdout(&mut core, b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n", 2);
    assert!(core.set_aside.is_some());
    let mut failed = from_checkpoint(core.checkpoint_body(), core.offset());
    replay_reply(&mut failed, "earlier reply");
    stdout(&mut failed, &unguardable_load(), 4);
    assert!(matches!(failed.driver.phase(), DriverPhase::Failed(_)));
    assert!(failed.set_aside.is_none());
    let run = failed.carried_run();
    assert_eq!(said(&run.transcript), "earlier reply");
    assert!(warnings(&run.transcript).is_empty());
    assert!(said(&run.warnings).is_empty());
    assert_eq!(warnings(&run.warnings), ["a prompt was not delivered"]);
    stdout(
        &mut core,
        &agent_line(serde_json::json!({
            "jsonrpc":"2.0", "id":1, "result":{"configOptions":[
                {"id":"mode","name":"Mode","type":"select","currentValue":"auto",
                 "options":[{"value":"auto","name":"Auto"}]}
            ]}
        })),
        3,
    );
    assert_eq!(core.driver.phase(), DriverPhase::Ready);
    core.on_input(DirectAgentInput::NewConversation, 4).unwrap();
    stdout(
        &mut core,
        &agent_line(serde_json::json!({
            "jsonrpc":"2.0", "id":2, "result":{"sessionId":"s2","configOptions":[bypass_only()]}
        })),
        5,
    );
    assert_eq!(core.driver.phase(), DriverPhase::Ready);
    let dropped = core.carried_run();
    assert_eq!(dropped.conversation.as_deref(), Some("c-1"));
    assert!(dropped.warnings.is_empty());
    assert!(
        warnings(&dropped.transcript)
            .iter()
            .any(|s| s.contains("not cleared"))
    );

    // Only an older writer could have left the original conversation
    // before Guarded was confirmed. Give that run a continuation as
    // its launch too. Take back the golden's prompt because any
    // undelivered prompt would itself carry the warnings on Restart.
    let mut switched = from_checkpoint_blob(&golden_blob(19, "clear-configuring"), 0);
    switched.plan.conversation = Some("conv-1".into());
    switched.plan.restart = true;
    switched.plan.initial_prompt = None;
    switched.on_input(take_back("prompt-1"), 1_020).unwrap();
    assert!(snapshot_queue(&switched).is_empty());
    assert_eq!(switched.status().conversation.as_deref(), Some("conv-2"));
    let (_, bytes) = switched.next_unsent().expect("the outstanding mode change");
    let request: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(request["params"]["configId"], "mode");
    all_written(&mut switched);
    stdout(
        &mut switched,
        &agent_line(serde_json::json!({
            "jsonrpc":"2.0", "id":request["id"], "result":{"configOptions":[bypass_only()]}
        })),
        1_021,
    );
    assert!(matches!(switched.driver.phase(), DriverPhase::Failed(_)));
    switched.notice(NoticeKind::Warning, "after clear".into());
    let legacy = checkpoint::tests::before_prompt_record(switched.checkpoint_body(), 9);
    for run in [
        switched.carried_run(),
        from_checkpoint_blob(&legacy, switched.offset()).carried_run(),
    ] {
        assert_eq!(run.conversation.as_deref(), Some("conv-2"));
        assert!(run.warnings.is_empty());
        assert!(warnings(&run.transcript).contains(&"after clear".to_owned()));
    }
}

/// Why: as above (R-A6JEC), when the replay never finishes rather than
/// failing: an agent that dies on the conversation it is loading (a
/// damaged one that crashes its load, say), or output lost mid-replay,
/// must not take the carried history with it, or the failed Restart shows
/// an empty session.
///
/// Specified: a Restart's core carrying a transcript, whose `session/load`
/// is still out when its output gaps or its agent exits, gets the carried
/// events back ahead of the failure. The same holds when the load answers
/// successfully but gives an unreadable conversation ID. The replay cannot
/// replace the transcript until the driver accepts the answer.
#[test]
fn a_load_cut_short_keeps_the_carried_transcript() {
    let carried = vec![DirectAgentOutput::UserPrompt {
        synthetic: false,
        text: "earlier prompt".to_string(),
        attachments: Vec::new(),
        recordings: Vec::new(),
        prompt_id: None,
    }];
    let mut gapped = loading_core(&carried);
    let at = gapped.offset();
    gapped.on_gap(at, at + 10, 3);
    let mut exited = loading_core(&carried);
    exited.on_exited(ChildExit::Code(1), 3, false);
    let mut unreadable = loading_core(&carried);
    stdout(
        &mut unreadable,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":42}}\n",
        3,
    );
    assert!(matches!(
        unreadable.status().phase,
        DriverPhase::Failed(detail) if detail.contains("unreadable conversation ID")
    ));
    for (name, core) in [("gap", gapped), ("exit", exited), ("bad ID", unreadable)] {
        assert!(
            core.transcript_events().starts_with(&carried),
            "{name}: {:?}",
            core.transcript_events()
        );
        assert!(
            matches!(
                DirectStatus {
                    link: Link::Connected,
                    core: Some(core.status()),
                    refused_before: false
                }
                .session_status(),
                SessionStatus::Error { .. }
            ),
            "{name}"
        );
    }
}

/// A reconnect can restore a checkpoint taken in the middle of a load.
/// Its warnings about missing input must survive a failed load as well
/// as the older warnings in the transcript being put back.
#[test]
fn a_failed_load_keeps_warnings_from_the_replay() {
    let history = interrupted_history();
    let mut old = loading_core(&history);
    let mut restored = from_checkpoint(old.checkpoint_body(), old.offset());
    assert!(restored.set_aside.is_some());
    old.on_input(identified("late"), 4).unwrap();
    restored.warn_about_lost_input(&old);
    let warned = warnings(&restored.transcript_events());
    assert_eq!(warned.len(), 1);
    assert!(warned[0].contains("go"));
    restored.on_exited(ChildExit::Code(1), 5, false);
    let events = restored.transcript_events();
    assert!(events.starts_with(&history));
    assert_eq!(warnings(&events[history.len()..]), warned);
    assert_eq!(restored.undelivered.0[0].prompt_id, "late");
}

/// The separator distinguishes an earlier run's warning, which a
/// successful load replaces, from the warning this run must repeat.
fn interrupted_history() -> [DirectAgentOutput; 4] {
    let notice = |kind, text: &str| DirectAgentOutput::Notice {
        kind,
        text: text.to_string(),
    };
    [
        DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "earlier prompt".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        },
        notice(NoticeKind::Warning, "an earlier run's warning"),
        notice(NoticeKind::Info, RESTART_SEPARATOR),
        notice(NoticeKind::Warning, "a prompt was not delivered"),
    ]
}

/// Why: a Restart pressed while the agent reloads its conversation ends that
/// load, and the transcript set aside for it is the only copy of the history
/// (R-A6JEC). Carrying the few events replayed so far loses the rest for
/// good. The run's own warnings are for the user of the next run: above its
/// separator, the next load would drop them unread (R-TK73X, R-ACCKR).
///
/// Specified: a core whose `session/load` has replayed one message gives the
/// whole carried history, an earlier run's warning and the old separator
/// included, and nothing of the replay. Its warnings come apart from that,
/// each once: the one from before the load, then the one given during it.
/// With only a warning set aside, it gives that warning and no transcript,
/// which still counts as something to keep.
#[test]
fn a_restart_during_a_load_carries_the_history_set_aside() {
    let [earlier, old_warning, separator, warned] = interrupted_history();
    let history = [earlier, old_warning, separator];
    let mut core = loading_core(&[&history[..], std::slice::from_ref(&warned)].concat());
    replay_reply(&mut core, "replayed");
    core.notice(NoticeKind::Warning, "given during the load".to_string());
    let during = DirectAgentOutput::Notice {
        kind: NoticeKind::Warning,
        text: "given during the load".to_string(),
    };
    let run = core.carried_run();
    assert_eq!(run.transcript, history);
    assert_eq!(run.warnings, [warned.clone(), during.clone()]);

    // If a clear wins before the close, only this decision-time history
    // survives. Neither warning may be lost with the partial reply.
    let decision = core.restart_decision();
    assert_eq!(
        decision.transcript,
        [history.to_vec(), vec![warned.clone(), during]].concat()
    );

    let run = loading_core(std::slice::from_ref(&warned)).carried_run();
    assert!(run.has_history(), "the only copy of the warning");
    assert_eq!((run.transcript, run.warnings), (Vec::new(), vec![warned]));
}

/// Why: R-20EX4. A run's checkout notices say how its start is going, and
/// a viewer shows them until the agent is ready, or for good if the start
/// fails. A Restart that can only load the conversation replaces the
/// transcript with the agent's replay while it still starts, so without
/// care a viewer attaching then, or one looking at a start that fails
/// after the load, would lose them: gate review of the
/// `acp-agent-ready-cue` plan's PR 3.
///
/// Specified: a Restart's core carrying an earlier run's checkout notice, a
/// prompt and the Restart separator, with a checkout notice of its own
/// printed before the agent answered, holds only its own notice while the
/// load replays (and the carried events set aside, notice included); the
/// replay follows that notice. A load that completes keeps it ahead of the
/// replay once ready; one whose Guarded setup then fails keeps it too, the
/// run reading as failed.
#[test]
fn a_load_keeps_the_runs_own_checkout_notices_ahead_of_its_replay() {
    let notice = |text: &str| DirectAgentOutput::Notice {
        kind: NoticeKind::CheckoutPrep,
        text: text.to_string(),
    };
    let carried = vec![
        notice("cloning the first time"),
        DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "earlier prompt".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        },
        DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: RESTART_SEPARATOR.to_string(),
        },
    ];
    let loading = |guarded: bool| {
        let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
        let mut core = Core::fresh(
            LaunchPlan {
                initial_prompt: None,
                model: None,
                effort: None,
                guarded,
                conversation: Some("c-1".to_string()),
                restart: true,
                ..fixture_plan()
            },
            protocol,
            driver,
            carried.clone(),
        );
        core.begin(1);
        let at = core.offset();
        core.on_output(at, Stream::Stderr, b"updating the checkout\n", 2);
        stdout(
            &mut core,
            b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
            3,
        );
        assert_eq!(
            core.transcript_events(),
            vec![notice("updating the checkout")],
            "while the load replays, only this run's notice"
        );
        let set_aside: Vec<DirectAgentOutput> = core
            .set_aside
            .as_ref()
            .expect("the carried transcript is set aside")
            .events()
            .cloned()
            .collect();
        assert!(
            set_aside.starts_with(&carried)
                && set_aside.ends_with(&[notice("updating the checkout")]),
            "the set-aside transcript is whole: {set_aside:?}"
        );
        stdout(
            &mut core,
            b"{\"jsonrpc\":\"2.0\",\"method\":\"session/update\",\"params\":{\"sessionId\":\"c-1\",\"update\":{\"sessionUpdate\":\"agent_message_chunk\",\"content\":{\"type\":\"text\",\"text\":\"earlier reply\"}}}}\n",
            4,
        );
        core
    };
    let mut loaded = loading(false);
    let replayed = vec![
        notice("updating the checkout"),
        DirectAgentOutput::AssistantTextDelta {
            item_id: format!(
                "i0123456789abcdef-{}",
                2 * crate::direct_agent::transcript::TRANSCRIPT_EVENTS as u64 + loaded.offset()
            ),
            revision: 1,
            replace: false,
            text: "earlier reply".to_string(),
            observed_at_ms: None,
        },
    ];
    stdout(
        &mut loaded,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n",
        5,
    );
    assert_eq!(loaded.status().phase, DriverPhase::Ready);
    assert!(
        loaded.transcript_events().starts_with(&replayed),
        "{:?}",
        loaded.transcript_events()
    );

    let mut failed = loading(true);
    stdout(&mut failed, &unguardable_load(), 5);
    assert!(
        matches!(failed.status().phase, DriverPhase::Failed(_)),
        "the premise: Guarded could not be applied: {:?}",
        failed.status().phase
    );
    assert!(
        failed.transcript_events().starts_with(&replayed),
        "{:?}",
        failed.transcript_events()
    );
}

/// Why: R-ACCKR, R-BQ832. A Restart names each prompt the old run still
/// held in a warning, the only word the user gets that those prompts were
/// dropped. A run that continues its conversation by `session/load`
/// replaces the carried transcript with the agent's replay, so without
/// care the warning went with it, and the prompts vanished unnamed (review
/// of the `acp-supervisor-prompt-queue` plan's PR 2).
///
/// The warning must also come before the first prompt the new run sends:
/// a prompt typed while the restarted agent starts is held, and the step
/// that ends the load sends it, so a warning issued after that step's
/// events would land inside the new run's first turn (second review of the
/// same PR).
///
/// Specified: a Restart's core carrying an earlier prompt, the Restart
/// separator and a warning naming a dropped prompt, whose load replays a
/// reply, takes a prompt typed meanwhile and holds it, and then completes,
/// is ready with a transcript that holds the replay, then that warning,
/// once, then the typed prompt's `UserPrompt`; the earlier prompt is not in
/// it.
#[test]
fn a_load_issues_the_restarts_warnings_again_after_its_replay() {
    let earlier = DirectAgentOutput::UserPrompt {
        synthetic: false,
        text: "earlier prompt".to_string(),
        attachments: Vec::new(),
        recordings: Vec::new(),
        prompt_id: None,
    };
    let warning = DirectAgentOutput::Notice {
        kind: NoticeKind::Warning,
        text: "A queued prompt was not delivered (\"later\"): the agent was restarted".to_string(),
    };
    let carried = vec![
        earlier.clone(),
        DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: RESTART_SEPARATOR.to_string(),
        },
        warning.clone(),
    ];
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded: false,
            conversation: Some("c-1".to_string()),
            restart: true,
            ..fixture_plan()
        },
        protocol,
        driver,
        carried.clone(),
    );
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
        2,
    );
    assert!(
        !core.transcript_events().contains(&warning),
        "the premise: the load set the carried transcript aside, warning included"
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"method\":\"session/update\",\"params\":{\"sessionId\":\"c-1\",\"update\":{\"sessionUpdate\":\"agent_message_chunk\",\"content\":{\"type\":\"text\",\"text\":\"earlier reply\"}}}}\n",
        3,
    );
    let reply_end = core.offset();
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "typed meanwhile".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        },
        3,
    )
    .expect("held while the agent starts");
    assert_eq!(
        core.driver
            .queued_prompts()
            .iter()
            .map(|prompt| prompt.text.as_str())
            .collect::<Vec<_>>(),
        ["typed meanwhile"],
        "the premise: the prompt waits for the load"
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n",
        4,
    );
    assert_eq!(core.status().phase, DriverPhase::Ready);
    let events = core.transcript_events();
    let reply = DirectAgentOutput::AssistantTextDelta {
        item_id: format!(
            "i0123456789abcdef-{}",
            2 * crate::direct_agent::transcript::TRANSCRIPT_EVENTS as u64 + reply_end
        ),
        revision: 1,
        replace: false,
        text: "earlier reply".to_string(),
        observed_at_ms: None,
    };
    let typed = DirectAgentOutput::UserPrompt {
        synthetic: false,
        text: "typed meanwhile".to_string(),
        attachments: Vec::new(),
        recordings: Vec::new(),
        prompt_id: Some("prompt-1".to_string()),
    };
    let find = |wanted: &DirectAgentOutput| {
        events
            .iter()
            .position(|event| event == wanted)
            .unwrap_or_else(|| panic!("{wanted:?} is in the transcript: {events:?}"))
    };
    let (replayed, warned, sent) = (find(&reply), find(&warning), find(&typed));
    assert!(
        replayed < warned && warned < sent,
        "the replay, then the warning, then the new run's first prompt: {events:?}"
    );
    assert_eq!(
        events.iter().filter(|event| **event == warning).count(),
        1,
        "{events:?}"
    );
    assert!(!events.contains(&earlier), "{events:?}");
}

/// A replay can exceed the snapshot budget while still fitting in the
/// transcript. In that case keep the startup notice on failure. A longer
/// replay can evict it even during startup, including across adoption.
#[test]
fn a_long_replay_keeps_the_runs_startup_notices_in_a_failed_snapshot() {
    use crate::direct_agent::transcript::encoded_len;
    use farhelm_proto::direct_agent::{DIRECT_AGENT_MAX_OUTPUT_MESSAGE, DirectAgentPhase};

    let notice = DirectAgentOutput::Notice {
        kind: NoticeKind::CheckoutPrep,
        text: "updating the checkout".to_string(),
    };
    // Each chunk is too long to merge with the next (MAX_EVENT_BYTES), so
    // the replay is that many events, numbered to tell oldest from newest.
    let chunks = 14;
    let chunk = |n: usize| format!("{n:04}{}", "x".repeat(100_000));
    let replaying = |guarded: bool, readopt: bool, chunks: usize| {
        let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
        let mut core = Core::fresh(
            LaunchPlan {
                initial_prompt: None,
                model: None,
                effort: None,
                guarded,
                conversation: Some("c-1".to_string()),
                restart: true,
                ..fixture_plan()
            },
            protocol,
            driver,
            vec![DirectAgentOutput::Notice {
                kind: NoticeKind::Info,
                text: RESTART_SEPARATOR.to_string(),
            }],
        );
        core.begin(1);
        let at = core.offset();
        core.on_output(at, Stream::Stderr, b"updating the checkout\n", 2);
        stdout(
            &mut core,
            b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
            3,
        );
        assert_eq!(
            core.transcript_events(),
            vec![notice.clone()],
            "the premise: the load replaces the transcript, this run's notice first"
        );
        for n in 0..chunks {
            let update = serde_json::json!({
                "jsonrpc": "2.0", "method": "session/update",
                "params": { "sessionId": "c-1", "update": {
                    "sessionUpdate": "agent_message_chunk",
                    "content": { "type": "text", "text": chunk(n) } } }
            });
            let mut line = serde_json::to_vec(&update).expect("encodes");
            line.push(b'\n');
            stdout(&mut core, &line, 4 + n as u64);
            if readopt && n == chunks / 2 {
                core = from_checkpoint(core.checkpoint_body(), core.offset());
                assert_eq!(
                    core.status().phase,
                    DriverPhase::Starting,
                    "the premise: re-adopted while the load replays"
                );
            }
        }
        core
    };
    let replayed = |event: &DirectAgentOutput| match event {
        DirectAgentOutput::AssistantTextDelta { text, .. } => text[..4].parse::<usize>().ok(),
        _ => None,
    };

    for readopt in [false, true] {
        let mut overflow = replaying(true, readopt, 24);
        assert!(overflow.transcript.omitted);
        assert!(!overflow.transcript_events().contains(&notice));
        stdout(&mut overflow, &unguardable_load(), 100);
        let DirectAgentOutput::Snapshot(trimmed) = overflow.snapshot() else {
            panic!("snapshot")
        };
        assert_eq!(trimmed.phase, DirectAgentPhase::Failed);
        assert!(trimmed.earlier_omitted);
        assert!(!trimmed.transcript.contains(&notice));
        let mut failed = replaying(true, readopt, chunks);
        stdout(&mut failed, &unguardable_load(), 100);
        assert!(
            matches!(failed.status().phase, DriverPhase::Failed(_)),
            "the premise: Guarded could not be applied: {:?}",
            failed.status().phase
        );
        let kept = failed.transcript_events();
        assert_eq!(kept.first(), Some(&notice), "the trim kept the notice");
        assert!(
            kept.get(1).and_then(replayed) == Some(0),
            "the premise: the whole replay fits the transcript: {:?}",
            kept.get(1)
        );
        let snapshot = failed.snapshot();
        assert!(
            encoded_len(&snapshot) <= DIRECT_AGENT_MAX_OUTPUT_MESSAGE,
            "the snapshot fits the stream"
        );
        let DirectAgentOutput::Snapshot(snapshot) = snapshot else {
            panic!("a snapshot");
        };
        assert_eq!(snapshot.phase, DirectAgentPhase::Failed);
        assert!(snapshot.earlier_omitted, "the dropped replay is flagged");
        assert_eq!(snapshot.transcript.first(), Some(&notice));
        assert_eq!(
            snapshot.transcript.iter().rev().find_map(replayed),
            Some(chunks - 1),
            "the newest replay follows the notice"
        );
        assert!(
            matches!(
                snapshot.transcript.last(),
                Some(DirectAgentOutput::Notice {
                    kind: NoticeKind::Error,
                    ..
                })
            ),
            "the failure's own notice comes last: {:?}",
            snapshot.transcript.last()
        );
        assert!(
            snapshot.transcript.len() > 2 && snapshot.transcript.len() < kept.len(),
            "the snapshot holds the newest replay that fits, not all of it: {}",
            snapshot.transcript.len()
        );
    }

    let mut loaded = replaying(false, false, chunks);
    stdout(
        &mut loaded,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n",
        100,
    );
    assert_eq!(loaded.status().phase, DriverPhase::Ready, "the premise");
    let DirectAgentOutput::Snapshot(ready) = loaded.snapshot() else {
        panic!("a snapshot");
    };
    assert_ne!(
        ready.transcript.first(),
        Some(&notice),
        "once ready, no notice is put ahead"
    );
}

/// Why: R-20EX4. Startup output can still come while a `session/load`
/// replays, since the agent is starting until the load returns. Written only
/// into the replacement transcript, it went with the replay when a failed
/// load put the carried transcript back: a viewer that had seen the notice
/// lost it on its next attach, and one attaching after the failure never saw
/// it, though a failed start is when the notices matter most (round-2 review
/// of the `acp-agent-ready-cue` plan's PR 3).
///
/// Specified: a Restart's core whose `session/load` is out (the carried
/// transcript set aside) gets a checkout notice on stderr; viewers get that
/// notice once, live; the load then fails, and the snapshot's transcript
/// starts with the carried history followed by that notice, which it holds
/// once.
#[test]
fn a_checkout_notice_during_a_load_survives_the_load_failing() {
    let notice = DirectAgentOutput::Notice {
        kind: NoticeKind::CheckoutPrep,
        text: "post-clone command done".to_string(),
    };
    let carried = vec![
        DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "earlier prompt".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        },
        DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: RESTART_SEPARATOR.to_string(),
        },
    ];
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded: false,
            conversation: Some("c-1".to_string()),
            restart: true,
            ..fixture_plan()
        },
        protocol,
        driver,
        carried.clone(),
    );
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
        2,
    );
    assert!(
        core.set_aside.is_some(),
        "the premise: the load is out, the carried transcript set aside"
    );
    core.take_fresh();
    let at = core.offset();
    core.on_output(at, Stream::Stderr, b"post-clone command done\n", 3);
    assert_eq!(
        core.take_fresh()
            .into_iter()
            .filter(|event| *event == notice)
            .count(),
        1,
        "viewers get the notice once"
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-32000,\"message\":\"no such conversation\"}}\n",
        4,
    );
    assert!(core.set_aside.is_none(), "the premise: the load is over");
    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        panic!("snapshot() makes a snapshot");
    };
    assert_eq!(snapshot.phase, DirectAgentPhase::Failed, "the premise");
    let mut expected = carried;
    expected.push(notice.clone());
    assert!(
        snapshot.transcript.starts_with(&expected),
        "{:?}",
        snapshot.transcript
    );
    assert_eq!(
        snapshot
            .transcript
            .iter()
            .filter(|event| **event == notice)
            .count(),
        1,
        "the notice is there once"
    );
}

/// Why: R-MG4R6. A call the agent starts while a `session/resume` is out
/// lands in the transcript that the fallback `session/load` sets aside, and
/// the driver forgets it as the load goes out. When the load fails too, that
/// transcript comes back, and the step would read as running in a session
/// that never started.
///
/// Specified: a Restart whose resume fails after the agent started one call
/// and finished another, and whose load then replays a call of its own and
/// fails, has the carried history first in its snapshot, then the two calls,
/// with one undated cancelled finish for the one left open, ahead of the
/// failure's notice. The finished call keeps its one ending, and nothing of
/// the replay is left.
#[test]
fn a_call_left_open_by_a_failed_resume_and_load_reads_cancelled() {
    use std::collections::HashMap;

    use farhelm_proto::direct_agent::ToolOutcome;

    let carried = vec![
        DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "earlier prompt".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        },
        DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: RESTART_SEPARATOR.to_string(),
        },
    ];
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded: false,
            conversation: Some("c-1".to_string()),
            restart: true,
            ..fixture_plan()
        },
        protocol,
        driver,
        carried.clone(),
    );
    let said = |update: serde_json::Value| {
        let mut line = serde_json::json!({ "jsonrpc": "2.0", "method": "session/update",
            "params": { "sessionId": "c-1", "update": update } })
        .to_string()
        .into_bytes();
        line.push(b'\n');
        line
    };
    let started = |id: &str| {
        said(
            serde_json::json!({ "sessionUpdate": "tool_call", "toolCallId": id, "title": id,
                                 "kind": "execute", "status": "in_progress" }),
        )
    };
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true,\"sessionCapabilities\":{\"resume\":{}}}}}\n",
        2,
    );
    stdout(&mut core, &started("done"), 3);
    stdout(
        &mut core,
        &said(
            serde_json::json!({ "sessionUpdate": "tool_call_update", "toolCallId": "done",
                                 "status": "completed" }),
        ),
        4,
    );
    stdout(&mut core, &started("open"), 5);
    assert!(
        core.set_aside.is_none(),
        "the premise: the resume is still out"
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-32000,\"message\":\"cannot resume\"}}\n",
        6,
    );
    assert!(
        core.set_aside.is_some(),
        "the premise: the load is out, and set the calls aside"
    );
    stdout(&mut core, &started("replayed"), 7);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":2,\"error\":{\"code\":-32000,\"message\":\"cannot load\"}}\n",
        8,
    );
    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        panic!("snapshot() makes a snapshot");
    };
    assert_eq!(snapshot.phase, DirectAgentPhase::Failed, "the premise");
    assert!(
        snapshot.transcript.starts_with(&carried),
        "{:?}",
        snapshot.transcript
    );
    let ids: HashMap<&str, &str> = snapshot
        .transcript
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::ToolCallStarted { id, title, .. } => {
                Some((title.as_str(), id.as_str()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(ids.len(), 2, "nothing of the replay is left: {ids:?}");
    let endings: Vec<_> = snapshot
        .transcript
        .iter()
        .enumerate()
        .filter_map(|(at, event)| match event {
            DirectAgentOutput::ToolCallFinished {
                id,
                outcome,
                finished_at_ms,
                ..
            } => Some((at, id.as_str(), *outcome, *finished_at_ms)),
            _ => None,
        })
        .collect();
    let [
        (_, done, ToolOutcome::Completed, _),
        (at, open, ToolOutcome::Cancelled, None),
    ] = endings.as_slice()
    else {
        panic!("one ending per call, the open one's undated: {endings:?}");
    };
    assert_eq!((*done, *open), (ids["done"], ids["open"]));
    let failure = snapshot
        .transcript
        .iter()
        .position(|event| {
            matches!(
                event,
                DirectAgentOutput::Notice {
                    kind: NoticeKind::Error,
                    ..
                }
            )
        })
        .expect("the failure is said");
    assert!(*at < failure, "the call ends before the failure is said");
}

/// Why: R-6A50T and R-ZE9PQ. A viewer tells a `session/load`'s replayed
/// prompts from a prompt going to the agent by what follows: a replayed
/// `UserPrompt` comes while the agent starts with no turn after it, and one
/// that went to the agent is directly followed by its `TurnStarted`, which
/// the desktop app checks on the very next event. The desktop app
/// sends its own waiting prompts on `Ready` unless it knows of a running
/// turn, so the launch prompt's turn must reach it before the move to ready
/// does, or a prompt the user queued goes out only to wait behind the launch
/// turn. The order is pinned here, at its producer.
///
/// Specified: a named start with an initial prompt, continued by
/// `session/load`, relays the replayed `earlier` prompt as a `UserPrompt`
/// while its snapshot reads starting, with no `PhaseChanged` and no
/// `TurnStarted` with it; when the load returns, the viewers get the initial
/// prompt's `UserPrompt`, then directly its `TurnStarted`, then `PhaseChanged { Ready
/// }` as that step's last event.
#[test]
fn a_loads_replayed_prompts_come_while_starting_and_the_launch_turn_before_ready() {
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            initial_prompt: Some("go".to_string()),
            model: None,
            effort: None,
            guarded: false,
            conversation: Some("c-1".to_string()),
            restart: false,
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    );
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
        2,
    );
    core.take_fresh();
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"method\":\"session/update\",\"params\":{\"sessionId\":\"c-1\",\"update\":{\"sessionUpdate\":\"user_message_chunk\",\"content\":{\"type\":\"text\",\"text\":\"earlier\"}}}}\n",
        3,
    );
    let replayed = core.take_fresh();
    assert!(
        replayed.contains(&DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "earlier".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        }),
        "{replayed:?}"
    );
    assert!(
        !replayed.iter().any(|event| matches!(
            event,
            DirectAgentOutput::PhaseChanged { .. } | DirectAgentOutput::TurnStarted { .. }
        )),
        "{replayed:?}"
    );
    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        panic!("snapshot() makes a snapshot");
    };
    assert_eq!(snapshot.phase, DirectAgentPhase::Starting);

    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n",
        4,
    );
    let after = core.take_fresh();
    let ready = after
        .iter()
        .position(|event| {
            *event
                == DirectAgentOutput::PhaseChanged {
                    phase: DirectAgentPhase::Ready,
                }
        })
        .unwrap_or_else(|| panic!("no move to ready: {after:?}"));
    let sent = after
        .iter()
        .position(|event| {
            *event
                == DirectAgentOutput::UserPrompt {
                    synthetic: false,
                    text: "go".to_string(),
                    attachments: Vec::new(),
                    recordings: Vec::new(),
                    prompt_id: Some(core.record.initial_id()),
                }
        })
        .unwrap_or_else(|| panic!("the initial prompt was not sent: {after:?}"));
    let started = after
        .iter()
        .position(|event| matches!(event, DirectAgentOutput::TurnStarted { .. }))
        .unwrap_or_else(|| panic!("the launch turn did not start: {after:?}"));
    assert_eq!(
        started,
        sent + 1,
        "the turn starts directly after its prompt: {after:?}"
    );
    assert_eq!(ready, after.len() - 1, "ready comes last: {after:?}");
}

/// Why: a Restart that resumes its conversation carries the earlier run's
/// transcript above the separator (R-TK73X), and the new run's agent may
/// number its tool calls as the earlier run did. The ask bar once took a
/// request's details from the transcript's newest drawer under the
/// request's tool ID, searching both runs, so a new request that reused an
/// earlier call's ID before the new call's start showed the earlier run's
/// command or diff, and a request giving paths alone could show the
/// earlier run's paths in place of its own: the trailing review's
/// previous-run case. A request now carries its own action, and every run
/// mints its own stream IDs; this pins both at the snapshot a viewer
/// attaching after the Restart gets.
///
/// Specified: a Restart's core carries a transcript holding the earlier
/// run's call `t1` (an edit of `a.rs` with its diff, still running) and the
/// separator; its agent resumes the conversation and, before any
/// `tool_call`, asks about `t1` with a title and the path `b.rs` alone. The
/// snapshot's one pending request names a call other than the carried one,
/// holds `b.rs` and no body, and that call's drawer starts under its ID with
/// `b.rs`; the carried events lead the transcript unchanged.
#[test]
fn a_resumed_runs_request_under_an_earlier_tool_id_shows_only_its_own_action() {
    use farhelm_proto::direct_agent::{ToolBody, ToolKind, ToolLocation};
    let carried = vec![
        DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            id: "t1".to_string(),
            started_at_ms: None,
            kind: ToolKind::Edit,
            title: "Edit a.rs".to_string(),
            locations: vec![ToolLocation {
                path: "/work/a.rs".to_string(),
                line: None,
            }],
            body: vec![ToolBody::Diff {
                truncated: false,
                path: "/work/a.rs".to_string(),
                old_text: Some("old\n".to_string()),
                new_text: "earlier run\n".to_string(),
            }],
        },
        DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: RESTART_SEPARATOR.to_string(),
        },
    ];
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded: false,
            conversation: Some("c-1".to_string()),
            restart: true,
            ..fixture_plan()
        },
        protocol,
        driver,
        carried.clone(),
    );
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"sessionCapabilities\":{\"resume\":{}}}}}\n",
        2,
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n",
        3,
    );
    assert_eq!(
        core.status().phase,
        DriverPhase::Ready,
        "premise: the resume opened the conversation"
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":\"ask-1\",\"method\":\"session/request_permission\",\"params\":{\"sessionId\":\"c-1\",\"toolCall\":{\"toolCallId\":\"t1\",\"title\":\"Edit b.rs\",\"kind\":\"edit\",\"locations\":[{\"path\":\"/work/b.rs\"}]},\"options\":[{\"optionId\":\"allow\",\"name\":\"Allow\",\"kind\":\"allow_once\"}]}}\n",
        4,
    );
    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        panic!("snapshot() makes a snapshot");
    };
    let [request] = snapshot.pending_permissions.as_slice() else {
        panic!("one pending request: {:?}", snapshot.pending_permissions);
    };
    let paths = vec![ToolLocation {
        path: "/work/b.rs".to_string(),
        line: None,
    }];
    let call = request.tool_call.clone().expect("about a call");
    assert_ne!(call, "t1", "not the earlier run's call");
    assert_eq!(request.title, "Edit b.rs");
    assert_eq!(request.locations, paths);
    assert!(request.body.is_empty(), "{:?}", request.body);
    assert_eq!(
        snapshot.transcript[..carried.len()],
        carried[..],
        "the earlier run's rows stay as they were"
    );
    assert!(
        snapshot.transcript[carried.len()..]
            .iter()
            .any(|event| matches!(event,
            DirectAgentOutput::ToolCallStarted { id, locations, .. }
                if *id == call && *locations == paths)),
        "{:?}",
        snapshot.transcript
    );
}

/// Why: the session list's badge for a direct agent comes from here
/// (R-N0Z5E); each state must read as the status the plan specifies.
///
/// Specified: not yet adopted is Unknown; starting and a running turn are
/// Running; a pending permission request is Waiting; ready without a turn
/// is Idle; a host gone without a recorded exit is Exited with no code; a
/// clean exit after the session opened is Exited with its code; a closed
/// stdout is Error once the agent has not exited within the grace, and an
/// exit within it (a process closes its stdout as it ends) is an ordinary
/// exit, with no error.
#[test]
fn status_follows_the_session_state() {
    let status = |link: Link, core: Option<CoreStatus>| {
        DirectStatus {
            link,
            core,
            refused_before: false,
        }
        .session_status()
    };
    assert_eq!(status(Link::Connecting, None), SessionStatus::Unknown);
    assert_eq!(
        status(Link::Gone, None),
        SessionStatus::Exited { exit_code: None }
    );

    let mut core = core();
    core.begin(1);
    assert_eq!(
        status(Link::Connected, Some(core.status())),
        SessionStatus::Running
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{}}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        2,
    );
    assert_eq!(
        status(Link::Connected, Some(core.status())),
        SessionStatus::Idle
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
        3,
    )
    .expect("prompt");
    assert_eq!(
        status(Link::Connected, Some(core.status())),
        SessionStatus::Running
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":\"p\",\"method\":\"session/request_permission\",\"params\":{\"options\":[{\"optionId\":\"a\",\"name\":\"A\",\"kind\":\"allow_once\"}]}}\n",
        4,
    );
    assert_eq!(
        status(Link::Connected, Some(core.status())),
        SessionStatus::Waiting
    );

    let mut closed = core;
    closed.on_stream_closed(Stream::Stdout, 5);
    assert_eq!(
        status(Link::Connected, Some(closed.status())),
        SessionStatus::Waiting,
        "within the grace nothing is decided yet"
    );
    closed.settle_closed_output(5 + CLOSED_OUTPUT_GRACE_MS);
    assert!(matches!(
        status(Link::Connected, Some(closed.status())),
        SessionStatus::Error { .. }
    ));

    let mut ending = self::core();
    ending.begin(1);
    stdout(
        &mut ending,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{}}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        2,
    );
    ending.on_stream_closed(Stream::Stdout, 3);
    ending.on_exited(ChildExit::Signal(15), 4, false);
    ending.settle_closed_output(4 + CLOSED_OUTPUT_GRACE_MS);
    assert_eq!(
        status(Link::Connected, Some(ending.status())),
        SessionStatus::Exited { exit_code: None },
        "a stop's signal closes the stream first, then exits"
    );

    let mut exited = self::core();
    exited.begin(1);
    stdout(
        &mut exited,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{}}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        2,
    );
    exited.on_stream_closed(Stream::Stderr, 3);
    assert_eq!(
        status(Link::Connected, Some(exited.status())),
        SessionStatus::Idle,
        "stderr alone"
    );
    exited.on_exited(ChildExit::Code(0), 4, false);
    exited.on_exited(ChildExit::Code(0), 5, false);
    assert_eq!(
        status(Link::Connected, Some(exited.status())),
        SessionStatus::Exited { exit_code: Some(0) }
    );
    let exits = exited
        .take_fresh()
        .into_iter()
        .filter(|event| matches!(event, DirectAgentOutput::Exited { .. }))
        .count();
    assert_eq!(exits, 1, "a replayed exit record is not shown twice");
}

/// Why: once the host discards one write it discards every later one
/// (agent host R-2EFTN), so an agent that stops reading its input while its
/// session is still opening can never finish the handshake. The runtime
/// only warned, and the session read Starting for good while the user
/// queued prompts nothing could send. A Stop during startup breaks the
/// input the same way just before the agent is reaped, and must still
/// read as the user's Stop, not a failure (`CONTRACT.md`, R-650Q4,
/// R-N0Z5E; `CONTRACT/session-creation.md`, R-158VX).
///
/// Specified: a discarded `initialize` warns and leaves the run starting
/// through the grace an ending agent gets; past it, with no exit, the run
/// fails with [`INPUT_CLOSED_BEFORE_OPENING`], drops the prompt it held
/// with a warning, and reads Error; an adoption that finds the host's
/// stdin closed does the same. An exit within the grace instead gives
/// the early-end report a recorded Stop wins over, and the grace then
/// decides nothing. A message lost after the session opened fails
/// nothing.
#[test]
fn a_start_whose_input_breaks_fails_unless_the_agent_ends() {
    let discarded = || {
        let mut core = self::core();
        core.begin(1);
        core.assign(1_000);
        let (start, bytes) = core.next_unsent().expect("initialize");
        core.mark_sent(start);
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "early".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
            2,
        )
        .expect("a starting session holds prompts");
        core.acknowledged(
            start + bytes.len() as u64,
            agent_host::protocol::InputOutcome::Discarded,
        );
        assert_eq!(
            warnings(&core.take_fresh()),
            ["A protocol message was not delivered: the agent stopped reading its input"],
            "premise: the host discarded initialize"
        );
        core
    };
    let status = |core: &Core| {
        DirectStatus {
            link: Link::Connected,
            core: Some(core.status()),
            refused_before: false,
        }
        .session_status()
    };

    let mut alive = discarded();
    alive.settle_lost_input(10);
    alive.settle_lost_input(9 + CLOSED_OUTPUT_GRACE_MS);
    assert_eq!(
        alive.status().phase,
        DriverPhase::Starting,
        "within the grace nothing is decided yet"
    );
    alive.settle_lost_input(10 + CLOSED_OUTPUT_GRACE_MS);
    let failed = alive.status();
    assert!(matches!(failed.phase, DriverPhase::Failed(_)));
    let advice = "The agent stopped taking input while starting. Use Restart if it's available, or Replace to start over.";
    assert_eq!(failed.error.as_deref(), Some(advice));
    assert!(
        !failed.ended_before_opening,
        "no Stop outranks this failure"
    );
    assert!(matches!(status(&alive), SessionStatus::Error { .. }));
    let fresh = alive.take_fresh();
    assert_eq!(errors(&fresh), [advice]);
    assert!(
        warnings(&fresh)
            .iter()
            .any(|text| text.contains("\"early\"")),
        "the held prompt is said to be lost"
    );

    // A supervisor that took over after an earlier one recorded the loss
    // has only the host's word that the input broke: initialize written,
    // then the stdin closed.
    let mut adopted = self::core();
    adopted.begin(1);
    adopted.assign(1_000);
    let (start, bytes) = adopted.next_unsent().expect("initialize");
    let end = start + bytes.len() as u64;
    adopted.reconcile(&crate::direct_agent::checkpoint::tests::info(
        end,
        end,
        agent_host::protocol::StdinState::Closed,
    ));
    assert!(
        warnings(&adopted.take_fresh()).is_empty(),
        "premise: nothing of the record is lost"
    );
    adopted.settle_lost_input(10);
    adopted.settle_lost_input(10 + CLOSED_OUTPUT_GRACE_MS);
    assert_eq!(
        adopted.status().error.as_deref(),
        Some(advice),
        "an adoption learns the broken input from the host"
    );

    // Past the opening, a lost message is only warned about: the session
    // that took prompts is not failed as if it had never opened.
    let mut ready = idle_with_history();
    ready
        .on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "later".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
            5,
        )
        .expect("an idle session takes a prompt");
    ready.assign(1_000);
    let (start, bytes) = ready.next_unsent().expect("the prompt");
    ready.mark_sent(start);
    ready.acknowledged(
        start + bytes.len() as u64,
        agent_host::protocol::InputOutcome::Discarded,
    );
    ready.settle_lost_input(10);
    ready.settle_lost_input(10 + CLOSED_OUTPUT_GRACE_MS);
    assert_eq!(ready.status().error, None, "an opened session keeps going");
    assert_eq!(ready.status().phase, DriverPhase::Ready);

    let mut stopped = discarded();
    stopped.settle_lost_input(10);
    stopped.on_exited(ChildExit::Signal(15), 11, false);
    stopped.settle_lost_input(10 + CLOSED_OUTPUT_GRACE_MS);
    let ended = stopped.status();
    assert!(
        ended.ended_before_opening,
        "an exit within the grace is an early end: {:?}",
        ended.error
    );
    assert!(
        ended
            .error
            .as_deref()
            .is_some_and(|error| error.starts_with(ENDED_BEFORE_OPENING))
    );
}

/// Why: only a runtime talking to its host knows what the agent is doing.
/// A core kept across a lost connection, or left behind by a host that
/// became unusable, describes the past; reading it as Idle or Running
/// told the session list the agent was fine while nothing could reach it,
/// and since the status word did not change with the link, the list was
/// not even told to look again (R-N0Z5E, `service/CONTRACT.md` R-MQYER).
///
/// An exit the core witnessed survives a lost connection, but not a refusal
/// for good or a close: the agent behind the socket then may not be the one
/// that exited (R-1PMHJ).
///
/// Specified: the same idle core reads Idle while connected and Unknown
/// while connecting, reconnecting, unusable or closed. A core holding an
/// exit reads Exited while connected, connecting or reconnecting, and
/// Unknown once unusable or closed. A recorded failure reads Error on every
/// link.
#[test]
fn a_core_reads_unknown_unless_its_host_is_connected() {
    let status = |link: Link, core: &Core| {
        DirectStatus {
            link,
            core: Some(core.status()),
            refused_before: false,
        }
        .session_status()
    };
    let unavailable = |stopped: Option<Stopped>| Link::Unavailable {
        retry_refusal: None,
        reason: "the host cannot be reached".to_string(),
        stopped,
        run_id: None,
    };
    let idle = idle_with_history();
    assert_eq!(status(Link::Connected, &idle), SessionStatus::Idle);
    let retrying = [Link::Connecting, unavailable(None)];
    let finished = [
        unavailable(Some(Stopped::NewerCheckpoint)),
        Link::Closed { refused: false },
        Link::Closed { refused: true },
    ];
    for link in retrying.iter().chain(&finished) {
        assert_eq!(
            status(link.clone(), &idle),
            SessionStatus::Unknown,
            "{link:?}"
        );
    }

    let mut exited = idle_with_history();
    exited.on_exited(ChildExit::Code(0), 10, false);
    for link in [Link::Connected].iter().chain(&retrying) {
        assert_eq!(
            status(link.clone(), &exited),
            SessionStatus::Exited { exit_code: Some(0) },
            "{link:?}"
        );
    }
    for link in &finished {
        assert_eq!(
            status(link.clone(), &exited),
            SessionStatus::Unknown,
            "{link:?}"
        );
    }

    let mut failed = idle_with_history();
    failed.on_stream_closed(Stream::Stdout, 10);
    failed.settle_closed_output(10 + CLOSED_OUTPUT_GRACE_MS);
    for link in &finished {
        assert!(
            matches!(status(link.clone(), &failed), SessionStatus::Error { .. }),
            "a recorded failure still shows: {link:?}"
        );
    }
}

/// Why: a session whose agent can continue no conversation is not offered
/// Restart (R-3XDE5), and the runtime's core is where that is known. A
/// runtime that finds its host unusable for good drops its core; the list
/// then offered a Restart again, only for it to be refused, and changed
/// that offer without telling connected helms (R-MQYER).
///
/// Specified: a runtime whose core's agent advertised neither resume nor
/// load answers that it continues no conversation, and still does, as does
/// its `reading`, once that core was retired for a host refused for good.
#[test]
fn a_dropped_core_still_says_its_agent_continues_no_conversation() {
    let mut core = core();
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        2,
    );
    let handle = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Connected,
        core: None,
        refused_before: false,
    });
    handle.shared.state.lock().expect("state").core = Some(core);
    assert!(
        handle.continues_no_conversation(),
        "premise: the agent continues none"
    );
    retire(&handle.shared, refused_for_good());
    assert!(handle.shared.state.lock().expect("state").core.is_none());
    assert!(handle.continues_no_conversation());
    assert!(handle.reading().continues_none);
}

/// The link of a runtime that will not try its host again although it
/// answers: the other way, beside [`Link::Gone`], a run is retired.
fn refused_for_good() -> Link {
    Link::Unavailable {
        retry_refusal: None,
        reason: "its checkpoint was refused".to_string(),
        stopped: Some(Stopped::Unusable),
        run_id: None,
    }
}

/// A handle serving `core` as a connected runtime does, its status
/// published, for tests that then retire the run.
fn serving(core: Core) -> DirectAgentHandle {
    let handle = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Connected,
        core: None,
        refused_before: false,
    });
    {
        // Installation publishes these together. Without the flag a reopen
        // treats the unsaved prompts as belonging to a different host.
        let mut state = handle.shared.state.lock().expect("state");
        state.core = Some(core);
        state.followed = true;
    }
    refresh(&handle.shared);
    handle
}

/// Why: R-ACCKR. After a `/clear` the app sends everything the user wrote
/// for the new conversation at once. An idle agent would start a turn with
/// the first of them, and the rest would wait for it to end.
///
/// Specified, for each kind of driver with an idle agent: a viewer's group
/// of three, whose second prompt repeats the first one's ID, comes back with
/// that prompt refused and the others accepted. Both go to the agent in one
/// message and share a turn, and nothing stays in the queue. A prompt the
/// viewer sends by itself afterwards waits behind that turn as usual.
#[test]
fn a_viewers_group_starts_one_turn() {
    let mut acp = ready_core();
    all_written(&mut acp);
    let codex = {
        let mut body = guarded_codex_core().checkpoint_body();
        body.driver["root"] = "019435b7-ae5c-7be2-b081-dc2e37731aa7".into();
        body.driver["next_id"] = 6.into();
        body.driver["provider"] = "openai".into();
        let mut core = restored_codex_core(body, 0);
        core.reconcile(&adoption_info(0, None));
        core
    };
    let claude = crate::direct_agent::claude::tests::ready_for_compact();
    for (kind, core) in [("ACP", acp), ("Codex", codex), ("Claude", claude)] {
        let handle = serving(core);
        let (_, _, seen, _) = handle.attach().unwrap();
        let (tx, _rx) = mpsc::channel(4);
        let sent = with_core(&handle, |core| core.intents.len());
        let group = ["one", "one", "two"].map(identified).to_vec();
        let results = handle.viewer_prompts(seen, group, &tx.downgrade());
        let accepted: Vec<_> = results.iter().map(Result::is_ok).collect();
        assert_eq!(accepted, [true, false, true], "{kind}: {results:?}");
        with_core(&handle, |core| {
            let new: Vec<_> = core.intents.iter().skip(sent).collect();
            assert_eq!(new.len(), 1, "{kind}: one message");
            assert_eq!(new[0].prompts().collect::<Vec<_>>(), ["one", "two"]);
            let turn = core.status().turn.expect("a turn started").turn;
            for id in ["one", "two"] {
                assert_eq!(core.driver.prompt_turn(id), Some(turn), "{kind}: {id}");
            }
            assert!(core.driver.queued_prompts().is_empty(), "{kind}");
        });
        // Antigravity takes it into the open turn and has no explicit
        // queueing, so this part is the other two's.
        if kind == "ACP" {
            continue;
        }
        let mut later = identified("later");
        let DirectAgentInput::SendPrompt { intent, .. } = &mut later else {
            unreachable!()
        };
        *intent = farhelm_proto::direct_agent::PromptIntent::Queue;
        handle
            .viewer_input_with_refusals(seen, later, tx.downgrade())
            .unwrap();
        with_core(&handle, |core| {
            assert!(core.driver.queued("later"), "{kind}")
        });
    }
}

/// Replacing a viewer does not replace the runtime. Delayed destruction
/// of the first input must leave the new viewer in control, while dropping
/// the current one must revoke its authority before the next attachment.
#[test]
fn permission_authority_ends_with_its_own_viewer() {
    let handle = serving(idle_with_history());
    let (_, _, first, _) = handle.attach().unwrap();
    let old = handle.permission_viewer(first).unwrap();
    let (_, _, second, _) = handle.attach().unwrap();
    assert_eq!(first, second);
    let current = handle.permission_viewer(second).unwrap();
    assert_ne!(current, old);
    handle.detach_viewer(old);
    assert_eq!(handle.permission_viewer(second), Some(current));
    handle.detach_viewer(current);
    assert_eq!(handle.permission_viewer(second), None);
}

/// A peer could still send the old mode operation or a configuration
/// write without opening Permissions. Neither may reach the native queue.
#[test]
fn permission_changes_cannot_use_generic_viewer_input() {
    let handle = serving(idle_with_history());
    let (_, _, seen, _) = handle.attach().unwrap();
    let before = with_core(&handle, |core| core.input_mark());
    for input in [
        DirectAgentInput::SetMode {
            mode_id: "edit".into(),
        },
        DirectAgentInput::SetConfigOption {
            option_id: "mode".into(),
            value: "edit".into(),
        },
    ] {
        assert!(
            handle
                .viewer_input(seen, input)
                .unwrap_err()
                .starts_with("Use ")
        );
        assert_eq!(with_core(&handle, |core| core.input_mark()), before);
    }
}

/// Use an already open conversation for every unrelated driver operation.
/// Only permission choices and the manual compact are synthetic, so
/// the tests exercise the runtime's real attachment and checkpoint fences.
mod permission_tests {
    use super::*;
    use crate::direct_agent::driver::{DriverView, StepBound};
    use farhelm_proto::direct_agent::permissions::*;
    use farhelm_proto::direct_agent::{CompactOperation, CompactStatus};

    /// The driver's own record of the handoff. Tests can expire the
    /// deadline between saving and sending without waiting on a clock.
    #[derive(Default)]
    struct CompactHandoff {
        position: Option<u64>,
        deadline_ms: Option<u64>,
        cancelled_before_handoff: bool,
    }

    struct Offering {
        base: Box<dyn DirectAgentDriver>,
        offer: Arc<Mutex<PermissionOffer>>,
        compact: Option<CompactOperation>,
        handoff: Arc<Mutex<CompactHandoff>>,
    }

    impl DirectAgentDriver for Offering {
        fn permission_offer(&self, _: &LaunchPlan) -> Option<Box<PermissionOffer>> {
            Some(Box::new(self.offer.lock().unwrap().clone()))
        }
        fn change_permission(
            &mut self,
            change: &PermissionChange,
            _: &LaunchPlan,
            _: &mut Effects,
        ) -> Result<(), String> {
            let PermissionTarget::Choose(id) = &change.target else {
                unreachable!()
            };
            self.offer.lock().unwrap().pending = Some(PendingPermissionChange {
                request: change.request,
                choice: id.clone(),
                dispatched: false,
            });
            Ok(())
        }
        fn expire_permission(&mut self) -> bool {
            self.offer
                .lock()
                .unwrap()
                .pending
                .take_if(|pick| !pick.dispatched)
                .is_some()
        }

        fn gather_prompts(&mut self, on: bool) {
            self.base.gather_prompts(on)
        }
        fn release_prompts(&mut self, now_ms: u64, out: &mut Effects) {
            self.base.release_prompts(now_ms, out)
        }

        // Keep the underlying round trip and session status intact.
        fn settled_config_overrides(&self) -> Option<crate::store::DirectConfigOverrides> {
            self.base.settled_config_overrides()
        }
        fn prior_choices(&self) -> Option<crate::store::DirectConfigOverrides> {
            self.base.prior_choices()
        }
        fn config_accepted_at(&self) -> u64 {
            self.base.config_accepted_at()
        }
        fn begin(&mut self, plan: &LaunchPlan, out: &mut Effects) {
            self.base.begin(plan, out)
        }
        fn on_line(
            &mut self,
            line: &[u8],
            unsent: Option<&[OutboundKind]>,
            plan: &LaunchPlan,
            now_ms: u64,
            out: &mut Effects,
            end_offset: u64,
        ) {
            self.base
                .on_line(line, unsent, plan, now_ms, out, end_offset)
        }
        fn on_input(
            &mut self,
            input: DirectAgentInput,
            plan: &LaunchPlan,
            now_ms: u64,
            out: &mut Effects,
        ) -> Result<(), String> {
            // Deliberately accept every Compact and stop, leaving the
            // admission and stale-target checks entirely to the runtime.
            let (request_id, status) = match input {
                DirectAgentInput::Compact { request_id, .. } => {
                    out.send(OutboundKind::Compact, &serde_json::json!({"compact": true}));
                    (request_id, CompactStatus::Running)
                }
                DirectAgentInput::Stop {
                    target: StopTarget::Compact { request_id },
                } => (request_id, CompactStatus::Stopped),
                other => return self.base.on_input(other, plan, now_ms, out),
            };
            self.compact = Some(CompactOperation { request_id, status });
            out.event(DirectAgentOutput::SessionMetaUpdated(self.view().meta));
            Ok(())
        }
        fn on_gap(
            &mut self,
            unsent: &[OutboundKind],
            plan: &LaunchPlan,
            now_ms: u64,
            out: &mut Effects,
        ) {
            self.base.on_gap(unsent, plan, now_ms, out)
        }
        fn on_dropped(
            &mut self,
            head: &[u8],
            unsent: &[OutboundKind],
            plan: &LaunchPlan,
            now_ms: u64,
            out: &mut Effects,
        ) {
            self.base.on_dropped(head, unsent, plan, now_ms, out)
        }
        fn on_end(&mut self, why: SessionEnd, now_ms: u64, out: &mut Effects) {
            self.base.on_end(why, now_ms, out)
        }
        fn on_undelivered(&mut self, kind: OutboundKind, plan: &LaunchPlan, out: &mut Effects) {
            if kind == OutboundKind::Compact {
                self.compact.as_mut().unwrap().status = CompactStatus::Failed;
                out.event(DirectAgentOutput::SessionMetaUpdated(self.view().meta));
                return;
            }
            self.base.on_undelivered(kind, plan, out)
        }
        fn compact_assigned(&mut self, start: Option<u64>) {
            self.handoff.lock().unwrap().position = start;
        }
        fn on_compact_cancelled_before_handoff(&mut self, out: &mut Effects) {
            self.handoff.lock().unwrap().cancelled_before_handoff = true;
            self.compact.as_mut().unwrap().status = CompactStatus::Stopped;
            out.event(DirectAgentOutput::SessionMetaUpdated(self.view().meta));
        }
        fn next_deadline_ms(&self) -> Option<u64> {
            self.handoff.lock().unwrap().deadline_ms
        }
        fn on_deadline(&mut self, now_ms: u64, out: &mut Effects) {
            let deadline = self.handoff.lock().unwrap().deadline_ms.take().unwrap();
            assert!(deadline <= now_ms);
            self.compact.as_mut().unwrap().status = CompactStatus::Uncertain;
            out.event(DirectAgentOutput::SessionMetaUpdated(self.view().meta));
        }
        fn prompt_ledger(&self) -> String {
            self.base.prompt_ledger()
        }
        fn set_initial_id(&mut self, id: String) {
            self.base.set_initial_id(id)
        }
        fn on_prompt_written(&mut self, id: &str, ignore_through: Option<u64>) {
            self.base.on_prompt_written(id, ignore_through)
        }
        fn on_replay_start(&mut self, end: u64) {
            self.base.on_replay_start(end)
        }
        fn forget_prompt(&mut self, id: &str) {
            self.base.forget_prompt(id)
        }
        fn prompt_turn(&self, id: &str) -> Option<u64> {
            self.base.prompt_turn(id)
        }
        fn restore_prompts(&mut self, restored: &mut checkpoint::Restored) -> Result<(), String> {
            self.base.restore_prompts(restored)
        }
        fn step_bound(&self) -> StepBound {
            self.base.step_bound()
        }
        fn on_restored(
            &mut self,
            format: u16,
            unrecorded_loss: bool,
            ended: bool,
            out: &mut Effects,
        ) {
            // Reconciliation can retire the only evidence a legacy
            // checkpoint carried. The runtime must have seen it already.
            self.offer.lock().unwrap().summary.observed_unrestricted = false;
            self.base.on_restored(format, unrecorded_loss, ended, out)
        }
        fn has_unsettled_restored(&self) -> bool {
            self.base.has_unsettled_restored()
        }
        fn settle_restored(&mut self, now_ms: u64, out: &mut Effects) {
            self.base.settle_restored(now_ms, out)
        }
        fn phase(&self) -> DriverPhase {
            self.base.phase()
        }
        fn open_work(&self) -> OpenWork {
            self.base.open_work()
        }
        fn pending_change(&self, plan: &LaunchPlan) -> Option<PendingChange> {
            self.base.pending_change(plan)
        }
        fn queued_prompts(&self) -> Vec<QueuedPrompt> {
            self.base.queued_prompts()
        }
        fn queued(&self, prompt_id: &str) -> bool {
            self.base.queued(prompt_id)
        }
        fn prompt_wait(&self, prompt_id: &str) -> Option<farhelm_proto::direct_agent::WaitsOn> {
            self.base.prompt_wait(prompt_id)
        }
        fn view(&self) -> DriverView {
            let mut view = self.base.view();
            view.meta.compact_supported = true;
            view.meta.compact.clone_from(&self.compact);
            view
        }
        fn after_supervisor_restart(&mut self) -> bool {
            self.base.after_supervisor_restart()
        }
        fn save(&self) -> serde_json::Value {
            self.base.save()
        }
    }

    /// A valid report and a separately mutable list let one agent event
    /// change both the risk evidence and the availability of the command.
    pub(super) fn offering() -> (DirectAgentHandle, Arc<Mutex<PermissionOffer>>) {
        offering_with_handoff(Default::default())
    }

    /// Keep the replayed conversation and permission offer identical
    /// whether or not the test needs to inspect the driver's position.
    fn offering_with_handoff(
        handoff: Arc<Mutex<CompactHandoff>>,
    ) -> (DirectAgentHandle, Arc<Mutex<PermissionOffer>>) {
        let mut core = idle_with_history();
        // The test double owns the entire permission history. The ACP
        // used to populate the transcript launched with a bypass.
        core.permission_history = None;
        core.run_id = Some(FailedRun::Id([2; 16]));
        let offer = Arc::new(Mutex::new(PermissionOffer {
            binding: None,
            scope: PermissionScope::NextTurn,
            choices: vec![PermissionChoice {
                id: "full".into(),
                name: "Full access".into(),
                risk: PermissionRisk::Unrestricted,
                explanation: None,
            }],
            current: Some("read".into()),
            pending: None,
            summary: PermissionSummary {
                risk: PermissionRisk::Restricted,
                source: PermissionEvidence::Reported,
                ..Default::default()
            },

            restore_on_clear: None,
            clear_unavailable: None,
            unavailable: None,
        }));
        core.driver = Box::new(Offering {
            base: core.driver,
            offer: offer.clone(),
            compact: None,
            handoff,
        });
        (serving(core), offer)
    }

    /// A second viewer can race the original pick. Only the idle,
    /// positively identified conversation admits it, and no viewer
    /// should discard a draft until the host can recover that admission.
    #[test]
    fn compact_requires_the_idle_target_and_a_saved_admission() {
        let handoff = Arc::new(Mutex::new(CompactHandoff::default()));
        let (handle, offer) = offering_with_handoff(handoff.clone());
        let (DirectAgentOutput::Snapshot(before), mut live, seen, _) = handle.attach().unwrap()
        else {
            unreachable!()
        };
        assert_eq!(handle.status().session_status(), SessionStatus::Idle);
        assert!(before.meta.compact_supported && before.meta.compact.is_none());
        let run = FailedRun::Id([2; 16]);
        assert_eq!(before.run, run);
        let compact = |run, conversation| DirectAgentInput::Compact {
            request_id: "mine".into(),
            run,
            conversation,
        };
        let request = compact(run, before.conversation);
        let mark = with_core(&handle, |core| core.input_mark());
        for stale in [
            compact(FailedRun::Unknown, before.conversation),
            compact(FailedRun::Id([3; 16]), before.conversation),
            compact(run, before.conversation + 1),
        ] {
            assert!(handle.viewer_input(seen, stale).is_err());
        }
        let binding = before.meta.permissions.as_ref().unwrap().binding.unwrap();
        offer.lock().unwrap().pending = Some(PendingPermissionChange {
            request: [3; 16],
            choice: "full".into(),
            dispatched: false,
        });
        assert!(
            handle
                .viewer_input(seen, request.clone())
                .unwrap_err()
                .contains("pending settings")
        );
        offer.lock().unwrap().pending = None;
        with_core(&handle, |core| {
            assert_eq!(core.input_mark(), mark);
            assert!(core.intents.is_empty());
        });

        // Both the simulated permission change and its withdrawal reach
        // the viewer. Account for those before testing the admission barrier.
        publish(&handle);
        let prior = drain(&mut live);
        assert!(
            prior.iter().all(|event| matches!(event,
                DirectAgentOutput::SessionMetaUpdated(meta) if meta.compact.is_none()
            )),
            "{prior:?}"
        );
        handle.viewer_input(seen, request.clone()).unwrap();
        let mut status = handle.status();
        assert_eq!(status.session_status(), SessionStatus::Running);
        status.core.as_mut().unwrap().waiting = true;
        assert_eq!(status.session_status(), SessionStatus::Waiting);
        publish(&handle);
        assert!(drain(&mut live).is_empty());
        assert!(handle.attach().is_err());
        with_core(&handle, |core| {
            assert_eq!(core.intents.len(), 1);
            assert_eq!(core.intents[0].kind, OutboundKind::Compact);
            assert!(core.assign(0));
            core.recorded_through(mark);
            assert!(core.queue_change_unsaved());
            core.recorded_through(core.input_mark());
        });
        publish(&handle);
        let updates = drain(&mut live);
        assert!(
            matches!(updates.as_slice(), [DirectAgentOutput::SessionMetaUpdated(meta)] if meta.compacting())
        );
        assert!(handle.permission_offer(seen, binding).is_err());
        for blocked in [
            request,
            identified("later"),
            DirectAgentInput::NewConversation,
            DirectAgentInput::SetMode {
                mode_id: "edit".into(),
            },
        ] {
            assert!(handle.viewer_input(seen, blocked).is_err());
        }
        let stop = |id: &str| DirectAgentInput::Stop {
            target: StopTarget::Compact {
                request_id: id.into(),
            },
        };
        let mark = with_core(&handle, |core| core.input_mark());
        handle.viewer_input(seen, stop("stale")).unwrap();
        handle
            .viewer_input(
                seen,
                DirectAgentInput::Stop {
                    target: StopTarget::Turn { turn: 1 },
                },
            )
            .unwrap();
        assert_eq!(with_core(&handle, |core| core.input_mark()), mark);
        handle.viewer_input(seen, stop("mine")).unwrap();
        assert!(handoff.lock().unwrap().cancelled_before_handoff);
        assert!(
            drain(&mut live).is_empty(),
            "the host still has the old write"
        );
        with_core(&handle, |core| {
            assert!(core.intents.is_empty(), "stop beat handoff");
            assert!(handoff.lock().unwrap().position.is_none());
            core.recorded_through(core.input_mark());
            let DirectAgentOutput::Snapshot(after) = core.snapshot() else {
                unreachable!()
            };
            assert_eq!(after.meta.compact.unwrap().status, CompactStatus::Stopped);
            assert_eq!(after.conversation, before.conversation);
            assert_eq!(after.transcript, before.transcript);
        });
        publish(&handle);
        assert!(matches!(drain(&mut live).as_slice(),
            [DirectAgentOutput::SessionMetaUpdated(meta)]
                if meta.compact.as_ref().is_some_and(|op| op.status == CompactStatus::Stopped)
        ));
    }

    /// A stop can arrive after the connection takes the bytes but before
    /// Farhelm knows if the host accepted them. Only the host cursor
    /// distinguishes a withdrawn write from an inherited one. Neither
    /// can be replayed as a second request.
    #[test]
    fn stopped_compact_preserves_only_host_owned_bytes() {
        for accepted in [false, true] {
            let handoff = Arc::new(Mutex::new(CompactHandoff::default()));
            let (handle, _) = offering_with_handoff(handoff.clone());
            let (_, _, seen, _) = handle.attach().unwrap();
            with_core(&handle, |core| {
                let request = DirectAgentInput::Compact {
                    request_id: "mine".into(),
                    run: core.run_id.unwrap(),
                    conversation: core.conversation,
                };
                core.on_viewer_input(request, 5).unwrap();
                assert!(core.assign(0));
                core.recorded_through(core.input_mark());
            });
            let Ok(Some((start, bytes))) = take_input(&handle.shared, 0) else {
                panic!("expected a compact write");
            };
            handle
                .viewer_input(
                    seen,
                    DirectAgentInput::Stop {
                        target: StopTarget::Compact {
                            request_id: "mine".into(),
                        },
                    },
                )
                .unwrap();
            with_core(&handle, |core| {
                assert_eq!(core.intents.len(), 1);
                assert_eq!(core.intents[0].delivery, Delivery::Handing { start });
                assert!(!handoff.lock().unwrap().cancelled_before_handoff);
                let mut info = adoption_info(core.offset(), None);
                if accepted {
                    info.input_accepted = start + bytes.len() as u64;
                }
                core.reconcile(&info);
                assert_eq!(handoff.lock().unwrap().position, accepted.then_some(start));
                assert_eq!(core.has_inherited(), accepted);
                assert!(!core.waits_to_send());
                assert_eq!(core.intents.len(), usize::from(accepted));
            });
        }
    }

    /// Stop just before the connection takes a compact whose position
    /// the host has saved. Start above zero so a lost position cannot
    /// pass for a fresh host's first write.
    fn saved_compact() -> (DirectAgentHandle, Arc<Mutex<CompactHandoff>>) {
        let handoff = Arc::new(Mutex::new(CompactHandoff::default()));
        let (handle, _) = offering_with_handoff(handoff.clone());
        with_core(&handle, |core| {
            core.on_viewer_input(
                DirectAgentInput::Compact {
                    request_id: "mine".into(),
                    run: core.run_id.unwrap(),
                    conversation: core.conversation,
                },
                5,
            )
            .unwrap();
            assert!(core.assign(100));
            core.recorded_through(core.input_mark());
            assert_eq!(core.intents.len(), 1);
            assert_eq!(core.intents[0].kind, OutboundKind::Compact);
            assert_eq!(core.intents[0].delivery, Delivery::Assigned { start: 100 });
            assert_eq!(handoff.lock().unwrap().position, Some(100));
            assert!(core.status().compacting);
        });
        (handle, handoff)
    }

    /// An output record can predate every one of these deliveries.
    /// That fact alone cannot authorize removing host-owned bytes.
    #[test]
    fn only_local_compacts_are_withdrawable() {
        let (handle, _) = saved_compact();
        with_core(&handle, |core| {
            for (delivery, expected) in [
                (Delivery::Unassigned, Some(0)),
                (Delivery::Assigned { start: 100 }, Some(0)),
                (Delivery::Handing { start: 100 }, None),
                (
                    Delivery::Inherited {
                        start: 100,
                        unwritten_through: Some(123),
                    },
                    None,
                ),
            ] {
                core.intents[0].delivery = delivery;
                assert_eq!(core.unsent_through(123), [OutboundKind::Compact]);
                assert_eq!(core.withdrawable_compact(), expected);
            }
        });
    }

    /// A deadline can expire during a checkpoint. The handoff must
    /// leave the bytes with the runtime for the next deadline step to
    /// withdraw, including the driver's saved position.
    #[test]
    fn overdue_compact_never_reaches_handoff() {
        let (handle, handoff) = saved_compact();
        handoff.lock().unwrap().deadline_ms = Some(6);
        assert_eq!(
            with_core(&handle, |core| core.driver_deadline_ms()),
            Some(6)
        );
        assert!(matches!(take_input(&handle.shared, 100), Ok(None)));
        with_core(&handle, |core| {
            assert!(core.has_unsent());
            core.settle_driver_deadline(6);
            assert_eq!(
                core.driver.view().meta.compact.unwrap().status,
                CompactStatus::Uncertain
            );
            assert!(core.intents.is_empty());
            assert!(handoff.lock().unwrap().position.is_none());
        });
    }

    /// The connection can refuse a write locally after taking it. A
    /// later answer must still go out at the position the compact never
    /// occupied, with neither a retry nor a lingering Running state.
    #[test]
    fn local_compact_refusal_reassigns_the_following_answer() {
        let (handle, handoff) = saved_compact();
        let answer = with_core(&handle, |core| {
            let mut out = Effects::observed(6);
            out.send(
                OutboundKind::PermissionAnswer,
                &serde_json::json!({"answer": true}),
            );
            core.apply(out, 6);
            assert!(core.assign(100));
            core.recorded_through(core.input_mark());
            assert_eq!(core.intents[1].delivery.start(), core.intents[0].end());
            core.intents[1].bytes.clone()
        });
        let Ok(Some((start, _))) = take_input(&handle.shared, 100) else {
            panic!("expected the compact at the head of the journal");
        };
        with_core(&handle, |core| {
            core.refused_input(start, 7);
            assert_eq!(
                core.driver.view().meta.compact.unwrap().status,
                CompactStatus::Failed
            );
            assert!(handoff.lock().unwrap().position.is_none());
            assert_eq!(core.intents.len(), 1);
            assert_eq!(core.intents[0].delivery, Delivery::Unassigned);
            assert!(core.assign(start));
            assert_eq!(core.next_unsent(), Some((start, answer)));
            assert!(handoff.lock().unwrap().position.is_none());
        });
    }

    /// Failure can withdraw the whole unsent suffix before the compact
    /// has settled. Its position must disappear from both records.
    #[test]
    fn withdrawing_unsent_compact_forgets_its_position() {
        let (handle, handoff) = saved_compact();
        with_core(&handle, |core| {
            core.withdraw_unsent();
            assert!(core.intents.is_empty());
            assert!(handoff.lock().unwrap().position.is_none());
        });
    }

    /// An optional form and a gap in background coverage leave the
    /// session list Idle. Neither establishes the quiet conversation
    /// required by Compact. A staged model needs a real message first.
    #[test]
    fn compact_checks_work_that_idle_status_cannot_rule_out() {
        let (handle, _) = offering();
        with_core(&handle, |core| {
            let check = |view: &DriverView| {
                core.check_compact("mine", core.run_id.unwrap(), core.conversation, view)
            };
            let mut view = core.driver.view();
            check(&view).expect("ready and idle");
            view.subagents.incomplete = true;
            assert!(check(&view).is_err());
            view.subagents.incomplete = false;
            view.subagents.background_count = 1;
            assert!(check(&view).is_err());
            view.subagents.background_count = 0;
            view.meta.selection_phase =
                Some(farhelm_proto::direct_agent::SelectionPhase::NextStart);
            assert!(check(&view).unwrap_err().contains("new turn"));
            // Checking can still settle. An unverified attempt alone
            // has no pending reply, so waiting needn't help.
            view.meta.unverified = Some(farhelm_proto::direct_agent::UnverifiedSelection {
                model: "other".into(),
                effort: None,
            });
            view.meta.selection_phase = Some(farhelm_proto::direct_agent::SelectionPhase::Checking);
            assert!(check(&view).unwrap_err().contains("Wait for"));
            view.meta.selection_phase = None;
            assert!(check(&view).unwrap_err().contains("Choose the model again"));
            view.meta.unverified = None;
            view.pending_questions.push(
                serde_json::from_value(serde_json::json!({
                    "request_id":"form", "blocking":false, "message":"Choose a title",
                    "fields":[{"id":"title","title":"Title","required":false,"kind":{"t":"text"}}]
                }))
                .unwrap(),
            );
            assert!(check(&view).unwrap_err().contains("requests"));
        });
    }

    /// A client cannot enable Compact on a live ACP host by submitting
    /// the wire action directly. No slash command should reach the agent.
    #[test]
    fn unsupported_compact_never_sends_a_prompt() {
        let mut core = idle_with_history();
        let run = FailedRun::Id([2; 16]);
        core.run_id = Some(run);
        let before = core.snapshot();
        assert_eq!(core.status().phase, DriverPhase::Ready);
        assert!(core.intents.is_empty());
        let request = DirectAgentInput::Compact {
            request_id: "mine".into(),
            run,
            conversation: core.conversation,
        };
        assert!(
            core.on_viewer_input(request, 10)
                .unwrap_err()
                .contains("unavailable")
        );
        assert!(core.intents.is_empty());
        assert_eq!(before, core.snapshot());
    }

    /// The old format has no independent permission history. Even if
    /// adoption emits no changes, a later restrictive report cannot erase
    /// the evidence the first viewer saw in its snapshot.
    #[test]
    fn permission_adoption_remembers_legacy_warnings() {
        let saved = checkpoint::decode(include_bytes!(
            "../../../tests/fixtures/direct-agent-checkpoint/v13/mid-turn.blob"
        ))
        .unwrap();
        assert!(saved.permission_history.is_none());
        let (base, protocol) = crate::direct_agent::restore_driver(
            AgentKind::AntigravityAcp,
            &saved.protocol,
            saved.driver.clone(),
        )
        .unwrap();
        let (_, offer) = offering();
        offer.lock().unwrap().summary.observed_unrestricted = true;
        let driver = Box::new(Offering {
            base,
            offer: offer.clone(),
            compact: None,
            handoff: Default::default(),
        });
        let core = Core::restore(saved, 0, driver, protocol).unwrap();
        assert!(core.permission_history.unwrap().observed_unrestricted);
        let handle = serving(core);
        offer.lock().unwrap().summary.possible_bypass = true;
        handle.attach().unwrap();
        let mut current = offer.lock().unwrap();
        current.summary.observed_unrestricted = false;
        current.summary.possible_bypass = false;
        drop(current);
        with_core(&handle, |core| {
            core.publish_offer(true);
            let summary = core.listed_permissions().unwrap();
            assert!(summary.observed_unrestricted && summary.possible_bypass);
            let history = core.checkpoint_body().runtime.permission_history.unwrap();
            assert!(history.observed_unrestricted && history.possible_bypass);
        });
    }

    /// Recording the launch warning changes history on the first read.
    /// The same attachment must still be able to use that first offer
    /// even when no more events will arrive until a choice is made.
    #[test]
    fn permission_first_bypass_offer_remains_usable() {
        for at_attach in [true, false] {
            let (handle, offer) = offering();
            offer.lock().unwrap().summary.launch_bypass = at_attach;
            let (_, _, seen, _) = handle.attach().unwrap();
            if !at_attach {
                offer.lock().unwrap().summary.launch_bypass = true;
                with_core(&handle, |core| core.note_offer());
            }
            let binding = with_core(&handle, |core| core.live_offer().unwrap().binding.unwrap());
            handle.permission_offer(seen, binding).unwrap();
        }
    }

    /// A staged grant belongs to one viewer. The replacement must wait for
    /// its withdrawal, even when the first checkpoint has already succeeded.
    #[test]
    fn permission_takeover_waits_for_expiry() {
        let (handle, offer) = offering();
        let (_, _, seen, _) = handle.attach().unwrap();
        let binding = with_core(&handle, |core| core.live_offer().unwrap().binding.unwrap());
        handle.permission_offer(seen, binding).unwrap();
        let change = PermissionChange {
            request: [3; 16],
            binding,
            target: PermissionTarget::Choose("full".into()),
        };
        let mut receipt = handle.change_permission(seen, change.clone()).unwrap();
        assert!(handle.change_permission(seen, change.clone()).is_err());
        with_core(&handle, |core| core.recorded_through(core.input_mark()));
        receipt.try_recv().unwrap();
        assert!(handle.permission_offer(seen, binding).is_err());
        assert!(handle.attach().is_err());
        assert!(offer.lock().unwrap().pending.is_none());
        assert!(handle.attach().is_err());
        with_core(&handle, |core| core.recorded_through(core.input_mark()));
        publish(&handle);
        // No replacement has attached yet. The first viewer must be able
        // to act on the revised offer even if the second never retries.
        let renewed = with_core(&handle, |core| core.live_offer().unwrap().binding.unwrap());
        assert_eq!(renewed.viewer, binding.viewer);
        assert_ne!(renewed.revision, binding.revision);
        handle.permission_offer(seen, renewed).unwrap();
        let (DirectAgentOutput::Snapshot(snapshot), _, _, _) = handle.attach().unwrap() else {
            unreachable!()
        };
        assert!(snapshot.transcript.iter().any(|event| matches!(event,
            DirectAgentOutput::Notice { kind: NoticeKind::Warning, text } if text.contains("permission change expired")
        )));
        let fresh = with_core(&handle, |core| core.live_offer().unwrap().binding.unwrap());
        assert_ne!(fresh.viewer, binding.viewer);
        assert!(handle.change_permission(seen, change.clone()).is_err());
        assert!(
            handle
                .change_permission(
                    seen,
                    PermissionChange {
                        binding: fresh,
                        ..change
                    }
                )
                .is_err()
        );
    }

    /// Stop can intervene after the viewer checks the offer. Neither a
    /// fresh preflight nor a change using the old binding may get through.
    /// A failed Stop leaves that same choice available for a retry.
    #[test]
    fn stop_refuses_permission_changes_after_preflight() {
        let (handle, offer) = offering();
        let (_, _, seen, _) = handle.attach().unwrap();
        let binding = with_core(&handle, |core| {
            core.recorded_through(core.input_mark());
            core.live_offer().unwrap().binding.unwrap()
        });
        handle.permission_offer(seen, binding).unwrap();
        let change = || PermissionChange {
            request: [4; 16],
            binding,
            target: PermissionTarget::Choose("full".into()),
        };
        let (_, guard) = handle.begin_stop(|_| true);
        let guard = guard.expect("live agent");
        assert_eq!(
            handle.permission_offer(seen, binding).unwrap_err(),
            STOPPING
        );
        assert_eq!(
            handle.change_permission(seen, change()).unwrap_err(),
            STOPPING
        );
        assert!(offer.lock().unwrap().pending.is_none());
        drop(guard);
        let _receipt = handle.change_permission(seen, change()).unwrap();
        assert!(offer.lock().unwrap().pending.is_some());
    }

    /// Closing ends the wait for an answer. Even when the driver has
    /// dispatched the request, the last save must cover the user's input.
    #[test]
    fn permission_close_preserves_the_save_mark() {
        let (handle, offer) = offering();
        let (_, _, seen, _) = handle.attach().unwrap();
        let binding = with_core(&handle, |core| {
            core.recorded_through(core.input_mark());
            assert!(!core.needs_stop_checkpoint());
            core.live_offer().unwrap().binding.unwrap()
        });
        let mut receipt = handle
            .change_permission(
                seen,
                PermissionChange {
                    request: [4; 16],
                    binding,
                    target: PermissionTarget::Choose("full".into()),
                },
            )
            .unwrap();
        offer.lock().unwrap().pending.as_mut().unwrap().dispatched = true;
        handle.close();
        assert!(matches!(
            receipt.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Closed)
        ));
        with_core(&handle, |core| {
            assert!(!core.permission_unsaved());
            assert!(core.needs_stop_checkpoint());
            core.recorded_through(core.input_mark());
            assert!(!core.needs_stop_checkpoint());
        });
    }

    /// No attachment survives adoption. A remote prompt can arrive
    /// before the first new viewer, so the restored driver must already
    /// have lost its staged choice. Dispatched work still needs its reply.
    #[test]
    fn permission_restore_expires_only_undispatched_choices() {
        for dispatched in [false, true] {
            let (_, offer) = offering();
            offer.lock().unwrap().pending = Some(PendingPermissionChange {
                request: [4; 16],
                choice: "full".into(),
                dispatched,
            });
            let adopt = |original: &mut Core| {
                let saved =
                    checkpoint::decode(&checkpoint::encode(original.checkpoint_body())).unwrap();
                let (base, protocol) = crate::direct_agent::restore_driver(
                    AgentKind::AntigravityAcp,
                    &saved.protocol,
                    saved.driver.clone(),
                )
                .unwrap();
                let driver = Box::new(Offering {
                    base,
                    offer: offer.clone(),
                    compact: None,
                    handoff: Default::default(),
                });
                Core::restore(saved, original.offset(), driver, protocol).unwrap()
            };
            let mut core = adopt(&mut idle_with_history());
            assert_eq!(offer.lock().unwrap().pending.is_some(), dispatched);
            assert_eq!(core.permission_unsaved(), !dispatched);
            let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
                unreachable!()
            };
            assert_eq!(snapshot.transcript.iter().any(|event| matches!(event,
                DirectAgentOutput::Notice { kind: NoticeKind::Warning, text } if text.contains("permission change expired")
            )), !dispatched);
            if !dispatched {
                // A second adoption from the saved withdrawal must show the
                // warning exactly once even though no staged choice remains.
                let restored = adopt(&mut core);
                let DirectAgentOutput::Snapshot(replayed) = restored.snapshot() else {
                    unreachable!()
                };
                assert_eq!(replayed.transcript.iter().filter(|event| matches!(event,
                    DirectAgentOutput::Notice { kind: NoticeKind::Warning, text } if text.contains("permission change expired")
                )).count(), 1);
                assert!(core.on_input(identified("early"), 5).is_err());
                let handle = serving(core);
                assert!(handle.attach().is_err());
                with_core(&handle, |core| core.recorded_through(core.input_mark()));
                handle.attach().unwrap();
                assert!(offer.lock().unwrap().pending.is_none());
            }
        }
    }

    /// A hidden restore target cannot authorize a generic clear.
    /// Offer an alternative when no typed confirmation is possible.
    /// Choices that can't be made now don't stop a review of the restore,
    /// so only a refused clear may say to try later.
    #[test]
    fn permission_clear_requires_a_reviewable_restore() {
        let (handle, offer) = offering();
        let (_, _, seen, _) = handle.attach().unwrap();
        let mut modes = offer.lock().unwrap();
        modes.restore_on_clear = Some(modes.choices[0].clone());
        modes.unavailable = Some("Busy".into());
        drop(modes);
        let clear = || {
            handle
                .viewer_input(seen, DirectAgentInput::NewConversation)
                .unwrap_err()
        };
        assert!(clear().contains("Type /clear"));
        offer.lock().unwrap().clear_unavailable = Some("Busy".into());
        assert!(clear().contains("Try clearing later"));
        let mut modes = offer.lock().unwrap();
        modes.unavailable = None;
        modes.clear_unavailable = None;
        modes.choices[0].id.clear();
        drop(modes);
        assert!(clear().contains("Start a new session"));
    }

    /// A malformed list disables writes without erasing negative evidence.
    /// A plain prompt retraction, in contrast, has no bearing on the shield.
    #[test]
    fn permission_invalid_offer_latches_unrestricted_report() {
        let (handle, offer) = offering();
        handle.attach().unwrap();
        with_core(&handle, |core| {
            core.unsaved_queue_change = Some(core.input_mark());
            assert!(core.listed_permissions().unwrap().guarded(false));
            let mut invalid = offer.lock().unwrap();
            invalid.choices[0].id.clear();
            drop(invalid);
            core.note_offer();
            assert!(!core.listed_permissions().unwrap().guarded(false));
            let mut invalid = offer.lock().unwrap();
            invalid.summary.observed_unrestricted = true;
            drop(invalid);
            core.note_offer();
            let disabled = core.live_offer().unwrap();
            assert!(disabled.binding.is_none() && disabled.choices.is_empty());
            assert!(disabled.unavailable.is_some());
            assert!(core.permission_history.unwrap().observed_unrestricted);
            let mut repaired = offer.lock().unwrap();
            repaired.choices[0].id = "new".into();
            repaired.summary.observed_unrestricted = false;
            drop(repaired);
            core.note_offer();
            assert!(core.listed_permissions().unwrap().observed_unrestricted);
        });
    }
}

/// Give connection tests the same controllable driver as the save
/// and takeover tests without starting a separate host process.
pub(crate) fn permission_runtime() -> DirectAgentHandle {
    permission_tests::offering().0
}

/// The test runtime has no background writer. Wait for admission to
/// wake it before simulating either a covering save or a lost sender.
pub(crate) async fn finish_permission_save(handle: &DirectAgentHandle, saved: bool) {
    tokio::time::timeout(WAIT, handle.shared.wake.notified())
        .await
        .expect("permission change woke runtime");
    with_core(handle, |core| {
        assert!(core.saving_permission.is_some());
        if saved {
            core.recorded_through(core.input_mark());
        }
    });
    if !saved {
        handle.close();
    }
}

/// A save already on its way to the host when a choice arrives cannot
/// acknowledge it. Until the covering save, neither a fresh snapshot nor
/// a new prompt may get ahead of the choice.
#[test]
fn permission_receipt_waits_for_the_covering_checkpoint() {
    let handle = serving(idle_with_history());
    let (_, _, seen, _) = handle.attach().unwrap();
    let (send, mut receipt) = tokio::sync::oneshot::channel();
    with_core(&handle, |core| {
        let earlier = core.input_mark();
        core.saving_permission = Some((earlier, send));
        core.next_input_seq += 1;
        core.recorded_through(earlier);
        assert!(core.queue_change_unsaved());
    });
    assert!(matches!(
        receipt.try_recv(),
        Err(tokio::sync::oneshot::error::TryRecvError::Empty)
    ));
    assert!(handle.attach().is_err());
    assert!(
        handle
            .viewer_input(seen, DirectAgentInput::NewConversation)
            .unwrap_err()
            .contains("save the permission change")
    );
    with_core(&handle, |core| core.recorded_through(core.input_mark()));
    receipt.try_recv().unwrap();
    handle.attach().unwrap();
}

/// A prompt can start a turn before the runtime publishes its next status.
/// Stop has to see that turn in the core while the listing still says Idle.
/// Unlike Restart, it leaves the runtime open for the transcript.
#[test]
fn stop_sees_a_turn_before_the_runtime_publishes_it() {
    let handle = serving(idle_with_history());
    assert_eq!(handle.status().session_status(), SessionStatus::Idle);
    with_core(&handle, |core| {
        core.on_input(identified("next"), 5).expect("accept prompt");
        assert!(core.status().turn.is_some(), "the new turn started");
    });
    assert_eq!(handle.status().session_status(), SessionStatus::Idle);
    let (reading, guard) = handle.begin_stop(|status| {
        !status
            .session_status()
            .reports_work(status.has_background_work())
    });
    assert_eq!(reading.agent_running(), Some(true));
    assert_eq!(reading.session_status(), SessionStatus::Running);
    assert!(guard.is_none());
    assert!(!handle.is_closed());
    handle.input(identified("another")).expect("Stop refused");
}

/// A service test cannot time the gap between the sweep and the exit
/// event. The committed reservation survives both and records which
/// decision the handler made even if the event arrived first.
#[cfg(target_os = "linux")]
pub(crate) fn stop_committed(handle: &DirectAgentHandle) -> bool {
    handle.shared.state.lock().unwrap().stopping
}

/// A prompt arriving after the idle check would otherwise start work
/// under a Stop that never asked to interrupt it. The decision and the
/// reservation share the input lock. Until a failed Stop lets go, neither
/// input path can accept a prompt, but viewers can still read the run.
#[test]
fn stop_reserves_input_without_closing_the_transcript() {
    let handle = serving(idle_with_history());
    let (_, mut viewer, seen, _) = handle.attach().unwrap();
    let (tx, _rx) = mpsc::channel(1);
    let (reading, guard) = handle.begin_stop(|status| {
        // No runtime task in this fixture can hold the lock for us.
        assert!(matches!(
            handle.shared.state.try_lock(),
            Err(std::sync::TryLockError::WouldBlock)
        ));
        status.session_status() == SessionStatus::Idle
    });
    assert_eq!(reading.agent_running(), Some(true));
    assert_eq!(reading.session_status(), SessionStatus::Idle);
    let guard = guard.expect("an idle run can stop");
    let refusal = "The session is stopping, so nothing was sent.";
    assert_eq!(
        handle.viewer_input_with_refusals(seen, identified("viewer"), tx.downgrade()),
        Err(refusal.into())
    );
    assert_eq!(handle.input(identified("remote")), Err(refusal.into()));
    with_core(&handle, |core| {
        assert!(core.record.get("viewer").is_none());
        assert!(core.record.get("remote").is_none());
        assert!(core.intents.is_empty());
    });
    let (DirectAgentOutput::Snapshot(snapshot), _, _, _) = handle.attach().unwrap() else {
        panic!("expected the transcript during Stop");
    };
    assert!(said(&snapshot.transcript).contains("old reply"));
    assert!(!viewer_ended(&mut viewer));

    drop(guard);
    handle
        .input(identified("remote"))
        .expect("retry after failure");
    assert_eq!(handle.status().session_status(), SessionStatus::Running);
}

/// Reaping the child can finish before the runtime sees its exit. A
/// retry must leave the first Stop's reservation in place. Once the exit
/// arrives, both the original viewer and a new reader can see the end of
/// the run, and the refusal tells the sender that the agent has ended.
#[test]
fn a_committed_stop_keeps_input_blocked_until_exit() {
    let handle = serving(idle_with_history());
    let (_, mut viewer, seen, _) = handle.attach().unwrap();
    let (_, guard) = handle.begin_stop(|status| status.session_status() == SessionStatus::Idle);
    guard.expect("idle run").commit();
    let (reading, retry) = handle.begin_stop(|_| true);
    assert_eq!(reading.agent_running(), Some(true));
    assert!(retry.is_none());
    drop(retry);
    assert_eq!(
        handle.viewer_input(seen, identified("late")),
        Err("The session is stopping, so nothing was sent.".into())
    );
    handle.attach().expect("a reader before Exit");
    with_core(&handle, |core| {
        core.on_exited(ChildExit::Signal(15), 6, false)
    });
    publish(&handle);
    let exited = |event: &DirectAgentOutput| matches!(event, DirectAgentOutput::Exited { .. });
    assert!(viewer.try_recv().expect("live exit").iter().any(exited));
    let (DirectAgentOutput::Snapshot(snapshot), _, _, _) = handle.attach().unwrap() else {
        panic!("expected the final transcript");
    };
    assert!(said(&snapshot.transcript).contains("old reply"));
    assert!(snapshot.transcript.iter().any(exited));
    assert_eq!(
        handle.input(identified("after")),
        Err("the agent is no longer running".into())
    );
}

/// A waiting prompt can be taken back even after a committed Stop.
/// A key that could cancel the active turn must stay blocked. Reusing
/// the prompt ID across installs must never let a stale viewer retract it.
#[test]
fn a_stop_reservation_allows_only_queue_local_stops() {
    for committed in [false, true] {
        for retract in [
            take_back("held"),
            stop_send("held", Some(IfWaiting::TakeBack)),
        ] {
            let mut core = idle_with_history();
            queue_behind_question(&mut core);
            let turn = core.status().turn.unwrap().turn;
            let pending = core.intents.len();
            let handle = serving(core);
            let (_, _, seen, _) = handle.attach().unwrap();
            let (_, guard) =
                handle.begin_stop(|status| status.session_status() == SessionStatus::Waiting);
            let mut guard = Some(guard.expect("Stop allowed while waiting"));
            if committed {
                guard.take().unwrap().commit();
            }

            let stale = CoreInstall(seen.0.wrapping_sub(1));
            handle.viewer_input(stale, take_back("held")).unwrap();
            handle.viewer_input(seen, stop_send("held", None)).unwrap();
            with_core(&handle, |core| assert_eq!(oldest_held_id(core), "held"));
            for cancel in [
                stop(turn),
                stop_send("working", Some(IfWaiting::TakeBack)),
                stop_send("held", Some(IfWaiting::Turn(turn))),
            ] {
                assert_eq!(
                    handle.viewer_input(seen, cancel),
                    Err("The session is stopping, so nothing was sent.".into())
                );
            }
            handle.viewer_input(seen, retract).unwrap();
            with_core(&handle, |core| {
                assert!(snapshot_queue(core).is_empty());
                assert_eq!(
                    core.record.get("held").unwrap().state,
                    PromptState::TakenBack
                );
                assert_eq!(core.intents.len(), pending, "nothing sent to the agent");
                assert_eq!(core.status().turn.unwrap().turn, turn);
            });
            drop(guard);
        }
    }
}

/// Why: a switch the agent accepted moments before its host died was lost
/// with the run when no tick had saved it yet, and the next plain Restart
/// went back to the older model without a word (R-K32D7, R-A6JEC). The
/// store takes a pair only at a later position than the one it holds
/// (R-ZRWZT), so the position has to survive with the choice.
///
/// Specified: retiring a run, for a host that is gone and for one refused
/// for good, leaves the handle offering exactly the pair and position it
/// offered before: an accepted switch's; the same one after a `/clear` the
/// agent has not answered, and after one whose new conversation, with other
/// settings, no checkpoint holds yet; and none for a run with no switch.
#[test]
fn a_retired_run_keeps_its_unsaved_model_choice() {
    let clearing = || {
        let mut core = switched_to_b();
        core.on_input(DirectAgentInput::NewConversation, 6)
            .expect("an idle session clears");
        core.recorded_through(core.input_mark());
        assert_eq!(core.settled_config_overrides(), None, "premise: clearing");
        core
    };
    let opened_elsewhere = || {
        let mut core = clearing();
        stdout(
            &mut core,
            &agent_line(serde_json::json!({
                "jsonrpc": "2.0", "id": 3, "result": {"sessionId": "s2", "configOptions": []}
            })),
            7,
        );
        assert!(core.opening_unsaved(), "premise: the switch is unsaved");
        core
    };
    for link in [Link::Gone, refused_for_good()] {
        for (name, core, model) in [
            ("a switch", switched_to_b(), Some("b")),
            ("a switch, then a clear", clearing(), Some("b")),
            ("a clear not yet saved", opened_elsewhere(), Some("b")),
            ("no switch", idle_with_history(), None),
        ] {
            let handle = serving(core);
            let offered = handle.settled_config_overrides();
            assert_eq!(
                offered.as_ref().and_then(|pair| pair.model.as_deref()),
                model,
                "premise: {name}"
            );
            assert_eq!(
                offered.as_ref().is_some_and(|pair| pair.accepted_at > 0),
                model.is_some(),
                "premise: {name} has a position to keep"
            );
            retire(&handle.shared, link.clone());
            assert!(handle.shared.state.lock().expect("state").core.is_none());
            assert_eq!(
                handle.settled_config_overrides(),
                offered,
                "{name}, {link:?}"
            );
        }
    }
}

/// Why: a launch that never started is often classified only after its
/// host has gone, and its error quotes what the agent last wrote to stderr
/// (R-NB4RF, R-2SM19). That text went with the run, so the error lost the
/// only line saying why the agent failed.
///
/// Specified: a run that wrote two stderr lines gives both, in order,
/// before and after it is retired, for a host that is gone and for one
/// refused for good. A runtime that never held a run gives none, retired or
/// not.
#[test]
fn a_retired_run_keeps_its_last_error_output() {
    for link in [Link::Gone, refused_for_good()] {
        let mut core = core();
        core.begin(1);
        let at = core.offset();
        core.on_output(at, Stream::Stderr, b"first\nagent: cannot start\n", 2);
        let handle = serving(core);
        let expected = Some("first\nagent: cannot start");
        assert_eq!(handle.stderr_tail_text().as_deref(), expected, "premise");
        retire(&handle.shared, link.clone());
        assert_eq!(handle.stderr_tail_text().as_deref(), expected, "{link:?}");

        let empty = DirectAgentHandle::reporting(DirectStatus {
            link: Link::Connecting,
            core: None,
            refused_before: false,
        });
        assert_eq!(empty.stderr_tail_text(), None);
        retire(&empty.shared, link);
        assert_eq!(empty.stderr_tail_text(), None);
    }
}

/// Why: once the run is dropped, nothing publishes its status again, and
/// everything later read about it (the conversation to save, its exit, the
/// YOLO marker) comes from the last one published. That one can trail the
/// run: a checkpoint makes a cleared conversation reportable just before a
/// send fails, and the connection ends before the next publish (R-K32D7,
/// R-BWGME).
///
/// Specified: a run whose cleared conversation was saved since its status
/// was last published is retired. One change of the status then carries
/// both the gone link and the run's final status, naming that conversation.
/// With no run to drop, the published run status stays and only the link
/// changes.
#[test]
fn retiring_a_run_publishes_its_final_status_with_the_link() {
    let mut core = idle_with_history();
    core.on_input(DirectAgentInput::NewConversation, 5)
        .expect("an idle session clears");
    core.recorded_through(core.input_mark());
    stdout(&mut core, first_clear_answer(true), 6);
    let handle = serving(core);
    let published = |handle: &DirectAgentHandle| {
        let status = handle.status();
        status.core.expect("a published run").conversation
    };
    assert_eq!(published(&handle), None, "premise: withheld until saved");
    let last = with_core(&handle, |core| {
        core.recorded_through(core.input_mark());
        core.status()
    });
    assert_eq!(last.conversation.as_deref(), Some("s2"), "premise: saved");
    assert_eq!(published(&handle), None, "premise: not yet published");

    let mut statuses = handle.subscribe_status();
    statuses.borrow_and_update();
    retire(&handle.shared, Link::Gone);
    assert!(statuses.has_changed().expect("the runtime is there"));
    let expected = DirectStatus {
        link: Link::Gone,
        core: Some(last),
        refused_before: false,
    };
    assert_eq!(*statuses.borrow_and_update(), expected);

    retire(&handle.shared, refused_for_good());
    assert_eq!(
        handle.status(),
        DirectStatus {
            link: refused_for_good(),
            ..expected
        }
    );
}

/// What a status subscriber can see of the run at the very moment the
/// runtime wakes it: a waker, so it runs inside the publish itself rather
/// than whenever a scheduler gets to a waiting task.
struct SeenWhenWoken {
    shared: Arc<Shared>,
    /// For each wake, whether a gone link could be read beside a run.
    run_in_reach: Mutex<Vec<bool>>,
}

impl std::task::Wake for SeenWhenWoken {
    fn wake(self: Arc<Self>) {
        // Every reader of the run takes the state lock. Held here, it makes
        // that reader wait until the step is over, so nothing is in reach.
        let in_reach = match self.shared.state.try_lock() {
            Ok(state) => state.core.is_some(),
            Err(std::sync::TryLockError::WouldBlock) => false,
            Err(std::sync::TryLockError::Poisoned(_)) => panic!("poisoned state"),
        };
        self.run_in_reach.lock().expect("seen").push(in_reach);
    }
}

/// Why: the link used to read gone a moment before the run was dropped. A
/// Restart decided in between saw an ended agent and carried the gone
/// host's transcript, which a Restart must not (R-KTME5), or was refused
/// over a conversation that would never be saved.
///
/// Specified: a status subscriber woken by a run's retirement never has the
/// run in reach at that moment. What it then reads is a gone link, no
/// transcript and no conversation, and the prompt the run still held.
#[test]
fn a_reader_woken_by_a_gone_host_never_finds_its_run() {
    let mut core = idle_with_history();
    queue_behind_question(&mut core);
    let handle = serving(core);
    assert!(
        !handle.carried_run().transcript.is_empty(),
        "premise: there is a transcript to find"
    );
    let seen = Arc::new(SeenWhenWoken {
        shared: Arc::clone(&handle.shared),
        run_in_reach: Mutex::default(),
    });
    let waker = std::task::Waker::from(Arc::clone(&seen));
    let mut context = std::task::Context::from_waker(&waker);
    let mut statuses = handle.subscribe_status();
    let mut changed = std::pin::pin!(statuses.changed());
    assert!(
        changed.as_mut().poll(&mut context).is_pending(),
        "premise: the subscriber is waiting"
    );

    retire(&handle.shared, Link::Gone);
    assert!(changed.as_mut().poll(&mut context).is_ready());
    assert_eq!(*seen.run_in_reach.lock().expect("seen"), [false]);
    assert_eq!(handle.status().link, Link::Gone);
    let carried = handle.carried_run();
    assert!(carried.transcript.is_empty(), "{:?}", carried.transcript);
    assert_eq!(carried.conversation, None);
    let (_, list) = carried.prompts.unwrap();
    assert!(list.0.iter().any(|p| p.text.as_deref() == Some("held")));
}

/// A core whose agent opened conversation `id` and is ready, for tests
/// that only need the conversation the runtime's status reports.
fn opened_in(id: &str) -> Core {
    let mut core = core();
    core.begin(1);
    let opening = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{{\"agentCapabilities\":{{\"sessionCapabilities\":{{\"resume\":{{}}}}}}}}}}\n\
         {{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{{\"sessionId\":\"{id}\"}}}}\n"
    );
    stdout(&mut core, opening.as_bytes(), 2);
    assert_eq!(
        core.status().conversation.as_deref(),
        Some(id),
        "premise: the core reports the conversation it opened"
    );
    core
}

/// Why: the triage of `trailing-clear-stale-capture`. Both the input handle
/// and the host task publish the core's status. A publish that read the
/// core and sent what it read only after releasing the state lock could
/// land after a newer one: a conversation a `/clear` had just opened was
/// replaced in the status by the one it left, and the store, which commits
/// the captured conversation from that status, could write the old one
/// back (`INTERNALS.md`, R-K32D7).
///
/// Specified: with the runtime's core in conversation `s1`, a publish that
/// has read `s1` is not overtaken. A second publisher swaps in a core in
/// `s2` and publishes it, at that moment if it can take the state lock and
/// after the first publish otherwise; either way the status ends on `s2`,
/// the conversation the core reached last.
#[test]
fn a_publish_that_read_an_older_core_never_lands_after_a_newer_one() {
    let handle = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Connected,
        core: None,
        refused_before: false,
    });
    handle.shared.state.lock().expect("state").core = Some(opened_in("s1"));
    let probed = std::rc::Rc::new(std::cell::Cell::new(false));
    let overtook = std::rc::Rc::new(std::cell::Cell::new(false));
    PUBLISH_PROBE.with(|probe| {
        let (probed, overtook) = (probed.clone(), overtook.clone());
        *probe.borrow_mut() = Some(Box::new(move |shared: &Shared| {
            probed.set(true);
            // The second publisher, run here if the lock that read `s1` is
            // free: the interleaving a preempted publisher would meet.
            let Ok(mut state) = shared.state.try_lock() else {
                return;
            };
            state.core = Some(opened_in("s2"));
            drop(state);
            refresh(shared);
            overtook.set(true);
        }));
    });
    refresh(&handle.shared);
    assert!(probed.get(), "premise: the publish reached the probe");
    // It could not get in above, so it runs now, after the first publish.
    if !overtook.get() {
        handle.shared.state.lock().expect("state").core = Some(opened_in("s2"));
        refresh(&handle.shared);
    }
    assert_eq!(
        handle
            .status()
            .core
            .and_then(|core| core.conversation)
            .as_deref(),
        Some("s2"),
        "the status ends on the conversation the core reached last"
    );
}

/// Why: a core a runtime keeps while it cannot talk to its host (a lost
/// connection, a reconnect catching up, a host refused for good) is not
/// kept current; an attach handed its snapshot would show a session that
/// nothing updates, and a reconnect would later end that viewer anyway
/// (R-05KGH, R-ZE9PQ).
///
/// Specified: with an idle core installed, an attach succeeds while
/// connected. With identical diagnostics, a lost connection stays
/// unclassified, an inconclusive folder check names the failed check,
/// and a newer saved conversation gets a lasting refusal.
#[test]
fn an_attach_is_served_only_while_connected() {
    let with_link = |link: Link| {
        let handle = DirectAgentHandle::reporting(DirectStatus {
            link,
            core: None,
            refused_before: false,
        });
        handle.shared.state.lock().expect("state").core = Some(idle_with_history());
        handle
    };
    assert!(with_link(Link::Connected).attach().is_ok());
    let refused = |link: Link| {
        with_link(link)
            .attach()
            .expect_err("refused while not connected")
    };
    assert!(!refused(Link::Connecting).lasting_refusal);
    let lost = refused(Link::Unavailable {
        retry_refusal: None,
        reason: "connection reset".to_string(),
        stopped: None,
        run_id: None,
    });
    assert!(
        !lost.lasting_refusal && lost.message.contains("right now"),
        "{lost:?}"
    );
    let check = refused(Link::Unavailable {
        retry_refusal: Some(NotServing::folder(&crate::hosts::HostsDirError::Io {
            what: "chat",
            path: "private".into(),
            source: std::io::ErrorKind::Interrupted.into(),
        })),
        reason: "connection reset".to_string(),
        stopped: None,
        run_id: None,
    });
    assert!(
        !check.lasting_refusal && check.message.contains("check the folder"),
        "{check:?}"
    );
    let stopped = refused(Link::Unavailable {
        retry_refusal: None,
        reason: "connection reset".to_string(),
        stopped: Some(Stopped::NewerCheckpoint),
        run_id: None,
    });
    assert!(
        stopped.lasting_refusal
            && stopped.message.contains("newer version")
            && stopped.message.contains("update Farhelm on this host")
            && !stopped.message.contains("connection reset"),
        "{stopped:?}"
    );
}

/// Only logs get protocol details. They need the host's own refusal text
/// too, since one code covers several faults. The user gets neither.
#[test]
fn only_logs_get_a_hosts_refusal_code_and_text() {
    for reason in [
        Unavailable::Malformed("987".into()),
        Unavailable::UnsupportedVersion(987),
    ] {
        let error = ConnectError::Unavailable { reason, peer: None };
        assert!(agent_connect_problem(&error).contains("987"));
        assert!(!connect_cause(&error).contains("987"));
    }
    let code = terminal_host::protocol::ErrorCode::NotAllowed;
    let message = "a second Read".to_owned();
    let connect = ConnectError::Unavailable {
        reason: Unavailable::Refused {
            code,
            message: message.clone(),
        },
        peer: None,
    };
    let request = ClientError::Host { code, message };
    assert_eq!(connect_cause(&connect), "it refused the connection");
    assert_eq!(
        request_cause(&request),
        "the agent process refused a request"
    );
    for failure in [
        Ended::connect_failed(&connect),
        Ended::request_failed(&request),
    ] {
        let Ended::Lost(diagnostic, explanation) = failure else {
            panic!("a rejected request still retries");
        };
        assert!(diagnostic.contains("NotAllowed"), "{diagnostic}");
        assert!(diagnostic.contains("a second Read"), "{diagnostic}");
        assert!(!explanation.contains("a second Read") && !explanation.contains("NotAllowed"));
    }
}

/// A chat can still answer after its agent exits. Retry messages should
/// explain the failed connection or history read without claiming that
/// the agent is alive or quoting private diagnostics.
#[test]
fn retrying_attach_explains_the_cause_without_private_details() {
    for (failure, expected) in [
        (
            Ended::connect_failed(&ConnectError::Busy { peer: None }),
            "busy",
        ),
        (Ended::request_failed(&ClientError::Timeout), "in time"),
        (
            Ended::connect_failed(&ConnectError::Unavailable {
                reason: Unavailable::NotAccepting,
                peer: None,
            }),
            "accepting connections",
        ),
        (
            Ended::replay_failed(Path::new("private"), ClientError::Closed),
            "conversation history",
        ),
        (
            Ended::request_failed(&ClientError::Malformed("private".into())),
            "reply",
        ),
    ] {
        let Ended::Lost(_, message) = failure else {
            panic!("a temporary failure must retry");
        };
        assert!(message.contains(expected), "{message}");
        assert!(!message.contains("private"));
        assert!(!message.contains("process") && !message.contains("running"));
    }
}

// ---- A fresh conversation (`/clear`) ---------------------------------------------

/// An idle core in conversation `s1` with one finished turn (the prompt
/// `first`, answered `old reply`), every message written, restored from a
/// checkpoint that marks earlier events omitted: what a `/clear` starts
/// from. Its agent advertises `session/load`, so the conversation it is in
/// is the one reported for capture (R-A6JEC). The next request id is 3.
fn idle_with_history() -> Core {
    let mut core = core();
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        2,
    );
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "first".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "history".to_string(),
        },
        3,
    )
    .expect("prompt");
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"method\":\"session/update\",\"params\":{\"sessionId\":\"s1\",\"update\":{\"sessionUpdate\":\"agent_message_chunk\",\"content\":{\"type\":\"text\",\"text\":\"old reply\"}}}}\n{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"stopReason\":\"end_turn\"}}\n",
        4,
    );
    core.assign(0);
    while let Some((start, bytes)) = core.next_unsent() {
        core.acknowledged(
            start + bytes.len() as u64,
            agent_host::protocol::InputOutcome::Written,
        );
    }
    let mut body = core.checkpoint_body();
    body.runtime.earlier_omitted = true;
    from_checkpoint(body, core.offset())
}

/// The adoption `Info` of a host whose output ends at `end` and whose
/// child has exited with `child_exit` (`None`: still running): what
/// `serve` judges a restored core against before it serves it
/// (`Core::caught_up_with`). Every other field is irrelevant to that.
fn adoption_info(end: u64, child_exit: Option<ChildExit>) -> Info {
    Info {
        host_pid: 1,
        child_pid: 2,
        child_exit,
        checkpoint_seq: 1,
        checkpoint_offset: 0,
        tail_start: 0,
        end,
        input_accepted: 0,
        input_written: 0,
        stdin: StdinState::Open,
        tag: Vec::new(),
    }
}

/// Rebuild from just what the host would store, without carrying over
/// the old core's transient knowledge of input or checkpoint acceptance.
fn from_checkpoint(body: CheckpointV1Out, offset: u64) -> Core {
    from_checkpoint_blob(&checkpoint::encode(body), offset)
}

/// Read the bytes a host returns, including the initial checkpoint when
/// no supervisor has taken over yet.
fn from_checkpoint_blob(blob: &[u8], offset: u64) -> Core {
    let restored = checkpoint::decode(blob).expect("decodes");
    let (driver, protocol) = crate::direct_agent::restore_driver(
        AgentKind::AntigravityAcp,
        &restored.protocol,
        restored.driver.clone(),
    )
    .expect("a driver");
    Core::restore(restored, offset, driver, protocol).expect("consistent prompt state")
}

// ---- Unusable saved permission choices -------------------------------------------

/// Model an older writer that offered Allow and Reject under distinct
/// viewer IDs but would have sent the same agent ID for both. Only the
/// driver stores the agent IDs, so the viewer events stay as written.
fn ambiguous_permission(mut core: Core, held: &[&str]) -> CheckpointV1Out {
    let mut request: serde_json::Value = serde_json::from_slice(PERMISSION_REQUEST).unwrap();
    request["params"]["toolCall"] = serde_json::json!({"toolCallId":"t1","title":"Edit notes"});
    request["params"]["options"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"optionId":"no","name":"Reject","kind":"reject_once"}));
    stdout(&mut core, &agent_line(request), 5);
    assert!(core.status().waiting);
    for text in held {
        core.on_input(crate::direct_agent::acp::tests::prompt(text), 6)
            .unwrap();
    }
    assert_eq!(snapshot_queue(&core), held);
    let mut body = core.checkpoint_body();
    body.driver["permissions"][0]["options"][1]["acp_id"] = serde_json::json!("yes");
    body
}

/// A full record can delay settlement with or without unread output.
/// The request must disappear from the ask bar at once, and input must
/// stay blocked even between resuming output and retrying the start step.
/// The cancel goes ahead of the held prompts, once, in the same record.
/// Its time is the retry that actually withdrew the request, even when
/// the preceding journal entries have no timestamps. The prompts it releases
/// open a turn, which dates the session's activity (R-R1Z4Y).
#[test]
fn saved_choices_wait_for_catch_up_and_room_before_releasing_prompts() {
    for deferred in [false, true] {
        let mut source = ready_core();
        all_written(&mut source);
        let mut core = from_checkpoint(ambiguous_permission(source, &["first", "next", "back"]), 0);
        assert!(core.intents.is_empty());
        let mut lines = flood("r", MAX_INTENTS - core.driver.step_bound().messages + 1);
        if deferred {
            lines.extend(agent_says("tail"));
            lines.push(b'\n');
        }
        let info = adoption_info(lines.len() as u64, None);
        core.reconcile(&info);
        stdout(&mut core, &lines, 7);
        assert_eq!(core.deferred(), deferred);
        assert_eq!(core.caught_up_with(&info), !deferred);
        assert!(!core.step_room());
        assert!(!core.begin(8));
        assert!(!core.status().waiting);
        assert_eq!(core.driver.open_work().waiting, 0);
        let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
            panic!("snapshot")
        };
        assert!(snapshot.pending_permissions.is_empty());
        assert!(
            snapshot
                .transcript
                .iter()
                .any(|event| matches!(event, DirectAgentOutput::PermissionRequested(_)))
        );
        core.on_input(take_back(&snapshot.queued_prompts[2].prompt_id), 9)
            .unwrap();
        assert_eq!(snapshot_queue(&core), ["first", "next"]);
        assert_eq!(
            core.on_input(identified("early"), 9).unwrap_err(),
            NOT_READING_INPUT
        );

        all_written(&mut core);
        if deferred {
            core.resume_output();
        }
        assert!(!core.deferred() && core.step_room());
        for input in [
            DirectAgentInput::NewConversation,
            identified("early"),
            stop(1),
        ] {
            assert_eq!(core.on_input(input, 10).unwrap_err(), NOT_READING_INPUT);
        }
        if deferred {
            let at = core.offset() as usize;
            stdout(&mut core, &lines[at..], 11);
        }
        assert!(core.caught_up_with(&info));
        assert!(core.last_activity_ms < 12, "nothing counted before");
        assert!(core.begin(12));
        assert!(core.begin(13));
        assert_eq!(core.last_activity_ms, 12);
        assert!(core.take_fresh().iter().any(|event| matches!(
            event,
            DirectAgentOutput::PermissionResolved {
                resolved_at_ms: Some(12),
                ..
            }
        )));
        assert_eq!(core.intents.len(), 2);
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&core.intents[0].bytes).unwrap(),
            serde_json::json!({"jsonrpc":"2.0","id":"ask-1","result":{"outcome":{"outcome":"cancelled"}}})
        );
        assert_eq!(prompts_in_record(&core), ["first\n\nnext"]);
    }
}

/// Restart can close the run after the loop checks for a close but
/// before it retries settlement. Even with room and no more journal
/// to read, the prompt must stay held and the copy for Restart frozen.
#[test]
fn a_closed_adoption_cannot_release_a_held_prompt() {
    let mut source = ready_core();
    all_written(&mut source);
    let mut core = from_checkpoint(ambiguous_permission(source, &["held"]), 0);
    let info = adoption_info(1, None);
    core.reconcile(&info);
    // Start at the point where the saved replies have drained but
    // the deferred last line still needs replay.
    core.defer_at(0);
    let handle = serving(core);
    let transcript = with_core(&handle, |core| {
        assert!(core.deferral_can_end() && !core.caught_up_with(&info));
        core.resume_output();
        stdout(core, b"\n", 7);
        assert!(core.caught_up_with(&info) && core.step_room());
        assert!(!core.ended() && core.driver.has_unsettled_restored());
        assert_eq!(snapshot_queue(core), ["held"]);
        assert!(core.intents.is_empty());
        core.transcript_events()
    });
    assert!(!is_closed(&handle.shared));
    handle.close_if(|_| true).expect("Restart closes the run");
    let carried = handle.carried_run();
    assert!(matches!(
        retry_begin(&handle.shared, &info),
        Err(Ended::Closed)
    ));
    with_core(&handle, |core| {
        assert_eq!(snapshot_queue(core), ["held"]);
        assert_eq!(core.transcript_events(), transcript);
        assert!(core.intents.is_empty());
    });
    assert_eq!(handle.carried_run(), carried);
}

/// End-of-turn in the journal already answers a saved request. Exit
/// resolves it only for viewers. Neither leaves anything for begin to send.
#[test]
fn replay_can_withdraw_an_unusable_request_before_settlement() {
    for exited in [false, true] {
        let mut source = ready_core();
        source.on_input(identified("open"), 4).unwrap();
        all_written(&mut source);
        let mut core = from_checkpoint(ambiguous_permission(source, &[]), 0);
        assert!(core.driver.has_unsettled_restored());
        assert!(core.intents.is_empty());
        let answer = b"{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"stopReason\":\"end_turn\"}}\n";
        let info = if exited {
            adoption_info(0, Some(ChildExit::Code(0)))
        } else {
            adoption_info(answer.len() as u64, None)
        };
        core.reconcile(&info);
        assert!(!core.caught_up_with(&info));
        if exited {
            core.on_exited(ChildExit::Code(0), 7, false);
        } else {
            stdout(&mut core, answer, 7);
        }
        assert!(core.caught_up_with(&info));
        assert!(!core.driver.has_unsettled_restored());
        assert!(core.begin(8));
        assert_eq!(core.intents.len(), usize::from(!exited));
        assert_eq!(
            core.take_fresh()
                .iter()
                .filter(|event| matches!(
                    event,
                    DirectAgentOutput::PermissionResolved {
                        outcome: PermissionOutcome::Cancelled,
                        ..
                    }
                ))
                .count(),
            1
        );
    }
}

// ---- Observation times across recovery -------------------------------------------

/// The host may combine old and live bytes into one record. The line
/// ending at Info.end is still history, but the next one is live, even
/// if its first bytes were journaled before adoption. Re-reading a record
/// after backpressure must make the same distinction.
#[test]
fn reply_times_follow_the_journal_boundary_inside_a_record() {
    for deferred in [false, true] {
        let mut original = ready_core();
        all_written(&mut original);
        let at = original.offset();
        let mut core = from_checkpoint(original.checkpoint_body(), at);
        let mut bytes = if deferred {
            flood("r", MAX_INTENTS - core.driver.step_bound().messages + 1)
        } else {
            vec![]
        };
        let first = at + bytes.len() as u64;
        bytes.extend(agent_says("old"));
        bytes.push(b'\n');
        let end = at + bytes.len() as u64;
        bytes.extend(agent_says("new"));
        bytes.push(b'\n');
        let info = adoption_info(end, None);
        core.reconcile(&info);
        core.on_output(at, Stream::Stdout, &bytes, 10);
        if deferred {
            assert!(core.deferred());
            assert_eq!(core.offset(), first);
            assert!(!core.caught_up_with(&info));
            all_written(&mut core);
            assert!(core.deferral_can_end());
            core.reconcile(&adoption_info(end + 2, None));
            core.resume_output();
            core.on_output(at, Stream::Stdout, &bytes, 20);
        }
        assert!(core.caught_up_with(&info));
        let events = core.take_fresh();
        let replies: Vec<_> = events
            .iter()
            .filter_map(|event| match event {
                DirectAgentOutput::AssistantTextDelta {
                    text,
                    observed_at_ms,
                    ..
                } => Some((text.as_str(), *observed_at_ms)),
                _ => None,
            })
            .collect();
        assert_eq!(
            replies,
            [("old", None), ("new", Some(if deferred { 20 } else { 10 }))]
        );
    }
}

/// A replayed answer can release a queued prompt. Only the dispatch
/// happened now, even though all three events come from one driver step.
#[test]
fn a_prompt_dispatched_by_history_starts_now() {
    let mut original = ready_core();
    queue_behind_question(&mut original);
    all_written(&mut original);
    let at = original.offset();
    let mut core = from_checkpoint(original.checkpoint_body(), at);
    let answer = b"{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"stopReason\":\"end_turn\"}}\n";
    core.reconcile(&adoption_info(at + answer.len() as u64, None));
    assert_eq!(snapshot_queue(&core), ["held"]);
    stdout(&mut core, answer, 100);
    let events = core.take_fresh();
    assert!(events.iter().any(|event| matches!(
        event,
        DirectAgentOutput::PermissionResolved {
            resolved_at_ms: None,
            ..
        }
    )));
    assert!(events.iter().any(|event| matches!(
        event,
        DirectAgentOutput::TurnFinished {
            turn: 1,
            finished_at_ms: None,
            ..
        }
    )));
    assert!(events.iter().any(|event| matches!(
        event,
        DirectAgentOutput::TurnStarted {
            turn: 2,
            started_at_ms: 100
        }
    )));
    assert_eq!(prompts_in_record(&core), ["held"]);
    assert_eq!(core.last_activity_ms, 100);
}

/// Loading history must leave the old conversation read, even if another
/// supervisor takes over mid-load. A prompt held through that load counts
/// only once it opens a turn. Without a prompt, Ready ends the silence too.
#[test]
fn a_restart_dates_the_queued_turn_but_not_the_load() {
    let [earlier, _, separator, _] = interrupted_history();
    let mut core = loading_core(&[earlier, separator]);
    assert!(core.status().restart_settling);
    assert_eq!(core.last_activity_ms, 0, "handshake");
    let replay = String::from_utf8(agent_says("replayed"))
        .unwrap()
        .replace("\"s1\"", "\"c-1\"")
        + "\n";
    stdout(&mut core, replay.as_bytes(), 3);
    assert!(format!("{:?}", core.transcript_events()).contains("replayed"));
    assert_eq!(core.last_activity_ms, 0, "conversation replay");
    all_written(&mut core);
    let checkpoint = core.checkpoint_body();
    let mut quiet = from_checkpoint(checkpoint, core.offset());
    assert!(quiet.status().restart_settling);
    let loaded = b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n";
    stdout(&mut quiet, loaded, 4);
    assert_eq!(quiet.status().phase, DriverPhase::Ready);
    assert!(!quiet.status().restart_settling);
    assert_eq!(quiet.last_activity_ms, 0);

    core.on_input(identified("next"), 5).unwrap();
    assert_eq!(snapshot_queue(&core), ["go"]);
    assert!(core.status().restart_settling);
    assert_eq!(core.last_activity_ms, 0);
    stdout(&mut core, loaded, 6);
    assert!(core.status().turn.is_some());
    assert!(!core.status().restart_settling);
    assert_eq!(core.last_activity_ms, 6);
}

/// A question can arrive before the session opens. It needs attention
/// even then, just as a create's launch prompt is real work from the start.
/// Answering the question lets startup continue without a turn, so the
/// session should settle silently and keep the question's time.
#[test]
fn a_startup_question_and_a_launch_prompt_both_count() {
    let mut core = core_with_initial_prompt(None);
    core.plan.restart = true;
    core.begin(1);
    assert!(core.status().restart_settling);
    stdout(&mut core, PERMISSION_REQUEST, 3);
    assert!(core.status().waiting);
    assert!(!core.status().restart_settling);
    assert_eq!(core.last_activity_ms, 3);
    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        unreachable!()
    };
    let [request] = snapshot.pending_permissions.as_slice() else {
        panic!("expected one pending permission request");
    };
    core.on_input(
        DirectAgentInput::RespondPermission {
            request_id: request.request_id.clone(),
            option_id: request.options[0].id.clone(),
        },
        4,
    )
    .expect("answer the startup question");
    assert!(!core.status().waiting);
    assert!(core.status().restart_settling);
    assert_eq!(core.last_activity_ms, 3);
    stdout(&mut core, OPENED, 5);
    assert_eq!(core.status().phase, DriverPhase::Ready);
    assert!(core.status().turn.is_none());
    assert!(!core.status().restart_settling);
    assert_eq!(core.last_activity_ms, 3);

    let mut created = core_with_initial_prompt(Some("go".into()));
    created.begin(1);
    assert!(!created.status().restart_settling);
    stdout(&mut created, OPENED, 2);
    assert!(created.status().turn.is_some());
    assert_eq!(created.last_activity_ms, 2);
}

/// Sending counts when the turn starts, even on a split with no
/// intervening idle. Dating a queued prompt instead would make a
/// waiting agent's old question look new (R-R1Z4Y).
#[test]
fn dispatch_dates_a_turn_even_when_it_splits_another() {
    let mut core = ready_core();
    core.on_input(identified("first"), 5).unwrap();
    assert_eq!(core.status().turn.unwrap().turn, 1);
    assert_eq!(core.last_activity_ms, 5);
    core.on_input(identified("second"), 6).unwrap();
    assert_eq!(core.status().turn.unwrap().turn, 2);
    assert_eq!(core.last_activity_ms, 6);
    core.on_input(stop(2), 7).unwrap();
    core.on_input(identified("after-stop"), 8).unwrap();
    assert_eq!(snapshot_queue(&core), ["go"]);
    assert_eq!(core.status().turn.unwrap().turn, 2);
    assert_eq!(core.last_activity_ms, 6);

    let mut waiting = ready_core();
    queue_behind_question(&mut waiting);
    assert_eq!(waiting.last_activity_ms, 6, "only the question counts");
    let DirectAgentOutput::Snapshot(snapshot) = waiting.snapshot() else {
        unreachable!()
    };
    let request = &snapshot.pending_permissions[0];
    waiting
        .on_input(
            DirectAgentInput::RespondPermission {
                request_id: request.request_id.clone(),
                option_id: request.options[0].id.clone(),
            },
            9,
        )
        .unwrap();
    assert_eq!(waiting.status().turn.unwrap().turn, 2);
    assert_eq!(waiting.last_activity_ms, 9, "answer released the prompt");
}

/// Which lines date an agent's activity, live and replayed (R-R1Z4Y). Each
/// case starts from the state its name gives, reads one stretch of output at
/// 50, once live and once as history found by an adoption, and says which of
/// the two moves the time.
///
/// Why it matters: the time drives a session's age and its unseen dot. Dating
/// every line made an idle session read as just active, and unseen, after its
/// model was changed, and gave all output read after a supervisor restart the
/// time of the restart. Leaving history undated altogether would instead hide
/// work that finished while the supervisor was down.
#[test]
fn only_what_the_agent_does_dates_its_activity() {
    use serde_json::json;

    /// The state a case starts from; every time in it is below 50.
    #[derive(Debug, Clone, Copy)]
    enum Start {
        Opening,
        OpeningWithQuestion,
        Idle,
        AskedForModelB,
        Turn,
        TurnWithQuestion,
    }
    let state = |from: Start| {
        let mut core = match from {
            Start::Opening | Start::OpeningWithQuestion => {
                let mut core = core();
                core.begin(1);
                core
            }
            Start::AskedForModelB => asked_for_b(),
            _ => ready_core(),
        };
        if matches!(from, Start::Turn | Start::TurnWithQuestion) {
            core.on_input(
                DirectAgentInput::SendPrompt {
                    intent: Default::default(),
                    steer_turn: None,
                    synthetic: false,
                    text: "go".into(),
                    attachments: vec![],
                    recordings: Vec::new(),
                    prompt_id: "prompt-1".to_string(),
                },
                5,
            )
            .expect("prompt");
        }
        if matches!(from, Start::OpeningWithQuestion | Start::TurnWithQuestion) {
            stdout(&mut core, PERMISSION_REQUEST, 6);
        }
        all_written(&mut core);
        core
    };
    let line = |bytes: Vec<u8>| [bytes.as_slice(), b"\n"].concat();
    let usage = agent_line(serde_json::json!({
        "jsonrpc": "2.0", "method": "session/update",
        "params": {"sessionId": "s1", "update": {
            "sessionUpdate": "usage_update", "used": 1200, "size": 200000
        }}
    }));
    let model_reply = agent_line(serde_json::json!({
        "jsonrpc": "2.0", "id": 2, "result": {"configOptions": model_options("b")}
    }));
    let end_of_turn = b"{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"stopReason\":\"end_turn\"}}\n";
    let initialized = b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{}}\n";
    let second_question = String::from_utf8(PERMISSION_REQUEST.to_vec())
        .expect("text")
        .replace("ask-1", "ask-2")
        .into_bytes();
    for (case, from, output, live, replayed) in [
        (
            "a reply while the agent starts",
            Start::Opening,
            initialized.to_vec(),
            true,
            false,
        ),
        (
            "a reply at the start while a question waits",
            Start::OpeningWithQuestion,
            initialized.to_vec(),
            false,
            false,
        ),
        ("usage at rest", Start::Idle, usage, false, false),
        (
            "usage during a turn",
            Start::Turn,
            usage_line(42),
            true,
            false,
        ),
        (
            "usage while waiting",
            Start::TurnWithQuestion,
            usage_line(42),
            false,
            false,
        ),
        (
            "the reply to a changed model",
            Start::AskedForModelB,
            model_reply,
            false,
            false,
        ),
        (
            "text in a turn",
            Start::Turn,
            line(agent_says("more")),
            true,
            false,
        ),
        (
            "a question",
            Start::Turn,
            PERMISSION_REQUEST.to_vec(),
            true,
            false,
        ),
        (
            "text while a question waits",
            Start::TurnWithQuestion,
            line(agent_says("more")),
            false,
            false,
        ),
        (
            "a second question while the first waits",
            Start::TurnWithQuestion,
            second_question,
            true,
            false,
        ),
        (
            "a reused request ID, which breaks the protocol and ends the turn",
            Start::TurnWithQuestion,
            PERMISSION_REQUEST.to_vec(),
            true,
            false,
        ),
        (
            "a cancelled turn with the run continuing",
            Start::Turn,
            agent_line(json!({"jsonrpc":"2.0","id":2,"result":{"stopReason":"cancelled"}})),
            true,
            true,
        ),
        (
            "a failed turn with the run continuing",
            Start::Turn,
            agent_line(json!({"jsonrpc":"2.0","id":2,"error":{"code":-32000,"message":"failed"}})),
            true,
            true,
        ),
        (
            "the end of a turn",
            Start::Turn,
            end_of_turn.to_vec(),
            true,
            true,
        ),
        (
            "the end of a turn while a question waits",
            Start::TurnWithQuestion,
            end_of_turn.to_vec(),
            true,
            true,
        ),
    ] {
        let mut original = state(from);
        let saved = original.last_activity_ms;
        assert!(saved < 50, "{case}: the premise: {from:?}");
        let at = original.offset();
        for (replay, dates) in [(false, live), (true, replayed)] {
            let mut core = from_checkpoint(original.checkpoint_body(), at);
            let known = if replay { output.len() as u64 } else { 0 };
            core.reconcile(&adoption_info(at + known, None));
            stdout(&mut core, &output, 50);
            if replayed {
                assert_eq!(listed(&core), SessionStatus::Idle, "{case}");
            }
            if matches!(from, Start::TurnWithQuestion) && output == PERMISSION_REQUEST {
                assert!(core.status().error.is_some(), "{case}");
            }
            assert_eq!(
                core.last_activity_ms,
                if dates { 50 } else { saved },
                "{case}, replayed: {replay}"
            );
        }
    }
}

/// Output that was lost, in a journal gap or because its line was too long,
/// can release a prompt that waited behind a question, which ends the open
/// turn. That dates the session's activity like a line that does the same
/// (R-R1Z4Y): otherwise the session reads Running with an age from before the
/// supervisor restarted. Lost history that releases nothing keeps the saved
/// time, as any other history does.
#[test]
fn lost_history_dates_activity_only_when_it_releases_a_prompt() {
    for queued in [true, false] {
        for oversized in [true, false] {
            let mut original = ready_core();
            if queued {
                queue_behind_question(&mut original);
            } else {
                original
                    .on_input(
                        DirectAgentInput::SendPrompt {
                            intent: Default::default(),
                            steer_turn: None,
                            synthetic: false,
                            text: "working".into(),
                            attachments: vec![],
                            recordings: Vec::new(),
                            prompt_id: "prompt-1".to_string(),
                        },
                        5,
                    )
                    .expect("prompt");
            }
            all_written(&mut original);
            let saved = original.last_activity_ms;
            assert!(saved < 50, "the premise");
            let at = original.offset();
            let mut core = from_checkpoint(original.checkpoint_body(), at);
            if oversized {
                let output = overlong_reply(2, "\"stopReason\":\"end_turn\"");
                core.reconcile(&adoption_info(at + output.len() as u64, None));
                stdout(&mut core, &output, 50);
            } else {
                core.reconcile(&adoption_info(at + 100, None));
                core.on_gap(at, at + 100, 50);
            }
            let turn = core.status().turn.expect("a turn is open").turn;
            assert_eq!(turn, if queued { 2 } else { 1 }, "the premise");
            assert_eq!(
                core.last_activity_ms,
                if queued { 50 } else { saved },
                "queued: {queued}, oversized: {oversized}"
            );
        }
    }
}

/// The host can report stdout closed with a complete result missing
/// only its newline. On replay that result still dates the turn, but
/// a protocol break in the same position keeps the saved time.
#[test]
fn replay_dates_an_unterminated_turn_result_but_not_a_protocol_break() {
    let mut original = ready_core();
    original.on_input(identified("go"), 5).unwrap();
    stdout(&mut original, PERMISSION_REQUEST, 6);
    all_written(&mut original);
    assert_eq!(listed(&original), SessionStatus::Waiting);
    let at = original.offset();
    let result = br#"{"jsonrpc":"2.0","id":2,"result":{"stopReason":"end_turn"}}"#;
    let duplicate = PERMISSION_REQUEST.strip_suffix(b"\n").unwrap();
    for (line, broken) in [(result.as_slice(), false), (duplicate, true)] {
        let mut core = from_checkpoint(original.checkpoint_body(), at);
        core.reconcile(&adoption_info(at + line.len() as u64, None));
        stdout(&mut core, line, 40);
        assert!(core.status().turn.is_some());
        assert_eq!(core.last_activity_ms, 6);
        core.on_stream_closed(Stream::Stdout, 50);
        assert!(core.status().turn.is_none());
        assert_eq!(core.status().error.is_some(), broken);
        assert_eq!(core.last_activity_ms, if broken { 6 } else { 50 });
    }
}

/// Neither a live exit nor a replayed one counts as activity.
/// Otherwise an agent that died hours
/// ago would look active just now when the supervisor returned (R-R1Z4Y).
#[test]
fn an_exit_reported_at_adoption_has_no_observation_time() {
    for replay in [false, true] {
        let mut core = ready_core();
        queue_behind_question(&mut core);
        let exit = ChildExit::Code(0);
        core.reconcile(&adoption_info(core.offset(), replay.then_some(exit)));
        let saved = core.last_activity_ms;
        assert!(saved < 40, "the premise");
        core.on_exited(exit, 40, false);
        assert!(core.take_fresh().iter().any(|event| matches!(event,
            DirectAgentOutput::TurnFinished { finished_at_ms, .. }
                if *finished_at_ms == (!replay).then_some(40))));
        assert_eq!(core.last_activity_ms, saved, "replayed: {replay}");
        assert!(core.status().exit.is_some());
    }
}

/// Once the warning and start have trimmed out, a journal gap, a dropped
/// answer and ordinary trimming leave identical rows. Only the first two
/// invalidate timing, through adoption and finish.
#[test]
fn snapshots_distinguish_a_trimmed_gap_from_trimming_alone() {
    let mut suffix = None;
    for (gap, oversized) in [(false, false), (true, false), (false, true)] {
        let uncertain = gap || oversized;
        let mut core = ready_core();
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "go".into(),
                attachments: vec![],
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
            3,
        )
        .expect("prompt");
        all_written(&mut core);
        assert_eq!(core.status().turn.expect("running").started_at_ms, 3);
        core.take_fresh();
        if uncertain {
            if gap {
                core.on_gap(core.offset(), core.offset() + 10, 4);
            } else {
                stdout(
                    &mut core,
                    &overlong_reply(2, "\"stopReason\":\"end_turn\""),
                    4,
                );
            }
            assert!(
                core.take_fresh()
                    .contains(&DirectAgentOutput::TurnUncertain { turn: 1 })
            );
            assert!(
                !core
                    .transcript_events()
                    .contains(&DirectAgentOutput::TurnUncertain { turn: 1 })
            );
        }
        for _ in 0..crate::direct_agent::transcript::TRANSCRIPT_EVENTS {
            core.notice(NoticeKind::Info, "later".into());
        }
        let mut adopted = from_checkpoint(core.checkpoint_body(), core.offset());
        let DirectAgentOutput::Snapshot(snapshot) = adopted.snapshot() else {
            panic!("a snapshot")
        };
        assert!(snapshot.earlier_omitted && !snapshot.transcript.is_empty());
        assert!(
            snapshot.transcript.iter().all(
                |event| matches!(event, DirectAgentOutput::Notice {text, ..} if text == "later")
            )
        );
        let turn = snapshot.turn.expect("still running");
        assert_eq!((turn.started_at_ms, turn.uncertain), (3, uncertain));
        if let Some(first) = suffix {
            assert_eq!(snapshot.transcript, first);
        }
        suffix = Some(snapshot.transcript);
        stdout(
            &mut adopted,
            b"{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"stopReason\":\"end_turn\"}}\n",
            9,
        );
        assert!(adopted.take_fresh().iter().any(|event| matches!(event,
            DirectAgentOutput::TurnFinished { finished_at_ms, .. }
                if *finished_at_ms == (!uncertain).then_some(9))));
    }
}

// ---- Write-ahead delivery across disconnects (R-650Q4) ---------------------------

/// Rebuild from the checkpoint taken before A went out. It still holds
/// A, B and C even though A was acknowledged and B was offered before
/// the disconnect. Short messages keep the byte ranges visible.
fn checkpoint_with_b_in_flight() -> Core {
    let mut old = idle_with_history();
    let outbound = [b"a\n".as_slice(), b"bb\n", b"cccc\n"]
        .into_iter()
        .map(|bytes| crate::direct_agent::driver::Outbound {
            client_user_message_id: None,
            prompt_id: None,
            joined: Vec::new(),
            kind: OutboundKind::PermissionAnswer,
            bytes: bytes.to_vec(),
        })
        .collect();
    old.apply(
        Effects {
            outbound,
            ..Effects::default()
        },
        5,
    );
    assert!(old.assign(100));
    let stored = old.checkpoint_body();
    old.recorded_through(old.input_mark());
    assert_eq!(old.next_unsent(), Some((100, b"a\n".to_vec())));
    old.mark_sent(100);
    old.acknowledged(102, InputOutcome::Written);
    assert_eq!(old.next_unsent(), Some((102, b"bb\n".to_vec())));
    old.mark_sent(102);
    assert_eq!(old.next_unsent(), Some((105, b"cccc\n".to_vec())));

    let mut rebuilt = from_checkpoint(stored, old.offset());
    let positions: Vec<_> = rebuilt
        .checkpoint_body()
        .runtime
        .intents
        .into_iter()
        .map(|intent| intent.start)
        .collect();
    assert_eq!(positions, [Some(100), Some(102), Some(105)]);
    rebuilt
}

/// A lost acknowledgement leaves the same checkpoint as a lost offer.
/// Only input positions tell a legitimate retry from a duplicate (R-650Q4).
///
/// A (100..102) is done. B (102..105) must drain its unwritten suffix.
/// Only C (105..110) needs a position again. On a second disconnect
/// only a rebuild can find C unaccepted and retry it (R-P9XSW).
#[test]
fn only_unaccepted_input_is_offered_again_across_two_disconnects() {
    let message = |start, bytes: &[u8]| IntentV1 {
        client_user_message_id: None,
        prompt_id: None,
        joined: Vec::new(),
        start: Some(start),
        bytes: checkpoint::base64(bytes),
        kind: OutboundKind::PermissionAnswer,
    };
    let pending = [message(102, b"bb\n"), message(105, b"cccc\n")];
    for written in [102, 103, 105] {
        for (accepted, written_c) in [(105, 105), (110, 107), (110, 110)] {
            let mut live = checkpoint_with_b_in_flight();
            let offset = live.offset();
            live.reconcile(&info_with_output(105, written, offset));
            assert_eq!(live.has_inherited(), written < 105);
            if written < 105 {
                // Only a wholly unwritten B rules out a reply in the
                // output already journaled when the host answered Info.
                assert_eq!(live.intents[0].unsent_through(offset), written == 102);
                assert!(!live.intents[0].unsent_through(offset + 1));
            }
            assert!(live.waits_to_send());
            assert_eq!(live.next_unsent(), None, "C lost its position");
            assert!(live.unrecorded_user_messages().is_empty());

            // As in flush, assignment requires a checkpoint even though
            // the earlier one already covered C for loss warnings.
            assert!(live.assign(105));
            let stored = live.checkpoint_body();
            let expected = if written < 105 {
                &pending[..]
            } else {
                &pending[1..]
            };
            assert_eq!(stored.runtime.intents, expected);
            live.recorded_through(live.input_mark());

            // C is the next candidate even while B is pending. The client
            // waits for B to drain (R-2EFTN), tested separately in
            // input_waits_for_nothing_pending_and_then_goes_one_at_a_time.
            assert_eq!(live.next_unsent(), Some((105, b"cccc\n".to_vec())));
            if written < 105 {
                live.settle_inherited(&info_with_output(105, 104, offset));
                assert!(live.has_inherited(), "one byte of B still pending");
                live.settle_inherited(&info_with_output(105, 105, offset));
            }
            assert_eq!(live.checkpoint_body().runtime.intents, &pending[1..]);
            assert_eq!(live.next_unsent(), Some((105, b"cccc\n".to_vec())));
            live.mark_sent(105);
            assert!(!live.waits_to_send());
            assert_eq!(live.next_unsent(), None);

            // A fresh adoption from the pre-offer checkpoint may still
            // see B. A deferred re-read keeps the core that offered C
            // and requires a later checkpoint accepted on that connection.
            // By then the host has necessarily accepted C.
            let mut rebuilt = from_checkpoint(stored, offset);
            assert_eq!(rebuilt.intents.len(), expected.len());
            rebuilt.reconcile(&info_with_output(accepted, written_c, offset));
            rebuilt.warn_about_lost_input(&live);
            assert!(warnings(&rebuilt.take_fresh()).is_empty());
            let kept = (accepted == 110).then(|| {
                live.reconcile(&info_with_output(accepted, written_c, offset));
                ("kept", live)
            });
            for (what, mut core) in [("rebuilt", rebuilt)].into_iter().chain(kept) {
                let case = format!(
                    "{what}, B written to {written}, C accepted to {accepted}, written to {written_c}"
                );
                assert_eq!(core.has_inherited(), written_c < accepted, "{case}");
                assert_eq!(core.next_unsent(), None, "{case}");
                assert_eq!(core.assign(accepted), accepted == 105, "{case}");
                if accepted == 105 {
                    assert_eq!(core.checkpoint_body().runtime.intents, &pending[1..]);
                    core.recorded_through(core.input_mark());
                    assert_eq!(core.next_unsent(), Some((105, b"cccc\n".to_vec())));
                    core.mark_sent(105);
                    core.acknowledged(110, InputOutcome::Written);
                } else if written_c < accepted {
                    assert_eq!(
                        core.checkpoint_body().runtime.intents,
                        &pending[1..],
                        "{case}"
                    );
                    core.settle_inherited(&info_with_output(110, 110, offset));
                }
                assert!(core.delivered(), "{case}");
            }
        }
    }
}

// ---- Clearing a conversation with history ----------------------------------------

/// [`idle_with_history`] as the runtime's shared state, its viewers brought
/// up to date.
fn shared_with_history() -> SharedState {
    let (viewers, _) = broadcast::channel(VIEWER_BACKLOG);
    let mut state = SharedState {
        core: Some(idle_with_history()),
        viewers,
        install: CoreInstall::default(),
        closed: false,
        stopping: false,
        user_ended: false,
        checkpoint_stored: false,
        host: None,
        child: None,
        continues_none: false,
        recovery: Recovery::default(),
        followed: true,
        replaced_launch: false,
        dropped_config_overrides: None,
        last_named: LastConversation::default(),
        unread: false,
        dropped_stderr_tail: None,
    };
    sync_viewers(&mut state);
    state
}

/// The session status a core reads as, connected.
fn listed(core: &Core) -> SessionStatus {
    DirectStatus {
        link: Link::Connected,
        core: Some(core.status()),
        refused_before: false,
    }
    .session_status()
}

/// Whether `viewer` was ended (its channel closed) once what it had queued
/// is read; panics on anything else a viewer could see, so a test states
/// which it expects.
fn viewer_ended(viewer: &mut broadcast::Receiver<DirectEventBatch>) -> bool {
    loop {
        match viewer.try_recv() {
            Ok(_) => continue,
            Err(broadcast::error::TryRecvError::Empty) => return false,
            Err(broadcast::error::TryRecvError::Closed) => return true,
            Err(other) => panic!("a viewer fell behind: {other:?}"),
        }
    }
}

/// A prompt held only because of an open question. It would otherwise
/// go straight to this agent mid-turn (R-S4ME6).
fn queue_behind_question(core: &mut Core) {
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "working".into(),
            attachments: vec![],
            recordings: Vec::new(),
            prompt_id: "working".into(),
        },
        5,
    )
    .expect("active turn");
    stdout(core, PERMISSION_REQUEST, 6);
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "held".into(),
            attachments: vec!["/one".into(), "/two".into()],
            recordings: Vec::new(),
            prompt_id: "held".into(),
        },
        7,
    )
    .expect("queued");
    assert_eq!(listed(core), SessionStatus::Waiting);
    assert_eq!(snapshot_queue(core), ["held"]);
    assert!(core.status().turn.is_some());
}

/// One reading for the conversation opened by `idle_with_history`.
fn usage_line(used: u64) -> Vec<u8> {
    agent_line(serde_json::json!({
        "jsonrpc": "2.0", "method": "session/update",
        "params": {"sessionId": "s1", "update": {
            "sessionUpdate": "usage_update", "used": used, "size": 100
        }}
    }))
}

/// A viewer can answer a request from the snapshot alone. Context arriving
/// during that wait must change only the reading, both for a viewer already
/// attached and for one attaching after the update.
#[test]
fn context_reaches_viewers_without_disturbing_a_wait() {
    let mut core = idle_with_history();
    queue_behind_question(&mut core);
    let status = core.status();
    let handle = serving(core);
    let (snapshot, mut live, _, _) = handle.attach().expect("attached");
    let DirectAgentOutput::Snapshot(mut expected) = snapshot else {
        panic!("snapshot")
    };
    assert_eq!(expected.pending_permissions.len(), 1);
    assert_eq!(expected.meta.context, None);
    with_core(&handle, |core| {
        stdout(core, &usage_line(42), 8);
        assert_eq!(core.status(), status);
    });
    publish(&handle);
    expected.meta.context = ContextUsage::new(42, 100);
    let (after, _, _, _) = handle.attach().expect("second viewer");
    let batch = live.try_recv().expect("live metadata");
    assert_eq!(
        &batch[..],
        &[DirectAgentOutput::SessionMetaUpdated(expected.meta.clone())]
    );
    assert_eq!(after, DirectAgentOutput::Snapshot(expected));
}

/// The journal tail can contain a newer reading than the checkpoint, even
/// a smaller one. Both belong to that run alone. Restart takes the same
/// conversation and history but must wait for a reading of its own.
#[test]
fn context_follows_adoption_but_not_restart() {
    let mut core = idle_with_history();
    stdout(&mut core, &usage_line(92), 5);
    let mut adopted = from_checkpoint(core.checkpoint_body(), core.offset());
    assert_eq!(
        adopted.driver.view().meta.context,
        ContextUsage::new(92, 100)
    );
    let tail = usage_line(20);
    let info = adoption_info(adopted.offset() + tail.len() as u64, None);
    adopted.reconcile(&info);
    assert!(!adopted.caught_up_with(&info));
    stdout(&mut adopted, &tail, 6);
    assert!(adopted.caught_up_with(&info));
    assert_eq!(
        adopted.driver.view().meta.context,
        ContextUsage::new(20, 100)
    );
    let carry = adopted.carried_run();
    assert_eq!(carry.conversation.as_deref(), Some("s1"));
    assert!(!carry.transcript.is_empty());
    let blob = initial_checkpoint(
        AgentKind::AntigravityAcp,
        None,
        LaunchPlan {
            restart: true,
            conversation: carry.conversation,
            ..adopted.plan.clone()
        },
        carry.transcript,
        crate::direct_agent::TEST_RUN_TAG,
    )
    .expect("direct");
    let restarted = from_checkpoint_blob(&blob, 0);
    assert_eq!(restarted.driver.view().meta.context, None);
    assert_eq!(restarted.transcript_events(), adopted.transcript_events());
}

/// A viewer can receive more commands on attach than in a live event.
/// A usage-only replacement would silently remove them even on a build
/// that ignores context. Real command changes must still go out.
#[test]
fn context_never_replaces_a_larger_command_list_with_a_cut_one() {
    let mut core = idle_with_history();
    let commands: Vec<_> = (0..64)
        .map(|n| {
            serde_json::json!({
                "name": format!("cmd-{n}"), "description": "\u{1}".repeat(400)
            })
        })
        .collect();
    let advertised = agent_line(serde_json::json!({
        "jsonrpc": "2.0", "method": "session/update",
        "params": {"sessionId": "s1", "update": {
            "sessionUpdate": "available_commands_update", "availableCommands": commands
        }}
    }));
    stdout(&mut core, &advertised, 5);
    assert!(
        matches!(&core.take_fresh()[..], [DirectAgentOutput::SessionMetaUpdated(meta)] if meta.commands.is_empty())
    );
    let handle = serving(core);
    let (before, mut viewer, _, _) = handle.attach().expect("attached");
    assert!(
        matches!(&before, DirectAgentOutput::Snapshot(state) if state.meta.commands.len() == 64)
    );
    with_core(&handle, |core| stdout(core, &usage_line(42), 6));
    publish(&handle);
    assert_eq!(handle.attach().expect("attached").0, before);
    assert!(matches!(
        viewer.try_recv(),
        Err(broadcast::error::TryRecvError::Empty)
    ));
}

/// Why: R-BWGME, R-QHC43. A refused `/clear` changes nothing, for anyone: the
/// viewer that sent it is told by its attachment
/// (`crate::service::direct_stream`), and no other one hears of it. A
/// checkpoint for it would also be a wasted write at every press.
///
/// Specified: with a question open and a prompt held behind it, a clear is
/// refused. No checkpoint is asked for, nothing is sent, no viewer gets an
/// event or is ended, and a new snapshot, queue and question included,
/// equals the one before.
#[test]
fn a_refused_clear_changes_nothing_and_asks_for_no_checkpoint() {
    let mut state = shared_with_history();
    queue_behind_question(state.core.as_mut().expect("core"));
    sync_viewers(&mut state);
    let mut viewer = state.viewers.subscribe();
    let core = state.core.as_mut().expect("core");
    let before = core.snapshot();
    let intents = core.intents.clone();
    core.take_urgent();
    let refusal = core
        .on_input(DirectAgentInput::NewConversation, 8)
        .expect_err("a question waits");
    assert!(refusal.contains("waiting for permission"), "{refusal}");
    assert!(!core.take_urgent(), "nothing to save");
    assert_eq!(core.intents, intents);
    assert_eq!(core.snapshot(), before);
    assert_eq!(snapshot_queue(core), ["held"]);
    sync_viewers(&mut state);
    assert!(
        matches!(
            viewer.try_recv(),
            Err(broadcast::error::TryRecvError::Empty)
        ),
        "no other viewer hears of it"
    );
}

/// Why: the badge, the waiting sound, Restart's question before it stops the
/// agent, and the refusal of another agent's prompt all read this one status
/// (R-N0Z5E). A form that left the session at Running would be noticed only
/// by someone looking at it, and one that outranked an exit or an error would
/// hide that the agent is gone.
///
/// Specified: a turn reads Waiting while it has a form open, also in a runtime
/// restored from its checkpoint and after the user took back the prompt the
/// form held, which leaves the form alone. Answered, it reads Running
/// again. With the form still open, an agent that exits reads Exited, one that
/// breaks its protocol reads Error, and a runtime that lost its host reads
/// Unknown.
#[test]
fn a_waiting_form_reads_as_waiting_until_it_is_settled() {
    let mut core = ready_core();
    all_written(&mut core);
    let send = |core: &mut Core, text: &str| {
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: text.to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: format!("prompt-{text}"),
            },
            3,
        )
        .expect("accepted");
    };
    send(&mut core, "go");
    assert_eq!(listed(&core), SessionStatus::Running, "premise");
    let form = agent_line(serde_json::json!({
        "jsonrpc": "2.0", "id": 7, "method": "elicitation/create",
        "params": { "sessionId": "s1", "mode": "form", "message": "Which one?",
                    "requestedSchema": { "type": "object",
                                         "properties": { "note": { "type": "string" } } } },
    }));
    stdout(&mut core, &form, 4);
    assert_eq!(listed(&core), SessionStatus::Waiting);

    send(&mut core, "held");
    assert_eq!(snapshot_queue(&core), ["held"]);
    let id = oldest_held_id(&core);
    core.on_input(take_back(&id), 5).expect("taken back");
    assert!(snapshot_queue(&core).is_empty());
    assert_eq!(listed(&core), SessionStatus::Waiting);

    let restored = |core: &mut Core| from_checkpoint(core.checkpoint_body(), core.offset());
    let mut exited = restored(&mut core);
    assert_eq!(listed(&exited), SessionStatus::Waiting);
    let lost = DirectStatus {
        link: Link::Connecting,
        core: Some(exited.status()),
        refused_before: false,
    };
    assert_eq!(lost.session_status(), SessionStatus::Unknown);
    exited.on_exited(ChildExit::Code(0), 6, false);
    assert_eq!(
        listed(&exited),
        SessionStatus::Exited { exit_code: Some(0) }
    );
    let mut broken = restored(&mut core);
    stdout(&mut broken, &form, 6);
    assert!(matches!(listed(&broken), SessionStatus::Error { .. }));

    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        panic!("a snapshot")
    };
    let [question] = &snapshot.pending_questions[..] else {
        panic!("one form: {:?}", snapshot.pending_questions)
    };
    core.on_input(
        DirectAgentInput::RespondQuestion {
            request_id: question.request_id.clone(),
            submission_id: "try-1".to_string(),
            action: farhelm_proto::direct_agent::QuestionAction::Decline,
            content: Vec::new(),
        },
        7,
    )
    .expect("still waiting");
    assert_eq!(listed(&core), SessionStatus::Running);
}

/// Why: a Restart reads what it carries after closing the runtime, and
/// names every prompt the run still held as not delivered, since nothing
/// else will (`service::core::direct_agents::restart_carry`). That needs
/// the carry to list them, and closing must not have emptied the queue
/// first.
///
/// The same holds when the agent's host dies or is refused for good: the
/// runtime drops its core then, and a carry read from the core alone lost
/// the queue with it, so prompts typed behind a running turn went unnamed
/// (spec-compliance review of the `acp-supervisor-prompt-queue` plan's
/// PR 2).
///
/// Specified: a core holding a prompt with two attachments behind a
/// question carries that prompt, text and attachments, and so does a
/// closed handle around it. A handle whose link is gone, and one whose
/// host was refused for good, still carry it once the core is dropped,
/// with no transcript and no conversation.
#[test]
fn a_restart_carries_the_prompts_still_held() {
    let mut core = idle_with_history();
    queue_behind_question(&mut core);
    let held = |run: CarriedRun| {
        let (record, list) = run.prompts.unwrap();
        assert_eq!(record.get("held").unwrap().state, PromptState::Undelivered);
        let prompt = list.0.into_iter().find(|p| p.prompt_id == "held").unwrap();
        (prompt.text.unwrap(), prompt.attachments)
    };
    let expected = (
        "held".to_string(),
        vec!["/one".to_string(), "/two".to_string()],
    );
    assert_eq!(held(core.carried_run()), expected);
    let handle = serving(core);
    handle.close();
    assert!(handle.is_closed());
    assert_eq!(held(handle.carried_run()), expected);
    // A failed Restart can still reopen this run. Reading its copy
    // must not settle the real queue.
    with_core(&handle, |core| {
        assert_eq!(core.record.get("held").unwrap().state, PromptState::Waiting);
        assert_eq!(snapshot_queue(core), ["held"]);
        assert!(core.undelivered.0.is_empty());
    });

    for link in [Link::Gone, refused_for_good()] {
        let mut core = idle_with_history();
        queue_behind_question(&mut core);
        let handle = serving(core);
        retire(&handle.shared, link.clone());
        assert!(
            handle.shared.state.lock().expect("state").core.is_none(),
            "the premise: {link:?} dropped the core"
        );
        let carried = handle.carried_run();
        assert!(carried.transcript.is_empty(), "{link:?}");
        assert_eq!(carried.conversation, None, "{link:?}");
        assert_eq!(held(carried), expected, "{link:?}");
    }
}

/// Why: Delete and an orderly stop close a runtime before its host is known
/// to have ended. Closing one that had refused its host for good after
/// witnessing an exit replaced the link that recorded the refusal and kept
/// the exit, which then read as "the agent has ended": until the teardown
/// was done the session listed `agent_ended`, so an Uninstall of its host
/// could pass over an agent that may still run there (R-N0Z5E, R-CF6Z6).
/// `close_if` reads a closed runtime the same way, and must not let a
/// Restart go on to stop anything on that exit (R-BQ832).
///
/// The refusal itself must outlive the close too: the session's record can
/// hold an exit of its own, which would show again as soon as nothing said
/// the host had been refused.
///
/// Specified: with a witnessed exit in its core, a runtime that refused its
/// host for good cannot tell whether its agent runs and says the host was
/// refused, both before it is closed and in `close_if`'s reading and the
/// published status afterwards. The runtime dropped its core with the
/// refusal, so that reading takes the exit from the status the runtime kept.
/// A runtime reopened on that host is told of the refusal.
#[test]
fn closing_a_runtime_that_refused_its_host_never_reports_its_agent_ended() {
    let cannot_tell = |status: &DirectStatus| {
        let core = status.core.as_ref().expect("the premise: a core");
        assert!(core.exit.is_some(), "the premise: it holds the exit");
        assert_eq!(status.agent_running(), None, "{:?}", status.link);
        assert!(status.refused_for_good(), "{:?}", status.link);
    };
    let mut core = idle_with_history();
    core.on_exited(ChildExit::Code(1), 10, false);
    let handle = serving(core);
    retire(&handle.shared, refused_for_good());
    cannot_tell(&handle.status());

    handle.close();
    let reading = handle
        .close_if(|reading| reading.status.agent_running() == Some(false))
        .expect_err("a closed runtime's exit is not its agent's end");
    assert_eq!(reading.status.link, Link::Closed { refused: true });
    cannot_tell(&reading.status);
    // What the runtime's task publishes once it notices the close (`run`).
    set_closed(&handle.shared);
    cannot_tell(&handle.status());
    assert!(handle.known_run().refused);
}

/// Why: a refusal handed to a reopened runtime outranks the exit in the
/// session's record. One that outlived the runtime's own answer about the
/// host would leave a working session, or one whose agent has ended, listed
/// as Unknown for good (R-N0Z5E).
///
/// Specified: a runtime told that its host was refused before says so until
/// it adopts the host or finds it gone, and no longer afterwards.
#[test]
fn a_carried_refusal_ends_when_the_host_is_adopted_or_gone() {
    let told = || {
        let handle = serving(idle_with_history());
        handle.report(DirectStatus {
            link: Link::Connecting,
            core: None,
            refused_before: true,
        });
        assert!(handle.status().refused_for_good(), "premise");
        handle
    };
    let adopting = told();
    publish_status(&adopting.shared, true);
    assert_eq!(adopting.status().link, Link::Connected);
    assert!(!adopting.status().refused_for_good());

    let gone = told();
    retire(&gone.shared, Link::Gone);
    assert!(!gone.status().refused_for_good());
}

/// Why: when a reconnect finds a host it can't use at the session's
/// socket, that host may hold another run than the one the session last
/// showed. Restart's refusal then has to say that Delete is blocked as well,
/// which it decides from whether both name one run (R-KMFRF, R-BQ832). The
/// check at the close used to forget the shown run once it was dropped, so
/// the other host's run passed for it.
///
/// Specified: a runtime that dropped run A for a host refused for good reads,
/// at the close, the same status it publishes. A host naming A gives A, and
/// one naming run B gives no run.
#[test]
fn a_close_after_the_run_was_dropped_still_compares_the_run_it_showed() {
    let run = |id: u8| Some(FailedRun::Id([id; 16]));
    for (found, named) in [(run(1), run(1)), (run(2), None)] {
        let mut core = idle_with_history();
        core.run_id = run(1);
        let handle = serving(core);
        retire(
            &handle.shared,
            Link::Unavailable {
                retry_refusal: None,
                reason: "its checkpoint was refused".to_string(),
                stopped: Some(Stopped::NewerCheckpoint),
                run_id: found,
            },
        );
        let reading = handle
            .close_if(|_| false)
            .expect_err("the reading is what this looks at");
        assert_eq!(reading.status, handle.status());
        assert_eq!(reading.status.run_id(), named);
    }
}

/// The id the core's catch-up snapshot gives its oldest held prompt.
fn oldest_held_id(core: &Core) -> String {
    match core.snapshot() {
        DirectAgentOutput::Snapshot(snapshot) => snapshot.queued_prompts[0].prompt_id.clone(),
        other => panic!("expected a snapshot, got {other:?}"),
    }
}

/// A stop from a viewer still waiting to learn whether the prompt
/// entered the queue or went straight to the agent.
fn stop_send(id: &str, if_waiting: Option<IfWaiting>) -> DirectAgentInput {
    DirectAgentInput::Stop {
        target: StopTarget::Prompt {
            prompt_id: id.into(),
            if_waiting,
        },
    }
}

/// Taking a prompt back costs no write-ahead room, but the very same
/// key on a running prompt could send a cancel. Judge both branches
/// before letting a stop past the admission check.
#[test]
fn a_stop_can_bypass_backpressure_only_when_it_cannot_cancel() {
    let mut core = idle_with_history();
    queue_behind_question(&mut core);
    assert_eq!(oldest_held_id(&core), "held");
    let turn = core.status().turn.unwrap().turn;
    core.deferred = true;
    for stop in [
        stop_send("working", Some(IfWaiting::TakeBack)),
        stop_send("held", Some(IfWaiting::Turn(turn))),
        stop(turn),
    ] {
        assert_eq!(core.on_input(stop, 8), Err(NOT_READING_INPUT.into()));
    }
    core.on_input(stop_send("held", None), 8).unwrap();
    assert_eq!(oldest_held_id(&core), "held");
    core.on_input(stop_send("held", Some(IfWaiting::TakeBack)), 9)
        .unwrap();
    assert!(snapshot_queue(&core).is_empty());
    assert_eq!(
        core.record.get("held").unwrap().state,
        PromptState::TakenBack
    );
    assert!(core.queue_change_unsaved());
    assert_eq!(core.status().turn.unwrap().turn, turn);
}

/// Why: R-650Q4, R-HCKBW. A retraction sends the agent nothing, so only a
/// checkpoint the host accepts makes it stick: a core rebuilt from an
/// older one still holds the prompt and will send it. Showing the removal
/// before then would tell the user a prompt is back in their hands that
/// may still run. A retraction changes only the queue, which its live
/// update carries whole, so unlike a cleared conversation it must not end
/// viewers' streams (R-ZE9PQ).
///
/// Specified: with a prompt held behind a question, retracting it asks
/// for a checkpoint at once and leaves the core unsaved; a viewer then
/// gets nothing, and the session still reads as Waiting; once a
/// checkpoint taken after it is accepted, the viewer gets exactly one
/// batch holding exactly an empty queue update naming the prompt's id, its
/// stream stays open, and the snapshot lists no held prompt.
#[test]
fn a_retraction_reaches_viewers_once_a_checkpoint_holds_it() {
    let mut state = shared_with_history();
    queue_behind_question(state.core.as_mut().expect("core"));
    sync_viewers(&mut state);
    let mut viewer = state.viewers.subscribe();
    let core = state.core.as_mut().expect("core");
    let id = oldest_held_id(core);
    core.take_urgent();
    core.on_input(take_back(&id), 8).expect("retracted");
    assert!(core.take_urgent(), "checkpoint at once");
    assert!(core.queue_change_unsaved());
    assert_eq!(listed(core), SessionStatus::Waiting);
    sync_viewers(&mut state);
    assert!(
        matches!(
            viewer.try_recv(),
            Err(broadcast::error::TryRecvError::Empty)
        ),
        "nothing is shown before a checkpoint holds the retraction"
    );

    let core = state.core.as_mut().expect("core");
    core.recorded_through(core.input_mark());
    assert!(!core.queue_change_unsaved());
    sync_viewers(&mut state);
    let batch = viewer.try_recv().expect("the retraction was published");
    assert_eq!(
        batch.iter().cloned().collect::<Vec<_>>(),
        [DirectAgentOutput::QueueUpdated {
            prompts: Vec::new(),
            retracted: Some(id),
        }]
    );
    assert!(
        !viewer_ended(&mut viewer),
        "a retraction keeps viewers attached"
    );
    assert!(snapshot_queue(state.core.as_ref().expect("core")).is_empty());
}

/// Why: an attach is served a snapshot of the core as it is, and a core
/// that took a retraction no checkpoint holds already lists the queue
/// without the prompt; a reconnect could still put it back (R-650Q4). The
/// attach is refused instead, as one during an unsaved clear is, and
/// retried (R-ZE9PQ).
///
/// Specified: a connected handle whose core retracted its held prompt with
/// no checkpoint accepted since refuses an attach with a reason naming the
/// pending change without marking it lasting. Once a checkpoint
/// taken after it is accepted, the attach is served a snapshot with no
/// held prompt.
#[test]
fn an_attach_waits_for_a_retraction_to_be_saved() {
    let handle = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Connected,
        core: None,
        refused_before: false,
    });
    let mut core = idle_with_history();
    queue_behind_question(&mut core);
    let id = oldest_held_id(&core);
    core.recorded_through(core.input_mark());
    core.on_input(take_back(&id), 8).expect("retracted");
    handle.shared.state.lock().expect("state").core = Some(core);

    let refusal = handle.attach().expect_err("not yet saved");
    assert!(
        refusal.message.contains("queued prompts") && !refusal.lasting_refusal,
        "{}",
        refusal.message
    );

    with_core(&handle, |core| core.recorded_through(core.input_mark()));
    let (snapshot, _, _, _) = handle.attach().expect("saved");
    let DirectAgentOutput::Snapshot(snapshot) = snapshot else {
        panic!("expected a snapshot");
    };
    assert!(snapshot.queued_prompts.is_empty());
}

/// Why: R-PS4ZX refuses a viewer's input while the record of unwritten
/// messages has no room for what the step could send, but a retraction
/// sends nothing, so refusing it would only keep the user from taking a
/// prompt back from an agent that is not reading (R-HCKBW). A retraction of
/// a prompt that already left is a no-op, which must not ask for a
/// checkpoint or hold viewers back.
///
/// Specified: with the agent's output deferred, a prompt is refused as not
/// read, while a retraction of the held prompt succeeds and removes it; a
/// second retraction of the same id then succeeds with no checkpoint
/// asked for, no event and no unsaved change.
#[test]
fn a_retraction_is_taken_while_the_agent_is_not_reading_its_input() {
    let mut core = idle_with_history();
    queue_behind_question(&mut core);
    let id = oldest_held_id(&core);
    core.recorded_through(core.input_mark());
    core.take_fresh();
    core.take_urgent();
    core.deferred = true;
    assert_eq!(
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "more".into(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
            8,
        ),
        Err(NOT_READING_INPUT.to_string())
    );
    core.on_input(take_back(&id), 9)
        .expect("a retraction is taken anyway");
    assert!(snapshot_queue(&core).is_empty());
    assert!(core.take_urgent());

    core.recorded_through(core.input_mark());
    core.take_fresh();
    core.on_input(take_back(&id), 10)
        .expect("a stale retraction is no error");
    assert!(!core.take_urgent(), "nothing changed, nothing to save");
    assert!(!core.queue_change_unsaved());
    assert!(core.take_fresh().is_empty());
}

/// Why: R-HCKBW promises that a retraction is taken even while an ended
/// agent refuses other input. Between the agent closing its output and the
/// grace after it running out, the run already counts as ended but has not
/// dropped its queue yet, so a retraction there removes a real prompt and
/// must be saved like any other; once the queue is dropped, the same
/// request is the silent no-op it is for any prompt already gone.
///
/// Specified: with two prompts held and the agent's output closed, a new
/// prompt is refused as the agent no longer running, while retracting the
/// oldest held prompt succeeds, leaves only the other, and asks for a
/// checkpoint with the change unsaved; after the agent exits and its queue
/// is dropped, retracting the remaining prompt's id succeeds with no
/// checkpoint asked for, no unsaved change and no event.
#[test]
fn a_retraction_is_taken_while_the_agent_closes_its_output() {
    let mut core = idle_with_history();
    queue_behind_question(&mut core);
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "later".into(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        },
        8,
    )
    .expect("queued");
    let (first, second) = match core.snapshot() {
        DirectAgentOutput::Snapshot(snapshot) => (
            snapshot.queued_prompts[0].prompt_id.clone(),
            snapshot.queued_prompts[1].prompt_id.clone(),
        ),
        other => panic!("expected a snapshot, got {other:?}"),
    };
    core.recorded_through(core.input_mark());
    core.take_fresh();
    core.take_urgent();

    core.on_stream_closed(Stream::Stdout, 9);
    assert_eq!(
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "more".into(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
            10,
        ),
        Err("the agent is no longer running".to_string()),
        "the premise: the run counts as ended during the grace"
    );
    assert_eq!(
        core.on_input(stop_send(&first, Some(IfWaiting::Turn(1))), 10),
        Err("the agent is no longer running".into())
    );
    core.on_input(stop_send(&first, Some(IfWaiting::TakeBack)), 11)
        .expect("Escape can still take the waiting prompt back");
    assert_eq!(snapshot_queue(&core), ["later"]);
    assert!(core.take_urgent());
    assert!(core.queue_change_unsaved());

    core.on_exited(ChildExit::Signal(15), 12, false);
    core.settle_closed_output(12 + CLOSED_OUTPUT_GRACE_MS);
    assert!(
        snapshot_queue(&core).is_empty(),
        "the end dropped the queue"
    );
    core.recorded_through(core.input_mark());
    core.take_fresh();
    core.take_urgent();
    core.on_input(take_back(&second), 13)
        .expect("a retraction after the end is no error");
    assert!(!core.take_urgent(), "nothing changed, nothing to save");
    assert!(!core.queue_change_unsaved());
    assert!(core.take_fresh().is_empty());
}

/// The user can try again if the host never saved a take-back. The
/// record and queue must agree on the same prompt ID on either side
/// of that checkpoint, without a speculative recovery warning.
#[test]
fn an_unsaved_take_back_can_be_tried_again() {
    let mut core = idle_with_history();
    queue_behind_question(&mut core);
    let id = oldest_held_id(&core);
    let mark = core.input_mark();
    let mut before = from_checkpoint(core.checkpoint_body(), core.offset());
    core.on_input(take_back(&id), 8).expect("retracted");
    core.recorded_through(mark);
    assert_eq!(snapshot_queue(&before), ["held"]);
    before.warn_about_lost_input(&core);
    assert!(before.take_fresh().is_empty());
    assert_eq!(before.record.get(&id).unwrap().state, PromptState::Waiting);
    before.on_input(take_back(&id), 9).unwrap();
    assert!(snapshot_queue(&before).is_empty());

    let mut after = from_checkpoint(core.checkpoint_body(), core.offset());
    core.recorded_through(core.input_mark());
    after.warn_about_lost_input(&core);
    assert!(after.take_fresh().is_empty());
    assert!(snapshot_queue(&after).is_empty());
    assert_eq!(after.record.get(&id).unwrap().state, PromptState::TakenBack);
}

/// A removal has no agent input to replay. Its checkpoint can have the
/// same output offset as the previous one, so keep the coverage mark
/// taken with this body even if another removal arrives before acceptance.
fn retraction_checkpoint(core: &mut Core) -> (CheckpointV1Out, u64, u64) {
    assert!(core.delivered(), "a retraction added pending input");
    let body = core.checkpoint_body();
    assert!(body.runtime.intents.is_empty());
    (body, core.offset(), core.input_mark())
}

/// Rebuild with the same question and turn, and no agent input to replay.
/// Only the displaced core knows about a removal that didn't stick.
/// A supervisor process restart would lose that evidence.
fn replacement_after_retractions(old: &Core, body: CheckpointV1Out, offset: u64) -> Core {
    let DirectAgentOutput::Snapshot(before) = old.snapshot() else {
        panic!("expected a snapshot");
    };
    assert_eq!(before.pending_permissions.len(), 1);
    assert!(before.turn.is_some());
    let mut replacement = from_checkpoint(body, offset);
    replacement.warn_about_lost_input(old);
    assert!(replacement.delivered(), "no agent input to replay");
    let DirectAgentOutput::Snapshot(snapshot) = replacement.snapshot() else {
        panic!("expected a snapshot");
    };
    assert_eq!(snapshot.pending_permissions, before.pending_permissions);
    assert_eq!(snapshot.turn, before.turn);
    replacement
}

/// Two removals can share an output offset. Only the checkpoint body
/// tells a replacement which prompts are still queued (R-650Q4).
///
/// In the desktop order each removal reaches the viewer as soon as it
/// sticks. Losing the connection after only the first was saved brings
/// back the older prompt. Saving both leaves an empty queue.
#[test]
fn two_retractions_survive_only_as_far_as_the_accepted_checkpoint() {
    two_retractions_across_a_disconnect(false);
}

/// An older acknowledgement must leave a later removal unsaved (R-05KGH).
/// In this synthetic order the core must hold both updates and then
/// publish them in order, with the same recovery as when
/// each removal was acknowledged in turn.
#[test]
fn a_late_checkpoint_acknowledgement_cannot_publish_a_second_retraction() {
    two_retractions_across_a_disconnect(true);
}

/// Take back both prompts behind a permission question, newest first.
/// Delay the first acceptance past the second removal only in the
/// synthetic case. Neither removal should produce any agent input.
fn two_retractions_across_a_disconnect(delayed: bool) {
    let mut state = shared_with_history();
    let core = state.core.as_mut().expect("core");
    queue_behind_question(core);
    assert_eq!(prompts_in_record(core), ["working"]);
    all_written(core);
    sync_viewers(&mut state);
    let mut viewer = state.viewers.subscribe();
    let core = state.core.as_mut().expect("core");
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "newer".into(),
            attachments: vec![],
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        },
        8,
    )
    .expect("queued behind the same question");
    sync_viewers(&mut state);
    let published = drain(&mut viewer);
    let [
        DirectAgentOutput::QueueUpdated {
            prompts,
            retracted: None,
        },
    ] = published.as_slice()
    else {
        panic!("expected the published queue, got {published:?}");
    };
    let [older, newer] = prompts.as_slice() else {
        panic!("expected two prompts, got {prompts:?}");
    };
    assert_eq!(
        (older.text.as_str(), newer.text.as_str()),
        ("held", "newer")
    );
    assert_ne!(older.prompt_id, newer.prompt_id);
    let first_update = DirectAgentOutput::QueueUpdated {
        prompts: vec![older.clone()],
        retracted: Some(newer.prompt_id.clone()),
    };
    let second_update = DirectAgentOutput::QueueUpdated {
        prompts: vec![],
        retracted: Some(older.prompt_id.clone()),
    };

    let core = state.core.as_mut().expect("core");
    assert!(core.delivered(), "only queued prompts remain");
    core.take_urgent();
    core.on_input(take_back(&newer.prompt_id), 9)
        .expect("take back newest");
    assert!(core.take_urgent());
    assert_eq!(snapshot_queue(core), ["held"]);
    let (first, offset, mark) = retraction_checkpoint(core);
    sync_viewers(&mut state);
    assert!(drain(&mut viewer).is_empty());
    if !delayed {
        state.core.as_mut().expect("core").recorded_through(mark);
        sync_viewers(&mut state);
        assert_eq!(drain(&mut viewer), std::slice::from_ref(&first_update));
    }

    let core = state.core.as_mut().expect("core");
    core.on_input(take_back(&older.prompt_id), 10)
        .expect("take back remaining prompt");
    assert!(core.take_urgent());
    assert!(snapshot_queue(core).is_empty());
    assert!(core.delivered());
    sync_viewers(&mut state);
    assert!(drain(&mut viewer).is_empty());
    if delayed {
        state.core.as_mut().expect("core").recorded_through(mark);
        sync_viewers(&mut state);
        assert!(drain(&mut viewer).is_empty(), "both updates must wait");
    }

    // Keep the original core to try the disconnect one checkpoint later.
    let core = state.core.as_mut().expect("core");
    assert!(
        core.queue_change_unsaved(),
        "the second removal is still pending"
    );
    let mut partial = replacement_after_retractions(core, first, offset);
    assert_eq!(snapshot_queue(&partial), ["held"]);
    assert!(partial.take_fresh().is_empty());
    assert_eq!(
        partial.record.get(&older.prompt_id).unwrap().state,
        PromptState::Waiting
    );
    assert_eq!(
        partial.record.get(&newer.prompt_id).unwrap().state,
        PromptState::TakenBack
    );

    let (second, offset, mark) = retraction_checkpoint(core);
    core.recorded_through(mark);
    assert!(!core.queue_change_unsaved());
    sync_viewers(&mut state);
    let expected = if delayed {
        vec![first_update, second_update]
    } else {
        vec![second_update]
    };
    assert_eq!(drain(&mut viewer), expected);
    let mut complete =
        replacement_after_retractions(state.core.as_ref().expect("core"), second, offset);
    assert!(snapshot_queue(&complete).is_empty());
    assert!(complete.take_fresh().is_empty());
}

/// Why: a viewer sees a step's events together only because the runtime
/// publishes each step whole, as one [`DirectEventBatch`]. The viewer
/// sender's own tests feed it batches they build, so they cannot catch a
/// runtime that splits a step across publishes, which would let a viewer's
/// refusal land between a prompt and its turn again (R-6A50T;
/// `trailing-startup-prompt-order` in `TRIAGE_OUTCOMES_ARCHIVE.md`).
///
/// Specified: a prompt sent to an idle session reaches a viewer attached
/// before it as exactly one batch, in which the prompt's `UserPrompt` is
/// directly followed by its `TurnStarted`.
#[test]
fn a_prompt_and_its_turn_start_reach_a_viewer_in_one_batch() {
    let mut state = shared_with_history();
    let mut viewer = state.viewers.subscribe();
    state
        .core
        .as_mut()
        .expect("core")
        .on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "next".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
            10,
        )
        .expect("an idle session takes the prompt");
    sync_viewers(&mut state);
    let batch = viewer.try_recv().expect("the step was published");
    assert!(
        matches!(
            viewer.try_recv(),
            Err(broadcast::error::TryRecvError::Empty)
        ),
        "the step is one batch"
    );
    let sent = batch
        .iter()
        .position(
            |event| matches!(event, DirectAgentOutput::UserPrompt { text, .. } if text == "next"),
        )
        .unwrap_or_else(|| panic!("the prompt is in the batch: {batch:?}"));
    assert!(
        matches!(
            batch.get(sent + 1),
            Some(DirectAgentOutput::TurnStarted { .. })
        ),
        "its turn starts right after it: {batch:?}"
    );
}

/// The conversation `core` reports once the host has accepted a checkpoint
/// taken now. A conversation a `/clear` opened is reported only from then
/// on (runtime module docs, "Publishing a cleared conversation"), so a test
/// about which conversation a clear leaves, rather than about when it is
/// published, reads it here.
fn saved_conversation(core: &mut Core) -> Option<String> {
    core.recorded_through(core.input_mark());
    core.status().conversation
}

/// The first `/clear` after [`idle_with_history`] has request ID 3.
/// The same answer can arrive live or in the host's replay.
fn first_clear_answer(opens: bool) -> &'static [u8] {
    if opens {
        b"{\"jsonrpc\":\"2.0\",\"id\":3,\"result\":{\"sessionId\":\"s2\"}}\n"
    } else {
        b"{\"jsonrpc\":\"2.0\",\"id\":3,\"error\":{\"code\":-32603,\"message\":\"no\"}}\n"
    }
}

/// One `session/update` line from the agent in conversation `s2`
/// advertising configuration options far past the event bound: 64 options
/// of 64 choices with long names, each option's current choice its last.
fn enormous_config_update() -> Vec<u8> {
    let options: Vec<serde_json::Value> = (0..64)
        .map(|option| {
            serde_json::json!({
                "id": format!("option-{option}"),
                "name": format!("option {option}"),
                "category": "other",
                "currentValue": format!("choice-{option}-63"),
                "options": (0..64)
                    .map(|choice| serde_json::json!({
                        "value": format!("choice-{option}-{choice}"),
                        "name": format!("choice {choice} {}", "x".repeat(300)),
                    }))
                    .collect::<Vec<_>>(),
            })
        })
        .collect();
    let mut line = serde_json::to_vec(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "session/update",
        "params": { "sessionId": "s2", "update": {
            "sessionUpdate": "config_option_update",
            "configOptions": options,
        } },
    }))
    .expect("encodes");
    line.push(b'\n');
    line
}

/// Why: an agent that advertises enormous configuration lists made every
/// meta update a message past the viewer stream's bound, which ended every
/// viewer's attachment each time (R-7KWMV), and kept in the transcript,
/// enough of them pushed a conversation clear's warnings out of every
/// snapshot (R-BWGME). A clear makes the agent advertise its settings
/// again, so the two met right after one.
///
/// Specified: after a `/clear` opened the new conversation and a warning was
/// shown there, forty updates advertising 64 options of 64 long choices
/// each reach viewers as events the stream encodes, and a snapshot taken
/// after them still shows the warning and nothing older left out.
#[test]
fn huge_advertised_settings_after_a_clear_reach_viewers_and_keep_its_warnings() {
    let mut core = idle_with_history();
    core.on_input(DirectAgentInput::NewConversation, 5)
        .expect("open");
    stdout(&mut core, first_clear_answer(true), 8);
    core.notice(NoticeKind::Warning, "something to keep".to_string());
    core.recorded_through(core.input_mark());
    assert_eq!(core.status().conversation.as_deref(), Some("s2"), "premise");
    let _ = core.take_fresh();
    let kept = ["something to keep"];
    let DirectAgentOutput::Snapshot(before) = core.snapshot() else {
        panic!("a snapshot")
    };
    assert_eq!(
        warnings(&before.transcript),
        kept,
        "premise: the warning is shown before the updates"
    );
    let update = enormous_config_update();
    assert!(
        update.len() > farhelm_proto::direct_agent::DIRECT_AGENT_MAX_OUTPUT_MESSAGE,
        "premise: one update's settings alone are past the stream's bound"
    );
    for at in 0..40 {
        stdout(&mut core, &update, 9 + at);
    }
    let fresh = core.take_fresh();
    let metas = fresh
        .iter()
        .filter(|event| matches!(event, DirectAgentOutput::SessionMetaUpdated(_)))
        .count();
    assert_eq!(
        metas, 40,
        "premise: each update reached viewers: {fresh:.300?}"
    );
    for event in &fresh {
        event.encode().expect("the stream sends every live event");
    }
    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        panic!("a snapshot")
    };
    assert_eq!(warnings(&snapshot.transcript), kept);
    assert!(!snapshot.earlier_omitted);
}

/// Configuration options far past the event bound: 64 options of 64
/// choices with long names, the first the model's with `model` current,
/// the rest of no category the driver acts on.
fn enormous_model_options(model: &str) -> serde_json::Value {
    (0..64)
        .map(|option| {
            serde_json::json!({
                "id": format!("option-{option}"),
                "name": format!("option {option}"),
                "category": if option == 0 { "model" } else { "other" },
                "currentValue": if option == 0 {
                    model.to_string()
                } else {
                    format!("choice-{option}-63")
                },
                "options": (0..64)
                    .map(|choice| serde_json::json!({
                        "value": format!("choice-{option}-{choice}"),
                        "name": format!("choice {choice} {}", "x".repeat(300)),
                    }))
                    .collect::<Vec<_>>(),
            })
        })
        .collect()
}

/// Finish replay successfully but offer no asking mode. Guarded must fail
/// after the replay has taken the carried transcript's place.
fn unguardable_load() -> Vec<u8> {
    agent_line(serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "result": {"configOptions": [bypass_only()]}
    }))
}

/// The only mode on offer bypasses permission checks, so even a
/// successful opening leaves Guarded with no switch it can request.
fn bypass_only() -> serde_json::Value {
    serde_json::json!({
        "id": "mode", "name": "Mode", "type": "select", "currentValue": "yolo",
        "options": [{"value": "yolo", "name": "Bypass permissions"}]
    })
}

/// One JSON-RPC line from the agent, newline-terminated.
fn agent_line(message: serde_json::Value) -> Vec<u8> {
    let mut line = serde_json::to_vec(&message).expect("encodes");
    line.push(b'\n');
    line
}

/// Why: a `/clear` carries the old conversation's model into the new one
/// by its choice ID, resolved against the whole list the agent advertised
/// (R-BWGME), while what viewers are sent of that list is cut to the
/// event bound (R-PS4ZX). Cutting the driver's own copy would lose a
/// carried choice the cut left out; leaving the live events uncut ended
/// every viewer's attachment as the new conversation was set up.
///
/// Specified: with enormous settings in both conversations, the model
/// chosen in the old one, the last of its 64 choices, is set in the new
/// one, whose answer named the first as current; every event viewers get
/// through the opening and the confirmation encodes, and the last settings
/// they get show the carried model as current.
#[test]
fn a_clear_carries_a_model_the_live_cut_leaves_out() {
    let mut core = idle_with_history();
    stdout(
        &mut core,
        &agent_line(serde_json::json!({
            "jsonrpc": "2.0",
            "method": "session/update",
            "params": { "sessionId": "s1", "update": {
                "sessionUpdate": "config_option_update",
                "configOptions": enormous_model_options("choice-0-63"),
            } },
        })),
        5,
    );
    core.on_input(DirectAgentInput::NewConversation, 6)
        .expect("open");
    let _ = core.take_fresh();
    let opening = agent_line(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 3,
        "result": {
            "sessionId": "s2",
            "configOptions": enormous_model_options("choice-0-0"),
        },
    }));
    assert!(
        opening.len() > farhelm_proto::direct_agent::DIRECT_AGENT_MAX_OUTPUT_MESSAGE,
        "premise: the settings alone are past the stream's bound"
    );
    stdout(&mut core, &opening, 9);
    assert_eq!(saved_conversation(&mut core).as_deref(), Some("s1"));
    let carry = core.intents.back().expect("the carried model goes out");
    assert_eq!(carry.kind, OutboundKind::ClearSetup);
    let request: serde_json::Value =
        serde_json::from_slice(&carry.bytes).expect("a JSON-RPC request");
    assert_eq!(request["method"], "session/set_config_option");
    assert_eq!(request["params"]["value"], "choice-0-63");
    let id = request["id"].clone();
    stdout(
        &mut core,
        &agent_line(serde_json::json!({ "jsonrpc": "2.0", "id": id, "result": {} })),
        10,
    );
    assert_eq!(saved_conversation(&mut core).as_deref(), Some("s2"));

    let fresh = core.take_fresh();
    for event in &fresh {
        event.encode().expect("the stream sends every live event");
    }
    let shown = fresh
        .iter()
        .rev()
        .find_map(|event| match event {
            DirectAgentOutput::SessionMetaUpdated(meta) => Some(meta),
            _ => None,
        })
        .expect("the settings reach viewers");
    assert_eq!(
        shown
            .config_options
            .iter()
            .find(|option| option.id == "option-0")
            .map(|option| option.current.as_str()),
        Some("choice-0-63"),
        "the carried model shows as current"
    );
}

/// Why: R-650Q4. A `/clear` lost with the connection may have run all the
/// same. Another one would leave the conversation it opened, so the warning
/// must not invite the user to just repeat it, as it does for a prompt.
///
/// Specified: a core rebuilt from a checkpoint taken before a clear was
/// sent, replacing the core that sent it, warns once, and tells the user to
/// check the conversation first.
#[test]
fn a_lost_clear_is_not_offered_for_a_blind_retry() {
    let mut idle = idle_with_history();
    let mut replacement = from_checkpoint(idle.checkpoint_body(), idle.offset());
    idle.on_input(DirectAgentInput::NewConversation, 5)
        .expect("open");
    replacement.warn_about_lost_input(&idle);
    let notices = warnings(&replacement.take_fresh());
    assert_eq!(notices.len(), 1);
    assert!(
        notices[0].contains("Check the conversation before using /clear again."),
        "{}",
        notices[0]
    );
    assert!(!notices[0].contains("again if the agent"));
}

/// A prompt another agent queued while a clear was opening can go
/// out on replay if its take-back wasn't saved. The fresh record must
/// show that prompt sent whichever conversation the clear leaves.
#[test]
fn replay_can_release_a_prompt_before_a_take_back_is_saved() {
    for opens in [true, false] {
        let mut core = idle_with_history();
        core.on_input(DirectAgentInput::NewConversation, 5)
            .expect("open");
        // The first request reached the agent before the connection
        // was lost. Only the retraction, which sent nothing, is at risk.
        core.assign(1_000);
        let (start, bytes) = core.next_unsent().expect("session/new");
        core.recorded_through(core.input_mark());
        core.mark_sent(start);
        core.acknowledged(
            start + bytes.len() as u64,
            agent_host::protocol::InputOutcome::Written,
        );
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "held".into(),
                attachments: vec![],
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
            6,
        )
        .expect("queued");
        assert!(core.delivered());
        let mut restored = from_checkpoint(core.checkpoint_body(), core.offset());
        assert_eq!(snapshot_queue(&restored), ["held"]);
        let id = oldest_held_id(&core);
        core.on_input(take_back(&id), 7).expect("taken back");
        assert!(snapshot_queue(&core).is_empty());
        assert!(core.delivered());

        let answer = first_clear_answer(opens);
        let info = adoption_info(restored.offset() + answer.len() as u64, None);
        restored.warn_about_lost_input(&core);
        assert!(
            !restored.caught_up_with(&info),
            "premise: the answer is replayed"
        );
        stdout(&mut restored, answer, 8);
        assert!(restored.caught_up_with(&info));
        let target = if opens { "s2" } else { "s1" };
        assert_eq!(saved_conversation(&mut restored).as_deref(), Some(target));
        assert!(snapshot_queue(&restored).is_empty());
        let transcript = transcript_of(&restored.snapshot());
        assert!(transcript.iter().any(|event| matches!(
            event, DirectAgentOutput::UserPrompt { text, .. } if text == "held"
        )));
        assert_eq!(restored.record.get(&id).unwrap().state, PromptState::Sent);
        assert!(
            !warnings(&transcript)
                .iter()
                .any(|text| text.contains("taken back"))
        );
    }
}

/// A prompt another agent sent while a clear was opening may already
/// have been shown to viewers. If the connection to the host drops before a
/// checkpoint holding it sticks, the core rebuilt from the stored one never
/// had it. The replacement lists it as undelivered
/// (R-650Q4). That warning goes into the restored transcript, so when the
/// clear's answer then replays and the transcript starts over for the new
/// conversation, it used to vanish before any viewer saw it: the prompt was
/// lost with no word (a trailing review found this; only the separate
/// warning about a lost removal was carried over). The fresh transcript must carry it
/// too (R-BWGME), and nothing lost may be sent again on its own.
///
/// Specified: an idle session's clear has its `session/new` recorded and
/// written; the stored checkpoint is taken then; a prompt is sent and the
/// clear holds it. A core rebuilt from that checkpoint, replacing the live
/// one, gets the clear's answer, either replayed from the host's journal or
/// arriving live once nothing is left to replay. When the answer opens `s2`,
/// the new conversation's snapshot carries exactly one warning that a
/// prompt was not delivered. When the agent refuses, the
/// old transcript keeps exactly one. Either way the prompt is not queued,
/// not shown as sent, and no prompt message waits to go to the agent.
#[test]
fn a_replayed_opening_keeps_each_lost_prompt_warning() {
    for (opens, replayed) in [(true, true), (false, true), (true, false), (false, false)] {
        let mut core = idle_with_history();
        core.on_input(DirectAgentInput::NewConversation, 5)
            .expect("open");
        core.assign(1_000);
        let (start, bytes) = core.next_unsent().expect("session/new");
        core.recorded_through(core.input_mark());
        core.mark_sent(start);
        core.acknowledged(
            start + bytes.len() as u64,
            agent_host::protocol::InputOutcome::Written,
        );
        // The last checkpoint the host accepted: it holds the clear, not
        // the prompt sent next.
        let mut restored = from_checkpoint(core.checkpoint_body(), core.offset());
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "later".into(),
                attachments: vec![],
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
            6,
        )
        .expect("held by the clear");
        assert_eq!(snapshot_queue(&core), ["later"]);
        assert!(
            snapshot_queue(&restored).is_empty(),
            "premise: the stored checkpoint missed the prompt"
        );
        assert!(
            core.unrecorded_user_messages().is_empty(),
            "premise: the only loss is the queued prompt"
        );

        let answer = first_clear_answer(opens);
        let tail = if replayed { answer.len() as u64 } else { 0 };
        let info = adoption_info(restored.offset() + tail, None);
        restored.warn_about_lost_input(&core);
        assert_eq!(
            !restored.caught_up_with(&info),
            replayed,
            "premise: where the answer comes from"
        );
        stdout(&mut restored, answer, 7);
        assert!(restored.caught_up_with(&info));
        // Even a successful opening isn't saved yet. If the host
        // disappears now, Restart still owes this prompt.
        let (_, list) = restored.carried_run().prompts.unwrap();
        assert_eq!(list.0.len(), 1);
        assert_eq!(list.0[0].text.as_deref(), Some("later"));
        let target = if opens { "s2" } else { "s1" };
        assert_eq!(saved_conversation(&mut restored).as_deref(), Some(target));
        assert_eq!(restored.undelivered.0.is_empty(), opens);

        let transcript = transcript_of(&restored.snapshot());
        let lost = warnings(&transcript)
            .into_iter()
            .filter(|notice| notice.contains("was not delivered") && notice.contains("later"))
            .count();
        assert_eq!(
            lost,
            1,
            "opens {opens}, replayed {replayed}: {:?}",
            warnings(&transcript)
        );
        assert!(
            snapshot_queue(&restored).is_empty(),
            "nothing is queued again"
        );
        assert!(
            !transcript.iter().any(|event| matches!(
                event, DirectAgentOutput::UserPrompt { text, .. } if text == "later"
            )),
            "the lost prompt is not shown as sent"
        );
        assert!(
            !restored
                .intents
                .iter()
                .any(|intent| intent.kind == OutboundKind::Prompt),
            "no prompt is sent again"
        );
    }
}

/// Why: R-05KGH's mid-run clear: the old conversation's transcript is no
/// longer what the agent has, and no live event can take it back from a
/// viewer, so viewers reattach to an empty one. A clear is
/// a reset, not a launch, so the session must read Idle throughout (no
/// Running flicker in the session list) and stderr meanwhile is the
/// agent's logging, not a checkout's progress. The request is a user's
/// message, so it is written ahead like a prompt (R-650Q4). The switch is
/// shown only once a checkpoint holding it is accepted: a reconnect that
/// rebuilds the core from an older one, after the journal lost the answer,
/// would end the clear in the old conversation after viewers, capture and
/// Restart had moved on (R-BWGME).
///
/// Specified: from an idle session with history and earlier events marked
/// omitted, a clear asks for an urgent checkpoint and counts as an
/// unrecorded user message of the new conversation kind; the session reads
/// Idle before the agent answers, stderr then is no checkout notice, and
/// the viewer attached before stays attached; once the agent names
/// conversation `s2`, the session still reads Idle and asks for a
/// checkpoint at once, but reports no conversation and keeps that viewer
/// until the host accepts a checkpoint taken after the answer (one taken
/// just before it and accepted after it does not count); then it
/// reports `s2`, the viewer is ended, and the snapshot holds none of the
/// old conversation's events and no omitted mark.
#[test]
fn a_clear_starts_an_empty_transcript_and_stays_idle() {
    let mut state = shared_with_history();
    let mut before = state.viewers.subscribe();
    let core = state.core.as_mut().expect("core");
    let DirectAgentOutput::Snapshot(old) = core.snapshot() else {
        panic!("a snapshot");
    };
    assert!(old.earlier_omitted, "the premise: earlier events omitted");
    assert!(said(&old.transcript).contains("old reply"), "the premise");
    assert_eq!(listed(core), SessionStatus::Idle);

    core.on_input(DirectAgentInput::NewConversation, 5)
        .expect("an idle session clears");
    assert!(core.take_urgent(), "checkpointed before it goes out");
    assert_eq!(
        core.unrecorded_user_messages(),
        [OutboundKind::NewConversation]
    );
    assert_eq!(
        listed(core),
        SessionStatus::Idle,
        "no Running while clearing"
    );
    let at = core.offset();
    core.on_output(at, Stream::Stderr, b"opening a new session\n", 6);
    sync_viewers(&mut state);
    let core = state.core.as_mut().expect("core");
    assert!(
        !viewer_ended(&mut before),
        "nothing changed for viewers before the agent answers"
    );
    assert!(
        !transcript_of(&core.snapshot()).iter().any(|event| matches!(
            event,
            DirectAgentOutput::Notice {
                kind: NoticeKind::CheckoutPrep,
                ..
            }
        )),
        "stderr while clearing is the agent's logging"
    );

    // A checkpoint encoded just before the answer arrives, whose acceptance
    // comes back after it: the answer can land inside that very request.
    let before_the_answer = core.input_mark();
    stdout(
        core,
        b"{\"jsonrpc\":\"2.0\",\"id\":3,\"result\":{\"sessionId\":\"s2\"}}\n",
        7,
    );
    assert_eq!(listed(core), SessionStatus::Idle);
    assert!(!core.status().ended_before_opening);
    // Until a checkpoint holding the switch is accepted, a reconnect could
    // still end the clear in `s1`, so nothing outside the core learns of
    // `s2` yet.
    assert!(
        core.wants_checkpoint_now() && core.take_urgent(),
        "the switch asks for a checkpoint at once"
    );
    core.recorded_through(before_the_answer);
    assert!(
        core.opening_unsaved(),
        "a checkpoint taken before the answer does not hold the switch"
    );
    assert_eq!(core.status().conversation, None, "nothing to capture yet");
    assert_eq!(
        core.carried_run().conversation.as_deref(),
        Some("s2"),
        "Restart reads a conversation not yet recorded"
    );
    sync_viewers(&mut state);
    assert!(
        !viewer_ended(&mut before),
        "the viewer keeps the old conversation until the switch is saved"
    );
    let core = state.core.as_mut().expect("core");
    core.recorded_through(core.input_mark());
    assert_eq!(core.status().conversation.as_deref(), Some("s2"));
    sync_viewers(&mut state);
    assert!(viewer_ended(&mut before), "the old conversation's viewer");
    let core = state.core.as_mut().expect("core");
    let DirectAgentOutput::Snapshot(new) = core.snapshot() else {
        panic!("a snapshot");
    };
    assert!(!new.earlier_omitted);
    assert!(
        !new.transcript.iter().any(|event| matches!(
            event,
            DirectAgentOutput::UserPrompt { .. } | DirectAgentOutput::AssistantTextDelta { .. }
        )),
        "the old conversation is gone: {:?}",
        new.transcript
    );
}

/// Why: a trailing review found a clear shown as done that could come
/// undone. The switch went out before any checkpoint held it; a reconnect
/// then rebuilt the core from the older checkpoint, the host's journal had
/// trimmed the agent's answer meanwhile (agent host R-G7KCV), and the
/// rebuilt core ended the clear in the old conversation, which later
/// prompts and Restart went back to (R-BWGME). The switch is now published
/// only once a checkpoint holding it is accepted, so a core rebuilt after
/// that no longer needs the journal to know where the run is.
///
/// Specified: from an idle session in `s1`, a clear whose request was
/// written and which the agent answers naming `s2` reports no conversation
/// until the host accepts the checkpoint taken after the answer, and `s2`
/// from then on. A core rebuilt from that stored checkpoint whose next
/// record is a gap is in `s2` with no warning that the conversation was not
/// cleared: it reports `s2`, a Restart reads `s2` as the run's conversation,
/// and the next prompt is sent to `s2`. Rebuilt instead from the checkpoint
/// stored before the answer, the same gap ends the clear in `s1` with that
/// warning: the case the live core never published.
///
/// The two halves pin different things. The rebuilt cores only pin the
/// premise, plain checkpoint semantics that held before the fix too: a
/// saved switch survives a reconnect that lost the answer, and an unsaved
/// one does not. What pins the fix is that the live core reports no
/// conversation in between, so nothing was shown that the second rebuild
/// takes back.
#[test]
fn a_published_clear_survives_a_reconnect_whose_journal_lost_the_answer() {
    let mut core = idle_with_history();
    core.on_input(DirectAgentInput::NewConversation, 5)
        .expect("an idle session clears");
    core.assign(1_000);
    let (start, bytes) = core.next_unsent().expect("the clear's session/new");
    core.recorded_through(core.input_mark());
    let before_answer = (core.checkpoint_body(), core.offset());
    core.mark_sent(start);
    core.acknowledged(
        start + bytes.len() as u64,
        agent_host::protocol::InputOutcome::Written,
    );
    stdout(&mut core, first_clear_answer(true), 6);
    assert_eq!(core.status().conversation, None, "not yet saved");
    let mark = core.input_mark();
    let saved = (core.checkpoint_body(), core.offset());
    core.recorded_through(mark);
    assert_eq!(core.status().conversation.as_deref(), Some("s2"));

    let (body, at) = saved;
    let mut rebuilt = from_checkpoint(body, at);
    rebuilt.reconcile(&crate::direct_agent::checkpoint::tests::info(
        start + bytes.len() as u64,
        start + bytes.len() as u64,
        agent_host::protocol::StdinState::Open,
    ));
    rebuilt.on_gap(at, at + 4096, 7);
    assert!(
        !warnings(&rebuilt.take_fresh())
            .iter()
            .any(|text| text.contains("not cleared")),
        "the stored checkpoint already holds the switch"
    );
    assert_eq!(rebuilt.status().conversation.as_deref(), Some("s2"));
    assert_eq!(rebuilt.carried_run().conversation.as_deref(), Some("s2"));
    rebuilt
        .on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "next".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
            8,
        )
        .expect("the cleared conversation takes a prompt");
    let prompt: serde_json::Value = serde_json::from_slice(
        &rebuilt
            .intents
            .back()
            .expect("the prompt is recorded to send")
            .bytes,
    )
    .expect("a protocol message");
    assert_eq!(prompt["method"], "session/prompt");
    assert_eq!(prompt["params"]["sessionId"], "s2");

    let (body, at) = before_answer;
    let mut older = from_checkpoint(body, at);
    older.reconcile(&crate::direct_agent::checkpoint::tests::info(
        start + bytes.len() as u64,
        start + bytes.len() as u64,
        agent_host::protocol::StdinState::Open,
    ));
    older.on_gap(at, at + 4096, 7);
    assert!(
        warnings(&older.take_fresh())
            .iter()
            .any(|text| text.contains("not cleared")),
        "the answer was lost with the journal"
    );
    assert_eq!(older.status().conversation.as_deref(), Some("s1"));
}

/// The agent's model setting on `current`, with models A and B offered.
fn model_options(current: &str) -> serde_json::Value {
    serde_json::json!([{
        "id": "model", "name": "Model", "category": "model", "currentValue": current,
        "options": [{"value": "a", "name": "A"}, {"value": "b", "name": "B"}]
    }])
}

/// A model choice the user can make after the last saved checkpoint.
fn offered_models() -> Core {
    let mut core = core();
    core.begin(1);
    stdout(&mut core, OPENED, 2);
    stdout(
        &mut core,
        &agent_line(serde_json::json!({
            "jsonrpc": "2.0", "method": "session/update",
            "params": {"sessionId": "s1", "update": {
                "sessionUpdate": "config_option_update", "configOptions": model_options("a")
            }}
        })),
        3,
    );
    core
}

/// The agent opened on A and was asked, at rest, to switch to B: its answer
/// has the request id 2.
fn asked_for_b() -> Core {
    let mut core = offered_models();
    core.on_input(
        DirectAgentInput::SetConfigOption {
            option_id: "model".into(),
            value: "b".into(),
        },
        4,
    )
    .expect("offered choice");
    core
}

/// On a failed Delete the new runtime starts without its predecessor's
/// core. Its first adoption must recover a prompt from another agent
/// and warn for a lost permission answer and a user setting, even
/// though the protocol also sends settings on its own at startup.
#[tokio::test(flavor = "multi_thread")]
async fn a_reopened_runtime_recovers_unsaved_input() {
    let mut old = offered_models();
    all_written(&mut old);
    old.recorded_through(old.input_mark());
    let stored = checkpoint::encode(old.checkpoint_body());
    old.on_input(
        DirectAgentInput::SetConfigOption {
            option_id: "model".into(),
            value: "b".into(),
        },
        4,
    )
    .unwrap();
    old.on_input(identified("other-agent"), 5).unwrap();
    stdout(&mut old, PERMISSION_REQUEST, 6);
    let DirectAgentOutput::Snapshot(snapshot) = old.snapshot() else {
        unreachable!()
    };
    let request = &snapshot.pending_permissions[0];
    old.on_input(
        DirectAgentInput::RespondPermission {
            request_id: request.request_id.clone(),
            option_id: request.options[0].id.clone(),
        },
        7,
    )
    .unwrap();
    let old = serving(old);
    old.close();
    let known = old.known_run();
    assert_eq!(known.recovery.unsaved.settings, 1);
    assert_eq!(
        known.recovery.unsaved.messages,
        [OutboundKind::PermissionAnswer]
    );
    assert_eq!(known.recovery.unsaved.prompts.len(), 1);

    let host = host("exec cat >/dev/null", stored).await;
    let reopened = DirectAgentHandle::start(RuntimeConfig {
        known,
        ..host.config.clone()
    });
    until(&reopened, "the reopened runtime to adopt", |s| {
        s.link == Link::Connected
    })
    .await;
    with_core(&reopened, |core| {
        assert_eq!(
            core.record.get("other-agent").unwrap().state,
            PromptState::Undelivered
        );
        assert_eq!(core.undelivered.0[0].text.as_deref(), Some("go"));
        assert!(core.intents.is_empty(), "no automatic retries");
        let notices = warnings(&core.transcript_events());
        assert_eq!(notices.len(), 3, "{notices:?}");
        for part in ["permission answer", "setting change", "go"] {
            assert!(notices.iter().any(|n| n.contains(part)), "{notices:?}");
        }
    });
    reopened.close();
}

/// Unlike a reopen, the first adoption of a replacement must discard
/// the earlier host's fallback. Its checkpoint already describes what
/// the new agent received. Recovering input here would invent a loss.
#[tokio::test(flavor = "multi_thread")]
async fn a_replacement_does_not_recover_the_previous_hosts_input() {
    let mut old = offered_models();
    all_written(&mut old);
    old.recorded_through(old.input_mark());
    let stored = checkpoint::encode(old.checkpoint_body());
    old.on_input(identified("previous"), 5).unwrap();
    let recovery = old.recovery().prompts_only().unwrap();
    assert_eq!(recovery.unsaved.prompts.len(), 1);
    let host = host("exec cat >/dev/null", stored).await;
    let replacement = DirectAgentHandle::start(RuntimeConfig {
        known: KnownRun {
            recovery,
            ..Default::default()
        },
        ..host.config.clone()
    });
    until(&replacement, "the replacement to adopt", |s| {
        s.link == Link::Connected
    })
    .await;
    with_core(&replacement, |core| {
        assert!(core.record.get("previous").is_none());
        assert!(core.undelivered.0.is_empty());
        assert!(warnings(&core.transcript_events()).is_empty());
    });
    replacement.close();
}

/// The agent opened on A and accepted a switch to B. Only the latter
/// can seed Restart. Both models are still offered for later switches.
fn switched_to_b() -> Core {
    let mut core = asked_for_b();
    stdout(
        &mut core,
        &agent_line(serde_json::json!({
            "jsonrpc": "2.0", "id": 2, "result": {"configOptions": model_options("b")}
        })),
        5,
    );
    all_written(&mut core);
    core
}

/// A checkpoint can predate an accepted switch, and a clear can fall
/// back to different settings before the host has saved the opening.
/// Neither intermediate value should reach the store. Once published,
/// even a fallback to no settings at all must be visible to Restart,
/// including if another clear started before the acknowledgement.
#[test]
fn restart_settings_wait_for_publication_and_a_saved_clear() {
    let handle = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Connecting,
        core: None,
        refused_before: false,
    });
    let core = switched_to_b();
    let selected = Some(DirectConfigOverrides {
        model: Some("b".into()),
        effort: None,
        accepted_at: core.offset(),
    });
    assert_eq!(core.settled_config_overrides(), selected);
    assert_eq!(handle.settled_config_overrides(), None, "still private");
    handle.shared.state.lock().expect("state").core = Some(core);
    assert_eq!(handle.settled_config_overrides(), selected);

    let fallback = with_core(&handle, |core| {
        core.on_input(DirectAgentInput::NewConversation, 6)
            .expect("idle");
        core.recorded_through(core.input_mark());
        assert_eq!(core.settled_config_overrides(), None, "clearing");
        stdout(
            core,
            &agent_line(serde_json::json!({
                "jsonrpc": "2.0", "id": 3, "result": {"sessionId": "s2", "configOptions": []}
            })),
            7,
        );
        assert!(core.opening_unsaved());
        let fallback = Some(DirectConfigOverrides {
            model: None,
            effort: None,
            accepted_at: core.offset(),
        });
        assert_eq!(core.driver.settled_config_overrides(), fallback);
        fallback
    });
    assert_eq!(
        handle.settled_config_overrides(),
        selected,
        "the unsaved opening cannot replace the previous choice"
    );
    let mark = with_core(&handle, |core| {
        let mark = core.input_mark();
        core.on_input(DirectAgentInput::NewConversation, 8)
            .expect("second clear");
        core.recorded_through(mark - 1);
        assert!(core.opening_unsaved());
        assert_eq!(core.driver.phase(), DriverPhase::Ready);
        assert_eq!(
            core.driver.prior_choices(),
            fallback,
            "second clear pending"
        );
        assert_eq!(core.driver.settled_config_overrides(), None);
        mark
    });
    assert_eq!(handle.settled_config_overrides(), selected);
    with_core(&handle, |core| core.recorded_through(mark));
    assert_eq!(handle.settled_config_overrides(), fallback);
}

/// The ticker can save A before the host checkpoints its answer.
/// If replay then loses that answer, even a checkpoint taken after
/// the gap must identify B as older than A. Choosing B again, though,
/// must give the store a position newer than A.
#[test]
fn a_gap_and_another_adoption_keep_the_original_switch_position() {
    let mut live = switched_to_b();
    let b = live.settled_config_overrides().expect("accepted B");
    assert_eq!(b.model.as_deref(), Some("b"));
    let choose = |value: &str| DirectAgentInput::SetConfigOption {
        option_id: "model".into(),
        value: value.into(),
    };
    live.on_input(choose("a"), 6).expect("offered A");
    live.assign(1_000);
    let (start, bytes) = live.next_unsent().expect("switch to A");
    let end = start + bytes.len() as u64;
    let at = live.offset();
    let pending = live.checkpoint_body();
    live.recorded_through(live.input_mark());
    live.mark_sent(start);
    live.acknowledged(end, agent_host::protocol::InputOutcome::Written);

    // The answer straddles records and ends before the record does.
    let answer = agent_line(serde_json::json!({"jsonrpc":"2.0","id":3,"result":{}}));
    stdout(&mut live, &answer[..10], 7);
    stdout(&mut live, &[&answer[10..], b"\n"].concat(), 8);
    let a = live.settled_config_overrides().expect("accepted A");
    assert_eq!(a.model.as_deref(), Some("a"));
    assert_eq!(a.accepted_at, at + answer.len() as u64);
    assert!(b.accepted_at < a.accepted_at && a.accepted_at < live.offset());

    let mut recovered = from_checkpoint(pending, at);
    let info = info_with_output(end, end, live.offset());
    recovered.reconcile(&info);
    recovered.on_gap(at, live.offset(), 9);
    assert_eq!(recovered.offset(), live.offset());
    assert_eq!(recovered.settled_config_overrides().as_ref(), Some(&b));
    let mut adopted = from_checkpoint(recovered.checkpoint_body(), recovered.offset());
    adopted.reconcile(&info);
    assert_eq!(adopted.settled_config_overrides().as_ref(), Some(&b));

    adopted.on_input(choose("b"), 10).expect("offered B");
    all_written(&mut adopted);
    stdout(
        &mut adopted,
        &agent_line(serde_json::json!({"jsonrpc":"2.0","id":4,"result":{}})),
        11,
    );
    let again = adopted
        .settled_config_overrides()
        .expect("accepted B again");
    assert_eq!(again.model, b.model);
    assert_eq!(again.accepted_at, adopted.offset());
    assert!(again.accepted_at > a.accepted_at);
}

/// Pin a service test's pending clear and the presence of a prior
/// switch independently of the pair the handle supplies.
pub(crate) fn assert_waiting_for_clear(handle: &DirectAgentHandle) {
    with_core(handle, |core| {
        assert!(core.driver.prior_choices().is_some());
        assert_eq!(core.settled_config_overrides(), None);
        assert_eq!(core.driver.phase(), DriverPhase::Ready);
    });
}

/// A checkpoint reply can arrive after another input was accepted.
/// Telling the viewer that the newer prompt was saved would let it drop
/// its only copy. Losing the reply must still leave the saved evidence
/// on the next attachment.
#[test]
fn a_saved_notice_covers_only_its_checkpoint() {
    let mut core = ready_core();
    all_written(&mut core);
    core.on_viewer_input(identified("first"), 4).unwrap();
    let mark = core.input_mark();
    let body = core.checkpoint_body();
    let saved = body.runtime.record.acknowledgement();
    core.on_viewer_input(identified("later"), 5).unwrap();
    let handle = serving(core);
    let (_, mut events, _, before) = handle.attach().unwrap();
    assert!(
        matches!(&before[..], [DirectAgentOutput::Prompts {record, accepted:2, last:true,..}]
        if record.len() == 2 && record.iter().all(|p| !p.saved))
    );

    // The same checkpoint, read back without hearing the host's reply.
    let restored = from_checkpoint(body, with_core(&handle, |c| c.offset()));
    let (_, _, _, adopted) = serving(restored).attach().unwrap();
    assert!(
        matches!(&adopted[..], [DirectAgentOutput::Prompts {record, accepted:1, last:true,..}]
        if record.len() == 1 && record[0].prompt_id == "first" && record[0].saved)
    );

    with_core(&handle, |core| core.checkpoint_accepted(mark, saved));
    let (snapshot, _, _, after) = handle.attach().unwrap();
    assert!(
        matches!(&after[..], [DirectAgentOutput::Prompts {record, accepted:2, last:true,..}]
        if record[0].saved && !record[1].saved)
    );
    assert!(
        matches!(&drain(&mut events)[..], [DirectAgentOutput::PromptsSaved {prompt_ids, accepted:1}]
        if prompt_ids.as_slice() == ["first"])
    );
    assert!(!transcript_of(&snapshot).iter().any(|event| matches!(
        event,
        DirectAgentOutput::PromptsSaved { .. } | DirectAgentOutput::Prompts { .. }
    )));
    with_core(&handle, |core| {
        assert!(matches!(core.record.acknowledgement(),
            Some(DirectAgentOutput::PromptsSaved {prompt_ids, accepted:2}) if prompt_ids == ["later"]));
    });
}

/// Even with a full transcript and a migrated record, the viewer gets
/// every ID and the whole separate list. Shrinking either to fit beside
/// the snapshot could turn a delivered prompt into an apparent refusal.
#[test]
fn the_prompt_record_follows_a_full_snapshot() {
    use crate::direct_agent::prompts::{After, MAX_MIGRATED_OPEN, Undelivered};
    use farhelm_proto::direct_agent::{
        DIRECT_AGENT_MAX_OUTPUT_MESSAGE, DIRECT_AGENT_MAX_PROMPT_RECORD,
    };
    let mut core = core();
    for i in 0..400 {
        core.transcript.push(DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: format!("{i} {}", "x".repeat(8192)),
        });
    }
    for i in 0..MAX_MIGRATED_OPEN {
        let id = core.record.legacy_id(i);
        core.record.accept(id.clone(), 0);
        if i < MAX_INTENTS {
            core.record.change(&id, PromptState::Sent, 0);
        }
    }
    for i in 0..64 {
        let id = format!("settled-{i}");
        core.record.accept(id.clone(), 0);
        core.record.change(&id, PromptState::TakenBack, 0);
    }
    core.record.recorded_through(1);
    core.record.validate().unwrap();
    for i in 0..128 {
        core.undelivered.0.push(Undelivered {
            prompt_id: format!("lost-{i}"),
            synthetic: false,
            text: Some("x".repeat(8000)),
            attachments: vec![],
            missing_files: 0,
            uncertain: false,
            after: After::First,
        });
    }
    core.undelivered.validate().unwrap();
    let (snapshot, _, _, parts) = serving(core).attach().unwrap();
    assert!(snapshot.encode().unwrap().len() > DIRECT_AGENT_MAX_OUTPUT_MESSAGE * 9 / 10);
    assert!(parts.len() > 1);
    let mut totals = (0, 0);
    for (i, part) in parts.iter().enumerate() {
        assert!(part.encode().unwrap().len() <= DIRECT_AGENT_MAX_OUTPUT_MESSAGE);
        let DirectAgentOutput::Prompts {
            record,
            undelivered,
            last,
            accepted,
            ..
        } = part
        else {
            panic!("expected a prompt record")
        };
        assert_eq!(*last, i + 1 == parts.len());
        assert_eq!(*accepted, DIRECT_AGENT_MAX_PROMPT_RECORD as u64);
        totals.0 += record.len();
        totals.1 += undelivered.len();
    }
    assert_eq!(totals, (DIRECT_AGENT_MAX_PROMPT_RECORD, 128));
}

/// A viewer on either side of a clear can race the agent's answer.
/// Refuse its prompt until the switch and all old-view input after
/// the switch, even before the old receiver is detached.
/// Another agent's prompt waits for whichever conversation remains.
#[test]
fn a_clear_fences_the_old_view_before_its_checkpoint() {
    for opens in [false, true] {
        let handle = serving(idle_with_history());
        let (_, mut live, seen, _) = handle.attach().unwrap();
        handle
            .viewer_input(seen, DirectAgentInput::NewConversation)
            .unwrap();
        assert!(matches!(
            &drain(&mut live)[..],
            [DirectAgentOutput::PendingChanged {
                pending: Some(PendingChange {
                    kind: PendingKind::Clear { named: false, .. },
                    ..
                })
            }]
        ));
        assert!(
            handle
                .viewer_input(seen, identified("viewer"))
                .unwrap_err()
                .contains("not opened")
        );
        handle.input(identified("agent")).unwrap();
        with_core(&handle, |core| {
            assert!(core.record.get("viewer").is_none());
            assert_eq!(
                core.record.get("agent").unwrap().state,
                PromptState::Waiting
            );
            core.recorded_through(core.input_mark());
            all_written(core);
        });
        drain(&mut live);
        let event = AgentEvent::Output {
            offset: with_core(&handle, |core| core.offset()),
            stream: Stream::Stdout,
            data: first_clear_answer(opens).to_vec(),
        };
        let mut feed = Feed::new(&handle.shared, 0);
        feed.take(event);
        assert!(feed.finish().is_ok());
        if opens {
            assert!(handle.attach().is_err());
            assert!(matches!(
                live.try_recv(),
                Err(broadcast::error::TryRecvError::Empty)
            ));
            for input in [
                identified("late"),
                DirectAgentInput::SetMode {
                    mode_id: "auto".into(),
                },
            ] {
                assert_eq!(
                    handle.viewer_input(seen, input).unwrap_err(),
                    SENT_BEFORE_READOPTION
                );
            }
            with_core(&handle, |core| core.recorded_through(core.input_mark()));
        }
        let (DirectAgentOutput::Snapshot(snapshot), _, now, _) = handle.attach().unwrap() else {
            panic!("missing snapshot")
        };
        assert_eq!(snapshot.conversation, u64::from(opens));
        assert_eq!(seen != now, opens);
        handle.viewer_input(now, identified("viewer")).unwrap();
        with_core(&handle, |core| {
            assert_eq!(core.record.get("viewer").unwrap().state, PromptState::Sent);
            assert_eq!(core.record.get("agent").unwrap().state, PromptState::Sent);
            let conversation = if opens { "s2" } else { "s1" };
            assert_eq!(core.intents.len(), 2);
            for intent in &core.intents {
                let request: serde_json::Value = serde_json::from_slice(&intent.bytes).unwrap();
                assert_eq!(request["params"]["sessionId"], conversation);
            }
        });
    }
}

/// Escape still targets the original clear while its mode and model
/// requests come and go. Keep refusing the viewer's prompt until the
/// switch so the app can give it back if setup fails (R-BWGME).
#[test]
fn a_clear_keeps_one_stop_target_until_the_switch() {
    let mut core = crate::direct_agent::checkpoint::tests::clearing_core(true);
    core.recorded_through(core.input_mark());
    let handle = serving(core);
    let (DirectAgentOutput::Snapshot(snapshot), mut live, seen, _) = handle.attach().unwrap()
    else {
        panic!("missing snapshot")
    };
    let setup = snapshot.pending.unwrap();
    assert_eq!(setup.id, 5);
    assert_eq!(
        setup.kind,
        PendingKind::Clear {
            named: false,
            can_give_up: true
        }
    );
    assert_eq!(snapshot.conversation, 0);
    assert_eq!(said(&snapshot.transcript), "I fixed the build.");
    assert!(
        handle
            .viewer_input(seen, identified("wait"))
            .unwrap_err()
            .contains("not opened")
    );
    with_core(&handle, |core| {
        assert!(core.record.get("wait").is_none());
        all_written(core);
    });
    let event = AgentEvent::Output {
        offset: with_core(&handle, |core| core.offset()),
        stream: Stream::Stdout,
        data: clear_mode_reply(),
    };
    assert!(on_event(&handle.shared, event, 0).is_none());
    refresh(&handle.shared);
    assert!(
        !drain(&mut live)
            .iter()
            .any(|event| matches!(event, DirectAgentOutput::PendingChanged { .. }))
    );
    assert!(
        handle
            .viewer_input(seen, identified("wait"))
            .unwrap_err()
            .contains("not opened")
    );
    with_core(&handle, |core| {
        assert_eq!(core.driver.pending_change(&core.plan), Some(setup));
        assert!(core.record.get("wait").is_none());
        assert!(core.driver.queued("prompt-1"));
        assert_eq!(core.status().conversation.as_deref(), Some("conv-1"));
    });
}

/// Why: an attach is served from the core, which switches to a cleared
/// conversation in the step that reads the agent's answer. A snapshot taken
/// then would show a viewer the switch before any checkpoint holds it, and
/// a reconnect could still take it back (R-BWGME); refused as unavailable,
/// the attach is retried (R-ZE9PQ).
///
/// Specified: a handle whose core has a clear answered naming `s2`, with
/// no checkpoint accepted since, refuses an attach while the conversation
/// is being saved. Once a checkpoint taken after the answer is
/// accepted, the attach is served a snapshot of the new conversation's
/// empty transcript.
#[test]
fn an_attach_waits_for_the_cleared_conversation_to_be_saved() {
    let handle = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Connected,
        core: None,
        refused_before: false,
    });
    let mut core = idle_with_history();
    core.on_input(DirectAgentInput::NewConversation, 5)
        .expect("an idle session clears");
    core.recorded_through(core.input_mark());
    stdout(&mut core, first_clear_answer(true), 6);
    handle.shared.state.lock().expect("state").core = Some(core);

    let refusal = handle.attach().expect_err("not yet saved");
    assert!(
        refusal.message.contains("saving the new conversation") && !refusal.lasting_refusal,
        "{}",
        refusal.message
    );

    with_core(&handle, |core| core.recorded_through(core.input_mark()));
    let (snapshot, _, _, _) = handle.attach().expect("saved");
    assert!(said(&transcript_of(&snapshot)).is_empty());
}

/// A host whose journal holds the complete reply to a clear, with the
/// checkpoint still in the old conversation. A read that stopped before
/// the newline would miss the switch (R-BQ832).
#[cfg(target_os = "linux")]
pub(crate) async fn host_with_uncheckpointed_clear(
    state: &std::path::Path,
    session: &str,
) -> std::path::PathBuf {
    let mut core = idle_with_history();
    core.on_input(DirectAgentInput::NewConversation, 5).unwrap();
    all_written(&mut core);
    let reply = std::str::from_utf8(first_clear_answer(true))
        .unwrap()
        .replace("s2", "s2,");
    assert!(!reply.contains('\''), "premise: it fits in sh quotes");
    let script = format!("printf '%s' '{reply}'; exec cat >/dev/null");
    let socket = agent_host_in(
        state,
        session,
        1,
        &script,
        checkpoint::encode(core.checkpoint_body()),
    )
    .await;
    until_agent_host_has_bytes(&socket, reply.len() as u64).await;
    socket
}

/// Only an initial opening can leave this run in an unrecordable
/// conversation. A clear to the same ID would keep the old one.
pub(crate) fn opened_checkpoint(id: &str) -> Vec<u8> {
    let mut core = opened_in(id);
    all_written(&mut core);
    assert_eq!(core.carried_run().conversation.as_deref(), Some(id));
    checkpoint::encode(core.checkpoint_body())
}

/// A clear whose answer only the runtime saw. A Restart may still take
/// the transcript from this run while the host answers.
fn uncheckpointed_clear() -> Core {
    let mut core = idle_with_history();
    core.on_input(DirectAgentInput::NewConversation, 5)
        .expect("an idle session clears");
    core.recorded_through(core.input_mark());
    stdout(&mut core, first_clear_answer(true), 6);
    assert!(core.opening_unsaved(), "the premise: the switch is unsaved");
    core
}

/// A private replay left s1. The installed core saved s2 but lost
/// its host after opening s3. Only bulk Replace still needs s1.
pub(crate) fn lost_clear() -> DirectAgentHandle {
    let mut core = uncheckpointed_clear();
    all_written(&mut core);
    assert_eq!(saved_conversation(&mut core).as_deref(), Some("s2"));
    core.on_input(DirectAgentInput::NewConversation, 7).unwrap();
    all_written(&mut core);
    core.recorded_through(core.input_mark());
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":4,\"result\":{\"sessionId\":\"s3\"}}\n",
        8,
    );
    assert!(core.opening_unsaved());
    let handle = serving(core);
    handle
        .shared
        .state
        .lock()
        .unwrap()
        .last_named
        .observe(&idle_with_history());
    assert_eq!(handle.carried_run().conversation.as_deref(), Some("s3"));
    let before = handle.known_run();
    retire(&handle.shared, Link::Gone);
    assert_eq!(before.last_named, handle.known_run().last_named);
    assert_eq!(handle.reading().conversation.as_deref(), Some("s1"));
    assert!(handle.reading().lost_clear);
    handle
}

/// The host accepted the switch but the serving core missed the reply.
/// An interrupted replay from that checkpoint proves the switch even
/// if the old core read further and is retired last (R-BWGME).
#[test]
fn a_checkpoint_proves_a_clear_even_if_the_displaced_core_missed_the_ack() {
    let mut old = uncheckpointed_clear();
    all_written(&mut old);
    let restored = from_checkpoint(old.checkpoint_body(), old.offset());
    assert_eq!(restored.status().conversation.as_deref(), Some("s2"));
    old.on_output(old.offset(), Stream::Stderr, b"later\n", 7);
    assert!(old.opening_unsaved() && old.offset() > restored.offset());
    let handle = serving(old);
    handle
        .shared
        .state
        .lock()
        .unwrap()
        .last_named
        .observe(&restored);
    retire(&handle.shared, Link::Gone);
    assert_eq!(handle.reading().conversation.as_deref(), Some("s2"));
    assert!(!handle.reading().lost_clear);
}

/// A private replay sees the switch but loses its host before it
/// catches up. With no installed core, even prompt recovery knows
/// nothing of that clear. Restart must still ignore older observations,
/// including one from a displaced core retired after the replay.
#[tokio::test]
async fn interrupted_catchup_keeps_a_lost_clear_without_publishing_it() {
    use agent_host::protocol::{HostMessage, encode_host};
    use tokio::io::AsyncWriteExt as _;

    let mut core = idle_with_history();
    core.on_input(DirectAgentInput::NewConversation, 5).unwrap();
    all_written(&mut core);
    let checkpoint = checkpoint::encode(core.checkpoint_body());
    let displaced = serving(from_checkpoint_blob(&checkpoint, 0));
    assert_eq!(displaced.reading().conversation.as_deref(), Some("s1"));
    let reply = first_clear_answer(true);
    let dir = farhelm_teststate::tempdir().unwrap();
    let agents = crate::hosts::ensure_agents_dir(dir.path()).unwrap();
    let socket = crate::hosts::HostName::random().unwrap().socket_in(&agents);
    let listener = tokio::net::UnixListener::bind(&socket).unwrap();
    let config = config_at(socket.clone(), KnownRun::default());
    let info = Info {
        host_pid: std::process::id(),
        child_pid: std::process::id(),
        tag: config.tag.encode().unwrap(),
        // Hold back the last byte so the core must stay private.
        ..adoption_info(reply.len() as u64 + 1, None)
    };
    let handle = DirectAgentHandle::start(config);
    let (mut stream, _) = start_stop_test_replay(&listener, &info, checkpoint).await;
    assert_eq!(handle.status().link, Link::Connecting);
    let output = HostMessage::Output {
        offset: 0,
        stream: Stream::Stdout,
        data: reply.to_vec(),
    };
    stream.write_all(&encode_host(&output)).await.unwrap();
    std::fs::remove_file(socket).unwrap();
    drop(stream);
    until(&handle, "the lost host", |status| status.link == Link::Gone).await;
    assert!(!handle.followed_a_run());
    assert_eq!(handle.status().core, None);
    assert_eq!(handle.reading().conversation, None);
    assert!(handle.reading().lost_clear);
    assert!(handle.reading().unread);

    // Drop an older core beside the same private observation. Its
    // report is still evidence for Replace alone.
    displaced.shared.state.lock().unwrap().last_named = handle.known_run().last_named;
    retire(&displaced.shared, Link::Gone);
    assert_eq!(displaced.reading().conversation.as_deref(), Some("s1"));
    assert!(displaced.reading().lost_clear);
}

/// Why: only a checkpoint the host accepts saves a cleared conversation.
/// Once the host is gone, none ever will, and a Restart told to try again
/// shortly would be refused for good: the review of the first version of
/// this gate found exactly that. The clear ended with the host, so the
/// session goes on from the conversation it recorded (R-BWGME, R-BQ832).
/// An attach is told why the host cannot be served.
///
/// Specified: with a clear answered naming `s2` and no checkpoint accepted
/// since, a handle whose link is connected carries `s2`, which an unnamed
/// Restart of the recorded `s1` refuses as not recorded yet, to try again
/// shortly, while one retired because its host is gone carries no
/// conversation and no transcript, which it takes (both judged by
/// `restart_carry`, whose own test,
/// `a_restarts_carried_transcript_matches_what_it_resumes`, pins those two
/// answers), and bulk Replace's one `reading` names the same conversation
/// though the published status names none; an attach to one gone says the
/// host is gone, and one to a host refused for good gives that reason,
/// neither saying to attach again.
#[test]
fn a_cleared_conversation_lost_with_its_host_lets_restart_go_on() {
    let retired = |link: Link| {
        let handle = serving(uncheckpointed_clear());
        retire(&handle.shared, link);
        handle
    };
    let connected = serving(uncheckpointed_clear());
    let carried = connected.carried_run();
    assert_eq!(carried.conversation.as_deref(), Some("s2"));
    assert_eq!(connected.reading().conversation.as_deref(), Some("s2"));

    let gone = retired(Link::Gone);
    let carried = gone.carried_run();
    assert_eq!(carried.conversation, None);
    assert_eq!(gone.reading().conversation, None);
    assert!(carried.transcript.is_empty());
    let refusal = gone.attach().expect_err("the host is gone");
    assert!(
        refusal.gone && !refusal.lasting_refusal,
        "{}",
        refusal.message
    );

    let stopped = retired(refused_for_good());
    let refusal = stopped.attach().expect_err("stopped for good");
    assert!(
        refusal.lasting_refusal && !refusal.gone && refusal.message.contains("can't restore"),
        "{}",
        refusal.message
    );
}

/// Only a successful opening calls for ending the viewers. A refusal must leave the transcript the agent still has.
///
/// Specified: a clear while a turn runs is refused with nothing sent; a
/// clear the agent answers with an error leaves a warning that the
/// conversation was not cleared, the conversation `s1`, its transcript and
/// the viewer attached before all kept, and the session Idle.
#[test]
fn a_clear_that_does_not_happen_keeps_the_transcript_and_its_viewers() {
    let mut state = shared_with_history();
    let mut before = state.viewers.subscribe();
    let core = state.core.as_mut().expect("core");

    let mut busy = idle_with_history();
    busy.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "busy".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        },
        5,
    )
    .expect("prompt");
    let refusal = busy
        .on_input(DirectAgentInput::NewConversation, 6)
        .expect_err("a clear mid-turn is refused");
    assert!(refusal.contains("still working"), "{refusal}");
    assert_eq!(busy.unrecorded_user_messages(), [OutboundKind::Prompt]);

    core.on_input(DirectAgentInput::NewConversation, 5)
        .expect("an idle session clears");
    stdout(
        core,
        b"{\"jsonrpc\":\"2.0\",\"id\":3,\"error\":{\"code\":-32603,\"message\":\"no capacity\"}}\n",
        6,
    );
    assert_eq!(listed(core), SessionStatus::Idle);
    assert_eq!(core.status().conversation.as_deref(), Some("s1"));
    let transcript = transcript_of(&core.snapshot());
    assert!(said(&transcript).contains("old reply"), "{transcript:?}");
    assert!(transcript.iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice { kind: NoticeKind::Warning, text }
            if text.contains("not cleared") && text.contains("no capacity")
    )));
    sync_viewers(&mut state);
    assert!(
        !viewer_ended(&mut before),
        "the viewer keeps its conversation"
    );
}

/// Why: a clear is no launch, so an agent that ends while one is out ended
/// after its session opened: the run must not read as one that never
/// opened (R-A6JEC's early-end error), and the clear the agent never read
/// is a user's message lost like any other (R-650Q4).
///
/// Specified: an agent exiting with code 0 while its unwritten clear is
/// out leaves the session Exited with that code, not flagged as ended
/// before opening, with a warning that the request to clear the
/// conversation was not delivered.
#[test]
fn an_agent_ending_while_clearing_is_an_ordinary_exit() {
    let mut core = idle_with_history();
    core.on_input(DirectAgentInput::NewConversation, 5)
        .expect("an idle session clears");
    core.on_exited(ChildExit::Code(0), 6, false);
    assert!(!core.status().ended_before_opening);
    assert_eq!(listed(&core), SessionStatus::Exited { exit_code: Some(0) });
    assert!(core.take_fresh().iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice { kind: NoticeKind::Warning, text }
            if text == "A request to clear the conversation was not delivered: the agent ended"
    )));
}

/// The warning notices among `events`, as text.
fn warnings(events: &[DirectAgentOutput]) -> Vec<String> {
    events
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::Notice {
                kind: NoticeKind::Warning | NoticeKind::OutputLost,
                text,
            } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// Why: a clear whose `session/new` the host discards (the agent stopped
/// reading its input) can never be answered; left waiting, the session
/// would refuse every later clear as one already being started, for good,
/// while it reads Idle (R-BWGME, R-650Q4). That holds whether the discard
/// is seen live or an adoption finds it, and a prompt held for the fresh
/// conversation can never be sent either.
///
/// Specified: with a clear out and a prompt held behind it, the clear's
/// message discarded live, or found by an adoption on a host whose stdin
/// is closed, leaves the warning that the request to clear the
/// conversation was not delivered, one that the conversation was not
/// cleared, and one that the queued prompt was not delivered; the session
/// reads Idle in `s1` with no prompt queued, and a further clear is
/// accepted rather than refused as already being started.
#[test]
fn a_clear_the_host_discards_ends_in_the_old_conversation() {
    let clearing = || {
        let mut core = idle_with_history();
        core.on_input(DirectAgentInput::NewConversation, 5)
            .expect("an idle session clears");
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
            6,
        )
        .expect("held for the clear");
        core.assign(1_000);
        core.take_fresh();
        core
    };

    let mut live = clearing();
    let (start, bytes) = live.next_unsent().expect("the clear's session/new");
    live.mark_sent(start);
    live.acknowledged(
        start + bytes.len() as u64,
        agent_host::protocol::InputOutcome::Discarded,
    );

    let mut adopted = clearing();
    let (start, bytes) = adopted.next_unsent().expect("the clear's session/new");
    let end = start + bytes.len() as u64;
    adopted.reconcile(&crate::direct_agent::checkpoint::tests::info(
        end,
        start,
        agent_host::protocol::StdinState::Closed,
    ));

    for (what, mut core) in [("live", live), ("adopted", adopted)] {
        let warnings = warnings(&core.take_fresh());
        assert_eq!(
            warnings,
            [
                "A request to clear the conversation was not delivered: the agent stopped \
                 reading its input",
                "The conversation was not cleared: the agent stopped reading its input. \
                 This conversation stays open, but the agent can't take more prompts.",
                "A queued prompt was not delivered (\"after the clear\"): the agent stopped \
                 reading its input.",
            ],
            "{what}"
        );
        assert_eq!(listed(&core), SessionStatus::Idle, "{what}");
        assert_eq!(core.status().conversation.as_deref(), Some("s1"), "{what}");
        assert!(core.driver.queued_prompts().is_empty(), "{what}");
        core.on_input(DirectAgentInput::NewConversation, 7)
            .expect("no clear is left running");
    }
}

/// A request still in the write-ahead record can reach the agent
/// after lost output ended the clear. Its reply must leave the old
/// conversation in place regardless of when the handoff happened.
#[test]
fn a_gap_drops_even_an_unsent_clear() {
    for sent in [false, true] {
        let mut core = idle_with_history();
        core.on_input(DirectAgentInput::NewConversation, 5).unwrap();
        assert!(core.assign(1_000));
        let (start, _) = core.next_unsent().expect("the clear's session/new");
        if sent {
            core.mark_sent(start);
        }
        let at = core.offset();
        core.on_gap(at, at + 10, 6);
        assert!(
            warnings(&core.take_fresh())
                .iter()
                .any(|text| text.contains("not cleared"))
        );
        all_written(&mut core);
        stdout(&mut core, first_clear_answer(true), 8);
        assert_eq!(saved_conversation(&mut core).as_deref(), Some("s1"));
    }
}

/// The client can drain a gap from the host while writing the request.
/// The same loss must end the clear on either side of that handoff.
#[test]
fn a_gap_drops_a_clear_even_during_handoff() {
    for during in [false, true] {
        let mut core = idle_with_history();
        core.on_input(DirectAgentInput::NewConversation, 5).unwrap();
        assert!(core.assign(1_000));
        let from = core.offset();
        let handle = serving(core);
        let Ok(Some((start, bytes))) = take_input(&handle.shared, 1_000) else {
            panic!("the clear's session/new did not go out")
        };
        let mut feed = Feed::new(&handle.shared, 0);
        let gap = AgentEvent::Gap {
            from,
            to: from + 10,
        };
        if during {
            feed.take(gap);
            assert!(finish_input(feed, start, &Ok(start + bytes.len() as u64)).is_ok());
        } else {
            assert!(finish_input(feed, start, &Ok(start + bytes.len() as u64)).is_ok());
            assert!(on_event(&handle.shared, gap, 0).is_none());
        }
        with_core(&handle, |core| {
            assert_eq!(core.offset(), from + 10);
            stdout(core, b"cut off\n", 7);
            stdout(core, first_clear_answer(true), 8);
            assert_eq!(saved_conversation(core).as_deref(), Some("s1"));
            assert!(core.driver.pending_change(&core.plan).is_none());
        });
    }
}

/// The adopting `Info` of a host that accepted the message at `start..end`
/// and has written `written` bytes of input, with its output ending at
/// `output_end`: what [`Core::reconcile`] settles the record against.
fn info_with_output(end: u64, written: u64, output_end: u64) -> Info {
    Info {
        end: output_end,
        ..crate::direct_agent::checkpoint::tests::info(end, written, StdinState::Open)
    }
}

/// A host can prove that none of the lost output answered this clear.
/// Even then the adopter must drop it and ignore any subsequent reply.
#[test]
fn a_gap_drops_an_adopted_clear_even_before_the_write() {
    let answer = b"{\"jsonrpc\":\"2.0\",\"id\":3,\"result\":{\"sessionId\":\"s2\"}}\n";
    // `written_past_start` bytes of the request written by the time of
    // `Info`, whose output ends `output_past_gap` bytes past the gap's end
    // (negative: before it).
    let adopted_then_gap = |written_past_start: u64, output_past_gap: i64| {
        let mut core = idle_with_history();
        core.on_input(DirectAgentInput::NewConversation, 5)
            .expect("an idle session clears");
        core.assign(1_000);
        let (start, bytes) = core.next_unsent().expect("the clear's session/new");
        let end = start + bytes.len() as u64;
        let at = core.offset();
        let gap_end = at + 10;
        core.reconcile(&info_with_output(
            end,
            start + written_past_start,
            gap_end.saturating_add_signed(output_past_gap),
        ));
        assert!(core.has_inherited(), "premise: the request is inherited");
        core.take_fresh();
        core.on_gap(at, gap_end, 6);
        stdout(&mut core, b"cut off\n", 7);
        stdout(&mut core, answer, 8);
        core
    };

    for (what, written, output_past_gap) in [
        ("unwritten at the gap's end", 0, 0),
        ("unwritten past the gap", 0, 5),
        ("part of the request written", 1, 0),
        ("output lost past Info", 0, -5),
    ] {
        let mut given_up = adopted_then_gap(written, output_past_gap);
        assert!(
            warnings(&given_up.take_fresh())
                .iter()
                .any(|text| text.contains("not cleared")),
            "given up: {what}"
        );
        assert_eq!(
            given_up.status().conversation.as_deref(),
            Some("s1"),
            "{what}"
        );
    }
}

/// Only the request id distinguishes a late success for an abandoned
/// clear from the reply that should release the retry's queued prompt.
///
/// The first reply leaves the old history, loss warning and queue intact.
/// The retry's reply releases one prompt to the new conversation, which
/// becomes available for capture only once the host saves the switch.
#[test]
fn a_late_clear_reply_cannot_release_a_prompt_held_for_a_retry() {
    // Both clears reach the agent. Only the retry gets an acknowledgement
    // back to this supervisor, so keep the first pre-send checkpoint.
    let clear = |core: &mut Core, next, now| {
        assert_eq!(listed(core), SessionStatus::Idle);
        assert!(snapshot_queue(core).is_empty());
        core.on_input(DirectAgentInput::NewConversation, now)
            .expect("an idle session clears");
        assert!(core.assign(next));
        assert_eq!(core.intents.len(), 1);
        let (start, bytes) = core.next_unsent().expect("clear request");
        assert_eq!(start, next);
        let request: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(request["method"], "session/new");
        let id = request["id"].as_u64().expect("request id");
        let stored = core.checkpoint_body();
        core.recorded_through(core.input_mark());
        core.mark_sent(start);
        (id, start + bytes.len() as u64, stored)
    };
    let mut old = idle_with_history();
    let (first, first_end, stored) = clear(&mut old, 1_000, 5);
    let at = old.offset();
    let tail = b"cut off\n";
    let tail_start = at + 256;
    let info = Info {
        checkpoint_offset: at,
        checkpoint_seq: 4,
        tail_start,
        ..info_with_output(first_end, first_end, tail_start + tail.len() as u64)
    };
    let mut core = from_checkpoint(stored, at);
    assert_eq!(core.intents.len(), 1);
    core.reconcile(&info);
    core.warn_about_lost_input(&old);
    assert!(core.intents.is_empty(), "the host wrote the first clear");
    assert!(!core.caught_up_with(&info));
    core.on_gap(at, tail_start, 6);
    stdout(&mut core, tail, 7);
    assert_eq!(core.offset(), info.end);
    assert!(core.caught_up_with(&info));
    assert_eq!(core.status().conversation.as_deref(), Some("s1"));
    let DirectAgentOutput::Snapshot(restored) = core.snapshot() else {
        panic!("expected a snapshot");
    };
    assert!(restored.earlier_omitted);
    let history = restored.transcript;
    assert_eq!(said(&history), "old reply");
    assert!(history.contains(&DirectAgentOutput::OutputGap { omitted: None }));
    assert_eq!(
        warnings(&history),
        [
            "The conversation was not cleared: some of the agent's output was lost. This conversation continues."
        ]
    );

    let (retry, retry_end, _) = clear(&mut core, first_end, 8);
    assert_ne!(first, retry);
    core.acknowledged(retry_end, InputOutcome::Written);
    let text = "after the retry";
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: text.into(),
            attachments: vec![],
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        },
        9,
    )
    .expect("held for the retry");
    assert_eq!(snapshot_queue(&core), [text]);
    assert!(core.intents.is_empty());

    // Feed both answers the same way so only the request id can tell
    // the driver which opening succeeded.
    let answer = |core: &mut Core, id: u64, session: &str, now| {
        let line = agent_line(serde_json::json!({
            "jsonrpc": "2.0", "id": id, "result": {"sessionId": session}
        }));
        assert!(core.stdout.partial.is_empty() && !core.stdout.skipping);
        let end = core.offset() + line.len() as u64;
        stdout(core, &line, now);
        assert_eq!(core.offset(), end);
        assert!(core.stdout.partial.is_empty() && !core.stdout.skipping);
    };
    answer(&mut core, first, "s2", 10);
    assert_eq!(core.status().conversation.as_deref(), Some("s1"));
    assert_eq!(transcript_of(&core.snapshot()), history);
    assert_eq!(listed(&core), SessionStatus::Idle);
    assert_eq!(snapshot_queue(&core), [text]);
    assert!(core.intents.is_empty(), "nothing offered on the late reply");

    answer(&mut core, retry, "s3", 11);
    assert!(core.opening_unsaved());
    assert_eq!(core.status().conversation, None);
    assert!(core.assign(retry_end));
    let switch = core.checkpoint_body();
    assert_eq!(core.status().conversation, None);
    core.recorded_through(core.input_mark());
    assert_eq!(core.status().conversation.as_deref(), Some("s3"));
    let DirectAgentOutput::Snapshot(fresh) = core.snapshot() else {
        panic!("expected a snapshot");
    };
    assert!(fresh.queued_prompts.is_empty());
    assert!(!fresh.earlier_omitted);
    assert!(said(&fresh.transcript).is_empty());
    assert!(warnings(&fresh.transcript).is_empty());
    assert!(
        !fresh
            .transcript
            .iter()
            .any(|event| matches!(event, DirectAgentOutput::OutputGap { .. }))
    );
    assert_eq!(
        fresh
            .transcript
            .iter()
            .filter_map(|event| match event {
                DirectAgentOutput::UserPrompt { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>(),
        [text]
    );

    assert_eq!(core.intents.len(), 1);
    let (start, bytes) = core.next_unsent().expect("released prompt");
    assert_eq!(start, retry_end);
    assert_eq!(
        switch.runtime.intents,
        [IntentV1 {
            joined: Vec::new(),
            client_user_message_id: None,
            prompt_id: Some("prompt-1".into()),
            start: Some(start),
            kind: OutboundKind::Prompt,
            bytes: checkpoint::base64(&bytes),
        }]
    );
    let saved = from_checkpoint(switch, core.offset());
    assert_eq!(saved.status().conversation.as_deref(), Some("s3"));
    let request: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(request["method"], "session/prompt");
    assert_eq!(request["params"]["sessionId"], "s3");
    assert_eq!(request["params"]["prompt"][0]["text"], text);
    core.mark_sent(start);
    core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
    assert!(core.intents.is_empty());
}

/// Confirm the outstanding mode change in `clearing_core(true)`, leaving
/// the carried model for the next setup step.
fn clear_mode_reply() -> Vec<u8> {
    agent_line(serde_json::json!({
        "jsonrpc": "2.0", "id": 6, "result": {"configOptions": fixture_options("auto")}
    }))
}

/// Stop one reply short of the switch. Guarded has been confirmed,
/// but the old conversation still owns the transcript and the host
/// holds another agent's prompt. Include an earlier undelivered prompt
/// so a drop that accidentally resets the list is observable.
fn clear_waiting_for_model() -> Core {
    let mut core = crate::direct_agent::checkpoint::tests::clearing_core(true);
    all_written(&mut core);
    stdout(&mut core, &clear_mode_reply(), 1_021);
    assert!(core.assign(16_384));
    core.recover_prompts(vec![Undelivered {
        prompt_id: "lost".into(),
        synthetic: false,
        text: Some("recover".into()),
        attachments: vec![],
        missing_files: 0,
        uncertain: false,
        after: After::First,
    }]);
    assert_eq!(saved_conversation(&mut core).as_deref(), Some("conv-1"));
    assert!(core.undelivered.contains("lost"));
    assert!(core.driver.queued("prompt-1"));
    assert!(core.driver_deadline_ms().is_none());
    assert_eq!(core.intents.len(), 1);
    assert_eq!(core.intents[0].kind, OutboundKind::ClearSetup);
    let request: serde_json::Value = serde_json::from_slice(&core.intents[0].bytes).unwrap();
    assert_eq!(request["id"], 7);
    assert_eq!(request["params"]["sessionId"], "conv-2");
    assert_eq!(request["params"]["configId"], "model");
    core.take_fresh();
    core
}

const CLEAR_MODEL_REPLY: &[u8] = b"{\"jsonrpc\":\"2.0\",\"id\":7,\"result\":{}}\n";

/// Once input is closed no prompt can follow the dropped setup
/// request. Both the old loss and the newly stranded prompt must
/// remain recoverable, live and on adoption.
#[test]
fn a_discarded_model_step_keeps_old_losses_and_returns_the_waiting_prompt() {
    for adopting in [false, true] {
        let mut core = clear_waiting_for_model();
        let (start, _) = core.next_unsent().unwrap();
        let end = core.intents[0].end().unwrap();
        if adopting {
            core = from_checkpoint(core.checkpoint_body(), core.offset());
            core.after_supervisor_restart();
            core.reconcile(&crate::direct_agent::checkpoint::tests::info(
                end,
                start,
                StdinState::Closed,
            ));
        } else {
            core.mark_sent(start);
            core.acknowledged(end, InputOutcome::Discarded);
        }
        assert_eq!(core.status().phase, DriverPhase::Ready);
        assert_eq!(core.status().conversation.as_deref(), Some("conv-1"));
        assert!(core.driver.pending_change(&core.plan).is_none());
        assert!(core.intents.is_empty());
        assert!(core.undelivered.contains("lost"));
        assert!(core.undelivered.contains("prompt-1"));
        assert_eq!(
            core.record.get("prompt-1").unwrap().state,
            PromptState::Undelivered
        );
        let notes = warnings(&core.transcript_events());
        assert!(
            notes
                .iter()
                .any(|s| s.contains("not cleared") && s.contains("input")),
            "{notes:?}"
        );
    }
}

/// A replayed success must never confirm settings the adopter could
/// not read. Leave one byte of stderr behind the reply to distinguish
/// releasing the prompt on that reply from releasing it after replay.
#[test]
fn an_unreadable_candidate_releases_a_prompt_only_after_replay() {
    let mut core = clear_waiting_for_model();
    let end = core.intents[0].end().unwrap();
    let mut body = core.checkpoint_body();
    let options = &mut body.driver["clear"]["candidate"]["settings"]["config_options"];
    assert!(options.is_array());
    *options = false.into();
    let mut replay = from_checkpoint(body, core.offset());
    replay.after_supervisor_restart();
    let tail = core.offset() + CLEAR_MODEL_REPLY.len() as u64 + 1;
    replay.reconcile(&info_with_output(end, end, tail));
    assert!(replay.intents.is_empty());
    assert_eq!(replay.wake_after(1_022, true), None);
    stdout(&mut replay, CLEAR_MODEL_REPLY, 1_023);
    replay.settle_driver_deadline(1_024);
    assert!(replay.intents.is_empty());
    assert!(replay.driver.queued("prompt-1"));
    assert!(replay.driver.pending_change(&replay.plan).is_some());
    replay.on_output(replay.offset(), Stream::Stderr, b"\n", 1_025);
    assert!(replay.begin(1_026));
    assert_eq!(replay.wake_after(1_026, true), Some(Duration::ZERO));
    replay.take_urgent();
    replay.settle_driver_deadline(1_026);
    assert!(replay.take_urgent());
    assert_eq!(replay.driver_deadline_ms(), None);
    replay.settle_driver_deadline(1_027);
    assert_eq!(saved_conversation(&mut replay).as_deref(), Some("conv-1"));
    assert!(replay.undelivered.contains("lost"));
    assert_eq!(
        prompts_going_out(&replay),
        [("conv-1".into(), "after the clear".into())]
    );
    let notes = warnings(&replay.transcript_events());
    assert!(
        notes.iter().any(|s| s.contains("saved settings")),
        "{notes:?}"
    );
}

/// A supervisor may switch in memory and die before publishing it.
/// Replaying the last reply from the older checkpoint must reproduce
/// the switch, with a single prompt for the new conversation.
#[test]
fn replay_can_finish_an_unpublished_switch() {
    let mut core = clear_waiting_for_model();
    let end = core.intents[0].end().unwrap();
    let mut replay = from_checkpoint(core.checkpoint_body(), core.offset());
    all_written(&mut core);
    stdout(&mut core, CLEAR_MODEL_REPLY, 1_022);
    assert!(core.opening_unsaved());
    assert_eq!(core.status().conversation, None);

    replay.after_supervisor_restart();
    replay.reconcile(&info_with_output(end, end, core.offset()));
    assert_eq!(replay.status().conversation.as_deref(), Some("conv-1"));
    assert!(replay.intents.is_empty());
    stdout(&mut replay, CLEAR_MODEL_REPLY, 1_022);
    assert!(replay.opening_unsaved());
    assert_eq!(replay.status().conversation, None);
    assert_eq!(prompts_going_out(&replay), prompts_going_out(&core));
    assert_eq!(
        prompts_going_out(&replay),
        [("conv-2".into(), "after the clear".into())]
    );
    assert_eq!(saved_conversation(&mut replay).as_deref(), Some("conv-2"));
    assert!(replay.driver.pending_change(&replay.plan).is_none());
    assert!(said(&replay.transcript_events()).is_empty());
}

/// Measure the extra checkpoint bytes with everything else held
/// constant. Calibrate the labels on the first update so a change
/// in the encoding can't silently turn this into a small-menu test.
#[test]
fn a_candidate_adds_at_most_two_mib_to_a_checkpoint() {
    const LIMIT: usize = 2 * 1024 * 1024;
    let mut core = clear_waiting_for_model();
    let mut options = enormous_model_options("choice-0-0");
    let mut measure = |options: &serde_json::Value| {
        let update = agent_line(serde_json::json!({
            "jsonrpc":"2.0", "method":"session/update",
            "params":{"sessionId":"conv-2","update":{
                "sessionUpdate":"config_option_update","configOptions":options}}
        }));
        stdout(&mut core, &update, 1_022);
        assert!(core.driver.queued("prompt-1"));
        let mut bare = core.checkpoint_body();
        bare.driver
            .as_object_mut()
            .unwrap()
            .remove("clear")
            .unwrap();
        checkpoint::encode(core.checkpoint_body()).len() - checkpoint::encode(bare).len()
    };
    let first = measure(&options);
    assert!((1024 * 1024..LIMIT - 8192).contains(&first), "{first}");
    let padding = "x".repeat((LIMIT - first) / (64 * 64) - 1);
    for option in options.as_array_mut().unwrap() {
        for choice in option["options"].as_array_mut().unwrap() {
            choice["name"] = format!("{}{padding}", choice["name"].as_str().unwrap()).into();
        }
    }
    let growth = measure(&options);
    assert!((LIMIT - 8192..=LIMIT).contains(&growth), "{growth}");
}

/// Restart can only use the old conversation until the switch, even
/// with Guarded already confirmed. Losing the host costs the transcript
/// but must leave the captured ID and the prompt record intact.
#[test]
fn restart_during_setup_keeps_the_old_conversation() {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Boundary {
        Plain,
        Waiting,
        Exited,
        Gone,
    }
    use Boundary::*;
    for boundary in [Plain, Waiting, Exited, Gone] {
        let mut core = clear_waiting_for_model();
        all_written(&mut core);
        if boundary == Plain {
            core.on_input(take_back("prompt-1"), 1_022).unwrap();
            core.recorded_through(core.input_mark());
            assert!(snapshot_queue(&core).is_empty());
            assert!(core.driver.pending_change(&core.plan).is_some());
        }
        if boundary == Exited {
            core.on_exited(ChildExit::Code(0), 1_023, false);
        }
        let handle = serving(core);
        if boundary == Gone {
            retire(&handle.shared, Link::Gone);
        }
        let target = handle.reading().conversation.unwrap();
        assert_eq!(target, "conv-1");
        let decision = handle.restart_decision();
        handle.close();
        let closed = handle.carried_run();
        for run in [&decision, &closed] {
            if boundary == Gone {
                assert!(run.transcript.is_empty());
            } else {
                assert_eq!(run.conversation.as_deref(), Some("conv-1"));
                assert_eq!(said(&run.transcript), "I fixed the build.");
            }
        }
        let method = if boundary == Gone {
            "session/load"
        } else {
            "session/resume"
        };
        let retry = check_restart_opening(closed, &target, method);
        assert!(retry.undelivered.contains("lost"));
        assert_eq!(retry.undelivered.contains("prompt-1"), boundary != Plain);
        if boundary != Plain {
            assert_eq!(
                retry.record.get("prompt-1").unwrap().state,
                PromptState::Undelivered
            );
        }
        assert!(snapshot_queue(&retry).is_empty());
    }
}

/// Give the service's Restart test the two reads it gets if a real
/// ACP clear finishes between its decision and closing the runtime.
pub(crate) fn restart_across_model_reply() -> (CarriedRun, CarriedRun) {
    let handle = serving(clear_waiting_for_model());
    let decision = handle.restart_decision();
    with_core(&handle, |core| {
        all_written(core);
        stdout(core, CLEAR_MODEL_REPLY, 1_022);
        assert_eq!(saved_conversation(core).as_deref(), Some("conv-2"));
    });
    handle.close();
    (decision, handle.carried_run())
}

/// A supervisor's core that adopted a host mid-clear, with the clear's first
/// setup step accepted by the host and not yet written, after a gap in the
/// output it replays. Guarded's mode switch is that step if `guarded`, else
/// the carried model. `Info`'s output ends `output_past_gap` bytes past the
/// gap's end (negative: before it), so a positive one proves that the agent
/// had not seen the step when the lost output was produced. The prompt
/// `after the clear` waits on the host until the gap drops the clear.
fn adopted_clear_setup_after_a_gap(guarded: bool, output_past_gap: i64) -> Core {
    use crate::direct_agent::checkpoint::tests::clearing_core_of;
    let mut core = clearing_core_of(guarded, true);
    let (start, bytes) = core.next_unsent().expect("the clear's first setup step");
    assert_eq!(
        core.intents.front().map(|intent| intent.kind),
        Some(OutboundKind::ClearSetup),
        "premise: the first unsent message is the clear's setup step"
    );
    let request: serde_json::Value = serde_json::from_slice(&bytes).expect("a JSON-RPC request");
    assert_eq!(
        request["params"]["configId"],
        if guarded { "mode" } else { "model" },
        "premise: the setting the step makes"
    );
    let at = core.offset();
    let gap_end = at + 10;
    core.reconcile(&info_with_output(
        start + bytes.len() as u64,
        start,
        gap_end.saturating_add_signed(output_past_gap),
    ));
    assert!(core.has_inherited(), "premise: the setup step is inherited");
    assert_eq!(
        core.record.get("prompt-1").unwrap().state,
        PromptState::Waiting
    );
    core.take_fresh();
    core.on_gap(at, gap_end, 1_021);
    stdout(&mut core, b"cut off\n", 1_022);
    core
}

/// The conversation and text of each prompt `core` still has to deliver to
/// the agent, oldest first.
fn prompts_going_out(core: &Core) -> Vec<(String, String)> {
    core.intents
        .iter()
        .filter(|intent| intent.kind == OutboundKind::Prompt)
        .map(|intent| {
            let request: serde_json::Value =
                serde_json::from_slice(&intent.bytes).expect("a JSON-RPC request");
            let text = |value: &serde_json::Value| value.as_str().expect("a string").to_string();
            (
                text(&request["params"]["sessionId"]),
                text(&request["params"]["prompt"][0]["text"]),
            )
        })
        .collect()
}

/// Output can go missing even before the host writes a setup step.
/// The old conversation keeps the waiting prompt in either launch
/// mode. A later success can neither switch nor send the prompt twice.
#[test]
fn a_gap_during_adopted_setup_releases_one_prompt_to_the_old_conversation() {
    for guarded in [false, true] {
        for output_past_gap in [10, -5] {
            let mut core = adopted_clear_setup_after_a_gap(guarded, output_past_gap);
            assert_eq!(core.status().phase, DriverPhase::Ready);
            assert_eq!(core.status().conversation.as_deref(), Some("conv-1"));
            assert_eq!(
                core.record.get("prompt-1").unwrap().state,
                PromptState::Sent
            );
            assert!(core.undelivered.0.is_empty());
            let notes = warnings(&core.take_fresh());
            assert!(
                notes.iter().any(|text| text.contains("not cleared")),
                "{notes:?}"
            );
            assert_eq!(
                prompts_going_out(&core),
                [("conv-1".into(), "after the clear".into())]
            );

            let reply = if guarded {
                clear_mode_reply()
            } else {
                agent_line(serde_json::json!({"jsonrpc":"2.0","id":5,"result":{}}))
            };
            stdout(&mut core, &reply, 1_023);
            assert_eq!(
                core.intents.len(),
                2,
                "only the inherited step and one prompt"
            );
            assert_eq!(
                prompts_going_out(&core),
                [("conv-1".into(), "after the clear".into())]
            );
            assert_eq!(saved_conversation(&mut core).as_deref(), Some("conv-1"));
        }
    }
}

/// A JSON-RPC reply to request `id` padded past the runtime's line bound,
/// ending in its newline.
fn overlong_reply(id: u64, result: &str) -> Vec<u8> {
    let pad = "x".repeat(MAX_PARTIAL);
    format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{{result},\"pad\":\"{pad}\"}}}}\n")
        .into_bytes()
}

/// Why: an agent's answer to a clear's `session/new` that runs past the
/// runtime's 4 MiB line bound is dropped; before this was treated as lost
/// output, the clear waited for it for good, the session read Idle while
/// every prompt queued, and every later `/clear` was refused as one
/// already being started (R-2G0T3, R-BWGME). The bound can be crossed
/// before the line's newline arrives, so the recovery must not wait for
/// the newline either.
///
/// Specified: with a clear's `session/new` handed to the agent and a
/// prompt held behind it, an answer past the bound, arriving in two
/// records the first of which already crosses the bound, warns that a
/// message was ignored and that the conversation was not cleared, adds no
/// `OutputGap` to the transcript, warns of nothing more when the line's
/// tail arrives, leaves the session in `s1`, sends the held prompt there,
/// and no longer refuses a further `/clear` as one already being started.
#[test]
fn an_overlong_answer_to_a_clear_ends_the_clear() {
    let mut core = idle_with_history();
    core.on_input(DirectAgentInput::NewConversation, 5)
        .expect("an idle session clears");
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
        6,
    )
    .expect("held for the clear");
    core.assign(1_000);
    assert_eq!(
        core.intents.front().map(|intent| intent.kind),
        Some(OutboundKind::NewConversation),
        "premise: the first unsent message is the clear's session/new"
    );
    let (start, _) = core.next_unsent().expect("the clear's session/new");
    core.mark_sent(start);
    core.take_fresh();

    let reply = overlong_reply(3, "\"sessionId\":\"s2\"");
    let (first, rest) = reply.split_at(MAX_PARTIAL + 1);
    assert!(
        !first.contains(&b'\n'),
        "premise: the bound is crossed mid-line"
    );
    stdout(&mut core, first, 7);
    let events = core.take_fresh();
    let said = warnings(&events);
    assert!(
        said.iter().any(|text| text.contains("longer than")),
        "{said:?}"
    );
    assert!(
        said.iter().any(|text| text.contains("not cleared")),
        "{said:?}"
    );
    assert!(!events.contains(&DirectAgentOutput::OutputGap { omitted: None }));
    stdout(&mut core, rest, 8);
    let tail = warnings(&core.take_fresh());
    assert!(
        tail.is_empty(),
        "the dropped line's tail is skipped, not counted again: {tail:?}"
    );

    assert_eq!(core.status().conversation.as_deref(), Some("s1"));
    let prompt = core
        .intents
        .iter()
        .find(|intent| intent.kind == OutboundKind::Prompt)
        .expect("the held prompt goes out");
    let request: serde_json::Value =
        serde_json::from_slice(&prompt.bytes).expect("a JSON-RPC request");
    assert_eq!(request["params"]["sessionId"], "s1");
    // The released prompt's turn may refuse a clear for its own reasons;
    // what must be gone is the clear that was waiting.
    if let Err(refusal) = core.on_input(DirectAgentInput::NewConversation, 9) {
        assert!(
            !refusal.contains("already being started"),
            "no clear is left running: {refusal}"
        );
    }
}

/// A damaged reply can otherwise strand a clear. Even before handoff
/// warn about both losses, without inventing a gap in the journal.
#[test]
fn a_damaged_answer_drops_even_an_unsent_clear() {
    let damaged =
        b"{\"jsonrpc\":\"2.0\",\"id\":3,\"result\":{\"sessionId\":\"s2\",\"note\":\"\\ud83d\"}}\n";
    for handed_over in [true, false] {
        let mut core = idle_with_history();
        core.on_input(DirectAgentInput::NewConversation, 5)
            .expect("an idle session clears");
        core.assign(1_000);
        let (start, _) = core.next_unsent().expect("the clear's session/new");
        if handed_over {
            core.mark_sent(start);
        }
        core.take_fresh();
        stdout(&mut core, damaged, 6);
        let events = core.take_fresh();
        let said = warnings(&events);
        assert_eq!(
            said[0],
            "Farhelm ignored an unreadable message from the agent."
        );
        assert!(
            said.iter().any(|text| text.contains("not cleared")),
            "{said:?}"
        );
        assert!(!events.contains(&DirectAgentOutput::OutputGap { omitted: None }));
        stdout(&mut core, first_clear_answer(true), 7);
        assert_eq!(saved_conversation(&mut core).as_deref(), Some("s1"));
    }
}

/// A clean exit halfway through a line settles the waiting prompt
/// as undelivered. Treating the fragment as lost output would instead
/// drop the clear and send that prompt before learning of the exit.
#[test]
fn an_unfinished_last_line_is_no_damaged_message() {
    use crate::direct_agent::checkpoint::tests::clearing_core;
    for finished in [false, true] {
        let mut core = clearing_core(true);
        let (start, _) = core.next_unsent().expect("the clear's mode switch");
        core.mark_sent(start);
        stdout(&mut core, b"{\"jsonrpc\"", 1_021);
        if finished {
            stdout(&mut core, b"\n", 1_022);
            assert_eq!(
                prompts_going_out(&core),
                [("conv-1".into(), "after the clear".into())]
            );
            continue;
        }
        core.on_stream_closed(Stream::Stdout, 1_022);
        assert!(prompts_going_out(&core).is_empty());
        core.on_exited(ChildExit::Code(0), 1_023, false);
        assert!(core.undelivered.contains("prompt-1"));
        assert_eq!(
            DirectStatus {
                link: Link::Connected,
                core: Some(core.status()),
                refused_before: false,
            }
            .session_status(),
            SessionStatus::Exited { exit_code: Some(0) }
        );
    }
}

/// A setup answer too long to read counts as lost output. Keep
/// the run ready and release the waiting prompt in the old conversation
/// so neither the prompt nor a second clear waits forever.
#[test]
fn an_overlong_setup_answer_drops_the_candidate() {
    use crate::direct_agent::checkpoint::tests::clearing_core;
    let mut core = clearing_core(true);
    let (start, _) = core.next_unsent().expect("the clear's mode switch");
    assert_eq!(
        core.intents.front().map(|intent| intent.kind),
        Some(OutboundKind::ClearSetup),
        "premise: the first unsent message is the clear's setup step"
    );
    core.mark_sent(start);
    core.take_fresh();
    stdout(&mut core, &overlong_reply(6, "\"ok\":true"), 1_021);
    let events = core.take_fresh();
    let said = warnings(&events);
    assert!(
        said.iter().any(|text| text.contains("longer than")),
        "{said:?}"
    );
    assert!(
        said.iter().any(|text| text.contains("not cleared")),
        "{said:?}"
    );
    assert_eq!(core.status().phase, DriverPhase::Ready);
    assert_eq!(
        prompts_going_out(&core),
        [("conv-1".into(), "after the clear".into())]
    );
    assert!(!events.contains(&DirectAgentOutput::OutputGap { omitted: None }));
}

/// A `session/update` notification in conversation `s1` padded past the
/// runtime's line bound, ending in its newline: the shape of an agent's
/// update carrying a whole-file diff.
fn overlong_update() -> Vec<u8> {
    let mut line = agent_says(&"x".repeat(MAX_PARTIAL));
    line.push(b'\n');
    line
}

/// Why: review of the overlong-reply fix. An agent's update can run past
/// the bound (a whole-file diff of a file of a few MiB), and a
/// `session/load` replays a conversation's updates on every Restart. A
/// notification is nothing the driver waits on, so treating its drop as
/// lost output would fail every Restart of that conversation at the same
/// place, where before it only warned (R-2G0T3).
///
/// Specified: a Restart's core whose `session/load` is out, given an
/// overlong `session/update`, warns that a message was ignored and nothing
/// else, and goes on starting; the load's answer then makes it ready.
#[test]
fn an_overlong_update_during_a_load_only_warns() {
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded: false,
            conversation: Some("c-1".to_string()),
            restart: true,
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    );
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
        2,
    );
    assert_eq!(
        core.status().phase,
        DriverPhase::Starting,
        "premise: the load is out"
    );
    core.take_fresh();
    stdout(&mut core, &overlong_update(), 3);
    let said = warnings(&core.take_fresh());
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("longer than"), "{said:?}");
    assert_eq!(core.status().phase, DriverPhase::Starting);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n",
        4,
    );
    assert_eq!(core.status().phase, DriverPhase::Ready);
}

/// The runtime keeps only a line's first bytes past 4 MiB. An ID at the
/// end is lost, but either request method still lets one Interrupt end
/// the turn. Text after a long update is out of sight too, so that line
/// still only warns and leaves the turn certain (R-2G0T3).
#[test]
fn an_overlong_request_with_its_id_last_still_makes_the_turn_uncertain() {
    for method in ["session/request_permission", "elicitation/create"] {
        let mut core = ready_core();
        core.on_input(identified("first"), 3).expect("prompt");
        assert!(!core.status().turn.expect("premise").uncertain);
        core.take_fresh();

        let mut update = agent_says(&"x".repeat(MAX_PARTIAL));
        update.extend_from_slice(b" more\n");
        stdout(&mut core, &update, 4);
        let said = warnings(&core.take_fresh());
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].contains("longer than"), "{said:?}");
        assert!(!core.status().turn.expect("still running").uncertain);

        let request = format!(
            r#"{{"jsonrpc":"2.0","method":"{method}","params":{{"pad":"{}"}},"id":7}}"#,
            "x".repeat(MAX_PARTIAL)
        );
        stdout(&mut core, request.as_bytes(), 5);
        stdout(&mut core, b"\n", 6);
        let said = warnings(&core.take_fresh());
        assert!(
            said.iter().any(|text| text.contains("longer than")),
            "{method}: {said:?}"
        );
        assert!(
            said.iter().any(|text| text.contains("output was lost")),
            "{method}: {said:?}"
        );
        assert!(
            core.status().turn.expect("still running").uncertain,
            "{method}"
        );
        core.on_input(stop(1), 7).expect("interrupt");
        assert!(core.status().turn.is_none(), "{method}");
    }
}

/// Why: review of the overlong-reply fix. Mid-turn, lost output withdraws
/// pending permission requests and makes the turn uncertain; an agent's
/// overlong update is not lost output the driver waits on, and must not
/// cancel a question the user is about to answer. An overlong request is
/// one the agent waits on, though, and must still count as lost (R-2G0T3).
///
/// Specified: ready, with a turn running and a permission request waiting,
/// an overlong `session/update` shows only the warning that a message was
/// ignored, and the request still waits unanswered; an overlong
/// request from the agent then withdraws it, answering it cancelled, and
/// warns that output was lost. Only the latter invalidates the turn's
/// timing, even though neither produces an output-gap row.
#[test]
fn an_overlong_update_mid_turn_keeps_the_waiting_question() {
    let mut core = ready_core();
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
        3,
    )
    .expect("a ready session takes a prompt");
    stdout(&mut core, PERMISSION_REQUEST, 4);
    assert!(core.status().waiting, "premise: the question waits");
    core.take_fresh();
    let before = core.intents.len();

    stdout(&mut core, &overlong_update(), 5);
    let fresh = core.take_fresh();
    assert!(!fresh.contains(&DirectAgentOutput::TurnUncertain { turn: 1 }));
    assert!(!core.status().turn.expect("running").uncertain);
    let said = warnings(&fresh);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("longer than"), "{said:?}");
    assert!(core.status().waiting, "the question still waits");
    assert_eq!(core.intents.len(), before, "nothing was answered");

    let mut request = serde_json::to_vec(&serde_json::json!({
        "jsonrpc": "2.0", "id": "ask-2", "method": "session/request_permission",
        "params": { "sessionId": "s1", "pad": "x".repeat(MAX_PARTIAL) },
    }))
    .expect("encodes");
    request.push(b'\n');
    stdout(&mut core, &request, 6);
    let fresh = core.take_fresh();
    assert!(fresh.contains(&DirectAgentOutput::TurnUncertain { turn: 1 }));
    // Reattachment needs the position of the loss as well as the turn's uncertainty.
    assert!(core.transcript.events().any(|event| matches!(
        event,
        DirectAgentOutput::Notice {
            kind: NoticeKind::OutputLost,
            ..
        }
    )));
    assert!(core.status().turn.expect("still running").uncertain);
    assert!(
        !fresh
            .iter()
            .any(|event| matches!(event, DirectAgentOutput::OutputGap { .. }))
    );
    let said = warnings(&fresh);
    assert!(
        said.iter().any(|text| text.contains("output was lost")),
        "{said:?}"
    );
    assert!(!core.status().waiting, "the question was withdrawn");
    assert!(
        core.intents.len() > before,
        "the agent is told it was cancelled"
    );
}

/// Why: a request can lean on the tool call message right before it for what
/// it would do, and a whole-file diff can make that message too long to
/// read. The runtime then only warned, so the request showed its short title
/// and could be allowed with the diff on screen nowhere (R-N40W8, R-2G0T3).
/// The driver's own tests start from its part of the line; this one covers
/// the way there from the agent's output.
///
/// Specified: mid-turn, an overlong `tool_call` for `t1` warns that a message
/// was ignored. A request naming `t1` with a title alone is then answered
/// cancelled at once, never waits, and warns that its details may have been
/// in a message that Farhelm had to ignore.
#[test]
fn a_request_about_an_overlong_tool_call_is_cancelled() {
    let mut core = ready_core();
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
        3,
    )
    .expect("a ready session takes a prompt");
    core.take_fresh();
    let mut call = serde_json::to_vec(&serde_json::json!({
        "jsonrpc": "2.0", "method": "session/update",
        "params": { "sessionId": "s1", "update": {
            "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Edit big.json",
            "kind": "edit", "status": "in_progress",
            "content": [ { "type": "diff", "path": "/work/big.json",
                           "oldText": "", "newText": "x".repeat(MAX_PARTIAL) } ] } },
    }))
    .expect("encodes");
    call.push(b'\n');
    stdout(&mut core, &call, 4);
    let said = warnings(&core.take_fresh());
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("longer than"), "{said:?}");

    let mut request = serde_json::to_vec(&serde_json::json!({
        "jsonrpc": "2.0", "id": "ask-1", "method": "session/request_permission",
        "params": { "sessionId": "s1",
                    "toolCall": { "toolCallId": "t1", "title": "Edit big.json" },
                    "options": [ { "optionId": "yes", "name": "Yes", "kind": "allow_once" } ] },
    }))
    .expect("encodes");
    request.push(b'\n');
    stdout(&mut core, &request, 5);
    assert!(!core.status().waiting, "nothing is asked");
    let last = core.intents.back().expect("an answer");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&last.bytes).expect("JSON"),
        serde_json::json!({ "jsonrpc": "2.0", "id": "ask-1",
                            "result": { "outcome": { "outcome": "cancelled" } } })
    );
    let fresh = core.take_fresh();
    assert!(
        !fresh
            .iter()
            .any(|event| matches!(event, DirectAgentOutput::PermissionRequested(_)))
    );
    let said = warnings(&fresh);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].contains("a message that Farhelm had to ignore"),
        "{said:?}"
    );
}

/// Why: review of the overlong-reply fix. A piece of stdout that crosses
/// the line bound before its newline is a driver step (the drop), so it
/// must wait for room like a line does: admitted without room, the step
/// could take the write-ahead record past what the next runtime can read
/// (R-PS4ZX). And the drop must be handled once, when the deferred output
/// is read again, not when it was first seen.
///
/// Specified: ready, with the record filled until a step no longer fits,
/// half a bound's worth of a line is taken in (no step), and a record that
/// then crosses the bound is deferred at its first byte with no warning
/// yet. Once the record drains and the stream is read again from there,
/// the drop warns exactly once and the output is no longer deferred.
#[test]
fn a_piece_crossing_the_bound_waits_for_room() {
    let mut core = ready_core();
    let frame = flood("r", 4200);
    for line in frame.split_inclusive(|byte| *byte == b'\n') {
        if !core.step_room() {
            break;
        }
        stdout(&mut core, line, 3);
    }
    assert!(
        !core.step_room() && !core.deferred(),
        "premise: the record is full, nothing deferred yet"
    );
    core.take_fresh();
    stdout(&mut core, &vec![b'x'; MAX_PARTIAL / 2], 4);
    assert!(!core.deferred(), "a piece that only waits needs no room");
    let crossing = vec![b'x'; MAX_PARTIAL / 2 + 2];
    let at = core.offset();
    stdout(&mut core, &crossing, 5);
    assert!(core.deferred(), "the crossing piece waits for room");
    assert_eq!(core.offset(), at, "deferred at the piece's first byte");
    assert!(
        warnings(&core.take_fresh()).is_empty(),
        "nothing dropped yet"
    );

    all_written(&mut core);
    assert!(core.deferral_can_end());
    core.resume_output();
    core.on_output(at, Stream::Stdout, &crossing, 6);
    assert!(!core.deferred());
    let said: Vec<String> = warnings(&core.take_fresh())
        .into_iter()
        .filter(|text| text.contains("longer than"))
        .collect();
    assert_eq!(said.len(), 1, "{said:?}");
}

/// A gap can cover only stderr, since the pipes share offsets. Keep
/// the first whole message for the surviving conversation, even when
/// there was no partial line to skip. A cut line must produce no noise.
#[test]
fn a_whole_message_right_after_a_gap_is_kept() {
    for cut in [false, true] {
        let mut core = idle_with_history();
        core.on_input(DirectAgentInput::NewConversation, 5).unwrap();
        let at = core.offset();
        core.on_gap(at, at + 10, 6);
        core.take_fresh();
        if cut {
            stdout(
                &mut core,
                b"\"id\":3,\"result\":{\"sessionId\":\"s9\"}}\n",
                7,
            );
            assert!(warnings(&core.take_fresh()).is_empty());
        }
        let mut message = agent_says("after the gap");
        message.push(b'\n');
        stdout(&mut core, &message, 8);
        assert_eq!(said(&core.take_fresh()), "after the gap");
        assert_eq!(core.status().conversation.as_deref(), Some("s1"));
    }
}

/// Why: a core rebuilt at a reconnect is the stored checkpoint's state
/// until it has processed the output after it, so the conversation it
/// holds can be one a clear already left, and a permission request or an
/// exit in that output is not in it yet. `serve` keeps such a core to
/// itself until `Core::caught_up_with` says it has caught up (R-K32D7).
/// An exit is waited for on its own: a host can report its child reaped
/// with no output at all, and a core judged by its offset alone would then
/// begin the protocol on a dead agent (agent host R-BEYC2).
///
/// Specified: a core restored at the checkpoint's offset, judged against
/// an adoption `Info` whose output ends one line later, has not caught up
/// until that line is processed; judged against one that ends at its
/// offset but reports the child's exit, it has not caught up until the
/// exit is processed, and then has.
#[test]
fn a_restored_core_catches_up_through_the_tail_and_any_reported_exit() {
    let restore = || {
        let mut core = idle_with_history();
        let at = core.offset();
        let restored =
            checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).expect("decodes");
        let (driver, protocol) = crate::direct_agent::restore_driver(
            AgentKind::AntigravityAcp,
            &restored.protocol,
            restored.driver.clone(),
        )
        .expect("a driver");
        (
            Core::restore(restored, at, driver, protocol).expect("consistent prompt state"),
            at,
        )
    };

    let (mut adopted, at) = restore();
    let line = b"{\"jsonrpc\":\"2.0\",\"method\":\"session/update\",\"params\":{\"sessionId\":\"s1\",\"update\":{\"sessionUpdate\":\"agent_message_chunk\",\"content\":{\"type\":\"text\",\"text\":\"replayed\"}}}}\n";
    let info = adoption_info(at + line.len() as u64, None);
    assert!(!adopted.caught_up_with(&info));
    stdout(&mut adopted, line, 9);
    assert!(adopted.caught_up_with(&info));
    assert_eq!(adopted.status().conversation.as_deref(), Some("s1"));

    let (mut adopted, at) = restore();
    let info = adoption_info(at, Some(ChildExit::Code(0)));
    assert!(
        !adopted.caught_up_with(&info),
        "the offset alone does not catch up with a reported exit"
    );
    adopted.on_exited(ChildExit::Code(0), 9, false);
    assert!(adopted.caught_up_with(&info));
}

/// The agent host can discard an unrelated reply after writing the
/// setup request. Only a discard of the setup request itself ends
/// the clear. This distinction doesn't apply to gaps (R-BWGME).
#[test]
fn a_clears_setup_is_told_apart_from_other_protocol_messages() {
    use crate::direct_agent::checkpoint::tests::{clearing_core, clearing_core_of};
    let unknown =
        b"{\"jsonrpc\":\"2.0\",\"id\":\"q\",\"method\":\"fs/read_text_file\",\"params\":{}}\n";

    let mut gapped = clearing_core_of(false, true);
    let (start, _) = gapped.next_unsent().expect("the clear's model step");
    assert_eq!(
        gapped.intents.front().map(|intent| intent.kind),
        Some(OutboundKind::ClearSetup),
        "premise: the first unsent message is the clear's setup step"
    );
    gapped.mark_sent(start);
    stdout(&mut gapped, unknown, 1_020);
    assert!(
        gapped
            .intents
            .iter()
            .any(|intent| intent.kind == OutboundKind::Protocol && intent.delivery.waits_to_send()),
        "premise: the method-not-found answer is unsent"
    );
    assert!(
        prompts_going_out(&gapped).is_empty(),
        "premise: the clear holds the prompt"
    );
    gapped.take_fresh();
    let at = gapped.offset();
    gapped.on_gap(at, at + 10, 1_021);
    let said = warnings(&gapped.take_fresh());
    assert!(
        said.iter().any(|text| text.contains("not cleared")),
        "the clear stops waiting: {said:?}"
    );
    assert_eq!(
        prompts_going_out(&gapped),
        [("conv-1".into(), "after the clear".into())]
    );

    // The host writes one pending input at a time and acknowledges in
    // order, so an unrelated answer queued after the mode switch can only
    // be discarded once the switch itself was written. Settling the switch
    // first also removes it from the queue, so the carried-model check
    // below can only be satisfied by a message the mode reply queued.
    let mut discarded = clearing_core(true);
    let (start, bytes) = discarded.next_unsent().expect("the clear's mode switch");
    let switch: serde_json::Value = serde_json::from_slice(&bytes).expect("a JSON-RPC request");
    assert_eq!(
        (
            discarded.intents.front().map(|intent| intent.kind),
            switch["method"].as_str(),
            switch["id"].as_u64(),
        ),
        (
            Some(OutboundKind::ClearSetup),
            Some("session/set_config_option"),
            Some(6)
        ),
        "premise: the first unsent message is the clear's mode switch"
    );
    assert_eq!(
        switch["params"],
        serde_json::json!({ "sessionId": "conv-2", "configId": "mode", "value": "auto" })
    );
    discarded.mark_sent(start);
    discarded.acknowledged(
        start + bytes.len() as u64,
        agent_host::protocol::InputOutcome::Written,
    );
    assert!(
        discarded.delivered(),
        "premise: the written switch was the only message waiting"
    );
    stdout(&mut discarded, unknown, 1_020);
    discarded.assign(16_384);
    let end = discarded
        .intents
        .iter()
        .find(|intent| intent.kind == OutboundKind::Protocol)
        .and_then(Intent::end)
        .expect("the method-not-found answer");
    discarded.acknowledged(end, agent_host::protocol::InputOutcome::Discarded);
    assert!(
        !warnings(&discarded.take_fresh())
            .iter()
            .any(|text| text.contains("not cleared")),
        "the clear goes on"
    );
    stdout(&mut discarded, &clear_mode_reply(), 1_021);
    // Both steps use the same method. Check which setting went out.
    let carry = discarded
        .intents
        .back()
        .expect("the carried model goes out");
    assert_eq!(carry.kind, OutboundKind::ClearSetup);
    let request: serde_json::Value =
        serde_json::from_slice(&carry.bytes).expect("a JSON-RPC request");
    assert_eq!(request["method"], "session/set_config_option");
    assert_eq!(
        request["params"],
        serde_json::json!({ "sessionId": "conv-2", "configId": "model", "value": "pro" }),
        "the model the old conversation had, for the new one"
    );
}

// ---- The phase (R-ZE9PQ) ------------------------------------------------------------

/// The phase a snapshot carries; panics on anything but a snapshot.
fn phase_of(snapshot: &DirectAgentOutput) -> DirectAgentPhase {
    match snapshot {
        DirectAgentOutput::Snapshot(snapshot) => snapshot.phase,
        other => panic!("not a snapshot: {other:?}"),
    }
}

/// The phase changes among `events`, in order.
fn phase_changes(events: &[DirectAgentOutput]) -> Vec<DirectAgentPhase> {
    events
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::PhaseChanged { phase } => Some(*phase),
            _ => None,
        })
        .collect()
}

/// Everything `viewer` has queued, without waiting, its batches flattened
/// in order; panics if it was ended or fell behind, so a test reads only a
/// viewer that stayed attached.
fn drain(viewer: &mut broadcast::Receiver<DirectEventBatch>) -> Vec<DirectAgentOutput> {
    let mut events = Vec::new();
    loop {
        match viewer.try_recv() {
            Ok(batch) => events.extend(batch.iter().cloned()),
            Err(broadcast::error::TryRecvError::Empty) => return events,
            Err(other) => panic!("the viewer did not stay attached: {other:?}"),
        }
    }
}

/// Run `step` on the core `handle` serves, under its state lock, as the
/// runtime's task does when the host's output arrives (without publishing:
/// the next `attach` or [`publish`] hands the events out).
fn with_core<R>(handle: &DirectAgentHandle, step: impl FnOnce(&mut Core) -> R) -> R {
    let mut state = handle.shared.state.lock().expect("direct agent state lock");
    step(state.core.as_mut().expect("core"))
}

/// Hand the events `handle`'s core made since the last publication to the
/// viewers attached so far, as the runtime's task does after each step.
fn publish(handle: &DirectAgentHandle) {
    let mut state = handle.shared.state.lock().expect("direct agent state lock");
    sync_viewers(&mut state);
}

/// The handshake's answer, then the opening's answer naming conversation `s1`: a
/// session that opened with no initial prompt.
const OPENED: &[u8] = b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n";

/// Why: a viewer must be able to tell an agent that cannot take a prompt
/// yet from one that can (R-0STE1), whenever it attaches. The phase is the
/// session's state, not its conversation, so it must reach a viewer only
/// through the snapshot and live changes: one in the transcript would be
/// checkpointed, carried into a Restart and replayed in a later snapshot as
/// a stale phase over the current one
/// (R-6A50T, which has a viewer refuse such a snapshot outright).
///
/// Specified: a run's snapshot reads `Starting` before it begins and while
/// the handshake is answered, and `Ready` once the session opened; that
/// step tells every attached viewer `PhaseChanged { Ready }` once, after
/// the initial prompt's `UserPrompt` and its `TurnStarted`; a viewer attached after it (through
/// the handle's real `attach`, which publishes before it snapshots) gets a
/// `Ready` snapshot, the first turn's finish and no phase change; and
/// neither the snapshot's transcript nor the checkpoint holds a phase
/// change.
#[test]
fn the_phase_reaches_viewers_through_snapshots_and_live_changes_alone() {
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let core = Core::fresh(
        LaunchPlan {
            initial_prompt: Some("go".to_string()),
            model: None,
            effort: None,
            guarded: false,
            conversation: None,
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    );
    // The production attach path, seeded with this core: what it does under
    // the state lock (publishing before it snapshots) is part of what is
    // checked here.
    let handle = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Connected,
        core: None,
        refused_before: false,
    });
    handle
        .shared
        .state
        .lock()
        .expect("direct agent state lock")
        .core = Some(core);
    let (snapshot, mut early, _, _) = handle.attach().expect("attaches");
    assert_eq!(phase_of(&snapshot), DirectAgentPhase::Starting);

    with_core(&handle, |core| {
        core.begin(1);
        stdout(
            core,
            b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n",
            2,
        );
    });
    let (snapshot, mut handshaken, _, _) = handle.attach().expect("attaches");
    assert_eq!(phase_of(&snapshot), DirectAgentPhase::Starting);
    assert_eq!(phase_changes(&drain(&mut early)), []);

    with_core(&handle, |core| {
        stdout(
            core,
            b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
            3,
        );
    });
    let (snapshot, mut late, _, _) = handle.attach().expect("attaches");
    assert_eq!(phase_of(&snapshot), DirectAgentPhase::Ready);
    for viewer in [&mut early, &mut handshaken] {
        let events = drain(viewer);
        assert_eq!(phase_changes(&events), [DirectAgentPhase::Ready]);
        let ready = events
            .iter()
            .position(|event| matches!(event, DirectAgentOutput::PhaseChanged { .. }))
            .expect("told");
        let started = events
            .iter()
            .position(|event| matches!(event, DirectAgentOutput::TurnStarted { .. }))
            .expect("the initial prompt's turn started");
        assert!(
            started < ready,
            "the launch turn before the move to ready: {events:?}"
        );
    }
    with_core(&handle, |core| {
        stdout(
            core,
            b"{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"stopReason\":\"end_turn\"}}\n",
            4,
        );
    });
    publish(&handle);
    let events = drain(&mut late);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, DirectAgentOutput::TurnFinished { .. })),
        "the late viewer gets the first turn's finish: {events:?}"
    );
    assert_eq!(phase_changes(&events), [], "nothing changed since");

    let mut state = handle.shared.state.lock().expect("direct agent state lock");
    let core = state.core.as_mut().expect("core");
    assert_eq!(phase_changes(&transcript_of(&core.snapshot())), []);
    let body = core.checkpoint_body();
    assert_eq!(phase_changes(&body.runtime.transcript), []);
    let blob = checkpoint::encode(body);
    assert!(
        !blob
            .windows(b"phase_changed".len())
            .any(|window| window == b"phase_changed"),
        "the checkpoint holds no phase change"
    );
}

/// Why: a setting change or a `/clear` the agent never answers keeps
/// `/clear` out (R-2G0T3), and the user can only give up on it (R-HCKBW)
/// if the app is told, both live and when it attaches or the host is
/// rebuilt from its checkpoint. Like the phase it is the session's state:
/// a copy in the transcript would come back in a later snapshot as a wait
/// that ended long ago.
///
/// Specified: a setting change sent while a turn runs tells viewers
/// nothing about waiting. The step that ends the turn tells them once,
/// after its `TurnFinished`, and the snapshot then carries the same ID, as
/// does a core rebuilt from the checkpoint, which announces nothing more.
/// A further step that changes nothing about it is silent. The agent's
/// answer tells viewers that nothing is pending. Neither the transcript
/// nor the checkpoint holds a pending change.
#[test]
fn an_unanswered_change_reaches_viewers_through_snapshots_and_live_changes_alone() {
    let told = |events: &[DirectAgentOutput]| -> Vec<Option<PendingChange>> {
        events
            .iter()
            .filter_map(|event| match event {
                DirectAgentOutput::PendingChanged { pending } => Some(pending.clone()),
                _ => None,
            })
            .collect()
    };
    let shown = |core: &Core| match core.snapshot() {
        DirectAgentOutput::Snapshot(snapshot) => snapshot.pending,
        other => panic!("not a snapshot: {other:?}"),
    };
    // The opening offers the mode the test switches to.
    let mut core = core();
    core.begin(1);
    for reply in [
        serde_json::json!({ "jsonrpc": "2.0", "id": 0, "result": { "agentCapabilities": {} } }),
        serde_json::json!({ "jsonrpc": "2.0", "id": 1, "result": { "sessionId": "s1",
            "configOptions": [{ "id": "mode", "name": "Permission mode", "type": "select",
                "currentValue": "default", "options": [
                    { "value": "default", "name": "Default" },
                    { "value": "auto", "name": "Auto" } ] }] } }),
    ] {
        stdout(&mut core, format!("{reply}\n").as_bytes(), 2);
    }
    assert_eq!(core.status().phase, DriverPhase::Ready, "premise");
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "go".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-go".to_string(),
        },
        3,
    )
    .expect("prompt");
    core.on_input(
        DirectAgentInput::SetMode {
            mode_id: "auto".to_string(),
        },
        4,
    )
    .expect("a mode change");
    let request: serde_json::Value =
        serde_json::from_slice(&core.intents.back().expect("the change went out").bytes)
            .expect("a JSON-RPC request");
    let id = request["id"].as_u64().expect("a numbered request");
    assert_eq!(told(&core.take_fresh()), [], "the turn comes first");
    assert_eq!(shown(&core), None);

    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"stopReason\":\"end_turn\"}}\n",
        5,
    );
    let waiting = Some(PendingChange {
        id,
        kind: PendingKind::Settings,
    });
    let events = core.take_fresh();
    assert_eq!(told(&events), std::slice::from_ref(&waiting));
    let position = |of: fn(&DirectAgentOutput) -> bool| events.iter().position(of);
    assert!(
        position(|event| matches!(event, DirectAgentOutput::TurnFinished { .. }))
            < position(|event| matches!(event, DirectAgentOutput::PendingChanged { .. })),
        "after the turn's end: {events:?}"
    );
    assert_eq!(shown(&core), waiting);
    let mut said = agent_says("still here");
    said.push(b'\n');
    stdout(&mut core, &said, 6);
    assert_eq!(told(&core.take_fresh()), [], "nothing changed");

    let body = core.checkpoint_body();
    assert_eq!(told(&body.runtime.transcript), []);
    assert_eq!(told(&transcript_of(&core.snapshot())), []);
    let mut rebuilt = from_checkpoint(body, core.offset());
    assert_eq!(shown(&rebuilt), waiting);
    assert_eq!(told(&rebuilt.take_fresh()), [], "the snapshot said it");

    let answer = serde_json::json!({ "jsonrpc": "2.0", "id": id, "result": {} });
    stdout(&mut core, format!("{answer}\n").as_bytes(), 7);
    assert_eq!(told(&core.take_fresh()), [None]);
    assert_eq!(shown(&core), None);
}

/// Why: R-ZE9PQ, R-0STE1. An agent whose stdout closes right after its
/// session-opening reply, with no newline after it, gave that reply only as
/// the stream closed; read then, it made the run ready with no stream left
/// to take a prompt, so viewers saw ready and sent what they had queued
/// into an immediate refusal (triage `trailing-ready-after-closure.md`).
///
/// Specified: a start whose last opening line arrives unterminated and is
/// followed by stdout closing tells viewers no phase change and still reads
/// starting through the grace, also as a core restored from its checkpoint
/// then; once the grace passes with no exit, it reads failed, and a core
/// restored from its checkpoint reads the same.
#[test]
fn an_opening_cut_off_by_a_closed_stdout_never_reads_ready() {
    let mut core = core();
    core.begin(1);
    let opening = OPENED.strip_suffix(b"\n").expect("ends in a newline");
    let at = core.offset();
    core.on_output(at, Stream::Stdout, opening, 2);
    assert_eq!(
        phase_of(&core.snapshot()),
        DirectAgentPhase::Starting,
        "the premise: the opening reply waits for its line's end"
    );
    core.take_fresh();

    core.on_stream_closed(Stream::Stdout, 10);
    assert_eq!(phase_changes(&core.take_fresh()), []);
    core.settle_closed_output(10 + CLOSED_OUTPUT_GRACE_MS - 1);
    assert_eq!(phase_changes(&core.take_fresh()), []);
    assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::Starting);
    let during = from_checkpoint(core.checkpoint_body(), core.offset());
    assert_eq!(
        phase_of(&during.snapshot()),
        DirectAgentPhase::Starting,
        "re-adopted during the grace, the run still reads starting"
    );

    core.settle_closed_output(10 + CLOSED_OUTPUT_GRACE_MS);
    assert_eq!(
        phase_changes(&core.take_fresh()),
        [DirectAgentPhase::Failed]
    );
    let restored =
        checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).expect("decodes");
    let (driver, protocol) = crate::direct_agent::restore_driver(
        AgentKind::AntigravityAcp,
        &restored.protocol,
        restored.driver.clone(),
    )
    .expect("a driver");
    let restored =
        Core::restore(restored, core.offset(), driver, protocol).expect("consistent prompt state");
    assert_eq!(phase_of(&restored.snapshot()), DirectAgentPhase::Failed);
}

/// Why: an agent that has two requests waiting under one ID can be told
/// nothing safely, since any answer could settle the other one, a refused
/// command's approval included (R-FW5K0). Its process still runs and may
/// keep writing, and a supervisor that adopts it later must not start
/// talking to it again.
///
/// The agent still runs, so neither a notice nor the refusal of later input
/// may say it ended: a command the user approved could be at work.
///
/// Specified: the second request ends the protocol in its own step. The
/// session is lost, viewers are told the phase before the error, and the
/// session list reads Error although the agent runs. Nothing is sent, not
/// even the prompt the record still held unsent, which is said to be lost;
/// what was waiting is withdrawn and the turn is over. The rest of that
/// output, later output and lost output are passed over without an answer
/// or an event, input is refused, and a core restored from its checkpoint is
/// no different. The agent's exit is still shown, and the error stays.
#[test]
fn an_agent_that_reuses_a_waiting_request_id_loses_its_session() {
    let mut core = ready_core();
    all_written(&mut core);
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
        3,
    )
    .expect("prompt");
    let ask = agent_line(serde_json::json!({
        "jsonrpc": "2.0", "id": 7, "method": "session/request_permission",
        "params": { "options": [{ "optionId": "a", "name": "A", "kind": "allow_once" }] },
    }));
    stdout(&mut core, &ask, 4);
    let session_status = |core: &Core| {
        DirectStatus {
            link: Link::Connected,
            core: Some(core.status()),
            refused_before: false,
        }
        .session_status()
    };
    assert_eq!(session_status(&core), SessionStatus::Waiting, "premise");
    assert_eq!(core.intents.len(), 1, "premise: the prompt is still unsent");
    core.take_fresh();

    let mut rest = agent_says("never shown");
    rest.push(b'\n');
    let record = [ask.clone(), rest.clone(), rest[..20].to_vec()].concat();
    let start = core.offset();
    stdout(&mut core, &record, 5);
    assert_eq!(core.offset(), start + record.len() as u64, "all read past");
    let told: Vec<&str> = core
        .take_fresh()
        .iter()
        .map(|event| match event {
            DirectAgentOutput::PermissionResolved {
                outcome: PermissionOutcome::Cancelled,
                ..
            } => "withdrawn",
            DirectAgentOutput::TurnFinished { .. } => "turn over",
            DirectAgentOutput::PhaseChanged {
                phase: DirectAgentPhase::SessionLost,
            } => "lost",
            DirectAgentOutput::Notice {
                kind: NoticeKind::Error,
                text,
            } if text.contains("one request ID") => "error",
            DirectAgentOutput::Notice {
                kind: NoticeKind::Error,
                text,
            } if text == "the agent's session was lost before the turn finished" => {
                "turn cut short"
            }
            DirectAgentOutput::Notice {
                kind: NoticeKind::Warning,
                text,
            } if text == "A prompt was not delivered (\"go\")." => "prompt lost",
            DirectAgentOutput::Prompts { undelivered, .. }
                if undelivered.len() == 1 && undelivered[0].text.as_deref() == Some("go") =>
            {
                "listed"
            }
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(
        told,
        [
            "lost",
            "withdrawn",
            "turn cut short",
            "turn over",
            "prompt lost",
            "listed",
            "error"
        ]
    );

    let restored = from_checkpoint(core.checkpoint_body(), core.offset());
    for (case, mut core) in [("live", core), ("restored", restored)] {
        assert!(
            matches!(session_status(&core), SessionStatus::Error { .. }),
            "{case}"
        );
        assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::SessionLost);
        assert_eq!(core.intents.len(), 0, "{case}: nothing left to send");
        core.take_fresh();

        stdout(&mut core, &ask, 6);
        let at = core.offset();
        core.on_gap(at, at + 100, 7);
        assert_eq!(core.offset(), at + 100, "{case}");
        assert_eq!(
            core.on_input(stop(1), 8),
            Err("the agent's session was lost".to_string()),
            "{case}"
        );
        assert_eq!(core.take_fresh(), [], "{case}");
        assert_eq!(core.intents.len(), 0, "{case}");

        core.on_exited(ChildExit::Code(0), 9, false);
        assert!(
            matches!(core.take_fresh()[..], [DirectAgentOutput::Exited { .. }]),
            "{case}"
        );
        assert!(
            matches!(session_status(&core), SessionStatus::Error { .. }),
            "{case}: the error outlives the agent"
        );
    }
}

/// Why: an agent can ask for permission before its session is open, so it
/// can break the protocol there too (R-FW5K0). Viewers must read that as a
/// start that failed, since "lost" would claim a session that never was
/// (R-ZE9PQ).
///
/// Specified: a request ID used again before the session opens fails the
/// start with the same error and sends nothing more, not even what opening
/// the session still had to send. The reply that would have opened it is
/// passed over. A core restored from its checkpoint reads the same.
#[test]
fn a_request_id_reused_before_the_session_opens_fails_the_start() {
    let mut core = core();
    core.begin(1);
    let ask = agent_line(serde_json::json!({
        "jsonrpc": "2.0", "id": 7, "method": "session/request_permission",
        "params": { "options": [{ "optionId": "a", "name": "A", "kind": "allow_once" }] },
    }));
    stdout(&mut core, &ask, 2);
    assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::Starting);
    core.take_fresh();

    stdout(&mut core, &ask, 3);
    let told = core.take_fresh();
    assert_eq!(phase_changes(&told), [DirectAgentPhase::Failed]);
    assert!(
        told.iter().any(|event| matches!(
            event,
            DirectAgentOutput::Notice { kind: NoticeKind::Error, text }
                if text.contains("one request ID")
        )),
        "{told:?}"
    );
    let restored = from_checkpoint(core.checkpoint_body(), core.offset());
    for (case, mut core) in [("live", core), ("restored", restored)] {
        assert_eq!(core.intents.len(), 0, "{case}: nothing more is sent");
        core.take_fresh();
        stdout(&mut core, OPENED, 4);
        assert_eq!(core.take_fresh(), [], "{case}");
        assert_eq!(core.intents.len(), 0, "{case}");
        assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::Failed);
    }
}

/// Why: output can be put off while the agent does not read its input
/// (R-PS4ZX), and is read again from there later. An ID reused in that part
/// must break the protocol then, not slip past because the request was seen
/// on another path.
///
/// Specified: a second request under a waiting ID in deferred output breaks
/// nothing while it is deferred, and loses the session as soon as it is read.
#[test]
fn a_request_id_reused_in_deferred_output_breaks_the_protocol_when_read() {
    let mut core = ready_core();
    let ask = agent_line(serde_json::json!({
        "jsonrpc": "2.0", "id": 7, "method": "session/request_permission",
        "params": { "options": [{ "optionId": "a", "name": "A", "kind": "allow_once" }] },
    }));
    stdout(&mut core, &ask, 3);
    let base = core.offset();
    let output = [flood("r", 4200), ask].concat();
    stdout(&mut core, &output, 4);
    assert!(core.deferred(), "premise");
    let mut read = (core.offset() - base) as usize;
    assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::Ready);

    while phase_of(&core.snapshot()) == DirectAgentPhase::Ready {
        all_written(&mut core);
        core.resume_output();
        stdout(&mut core, &output[read..], 5);
        let now_read = (core.offset() - base) as usize;
        assert!(now_read > read, "the output is read on");
        read = now_read;
    }
    assert_eq!(read, output.len(), "lost only at the reused ID");
    assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::SessionLost);
    assert!(core.intents.is_empty(), "nothing more is sent");
}

/// Why: a closed protocol stream (R-8SQ2T) is how a session that opened
/// usually stops taking prompts while its agent still runs. A viewer must
/// not call that a failed start, which would claim the session never
/// opened, and must read the same after a re-adoption, so the phase is
/// derived from checkpointed state rather than remembered.
///
/// Specified: a ready session whose stdout closes reads `Ready` while the
/// exit's grace runs; once it passes with no exit, viewers are told
/// `SessionLost` before the error notice, the snapshot reads
/// `SessionLost`, and a core restored from its checkpoint reads the same.
#[test]
fn a_closed_stdout_after_ready_reads_session_lost() {
    let mut core = core();
    core.begin(1);
    stdout(&mut core, OPENED, 2);
    assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::Ready);
    core.take_fresh();

    core.on_stream_closed(Stream::Stdout, 10);
    assert_eq!(phase_changes(&core.take_fresh()), []);
    assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::Ready);

    core.settle_closed_output(10 + CLOSED_OUTPUT_GRACE_MS);
    let events = core.take_fresh();
    assert_eq!(phase_changes(&events), [DirectAgentPhase::SessionLost]);
    let lost = events
        .iter()
        .position(|event| matches!(event, DirectAgentOutput::PhaseChanged { .. }))
        .expect("told");
    let error = events
        .iter()
        .position(|event| {
            matches!(
                event,
                DirectAgentOutput::Notice {
                    kind: NoticeKind::Error,
                    ..
                }
            )
        })
        .expect("the error is shown");
    assert!(lost < error, "{events:?}");
    assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::SessionLost);
    assert!(matches!(listed(&core), SessionStatus::Error { .. }));

    let restored =
        checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).expect("decodes");
    let (driver, protocol) = crate::direct_agent::restore_driver(
        AgentKind::AntigravityAcp,
        &restored.protocol,
        restored.driver.clone(),
    )
    .expect("a driver");
    let restored =
        Core::restore(restored, core.offset(), driver, protocol).expect("consistent prompt state");
    assert_eq!(
        phase_of(&restored.snapshot()),
        DirectAgentPhase::SessionLost
    );
}

/// Why: a start that fails leaves an agent that will take no prompt, and a
/// viewer must stop offering it one; an agent that dies before its session
/// opens is the same failure seen from the process side.
///
/// Specified: a handshake the agent answers with an error moves the phase
/// from `Starting` to `Failed`, told live once and read in the snapshot; an
/// agent exiting while it starts reads `Failed` too.
#[test]
fn a_failed_start_reads_failed() {
    let mut refused = core();
    refused.begin(1);
    assert_eq!(phase_changes(&refused.take_fresh()), []);
    stdout(
        &mut refused,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"error\":{\"code\":-32603,\"message\":\"not signed in\"}}\n",
        2,
    );
    assert_eq!(
        phase_changes(&refused.take_fresh()),
        [DirectAgentPhase::Failed]
    );
    assert_eq!(phase_of(&refused.snapshot()), DirectAgentPhase::Failed);

    let mut died = core();
    died.begin(1);
    died.take_fresh();
    died.on_exited(ChildExit::Code(1), 2, false);
    assert_eq!(
        phase_changes(&died.take_fresh()),
        [DirectAgentPhase::Failed]
    );
    assert_eq!(phase_of(&died.snapshot()), DirectAgentPhase::Failed);
}

/// Why: a failed start's error is the user's way out: a Restart's names
/// the conversation it could not continue and what to do instead
/// (R-A6JEC). An agent left running after such a failure can close its
/// stdout without exiting, and the closed-stream error (R-8SQ2T) used to
/// replace that message five seconds later with one that names neither.
///
/// Specified: a Restart's core that failed because its agent can continue
/// no conversation, whose stdout then closes while the agent runs on,
/// keeps the same listed Error (still not ended) and the `Failed` phase
/// once the closed stream's grace has passed, with no grace left to wait
/// out.
#[test]
fn a_failed_starts_error_outlives_its_closed_output() {
    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut core = Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded: false,
            conversation: Some("c-1".to_string()),
            restart: true,
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    );
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n",
        2,
    );
    let failed = listed(&core);
    match &failed {
        SessionStatus::Error {
            detail,
            agent_ended: false,
            ..
        } => assert!(
            detail.starts_with("Restart could not continue conversation c-1:"),
            "the premise: the error names the conversation: {detail}"
        ),
        other => panic!("the premise: the Restart failed, got {other:?}"),
    }

    core.on_stream_closed(Stream::Stdout, 3);
    assert!(core.stdout_closed, "the premise: the closing was taken");
    core.settle_closed_output(3 + CLOSED_OUTPUT_GRACE_MS);
    assert!(core.exit.is_none(), "the premise: the agent still runs");
    assert_eq!(listed(&core), failed);
    assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::Failed);
    assert_eq!(core.closed_output_grace_left(3), None);
}

/// Why: a descendant the agent started can keep its stdout and go on
/// writing after the agent exits (agent host R-W8GJX). That output is no
/// conversation anyone can answer, but read as the agent's it kept the
/// session looking active, could act on requests from it, and could push
/// the exit out of the bounded transcript, so a viewer attaching later
/// rebuilt a live, ready session that refused every prompt (R-0HQSX).
///
/// Specified: after a ready session's agent exits, none of what follows
/// produces an event, a reply or activity: stdout lines (a message, a
/// request the driver would otherwise answer and a question), a gap and more lines after
/// it, a stderr line (which still reaches the error excerpt), or the
/// closing of stdout behind a line left unfinished before the exit,
/// which is dropped. The
/// output offset still moves past all of it, the listing stays Exited and
/// the snapshot an attach is served ends with the exit. A core restored
/// from the checkpoint taken at the exit, fed the same output again as a
/// re-adoption would, ends the same way.
#[test]
fn output_after_the_exit_is_passed_over() {
    /// Feed the post-exit output of one case to `core`, checking each
    /// step's own premise, and return the output offset it ends at.
    fn after_the_exit(core: &mut Core, unfinished: bool, case: &str) -> u64 {
        let lines = [
            agent_says("after").as_slice(),
            b"\n",
            &unserved_request("late"),
            // Read as the agent's, a question would date its activity even at
            // rest; the lines above would not.
            PERMISSION_REQUEST,
        ]
        .concat();
        let start = core.offset();
        stdout(core, &lines, 10);
        let mut end = start + lines.len() as u64;
        assert_eq!(core.offset(), end, "{case}");
        if !unfinished {
            // Before the gap, whose cut skips both streams to a newline.
            core.on_output(end, Stream::Stderr, b"a descendant complains\n", 10);
            end = core.offset();
            // The newline ends the line the gap cut into, so the request
            // after it is a whole line a driver would read.
            core.on_gap(end, end + 100, 11);
            let after_gap = [b"\n".as_slice(), &unserved_request("after-gap")].concat();
            stdout(core, &after_gap, 12);
            end += 100 + after_gap.len() as u64;
            assert_eq!(core.offset(), end, "{case}: the offset moves past it all");
        }
        core.on_stream_closed(Stream::Stdout, 13);
        assert!(core.stdout_closed, "{case}: the premise: stdout closed");
        assert!(
            !core.stdout.has_last_line(),
            "{case}: no unfinished line is kept"
        );
        core.settle_closed_output(13 + CLOSED_OUTPUT_GRACE_MS);
        end
    }

    for unfinished in [false, true] {
        let case = if unfinished {
            "an unfinished line closed after the exit"
        } else {
            "lines, a gap and stderr after the exit"
        };
        let mut core = ready_core();
        all_written(&mut core);
        stdout(
            &mut core,
            &[agent_says("before").as_slice(), b"\n"].concat(),
            3,
        );
        if unfinished {
            // Left without its newline before the exit, its pipe closing
            // only after it, as when a descendant holds the pipe.
            stdout(&mut core, &agent_says("unfinished"), 4);
        }
        core.on_exited(ChildExit::Code(0), 5, false);
        core.take_fresh();
        assert_eq!(
            core.stdout.has_last_line(),
            unfinished,
            "{case}: the premise: what is left to assemble"
        );
        let activity = core.last_activity_ms;
        assert_eq!(activity, 2, "{case}: the premise: only the start counted");
        let exited = listed(&core);
        assert!(
            matches!(exited, SessionStatus::Exited { .. }),
            "{case}: the premise: {exited:?}"
        );
        let at_exit = checkpoint::encode(core.checkpoint_body());
        let exit_offset = core.offset();

        let end = after_the_exit(&mut core, unfinished, case);
        assert_eq!(core.take_fresh(), [], "{case}: no event");
        assert_eq!(answered(&core), Vec::<String>::new(), "{case}: no reply");
        assert!(core.intents.is_empty(), "{case}: nothing to send");
        assert_eq!(core.last_activity_ms, activity, "{case}: no activity");
        assert_eq!(core.offset(), end, "{case}");
        assert_eq!(listed(&core), exited, "{case}");
        if !unfinished {
            assert_eq!(
                core.stderr_tail.back().map(String::as_str),
                Some("a descendant complains"),
                "{case}: stderr still reaches the excerpt"
            );
        }
        assert!(
            matches!(
                transcript_of(&core.snapshot()).last(),
                Some(DirectAgentOutput::Exited { .. })
            ),
            "{case}: an attach still ends with the exit"
        );

        let restored = checkpoint::decode(&at_exit).expect("decodes");
        let (driver, protocol) = crate::direct_agent::restore_driver(
            AgentKind::AntigravityAcp,
            &restored.protocol,
            restored.driver.clone(),
        )
        .expect("a driver");
        let mut restored = Core::restore(restored, exit_offset, driver, protocol)
            .expect("consistent prompt state");
        assert!(
            restored.exit.is_some(),
            "{case}: the premise: the exit is kept"
        );
        after_the_exit(&mut restored, unfinished, case);
        assert_eq!(
            restored.take_fresh(),
            [],
            "{case}: no event after a restore"
        );
        assert_eq!(
            restored.last_activity_ms, activity,
            "{case}: no activity after a restore"
        );
        assert!(
            matches!(
                transcript_of(&restored.snapshot()).last(),
                Some(DirectAgentOutput::Exited { .. })
            ),
            "{case}: a restored core's attach still ends with the exit"
        );
    }
}

/// A clear starts no new agent. Viewers should see no phase change
/// even if the candidate offers only a mode that bypasses permissions.
/// In that case the original conversation stays ready with a warning.
#[test]
fn a_clear_stays_ready_even_when_guarded_setup_fails() {
    let mut state = shared_with_history();
    let mut before = state.viewers.subscribe();
    let core = state.core.as_mut().expect("core");
    assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::Ready);
    core.on_input(DirectAgentInput::NewConversation, 5)
        .expect("an idle session clears");
    assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::Ready);
    sync_viewers(&mut state);
    assert_eq!(phase_changes(&drain(&mut before)), []);
    let core = state.core.as_mut().expect("core");
    stdout(
        core,
        b"{\"jsonrpc\":\"2.0\",\"id\":3,\"result\":{\"sessionId\":\"s2\"}}\n",
        6,
    );
    assert_eq!(phase_changes(&core.take_fresh()), []);
    assert_eq!(phase_of(&core.snapshot()), DirectAgentPhase::Ready);

    let (driver, protocol) = fixture_driver(AgentKind::AntigravityAcp);
    let mut guarded = Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded: true,
            conversation: None,
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    );
    guarded.begin(1);
    stdout(
        &mut guarded,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
        2,
    );
    stdout(
        &mut guarded,
        &agent_line(serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "result": {"sessionId": "s1", "configOptions": [
                {"id": "mode", "name": "Mode", "type": "select", "currentValue": "auto",
                 "options": [{"value": "auto", "name": "Auto"}]}
            ]}
        })),
        2,
    );
    assert_eq!(phase_of(&guarded.snapshot()), DirectAgentPhase::Ready);
    guarded.take_fresh();
    guarded
        .on_input(DirectAgentInput::NewConversation, 3)
        .expect("an idle session clears");
    stdout(
        &mut guarded,
        &agent_line(serde_json::json!({
            "jsonrpc": "2.0", "id": 2, "result": {"sessionId": "s2", "configOptions": [bypass_only()]}
        })),
        4,
    );
    assert_eq!(phase_changes(&guarded.take_fresh()), []);
    let snapshot = guarded.snapshot();
    assert_eq!(phase_of(&snapshot), DirectAgentPhase::Ready);
    assert!(
        warnings(&transcript_of(&snapshot))
            .iter()
            .any(|text| text.contains("not cleared"))
    );
    assert!(guarded.driver.pending_change(&guarded.plan).is_none());
    assert_eq!(guarded.status().conversation.as_deref(), Some("s1"));
}

// ---- Real hosts ---------------------------------------------------------------------

mod claude;
pub(crate) mod codex;

/// A tiny ACP agent in POSIX sh: it answers the handshake and opening
/// (advertising `session/load`, and an asking `default` and `auto` mode so
/// a Guarded plan can be applied), echoes each prompt's request id as its
/// reply, and for a prompt containing `ask` requests permission first and
/// reports the option chosen. Guarded requests `auto` through the mode
/// option. Keep answering `session/set_mode` too, since the frozen
/// `clear-configuring` checkpoints have that request waiting to go out.
///
/// A new conversation is `s1`; a loaded one keeps the ID it was asked for,
/// as a real agent's does, since an answer naming any other conversation
/// fails the start (R-A6JEC). Everything the agent says afterwards names
/// the conversation it is in.
pub(crate) const SH_AGENT: &str = r#"
reply() { printf '{"jsonrpc":"2.0","id":%s,"result":%s}\n' "$1" "$2"; }
say() { printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"%s","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"%s"}}}}\n' "$session" "$1"; }
pending=
session=s1
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"session/new"'*) session=s1 ;;
    *'"method":"session/load"'*) session=$(printf '%s' "$line" | sed -n 's/.*"sessionId":"\([^"]*\)".*/\1/p') ;;
  esac
  case "$line" in
    *'"method":"initialize"'*) reply "$id" '{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}' ;;
    *'"method":"session/new"'*|*'"method":"session/load"'*) reply "$id" '{"sessionId":"'"$session"'","configOptions":[{"id":"mode","name":"Mode","type":"select","currentValue":"default","options":[{"value":"default","name":"Default"},{"value":"auto","name":"Auto"}]}]}' ;;
    *'"method":"session/set_config_option"'*'"configId":"mode"'*)
      options='[{"id":"mode","name":"Mode","type":"select","currentValue":"auto","options":[{"value":"default","name":"Default"},{"value":"auto","name":"Auto"}]}]'
      printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"%s","update":{"sessionUpdate":"config_option_update","configOptions":%s}}}\n' "$session" "$options"
      reply "$id" "{\"configOptions\":$options}" ;;
    *'"method":"session/set_config_option"'*) reply "$id" '{}' ;;
    *'"method":"session/set_mode"'*) reply "$id" '{}' ;;
    *'"method":"session/prompt"'*)
      case "$line" in
        *ask*)
          pending=$id
          printf '{"jsonrpc":"2.0","id":"perm","method":"session/request_permission","params":{"sessionId":"%s","toolCall":{"toolCallId":"t1","title":"Run it"},"options":[{"optionId":"yes","name":"Yes","kind":"allow_once"},{"optionId":"no","name":"No","kind":"reject_once"}]}}\n' "$session" ;;
        *) say "echo $id"; reply "$id" '{"stopReason":"end_turn"}' ;;
      esac ;;
    *'"id":"perm"'*)
      opt=$(printf '%s' "$line" | sed -n 's/.*"optionId":"\([^"]*\)".*/\1/p')
      say "chose $opt"
      reply "$pending" '{"stopReason":"end_turn"}' ;;
  esac
done
"#;

/// A tiny ACP agent in POSIX sh with an unrestricted `yolo` mode beside an
/// asking `default`: a prompt containing `flip` switches it to `yolo` and
/// back before answering, so the run latches YOLO while its current mode
/// asks again; any other prompt echoes its request id.
pub(crate) const FLIP_AGENT: &str = r#"
reply() { printf '{"jsonrpc":"2.0","id":%s,"result":%s}\n' "$1" "$2"; }
options() { printf '[{"id":"mode","name":"Mode","type":"select","currentValue":"%s","options":[{"value":"default","name":"Default"},{"value":"yolo","name":"Yolo"}]}]' "$1"; }
mode() { printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"config_option_update","configOptions":%s}}}\n' "$(options "$1")"; }
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*) reply "$id" '{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}' ;;
    *'"method":"session/new"'*) reply "$id" "{\"sessionId\":\"s1\",\"configOptions\":$(options default)}" ;;
    *'"method":"session/prompt"'*)
      case "$line" in
        *flip*) mode yolo; mode default ;;
      esac
      reply "$id" '{"stopReason":"end_turn"}' ;;
  esac
done
"#;

/// How long a real-host test waits for one state before failing.
const WAIT: Duration = Duration::from_secs(30);

/// A state directory with an agent host in it, and the runtime config to
/// adopt it.
pub(crate) struct Host {
    pub(crate) dir: farhelm_teststate::TestDir,
    pub(crate) config: RuntimeConfig,
}

/// Start an agent host running `sh -c script`, with `checkpoint` as its
/// initial checkpoint. Shared with the supervisor's tests of direct-agent
/// sessions (`service::core::tests::direct_agents`).
pub(crate) async fn host(script: &str, checkpoint: Vec<u8>) -> Host {
    host_with_journal(script, checkpoint, DEFAULT_AGENT_JOURNAL_CAP).await
}

/// A small journal lets a scripted peer force a gap before adoption
/// without writing the production journal's worth of output.
async fn host_with_journal(script: &str, checkpoint: Vec<u8>, journal_cap: u64) -> Host {
    let dir = farhelm_teststate::tempdir().expect("state directory");
    let tag = HostTag {
        session_id: "session-1".to_string(),
        created_ns: crate::hosts::tag::creation_stamp(),
        role: HostRole::Agent {
            generation: 1,
            agent_instance: None,
        },
    };
    let spawned = spawn_agent_host(
        &crate::hosts::test_program::unit_test_host_program(),
        dir.path(),
        AgentChildSpec {
            argv: vec!["/bin/sh".into(), "-c".into(), script.into()],
            cwd: dir.path().to_path_buf(),
            env: vec![("PATH".into(), "/usr/local/bin:/usr/bin:/bin".into())],
            journal_cap,
            initial_checkpoint: Some(checkpoint),
        },
        &tag,
    )
    .await
    .expect("start an agent host");
    Host {
        dir,
        config: RuntimeConfig {
            socket: spawned.socket,
            tag,
            kind: AgentKind::AntigravityAcp,
            deadlines: ClientDeadlines::default(),
            after_supervisor_start: false,
            checkpoint_interval: CHECKPOINT_INTERVAL,
            wire_tap: None,
            adoption_gate: None,
            capture: None,
            known: KnownRun::default(),
        },
    }
}

/// Close only the supervisor side. Reading Info takes over the socket,
/// so wait for the runtime to relinquish it before inspecting the host.
async fn close_runtime(host: &Host, handle: &DirectAgentHandle) -> Info {
    assert!(handle.delivered(WAIT).await);
    handle.close();
    until(handle, "runtime close", |s| {
        matches!(s.link, Link::Closed { .. })
    })
    .await;
    let info = agent_host_info(&host.config.socket).await;
    assert_eq!(info.child_exit, None, "the scripted peer exited");
    info
}

/// The scripted peer has a reader on the FIFO by the time the thread
/// ID prefix reaches the core. A nonblocking open also catches an exit
/// between observing that prefix and releasing the rest of the answer.
pub(crate) async fn finish_codex_opening(host: &Host, handle: &DirectAgentHandle) {
    until_core(handle, "the split thread ID", |core| {
        core.stdout
            .partial
            .ends_with(br#""thread":{"id":"019435b7"#)
    })
    .await;
    assert_eq!(handle.status().agent_running(), Some(true));
    let mut go = std::fs::OpenOptions::new()
        .write(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(host.dir.path().join("go"))
        .unwrap();
    std::io::Write::write_all(&mut go, b"go\n").unwrap();
}

/// Start an agent host in `state_dir`'s agent socket directory, tagged as
/// session `session_id`'s agent of launch `generation`, whose child sleeps
/// until the host hangs it up, and return its socket. What a launch
/// record's host looks like to Restart and Delete, which end it by that
/// tag: the supervisor's tests of failed Restarts (R-SQ6T4) plant one
/// beside a record to prove the settle reaches a host that still answers,
/// not only one already gone.
pub(crate) async fn tagged_agent_host(
    state_dir: &std::path::Path,
    session_id: &str,
    generation: i64,
) -> std::path::PathBuf {
    agent_host_in(
        state_dir,
        session_id,
        generation,
        "exec sleep 600",
        launch(None),
    )
    .await
}

/// Start an agent host in `state_dir`'s agent socket directory, tagged as
/// session `session_id`'s agent of launch `generation`, running
/// `sh -c script` with `checkpoint` as its initial checkpoint, and return
/// its socket: where a session row's recorded address points, so a
/// supervisor reloading that row adopts it. Pass `None` to model a host
/// with the right tag but no saved conversation, which adoption refuses.
pub(crate) async fn agent_host_in(
    state_dir: &std::path::Path,
    session_id: &str,
    generation: i64,
    script: &str,
    checkpoint: impl Into<Option<Vec<u8>>>,
) -> std::path::PathBuf {
    let tag = HostTag {
        session_id: session_id.to_string(),
        created_ns: crate::hosts::tag::creation_stamp(),
        role: HostRole::Agent {
            generation,
            agent_instance: None,
        },
    };
    let tag = tag.encode().expect("a tag");
    agent_host_tagged_with(state_dir, tag, script, checkpoint).await
}

/// [`agent_host_in`] with the tag's bytes given as they are: a host whose
/// tag this build cannot read, as a newer Farhelm would leave.
pub(crate) async fn agent_host_tagged_with(
    state_dir: &std::path::Path,
    tag: Vec<u8>,
    script: &str,
    checkpoint: impl Into<Option<Vec<u8>>>,
) -> std::path::PathBuf {
    crate::hosts::spawn::spawn_agent_host_tagged_with(
        &crate::hosts::test_program::unit_test_host_program(),
        state_dir,
        AgentChildSpec {
            argv: vec!["/bin/sh".into(), "-c".into(), script.into()],
            cwd: state_dir.to_path_buf(),
            env: vec![("PATH".into(), "/usr/local/bin:/usr/bin:/bin".into())],
            journal_cap: DEFAULT_AGENT_JOURNAL_CAP,
            initial_checkpoint: checkpoint.into(),
        },
        tag,
    )
    .await
    .expect("start a tagged agent host")
    .socket
}

/// Whether an agent host still answers at `socket`: a premise check, and
/// the check that a host a test expects to be left alone still runs.
pub(crate) async fn agent_host_answers(socket: &std::path::Path) -> bool {
    crate::hosts::agent_client::AgentConnection::connect_with(socket, ClientDeadlines::default())
        .await
        .is_ok()
}

/// Whether the agent host at `socket` was ended the way a settle or Delete
/// ends one: the client finds it gone (no socket file, or a socket that
/// refuses every connection for the client's refusal window). Stricter
/// than `!agent_host_answers`, which any connect error satisfies, a
/// deadline missed under load included, so it could not tell an ended host
/// from a slow one.
///
/// The socket file itself is not required to be gone: ending a host asks it
/// to shut down and returns once it has stopped serving, so the host may
/// still be exiting, its socket file in place, when the end returns (the
/// socket removal then leaves it, seeing it still bound).
pub(crate) async fn agent_host_ended(socket: &std::path::Path) -> bool {
    matches!(
        crate::hosts::agent_client::AgentConnection::connect_with(
            socket,
            ClientDeadlines::default()
        )
        .await,
        Err(ConnectError::Gone(_))
    )
}

pub(crate) fn launch(initial_prompt: Option<&str>) -> Vec<u8> {
    initial_checkpoint(
        AgentKind::AntigravityAcp,
        None,
        LaunchPlan {
            cwd: "/tmp".to_string(),
            conversation: None,
            model: None,
            effort: None,
            exact_config_overrides: false,
            guarded_reviewer: None,
            guarded: false,
            synthetic_prompt: false,
            initial_prompt: initial_prompt.map(str::to_string),
            system_prompt_append: None,
            restart: false,
        },
        Vec::new(),
        crate::direct_agent::TEST_RUN_TAG,
    )
    .expect("direct")
}

/// Wait until the runtime's status satisfies `ready`, failing with the
/// last status seen.
pub(crate) async fn until(
    handle: &DirectAgentHandle,
    what: &str,
    ready: impl Fn(&DirectStatus) -> bool,
) {
    let mut status = handle.subscribe_status();
    let waited = tokio::time::timeout(WAIT, status.wait_for(|status| ready(status))).await;
    assert!(
        matches!(waited, Ok(Ok(_))),
        "waiting for {what}; status: {:?}",
        handle.status()
    );
}

fn session(status: &DirectStatus) -> SessionStatus {
    status.session_status()
}

/// The text of every assistant delta in `events`, concatenated.
pub(crate) fn said(events: &[DirectAgentOutput]) -> String {
    events
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::AssistantTextDelta { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// The transcript a snapshot carries; panics on anything but a snapshot.
pub(crate) fn transcript_of(snapshot: &DirectAgentOutput) -> Vec<DirectAgentOutput> {
    match snapshot {
        DirectAgentOutput::Snapshot(snapshot) => snapshot.transcript.clone(),
        other => panic!("not a snapshot: {other:?}"),
    }
}

/// Collect live events until one satisfies `last`, through the end of the
/// batch that holds it: a batch is never split, so events of the same step
/// after the closing one come along rather than being lost.
async fn events_until(
    receiver: &mut broadcast::Receiver<DirectEventBatch>,
    last: impl Fn(&DirectAgentOutput) -> bool,
) -> Vec<DirectAgentOutput> {
    let mut events = Vec::new();
    tokio::time::timeout(WAIT, async {
        loop {
            let batch = receiver.recv().await.expect("live events");
            let done = batch.iter().any(&last);
            events.extend(batch.iter().cloned());
            if done {
                return;
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("no closing event; got {events:?}"));
    events
}

/// Why: this is the path every direct agent's session takes: the host
/// starts with the launch plan as its checkpoint, the runtime adopts it,
/// runs the handshake and the initial prompt, and serves viewers a
/// snapshot and then live events.
///
/// Specified: the initial prompt is the first turn and its reply is in an
/// attaching viewer's snapshot; a later prompt's events reach that viewer
/// live; every message is written (delivered) once the turn ends.
#[tokio::test(flavor = "multi_thread")]
async fn a_fresh_run_starts_its_protocol_and_serves_viewers() {
    let host = host(SH_AGENT, launch(Some("hello"))).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the initial turn to end", |status| {
        session(status) == SessionStatus::Idle
    })
    .await;
    let (snapshot, mut live, _, _) = handle.attach().expect("attach");
    let transcript = transcript_of(&snapshot);
    assert!(transcript.iter().any(|e| matches!(e, DirectAgentOutput::UserPrompt {
        synthetic: false,
        text, attachments, recordings, prompt_id: Some(id)
    } if text == "hello" && attachments.is_empty() && recordings.is_empty() && id.starts_with("initial-"))));
    assert_eq!(
        said(&transcript),
        "echo 2",
        "initialize 0, session/new 1, prompt 2"
    );

    handle
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "again".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect("prompt");
    let events = events_until(&mut live, |event| {
        matches!(event, DirectAgentOutput::TurnFinished { .. })
    })
    .await;
    assert_eq!(said(&events), "echo 3");
    assert!(handle.delivered(WAIT).await);
    handle.close();
    drop(host.dir);
}

/// An echo or a successful delivery from another agent can precede
/// the first checkpoint holding the prompt. An orderly stop in that
/// window saves it and leaves delivery to the next supervisor, once.
#[tokio::test(flavor = "current_thread")]
async fn an_orderly_stop_saves_the_last_prompt_from_either_sender() {
    for viewer in [true, false] {
        let host = host(SH_AGENT, launch(None)).await;
        let first = DirectAgentHandle::start(host.config.clone());
        until(&first, "the conversation to open", |status| {
            status.link == Link::Connected && session(status) == SessionStatus::Idle
        })
        .await;
        assert!(first.delivered(WAIT).await);
        let (_, mut live, seen, _) = first.attach().expect("attach");

        // On one thread with no await through the close, the host task
        // can't take the prompt for its ordinary write-ahead checkpoint.
        if viewer {
            first.viewer_input(seen, identified("last")).unwrap();
        } else {
            first.input(identified("last")).unwrap();
        }
        assert!(drain(&mut live).iter().any(|event| matches!(
            event, DirectAgentOutput::UserPrompt { prompt_id: Some(id), .. } if id == "last"
        )));
        let bytes = with_core(&first, |core| {
            assert!(core.needs_stop_checkpoint());
            assert_eq!(prompts_in_record(core), ["go"]);
            assert_eq!(core.intents[0].delivery, Delivery::Unassigned);
            core.intents[0].bytes.len() as u64
        });
        first.close_for_stop(Some(tokio::time::Instant::now() + WAIT));
        let closed = |status: &DirectStatus| matches!(status.link, Link::Closed { .. });
        until(&first, "the last save", closed).await;
        with_core(&first, |core| {
            assert!(!core.needs_stop_checkpoint());
            assert_eq!(core.intents[0].delivery, Delivery::Unassigned);
        });
        let before = agent_host_info(&host.config.socket).await;
        let second = DirectAgentHandle::start(RuntimeConfig {
            after_supervisor_start: true,
            ..host.config.clone()
        });
        until_core(&second, "the answer after adoption", |core| {
            said(&core.transcript_events()) == "echo 2"
        })
        .await;
        assert!(second.delivered(WAIT).await);
        second.close();
        until(&second, "the second runtime to close", closed).await;
        let after = agent_host_info(&host.config.socket).await;
        assert_eq!(after.input_written, before.input_accepted + bytes);
    }
}

/// Why: R-RRTQ6 and the plan's permission requirement: a permission
/// request must survive the supervisor going away and a new one adopting
/// the host, and the user's answer must still reach the agent's original
/// request.
///
/// Specified: after the first runtime is closed mid-request, a second
/// runtime adopting the same host reads Waiting with the request pending;
/// answering it reaches the agent, which reports the chosen option.
#[tokio::test(flavor = "multi_thread")]
async fn a_pending_permission_survives_readoption() {
    let host = host(SH_AGENT, launch(Some("please ask"))).await;
    let first = DirectAgentHandle::start(host.config.clone());
    until(&first, "the permission request", |status| {
        session(status) == SessionStatus::Waiting
    })
    .await;
    first.close();

    let second = DirectAgentHandle::start(host.config.clone());
    until(&second, "re-adoption", |status| {
        status.link == Link::Connected && session(status) == SessionStatus::Waiting
    })
    .await;
    let (snapshot, mut live, _, _) = second.attach().expect("attach");
    let DirectAgentOutput::Snapshot(state) = snapshot else {
        panic!("a snapshot");
    };
    assert_eq!(state.pending_permissions.len(), 1);
    let request = state.pending_permissions[0].clone();
    assert_eq!(request.title, "Run it");
    second
        .input(DirectAgentInput::RespondPermission {
            request_id: request.request_id,
            option_id: request.options[0].id.clone(),
        })
        .expect("answer");
    let events = events_until(&mut live, |event| {
        matches!(event, DirectAgentOutput::TurnFinished { .. })
    })
    .await;
    assert_eq!(said(&events), "chose yes");
    second.close();
    drop(host.dir);
}

/// Why: when the runtime loses its host and adopts it again, it rebuilds its
/// state from the stored checkpoint, and a request there can have the number
/// of another one that an earlier viewer still shows. That viewer's
/// attachment ends at the swap, but a slow or paused one can still send, and
/// its late Allow used to approve whatever had the number by then (R-HCKBW).
/// Its other input is no better founded, while a prompt from another agent
/// was never about a screen and must still arrive (R-D4659).
///
/// Specified: with a permission request pending, another client takes the
/// host over and the runtime adopts it again, with the request pending under
/// the same number. Over the earlier attachment's core, an Allow for it, a
/// prompt and a cancel are each refused as sent before the reconnect, and
/// the request is still pending. Another agent's prompt joins the queue, and
/// a take-back of it over the earlier core is accepted and does nothing. An
/// Allow over the new core reaches the agent, and the queued prompt follows.
#[tokio::test(flavor = "multi_thread")]
async fn input_from_before_a_readoption_is_refused_and_changes_nothing() {
    let host = host(SH_AGENT, launch(Some("please ask"))).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    let waiting = |status: &DirectStatus| {
        status.link == Link::Connected && session(status) == SessionStatus::Waiting
    };
    until(&handle, "the permission request", waiting).await;
    let state = |snapshot| match snapshot {
        DirectAgentOutput::Snapshot(state) => state,
        other => panic!("not a snapshot: {other:?}"),
    };
    let (snapshot, mut before, earlier, _) = handle.attach().expect("attach");
    let shown = state(snapshot).pending_permissions[0].clone();
    let takeover = AgentConnection::connect_with(&host.config.socket, ClientDeadlines::default())
        .await
        .expect("take the host over");
    drop(takeover);
    until_readopted(&mut before).await;
    until(&handle, "re-adoption", waiting).await;

    let (snapshot, _, now, _) = handle.attach().expect("attach again");
    assert_ne!(now, earlier, "the premise: another core");
    let pending = state(snapshot).pending_permissions;
    assert_eq!(
        pending
            .iter()
            .map(|request| &request.request_id)
            .collect::<Vec<_>>(),
        [&shown.request_id],
        "the premise: a request waits under the number the earlier viewer has"
    );
    let allow = || DirectAgentInput::RespondPermission {
        request_id: shown.request_id.clone(),
        option_id: shown.options[0].id.clone(),
    };
    let prompt = |text: &str| DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        synthetic: false,
        text: text.to_string(),
        attachments: Vec::new(),
        recordings: Vec::new(),
        prompt_id: format!("prompt-{text}"),
    };
    for input in [
        allow(),
        prompt("stale"),
        stop(1),
        stop_send("prompt-delivered", Some(IfWaiting::TakeBack)),
        stop_send("prompt-delivered", Some(IfWaiting::Turn(1))),
    ] {
        let refusal = handle
            .viewer_input(earlier, input.clone())
            .expect_err("input over the earlier core is refused");
        assert!(
            refusal.contains("session changed before your view"),
            "{input:?}: {refusal}"
        );
    }

    handle
        .input(prompt("delivered"))
        .expect("another agent's prompt has no attachment to judge");
    let queued = state(handle.attach().expect("attach").0).queued_prompts;
    assert_eq!(queued.len(), 1, "only the delivered prompt: {queued:?}");
    assert_eq!(queued[0].prompt_id, "prompt-delivered");
    assert_eq!(
        handle.viewer_input(
            earlier,
            stop_send(&queued[0].prompt_id, Some(IfWaiting::TakeBack))
        ),
        Err(SENT_BEFORE_READOPTION.into())
    );
    handle
        .viewer_input(earlier, take_back(&queued[0].prompt_id))
        .expect("a take-back is never refused");

    let (snapshot, mut live, now, _) = handle.attach().expect("attach");
    let unchanged = state(snapshot);
    assert_eq!(unchanged.pending_permissions, pending);
    assert_eq!(unchanged.queued_prompts, queued);
    handle.viewer_input(now, allow()).expect("the answer");
    let mut events = events_until(&mut live, |event| {
        matches!(event, DirectAgentOutput::TurnFinished { .. })
    })
    .await;
    if !said(&events).contains("echo") {
        events.extend(
            events_until(&mut live, |event| {
                matches!(event, DirectAgentOutput::TurnFinished { .. })
            })
            .await,
        );
    }
    let said = said(&events);
    assert!(said.starts_with("chose yes"), "{said}");
    assert!(said.contains("echo"), "the delivered prompt ran: {said}");
    handle.close();
    drop(host.dir);
}

/// Wait until the agent host at `socket` reports an `Info` that satisfies
/// `ready`, failing with `what` and the last `Info` after [`WAIT`]: the
/// readiness oracle for a host whose journal must hold something before a
/// runtime adopts it. Each probe is a fresh connection, which takes the
/// host over (R-K6QFQ); that is harmless only before a runtime holds it,
/// the one time these tests probe.
pub(crate) async fn until_host_info(
    socket: &std::path::Path,
    what: &str,
    ready: impl Fn(&Info) -> bool,
) {
    let deadline = tokio::time::Instant::now() + WAIT;
    let mut last = None;
    loop {
        if let Ok((connection, info)) =
            AgentConnection::connect_with(socket, ClientDeadlines::default()).await
        {
            drop(connection);
            if ready(&info) {
                return;
            }
            last = Some(info);
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "waiting for {what}; last info: {last:?}"
        );
        // sleep-ok: readiness polling of a host that publishes no change notification; bounded by WAIT above
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Why: a runtime adopting a host restores the stored checkpoint and must
/// then process the output journaled after it before anyone sees or drives
/// it (R-K32D7). It used to publish itself connected first: the session
/// read Idle while a permission request sat unread in the journal, a
/// viewer attaching then got a snapshot without the question, a prompt
/// could go to an agent that was waiting, and a `/clear` accepted then
/// cancelled the question once the replay reached it, which a clear must
/// never do (`CONTRACT/direct-agents.md`, R-QHC43).
///
/// Specified: a host whose stored checkpoint is an idle, open session and
/// whose journal after it holds a run of message chunks and then a
/// permission request (the premise, read from the host before adoption:
/// all of it journaled). The runtime's first Connected status already
/// reads Waiting; a `/clear` then is refused as waiting for a permission
/// answer, and a viewer attaching gets a snapshot with the request
/// pending. Both the request and the preceding reply remain undated,
/// since adoption time says nothing about when either arrived.
/// Only the first check can catch a runtime that publishes
/// before catching up, and on most runs rather than every one, since it
/// depends on when this task reads the status; the run of chunks before
/// the request widens that window. The `/clear` and attach checks pin the
/// state once caught up: a `/clear` racing the replay is ruled out by
/// input being refused while the runtime reads connecting.
#[tokio::test(flavor = "multi_thread")]
async fn a_permission_request_journaled_before_adoption_holds_from_the_first_connected_status() {
    let chunk = r#"{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"earlier"}}}}"#;
    let ask = r#"{"jsonrpc":"2.0","id":"ask-1","method":"session/request_permission","params":{"sessionId":"s1","toolCall":{"toolCallId":"t1","title":"Run it"},"options":[{"optionId":"yes","name":"Yes","kind":"allow_once"}]}}"#;
    let chunks = 500;
    // The agent then reads everything sent to it so no write ever blocks,
    // keeping its stdout open: a closed stdout reads as the agent ending.
    let script = format!(
        "i=0; while [ \"$i\" -lt {chunks} ]; do printf '%s\\n' '{chunk}'; i=$((i + 1)); done; \
         printf '%s\\n' '{ask}'; while IFS= read -r _; do :; done"
    );
    let journaled = (chunks * (chunk.len() + 1) + ask.len() + 1) as u64;
    let stored = checkpoint::encode(idle_with_history().checkpoint_body());
    let host = host(&script, stored).await;
    until_host_info(&host.config.socket, "the request to be journaled", |info| {
        info.end >= journaled
    })
    .await;

    let handle = DirectAgentHandle::start(host.config.clone());
    let mut status = handle.subscribe_status();
    let first = tokio::time::timeout(
        WAIT,
        status.wait_for(|status| status.link == Link::Connected),
    )
    .await
    .expect("the runtime connects")
    .expect("the runtime publishes its status")
    .clone();
    assert_eq!(
        session(&first),
        SessionStatus::Waiting,
        "the first connected status already holds the request: {first:?}"
    );

    let refused = handle
        .input(DirectAgentInput::NewConversation)
        .expect_err("a /clear waits for the answer");
    assert!(
        refused.contains("waiting for permission"),
        "{refused}; status: {:?}",
        handle.status()
    );
    let (snapshot, _live, _, _) = handle.attach().expect("attach");
    let DirectAgentOutput::Snapshot(state) = snapshot else {
        panic!("a snapshot");
    };
    assert_eq!(
        state
            .pending_permissions
            .iter()
            .map(|request| request.title.as_str())
            .collect::<Vec<_>>(),
        ["Run it"],
        "the request is still pending, not cancelled by the clear"
    );
    assert_eq!(state.pending_permissions[0].requested_at_ms, None);
    let replayed = "earlier".repeat(chunks);
    assert!(state.transcript.iter().any(|event| matches!(event,
        DirectAgentOutput::AssistantTextDelta { observed_at_ms: None, text, .. }
            if text == &replayed
    )));
    assert!(state.transcript.iter().any(|event| matches!(event,
        DirectAgentOutput::AssistantTextDelta { observed_at_ms: Some(4), text, .. }
            if text == "old reply"
    )));
    handle.close();
    drop(host.dir);
}

/// Why: an agent host reports its child reaped in `Info` before the
/// `Exited` record reaches its stream, after a bounded drain of what the
/// child left (agent host R-BEYC2, R-W8GJX). A runtime that judged itself
/// caught up by its offset alone took an agent that exited with no output
/// as caught up at once, published itself and began the protocol,
/// queueing `initialize` for a dead agent; had it gone out, the host would
/// have discarded it with a warning that a protocol message was not
/// delivered, about a message that should never have been sent (R-K32D7).
///
/// Specified: an agent that exits at once with no output, adopted only
/// once the host reports the exit with nothing journaled (the premise,
/// read from the host). The first status the runtime publishes with a
/// core already records the exit. Only the launch prompt is reported
/// undelivered. A runtime that publishes before the exit fails
/// the first check on most runs rather than every one: the exit record
/// follows the reap within the host's drain, so which status this task
/// reads first is a race. `Core::caught_up_with`'s own test pins the rule
/// itself.
#[tokio::test(flavor = "multi_thread")]
async fn an_agent_that_exited_with_no_output_is_not_sent_the_handshake() {
    let host = host("exit 0", launch(Some("hello"))).await;
    until_host_info(&host.config.socket, "the agent's exit", |info| {
        info.child_exit.is_some() && info.end == 0
    })
    .await;

    let handle = DirectAgentHandle::start(host.config.clone());
    let mut status = handle.subscribe_status();
    let first = tokio::time::timeout(WAIT, status.wait_for(|status| status.core.is_some()))
        .await
        .expect("the runtime publishes a core")
        .expect("the runtime publishes its status")
        .clone();
    assert!(
        first.core.as_ref().is_some_and(|core| core.exit.is_some()),
        "the first core published already holds the exit: {first:?}"
    );
    until(&handle, "the exit to be processed", |status| {
        status.link == Link::Connected
            && status.core.as_ref().is_some_and(|core| core.exit.is_some())
    })
    .await;
    let (snapshot, _live, _, _) = handle.attach().expect("an ended run stays viewable");
    let undelivered: Vec<String> = warnings(&transcript_of(&snapshot))
        .into_iter()
        .filter(|notice| notice.contains("not delivered"))
        .collect();
    assert_eq!(undelivered, ["A prompt was not delivered (\"hello\")."]);
    handle.close();
    drop(host.dir);
}

/// A tiny ACP agent in POSIX sh that floods its client: once its session
/// opens it writes 6000 requests the client answers "method not found",
/// reading nothing meanwhile, and then waits for a line on the FIFO `go` in
/// its working directory. Only then does it read its stdin: the first 6000
/// lines, whose request ids it counts, saying `answered <lines> distinct
/// <ids> twice <ids answered more than once>`.
const FLOOD_AGENT: &str = r##"
reply() { printf '{"jsonrpc":"2.0","id":%s,"result":%s}\n' "$1" "$2"; }
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*) reply "$id" '{"protocolVersion":1,"agentCapabilities":{}}' ;;
    *'"method":"session/new"'*)
      reply "$id" '{"sessionId":"s1"}'
      mkfifo go
      i=0
      while [ "$i" -lt 6000 ]; do
        printf '{"jsonrpc":"2.0","id":"r%s","method":"fs/read_text_file","params":{}}\n' "$i"
        i=$((i + 1))
      done
      read -r _ < go
      head -n 6000 | grep -o '"id":"r[0-9]*"' | sort | uniq -c | awk '
        { total += $1; if ($1 > 1) twice++ }
        END { printf "{\"jsonrpc\":\"2.0\",\"method\":\"session/update\",\"params\":{\"sessionId\":\"s1\",\"update\":{\"sessionUpdate\":\"agent_message_chunk\",\"content\":{\"type\":\"text\",\"text\":\"answered %d distinct %d twice %d\"}}}}\n", total, NR, twice + 0 }'
      ;;
  esac
done
"##;

/// Wait until the core `handle` serves satisfies `ready`, failing with
/// `what` after [`WAIT`]. Deferral is the core's own state, with no watch
/// of its own, so this polls it.
async fn until_core(handle: &DirectAgentHandle, what: &str, ready: impl Fn(&Core) -> bool) {
    let deadline = tokio::time::Instant::now() + WAIT;
    loop {
        let done = handle
            .shared
            .state
            .lock()
            .expect("direct agent state lock")
            .core
            .as_ref()
            .is_some_and(&ready);
        if done {
            return;
        }
        if tokio::time::Instant::now() >= deadline {
            // What the core holds says where a stalled deferral stopped:
            // still deferred or not, how much it has left to write, and the
            // last of what the transcript shows.
            let state = with_core(handle, |core| {
                let events = core.transcript_events();
                let tail = &events[events.len().saturating_sub(5)..];
                format!(
                    "deferred {}, unwritten {}, offset {}, last events {tail:?}",
                    core.deferred(),
                    core.intents.len(),
                    core.offset
                )
            });
            panic!(
                "waiting for {what}; status: {:?}; core: {state}",
                handle.status()
            );
        }
        // sleep-ok: readiness polling of core state that publishes no change notification; bounded by WAIT above
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Why: R-PS4ZX: an agent that writes requests faster than it reads its
/// stdin must not grow the unwritten replies past what a checkpoint may
/// hold, and the deferral that prevents it must end on its own once the
/// agent reads again, through the host's replay from a checkpoint (agent
/// host R-00SKY, R-7ZG3F), with every request answered exactly once and
/// without the re-adoption that would detach the session's viewers. It
/// also guards the drain's pace: while the output waits the host has no
/// more records to send, so an acknowledgement a checkpoint or an `Input`
/// took in passing once left the next message waiting for the checkpoint
/// timer, one message per interval, and this test timed out.
///
/// Specified: with the flood agent holding 6000 requests over a full stdin
/// pipe, the runtime defers the agent's output while never holding more
/// than `MAX_INTENTS` unwritten messages, and the checkpoint of the record
/// as it then stands decodes whole; once the agent reads, the
/// acknowledgements drain the record, the runtime reads on from where it
/// stopped, and the agent reports 6000 answers to 6000 distinct requests,
/// none twice; a viewer attached before the flood is still attached.
#[tokio::test(flavor = "multi_thread")]
async fn a_flooding_agent_is_read_again_once_it_reads_its_input() {
    let host = host(FLOOD_AGENT, launch(None)).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the session to open", |status| {
        status.link == Link::Connected && session(status) == SessionStatus::Idle
    })
    .await;
    let (_, mut live, _, _) = handle.attach().expect("attach");
    until_core(&handle, "the agent's output to be deferred", Core::deferred).await;

    // The checkpoint the runtime would store now, near the record's peak,
    // is one a later runtime reads (R-HADPJ). Built from the live core
    // under its lock, its dirty flag left as the task had it, so the task's
    // own checkpointing is unaffected.
    let (body, offset, unwritten) = with_core(&handle, |core| {
        let dirty = core.dirty;
        let body = core.checkpoint_body();
        core.dirty = dirty;
        (body, core.offset(), core.intents.len())
    });
    assert!(
        unwritten > MAX_INTENTS / 2 && unwritten <= MAX_INTENTS,
        "premise: deferred near the bound, {unwritten} unwritten"
    );
    let restored = from_checkpoint(body, offset);
    assert_eq!(
        restored.intents.len(),
        unwritten,
        "the deferred record's checkpoint decodes whole"
    );

    // The agent waits on its FIFO. A non-blocking open for writing fails
    // with ENXIO until a reader has it open, and the agent's `read < go`
    // counts as one while it blocks in its own open, so a successful open
    // is the proof that the agent is still there to read. Polling it keeps
    // the wait bounded by WAIT with no thread left blocked on a FIFO nobody
    // will open.
    let go = host.dir.path().join("go");
    assert!(
        std::os::unix::fs::FileTypeExt::is_fifo(
            &std::fs::metadata(&go)
                .expect("premise: the agent made its FIFO")
                .file_type()
        ),
        "premise: `go` is the agent's FIFO"
    );
    let deadline = tokio::time::Instant::now() + WAIT;
    let mut fifo = loop {
        match std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&go)
        {
            Ok(fifo) => break fifo,
            Err(error) if error.raw_os_error() == Some(libc::ENXIO) => {}
            Err(error) => panic!("opening the agent's FIFO: {error}"),
        }
        if tokio::time::Instant::now() >= deadline {
            panic!(
                "no reader ever opened the agent's FIFO; status: {:?}",
                handle.status()
            );
        }
        // sleep-ok: polling a FIFO for a reader, which signals nothing; bounded by WAIT above
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    std::io::Write::write_all(&mut fifo, b"go\n").expect("let the agent read");
    drop(fifo);
    until_core(&handle, "the agent's count", |core| {
        said(&core.transcript_events()).starts_with("answered")
    })
    .await;
    let count = with_core(&handle, |core| said(&core.transcript_events()));
    assert_eq!(count, "answered 6000 distinct 6000 twice 0");
    assert!(!with_core(&handle, |core| core.deferred()));
    assert!(
        !viewer_ended(&mut live),
        "the core was kept, not adopted again"
    );
    handle.close();
    drop(host.dir);
}

/// Why: R-9K9QQ: the socket directory is checked before every contact with
/// an agent host. Reading deferred output again opens a new connection
/// outside the reconnect loop that makes that check, and it once connected
/// unchecked, so a folder another local user could reach was contacted
/// anyway. The refusal must leave the session coming back the ordinary way,
/// by an adoption from the checkpoint stored before the refusal.
///
/// Specified: with the flood agent's output deferred and its socket folder
/// set to mode 0755, letting the agent read ends the old connection with the
/// link unavailable, saying the socket directory is refused, and with no
/// count reported; once the folder is back at 0700 the runtime adopts the
/// host again and the agent reports 6000 answers to 6000 distinct requests,
/// none twice.
#[tokio::test(flavor = "multi_thread")]
async fn reading_deferred_output_again_checks_the_socket_folder_first() {
    use std::os::unix::fs::PermissionsExt as _;

    let host = host(FLOOD_AGENT, launch(None)).await;
    let folder = host
        .config
        .socket
        .parent()
        .expect("premise: the socket is in a folder")
        .to_path_buf();
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the session to open", |status| {
        status.link == Link::Connected && session(status) == SessionStatus::Idle
    })
    .await;
    until_core(&handle, "the agent's output to be deferred", Core::deferred).await;

    // Loosened while the old connection is still serving, which only the
    // new connection's check can notice: the old one is already open.
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755))
        .expect("loosen the socket folder");
    let go = host.dir.path().join("go");
    let deadline = tokio::time::Instant::now() + WAIT;
    let mut fifo = loop {
        match std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&go)
        {
            Ok(fifo) => break fifo,
            Err(error) if error.raw_os_error() == Some(libc::ENXIO) => {}
            Err(error) => panic!("opening the agent's FIFO: {error}"),
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "no reader ever opened the agent's FIFO; status: {:?}",
            handle.status()
        );
        // sleep-ok: polling a FIFO for a reader, which signals nothing; bounded by WAIT above
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    std::io::Write::write_all(&mut fifo, b"go\n").expect("let the agent read");
    drop(fifo);
    until(&handle, "the refused reconnect", |status| {
        matches!(
            &status.link,
            Link::Unavailable { reason, stopped: None, .. }
                if reason.contains("socket directory is refused")
        )
    })
    .await;
    assert!(
        !said(&with_core(&handle, |core| core.transcript_events())).starts_with("answered"),
        "nothing was read on a connection the check refused"
    );

    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700))
        .expect("make the socket folder private again");
    until_core(&handle, "the agent's count", |core| {
        said(&core.transcript_events()).starts_with("answered")
    })
    .await;
    let count = with_core(&handle, |core| said(&core.transcript_events()));
    assert_eq!(count, "answered 6000 distinct 6000 twice 0");
    handle.close();
    drop(host.dir);
}

/// Leave the runtime at the start of replay. Withhold the tail so
/// the caller can stop it before the new core can go live.
async fn start_stop_test_replay(
    listener: &tokio::net::UnixListener,
    info: &Info,
    blob: Vec<u8>,
) -> (tokio::net::UnixStream, Vec<u8>) {
    use agent_host::protocol::{ClientMessage, HostMessage, encode_host};
    use tokio::io::AsyncWriteExt as _;

    let (mut stream, _) = tokio::time::timeout(WAIT, listener.accept())
        .await
        .unwrap()
        .unwrap();
    let mut buf = vec![];
    loop {
        let reply = match read_client_frame(&mut stream, &mut buf).await.unwrap() {
            ClientMessage::Hello { .. } => HostMessage::Welcome { version: 1 },
            ClientMessage::Info => HostMessage::InfoReply(info.clone()),
            ClientMessage::Read(0) => break,
            other => panic!("unexpected request {other:?}"),
        };
        stream.write_all(&encode_host(&reply)).await.unwrap();
    }
    let record = HostMessage::CheckpointRecord {
        seq: 1,
        offset: 0,
        blob,
    };
    stream.write_all(&encode_host(&record)).await.unwrap();
    (stream, buf)
}

/// Another agent has no local copy to return. If the supervisor
/// stops between connections or during replay, the new checkpoint
/// must include the recovered prompt and the replayed tail. Sending
/// the prompt or checkpointing the displaced core would be wrong.
#[tokio::test(flavor = "current_thread")]
async fn an_orderly_stop_saves_unsaved_prompts_across_a_lost_connection() {
    use agent_host::protocol::{ClientMessage, HostMessage, encode_host};
    use tokio::io::AsyncWriteExt as _;

    for during_replay in [false, true] {
        let dir = farhelm_teststate::tempdir().expect("state directory");
        let socket = crate::hosts::dir::ensure_agents_dir(dir.path())
            .unwrap()
            .join(crate::hosts::HostName::random().unwrap().to_string());
        let listener = tokio::net::UnixListener::bind(&socket).unwrap();
        let config = config_at(socket, KnownRun::default());
        let mut info = Info {
            host_pid: std::process::id(),
            child_pid: std::process::id(),
            tag: config.tag.encode().unwrap(),
            ..adoption_info(0, None)
        };
        let handle = DirectAgentHandle::start(config);
        let initial = launch(None);
        let (mut stream, mut buf) = start_stop_test_replay(&listener, &info, initial.clone()).await;
        assert!(matches!(
            read_client_frame(&mut stream, &mut buf).await,
            Some(ClientMessage::Checkpoint { offset: 0, .. })
        ));
        assert_eq!(handle.status().link, Link::Connected);
        handle.input(identified("lost")).unwrap();
        assert!(with_core(&handle, |core| core.needs_stop_checkpoint()));
        // The task is awaiting the handshake's save. Consume the
        // input wake here or it can skip the reconnect delay before
        // the test gets to close the runtime between attempts.
        tokio::time::timeout(WAIT, handle.shared.wake.notified())
            .await
            .expect("the prompt woke the runtime");
        // Lose the link before accepting even the handshake's save.
        drop(stream);
        until(&handle, "the lost connection", |status| {
            matches!(status.link, Link::Unavailable { stopped: None, .. })
        })
        .await;
        let stop = || handle.close_for_stop(Some(tokio::time::Instant::now() + WAIT));
        if !during_replay {
            stop();
        }
        info.end = 1;
        let (mut stream, mut buf) = start_stop_test_replay(&listener, &info, initial).await;
        if during_replay {
            assert_eq!(handle.status().link, Link::Connecting);
            stop();
        }
        let tail = HostMessage::Output {
            offset: 0,
            stream: Stream::Stderr,
            data: b"x".to_vec(),
        };
        stream.write_all(&encode_host(&tail)).await.unwrap();
        let Some(ClientMessage::Checkpoint { offset: 1, blob }) =
            read_client_frame(&mut stream, &mut buf).await
        else {
            panic!("expected a final checkpoint after replay");
        };
        let saved = checkpoint::decode(&blob).unwrap();
        assert_eq!(
            saved.record.get("lost").unwrap().state,
            PromptState::Undelivered
        );
        assert_eq!(saved.undelivered.0.len(), 1);
        let loss = &saved.undelivered.0[0];
        assert_eq!(loss.prompt_id, "lost");
        assert_eq!(loss.text.as_deref(), Some("go"));
        assert!(!loss.uncertain);
        let accepted = HostMessage::CheckpointAccepted { seq: 2, offset: 1 };
        stream.write_all(&encode_host(&accepted)).await.unwrap();
        until(&handle, "release of the host", |status| {
            matches!(status.link, Link::Closed { .. })
        })
        .await;
        assert!(read_client_frame(&mut stream, &mut buf).await.is_none());
    }
}

/// Output arriving during a checkpoint can be the first place the
/// runtime notices a close. Even then an earlier checkpoint can't
/// cover input received since, and the last checkpoint must ignore
/// further output. A host that never answers gets only the time left
/// on the supervisor's deadline.
#[tokio::test(flavor = "current_thread")]
async fn an_orderly_stop_saves_through_output_within_its_deadline() {
    use agent_host::protocol::{ClientMessage, HostMessage, encode_host};
    use tokio::io::AsyncWriteExt as _;

    for answers in [true, false] {
        let dir = farhelm_teststate::tempdir().expect("state directory");
        let socket = crate::hosts::dir::ensure_agents_dir(dir.path())
            .unwrap()
            .join(crate::hosts::HostName::random().unwrap().to_string());
        let listener = tokio::net::UnixListener::bind(&socket).unwrap();
        let mut config = config_at(socket, KnownRun::default());
        config.deadlines.reply = WAIT * 2;
        let info = Info {
            host_pid: std::process::id(),
            child_pid: std::process::id(),
            tag: config.tag.encode().unwrap(),
            ..adoption_info(0, None)
        };
        let handle = DirectAgentHandle::start(config);
        let (mut stream, mut buf) = start_stop_test_replay(&listener, &info, launch(None)).await;
        // Hold back the acceptance of the handshake's checkpoint.
        // Nothing else can go out until the host has answered.
        assert!(matches!(
            read_client_frame(&mut stream, &mut buf).await,
            Some(ClientMessage::Checkpoint { offset: 0, .. })
        ));
        assert_eq!(handle.status().link, Link::Connected);
        handle.input(identified("waiting")).unwrap();
        assert!(with_core(&handle, |core| core.needs_stop_checkpoint()));
        let deadline = tokio::time::Instant::now() + WAIT / 2;
        handle.close_for_stop(Some(deadline));
        let output = |offset| {
            encode_host(&HostMessage::Output {
                offset,
                stream: Stream::Stderr,
                data: b"x".to_vec(),
            })
        };
        let accepted = |seq| encode_host(&HostMessage::CheckpointAccepted { seq, offset: 0 });
        stream.write_all(&output(0)).await.unwrap();
        stream.write_all(&accepted(2)).await.unwrap();
        let Some(ClientMessage::Checkpoint { offset: 0, blob }) =
            read_client_frame(&mut stream, &mut buf).await
        else {
            panic!("expected a final save before any input");
        };
        assert!(
            checkpoint::decode(&blob)
                .unwrap()
                .record
                .get("waiting")
                .is_some()
        );
        if answers {
            stream.write_all(&output(1)).await.unwrap();
            stream.write_all(&accepted(3)).await.unwrap();
        } else {
            // The encoder runs on a blocking thread. Only jump time
            // after it finished and the request reached this socket.
            tokio::time::pause();
        }
        until(&handle, "release of the host", |status| {
            matches!(status.link, Link::Closed { .. })
        })
        .await;
        if !answers {
            assert!(tokio::time::Instant::now() >= deadline);
        }
        with_core(&handle, |core| {
            assert_eq!(core.offset(), 0);
            assert_eq!(core.needs_stop_checkpoint(), !answers);
        });
        assert!(read_client_frame(&mut stream, &mut buf).await.is_none());
    }
}

/// Record what the host actually sees. The permission receipt must still
/// be outstanding when the save arrives. The first input must match the
/// bytes at the assigned position in that save, even after adoption.
async fn saved_permission_write(
    handle: &DirectAgentHandle,
    mut receipt: Option<tokio::sync::oneshot::Receiver<()>>,
    request: [u8; 16],
) -> serde_json::Value {
    use agent_host::protocol::ClientMessage;
    let dir = farhelm_teststate::tempdir().unwrap();
    let socket = crate::hosts::dir::ensure_agents_dir(dir.path())
        .unwrap()
        .join(crate::hosts::HostName::random().unwrap().to_string());
    let listener = tokio::net::UnixListener::bind(&socket).unwrap();
    let host = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut saved = None;
        let mut written = None;
        observe_silent_host(stream, vec![], |message| match message {
            ClientMessage::Checkpoint { blob, .. } => {
                let checkpoint = checkpoint::decode(blob).unwrap();
                assert_eq!(
                    checkpoint.permission_history.unwrap().last_request,
                    Some(request)
                );
                // Codex acknowledged the staged choice before this turn.
                // ACP acknowledges the change with this very write.
                if let Some(receipt) = &mut receipt {
                    assert!(matches!(
                        receipt.try_recv(),
                        Err(tokio::sync::oneshot::error::TryRecvError::Empty)
                    ));
                }
                let [intent] = checkpoint.intents.as_slice() else {
                    panic!("expected just the native write")
                };
                assert_eq!(intent.start, Some(0));
                saved = Some(intent.bytes.clone());
            }
            ClientMessage::Input(bytes) => {
                assert_eq!(saved.as_ref(), Some(bytes));
                if let Some(receipt) = &mut receipt {
                    receipt.try_recv().expect("save acknowledged");
                }
                assert!(
                    written
                        .replace(serde_json::from_slice(bytes).unwrap())
                        .is_none()
                );
            }
            _ => {}
        })
        .await;
        written.expect("the host received input")
    });
    let (mut connection, info) = AgentConnection::connect_with(&socket, ClientDeadlines::default())
        .await
        .unwrap();
    let mut seq = info.checkpoint_seq;
    assert!(matches!(
        flush(&handle.shared, &mut connection, &mut seq).await,
        Ok(Flushed::Done)
    ));
    drop(connection);
    tokio::time::timeout(WAIT, host).await.unwrap().unwrap()
}

/// A saved choice belongs to its viewer. The host needs another
/// checkpoint covering the turn itself, even after acknowledging the
/// stage. A remote sender or takeover must instead expire it visibly.
#[farhelm_testtrace::test]
async fn codex_permission_write_requires_the_current_viewer_and_save() {
    use farhelm_proto::direct_agent::permissions::PermissionTarget;
    use serde_json::json;
    for sender in ["viewer", "remote", "replacement", "adoption"] {
        let mut core = guarded_codex_core();
        core.begin(1);
        for (id, result) in [
            (1, json!({"codexHome":"/codex"})),
            (
                2,
                json!({"providerId":"openai","required":false,"status":null,"error":null}),
            ),
            (3, json!({"data":[],"nextCursor":null})),
            (4, json!({"requirements":null})),
            (
                5,
                json!({"config":{"model_provider":"openai","developer_instructions":null},"layers":[]}),
            ),
            (
                6,
                json!({"thread":{"id":"root","cwd":core.plan.cwd,"modelProvider":"openai","parentThreadId":null,"ephemeral":false,"source":"appServer"},
                "model":"example","reasoningEffort":null,"modelProvider":"openai","cwd":core.plan.cwd,
                "approvalPolicy":"on-request","approvalsReviewer":"auto_review",
                "sandbox":{"type":"workspaceWrite","networkAccess":false,"excludeTmpdirEnvVar":false,"excludeSlashTmp":false,"writableRoots":[]}}),
            ),
        ] {
            stdout(
                &mut core,
                &agent_line(json!({"id":id,"result":result})),
                id + 1,
            );
        }
        // Attach only after the host has saved the new root. This
        // checkpoint cannot cover either the stage or the prompt.
        let opening = core.input_mark();
        all_written(&mut core);
        core.run_id = Some(FailedRun::Id([2; 16]));
        let handle = serving(core);
        // The real acknowledgment also withdraws the previous capture.
        // Until then the host must not see any input for this new root.
        assert!(
            accept_checkpoint(&handle.shared, opening, None)
                .await
                .is_ok()
        );
        let (_, _, seen, _) = handle.attach().unwrap();
        let binding = with_core(&handle, |core| core.live_offer().unwrap().binding.unwrap());
        let mut receipt = handle
            .change_permission(
                seen,
                PermissionChange {
                    request: [3; 16],
                    binding,
                    target: PermissionTarget::Choose("dangerFullAccess".into()),
                },
            )
            .unwrap();
        with_core(&handle, |core| {
            assert!(core.intents.is_empty());
            core.recorded_through(core.input_mark());
        });
        receipt.try_recv().unwrap();
        // A durable stage does not survive loss of its attachment.
        // Rebuilding after dispatch instead has a specific RPC to follow.
        if sender == "adoption" {
            let core = with_core(&handle, |core| {
                restored_codex_core(core.checkpoint_body(), core.offset())
            });
            assert!(core.live_offer().unwrap().pending.is_none());
            let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
                unreachable!()
            };
            assert!(snapshot.transcript.iter().any(|event|matches!(event,DirectAgentOutput::Notice{text,..} if text.contains("expired"))));
            continue;
        }
        if sender == "viewer" {
            handle.viewer_input(seen, identified("local")).unwrap();
            with_core(&handle, |core| {
                let restored = restored_codex_core(core.checkpoint_body(), core.offset());
                let pending = restored.live_offer().unwrap().pending.unwrap();
                assert!(pending.dispatched);
                assert_eq!(pending.request, [3; 16]);
            });
            let start = saved_permission_write(&handle, None, [3; 16]).await;
            assert_eq!(start["method"], "turn/start");
            assert_eq!(start["params"]["sandboxPolicy"]["type"], "dangerFullAccess");
            continue;
        }
        if sender == "remote" {
            assert!(handle.input(identified("remote")).is_err());
        } else {
            assert!(handle.attach().is_err());
        }
        with_core(&handle, |core| {
            assert!(core.intents.is_empty());
            core.recorded_through(core.input_mark());
        });
        let (DirectAgentOutput::Snapshot(snapshot), _, next, _) = handle.attach().unwrap() else {
            unreachable!()
        };
        assert!(snapshot.transcript.iter().any(
            |event| matches!(event,DirectAgentOutput::Notice{text,..} if text.contains("expired"))
        ));
        handle.viewer_input(next, identified("different")).unwrap();
        let start = saved_permission_write(&handle, None, [3; 16]).await;
        assert!(start["params"].get("sandboxPolicy").is_none());
    }
}

/// A real ACP offer belongs to the attachment that read it. Only the
/// replacement's choice can reach the host, as a saved native request.
#[farhelm_testtrace::test]
async fn acp_permission_write_requires_the_current_viewer_and_save() {
    use farhelm_proto::direct_agent::permissions::PermissionTarget;
    use serde_json::json;
    let mut core = core();
    core.begin(1);
    stdout(
        &mut core,
        &agent_line(
            json!({"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1,"agentCapabilities":{}}}),
        ),
        2,
    );
    stdout(
        &mut core,
        &agent_line(
            json!({"jsonrpc":"2.0","id":1,"result":{"sessionId":"s1","configOptions":[{
                "id":"mode","name":"Mode","type":"select","currentValue":"default",
                "options":[{"value":"default","name":"Default"},{"value":"plan","name":"Plan"}]
            }]}}),
        ),
        3,
    );
    all_written(&mut core);
    core.run_id = Some(FailedRun::Id([2; 16]));
    let handle = serving(core);
    let (_, _, old, _) = handle.attach().unwrap();
    let mut change = PermissionChange {
        request: [3; 16],
        binding: with_core(&handle, |core| core.live_offer().unwrap().binding.unwrap()),
        target: PermissionTarget::Choose("plan".into()),
    };
    let (_, _, seen, _) = handle.attach().unwrap();
    assert!(handle.change_permission(old, change.clone()).is_err());
    assert!(handle.change_permission(seen, change.clone()).is_err());
    change.binding = with_core(&handle, |core| core.live_offer().unwrap().binding.unwrap());
    let receipt = handle.change_permission(seen, change).unwrap();
    let write = saved_permission_write(&handle, Some(receipt), [3; 16]).await;
    // Even after the receipt, the native reply is outstanding. A
    // remote prompt must not bypass the editor's wait or enter the queue.
    assert!(handle.input(identified("remote")).is_err());
    assert!(handle.viewer_input(seen, identified("local")).is_err());
    assert_eq!(write["method"], "session/set_config_option");
    assert_eq!(
        write["params"],
        json!({"sessionId":"s1","configId":"mode","value":"plan"})
    );
}

/// Serve one connection as an agent host whose agent runs and says nothing:
/// the welcome, `launch(None)`'s checkpoint, and an acceptance for whatever
/// the runtime sends. It returns when the client hangs up, and a test ends
/// the connection from the host's side by aborting it.
///
/// A stand-in and not a real host, because the test that uses it runs on
/// paused time, which would jump over every wait for another process.
async fn serve_as_silent_host(stream: tokio::net::UnixStream, tag: Vec<u8>) {
    observe_silent_host(stream, tag, |_| {}).await;
}

/// Observe the actual frames before acknowledging them so tests can
/// distinguish a queued save from one accepted by the host.
async fn observe_silent_host(
    mut stream: tokio::net::UnixStream,
    tag: Vec<u8>,
    mut observe: impl FnMut(&agent_host::protocol::ClientMessage),
) {
    use agent_host::protocol::{
        ClientMessage, HostMessage, InputOutcome, MAX_FRAME, StdinState, decode_client,
        encode_host, split_frame,
    };
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    let (mut seq, mut input) = (1, 0);
    let mut buf = Vec::new();
    loop {
        let Some(frame) = split_frame(&buf, MAX_FRAME).expect("a well-formed frame") else {
            match stream.read_buf(&mut buf).await {
                Ok(0) | Err(_) => return,
                Ok(_) => continue,
            }
        };
        let consumed = frame.consumed;
        let message = decode_client(frame, 1).expect("a well-formed message");
        buf.drain(..consumed);
        observe(&message);
        let reply = match message {
            ClientMessage::Hello { .. } => HostMessage::Welcome { version: 1 },
            ClientMessage::Info => HostMessage::InfoReply(Info {
                host_pid: std::process::id(),
                // This process stands in for the agent: adoption pins a
                // child it can read, and nothing here ends it.
                child_pid: std::process::id(),
                child_exit: None,
                checkpoint_seq: seq,
                checkpoint_offset: 0,
                tail_start: 0,
                end: 0,
                input_accepted: input,
                input_written: input,
                stdin: StdinState::Open,
                tag: tag.clone(),
            }),
            ClientMessage::Read(_) => HostMessage::CheckpointRecord {
                seq,
                offset: 0,
                blob: launch(None),
            },
            ClientMessage::Checkpoint { offset, .. } => {
                seq += 1;
                HostMessage::CheckpointAccepted { seq, offset }
            }
            ClientMessage::Input(bytes) => {
                input += bytes.len() as u64;
                HostMessage::InputAck {
                    end: input,
                    outcome: InputOutcome::Written,
                }
            }
            ClientMessage::Shutdown => return,
        };
        if stream.write_all(&encode_host(&reply)).await.is_err() {
            return;
        }
    }
}

/// Force a local refusal in the real client by making a message larger
/// than the driver can produce. The next flush must send the successor
/// at the same position, without reconnecting or retrying the bad input.
#[farhelm_testtrace::test]
async fn flush_settles_a_locally_refused_prompt() {
    let dir = farhelm_teststate::tempdir().expect("state directory");
    let socket = crate::hosts::dir::ensure_agents_dir(dir.path())
        .expect("the agent socket directory")
        .join(crate::hosts::HostName::random().unwrap().to_string());
    let listener = tokio::net::UnixListener::bind(&socket).expect("bind the stand-in");
    let host = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("accept the client");
        serve_as_silent_host(stream, vec![]).await;
    });
    let (mut connection, info) = AgentConnection::connect_with(&socket, ClientDeadlines::default())
        .await
        .expect("the host's welcome and Info");
    assert!(connection.may_send_input());
    assert_eq!(connection.next_input_position(), 0);
    let mut seq = info.checkpoint_seq;
    let mut core = ready_core();
    all_written(&mut core);
    core.on_input(identified("refused"), 4).unwrap();
    core.on_input(identified("next"), 5).unwrap();
    assert_eq!(core.intents.len(), 2);
    core.intents[0]
        .bytes
        .resize(agent_host::protocol::MAX_INPUT + 1, b'x');
    let next_len = core.intents[1].bytes.len() as u64;
    let handle = serving(core);
    assert!(matches!(
        flush(&handle.shared, &mut connection, &mut seq).await,
        Ok(Flushed::Refused)
    ));
    assert_eq!(connection.next_input_position(), 0);
    with_core(&handle, |core| {
        assert_eq!(
            core.record.get("refused").unwrap().state,
            PromptState::Undelivered
        );
        assert_eq!(core.intents.len(), 1);
        assert_eq!(core.intents[0].prompt_id.as_deref(), Some("next"));
        assert_eq!(core.intents[0].delivery, Delivery::Unassigned);
    });
    assert!(matches!(
        flush(&handle.shared, &mut connection, &mut seq).await,
        Ok(Flushed::Done)
    ));
    assert_eq!(connection.next_input_position(), next_len);
    let mut feed = Feed::new(&handle.shared, seq);
    let info = connection
        .info(&mut |event| feed.take(event))
        .await
        .expect("host still available");
    assert!(feed.finish().is_ok());
    assert_eq!(info.input_written, next_len);
    assert!(with_core(&handle, |core| core.delivered()));
    drop(connection);
    tokio::time::timeout(WAIT, host)
        .await
        .expect("stand-in saw disconnect")
        .expect("stand-in served both flushes");
}

/// Why: the delay between attempts to reach an agent's host doubled at every
/// lost connection and never came back down, so a session that had lost a
/// few over days read Unknown and refused messages for up to ten seconds at
/// every tiny interruption. Coming back down at every adoption would be
/// wrong too: a host that fails right after each one must still be backed
/// off from.
///
/// Specified: with a host that is adopted and then hangs up at once, four
/// times, the attempts come 200, 400, 800 and 1600 ms after the hang-ups. A
/// connection that lasts ten seconds, the longest delay, is followed by an
/// attempt after 200 ms again, and a quick failure after that by one after
/// 400 ms.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_connection_that_lasted_brings_the_reconnect_delay_back_to_its_start() {
    let dir = farhelm_teststate::tempdir().expect("state directory");
    let socket = crate::hosts::dir::ensure_agents_dir(dir.path())
        .expect("the agent socket directory")
        .join(crate::hosts::HostName::random().unwrap().to_string());
    let listener = tokio::net::UnixListener::bind(&socket).expect("bind the stand-in");
    let tag = HostTag {
        session_id: "session-1".to_string(),
        created_ns: crate::hosts::tag::creation_stamp(),
        role: HostRole::Agent {
            generation: 1,
            agent_instance: None,
        },
    };
    let handle = DirectAgentHandle::start(RuntimeConfig {
        socket,
        tag: tag.clone(),
        kind: AgentKind::AntigravityAcp,
        deadlines: ClientDeadlines::default(),
        after_supervisor_start: false,
        checkpoint_interval: CHECKPOINT_INTERVAL,
        wire_tap: None,
        adoption_gate: None,
        capture: None,
        known: KnownRun::default(),
    });

    let ms = Duration::from_millis;
    let lasting = RECONNECT_MAX;
    // How long each connection is held once adopted, and the delay before
    // the next one.
    let connections = [
        (ms(0), ms(200)),
        (ms(0), ms(400)),
        (ms(0), ms(800)),
        (ms(0), ms(1600)),
        (lasting, ms(200)),
        (ms(0), ms(400)),
    ];
    let accept = async || listener.accept().await.expect("the runtime connects").0;
    let mut stream = accept().await;
    for (index, (held, delay)) in connections.into_iter().enumerate() {
        let host = tokio::spawn(serve_as_silent_host(stream, tag.encode().expect("a tag")));
        until(&handle, "the stand-in's adoption", |status| {
            status.link == Link::Connected
        })
        .await;
        // sleep-ok: how long the connection lasts is what the delay depends on; the clock is paused
        tokio::time::sleep(held).await;
        assert_eq!(
            handle.status().link,
            Link::Connected,
            "premise: connection {index} is still served"
        );
        host.abort();
        let _ = host.await;
        let hung_up = tokio::time::Instant::now();
        stream = accept().await;
        let waited = hung_up.elapsed();
        assert!(
            (delay..delay + ms(50)).contains(&waited),
            "after connection {index}: {waited:?}, expected {delay:?}"
        );
    }
    handle.close();
}

// ---- Golden checkpoint adoption (R-AE47K) ----------------------------------------------
//
// Each format's golden blobs are adopted by a real runtime against a real
// agent host. All formats share four states (`initial`,
// `restart-carried`, `mid-turn`, `restart-plan`), so one helper per state
// adopts that state's blob and checks what it must show, whichever
// format's file it came from. The clear fixtures start with format 2.

/// Format `format`'s checked-in golden blob `name`. Read only: the goldens
/// are never regenerated (R-AE47K).
fn golden_blob(format: u16, name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/direct-agent-checkpoint")
            .join(format!("v{format}"))
            .join(format!("{name}.blob")),
    )
    .expect("golden blob")
}

/// Send `text` as a prompt and collect `live` events until a turn ends,
/// asserting that the turn was this prompt's and that the agent answered
/// it. A prompt is only sent once the session can take it, so this is
/// what proves a restored setup finished; Idle alone does not, since a
/// clear reads Idle throughout.
async fn prompt_answered(
    handle: &DirectAgentHandle,
    live: &mut broadcast::Receiver<DirectEventBatch>,
    text: &str,
) -> Vec<DirectAgentOutput> {
    handle
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: text.to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "after-adoption".to_string(),
        })
        .expect("prompt");
    let events = events_until(live, |event| {
        matches!(event, DirectAgentOutput::TurnFinished { .. })
    })
    .await;
    assert!(
        events.contains(&DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: text.to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: Some("after-adoption".to_string()),
        }),
        "the turn that ended is {text:?}'s: {events:?}"
    );
    assert!(said(&events).starts_with("echo "), "{events:?}");
    events
}

/// Adopt a golden `initial` blob, a launch's own first checkpoint: the
/// runtime runs its launch plan, continuing conversation `conv-1` by
/// `session/load` and sending the initial prompt, and settles Idle in that
/// conversation with that prompt in the transcript.
async fn adopts_golden_initial(blob: Vec<u8>) {
    let initial = host(SH_AGENT, blob).await;
    let handle = DirectAgentHandle::start(initial.config.clone());
    until(&handle, "the golden plan's first turn", |status| {
        session(status) == SessionStatus::Idle
    })
    .await;
    let (snapshot, _, _, _) = handle.attach().expect("attach");
    let transcript = transcript_of(&snapshot);
    assert!(transcript.iter().any(|e| matches!(e, DirectAgentOutput::UserPrompt {
        synthetic: false,
        text, attachments, recordings, prompt_id: Some(id)
    } if text == "fix the build" && attachments.is_empty() && recordings.is_empty() && id.starts_with("initial-"))));
    assert_eq!(
        handle
            .status()
            .core
            .and_then(|core| core.conversation)
            .as_deref(),
        Some("conv-1")
    );
    handle.close();
    drop(initial.dir);
}

/// Adopt a golden `restart-carried` blob, the initial checkpoint of a
/// launch that names conversation `conv-1`, carries an earlier run's
/// transcript and is not marked a Restart, under an agent that offers
/// `session/load` and refuses it: the runtime runs the launch plan and
/// fails as a named start (not with a Restart's wording), and the carried
/// prompt, reply and exit, set aside while the load ran, are shown again.
/// An agent that loads the conversation would replace that transcript
/// with its own replay, leaving nothing of the fixture's own to check.
async fn adopts_golden_restart_carried(blob: Vec<u8>) {
    let carried = host(
        r#"while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*) printf '{"jsonrpc":"2.0","id":%s,"result":{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}}\n' "$id" ;;
    *'"method":"session/load"'*) printf '{"jsonrpc":"2.0","id":%s,"error":{"code":-32000,"message":"no such conversation"}}\n' "$id" ;;
  esac
done"#,
        blob,
    )
    .await;
    let handle = DirectAgentHandle::start(carried.config.clone());
    until(&handle, "the golden carried launch to fail", |status| {
        matches!(session(status), SessionStatus::Error { .. })
    })
    .await;
    let SessionStatus::Error { detail, .. } = session(&handle.status()) else {
        panic!("the golden carried launch failed: {:?}", handle.status());
    };
    assert!(
        detail.starts_with("Could not continue conversation conv-1:"),
        "{detail}"
    );
    let (snapshot, _, _, _) = handle.attach().expect("attach");
    let transcript = transcript_of(&snapshot);
    assert!(
        transcript.contains(&DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "earlier prompt".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        }),
        "{transcript:?}"
    );
    assert!(
        said(&transcript).contains("earlier reply"),
        "{transcript:?}"
    );
    assert!(
        transcript.contains(&DirectAgentOutput::Exited {
            code: Some(0),
            signal: None,
        }),
        "{transcript:?}"
    );
    handle.close();
    drop(carried.dir);
}

/// Adopt a golden `mid-turn` blob under an agent that reads and never
/// answers: the runtime takes over the turn with its pending permission
/// request (Waiting) and the turn's transcript. Only from format 9 on can
/// that request be allowed (R-AE47K). From format 3 on the request and the
/// call it names must share the minted stream ID. Format 6 also has a sent
/// recording and another still waiting on the request. `name` is
/// `mid-turn`, or format 7's `prompt-ids`: the same turn, written once
/// prompts carried IDs, as format 8's `mid-turn` was. The blobs written
/// before then show none.
async fn adopts_golden_mid_turn(format: u16, name: &str) {
    let blob = golden_blob(format, name);
    let mid = host("exec cat >/dev/null", blob).await;
    let handle = DirectAgentHandle::start(mid.config.clone());
    until(&handle, "the golden mid-turn state", |status| {
        session(status) == SessionStatus::Waiting
    })
    .await;
    let (snapshot, _, _, _) = handle.attach().expect("attach");
    if name == "permission-history" {
        // A silent host cannot supply these facts again after adoption.
        let evidence = handle.status().permission_summary().unwrap();
        assert!(evidence.observed_unrestricted && evidence.possible_bypass);
        assert!(!evidence.accepted_unrestricted);
    }
    assert!(said(&transcript_of(&snapshot)).contains("I'll edit lib.rs."));
    let DirectAgentOutput::Snapshot(state) = &snapshot else {
        panic!("a snapshot")
    };
    assert_eq!(
        state.pending_permissions[0].requested_at_ms,
        (format >= 5).then_some(1_006)
    );
    assert_eq!(
        state.pending_permissions[0].options.len(),
        if format >= 9 { 2 } else { 1 }
    );
    assert_eq!(state.pending_permissions[0].body.is_empty(), format < 9);
    let ids = format >= 8 || name == "prompt-ids";
    if ids {
        assert_eq!(state.queued_prompts[0].prompt_id, "prompt-2");
    } else {
        assert!(state.queued_prompts[0].prompt_id.starts_with("held-"));
    }
    let sent_id = state.transcript.iter().find_map(|event| match event {
        DirectAgentOutput::UserPrompt { prompt_id, .. } => Some(prompt_id.as_deref()),
        _ => None,
    });
    assert_eq!(sent_id, Some(ids.then_some("prompt-1")));
    if format >= 6 {
        use farhelm_proto::direct_agent::PromptRecording;
        let sent = PromptRecording {
            attachment: 1,
            duration_ms: 6_000,
            instruction: Some(11..21),
        };
        assert!(state.transcript.iter().any(|event| matches!(
            event,
            DirectAgentOutput::UserPrompt { text, recordings, .. }
                if text == "add a test\ntranscribe" && recordings.as_slice() == std::slice::from_ref(&sent)
        )));
        assert_eq!(
            state.queued_prompts[0].recordings,
            [PromptRecording {
                attachment: 0,
                duration_ms: 8_000,
                instruction: Some(0..18),
            }]
        );
    }
    assert!(state.transcript.iter().any(|event| matches!(
        event,
        DirectAgentOutput::AssistantTextDelta { observed_at_ms, text, .. }
            if text == "I'll edit lib.rs." && *observed_at_ms == (format >= 5).then_some(1_005)
    )));
    if format >= 3 {
        let minted = "c0123456789abcdef-0";
        assert_eq!(
            state.pending_permissions[0].tool_call.as_deref(),
            Some(minted)
        );
        assert!(transcript_of(&snapshot).iter().any(|event| matches!(
            event,
            DirectAgentOutput::ToolCallStarted { id, started_at_ms, .. }
                if id == minted && *started_at_ms == (format >= 5).then_some(1_005)
        )));
    }
    handle.close();
    drop(mid.dir);
}

/// Adopt a golden `restart-plan` blob, a Restart's initial checkpoint,
/// under an agent that advertises no way to continue a conversation: the
/// runtime runs it as a Restart, failing with a Restart's wording, its
/// carried transcript still shown.
async fn adopts_golden_restart_plan(blob: Vec<u8>) {
    let restart = host(
        r#"while IFS= read -r line; do
  case "$line" in
    *'"method":"initialize"'*) printf '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1,"agentCapabilities":{}}}\n' ;;
  esac
done"#,
        blob,
    )
    .await;
    let handle = DirectAgentHandle::start(restart.config.clone());
    until(&handle, "the golden Restart to fail", |status| {
        matches!(session(status), SessionStatus::Error { .. })
    })
    .await;
    // Only a Restart's wording: a plan read without its `restart` field
    // would fail too, but as a named start.
    let SessionStatus::Error { detail, .. } = session(&handle.status()) else {
        panic!("the golden Restart failed: {:?}", handle.status());
    };
    assert!(
        detail.starts_with("Restart could not continue conversation conv-1:"),
        "{detail}"
    );
    let (snapshot, _, _, _) = handle.attach().expect("attach");
    assert!(
        transcript_of(&snapshot).contains(&DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "earlier prompt".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        })
    );
    handle.close();
    drop(restart.dir);
}

/// Why: R-AE47K: every shipped checkpoint format, initial checkpoints
/// included, must be adoptable by this build through the real adoption
/// path, not only decodable.
///
/// Specified: each of format 1's four golden blobs, adopted against a
/// real host, shows what its state must: `initial` runs its launch plan
/// ([`adopts_golden_initial`]); `restart-carried` runs as a named start
/// and, its load refused, shows its carried transcript again
/// ([`adopts_golden_restart_carried`]);
/// `mid-turn` is adopted Waiting with its transcript
/// ([`adopts_golden_mid_turn`]); `restart-plan` runs as a Restart and
/// fails as one ([`adopts_golden_restart_plan`]).
#[tokio::test(flavor = "multi_thread")]
async fn golden_checkpoints_are_adopted() {
    adopts_golden_initial(golden_blob(1, "initial")).await;
    adopts_golden_restart_carried(golden_blob(1, "restart-carried")).await;
    adopts_golden_mid_turn(1, "mid-turn").await;
    adopts_golden_restart_plan(golden_blob(1, "restart-plan")).await;
}

/// Why: R-AE47K: earlier builds write format 2, and a host one of them
/// started can hold any of its states when a later build adopts it, a
/// clear in flight included; adopting must finish that clear, not lose it
/// (R-BWGME).
///
/// Specified: format 2's four states shared with format 1 are adopted as
/// format 1's are (see [`golden_checkpoints_are_adopted`]). One started
/// with the golden clear still waiting for its `session/new` sends it
/// again and settles in the conversation the agent names (`s1`), Idle,
/// with none of the old conversation's transcript, and finishes the
/// clear's setup: a prompt sent once `s1` shows is answered, its turn
/// ending in `s1`. One started with the golden clear setting up the new
/// conversation `conv-2` finishes the setup, sends the prompt held
/// meanwhile, and settles Idle in `conv-2` with that prompt as its
/// transcript's and none of the old conversation's.
#[tokio::test(flavor = "multi_thread")]
async fn format_two_golden_checkpoints_are_adopted() {
    adopts_golden_launches_and_clears(2).await;
}

/// Exercise the six states shared by formats 2 and later. The
/// `clear-configuring` fixture has already switched in formats 2–19.
async fn adopts_golden_launches_and_clears(format: u16) {
    adopts_golden_initial(golden_blob(format, "initial")).await;
    adopts_golden_restart_carried(golden_blob(format, "restart-carried")).await;
    adopts_golden_mid_turn(format, "mid-turn").await;
    adopts_golden_restart_plan(golden_blob(format, "restart-plan")).await;

    adopt_opening_clear(format, "clear-opening").await;
    adopt_configuring_clear(format, "clear-configuring").await;
}

/// A converted clear still has to open once. Seeing the new ID means
/// the adopter finished setup and the host saved the switch.
async fn adopt_opening_clear(format: u16, name: &str) {
    let opening = host(SH_AGENT, golden_blob(format, name)).await;
    let handle = DirectAgentHandle::start(opening.config.clone());
    until(
        &handle,
        "the golden clear to open its conversation",
        |status| {
            session(status) == SessionStatus::Idle
                && status
                    .core
                    .as_ref()
                    .and_then(|core| core.conversation.as_deref())
                    == Some("s1")
        },
    )
    .await;
    let (snapshot, mut live, _, _) = handle.attach().expect("attach");
    let transcript = transcript_of(&snapshot);
    assert!(
        !said(&transcript).contains("I fixed the build."),
        "{transcript:?}"
    );
    prompt_answered(&handle, &mut live, "after the reopened clear").await;
    assert_eq!(
        handle.status().core.unwrap().conversation.as_deref(),
        Some("s1")
    );
    handle.close();
    drop(opening.dir);
}

/// Both a candidate and a clear saved after the switch must release
/// their held prompt. The old transcript can already contain a finished
/// turn, so wait for publication of the target conversation as well.
async fn adopt_configuring_clear(format: u16, name: &str) {
    let configuring = host(SH_AGENT, golden_blob(format, name)).await;
    let handle = DirectAgentHandle::start(configuring.config.clone());
    until_core(&handle, name, |core| {
        core.status().conversation.as_deref() == Some("conv-2")
            && core
                .transcript_events()
                .iter()
                .any(|event| matches!(event, DirectAgentOutput::TurnFinished { .. }))
    })
    .await;
    let (snapshot, _, _, _) = handle.attach().expect("attach");
    let transcript = transcript_of(&snapshot);
    assert!(
        !said(&transcript).contains("I fixed the build."),
        "{transcript:?}"
    );
    assert!(
        transcript
            .iter()
            .any(|e| matches!(e, DirectAgentOutput::UserPrompt {
        text, attachments, recordings, prompt_id: Some(id), synthetic: false
    } if text == "after the clear" && attachments.is_empty() && recordings.is_empty() &&
        if format >= 8 { id == "prompt-1" } else { id.starts_with("held-") })),
        "{transcript:?}"
    );
    handle.close();
    drop(configuring.dir);
}

/// A previous core can still explain an Error while its reconnect
/// fails. Its failure grants no consent to end another host, even
/// when that host's checkpoint also can't be read.
#[test]
fn a_refused_reconnect_must_identify_the_same_run_as_the_retained_error() {
    let id = FailedRun::Id([1; 16]);
    let mut old = core().status();
    old.error = Some("failed".into());
    for (identity, expected) in [
        (Some(id), Some(id)),
        (Some(FailedRun::Id([2; 16])), None),
        (None, None),
    ] {
        old.run_id = identity;
        let status = DirectStatus {
            link: Link::Unavailable {
                retry_refusal: None,
                stopped: Some(Stopped::Unusable),
                reason: "corrupt checkpoint".into(),
                run_id: Some(id),
            },
            core: Some(old.clone()),
            refused_before: false,
        };
        assert_eq!(
            status.session_status(),
            SessionStatus::Error {
                detail: "failed".into(),
                failed_run: expected,
                agent_ended: false,
            }
        );
    }
}

/// Why: R-AE47K: a running host can still hold format 3, and the
/// adoption must keep every tool call under the stream ID its run minted:
/// a permission request pending about a call must still name that call's
/// drawer (R-5B6V2, R-N40W8).
///
/// Adopt all six launch, restart, turn and clear states as for format 2.
/// A host started with format 3's golden initial checkpoint
/// runs its launch plan and settles Idle in `s1`; one started with the
/// golden mid-turn checkpoint is adopted Waiting, its transcript showing
/// the edit under the first stream ID the fixture's run minted, and its
/// pending request naming that ID.
#[tokio::test(flavor = "multi_thread")]
async fn format_three_golden_checkpoints_are_adopted() {
    adopts_golden_launches_and_clears(3).await;
}

/// Format 4 must recover the user's later switch even if the supervisor
/// went away before saving it to the database. A silent agent leaves the
/// checkpoint as the only possible source of the new choice.
#[tokio::test(flavor = "multi_thread")]
async fn format_four_golden_checkpoints_are_adopted() {
    adopts_golden_launches_and_clears(4).await;
    adopts_golden_settings(4).await;
}

/// An adoption must keep the exact observations in a format 5 checkpoint.
/// The mid-turn agent says nothing so it cannot refresh the reply or ask.
#[tokio::test(flavor = "multi_thread")]
async fn format_five_golden_checkpoints_are_adopted() {
    adopts_golden_launches_and_clears(5).await;
    adopts_golden_settings(5).await;
}

/// A newly attached viewer must recover both sent and waiting recordings
/// from a format 6 host even if the agent produces no more output.
#[tokio::test(flavor = "multi_thread")]
async fn format_six_golden_checkpoints_are_adopted() {
    adopts_golden_launches_and_clears(6).await;
    adopts_golden_settings(6).await;
}

/// Why: a supervisor can restart, for an update say, while the agent works
/// on after losing output. The next one must go on cancelling requests
/// about calls it cannot vouch for (R-2G0T3), without losing a request that
/// is fine to answer.
///
/// Adopt every state as for format 6, and the turn whose prompts carry IDs,
/// which the snapshot shows on the sent prompt and the waiting one (R-A70GF
/// needs them after an update). A host started with format 7's golden
/// `after-gap` checkpoint is adopted Waiting on the request it holds, about
/// a call started after the loss. Its agent then asks about a call never
/// reported: that is answered cancelled, as the agent's reply shows, with a
/// warning naming the loss. The golden's own request still waits, but can
/// only be refused, as every request saved before format 9
/// ([`adopts_golden_after_gap`]).
#[tokio::test(flavor = "multi_thread")]
async fn format_seven_golden_checkpoints_are_adopted() {
    adopts_golden_launches_and_clears(7).await;
    adopts_golden_settings(7).await;
    adopts_golden_mid_turn(7, "prompt-ids").await;
    adopts_golden_after_gap(7).await;
}

/// Adopt a golden `after-gap` blob under an agent that asks about a call it
/// never reported, as [`format_seven_golden_checkpoints_are_adopted`]
/// specifies. Before format 9 the golden's own request shows its title and
/// its refusing option alone, with one warning saying why; from format 9 on
/// it has both options and no such warning.
async fn adopts_golden_after_gap(format: u16) {
    let after_gap = host(
        r#"echo '{"jsonrpc":"2.0","id":"ask-new","method":"session/request_permission","params":{"sessionId":"s1","toolCall":{"toolCallId":"unseen","title":"Run command"},"options":[{"optionId":"yes","name":"Yes","kind":"allow_once"},{"optionId":"no","name":"No","kind":"reject_once"}]}}'
while IFS= read -r line; do
  case "$line" in
    *'"id":"ask-new"'*'"outcome":"cancelled"'*)
      echo '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"told cancelled"}}}}' ;;
  esac
done"#,
        golden_blob(format, "after-gap"),
    )
    .await;
    let handle = DirectAgentHandle::start(after_gap.config.clone());
    until_core(&handle, "the agent to hear its request cancelled", |core| {
        said(&transcript_of(&core.snapshot())).contains("told cancelled")
    })
    .await;
    assert_eq!(session(&handle.status()), SessionStatus::Waiting);
    let (snapshot, _, _, _) = handle.attach().expect("attach");
    assert!(transcript_of(&snapshot).iter().any(|event| matches!(event,
        DirectAgentOutput::Notice { kind: NoticeKind::Warning, text }
            if text.contains("after some of its output may have been lost"))));
    let dropped = transcript_of(&snapshot)
        .iter()
        .filter(|event| {
            matches!(event,
                DirectAgentOutput::Notice { kind: NoticeKind::Warning, text }
                    if text.contains("whose details may be incomplete or outdated"))
        })
        .count();
    let DirectAgentOutput::Snapshot(state) = snapshot else {
        panic!("a snapshot")
    };
    let [request] = state.pending_permissions.try_into().expect("still waiting");
    assert_eq!(request.title, "cargo test");
    let offered: Vec<_> = request.options.iter().map(|o| o.label.as_str()).collect();
    if format < 9 {
        assert_eq!((dropped, &offered[..]), (1, &["Reject"][..]));
    } else {
        assert_eq!((dropped, &offered[..]), (0, &["Allow", "Reject"][..]));
    }
    handle.close();
    drop(after_gap.dir);
}

/// Why: a supervisor can restart, for an update say, while the agent waits
/// on a question, or in the moment between the user's answer and its
/// delivery (R-AE47K, R-650Q4). Losing either would leave the agent waiting
/// forever for an answer the user thinks they gave.
///
/// Adopt every state as for format 7. A host started with format 8's golden
/// `questions` checkpoint, whose agent says nothing, shows a new viewer both
/// waiting forms with the IDs and call they were asked with. One started
/// with the golden `question-answer` checkpoint is sent the saved answer
/// with the agent's own request ID, property name and value, as the agent's
/// reply to exactly that line shows.
#[tokio::test(flavor = "multi_thread")]
async fn format_eight_golden_checkpoints_are_adopted() {
    adopts_golden_launches_and_clears(8).await;
    adopts_golden_settings(8).await;
    adopts_golden_after_gap(8).await;

    adopts_golden_questions(8).await;
}

/// Why: format 9 is the first whose number lets a waiting
/// request keep its Allow across a supervisor restart (R-AE47K, R-2G0T3).
///
/// Specified: every state is adopted as for format 8, except that waiting
/// requests keep their details and both options, the one about a call
/// started after a loss included ([`adopts_golden_after_gap`]).
#[tokio::test(flavor = "multi_thread")]
async fn format_nine_golden_checkpoints_are_adopted() {
    adopts_golden_launches_and_clears(9).await;
    adopts_golden_settings(9).await;
    adopts_golden_after_gap(9).await;
    adopts_golden_questions(9).await;
}

/// A format 10 host must still resume each protocol step, including
/// an unwritten form answer. Decoding the blob alone doesn't prove it.
#[tokio::test(flavor = "multi_thread")]
async fn format_ten_golden_checkpoints_are_adopted() {
    adopts_golden_launches_and_clears(10).await;
    adopts_golden_settings(10).await;
    adopts_golden_after_gap(10).await;
    adopts_golden_questions(10).await;
}

/// Adding a second protocol must leave ACP hosts adoptable in every
/// phase, including a split whose earlier prompt is still unanswered.
#[tokio::test(flavor = "multi_thread")]
async fn format_eleven_acp_golden_checkpoints_are_adopted() {
    adopts_acp_goldens(11).await;
}

/// Codex's new verification state must leave ACP adoption unchanged,
/// including transcripts with several requests outstanding.
#[tokio::test(flavor = "multi_thread")]
async fn format_twelve_acp_golden_checkpoints_are_adopted() {
    adopts_acp_goldens(12).await;
}

/// The writer changed for both drivers. A new supervisor must still
/// continue each ACP exchange from the same point on its original host.
#[tokio::test(flavor = "multi_thread")]
async fn format_thirteen_acp_golden_checkpoints_are_adopted() {
    adopts_acp_goldens(13).await;
}

/// Adding permission history must preserve outstanding ACP requests
/// and must not make a host repeat a launch or a clear.
#[tokio::test(flavor = "multi_thread")]
async fn format_fourteen_acp_golden_checkpoints_are_adopted() {
    adopts_acp_goldens(14).await;
    adopts_golden_mid_turn(14, "permission-history").await;
}

/// Sharing the prompt journal with Claude must leave an ACP host's
/// queued prompts and permission history intact.
#[tokio::test(flavor = "multi_thread")]
async fn format_fifteen_acp_golden_checkpoints_are_adopted() {
    adopts_acp_goldens(15).await;
    adopts_golden_mid_turn(15, "permission-history").await;
}

/// The host has already written each opening request. A silent peer
/// cannot recreate a missing call, supply a forgotten error, or tell
/// the new supervisor which method the old one tried first.
#[tokio::test(flavor = "multi_thread")]
async fn format_sixteen_acp_golden_checkpoints_are_adopted() {
    adopts_acp_restart_goldens(16).await;
}

/// Adding Compact must leave ACP on its own opening and recovery paths.
#[tokio::test(flavor = "multi_thread")]
async fn format_seventeen_acp_golden_checkpoints_are_adopted() {
    adopts_acp_restart_goldens(17).await;
}

/// Keeping when a prompt was taken must leave ACP on its own opening and
/// recovery paths.
#[tokio::test(flavor = "multi_thread")]
async fn format_eighteen_acp_golden_checkpoints_are_adopted() {
    adopts_acp_restart_goldens(18).await;
}

/// The header advanced for Claude's effort alone. An ACP host must still
/// be taken over without repeating its opening requests.
#[tokio::test(flavor = "multi_thread")]
async fn format_nineteen_acp_golden_checkpoints_are_adopted() {
    adopts_acp_restart_goldens(19).await;
}

/// A supervisor can leave either kind of clear in format 20. Finish
/// a new candidate even with a repeated mode request due, and finish
/// both stages inherited from older supervisors (R-AE47K).
#[tokio::test(flavor = "multi_thread")]
async fn format_twenty_acp_golden_checkpoints_are_adopted() {
    adopts_acp_restart_goldens(20).await;
    adopt_opening_clear(20, "clear-converted").await;
    adopt_configuring_clear(20, "clear-doubt").await;
    adopt_configuring_clear(20, "clear-switched").await;
}

/// The header advanced for messages that carry several prompts. An
/// unwritten one must reach its agent whole and once, whichever driver sent
/// it, and keep naming each prompt so that its evidence and its loss still
/// find them. The Codex message names files that this host doesn't have.
/// It is the case where one missing file holds back the message, and with
/// it a prompt that has no file at all.
#[tokio::test(flavor = "multi_thread")]
async fn format_twenty_one_golden_checkpoints_are_adopted() {
    adopts_acp_restart_goldens(21).await;
    adopt_opening_clear(21, "clear-converted").await;
    adopt_configuring_clear(21, "clear-doubt").await;
    for (name, kind, ids) in [
        (
            "together",
            AgentKind::AntigravityAcp,
            &["prompt-2", "prompt-3"][..],
        ),
        (
            "codex-together",
            AgentKind::CodexDirect,
            &["held", "one", "two"],
        ),
        ("claude-together", AgentKind::ClaudeDirect, &["one", "two"]),
    ] {
        let blob = golden_blob(21, name);
        let intents = checkpoint::decode(&blob).unwrap().intents;
        assert!(intents.iter().any(|i| i.joined == ids[1..]), "{name}");
        let goes_out = name != "codex-together";
        let (state, bytes) = if goes_out {
            (
                PromptState::Sent,
                intents.iter().map(|i| i.bytes.len()).sum(),
            )
        } else {
            (PromptState::Undelivered, 0usize)
        };
        let mut host = host(READ_WITH_STDOUT_OPEN, blob).await;
        host.config.kind = kind;
        let handle = DirectAgentHandle::start(host.config.clone());
        until_core(&handle, "the saved message", |core| core.intents.is_empty()).await;
        with_core(&handle, |core| {
            assert_eq!(core.driver.view().turn.is_some(), goes_out, "{name}");
            for id in ids {
                let entry = core.record.get(id).unwrap();
                assert_eq!(entry.state, state, "{name} {id}");
                assert!(!entry.read, "{name} {id}");
            }
        });
        let info = close_runtime(&host, &handle).await;
        assert_eq!(info.input_accepted, bytes as u64, "{name}");
    }

    // The saved turn goes out and keeps the command behind it waiting.
    let blob = golden_blob(21, "command-waiting");
    let bytes: usize = checkpoint::decode(&blob)
        .unwrap()
        .intents
        .iter()
        .map(|i| i.bytes.len())
        .sum();
    let host = host(READ_WITH_STDOUT_OPEN, blob).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until_core(&handle, "the turn's own prompt", |core| {
        core.intents.is_empty()
    })
    .await;
    with_core(&handle, |core| {
        let state = |id| core.record.get(id).unwrap().state;
        assert_eq!(state("prompt-2"), PromptState::Sent);
        assert_eq!(state("prompt-3"), PromptState::Waiting);
    });
    let info = close_runtime(&host, &handle).await;
    assert_eq!(info.input_accepted, bytes as u64);
}

/// Check the actual host cursor. Neither opening request should go out
/// again, including a fallback that already spent its first attempt.
async fn adopts_acp_restart_goldens(format: u16) {
    adopts_acp_goldens(format).await;
    adopts_golden_mid_turn(format, "permission-history").await;
    for (name, call) in [
        ("restart-loading", "load_session"),
        ("restart-resuming", "resume_session"),
    ] {
        let peer = host(READ_WITH_STDOUT_OPEN, golden_blob(format, name)).await;
        let handle = DirectAgentHandle::start(peer.config.clone());
        until(&handle, "the saved opening request", |s| {
            s.link == Link::Connected
        })
        .await;
        with_core(&handle, |core| {
            let state = core.driver.save();
            let pending = &state["requests"][0]["call"];
            assert_eq!(pending["t"], call);
            if name == "restart-loading" {
                assert_eq!(state["interrupted_load"], "conv-1");
            } else {
                assert!(
                    pending["after_load"]
                        .as_str()
                        .unwrap()
                        .contains("cannot replay")
                );
            }
        });
        assert_eq!(close_runtime(&peer, &handle).await.input_accepted, 0);
    }
}

/// The shared header advances for Claude too. Both an unfinished
/// startup and an active turn must still settle from the original host.
#[tokio::test(flavor = "multi_thread")]
async fn format_sixteen_claude_golden_checkpoints_are_adopted() {
    adopts_claude_startup(16).await;
    adopts_claude_active_turn(16).await;
}

/// An adopted Claude v1 host must finish its original startup and turn
/// even when its supervisor understands manual compaction. A v2 host
/// must keep its reading and finish a compaction already under way.
#[tokio::test(flavor = "multi_thread")]
async fn format_seventeen_claude_golden_checkpoints_are_adopted() {
    adopts_claude_startup(17).await;
    adopts_claude_active_turn(17).await;
    claude::adopts_compact_goldens(17, 2).await;
}

/// Claude lost its pickup deadline with format 18. An unfinished startup
/// and an active turn must still settle from the original host, and a
/// compaction must finish on the adapter version the host runs.
#[tokio::test(flavor = "multi_thread")]
async fn format_eighteen_claude_golden_checkpoints_are_adopted() {
    adopts_claude_startup(18).await;
    adopts_claude_active_turn(18).await;
    claude::adopts_compact_goldens(18, 2).await;
    claude::adopts_compact_goldens(18, 3).await;
}

/// A host keeps the adapter it started with, so a supervisor that knows
/// effort reports still has to finish what each older version has open.
/// A v4 host must keep the effort it reported before the replacement.
#[tokio::test(flavor = "multi_thread")]
async fn format_nineteen_claude_golden_checkpoints_are_adopted() {
    adopts_claude_goldens_with_effort(19).await;
}

/// The ACP change shares a header with Claude. Each adapter must
/// still resume its own pending operations and effort reports.
#[tokio::test(flavor = "multi_thread")]
async fn format_twenty_claude_golden_checkpoints_are_adopted() {
    adopts_claude_goldens_with_effort(20).await;
}

/// Prompts sent mid-turn came with format 22. A v5 host holds the only
/// other copy of a prompt that Claude hasn't read, so the supervisor that
/// takes over must still give it its place once Claude reads it.
#[tokio::test(flavor = "multi_thread")]
async fn format_twenty_two_claude_golden_checkpoints_are_adopted() {
    adopts_claude_goldens_with_effort(22).await;
    claude::adopts_compact_goldens(22, 5).await;
    claude::adopts_steered_golden(22).await;
}

/// Every format since 19 can represent adapter versions 1 to 4.
async fn adopts_claude_goldens_with_effort(format: u16) {
    adopts_claude_startup(format).await;
    adopts_claude_active_turn(format).await;
    for version in 2..=4 {
        claude::adopts_compact_goldens(format, version).await;
    }
}

/// The initial checkpoint still owes the host one Load. The opening
/// checkpoint already spent its setup budget, so a replacement supervisor
/// must return the prompt before either saved write reaches the host.
#[tokio::test(flavor = "multi_thread")]
async fn format_fifteen_claude_golden_checkpoints_are_adopted() {
    adopts_claude_startup(15).await;
}

/// Only the initial checkpoint can still issue Load. An opening with
/// an expired deadline must retire its writes before replay.
async fn adopts_claude_startup(format: u16) {
    // The partial line acknowledges the file write without completing
    // an SDK reply that could advance setup. Keep stdout open in both
    // peers. Redirecting it to /dev/null would signal a protocol failure.
    let mut initial = host(
        r#"IFS= read -r line && printf '%s\n' "$line" >request && printf x
while IFS= read -r line; do :; done"#,
        golden_blob(format, "claude-initial"),
    )
    .await;
    initial.config.kind = AgentKind::ClaudeDirect;
    let handle = DirectAgentHandle::start(initial.config.clone());
    until_core(&handle, "the first Claude request", |core| {
        core.stdout.partial == b"x"
    })
    .await;
    let info = close_runtime(&initial, &handle).await;
    let raw = std::fs::read(initial.dir.path().join("request")).unwrap();
    assert_eq!(info.input_accepted, raw.len() as u64);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&raw).unwrap(),
        serde_json::json!({"v":1,"op":"load","root":"/global","cwd":"/home/user/project"})
    );

    let blob = golden_blob(format, "claude-opening");
    let saved = checkpoint::decode(&blob).unwrap();
    assert_eq!(saved.driver["setup"]["opening"]["deadline_ms"], 60020);
    let mut opening = host("while IFS= read -r line; do :; done", blob).await;
    opening.config.kind = AgentKind::ClaudeDirect;
    let handle = DirectAgentHandle::start(opening.config.clone());
    until_core(
        &handle,
        "the expired Claude setup to return the prompt",
        |core| core.undelivered.contains("later"),
    )
    .await;
    with_core(&handle, |core| {
        assert!(
            core.driver.save()["failure"]
                .as_str()
                .unwrap()
                .starts_with("Claude didn't finish starting in time.")
        );
        assert!(!core.driver.queued("later"));
    });
    assert_eq!(close_runtime(&opening, &handle).await.input_accepted, 0);
}

/// A silent peer can't supply the partial reply or either request again.
/// Adoption must keep the turn open and the child waiting, without
/// answering either request or sending another setup command.
#[tokio::test(flavor = "multi_thread")]
async fn format_fifteen_claude_active_turn_is_adopted() {
    adopts_claude_active_turn(15).await;
}

/// Both saved requests must survive a change of supervisor without a
/// new command to the adapter.
async fn adopts_claude_active_turn(format: u16) {
    let mut active = host(
        "while IFS= read -r line; do :; done",
        golden_blob(format, "claude-active"),
    )
    .await;
    active.config.kind = AgentKind::ClaudeDirect;
    let handle = DirectAgentHandle::start(active.config.clone());
    until(&handle, "the saved Claude requests", |status| {
        session(status) == SessionStatus::Waiting
    })
    .await;
    let (snapshot, _, _, _) = handle.attach().expect("attach");
    let DirectAgentOutput::Snapshot(view) = snapshot else {
        panic!("expected snapshot")
    };
    assert_eq!(said(&view.transcript), "part");
    assert!(view.turn.is_some());
    let [child] = view.subagents.rows.as_slice() else {
        panic!("expected one child")
    };
    assert_eq!(
        child.state,
        farhelm_proto::direct_agent::SubagentState::Waiting
    );
    let [approval] = view.pending_permissions.as_slice() else {
        panic!("expected one approval")
    };
    let [form] = view.pending_questions.as_slice() else {
        panic!("expected one question")
    };
    assert!(approval.child && form.tool_call.is_some());
    assert_ne!(approval.request_id, form.request_id);
    assert_eq!(close_runtime(&active, &handle).await.input_accepted, 0);
}

/// The missing bytes could have cancelled either request. Even with
/// the same peer still running, adoption must withdraw both, warn the
/// viewer and send only the interrupt for the open turn.
#[tokio::test(flavor = "multi_thread")]
async fn claude_journal_overflow_retires_saved_requests() {
    use agent_host::protocol::MIN_JOURNAL_CAP;
    use farhelm_proto::direct_agent::QuestionOutcome;

    // End the truncated line before waiting for input. The receipt is
    // the only output past that point, so reading it proves the peer
    // has finished recording the first command.
    let script = format!(
        r#"
dd if=/dev/zero bs={MIN_JOURNAL_CAP} count=2 2>/dev/null || exit 1
printf '\n'
IFS= read -r line || exit 1
printf '%s\n' "$line" >commands || exit 1
echo '{{"v":1,"type":"interrupt","queued":[],"failed":false}}'
{READ_WITH_STDOUT_OPEN}
"#
    );
    let mut active =
        host_with_journal(&script, golden_blob(15, "claude-active"), MIN_JOURNAL_CAP).await;
    let socket = &active.config.socket;
    until_agent_host_has_bytes(socket, 2 * MIN_JOURNAL_CAP + 1).await;
    let before = agent_host_info(socket).await;
    assert_eq!(before.child_exit, None);
    assert!(before.tail_start > before.checkpoint_offset, "{before:?}");

    active.config.kind = AgentKind::ClaudeDirect;
    active.config.after_supervisor_start = true;
    let handle = DirectAgentHandle::start(active.config.clone());
    until_core(&handle, "the peer's interrupt receipt", |core| {
        core.offset() > before.end
    })
    .await;
    let (snapshot, _, _, _) = handle.attach().expect("attach");
    let DirectAgentOutput::Snapshot(view) = snapshot else {
        panic!("expected snapshot")
    };
    assert!(view.pending_permissions.is_empty());
    assert!(view.pending_questions.is_empty());
    assert!(view.turn.is_none());
    let events = &view.transcript;
    assert!(events.contains(&DirectAgentOutput::OutputGap { omitted: None }));
    assert!(events.iter().any(|e| matches!(
        e,
        DirectAgentOutput::PermissionResolved {
            outcome: PermissionOutcome::Cancelled,
            ..
        }
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        DirectAgentOutput::QuestionResolved {
            outcome: QuestionOutcome::Withdrawn,
            ..
        }
    )));
    assert!(events.iter().any(|e| matches!(e,
        DirectAgentOutput::Notice { kind: NoticeKind::Error, text }
            if text.contains("lost output from Claude") && text.contains("Work may continue")
    )));

    let after = close_runtime(&active, &handle).await;
    assert_eq!(after.child_pid, before.child_pid);
    let command = std::fs::read(active.dir.path().join("commands")).unwrap();
    assert_eq!(after.input_accepted, command.len() as u64);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&command).unwrap(),
        serde_json::json!({"v":1,"op":"interrupt"})
    );
}

/// Keep the second turn open until the replacement runtime interrupts
/// it. Record the actual input so a duplicate write after the last
/// expected command can't hide behind a successful result.
const CLAUDE_PEER: &str = r#"
seq=0
receive() {
    IFS= read -r line || exit 1
    printf '%s\n' "$line" >>commands
    case "$line" in *'"op":"'"$1"'"'*) ;; *) exit 1 ;; esac
}
event() {
    seq=$((seq+1))
    printf '{"v":1,"type":"event","event":{"session_id":"%s","user_message_uuid":"%s","uuid":"event-%s",%s}}\n' "$session" "$id" "$seq" "$1"
}
prompt() {
    receive send
    id=$(printf '%s' "$line" | sed -n 's/.*"id":"\([^"]*\)".*/\1/p')
    event '"type":"stream_event","kind":"message_start","message_id":"'"$id"'"'
    event '"type":"stream_event","kind":"content_block_start","index":0,"text":""'
    event '"type":"stream_event","kind":"content_block_delta","index":0,"text":"working"'
}
complete() {
    event '"type":"assistant","message_id":"'"$id"'","blocks":[{"type":"text","text":"corrected"}]'
}
receive load
echo '{"v":1,"type":"loaded","version":"0.3.354"}'
receive open
session=$(printf '%s' "$line" | sed -n 's/.*"session":"\([^"]*\)".*/\1/p')
echo '{"v":1,"type":"catalog","version":"2.1.354","hooks":true,"clear":true,"active":"m","models":[{"value":"pro","resolvedModel":"m","supportsAutoMode":true,"supportedEffortLevels":["high"]}]}'
receive auto
echo '{"v":1,"type":"mode","mode":"auto","refused":false}'
prompt
echo '{"v":1,"type":"request","id":"f511e128-2428-4b38-bb6e-e49c6807a856","name":"Write","toolUseID":"t"}'
receive reply
complete
event '"type":"result","result_index":0,"queued_turn_count":0,"is_error":false,"subtype":"success"'
prompt
event '"type":"assistant","blocks":[{"type":"tool_use","id":"shell","name":"Bash","input":{"command":"pwd"}}]'
event '"type":"user","parent_tool_use_id":"child","blocks":[{"type":"tool_result","tool_use_id":"shell","content":"wrong"}]'
receive interrupt
event '"type":"user","blocks":[{"type":"tool_result","tool_use_id":"shell","interrupted":true,"content":"partial"}]'
complete
echo '{"v":1,"type":"interrupt","queued":[],"failed":false}'
event '"type":"result","result_index":1,"queued_turn_count":0,"is_error":true,"subtype":"error_during_execution","terminal_reason":"aborted_streaming"'
while IFS= read -r line; do :; done
"#;

/// A new runtime must recover the running turn from the checkpoint
/// and journal. Starting over could run the launch prompt's tool twice
/// and lose the viewer's ability to interrupt the second prompt.
/// The peer withholds the correction and the root tool result until
/// that interrupt. A child's result under the same ID mustn't close it.
#[tokio::test(flavor = "multi_thread")]
async fn claude_adopts_the_second_turn_without_repeating_input() {
    use farhelm_proto::direct_agent::{ToolBody, ToolOutcome};
    let mut host = host(CLAUDE_PEER, golden_blob(15, "claude-initial")).await;
    host.config.kind = AgentKind::ClaudeDirect;
    let first = DirectAgentHandle::start(host.config.clone());
    until(&first, "the first Claude turn", |s| {
        s.link == Link::Connected && session(s) == SessionStatus::Idle
    })
    .await;
    let (snapshot, _, seen, _) = first.attach().unwrap();
    assert!(transcript_of(&snapshot).iter().any(|e| matches!(
        e,
        DirectAgentOutput::TurnFinished {
            turn: 1,
            stop_reason: StopReason::EndTurn,
            ..
        }
    )));
    first.viewer_input(seen, identified("second")).unwrap();
    until_core(&first, "Claude to stream the second reply", |core| {
        core.record.get("second").is_some_and(|p| p.read)
            && core.transcript.events().any(|e| {
                matches!(e,
                DirectAgentOutput::ToolCallStarted { title, .. } if title == "pwd")
            })
            && core.transcript.events().any(|e| {
                matches!(e,
                DirectAgentOutput::AssistantTextDelta { text, .. } if text == "working")
            })
    })
    .await;
    let before = close_runtime(&host, &first).await;

    host.config.after_supervisor_start = true;
    let next = DirectAgentHandle::start(host.config.clone());
    until(&next, "the running Claude turn after adoption", |s| {
        s.link == Link::Connected
            && s.core
                .as_ref()
                .and_then(|c| c.turn)
                .is_some_and(|t| t.turn == 2)
    })
    .await;
    let (adopted, mut live, seen, _) = next.attach().unwrap();
    let tool = transcript_of(&adopted)
        .into_iter()
        .find_map(|e| match e {
            DirectAgentOutput::ToolCallStarted { id, title, .. } if title == "pwd" => Some(id),
            _ => None,
        })
        .unwrap();
    assert_ne!(tool, "shell");
    let replies: Vec<_> = transcript_of(&adopted)
        .into_iter()
        .filter_map(|e| match e {
            DirectAgentOutput::AssistantTextDelta {
                item_id,
                text,
                revision,
                ..
            } => Some((item_id, text, revision)),
            _ => None,
        })
        .collect();
    let [(one, finished, _), (two, partial, revision)] = replies.as_slice() else {
        panic!("expected one complete and one partial Claude reply: {replies:?}");
    };
    assert_ne!(one, two);
    assert_eq!(finished, "corrected");
    assert_eq!(partial, "working");
    next.viewer_input(seen, stop(2)).unwrap();
    let events = events_until(&mut live, |e| {
        matches!(e, DirectAgentOutput::TurnFinished { .. })
    })
    .await;
    assert!(events.iter().any(|e| matches!(
        e,
        DirectAgentOutput::TurnFinished {
            turn: 2,
            stop_reason: StopReason::Cancelled,
            ..
        }
    )));
    assert!(events.iter().any(|e| matches!(e,
        DirectAgentOutput::ToolCallFinished { id, outcome: ToolOutcome::Cancelled, body: Some(parts), exit_code: None, .. }
        if id == &tool && matches!(parts.as_slice(), [ToolBody::Text { text }] if text == "partial"))));
    assert!(events.iter().any(|e| matches!(e,
        DirectAgentOutput::AssistantTextDelta { item_id, text, revision: new, replace: true, .. }
        if item_id == two && text == "corrected" && new > revision)));
    let after = close_runtime(&host, &next).await;
    assert_eq!(before.child_pid, after.child_pid);
    assert_eq!(before.host_pid, after.host_pid);

    // A write accepted but not yet read by the peer counts too.
    let raw = std::fs::read_to_string(host.dir.path().join("commands")).unwrap();
    assert_eq!(after.input_accepted, raw.len() as u64);
    let commands: Vec<serde_json::Value> = raw
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let [_, open, _, launch, reply, second, interrupt] = commands.as_slice() else {
        panic!("unexpected Claude commands: {commands:?}")
    };
    assert_eq!(raw[..before.input_accepted as usize].lines().count(), 6);
    assert!(raw[..before.input_accepted as usize].ends_with('\n'));
    assert_eq!(interrupt["op"], "interrupt");
    assert_eq!(launch["text"], "fix the build");
    assert_eq!(launch["session"], open["session"]);
    assert_eq!(reply["action"], "deny", "tool request without its input");
    assert_eq!(reply["id"], "f511e128-2428-4b38-bb6e-e49c6807a856");
    assert_eq!(second["text"], "go");
    assert_eq!(second["session"], open["session"]);
    assert_ne!(launch["id"], second["id"]);
}

/// Both owners use the real driver. Keep the viewer operations here so
/// they exercise the same attachment fence as the other runtime tests.
pub(crate) async fn isolated_first_write(handle: DirectAgentHandle) {
    until_core(&handle, "the first Write", |c| {
        matches!(c.snapshot(),
            DirectAgentOutput::Snapshot(s) if s.pending_permissions.len() == 1)
    })
    .await;
    let DirectAgentOutput::Snapshot(view) = handle.attach().unwrap().0 else {
        unreachable!()
    };
    assert_agent_launch_echo(&view.transcript);
    assert!(view.pending_permissions[0].title.contains("Write"));
    std::fs::write("/tmp/approval", &view.pending_permissions[0].request_id).unwrap();
    assert!(handle.delivered(WAIT).await);
}

/// The same single agent prompt must be visible before and after adoption.
/// Counting all echoes catches a replay even if the second copy lost its source.
fn assert_agent_launch_echo(transcript: &[DirectAgentOutput]) {
    let mut prompts = transcript.iter().filter_map(|event| match event {
        DirectAgentOutput::UserPrompt {
            text, synthetic, ..
        } => Some((text.as_str(), *synthetic)),
        _ => None,
    });
    assert_eq!(prompts.next(), Some(("proof-one", true)));
    assert_eq!(prompts.next(), None);
}

/// Deny the original callback on the replacement supervisor. Only a
/// distinct Write may proceed. Both Escape cases use that same Query.
pub(crate) async fn isolated_after_reload(next: DirectAgentHandle) {
    use farhelm_proto::direct_agent::{QuestionAction, QuestionAnswer, QuestionValue};
    until(&next, "adopted Write", |s| {
        session(s) == SessionStatus::Waiting
    })
    .await;
    let (DirectAgentOutput::Snapshot(view), _, seen, _) = next.attach().unwrap() else {
        unreachable!()
    };
    assert_agent_launch_echo(&view.transcript);
    let request_id = std::fs::read_to_string("/tmp/approval").unwrap();
    assert_eq!(view.pending_permissions[0].request_id, request_id);
    next.viewer_input(
        seen,
        DirectAgentInput::RespondPermission {
            request_id: request_id.clone(),
            option_id: "deny".into(),
        },
    )
    .unwrap();
    // The first card can still be visible until the host acknowledges
    // the reply. Never let the test approve the request it just denied.
    until_core(&next, "a fresh Write after denial", |c| {
        matches!(c.snapshot(), DirectAgentOutput::Snapshot(s)
            if s.pending_permissions.len() == 1 && s.pending_permissions[0].request_id != request_id)
    })
    .await;
    let (DirectAgentOutput::Snapshot(view), _, seen, _) = next.attach().unwrap() else {
        unreachable!()
    };
    let write = &view.pending_permissions[0];
    assert_ne!(write.request_id, request_id);
    assert!(write.title.contains("Write"));
    next.viewer_input(
        seen,
        DirectAgentInput::RespondPermission {
            request_id: write.request_id.clone(),
            option_id: "allow".into(),
        },
    )
    .unwrap();
    until_core(&next, "the multi-select question", |c| {
        matches!(c.snapshot(),
        DirectAgentOutput::Snapshot(s) if s.pending_questions.len()==1)
    })
    .await;
    let (DirectAgentOutput::Snapshot(view), _, seen, _) = next.attach().unwrap() else {
        unreachable!()
    };
    let q = &view.pending_questions[0];
    next.viewer_input(
        seen,
        DirectAgentInput::RespondQuestion {
            request_id: q.request_id.clone(),
            submission_id: uuid::Uuid::new_v4().to_string(),
            action: QuestionAction::Submit,
            content: vec![QuestionAnswer {
                field: q.fields[0].id.clone(),
                value: QuestionValue::MultiChoice {
                    options: vec!["option-1".into(), "option-0".into()],
                },
            }],
        },
    )
    .unwrap();
    until_core(&next, "first answer", |c| {
        said(&c.transcript_events()).contains("first complete")
    })
    .await;
    until(&next, "first idle", |s| session(s) == SessionStatus::Idle).await;
    assert!(
        !std::path::Path::new("/tmp/project/denied")
            .try_exists()
            .unwrap()
    );
    assert_eq!(
        std::fs::read_to_string("/tmp/project/allowed").unwrap(),
        "approved"
    );
    let send = |id: &str| {
        let mut input = identified(id);
        let DirectAgentInput::SendPrompt { text, .. } = &mut input else {
            unreachable!()
        };
        *text = id.to_owned();
        next.viewer_input(seen, input).unwrap();
    };
    send("proof-two");
    until_core(&next, "Write awaiting Escape", |c| {
        matches!(c.snapshot(), DirectAgentOutput::Snapshot(s)
            if s.pending_permissions.len() == 1 && s.pending_permissions[0].title.contains("Write"))
    })
    .await;
    next.viewer_input(seen, stop(2)).unwrap();
    until_core(&next, "cancelled approval", |c| {
        c.transcript.events().any(|e| {
            matches!(
                e,
                DirectAgentOutput::TurnFinished {
                    turn: 2,
                    stop_reason: StopReason::Cancelled,
                    ..
                }
            )
        })
    })
    .await;
    assert!(!std::path::Path::new("/tmp/project/cancelled").exists());
    let listener = isolated_listener().await;
    send("proof-three");
    let (seen, command_socket) = isolated_approve_bash(&next, listener).await;
    until(&next, "background work during third turn", |s| {
        s.core
            .as_ref()
            .is_some_and(|c| c.has_background_work && c.turn.is_some_and(|t| t.turn == 3))
    })
    .await;
    // Wait for both the command and the parent's next inference. An
    // interrupt earlier could still be cancelling the launch itself.
    until_core(&next, "provider holding the parent", |_| {
        std::path::Path::new("/tmp/holding-root").exists()
    })
    .await;
    next.viewer_input(seen, stop(3)).unwrap();
    until_core(&next, "third turn cancelled", |c| {
        c.transcript.events().any(|e| {
            matches!(
                e,
                DirectAgentOutput::TurnFinished {
                    turn: 3,
                    stop_reason: StopReason::Cancelled,
                    ..
                }
            )
        })
    })
    .await;
    isolated_echo(&next, command_socket, "Escape").await;
}

/// The provider reads the port from the container's private tmpfs.
/// Bind before the prompt so even a fast tool call can connect.
async fn isolated_listener() -> tokio::net::TcpListener {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    std::fs::write(
        "/tmp/command-port",
        listener.local_addr().unwrap().port().to_string(),
    )
    .unwrap();
    listener
}

/// Keep the connection open until the supervisor has observed the
/// transition whose effect on the child we want to measure.
async fn isolated_approve_bash(
    next: &DirectAgentHandle,
    listener: tokio::net::TcpListener,
) -> (CoreInstall, tokio::net::TcpStream) {
    until_core(next, "background command approval", |c| {
        matches!(c.snapshot(), DirectAgentOutput::Snapshot(s) if s.pending_permissions.len()==1)
    }).await;
    let (DirectAgentOutput::Snapshot(view), _, seen, _) = next.attach().unwrap() else {
        unreachable!()
    };
    let command = &view.pending_permissions[0];
    assert!(command.title.contains("Bash"));
    next.viewer_input(
        seen,
        DirectAgentInput::RespondPermission {
            request_id: command.request_id.clone(),
            option_id: "allow".into(),
        },
    )
    .unwrap();
    let (command_socket, _) = tokio::time::timeout(WAIT, listener.accept())
        .await
        .unwrap()
        .unwrap();
    (seen, command_socket)
}

/// A stale task row can't answer the challenge. EOF lets the command
/// exit and must eventually retire the last background task.
async fn isolated_echo(
    next: &DirectAgentHandle,
    mut command_socket: tokio::net::TcpStream,
    action: &str,
) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    tokio::time::timeout(WAIT, async {
        command_socket.write_u8(42).await.unwrap();
        assert_eq!(command_socket.read_u8().await.unwrap(), 42);
        assert!(next.status().core.unwrap().has_background_work);
        eprintln!("background command answered after {action}");
        command_socket.shutdown().await.unwrap();
        assert_eq!(command_socket.read(&mut [0]).await.unwrap(), 0);
    })
    .await
    .unwrap();
    until(next, "idle after background command exit", |s| {
        session(s) == SessionStatus::Idle
            && s.core
                .as_ref()
                .is_some_and(|c| !c.has_background_work && !c.background_work_unknown)
    })
    .await;
    assert!(next.delivered(WAIT).await);
}

/// A cold Query must keep the transcript but never inherit a live
/// callback. Sending the text of a command as an ordinary prompt must
/// reach the provider and get an answer under the original confirmed ID.
pub(crate) async fn isolated_cold_prompt(handle: DirectAgentHandle, conversation: &str) {
    until(&handle, "cold Claude startup", |s| {
        session(s) == SessionStatus::Idle
    })
    .await;
    let (DirectAgentOutput::Snapshot(view), _, seen, _) = handle.attach().unwrap() else {
        unreachable!()
    };
    assert!(view.pending_permissions.is_empty() && view.pending_questions.is_empty());
    let mut input = identified("proof-four");
    let DirectAgentInput::SendPrompt { text, .. } = &mut input else {
        unreachable!()
    };
    *text = "/clear".into();
    handle.viewer_input(seen, input).unwrap();
    until_core(&handle, "answer after cold Restart", |c| {
        let transcript = said(&c.transcript_events());
        transcript.contains("first complete") && transcript.contains("cold complete")
    })
    .await;
    until(&handle, "idle after cold Restart", |s| {
        session(s) == SessionStatus::Idle
    })
    .await;
    assert_eq!(handle.reading().conversation.as_deref(), Some(conversation));
    eprintln!("cold Restart kept the confirmed Claude conversation");
}

/// The literal /clear prompt kept the history. The explicit Clear action
/// must retire it and keep the adapter alive for the new conversation.
pub(crate) async fn isolated_clear(handle: DirectAgentHandle) {
    let adapter = handle.pinned_child_root().unwrap().unwrap();
    let (_, _, seen, _) = handle.attach().unwrap();
    handle
        .viewer_input(seen, DirectAgentInput::NewConversation)
        .unwrap();
    until_core(&handle, "a checkpointed Claude reset", |core| {
        core.unconfirmed
            && !core.opening_unsaved()
            && !core.withdraw_capture
            && core.driver.pending_change(&core.plan).is_none()
            && !said(&core.transcript_events()).contains("cold complete")
    })
    .await;
    assert!(handle.reading().conversation.is_none());
    assert_eq!(
        handle.pinned_child_root().unwrap().unwrap().pid,
        adapter.pid
    );
}

/// The supervisor tried Restart since Clear. Its refusal must leave
/// this Query usable. The new session ID must survive a cold restart.
pub(crate) async fn isolated_after_clear(handle: DirectAgentHandle, conversation: &str) -> String {
    let (_, _, seen, _) = handle.attach().unwrap();
    let mut input = identified("proof-five");
    let DirectAgentInput::SendPrompt { text, .. } = &mut input else {
        unreachable!()
    };
    *text = "proof-five".into();
    handle.viewer_input(seen, input).unwrap();
    until_core(&handle, "the first answer after Clear", |core| {
        said(&core.transcript_events()).contains("new conversation complete")
    })
    .await;
    until(&handle, "idle after Clear", |s| {
        session(s) == SessionStatus::Idle
    })
    .await;
    let saved = handle.reading().conversation.expect("post-clear session");
    assert_ne!(saved, conversation);
    saved
}

/// Run the same action on the resumed Query and on the conversation
/// confirmed after Clear. The provider checks which summary the next
/// prompt carries. Check the meter before that prompt can replace it.
pub(crate) async fn isolated_compact(handle: &DirectAgentHandle, conversation: &str, phase: &str) {
    use farhelm_proto::direct_agent::{CompactStatus, ContextSource};

    let (DirectAgentOutput::Snapshot(view), _, seen, _) = handle.attach().unwrap() else {
        unreachable!()
    };
    assert!(view.meta.compact_supported, "Compact unavailable {phase}");
    handle
        .viewer_input(
            seen,
            DirectAgentInput::Compact {
                request_id: phase.into(),
                run: view.run,
                conversation: view.conversation,
            },
        )
        .unwrap();
    until_core(handle, "manual Claude compaction", |core| {
        core.driver
            .view()
            .meta
            .compact
            .is_some_and(|op| op.request_id == phase && op.status != CompactStatus::Running)
    })
    .await;
    let (DirectAgentOutput::Snapshot(view), _, seen, _) = handle.attach().unwrap() else {
        unreachable!()
    };
    assert_eq!(
        view.meta.compact.unwrap().status,
        CompactStatus::Succeeded,
        "{phase}, recent events: {:?}",
        &view.transcript[view.transcript.len().saturating_sub(5)..]
    );
    let context = view.meta.context.expect("Claude summary after Compact");
    assert_eq!(context.source, ContextSource::ClaudeEstimate);
    assert!(context.used > 0, "{context:?}");
    assert_eq!(handle.reading().conversation.as_deref(), Some(conversation));
    eprintln!("Compact {phase} succeeded with {context:?}");

    let mut input = identified(&format!("continue-{phase}"));
    let DirectAgentInput::SendPrompt { text, .. } = &mut input else {
        unreachable!()
    };
    *text = format!("continue-{phase}");
    handle.viewer_input(seen, input).unwrap();
    let answer = format!("continued-{phase}");
    until_core(handle, "answer after Compact", |core| {
        said(&core.transcript_events()).contains(&answer)
    })
    .await;
    until(handle, "idle after Compact follow-up", |s| {
        session(s) == SessionStatus::Idle
    })
    .await;
    assert_eq!(handle.reading().conversation.as_deref(), Some(conversation));
}

/// Check the pane after a second cold start. The provider independently
/// checks that only the conversation started after Clear survived.
pub(crate) async fn isolated_resume_after_clear(handle: DirectAgentHandle, saved: &str) {
    until(&handle, "cold startup after Clear", |s| {
        session(s) == SessionStatus::Idle
    })
    .await;
    let (_, _, seen, _) = handle.attach().unwrap();
    let listener = isolated_listener().await;
    let mut input = identified("proof-six");
    let DirectAgentInput::SendPrompt { text, .. } = &mut input else {
        unreachable!()
    };
    *text = "proof-six".into();
    handle.viewer_input(seen, input).unwrap();
    let (_, socket) = isolated_approve_bash(&handle, listener).await;
    until_core(&handle, "cold answer after Clear", |core| {
        let transcript = said(&core.transcript_events());
        transcript.contains("new conversation complete")
            && transcript.contains("continued-after-clear")
            && !transcript.contains("continued-before-clear")
            && transcript.contains("resumed after clear")
            && !transcript.contains("cold complete")
            && !transcript.contains("first complete")
    })
    .await;
    until(&handle, "only the background command remains", |s| {
        s.core
            .as_ref()
            .is_some_and(|c| c.turn.is_none() && c.has_background_work)
    })
    .await;
    assert_eq!(handle.reading().conversation.as_deref(), Some(saved));
    eprintln!("cold Restart resumed only the post-clear exchange");
    isolated_reconnect_during_clear(&handle).await;
    isolated_echo(&handle, socket, "Clear and reconnect").await;
}

/// Hold the adapter between the host accepting Clear and Claude seeing it.
/// Otherwise a reconnect could easily test only the already reset state.
async fn isolated_reconnect_during_clear(handle: &DirectAgentHandle) {
    struct Paused(crate::hosts::terminal::ProcessRoot);
    impl Drop for Paused {
        fn drop(&mut self) {
            if self.0.recheck() == Ok(Some(self.0)) {
                // SAFETY: Only the pinned adapter in the proof's private PID
                // namespace. Resume it on assertion failure too.
                unsafe { libc::kill(self.0.pid as libc::pid_t, libc::SIGCONT) };
            }
        }
    }

    let (_, mut live, seen, _) = handle.attach().unwrap();
    let adapter = handle.pinned_child_root().unwrap().unwrap();
    assert!(adapter.pid > 1);
    // SAFETY: The host pins this live child, and this container owns it.
    assert_eq!(
        unsafe { libc::kill(adapter.pid as libc::pid_t, libc::SIGSTOP) },
        0
    );
    let paused = Paused(adapter);
    until_core(handle, "stopped adapter", |_| {
        #[cfg(target_os = "linux")]
        return std::fs::read_to_string(format!("/proc/{}/status", adapter.pid))
            .unwrap()
            .contains("State:\tT");
        #[cfg(not(target_os = "linux"))]
        std::process::Command::new("/bin/ps")
            .args(["-o", "state=", "-p", &adapter.pid.to_string()])
            .output()
            .unwrap()
            .stdout
            .starts_with(b"T")
    })
    .await;
    handle
        .viewer_input(seen, DirectAgentInput::NewConversation)
        .unwrap();
    assert!(handle.delivered(WAIT).await);
    let stored = take_over_and_read_stored_driver(handle.socket()).await;
    assert!(stored["clearing"]["id"].is_string());
    assert!(handle.restart_decision().unconfirmed);
    assert!(handle.reading().conversation.is_none());
    until_readopted(&mut live).await;
    until(handle, "connected after takeover", |s| {
        s.link == Link::Connected
    })
    .await;
    until_core(handle, "adopted pending Clear", |c| {
        c.unconfirmed && !c.withdraw_capture && c.driver.pending_change(&c.plan).is_some()
    })
    .await;
    drop(paused);
    until_core(handle, "reset with a background warning", |c| {
        c.unconfirmed
            && !c.opening_unsaved()
            && !c.withdraw_capture
            && c.driver.pending_change(&c.plan).is_none()
            && c.transcript.events().any(|event| {
                matches!(event,
                DirectAgentOutput::Notice { kind: NoticeKind::Warning, text }
                if text.contains("Background work from the previous conversation"))
            })
    })
    .await;
    assert_eq!(handle.pinned_child_root().unwrap(), Some(adapter));
    assert!(handle.reading().conversation.is_none());
}

/// Exercise every ACP fixture introduced through the split turn.
async fn adopts_acp_goldens(format: u16) {
    adopts_golden_launches_and_clears(format).await;
    adopts_golden_settings(format).await;
    adopts_golden_after_gap(format).await;
    adopts_golden_questions(format).await;
    let split = host("exec cat >/dev/null", golden_blob(format, "split")).await;
    let handle = DirectAgentHandle::start(split.config.clone());
    until_core(&handle, "both outstanding split prompts", |core| {
        core.record.unread() == 2 && core.undelivered.contains("lost")
    })
    .await;
    handle.close();
    drop(split.dir);
}

/// Adopt golden `questions` and `question-answer` blobs, as
/// [`format_eight_golden_checkpoints_are_adopted`] specifies.
async fn adopts_golden_questions(format: u16) {
    let asking = host("exec cat >/dev/null", golden_blob(format, "questions")).await;
    let handle = DirectAgentHandle::start(asking.config.clone());
    until(&handle, "the golden questions' adoption", |status| {
        status.link == Link::Connected && session(status) == SessionStatus::Waiting
    })
    .await;
    let (snapshot, _, _, _) = handle.attach().expect("attach");
    let DirectAgentOutput::Snapshot(state) = snapshot else {
        panic!("a snapshot")
    };
    let asked: Vec<_> = state
        .pending_questions
        .iter()
        .map(|form| {
            (
                form.request_id.as_str(),
                form.message.as_str(),
                form.tool_call.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        asked,
        [
            (
                "q0123456789abcdef-1",
                "How should the export work?",
                Some("c0123456789abcdef-0")
            ),
            ("q0123456789abcdef-2", "Anything else?", None),
        ]
    );
    handle.close();
    drop(asking.dir);

    let answered = host(
        r#"while IFS= read -r line; do
  case "$line" in
    *'"action":"accept"'*) ;;
    *) continue ;;
  esac
  case "$line" in
    *'"id":"ask-1"'*) ;;
    *) continue ;;
  esac
  case "$line" in
    *'"file_format":"csv-v2"'*)
      echo '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"got the answer"}}}}' ;;
  esac
done"#,
        golden_blob(format, "question-answer"),
    )
    .await;
    let handle = DirectAgentHandle::start(answered.config.clone());
    until_core(&handle, "the agent to be sent the saved answer", |core| {
        said(&transcript_of(&core.snapshot())).contains("got the answer")
    })
    .await;
    handle.close();
    drop(answered.dir);
}

/// Format 5's accepted switch names the journal position of the reply.
/// A launch checkpoint at offset zero would correctly fail adoption as
/// a choice from the future. Give the host a prefix long enough for that
/// position and store the unchanged golden at its end. The runtime never
/// reads the padding, only the checkpoint that supersedes it.
async fn switched_host(format: u16) -> Host {
    use crate::hosts::agent_client::{AgentEvent, CheckpointReply};

    let blob = golden_blob(format, "switched");
    if format == 4 {
        return host("exec cat >/dev/null", blob).await;
    }
    let switched = host("printf '%4096s' ' '; exec cat >/dev/null", launch(None)).await;
    let (mut writer, _) =
        AgentConnection::connect_with(&switched.config.socket, ClientDeadlines::default())
            .await
            .expect("connect to the fixture host");
    writer.start_read(0).await.expect("read the prefix");
    tokio::time::timeout(WAIT, async {
        loop {
            if let AgentEvent::Output { offset, data, .. } =
                writer.next_event().await.expect("journal prefix")
                && offset + data.len() as u64 == 4096
            {
                break;
            }
        }
    })
    .await
    .expect("the host journaled the whole prefix");
    let stored = writer
        .checkpoint(4096, blob, &mut |_| {})
        .await
        .expect("store the switch");
    assert!(
        matches!(stored, CheckpointReply::Accepted { .. }),
        "{stored:?}"
    );
    switched
}

/// Exercise both an accepted switch and ones whose replies arrive only
/// after adoption, from every format that can store those choices.
async fn adopts_golden_settings(format: u16) {
    let switched = switched_host(format).await;
    let handle = DirectAgentHandle::start(switched.config.clone());
    until(&handle, "the switched conversation", |status| {
        status.link == Link::Connected && session(status) == SessionStatus::Idle
    })
    .await;
    let choices = handle.settled_config_overrides().expect("accepted switch");
    assert_eq!(choices.model.as_deref(), Some("flash"));
    assert_eq!(choices.effort, None);
    handle.close();
    drop(switched.dir);

    // Both requests have reached stdin. Only their answers are missing.
    // The pending switch already reads Idle, so wait for the pair itself.
    for (name, model, effort) in [
        ("pending", "flash", None),
        ("fallback", "pro", Some("high")),
    ] {
        let agent = host(
            r#"echo '{"jsonrpc":"2.0","id":2,"result":{}}'
exec cat >/dev/null"#,
            golden_blob(format, name),
        )
        .await;
        let handle = DirectAgentHandle::start(agent.config.clone());
        until_core(&handle, name, |core| {
            core.settled_config_overrides().is_some_and(|pair| {
                pair.model.as_deref() == Some(model) && pair.effort.as_deref() == effort
            })
        })
        .await;
        handle.close();
        drop(agent.dir);
    }
}

/// Only adoption can compare a saved choice to the host's offset. A
/// valid body from later in the stream at offset zero must be refused
/// before its settings can suppress later writes.
#[tokio::test(flavor = "multi_thread")]
async fn a_saved_switch_cannot_be_ahead_of_its_checkpoint() {
    let mut core = switched_to_b();
    assert!(
        core.settled_config_overrides()
            .expect("accepted B")
            .accepted_at
            > 0
    );
    let host = host(
        "exec cat >/dev/null",
        checkpoint::encode(core.checkpoint_body()),
    )
    .await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the offset refusal", |status| {
        matches!(&status.link,
            Link::Unavailable { stopped: Some(Stopped::DamagedCheckpoint), reason, .. }
            if reason.contains("newer than the checkpoint"))
    })
    .await;
    assert_eq!(handle.settled_config_overrides(), None);
    handle.close();
    drop(host.dir);
}

/// Why: R-HADPJ: a checkpoint this build cannot read must leave the live
/// host exactly as it was: not stopped, not overwritten, so a build that
/// can read it adopts it later.
///
/// Specified: the runtime reports the host unavailable without retrying,
/// as one a newer Farhelm wrote (a format past this build's); the host
/// still runs its child and still holds its original checkpoint.
/// The refused viewer learns about the newer save and the cost of Delete,
/// while the format number stays in the supervisor diagnostic. Once
/// closed, the runtime's task publishes a closed link that still says the
/// host was refused, so the session goes on reading Unknown rather than
/// whatever its record holds (R-N0Z5E).
#[tokio::test(flavor = "multi_thread")]
async fn an_unreadable_checkpoint_leaves_the_host_alone() {
    let host = host(
        "exec cat >/dev/null",
        b"FHDA\x00\x17from the future".to_vec(),
    )
    .await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the refusal", |status| {
        matches!(
            &status.link,
            Link::Unavailable { stopped: Some(Stopped::NewerCheckpoint), reason, .. } if reason.contains("format 23")
        )
    })
    .await;
    let refusal = handle.attach().expect_err("the newer save cannot be read");
    assert!(refusal.lasting_refusal && !refusal.gone);
    assert!(
        refusal
            .message
            .starts_with("A newer version of Farhelm saved")
    );
    assert!(refusal.message.contains("update Farhelm on this host"));
    let (_, advice) = refusal
        .message
        .split_once("Delete removes the session and its Farhelm history.")
        .expect("warn before suggesting Delete");
    assert!(advice.contains("try deleting it"));
    assert!(!refusal.message.contains("checkpoint") && !refusal.message.contains("22"));
    let (_connection, info) =
        AgentConnection::connect_with(&host.config.socket, ClientDeadlines::default())
            .await
            .expect("the host still answers");
    assert_eq!(info.checkpoint_seq, 1, "its checkpoint was not replaced");
    assert_eq!(info.child_exit, None, "its child still runs");
    handle.close();
    until(&handle, "the task to notice the close", |status| {
        matches!(status.link, Link::Closed { .. })
    })
    .await;
    assert!(handle.status().refused_for_good());
    drop(host.dir);
}

/// Why: the brief's decision on pipe closure: a live agent that closes its
/// stdout can never be spoken to again, so the session must read as an
/// error with what the agent said, rather than idle forever.
///
/// Specified: stdout closed while the child runs reads Error, saying so,
/// with the agent's last stderr line in the detail.
#[tokio::test(flavor = "multi_thread")]
async fn a_closed_protocol_stream_is_an_error_with_an_excerpt() {
    let host = host(
        "echo 'auth failed: no token' >&2; exec 1>&-; exec cat >/dev/null",
        launch(None),
    )
    .await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the error", |status| {
        matches!(
            session(status),
            SessionStatus::Error { detail, .. }
                if detail.starts_with(CLOSED_OUTPUT_RUNNING)
                    && detail.contains("auth failed")
        )
    })
    .await;
    handle.close();
    drop(host.dir);
}

/// Why: an agent that stops reading its input while its session opens
/// can never finish the handshake; without a live agent's host refusing
/// the write, a core-level test cannot show that the runtime's loop wakes
/// for the grace and publishes the failure (`CONTRACT.md`, R-650Q4).
///
/// Specified: an agent that reads `initialize`, closes its stdin, answers,
/// and keeps running with its stdout open has its `session/new` discarded
/// by the host, and its session reads Error saying it stopped reading its
/// input, with nothing flagged as an early end.
#[tokio::test(flavor = "multi_thread")]
async fn a_live_agent_that_stops_reading_its_input_fails_its_start() {
    let host = host(
        r#"read -r line; exec 0<&-; echo '{"jsonrpc":"2.0","id":0,"result":{}}'; exec sleep 100000"#,
        launch(None),
    )
    .await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the failed start", |status| {
        let early = status
            .core
            .as_ref()
            .is_some_and(|core| core.ended_before_opening);
        !early
            && matches!(
                session(status),
                SessionStatus::Error { detail, .. }
                    if detail.starts_with(super::INPUT_CLOSED_BEFORE_OPENING)
            )
    })
    .await;
    handle.close();
    drop(host.dir);
}

/// Exercise Stop precedence against the runtime's actual flag on adoption.
/// Older supervisors saved different words for the same exit, and the
/// status reader must recognize both before attaching stderr.
pub(crate) fn adopted_early_ends() -> [CoreStatus; 2] {
    let mut run = core();
    run.begin(1);
    run.on_output(run.offset(), Stream::Stderr, b"zsh: terminated\n", 2);
    run.on_exited(ChildExit::Signal(15), 3, false);
    assert_eq!(run.error.as_deref(), Some(ENDED_BEFORE_OPENING));
    [ENDED_BEFORE_OPENING, LEGACY_ENDED_BEFORE_OPENING].map(|reason| {
        let mut body = run.checkpoint_body();
        body.runtime.error = Some(reason.to_owned());
        let status = from_checkpoint(body, run.offset()).status();
        assert!(status.ended_before_opening, "{reason}");
        let detail = status.error.as_deref().expect("startup error");
        assert!(
            detail.starts_with(reason) && detail.ends_with("zsh: terminated"),
            "{detail}"
        );
        status
    })
}

/// Why: a user's Stop during startup ends the agent the same way an agent
/// dying there does, and the session status tells the two apart only by the
/// runtime's flag on this report (R-158VX, R-BDDCN). The listed report quotes
/// the agent's last stderr lines, and a login shell or an agent being killed
/// usually prints something, so a ranking keyed on the listed text missed it
/// in the round that first fixed the Stop case.
///
/// Specified: an agent that writes to stderr and exits before its protocol
/// session opens reads Error, with the early-end report followed by its stderr
/// line, and its core status flags the report as an early end.
#[tokio::test(flavor = "multi_thread")]
async fn an_early_end_is_flagged_whatever_stderr_it_quotes() {
    let host = host(
        "echo 'zsh: killed before it opened' >&2; exit 3",
        launch(None),
    )
    .await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the flagged early end", |status| {
        let flagged = status
            .core
            .as_ref()
            .is_some_and(|core| core.ended_before_opening);
        flagged
            && matches!(
                session(status),
                SessionStatus::Error { detail, .. }
                    if detail.starts_with(super::ENDED_BEFORE_OPENING)
                        && detail.contains("zsh: killed before it opened")
            )
    })
    .await;
    handle.close();
    drop(host.dir);
}

/// Why: R-05KGH: a viewer attached to a runtime that re-adopts its host
/// holds events the replay after the stored checkpoint repeats; it must be
/// ended, and attach again from the new core's snapshot, rather than show
/// them twice.
///
/// Specified: when another client takes the host over (which ends the
/// runtime's connection) and the runtime adopts the host again, the live
/// receiver of a viewer attached before closes; attaching again works.
#[tokio::test(flavor = "multi_thread")]
async fn a_readoption_ends_its_viewers() {
    let host = host(SH_AGENT, launch(None)).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the session to open", |status| {
        session(status) == SessionStatus::Idle
    })
    .await;
    let (_, mut live, _, _) = handle.attach().expect("attach");
    let takeover = AgentConnection::connect_with(&host.config.socket, ClientDeadlines::default())
        .await
        .expect("take the host over");
    drop(takeover);
    let ended = tokio::time::timeout(WAIT, async {
        loop {
            match live.recv().await {
                Err(broadcast::error::RecvError::Closed) => return,
                // Events the old connection still delivered, if any.
                Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
            }
        }
    })
    .await;
    assert!(ended.is_ok(), "the viewer was not ended by the re-adoption");
    until(&handle, "re-adoption", |status| {
        status.link == Link::Connected && session(status) == SessionStatus::Idle
    })
    .await;
    assert!(handle.attach().is_ok());
    handle.close();
    drop(host.dir);
}

/// Why: a runtime that finds its host unusable (here, holding a checkpoint
/// a newer Farhelm wrote) never reads it again, so no re-adoption will
/// replace the core it served. Its viewers used to stay attached to a
/// stream that never moved, and new attaches were handed that stale
/// snapshot and a dead channel instead of being refused (R-05KGH,
/// R-ZE9PQ).
///
/// Specified: when another client stores a checkpoint this build cannot
/// read and lets go, the runtime stops for good with the newer-checkpoint
/// reason; a viewer attached before then has its receiver closed, a new
/// attach is refused with that reason, the session reads Unknown, and the
/// published status still holds the core's last report.
#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_becomes_unusable_ends_its_viewers() {
    let host = host(SH_AGENT, launch(None)).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the session to open", |status| {
        session(status) == SessionStatus::Idle
    })
    .await;
    let (_, mut live, _, _) = handle.attach().expect("attach");
    let (mut takeover, info) =
        AgentConnection::connect_with(&host.config.socket, ClientDeadlines::default())
            .await
            .expect("take the host over");
    let stored = takeover
        .checkpoint(
            info.end,
            b"FHDA\x00\x17from the future".to_vec(),
            &mut |_| {},
        )
        .await
        .expect("the host answers the checkpoint");
    assert!(
        matches!(
            stored,
            crate::hosts::agent_client::CheckpointReply::Accepted { .. }
        ),
        "premise: the newer checkpoint is stored: {stored:?}"
    );
    drop(takeover);
    until(&handle, "the refusal", |status| {
        matches!(
            &status.link,
            Link::Unavailable {
                stopped: Some(Stopped::NewerCheckpoint),
                ..
            }
        )
    })
    .await;
    let ended = tokio::time::timeout(WAIT, async {
        loop {
            match live.recv().await {
                Err(broadcast::error::RecvError::Closed) => return,
                Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
            }
        }
    })
    .await;
    assert!(ended.is_ok(), "the viewer was not ended");
    let refusal = handle.attach().expect_err("a new attach is refused");
    assert!(
        refusal.lasting_refusal && refusal.message.contains("update Farhelm on this host"),
        "{}",
        refusal.message
    );
    let status = handle.status();
    assert_eq!(session(&status), SessionStatus::Unknown);
    assert!(
        status.core.is_some(),
        "the published status keeps the core's last report (its YOLO latch, R-3CZP5)"
    );
    handle.close();
    drop(host.dir);
}

/// Why: a host that goes away (killed, or ended by another client) sends
/// no more events, and no re-adoption will replace the runtime's channel.
/// Its viewers used to wait on that channel forever, never told the host
/// was gone, and an attach could still be handed the old snapshot
/// (R-05KGH, R-ZE9PQ). The run goes with them: a Restart of a session
/// whose host is gone starts with no transcript (R-BQ832; host_launch
/// R-KTME5), and the session still reads Exited (R-N0Z5E).
///
/// Specified: when the host is shut down under a runtime with an attached
/// viewer, the runtime reads the host as gone, the viewer's live receiver
/// closes, a new attach is refused, the session reads Exited, and a
/// Restart would carry no transcript and no conversation.
#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_goes_away_ends_its_viewers_and_drops_the_run() {
    let host = host(SH_AGENT, launch(Some("hello"))).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the launch turn to finish", |status| {
        session(status) == SessionStatus::Idle
    })
    .await;
    let (snapshot, mut live, _, _) = handle.attach().expect("attach");
    let shown = transcript_of(&snapshot);
    assert!(
        !shown.is_empty(),
        "premise: the viewer was shown a transcript"
    );
    let ended = AgentConnection::connect_with(&host.config.socket, ClientDeadlines::default())
        .await
        .expect("take the host over")
        .0
        .shutdown()
        .await
        .expect("end the agent host");
    assert!(
        ended,
        "premise: the host acknowledged its shutdown (if not, the runtime may have \
         reconnected and taken the host back before it was sent)"
    );
    until(&handle, "the runtime to read its host as gone", |status| {
        status.host_missing()
    })
    .await;
    let closed = tokio::time::timeout(WAIT, async {
        loop {
            match live.recv().await {
                Err(broadcast::error::RecvError::Closed) => return,
                Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
            }
        }
    })
    .await;
    assert!(closed.is_ok(), "the viewer was not ended");
    let refusal = handle.attach().expect_err("a new attach is refused");
    assert!(refusal.message.contains("gone"), "{}", refusal.message);
    assert!(
        matches!(session(&handle.status()), SessionStatus::Exited { .. }),
        "a gone host reads Exited"
    );
    let carried = handle.carried_run();
    assert!(carried.transcript.is_empty(), "{:?}", carried.transcript);
    assert_eq!(carried.conversation, None);
    handle.close();
    drop(host.dir);
}

/// Why: a closed runtime serves nobody; a viewer left attached would wait
/// on a stream that never moves again instead of seeing the session end.
///
/// Specified: a viewer's live receiver closes when the runtime is closed.
#[tokio::test(flavor = "multi_thread")]
async fn closing_the_runtime_ends_its_viewers() {
    let host = host(SH_AGENT, launch(None)).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the session to open", |status| {
        session(status) == SessionStatus::Idle
    })
    .await;
    let (_, mut live, _, _) = handle.attach().expect("attach");
    handle.close();
    let ended = tokio::time::timeout(WAIT, live.recv()).await.expect("ends");
    assert!(matches!(ended, Err(broadcast::error::RecvError::Closed)));
    drop(host.dir);
}

/// Take session host `socket` over, which ends the connection of the
/// runtime that holds it, and return the driver state of the checkpoint
/// the host has stored. The takeover's connection is dropped on return, so
/// the runtime adopts the host again from that very checkpoint.
async fn take_over_and_read_stored_driver(socket: &std::path::Path) -> serde_json::Value {
    let (mut takeover, info) = AgentConnection::connect_with(socket, ClientDeadlines::default())
        .await
        .expect("take the host over");
    takeover
        .start_read(info.checkpoint_offset)
        .await
        .expect("read the stored checkpoint");
    let Ok(crate::hosts::agent_client::AgentEvent::Checkpoint { blob, .. }) =
        takeover.next_event().await
    else {
        panic!("the stream starts with the checkpoint");
    };
    crate::direct_agent::checkpoint::decode(&blob)
        .expect("decodes")
        .driver
}

/// Wait until a viewer's live receiver closes, which a runtime does when
/// it adopts its host again (R-05KGH): only after that does a Connected
/// status describe the new core rather than the one the lost connection
/// left.
async fn until_readopted(live: &mut broadcast::Receiver<DirectEventBatch>) {
    let ended = tokio::time::timeout(WAIT, async {
        loop {
            match live.recv().await {
                Err(broadcast::error::RecvError::Closed) => return,
                Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
            }
        }
    })
    .await;
    assert!(ended.is_ok(), "the runtime did not adopt the host again");
}

/// Why: R-P951M (`CONTRACT.md`, R-3CZP5): observed YOLO latches for the
/// run, and only a supervisor restart clears it. Every adoption rebuilds
/// the core from the stored checkpoint, a reconnect within one supervisor
/// included, so the reconnect must keep the latch the checkpoint saved
/// even though the mode it records as current asks; a regression here
/// drops the session list's YOLO marker whenever the connection blips.
/// The other way round, the clear reaches the host only with the next
/// checkpoint, up to the checkpoint interval after the adoption; a
/// connection lost before then is restored from the earlier supervisor's
/// checkpoint, and without a second clear the marker would come back for
/// the rest of the run.
///
/// Specified: a run that switched to an unrestricted mode and back reads
/// latched; once a checkpoint taken after that is stored (the premise,
/// read from the host: latch saved, current mode `default`), a takeover
/// that ends the runtime's connection and its re-adoption leave the run
/// latched, though the runtime is a starting supervisor's; a second
/// starting supervisor's runtime adopting the host reads unlatched, and
/// still reads unlatched after a takeover and re-adoption that come before
/// it stored any checkpoint (the premise, read from the host: the stored
/// checkpoint still holds the latch). That runtime's checkpoint interval
/// is an hour, and nothing else in that phase forces a checkpoint (no
/// input, little output), so the takeover comes before its first
/// checkpoint by construction, however loaded the machine; the premise
/// still says so if that ever stops holding. The first phase's latch
/// reaches the host through the prompt's write-ahead checkpoint, not
/// the interval, so it keeps the production one.
#[tokio::test(flavor = "multi_thread")]
async fn the_yolo_latch_survives_a_lost_connection_and_a_supervisor_restart_clears_it() {
    let latched =
        |handle: &DirectAgentHandle| handle.status().core.is_some_and(|core| core.yolo_latched);
    let host = host(FLIP_AGENT, launch(Some("flip"))).await;
    let config = RuntimeConfig {
        after_supervisor_start: true,
        ..host.config.clone()
    };
    let handle = DirectAgentHandle::start(config.clone());
    until(&handle, "the flip's turn to end, latched", |status| {
        session(status) == SessionStatus::Idle
            && status.core.as_ref().is_some_and(|core| core.yolo_latched)
    })
    .await;
    // A prompt is checkpointed before it is sent, so once it is delivered
    // the stored checkpoint holds the latch and the mode switched back.
    handle
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "again".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect("prompt");
    assert!(handle.delivered(WAIT).await);
    let (_, mut live, _, _) = handle.attach().expect("attach");

    let saved = take_over_and_read_stored_driver(&host.config.socket).await;
    assert_eq!(saved["yolo"], serde_json::json!(true), "the premise");
    assert_eq!(
        saved["meta"]["current_mode"],
        serde_json::json!("default"),
        "the premise: the recorded mode asks"
    );
    until_readopted(&mut live).await;
    until(&handle, "re-adoption", |status| {
        status.link == Link::Connected && session(status) == SessionStatus::Idle
    })
    .await;
    assert!(latched(&handle), "a reconnect keeps the latch");
    handle.close();

    let restarted = DirectAgentHandle::start(RuntimeConfig {
        checkpoint_interval: Duration::from_secs(3600),
        ..config
    });
    until(
        &restarted,
        "adoption after a supervisor restart",
        |status| status.link == Link::Connected && session(status) == SessionStatus::Idle,
    )
    .await;
    assert!(!latched(&restarted), "a supervisor restart clears it");

    // Before the restarted runtime's first checkpoint, which its interval
    // puts an hour away.
    let (_, mut live, _, _) = restarted.attach().expect("attach");
    let saved = take_over_and_read_stored_driver(&host.config.socket).await;
    assert_eq!(
        saved["yolo"],
        serde_json::json!(true),
        "the premise: the restarted runtime has stored no checkpoint yet"
    );
    until_readopted(&mut live).await;
    until(&restarted, "re-adoption before a checkpoint", |status| {
        status.link == Link::Connected && session(status) == SessionStatus::Idle
    })
    .await;
    assert!(
        !latched(&restarted),
        "a reconnect before the cleared latch is stored keeps it cleared"
    );
    restarted.close();
    drop(host.dir);
}

/// Why: the runtime keeps a diagnostic and, for confirmed problems,
/// a separate explanation for the viewer. An I/O error
/// while checking the socket directory shows nothing about the directory's
/// shape, so calling it refused would send the user after the wrong
/// problem.
///
/// Specified: an I/O error reads "its socket directory cannot be checked"
/// with the error and never "refused"; each refused shape (not a
/// directory, another owner, a mode other than 0700, a socket outside any
/// `agents` directory) reads "its socket directory is refused" with the
/// check's finding.
#[farhelm_testtrace::test]
fn a_socket_directory_reason_tells_an_unreadable_directory_from_a_refused_one() {
    use crate::hosts::HostsDirError;
    let path = || std::path::PathBuf::from("state/agents");
    let io = HostsDirError::Io {
        what: "agent process",
        path: path(),
        source: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
    };
    assert_eq!(io.unsafe_folder(), None);
    let unreadable = socket_dir_reason(&io);
    assert!(
        unreadable.starts_with("its socket directory cannot be checked: ")
            && unreadable.contains("permission denied")
            && !unreadable.contains("refused"),
        "{unreadable}"
    );
    for refused in [
        HostsDirError::NotADirectory {
            what: "agent process",
            path: path(),
        },
        HostsDirError::WrongOwner {
            what: "agent process",
            path: path(),
            owner: 2,
            expected: 1,
        },
        HostsDirError::WrongMode {
            what: "agent process",
            path: path(),
            mode: 0o755,
        },
        HostsDirError::NotInSocketDir {
            what: "agent process",
            path: std::path::PathBuf::from("state/host"),
            dir: "agents",
        },
    ] {
        let remedy = refused.unsafe_folder().expect("the folder needs repair");
        assert!(
            remedy.contains("state") && !remedy.contains("socket"),
            "{remedy}"
        );
        let finding = refused.to_string();
        let reason = socket_dir_reason(&refused);
        assert_eq!(
            reason,
            format!("its socket directory is refused: {finding}")
        );
    }
}

// ---- The pinned child --------------------------------------------------------------

/// A runtime configuration for session-1's agent host of launch 1 at
/// `socket`, starting with what an earlier runtime knew of its run.
pub(crate) fn config_at(socket: std::path::PathBuf, known: KnownRun) -> RuntimeConfig {
    RuntimeConfig {
        socket,
        tag: HostTag {
            session_id: "session-1".to_string(),
            created_ns: crate::hosts::tag::creation_stamp(),
            role: HostRole::Agent {
                generation: 1,
                agent_instance: None,
            },
        },
        kind: AgentKind::AntigravityAcp,
        deadlines: ClientDeadlines::default(),
        after_supervisor_start: false,
        checkpoint_interval: CHECKPOINT_INTERVAL,
        wire_tap: None,
        adoption_gate: None,
        capture: None,
        known,
    }
}

/// Why: a runtime reopened on its host after a Restart that did not
/// complete or a failed Delete replaces one whose host may have died while
/// the agent, having ignored the hangup, runs on. Such a runtime never
/// adopts its host again, so what it was started with is all a later Stop,
/// Restart or Delete has: the pin is the only root for that agent (R-KQHJK,
/// R-SB991), and the choice, the held prompt and what is known of the
/// agent's conversations are otherwise lost (R-K32D7, R-ACCKR, R-3XDE5). A
/// pin can name a pid the kernel has since given to another process, which
/// must never pass for the child.
///
/// Specified: a runtime started on a socket nothing serves (its link reads
/// `Gone`), knowing all of an earlier run, keeps it all as it was, the host
/// process included. It roots at the pinned child while the process table
/// shows that pid with the pinned start identity, and gives no root once the
/// identity at that pid differs.
#[tokio::test(flavor = "multi_thread")]
async fn a_carried_pin_roots_a_runtime_whose_host_is_gone_until_the_identity_changes() {
    let dir = farhelm_teststate::tempdir().expect("state directory");
    let socket = crate::hosts::agents_dir(dir.path()).join(
        crate::hosts::HostName::random()
            .expect("a host name")
            .to_string(),
    );
    // This test's own process stands in for the agent: it certainly runs,
    // and only its start identity is varied.
    let pid = std::process::id();
    let (_, start, _) = crate::procs::read_process(pid)
        .expect("the process table can be read")
        .expect("this process runs");
    let pinned = ProcessRoot { pid, start };
    let reused = ProcessRoot {
        pid,
        start: start + 1,
    };
    let host = HostProcess { pid, start };
    let choice = DirectConfigOverrides {
        model: Some("pro".to_string()),
        effort: None,
        accepted_at: 7,
    };
    let recovery = recovery_with_prompt("held", "still held");
    let named = NamedConversation {
        conversation: "s1".to_string(),
        offset: 9,
        clears: 0,
    };
    for (carried, root) in [(pinned, Some(pinned)), (reused, None)] {
        let handle = DirectAgentHandle::start(config_at(
            socket.clone(),
            KnownRun {
                user_ended: false,
                pinned_child: Some(carried),
                adopted_host: Some(host),
                config_overrides: Some(choice.clone()),
                recovery: recovery.clone(),
                followed: true,
                replaced_launch: false,
                last_named: LastConversation {
                    named: Some(named.clone()),
                    pending_clear: None,
                },
                unread: true,
                continues_none: true,
                refused: false,
            },
        ));
        until(&handle, "the runtime to read its host as gone", |status| {
            status.link == Link::Gone
        })
        .await;
        let kept = handle.known_run();
        assert_eq!(kept.pinned_child, Some(carried), "the pin is kept");
        assert_eq!(
            handle.pinned_child_root(),
            Ok(root),
            "the root for a pin of start {}",
            carried.start
        );
        assert_eq!(kept.adopted_host, Some(host));
        assert_eq!(handle.adopted_process(), Some(host));
        assert_eq!(handle.settled_config_overrides(), Some(choice.clone()));
        assert_eq!(handle.carried_run(), recovery.run);
        assert!(handle.continues_no_conversation());
        assert!(kept.followed && handle.followed_a_run());
        assert_eq!(kept.last_named.named.as_ref(), Some(&named));
        assert!(kept.unread && handle.reading().unread);
        assert_eq!(
            handle.reading().conversation.as_ref(),
            Some(&named.conversation)
        );
    }
}

/// The next client frame on `stream`, with `buf` holding what was read past
/// it, or `None` once the client has closed the connection (a runtime gives
/// a refused connection up and makes a new one): for a stand-in agent host.
async fn read_client_frame(
    stream: &mut tokio::net::UnixStream,
    buf: &mut Vec<u8>,
) -> Option<agent_host::protocol::ClientMessage> {
    use agent_host::protocol::{MAX_FRAME, decode_client, split_frame};
    use tokio::io::AsyncReadExt as _;
    tokio::time::timeout(WAIT, async {
        loop {
            if let Some(frame) = split_frame(buf, MAX_FRAME).expect("a well-formed frame") {
                let consumed = frame.consumed;
                let message = decode_client(frame, 1).expect("a well-formed message");
                buf.drain(..consumed);
                return Some(message);
            }
            if stream.read_buf(buf).await.unwrap_or(0) == 0 {
                return None;
            }
        }
    })
    .await
    .expect("a frame from the client in time")
}

/// A stand-in agent host at a socket, tagged with a given tag, that says a
/// child of the test's choosing still runs, and can be made to stop
/// answering or go at a chosen moment. It reaches what a real host cannot be
/// made to do: report a child no supervisor can pin ([`Self::unpinnable`]),
/// or outlive the shutdown its own failed start asks for.
pub(crate) struct StandInAgentHost {
    /// The accept loop; aborting it stops new connections being served.
    pub(crate) task: tokio::task::JoinHandle<()>,
    /// Set once a client asked the stand-in to shut down, which it confirms
    /// with `Goodbye`: the evidence that a caller ended the host without
    /// first needing its child pinned.
    pub(crate) shut_down: Arc<std::sync::atomic::AtomicBool>,
    /// Set to stop answering: every request is read and left without a
    /// reply from then on, as a suspended host leaves it.
    pub(crate) mute: Arc<std::sync::atomic::AtomicBool>,
}

/// What a [`StandInAgentHost`] does beyond answering the first `Info`, which
/// for most is what it does when a client asks for its output.
#[derive(Clone)]
enum OnRead {
    /// End the connection and go on serving new ones.
    HangUp,
    /// Report one byte still to read, but send these out-of-order records
    /// instead. Each record is a valid frame on its own.
    BrokenReplay(Vec<u8>),
    /// Go for good, having sent this checkpoint and none of the output its
    /// `Info` says follows: a host that dies while a client catches up.
    SendCheckpointAndDie(Vec<u8>),
    /// Send this checkpoint and go on, accepting every later one: a host a
    /// runtime follows. Each connection's first `Info` gets the first of
    /// these answers, and every later one the second.
    Follow(Vec<u8>, [Info; 2]),
    /// Go for good at a connection's second `Info`: a host that dies after
    /// its tag was read and before its child is pinned.
    DieAtSecondInfo,
    /// Publish a caught-up checkpoint, then lose the connection. On
    /// reconnect the host dies in place of its answer to `Info` number
    /// `hang_up_at`. The connect itself asks once. The pin then asks twice
    /// for a running child and once for a reaped one, and its answers
    /// report one more byte.
    LosePin {
        checkpoint: Vec<u8>,
        exit: Option<ChildExit>,
        hang_up_at: usize,
    },
}

impl StandInAgentHost {
    /// [`Self::serve`] with pid 1 for its child, which is never a host's
    /// child and so is never pinned, as when the child's identity cannot be
    /// read.
    pub(crate) fn unpinnable(socket: &std::path::Path, tag: Vec<u8>) -> Self {
        Self::serve(socket, tag, 1)
    }

    /// Bind `socket` and serve every connection on it: `Hello` and every
    /// `Info` are answered (with `tag` and `child_pid`), `Shutdown` is
    /// confirmed and recorded, though the socket stays served, and anything
    /// else ends the connection. Requires a Tokio runtime, and `socket`'s
    /// directory to exist.
    pub(crate) fn serve(socket: &std::path::Path, tag: Vec<u8>, child_pid: u32) -> Self {
        Self::answering(socket, tag, child_pid, OnRead::HangUp)
    }

    /// [`Self::serve`], but a host that names its running child once and is
    /// gone, socket included, when the same client asks again.
    pub(crate) fn dying_before_its_child_is_read(
        socket: &std::path::Path,
        tag: Vec<u8>,
        child_pid: u32,
    ) -> Self {
        Self::answering(socket, tag, child_pid, OnRead::DieAtSecondInfo)
    }

    /// [`Self::serve`], but a host that dies as a client reads its output,
    /// right after its stored `checkpoint`: one byte of output is still to
    /// come, so the client has not caught up, and its socket is gone before
    /// the client can tell.
    fn dying_mid_read(
        socket: &std::path::Path,
        tag: Vec<u8>,
        child_pid: u32,
        checkpoint: Vec<u8>,
    ) -> Self {
        Self::answering(
            socket,
            tag,
            child_pid,
            OnRead::SendCheckpointAndDie(checkpoint),
        )
    }

    fn answering(socket: &std::path::Path, tag: Vec<u8>, child_pid: u32, on_read: OnRead) -> Self {
        use agent_host::protocol::{ClientMessage, HostMessage, Info, StdinState, encode_host};
        use tokio::io::AsyncWriteExt as _;

        let listener = tokio::net::UnixListener::bind(socket).expect("bind the stand-in");
        let shut_down = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let seen = Arc::clone(&shut_down);
        let mute = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let muted = Arc::clone(&mute);
        let path = socket.to_path_buf();
        let end = match on_read {
            OnRead::HangUp
            | OnRead::Follow(..)
            | OnRead::DieAtSecondInfo
            | OnRead::LosePin { .. } => 0,
            OnRead::SendCheckpointAndDie(_) | OnRead::BrokenReplay(_) => 1,
        };
        let task = tokio::spawn(async move {
            let mut first_connection = true;
            loop {
                let (mut stream, _) = listener.accept().await.expect("accept");
                let first = std::mem::take(&mut first_connection);
                let tag = tag.clone();
                let on_read = on_read.clone();
                let path = path.clone();
                let seen = Arc::clone(&seen);
                let muted = Arc::clone(&muted);
                tokio::spawn(async move {
                    let (mut asked, mut seq) = (0, 1);
                    let mut buf = Vec::new();
                    loop {
                        let message = read_client_frame(&mut stream, &mut buf).await;
                        if message.is_some() && muted.load(std::sync::atomic::Ordering::SeqCst) {
                            continue;
                        }
                        if matches!(message, Some(ClientMessage::Info)) {
                            asked += 1;
                        }
                        let reply = match (message, &on_read) {
                            (Some(ClientMessage::Read(_)), OnRead::BrokenReplay(records)) => {
                                stream.write_all(records).await.unwrap();
                                return;
                            }
                            (
                                Some(ClientMessage::Info),
                                OnRead::LosePin {
                                    exit, hang_up_at, ..
                                },
                            ) => {
                                if !first && asked == *hang_up_at {
                                    std::fs::remove_file(&path).expect("take the socket away");
                                    return;
                                }
                                HostMessage::InfoReply(Info {
                                    host_pid: std::process::id(),
                                    child_pid,
                                    tag: tag.clone(),
                                    ..adoption_info(u64::from(!first && asked > 1), *exit)
                                })
                            }
                            (Some(ClientMessage::Info), OnRead::Follow(_, infos)) => {
                                HostMessage::InfoReply(infos[usize::from(asked > 1)].clone())
                            }
                            (Some(ClientMessage::Info), OnRead::DieAtSecondInfo) if asked > 1 => {
                                std::fs::remove_file(&path).expect("take the socket away");
                                return;
                            }
                            (Some(ClientMessage::Read(offset)), OnRead::Follow(blob, _)) => {
                                let blob = blob.clone();
                                HostMessage::CheckpointRecord { seq, offset, blob }
                            }
                            (
                                Some(ClientMessage::Checkpoint { offset, .. }),
                                OnRead::Follow(..),
                            ) => {
                                seq += 1;
                                HostMessage::CheckpointAccepted { seq, offset }
                            }
                            (Some(ClientMessage::Hello { .. }), _) => {
                                HostMessage::Welcome { version: 1 }
                            }
                            (Some(ClientMessage::Info), _) => HostMessage::InfoReply(Info {
                                host_pid: std::process::id(),
                                child_pid,
                                child_exit: None,
                                checkpoint_seq: 1,
                                checkpoint_offset: 0,
                                tail_start: 0,
                                end,
                                input_accepted: 0,
                                input_written: 0,
                                stdin: StdinState::Open,
                                tag: tag.clone(),
                            }),
                            (Some(ClientMessage::Read(_)), _) => {
                                let blob = match on_read {
                                    OnRead::SendCheckpointAndDie(blob) => {
                                        std::fs::remove_file(&path).expect("take the socket away");
                                        blob
                                    }
                                    OnRead::LosePin { checkpoint, .. } => checkpoint,
                                    _ => return,
                                };
                                let record = HostMessage::CheckpointRecord {
                                    seq: 1,
                                    offset: 0,
                                    blob,
                                };
                                let _ = stream.write_all(&encode_host(&record)).await;
                                return;
                            }
                            (Some(ClientMessage::Shutdown), _) => {
                                seen.store(true, std::sync::atomic::Ordering::SeqCst);
                                let _ = stream.write_all(&encode_host(&HostMessage::Goodbye)).await;
                                return;
                            }
                            _ => return,
                        };
                        if stream.write_all(&encode_host(&reply)).await.is_err() {
                            return;
                        }
                    }
                });
            }
        });
        Self {
            task,
            shut_down,
            mute,
        }
    }
}

/// Why: a runtime that reported itself connected without a pinned child
/// would leave Stop, Restart and Delete with no root, so on a launch with
/// no scope they could report the agent's tree cleaned up while its
/// unmarked processes run on (R-KQHJK, R-VWAAM). A host whose child it
/// says runs but which cannot be read must therefore not be adopted, as a
/// terminal host's adoption refuses one (`Unavailability::ChildUnpinned`).
///
/// Specified: against a stand-in agent host whose `Info` carries this
/// session's tag and a checkpoint, and says its child (pid 1, which is
/// never pinned) runs, the runtime's link becomes unavailable and still
/// retrying, with a reason naming the process it could not check (pid 1).
/// It restores no core and holds no pinned child. Attach must explain
/// the failed check without exposing the process ID or suggesting repair.
#[tokio::test(flavor = "multi_thread")]
async fn a_host_whose_running_child_cannot_be_pinned_is_not_adopted() {
    let dir = farhelm_teststate::tempdir().expect("state directory");
    let agents = crate::hosts::ensure_agents_dir(dir.path()).expect("the agent socket directory");
    let socket = agents.join(
        crate::hosts::HostName::random()
            .expect("a host name")
            .to_string(),
    );
    let config = config_at(socket.clone(), KnownRun::default());
    let stand_in = StandInAgentHost::unpinnable(&socket, config.tag.encode().expect("a tag"));

    let handle = DirectAgentHandle::start(config);
    until(
        &handle,
        "the runtime to refuse the unpinnable child",
        |status| {
            matches!(
                &status.link,
                Link::Unavailable { reason, stopped: None, .. }
                    if reason.contains("could not check whether the agent (process 1) is still running")
            )
        },
    )
    .await;
    let status = handle.status();
    assert!(status.core.is_none(), "nothing was restored: {status:?}");
    let refusal = unserved_link(&status);
    assert!(!refusal.lasting_refusal && !refusal.gone);
    assert!(refusal.message.contains("still running"), "{refusal:?}");
    assert!(!refusal.message.contains("process 1"));
    assert_eq!(handle.pinned_child_root(), Ok(None));
    handle.close();
    stand_in.task.abort();
}

/// Why: the host can finish writing a message, or find the agent's stdin
/// closed, while an adoption pins its child. The connection then counts its
/// input as settled and never asks again, so a runtime that settles its
/// record from the older answer would call a message written to stdin
/// undelivered, or leave a lost `/clear` waiting for good (R-650Q4, R-BWGME).
///
/// Specified: against a host whose first `Info` says a message is accepted
/// and not written, every later `Info` calls the prompt written. The agent
/// exits silently, so delivery is uncertain rather than a definite loss.
/// When stdin closed before the write, both warnings for a lost `/clear` appear.
#[tokio::test(flavor = "multi_thread")]
async fn a_message_settled_during_the_child_pin_is_settled_by_the_adoption() {
    let prompt = crate::direct_agent::acp::tests::prompt("read");
    let clear = DirectAgentInput::NewConversation;
    let lost: &[&str] = &[
        "A request to clear the conversation was not delivered: the agent stopped reading its input",
        "The conversation was not cleared: the agent stopped reading its input. \
         This conversation stays open, but the agent can't take more prompts.",
    ];
    for (input, stdin, expected) in [
        (
            prompt,
            StdinState::Open,
            &["A prompt may not have been delivered (\"read\")."][..],
        ),
        (clear, StdinState::Closed, lost),
    ] {
        let mut core = idle_with_history();
        core.on_input(input, 5).expect("an idle session takes it");
        assert!(core.assign(1_000));
        let stored = checkpoint::encode(core.checkpoint_body());
        let (start, bytes) = core.next_unsent().expect("the message");
        let (at, end) = (core.offset(), start + bytes.len() as u64);
        let all_written = stdin == StdinState::Open;
        let written = if all_written { end } else { start };

        let dir = farhelm_teststate::tempdir().expect("state directory");
        let agents = crate::hosts::ensure_agents_dir(dir.path()).expect("the agent directory");
        let socket = crate::hosts::HostName::random()
            .expect("a host name")
            .socket_in(&agents);
        let config = config_at(socket.clone(), KnownRun::default());
        let info = |written, stdin| Info {
            child_pid: std::process::id(),
            checkpoint_seq: 1,
            checkpoint_offset: at,
            end: at,
            tag: config.tag.encode().expect("a tag"),
            ..crate::direct_agent::checkpoint::tests::info(end, written, stdin)
        };
        let infos = [info(start, StdinState::Open), info(written, stdin)];
        let on_read = OnRead::Follow(stored, infos);
        let stand_in = StandInAgentHost::answering(&socket, Vec::new(), 0, on_read);
        let handle = DirectAgentHandle::start(config);
        until(&handle, "the adoption", |s| s.link == Link::Connected).await;
        let warned = with_core(&handle, |core| {
            core.on_exited(ChildExit::Code(0), 9, false);
            warnings(&core.transcript_events())
        });
        assert_eq!(warned, expected, "stdin {stdin:?}");
        handle.close();
        stand_in.task.abort();
        // Or the directory's cleanup takes the stand-in for a live host.
        std::fs::remove_file(&socket).expect("remove the stand-in's socket");
    }
}

// ---- Reading a host's run once ---------------------------------------------------

/// The checkpoint of a run in conversation `s1` that answered nothing yet:
/// its first prompt, `asked`, was sent, its turn asks a permission question,
/// and `waiting` is queued behind that question. For tests of a Restart that
/// finds this run in a host no runtime follows
/// (`service::core::tests::direct_agents`): a queued prompt in a stored
/// checkpoint is otherwise reached only by racing the runtime's own
/// checkpoints.
pub(crate) fn run_checkpoint(asked: &str, waiting: &str) -> Vec<u8> {
    turn_checkpoint(asked, Some(waiting))
}

/// Leave the same open turn either working or waiting on permission.
/// Restart needs consent only for the former, even when it has to read
/// the checkpoint itself to find out which state the agent is in.
pub(crate) fn turn_checkpoint(asked: &str, waiting: Option<&str>) -> Vec<u8> {
    let mut core = core();
    core.begin(1);
    // [`OPENED`] by an agent that can continue a conversation, without which
    // the run would report none.
    let opened = String::from_utf8_lossy(OPENED).replace(
        r#""agentCapabilities":{}"#,
        r#""agentCapabilities":{"loadSession":true}"#,
    );
    stdout(&mut core, opened.as_bytes(), 2);
    all_written(&mut core);
    let send = |core: &mut Core, text: &str, id: &str| {
        core.on_input(
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: text.to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: id.to_string(),
            },
            3,
        )
        .expect("prompt");
        all_written(core);
    };
    send(&mut core, asked, "prompt-1");
    let Some(waiting) = waiting else {
        return checkpoint::encode(core.checkpoint_body());
    };
    // This agent takes prompts mid-turn; a question holds them back.
    stdout(&mut core, PERMISSION_REQUEST, 3);
    send(&mut core, waiting, "prompt-2");
    let run = core.carried_run();
    assert_eq!(
        snapshot_queue(&core),
        [waiting],
        "premise: {waiting:?} waits"
    );
    assert_eq!(run.conversation.as_deref(), Some("s1"), "premise");
    checkpoint::encode(core.checkpoint_body())
}

/// [`SH_AGENT`] continuing a conversation with `session/resume` instead of
/// `session/load`. A load replays the conversation in place of the transcript
/// a Restart carried (R-TK73X), and `SH_AGENT` replays nothing, so a test
/// about what was carried needs an agent that leaves the transcript alone.
pub(crate) fn resuming_agent() -> String {
    let resuming = SH_AGENT
        .replace(
            r#""loadSession":true"#,
            r#""sessionCapabilities":{"resume":{}}"#,
        )
        .replace("session/load", "session/resume");
    assert!(
        resuming.contains(r#""resume":{}"#) && resuming.contains("session/resume"),
        "premise: SH_AGENT still has what this replaces"
    );
    resuming
}

/// An agent in POSIX sh that says `text` in conversation `s1` at once and
/// then only reads: output that follows whatever checkpoint its host was
/// started with.
pub(crate) fn last_words_agent(text: &str) -> String {
    let line = String::from_utf8(agent_says(text)).expect("JSON is UTF-8");
    assert!(!line.contains('\''), "premise: it fits in sh quotes");
    format!("printf '%s\\n' '{line}'; exec cat >/dev/null")
}

/// The newest `Info` of the agent host at `socket`, over a connection of its
/// own that is dropped again. Only for a host nothing else holds: connecting
/// takes a host over.
pub(crate) async fn agent_host_info(socket: &std::path::Path) -> Info {
    AgentConnection::connect_with(socket, ClientDeadlines::default())
        .await
        .expect("the agent host answers")
        .1
}

/// Wait until the agent host at `socket`, which nothing else may hold, has
/// journaled some of its agent's output.
pub(crate) async fn until_agent_host_has_output(socket: &std::path::Path) {
    until_agent_host_has_bytes(socket, 1).await;
}

/// A Restart reads up to the journal's end at adoption. Wait for the
/// bytes the test needs before taking that snapshot.
async fn until_agent_host_has_bytes(socket: &std::path::Path, bytes: u64) {
    let mut end = 0;
    let written = tokio::time::timeout(WAIT, async {
        loop {
            end = agent_host_info(socket).await.end;
            if end >= bytes {
                break;
            }
            // sleep-ok: polling a host for journaled output, which it announces only to a reader; bounded by WAIT
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await;
    assert!(
        written.is_ok(),
        "the host journaled {end} of {bytes} bytes within {WAIT:?}"
    );
}

/// Keep both sides of the test agent's protocol open for the next
/// prompt. `exec cat >/dev/null` would close stdout and the runtime
/// would stop accepting input even though the child is still reading.
const READ_WITH_STDOUT_OPEN: &str = "while IFS= read -r _; do :; done";

/// Restart can recover an older host without ever publishing a runtime
/// for it. Replaying the same journal should explain a real crash but
/// stay quiet about an exit caused by a previous Restart sweep.
#[tokio::test(flavor = "multi_thread")]
async fn settled_host_replay_honors_a_previous_sweep() {
    for swept in [true, false] {
        let host = host("echo prior-run >&2; exit 3", opened_checkpoint("s1")).await;
        until_host_info(&host.config.socket, "the earlier exit", |info| {
            info.child_exit.is_some()
        })
        .await;
        let (connection, info) =
            AgentConnection::connect_with(&host.config.socket, ClientDeadlines::default())
                .await
                .unwrap();
        assert!(matches!(info.child_exit, Some(ChildExit::Code(3))));
        let (run, _) = read_host_run(connection, &info, AgentKind::AntigravityAcp, WAIT, swept)
            .await
            .expect("read prior host");
        assert_eq!(run.transcript.iter().any(|event| matches!(event,
            DirectAgentOutput::Notice {kind: NoticeKind::Error, text} if text.contains("prior-run"))), !swept);
    }
}

/// Restart inspection leaves the request to the runtime. Ordinary
/// adoption settles it before the first viewer sees the conversation,
/// naming the action and the problem with its choices even for older
/// formats that otherwise offer refusal alone.
/// Wait only for connection so we don't wait out a transient Waiting.
#[tokio::test(flavor = "multi_thread")]
async fn an_unusable_saved_request_is_cancelled_before_the_first_snapshot() {
    for format in [8, 9, 10, 11] {
        for input in [DirectAgentInput::NewConversation, identified("now")] {
            let body = ambiguous_permission(idle_with_history(), &[]);
            let blob = if format < 10 {
                checkpoint::tests::before_prompt_record(body, format)
            } else {
                checkpoint::tests::before_permission_history(body, format)
            };
            let host = host(READ_WITH_STDOUT_OPEN, blob).await;
            let (connection, info) =
                AgentConnection::connect_with(&host.config.socket, ClientDeadlines::default())
                    .await
                    .expect("the host answers");
            let (run, _) = read_host_run(connection, &info, AgentKind::AntigravityAcp, WAIT, false)
                .await
                .expect("readable conversation");
            assert_eq!(run.conversation.as_deref(), Some("s1"));
            let after = agent_host_info(&host.config.socket).await;
            assert_eq!(
                (after.checkpoint_seq, after.input_accepted),
                (info.checkpoint_seq, info.input_accepted)
            );

            let handle = DirectAgentHandle::start(host.config.clone());
            until(&handle, "the adoption", |s| s.link == Link::Connected).await;
            let (snapshot, _live, _, _) = handle.attach().expect("attached");
            let DirectAgentOutput::Snapshot(snapshot) = snapshot else {
                panic!("snapshot")
            };
            assert_eq!(session(&handle.status()), SessionStatus::Idle);
            assert!(snapshot.pending_permissions.is_empty());
            assert!(said(&snapshot.transcript).contains("old reply"));
            assert_eq!(
                warnings(&snapshot.transcript),
                [
                    "Farhelm cancelled a pending permission request (Edit notes) \
                     with two choices that send the same answer."
                ],
                "format {format}"
            );
            assert!(snapshot.transcript.iter().any(|event| matches!(
                event,
                DirectAgentOutput::PermissionResolved {
                    outcome: PermissionOutcome::Cancelled,
                    ..
                }
            )));
            assert!(
                !with_core(&handle, |core| core.ended()),
                "premise: live agent"
            );
            handle.input(input).expect("no hidden wait");
            handle.close();
            drop(host.dir);
        }
    }
}

/// A deferred adoption publishes the core before it can cancel a saved
/// request. Only the live loop can finish the job. The agent must see
/// the journal's last answer, the cancellation and the held prompt in
/// that order, then the session must accept a new prompt.
#[tokio::test(flavor = "multi_thread")]
async fn the_live_loop_settles_a_saved_request_after_a_deferred_adoption() {
    let mut source = ready_core();
    all_written(&mut source);
    let mut core = from_checkpoint(ambiguous_permission(source, &["held"]), 0);
    let count = MAX_INTENTS - core.driver.step_bound().messages + 1;
    stdout(&mut core, &flood("r", count), 7);
    assert_eq!(core.intents.len(), count);
    assert!(!core.step_room() && core.driver.has_unsettled_restored());

    // Put one more request in the journal before adoption. The runtime
    // can't send any of the saved replies until it publishes this core,
    // so the line must defer even if the agent reads immediately.
    let tail = String::from_utf8(unserved_request("last")).unwrap();
    let done = String::from_utf8(agent_says("received")).unwrap();
    let script = format!(
        "printf '%s' '{tail}'; head -n {} | tail -n 3 > received; \
         printf '%s\\n' '{done}'; {READ_WITH_STDOUT_OPEN}",
        count + 3
    );
    let host = host(&script, checkpoint::encode(core.checkpoint_body())).await;
    until_host_info(&host.config.socket, "the last request", |info| {
        info.end == tail.len() as u64 && info.child_exit.is_none()
    })
    .await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until_core(&handle, "the agent to receive the held prompt", |core| {
        said(&core.transcript_events()) == "received"
    })
    .await;
    let received = std::fs::read_to_string(host.dir.path().join("received")).unwrap();
    let messages: Vec<serde_json::Value> = received
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(messages.len(), 3);
    assert_eq!(messages[0]["id"], "last");
    assert_eq!(
        messages[1],
        serde_json::json!({"jsonrpc":"2.0","id":"ask-1","result":{"outcome":{"outcome":"cancelled"}}})
    );
    assert_eq!(messages[2]["method"], "session/prompt");
    assert_eq!(messages[2]["params"]["prompt"][0]["text"], "held");
    assert!(
        !with_core(&handle, |core| core.ended()),
        "premise: live agent"
    );
    handle.input(identified("next")).expect("settled");
    handle.close();
    drop(host.dir);
}

/// Why: a core whose record of unsent messages is full stops at the next
/// output line until messages are sent, and reading a host for a Restart
/// sends none (R-PS4ZX, R-BQ832). Waiting for that room would refuse every
/// Restart of such a session for good.
///
/// Specified: the host of a flooding agent that can continue its
/// conversation, left by a runtime that had deferred its output, is read well
/// within the limit, and gives the run's conversation. Reading took no input
/// position and stored no checkpoint.
#[tokio::test(flavor = "multi_thread")]
async fn a_host_whose_output_waits_for_room_is_read_up_to_there() {
    // A run names its conversation only when its agent can continue one.
    let agent = FLOOD_AGENT.replace(
        r#""agentCapabilities":{}"#,
        r#""agentCapabilities":{"loadSession":true}"#,
    );
    assert_ne!(agent, FLOOD_AGENT, "premise: the capability was added");
    let host = host(&agent, launch(None)).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until_core(&handle, "the agent's output to be deferred", Core::deferred).await;
    handle.close();
    until(&handle, "the task to notice the close", |status| {
        matches!(status.link, Link::Closed { .. })
    })
    .await;

    let (connection, info) =
        AgentConnection::connect_with(&host.config.socket, ClientDeadlines::default())
            .await
            .expect("the host answers");
    assert!(
        info.end > info.checkpoint_offset,
        "premise: output is left after the checkpoint"
    );
    let (run, _) = read_host_run(connection, &info, AgentKind::AntigravityAcp, WAIT, false)
        .await
        .expect("a deferred run is read, not waited for");
    assert_eq!(run.conversation.as_deref(), Some("s1"));
    let after = agent_host_info(&host.config.socket).await;
    assert_eq!(
        (after.checkpoint_seq, after.input_accepted),
        (info.checkpoint_seq, info.input_accepted),
        "nothing was stored or sent"
    );
    drop(host.dir);
}

/// A Restart can discover a discard when it reads the host's input
/// offsets and a second loss only when it closes the copy. The user
/// needs one total across both steps, including the original file count.
#[test]
fn a_restart_counts_discarded_and_unsent_prompts_together() {
    let mut core = ready_core();
    all_written(&mut core);
    core.on_input(identified("discarded"), 3).unwrap();
    core.on_input(
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            prompt_id: "unsent".into(),
            synthetic: false,
            text: "second".into(),
            attachments: vec!["/one".into(), "/two".into()],
            recordings: vec![],
        },
        4,
    )
    .unwrap();
    assert!(core.assign(100));
    assert_eq!(core.intents.len(), 2);
    let accepted = core.intents[0].end().unwrap();
    core.prompt_warnings = Some(LossWarnings::default());
    core.reconcile(&crate::direct_agent::checkpoint::tests::info(
        accepted,
        100,
        StdinState::Closed,
    ));
    assert!(core.undelivered.contains("discarded"));
    assert!(core.record.get("unsent").unwrap().open());
    let run = core.finish_host_read(None);
    let notices = warnings(&run.warnings);
    assert_eq!(notices.len(), 3, "{notices:?}");
    assert!(notices[0].contains("go"));
    assert!(notices[1].contains("second"));
    assert_eq!(notices[2], "2 prompts with 2 files may need resending.");
}

/// A Restart that finds an exit in the journal must carry each prompt
/// settled by that exit once. The warning has to survive session/load
/// even when the exit interrupted the previous run's own load.
#[tokio::test(flavor = "multi_thread")]
async fn an_exit_replayed_for_restart_keeps_each_prompt_once() {
    check_exit_before_or_during_load(false).await;
    check_exit_before_or_during_load(true).await;
}

/// A journaled exit can settle the queue before the host reader
/// finishes. Count those warnings once even if no replay ever began.
/// A replay in progress also owes the warnings from before and during
/// the load, but must discard its partial reply.
async fn check_exit_before_or_during_load(during: bool) {
    let [earlier, _, separator, warned] = interrupted_history();
    let history = [earlier, separator];
    let mut core = if during {
        let mut core = loading_core(&[&history[..], std::slice::from_ref(&warned)].concat());
        replay_reply(&mut core, "partial");
        core.notice(NoticeKind::Warning, "during reload".into());
        core
    } else {
        continuing_core(&history, false)
    };
    assert_eq!(core.set_aside.is_some(), during);
    all_written(&mut core);
    for id in ["one", "two", "three"] {
        core.on_input(identified(id), 3).unwrap();
    }
    assert_eq!(snapshot_queue(&core), ["go"; 3]);
    let host = host("exit 0", checkpoint::encode(core.checkpoint_body())).await;
    until_host_info(
        &host.config.socket,
        "the exit after the checkpoint",
        |info| info.child_exit.is_some(),
    )
    .await;
    let (connection, info) =
        AgentConnection::connect_with(&host.config.socket, ClientDeadlines::default())
            .await
            .unwrap();
    assert!(info.child_exit.is_some());
    let (run, reading) = read_host_run(connection, &info, AgentKind::AntigravityAcp, WAIT, false)
        .await
        .unwrap();
    assert_eq!(reading.status.agent_running(), Some(false));
    assert!(warnings(&run.transcript).is_empty());
    assert!(said(&run.transcript).is_empty());
    let notes = warnings(&run.warnings);
    let prompt_notes = if during {
        assert_eq!(&notes[..2], ["a prompt was not delivered", "during reload"]);
        &notes[2..]
    } else {
        &notes[..]
    };
    assert_eq!(prompt_notes.len(), 4, "one per prompt and a summary");
    assert!(prompt_notes[..3].iter().all(|note| note.contains("go")));
    assert!(prompt_notes[3].contains("3 prompts"));
    let (record, list) = run.prompts.as_ref().unwrap();
    assert_eq!(record.accepted, 3);
    assert_eq!(
        list.0
            .iter()
            .map(|p| p.prompt_id.as_str())
            .collect::<Vec<_>>(),
        ["one", "two", "three"]
    );
    assert!(
        list.0
            .iter()
            .all(|p| p.text.as_deref() == Some("go") && !p.uncertain)
    );
    let mut loaded = restart_from(run.clone());
    assert_eq!(warnings(&loaded.transcript_events()), notes);
    assert!(said(&loaded.transcript_events()).is_empty());
    assert_eq!(loaded.undelivered, *list);
    assert!(
        loaded
            .take_fresh()
            .iter()
            .all(|e| !matches!(e, DirectAgentOutput::UserPrompt { .. }))
    );
    let after = agent_host_info(&host.config.socket).await;
    assert_eq!(
        (after.input_accepted, after.checkpoint_seq),
        (info.input_accepted, info.checkpoint_seq)
    );
}

/// Adopt the initial checkpoint before initialize. Leave the opening
/// unanswered so a test can interrupt it or supply a replay.
fn opening_restart(run: CarriedRun, target: &str, resume: bool) -> Core {
    let kind = AgentKind::AntigravityAcp;
    let blob = initial_checkpoint(
        kind,
        None,
        LaunchPlan {
            initial_prompt: None,
            conversation: Some(target.into()),
            guarded: false,
            model: None,
            effort: None,
            restart: true,
            ..fixture_plan()
        },
        run,
        crate::direct_agent::fresh_run_tag(),
    )
    .unwrap();
    let mut core = from_checkpoint_blob(&blob, 0);
    core.after_supervisor_restart();
    assert!(core.begin(1));
    let mut capabilities = serde_json::json!({"loadSession":true});
    if resume {
        capabilities["sessionCapabilities"] = serde_json::json!({"resume":{}});
    }
    stdout(
        &mut core,
        &agent_line(serde_json::json!({
            "jsonrpc":"2.0","id":0,"result":{"agentCapabilities":capabilities}
        })),
        2,
    );
    core
}

/// Feed the new agent an empty replay. Anything recovered after this
/// point came from the Restart's initial checkpoint.
fn restart_from(run: CarriedRun) -> Core {
    let mut core = opening_restart(run, "c-1", false);
    assert!(core.set_aside.is_some());
    stdout(
        &mut core,
        &agent_line(serde_json::json!({"jsonrpc":"2.0","id":1,"result":{}})),
        3,
    );
    assert_eq!(core.status().phase, DriverPhase::Ready);
    core
}

/// Leave a settled host with no prompts or messages to keep it alive.
/// Its unanswered load alone must survive a failed replacement.
#[cfg(target_os = "linux")]
pub(crate) fn unanswered_load_checkpoint() -> Vec<u8> {
    let mut core = check_restart_opening(CarriedRun::default(), "s1", "session/load");
    let run = core.carried_run();
    assert!(!run.has_history());
    assert_eq!(run.interrupted_load.as_deref(), Some("s1"));
    checkpoint::encode(core.checkpoint_body())
}

/// Make the choice observable on the wire. Either method can open the
/// saved conversation, so readiness alone would miss a second load.
fn check_restart_opening(run: CarriedRun, target: &str, method: &str) -> Core {
    let mut core = opening_restart(run, target, true);
    assert_eq!(core.intents.len(), 2, "initialize and one opening");
    let request =
        |i: usize| serde_json::from_slice::<serde_json::Value>(&core.intents[i].bytes).unwrap();
    assert_eq!(request(0)["method"], "initialize");
    let open = request(1);
    assert_eq!(open["method"], method);
    assert_eq!(open["params"]["sessionId"], target);
    assert_eq!(open["id"], 1);
    all_written(&mut core);
    core
}

/// A refusal can arrive after the viewer has seen part of the replay.
/// Reattach it to the original transcript, then adopt the host between
/// resume and its answer. Neither a failed fallback nor its retry should
/// say that resume succeeded. Only a ready fallback releases the prompt.
#[test]
fn a_refused_replay_restores_the_view_before_resume() {
    let [_, _, separator, warning] = interrupted_history();
    for success in [false, true] {
        let run = CarriedRun {
            transcript: vec![separator.clone()],
            warnings: vec![warning.clone()],
            ..Default::default()
        };
        let mut core = check_restart_opening(run, "c-1", "session/load");
        assert!(core.take_reset_viewers());
        replay_reply(&mut core, "partial");
        core.on_input(identified("next"), 4).unwrap();
        stdout(&mut core, OPEN_FAILED, 5);
        assert!(core.take_reset_viewers());
        assert_eq!(
            core.transcript_events(),
            [separator.clone(), warning.clone()]
        );
        assert_eq!(snapshot_queue(&core), ["go"]);
        assert_eq!(core.intents.len(), 1);
        let resume: serde_json::Value = serde_json::from_slice(&core.intents[0].bytes).unwrap();
        assert_eq!(resume["method"], "session/resume");
        assert_eq!(resume["params"]["sessionId"], "c-1");
        all_written(&mut core);
        let mut adopted = from_checkpoint(core.checkpoint_body(), core.offset());
        adopted.after_supervisor_restart();
        assert!(adopted.begin(6));
        assert!(adopted.intents.is_empty());
        let answer = if success {
            serde_json::json!({"jsonrpc":"2.0","id":2,"result":{}})
        } else {
            serde_json::json!({"jsonrpc":"2.0","id":2,"error":{"code":-1,"message":"gone"}})
        };
        stdout(&mut adopted, &agent_line(answer), 7);
        if !success {
            assert!(matches!(adopted.status().phase, DriverPhase::Failed(_)));
            assert!(adopted.undelivered.contains("next"));
            adopted = check_restart_opening(adopted.carried_run(), "c-1", "session/load");
            replay_reply(&mut adopted, "recovered");
            stdout(
                &mut adopted,
                b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n",
                8,
            );
            assert!(adopted.intents.is_empty());
            assert!(adopted.undelivered.contains("next"));
        }
        let events = adopted.transcript_events();
        assert_eq!(said(&events), if success { "" } else { "recovered" });
        assert_eq!(events.iter().filter(|e| **e == warning).count(), 1);
        assert_eq!(
            warnings(&events)
                .iter()
                .filter(|s| s.contains("earlier messages"))
                .count(),
            usize::from(success)
        );
        assert_eq!(adopted.intents.len(), usize::from(success));
    }
}

/// The first unsupported update spends a notice for the entire run.
/// Refusing replay must neither lose that explanation nor allow a
/// second copy when the same update comes through live.
#[test]
fn a_refused_replay_keeps_the_runs_compatibility_notice() {
    let mut core = check_restart_opening(CarriedRun::default(), "c-1", "session/load");
    let unknown = agent_line(serde_json::json!({
        "jsonrpc":"2.0", "method":"session/update",
        "params":{"sessionId":"c-1","update":{"sessionUpdate":"brand_new_thing"}}
    }));
    let image = agent_line(serde_json::json!({
        "jsonrpc":"2.0", "method":"session/update",
        "params":{"sessionId":"c-1","update":{"sessionUpdate":"user_message_chunk","content":{"type":"image"}}}
    }));
    let updates = [unknown, image].concat();
    stdout(&mut core, &updates, 3);
    let notices = |core: &Core| {
        core.transcript
            .events()
            .filter_map(|event| match event {
                DirectAgentOutput::Notice {
                    kind: NoticeKind::Info,
                    text,
                } => Some(text.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let original = notices(&core);
    assert_eq!(original.len(), 2);
    assert_ne!(original[0], original[1]);
    stdout(&mut core, OPEN_FAILED, 4);
    assert_eq!(notices(&core), original);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{}}\n",
        5,
    );
    assert_eq!(core.status().phase, DriverPhase::Ready);
    stdout(&mut core, &updates, 6);
    assert_eq!(notices(&core), original);
}

/// A prompt dispatched by the load reply mustn't mask an empty replay.
/// Even a clear after a real turn leaves a conversation with no messages
/// to carry. The prior transcript must not make that Restart resume.
#[test]
fn empty_history_is_reported_before_a_held_prompt() {
    let mut old = idle_with_history();
    old.on_input(DirectAgentInput::NewConversation, 5).unwrap();
    all_written(&mut old);
    stdout(&mut old, first_clear_answer(true), 6);
    let mut core = check_restart_opening(old.carried_run(), "s2", "session/load");
    core.on_input(identified("held"), 7).unwrap();
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n",
        8,
    );
    let events = core.transcript_events();
    let empty = |e: &DirectAgentOutput| matches!(e, DirectAgentOutput::Notice {kind: NoticeKind::Info, text} if text.contains("no earlier messages"));
    let prompt = events
        .iter()
        .position(|e| matches!(e, DirectAgentOutput::UserPrompt { .. }))
        .unwrap();
    assert!(events[..prompt].iter().any(empty));
    assert_eq!(events.iter().filter(|e| empty(e)).count(), 1);
}

/// A gap can fail a load while the agent is still replaying. Even after adoption,
/// its late replies must never become live history. Otherwise a successful resume
/// leaves the next Restart with a partial conversation and no reason to reload it.
#[test]
fn a_failed_opening_ignores_the_tail_of_an_interrupted_replay() {
    let mut core = check_restart_opening(CarriedRun::default(), "c-1", "session/load");
    replay_reply(&mut core, "partial");
    let at = core.offset();
    core.on_gap(at, at + 10, 4);
    let late = agent_line(serde_json::json!({
        "jsonrpc": "2.0", "method": "session/update",
        "params": {"sessionId": "c-1", "update": {
            "sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": "late"}
        }}
    }));
    stdout(&mut core, &late, 5);
    assert!(matches!(core.status().phase, DriverPhase::Failed(_)));
    assert!(said(&core.transcript_events()).is_empty());
    let mut adopted = from_checkpoint(core.checkpoint_body(), core.offset());
    adopted.after_supervisor_restart();
    stdout(&mut adopted, &late, 6);
    assert!(said(&adopted.transcript_events()).is_empty());
    let mut retry = check_restart_opening(adopted.carried_run(), "c-1", "session/resume");
    stdout(
        &mut retry,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n",
        7,
    );
    assert_eq!(retry.status().phase, DriverPhase::Ready);
    check_restart_opening(retry.carried_run(), "c-1", "session/load");
}

/// A hung load must leave a way back into the same conversation. A
/// second Restart tries resume even if a supervisor already took over
/// the pending load. Once ready, another Restart with only warnings
/// left should try for history again. Neither attempt resends the
/// prompt that was still waiting when the first run closed.
#[test]
fn a_second_restart_resumes_after_an_interrupted_load() {
    let mut loading = check_restart_opening(CarriedRun::default(), "c-1", "session/load");
    replay_reply(&mut loading, "partial");
    loading.on_input(identified("held"), 4).unwrap();
    assert_eq!(snapshot_queue(&loading), ["go"]);
    let mut adopted = from_checkpoint(loading.checkpoint_body(), loading.offset());
    adopted.after_supervisor_restart();
    assert!(adopted.begin(5));
    assert!(adopted.intents.is_empty(), "the load was already written");
    assert!(adopted.set_aside.is_some());
    assert_eq!(said(&adopted.transcript_events()), "partial");
    assert_eq!(snapshot_queue(&adopted), ["go"]);
    let handle = serving(adopted);
    let decision = handle.restart_decision();
    assert_eq!(decision.interrupted_load.as_deref(), Some("c-1"));
    assert!(said(&decision.transcript).is_empty());
    handle.close();
    let run = handle.carried_run();
    assert_eq!(run.interrupted_load, decision.interrupted_load);
    assert!(said(&run.transcript).is_empty());
    let mut retry = check_restart_opening(run, "c-1", "session/resume");
    assert!(retry.undelivered.contains("held"));
    assert!(snapshot_queue(&retry).is_empty());
    assert_eq!(retry.carried_run().interrupted_load.as_deref(), Some("c-1"));
    let interruptions = |core: &Core| {
        warnings(&core.transcript_events())
            .iter()
            .filter(|text| text.contains("interrupted"))
            .count()
    };
    assert_eq!(interruptions(&retry), 0);
    stdout(
        &mut retry,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n",
        3,
    );
    assert_eq!(retry.status().phase, DriverPhase::Ready);
    assert_eq!(interruptions(&retry), 1);
    assert!(retry.intents.is_empty());
    assert!(retry.carried_run().interrupted_load.is_none());
    let again = check_restart_opening(retry.carried_run(), "c-1", "session/load");
    assert!(again.undelivered.contains("held"));
}

/// With the host gone even the set-aside transcript goes away. The
/// recovery copy must still distinguish a load cut short for this ID
/// from a named Restart into an unrelated conversation.
#[test]
fn a_lost_host_leaves_the_interrupted_load_for_restart() {
    let mut loading = check_restart_opening(CarriedRun::default(), "c-1", "session/load");
    replay_reply(&mut loading, "partial");
    let handle = serving(loading);
    retire(&handle.shared, Link::Gone);
    assert_eq!(
        handle.restart_decision().interrupted_load.as_deref(),
        Some("c-1")
    );
    let run = handle.carried_run();
    assert!(run.transcript.is_empty());
    assert!(run.conversation.is_none());
    assert!(!run.has_history());
    assert_eq!(run.interrupted_load.as_deref(), Some("c-1"));
    let fallback = handle.known_run().recovery.prompts_only().unwrap();
    assert_eq!(fallback.run, run);
    check_restart_opening(fallback.run, "c-1", "session/resume");
    check_restart_opening(run, "other", "session/load");
}

/// Whether the host outlives the agent or goes too, loading the
/// conversation must preserve the exit's warnings once each. Even
/// after ordinary trimming drops them, the following Restart still
/// owes the same four prompts.
#[test]
fn a_second_restart_keeps_the_prompt_record_after_transcript_trim() {
    let mut core = idle_with_history();
    queue_behind_question(&mut core);
    core.on_input(identified("more"), 8).unwrap();
    core.on_input(identified("last"), 9).unwrap();
    assert_eq!(snapshot_queue(&core), ["held", "go", "go"]);
    assert!(
        core.intents
            .iter()
            .any(|i| i.prompt_id.as_deref() == Some("working") && i.delivery.waits_to_send())
    );
    core.on_exited(ChildExit::Code(1), 10, false);
    let entries = core.undelivered.clone();
    assert_eq!(entries.0.len(), 4);
    let notes = warnings(&core.transcript_events());
    assert_eq!(notes.len(), 5, "{notes:?}");
    assert!(notes[4].contains("4 prompts with 2 files"));
    let ledger = core.record.ledger.clone();
    let accepted = core.record.accepted;
    let restored = from_checkpoint(core.checkpoint_body(), core.offset());
    let handle = serving(restored);
    let mut carried = handle.carried_run();
    assert!(!carried.transcript.is_empty());
    assert!(warnings(&carried.transcript).is_empty());
    carried.transcript.push(DirectAgentOutput::Notice {
        kind: NoticeKind::Info,
        text: RESTART_SEPARATOR.into(),
    });
    assert_eq!(warnings(&restart_from(carried).transcript_events()), notes);
    retire(&handle.shared, Link::Gone);
    let run = handle.carried_run();
    assert!(run.transcript.is_empty());
    let mut next = restart_from(run);
    assert_eq!(next.undelivered, entries);
    // No transcript survives retirement. The queue's reason is gone, but the
    // list still gives the new viewer the missing texts, files and counts.
    let recovered = warnings(&next.transcript_events());
    assert_eq!(recovered.len(), 5, "{recovered:?}");
    assert_eq!(recovered[4], notes[4]);
    assert!(
        recovered
            .iter()
            .any(|w| w.contains("held") && w.contains("2 attachments"))
    );
    for i in 0..=crate::direct_agent::transcript::TRANSCRIPT_EVENTS {
        next.notice(NoticeKind::Info, format!("line {i}"));
    }
    assert!(
        matches!(next.snapshot(),DirectAgentOutput::Snapshot(snapshot) if snapshot.earlier_omitted)
    );
    let handle = serving(next);
    handle.close();
    let last = restart_from(handle.carried_run());
    assert_eq!(last.record.ledger, ledger);
    assert_eq!(last.record.accepted, accepted);
    assert_eq!(last.undelivered, entries);
}

/// Why: a Restart that reads a host whose agent is still loading its
/// conversation ends that agent, so the load never finishes, and the history
/// it set aside is the only copy (R-A6JEC, R-BQ832). Reading just the few
/// events replayed so far would lose it, and would make the host look like
/// one with nothing worth keeping if the Restart failed again. Usually the
/// Restart that failed had already stopped the agent, and replaying that exit
/// ends the load, which must not mix the run's warnings back into the
/// history or drop the newer ones (R-TK73X).
///
/// Specified: a host whose stored checkpoint has a `session/load` out gives
/// the transcript the load set aside, and apart from it the run's warnings
/// from before the load and since. That holds whether its agent still runs
/// without answering or has ended. This run already has conversation
/// history, so its load leaves no reason to change the next opening.
#[tokio::test(flavor = "multi_thread")]
async fn a_host_read_during_a_load_gives_the_history_set_aside() {
    let [earlier, _, separator, warned] = interrupted_history();
    let during = DirectAgentOutput::Notice {
        kind: NoticeKind::Warning,
        text: "given during the load".to_string(),
    };
    let mut core = loading_core(&[earlier.clone(), separator.clone(), warned.clone()]);
    core.notice(NoticeKind::Warning, "given during the load".to_string());
    all_written(&mut core);
    let stored = checkpoint::encode(core.checkpoint_body());
    for ended in [false, true] {
        let run = read_loading_host(stored.clone(), ended).await;
        assert_eq!(run.transcript, [earlier.clone(), separator.clone()]);
        assert_eq!(run.warnings, [warned.clone(), during.clone()]);
        assert!(run.interrupted_load.is_none(), "ordinary load");
    }
}

/// The journal may end the agent before Restart reads the checkpoint.
/// That exit retires the pending call but cannot turn a partial replay
/// into a successful load or make another load the best way back in.
#[tokio::test(flavor = "multi_thread")]
async fn a_host_read_keeps_an_interrupted_load_even_after_exit() {
    let mut loading = check_restart_opening(CarriedRun::default(), "c-1", "session/load");
    replay_reply(&mut loading, "partial");
    let stored = checkpoint::encode(loading.checkpoint_body());
    for ended in [false, true] {
        let run = read_loading_host(stored.clone(), ended).await;
        assert_eq!(run.interrupted_load.as_deref(), Some("c-1"));
        assert!(said(&run.transcript).is_empty());
        check_restart_opening(run, "c-1", "session/resume");
    }
}

/// Read the same saved load with and without an exit after the save.
/// A live child leaves the opening unanswered until Restart reads it.
async fn read_loading_host(stored: Vec<u8>, ended: bool) -> CarriedRun {
    let agent = if ended {
        "exit 0"
    } else {
        "exec cat >/dev/null"
    };
    let host = host(agent, stored).await;
    until_host_info(&host.config.socket, "the agent's state", |info| {
        info.child_exit.is_some() == ended
    })
    .await;
    let (connection, info) =
        AgentConnection::connect_with(&host.config.socket, ClientDeadlines::default())
            .await
            .expect("the host answers");
    assert_eq!(info.child_exit.is_some(), ended, "premise for {agent}");
    let (run, _) = read_host_run(connection, &info, AgentKind::AntigravityAcp, WAIT, false)
        .await
        .expect("the host is read");
    run
}

/// Why: a Restart waits on this read with nothing stopped yet, so a host
/// that hangs must end it as something another try may cure. A lost
/// connection doesn't establish that the process exited (R-BQ832).
///
/// Specified: a host that stops answering once it is asked for its output
/// gives "not now" naming the timeout. Closing the connection gives
/// "not now" naming the loss. A missing checkpoint is permanent.
#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_hangs_or_hangs_up_is_not_read_now() {
    let dir = farhelm_teststate::tempdir().expect("state directory");
    let socket = dir.path().join("host");
    let stand_in = StandInAgentHost::unpinnable(&socket, b"tag".to_vec());
    let connect = || AgentConnection::connect_with(&socket, ClientDeadlines::default());
    let kind = AgentKind::AntigravityAcp;

    let (connection, info) = connect().await.expect("the stand-in answers");
    let hung_up = read_host_run(connection, &info, kind, WAIT, false).await;
    assert_eq!(
        hung_up,
        Err(HostRunUnread::NotNow(
            "Farhelm lost its connection to the process holding the conversation history".into()
        ))
    );

    let (connection, info) = connect().await.expect("the stand-in answers");
    stand_in
        .mute
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let hung = read_host_run(connection, &info, kind, Duration::from_millis(200), false).await;
    assert_eq!(
        hung,
        Err(HostRunUnread::NotNow(
            "The process holding the conversation history didn't answer in time".into()
        ))
    );

    stand_in
        .mute
        .store(false, std::sync::atomic::Ordering::SeqCst);
    let (connection, mut info) = connect().await.expect("the stand-in answers");
    info.checkpoint_seq = 0;
    assert_eq!(
        read_host_run(connection, &info, kind, WAIT, false).await,
        Err(HostRunUnread::Unusable {
            reason: NO_CHECKPOINT.to_string(),
            stopped: Stopped::MissingCheckpoint,
        })
    );
    stand_in.task.abort();
}

/// Restart must refuse an inconsistent replay without quoting its contents.
/// Output where the initial checkpoint belongs could include a private
/// message. A second, different checkpoint means the history changed
/// underneath the reader. Neither failure proves the process exited.
#[tokio::test]
async fn a_broken_replay_does_not_quote_the_conversation_in_the_refusal() {
    use agent_host::protocol::{HostMessage, encode_host};

    let output = encode_host(&HostMessage::Output {
        offset: 0,
        stream: Stream::Stdout,
        data: b"x".to_vec(),
    });
    let checkpoint = |seq| {
        encode_host(&HostMessage::CheckpointRecord {
            seq,
            offset: 0,
            blob: launch(None),
        })
    };
    for records in [output, [checkpoint(1), checkpoint(2)].concat()] {
        let dir = farhelm_teststate::tempdir().unwrap();
        let socket = dir.path().join("host");
        let host =
            StandInAgentHost::answering(&socket, b"tag".to_vec(), 1, OnRead::BrokenReplay(records));
        let (connection, info) = AgentConnection::connect_with(&socket, ClientDeadlines::default())
            .await
            .unwrap();
        assert_eq!(info.checkpoint_seq, 1);
        assert!(
            info.end > info.checkpoint_offset,
            "the reader must ask for the tail"
        );
        assert_eq!(
            read_host_run(connection, &info, AgentKind::AntigravityAcp, WAIT, false).await,
            Err(HostRunUnread::NotNow(
                "Farhelm couldn't read the conversation history from the process holding it".into()
            ))
        );
        host.task.abort();
    }
}

/// A runtime whose host answered, gave it `core`'s state as its checkpoint,
/// and died with output still to send, so that no run was ever published
/// (its link reads `Gone`), started from `known`.
async fn lost_mid_read(mut core: Core, known: KnownRun) -> DirectAgentHandle {
    let dir = farhelm_teststate::tempdir().expect("state directory");
    let agents = crate::hosts::ensure_agents_dir(dir.path()).expect("the agent directory");
    let socket = crate::hosts::HostName::random()
        .expect("a host name")
        .socket_in(&agents);
    let config = config_at(socket.clone(), known);
    // This process stands in for the agent: a child that can be pinned.
    let stand_in = StandInAgentHost::dying_mid_read(
        &socket,
        config.tag.encode().expect("a tag"),
        std::process::id(),
        checkpoint::encode(core.checkpoint_body()),
    );
    let handle = DirectAgentHandle::start(config);
    until(&handle, "the host to read as gone", |status| {
        status.link == Link::Gone
    })
    .await;
    assert!(!handle.followed_a_run(), "premise: it never caught up");
    assert!(handle.adopted_process().is_some(), "premise: it was read");
    stand_in.task.abort();
    handle
}

/// The private evidence a lost connection leaves while catching up
/// (R-K32D7). Give the service test control of when the next connection
/// attempt finds the host gone, without ever publishing a core.
pub(crate) fn interrupted_catchup(link: Link) -> (DirectAgentHandle, impl FnOnce()) {
    let handle = DirectAgentHandle::reporting(DirectStatus {
        link,
        core: None,
        refused_before: false,
    });
    let shared = Arc::clone(&handle.shared);
    shared
        .state
        .lock()
        .unwrap()
        .last_named
        .observe(&idle_with_history());
    (handle, move || retire(&shared, Link::Gone))
}

/// [`lost_mid_read`] of an agent that had named no conversation in what was
/// read of its output, for the service's tests of bulk Replace.
pub(crate) async fn nameless_run_lost_mid_read() -> DirectAgentHandle {
    let core = core();
    assert_eq!(core.status().conversation, None, "premise: none was named");
    lost_mid_read(core, KnownRun::default()).await
}

/// Publish a run with no conversation and lose its host on reconnect, in
/// place of its answer to `Info` number `hang_up_at` ([`OnRead::LosePin`]):
/// 1 is before the connection is up, later ones are while checking the
/// child. A checkpoint that already holds the exit rules out any unseen
/// reply, even if the host answers nothing.
pub(crate) async fn nameless_run_lost_during_pin(
    exit: Option<ChildExit>,
    hang_up_at: usize,
) -> DirectAgentHandle {
    let dir = farhelm_teststate::tempdir().expect("state directory");
    let agents = crate::hosts::ensure_agents_dir(dir.path()).expect("the agent directory");
    let socket = crate::hosts::HostName::random()
        .expect("a host name")
        .socket_in(&agents);
    let config = config_at(socket.clone(), KnownRun::default());
    let mut run = core();
    if let Some(exit) = exit {
        run.on_exited(exit, 1, false);
    }
    let stand_in = StandInAgentHost::answering(
        &socket,
        config.tag.encode().expect("a tag"),
        std::process::id(),
        OnRead::LosePin {
            checkpoint: checkpoint::encode(run.checkpoint_body()),
            exit,
            hang_up_at,
        },
    );
    let handle = DirectAgentHandle::start(config);
    until(&handle, "the host to go on reconnect", |status| {
        status.link == Link::Gone
    })
    .await;
    assert!(
        handle.followed_a_run(),
        "premise: the first replay finished"
    );
    let status = handle.status().core.expect("the retired core");
    assert_eq!(status.exit.is_some(), exit.is_some());
    assert_eq!(handle.reading().conversation, None, "premise: none known");
    stand_in.task.abort();
    handle
}

/// A pin can see new output and then fail before returning its last
/// answer. A host can also die right after welcoming the connection,
/// before it says where its output ends. Bulk Replace needs that
/// uncertainty even after a reopen. An exit already read on the first
/// connection settles it for good.
#[tokio::test(flavor = "multi_thread")]
async fn a_host_lost_during_pinning_leaves_unread_unless_the_exit_was_read() {
    let ended = Some(ChildExit::Code(0));
    for (exit, hang_up_at) in [(None, 1), (None, 3), (ended, 1), (ended, 2)] {
        let handle = nameless_run_lost_during_pin(exit, hang_up_at).await;
        let case = format!("exit {exit:?}, Info {hang_up_at}");
        assert_eq!(handle.reading().unread, exit.is_none(), "{case}");
        assert_eq!(handle.known_run().unread, exit.is_none(), "{case}");
    }
}

/// Why: bulk Replace deletes the session it replaces, and what a run still
/// catching up with its host had named went with it unseen when that host
/// died, so the session read as having named no conversation and was started
/// over (R-M429Y). The last conversation seen can explain why Restart
/// refuses, but a run still catching up can hold one it already left.
/// Never publish it as the current one or save it (R-K32D7).
///
/// Specified: a host whose checkpoint names `s1` dies before a runtime has
/// caught up with it. The runtime publishes no run and carries no
/// conversation, but its reading for bulk Replace names `s1`, and so does
/// that of a runtime reopened from what it knew. A host whose checkpoint
/// names none leaves none. Both readings say that output was left unread,
/// since the host had more to send, where the agent could have named one.
#[tokio::test(flavor = "multi_thread")]
async fn a_host_lost_while_catching_up_leaves_its_conversation_to_the_reading() {
    for (core, named) in [(idle_with_history(), Some("s1")), (core(), None)] {
        assert_eq!(core.status().conversation.as_deref(), named, "premise");
        let handle = lost_mid_read(core, KnownRun::default()).await;
        assert_eq!(handle.status().core, None, "nothing is published");
        assert_eq!(handle.carried_run().conversation, None);
        assert_eq!(handle.reading().conversation.as_deref(), named);
        assert!(handle.reading().unread, "the host had more to send");

        let socket = handle.socket().to_path_buf();
        let reopened = DirectAgentHandle::start(config_at(socket, handle.known_run()));
        until(&reopened, "the host to read as gone again", |status| {
            status.link == Link::Gone
        })
        .await;
        assert_eq!(reopened.status().core, None);
        assert_eq!(reopened.reading().conversation.as_deref(), named);
        assert!(reopened.reading().unread);
    }
}

/// Why: a run whose output waits for room (R-PS4ZX) is published although it
/// stopped short of what its host holds, and it is behind for a moment more
/// while that output is read again. If the host then goes, the rest is lost,
/// and the agent may have named a conversation in it, so bulk Replace must
/// not take the session for one that never had any (R-M429Y).
///
/// Specified: once the host of such a run is gone, the reading says output
/// was left unread, and so does what a reopened runtime is started with,
/// taken before or after the host went. The same holds for a run reading
/// again that has not reached the end its host gave. A run that has read to
/// that end leaves nothing unread.
#[test]
fn a_host_lost_while_its_output_waits_leaves_it_unread() {
    for (waits, behind) in [(true, 0), (false, 5), (false, 0)] {
        let unread = waits || behind > 0;
        let mut core = core();
        assert_eq!(core.status().conversation, None, "premise: none was named");
        core.deferred = waits;
        core.replay_end = core.offset() + behind;
        let handle = serving(core);
        assert_eq!(handle.reading().unread, unread);
        assert_eq!(handle.known_run().unread, unread);
        retire(&handle.shared, Link::Gone);
        assert_eq!(handle.reading().unread, unread);
        assert_eq!(handle.known_run().unread, unread);
    }
}

/// A close during a poll freezes input settlement, even when the host
/// confirms the write. Its reply still tells a later Replace about output
/// nobody read, including when an earlier acknowledgement saw the close.
#[test]
fn a_closed_input_poll_keeps_unread_output_without_settling_input() {
    for ack in [false, true] {
        let mut core = guarded_codex_core();
        assert!(core.begin(1));
        assert!(core.assign(0));
        let end = core.intents[0].end().unwrap();
        core.reconcile(&info_with_output(end, 0, 0));
        assert!(core.has_inherited());
        let handle = serving(core);
        let mut feed = Feed::new(&handle.shared, 0);
        handle.close();
        if ack {
            feed.take(AgentEvent::InputAcknowledged {
                end,
                outcome: agent_host::protocol::InputOutcome::Written,
            });
        }
        assert!(!handle.known_run().unread);
        assert!(matches!(
            feed.finish_poll(Ok(info_with_output(end, end, 1))),
            Err(Ended::Closed)
        ));
        assert!(handle.known_run().unread);
        with_core(&handle, |core| assert!(core.has_inherited()));
    }
}

/// The host can answer an inherited-input poll before delivering output
/// it reported (R-BEYC2). A lost host then leaves unread output. On a
/// healthy connection those bytes are still live, and the original
/// handshake timeout takes effect only after they have arrived.
#[test]
fn an_input_poll_can_report_output_ahead_of_the_stream() {
    for catch_up in [false, true] {
        let mut core = guarded_codex_core();
        assert!(core.begin(1));
        let deadline = core.driver_deadline_ms().expect("initialize is pending");
        assert!(core.assign(0));
        let end = core.intents[0].end().unwrap();
        core.reconcile(&info_with_output(end, 0, 0));
        assert!(core.has_inherited());
        assert!(!core.leaves_unread());
        core.settle_inherited(&info_with_output(end, end, 2));
        assert!(!core.has_inherited());
        core.on_output(0, Stream::Stderr, b"x", 2);
        assert!(core.reads_live());
        assert!(core.leaves_unread());
        assert_eq!(core.driver_deadline_ms(), None);
        if catch_up {
            core.on_output(1, Stream::Stderr, b"\n", 3);
            assert_eq!(core.driver_deadline_ms(), Some(deadline));
        }
        let handle = serving(core);
        assert_eq!(handle.reading().unread, !catch_up);
        retire(&handle.shared, Link::Gone);
        assert_eq!(handle.reading().unread, !catch_up);
        assert_eq!(handle.known_run().unread, !catch_up);
    }
}

/// Why: a reconnect reads the host's output again beside the run it is to
/// replace, so both can be dropped when the host goes, in either order. The
/// one that read less can name a conversation the agent already left, and
/// bulk Replace would then miss the newer one, or refuse over one that was
/// recorded and left (R-M429Y).
///
/// Specified: a dropped run's conversation replaces one named at the same
/// place in the host's output or an earlier one, never one named further on,
/// and a run that names none leaves what was known.
#[test]
fn the_conversation_named_furthest_into_the_output_is_kept() {
    let core_naming = idle_with_history();
    let at = core_naming.offset();
    let named = |conversation: &str, offset| {
        Some(NamedConversation {
            conversation: conversation.to_string(),
            offset,
            clears: 0,
        })
    };
    let last_named = |named, core: &Core| {
        let mut kept = LastConversation {
            named,
            pending_clear: None,
        };
        kept.observe(core);
        kept.named
    };
    let own = named("s1", at);
    assert!(at > 0, "premise: it read some output");
    assert_eq!(last_named(None, &core_naming), own);
    assert_eq!(last_named(named("s0", at - 1), &core_naming), own);
    assert_eq!(last_named(named("s0", at), &core_naming), own);
    let later = named("s2", at + 1);
    assert_eq!(last_named(later.clone(), &core_naming), later);
    assert_eq!(last_named(later.clone(), &core()), later);
    assert_eq!(last_named(None, &core()), None);

    let handle = serving(core_naming);
    handle.shared.state.lock().expect("state").last_named.named = later.clone();
    assert_eq!(handle.known_run().last_named.named, later);
    retire(&handle.shared, Link::Gone);
    assert_eq!(handle.reading().conversation.as_deref(), Some("s2"));
}

// ---- Prompt delivery across checkpoint boundaries --------------------------------

// Compile the GUI's pure settlement rules into this test binary. This
// lets the real runtime drive the real outbox without linking GPUI or
// making either product crate depend on the other.
#[allow(dead_code)]
#[path = "../../../../gui/farhelm-gui/src/direct_agent/outbox.rs"]
mod outbox;

use outbox::HandedBack;
use std::collections::BTreeSet;

/// A write to the pipe needn't be a read by the agent. Keep the two
/// observations outside the core so a rebuilt core can't rewrite what
/// the agent actually received. All sends deliberately have the same text.
#[derive(Default)]
struct ScriptedAgent {
    outbox: outbox::Outbox<&'static str>,
    mine: BTreeSet<String>,
    run: u8,
    ledger: String,
    // A lost host connection can leave individual sends behind.
    // Restart leaves all the previous run's input behind. Neither
    // allows sending that input in a later turn.
    retired: BTreeSet<String>,
    cleared: BTreeSet<String>,
    // Build the viewer's list from the wire alone. For the small
    // sequences here no entry can fall out except on a clear.
    listed: Vec<farhelm_proto::direct_agent::Undelivered>,
    expected_returns: std::collections::BTreeMap<String, HandedBack>,
    next_id: u64,
    sent: Vec<String>,
    taken_back: BTreeSet<String>,
    handed: BTreeSet<String>,
    /// Each message as the prompts in it and the RPC that carries them.
    pipe: VecDeque<(Vec<String>, u64)>,
    read: BTreeSet<String>,
    pending: VecDeque<(Vec<String>, u64)>,
    // A subset of actual reads the host has evidence for. The
    // script can lose an answer and still prove a read later.
    proven: BTreeSet<String>,
    opening: Option<u64>,
    written: u64,
    conversation: String,
}

/// Each step runs to the next boundary the script controls. A read
/// or answer with nothing ready leaves the agent alone.
#[derive(Clone, Copy, Debug)]
enum PromptStep {
    Send,
    LoseSend,
    OtherViewer,
    OtherAgent,
    Reconnect,
    LoseHost,
    Restart,
    FailRestart,
    SupervisorRestart,
    Stop,
    TakeBack,
    Save,
    LoseSaveReply,
    Write,
    LoseWriteReply,
    ReplayAnswer,
    DeferredAnswer,
    Read,
    Answer,
    LoseAnswer,
    EarlierWork,
    StartCommand,
    LateUpdate,
    News,
    BeginClear,
    Clear,
    FailClear,
    Churn,
    Exit,
    ExitDuringWrite,
}

impl ScriptedAgent {
    /// Reserve an ID before the link has a chance to lose the send.
    /// Even an ID the host never saw must not be reused.
    fn id(&mut self) -> String {
        self.next_id += 1;
        format!("p{}", self.next_id)
    }

    /// Keep payloads identical across senders to rule out settlement by text.
    fn prompt(id: &str, text: &str) -> DirectAgentInput {
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            prompt_id: id.into(),
            synthetic: false,
            text: text.into(),
            attachments: vec![],
            recordings: vec![],
        }
    }

    /// Send only what the outbox dispatches. A clear can keep a
    /// submission here through more than one attachment.
    fn dispatch(&mut self, core: &mut Core, id: String) {
        let text = self
            .outbox
            .entries
            .iter()
            .find(|entry| entry.id == id)
            .unwrap()
            .payload;
        core.on_viewer_input(Self::prompt(&id, text), 10)
            .expect("within both bounds");
        self.sent.push(id);
    }

    /// A new viewer gets the snapshot and matching record, never the
    /// previous viewer's outstanding events. The small record fits in
    /// one frame even after the 65 take-backs.
    fn attach(&mut self, core: &mut Core) {
        assert!(!core.queue_change_unsaved() && !core.opening_unsaved());
        core.run_id = Some(FailedRun::Id([self.run; 16]));
        core.take_reset_viewers();
        core.take_fresh();
        let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
            unreachable!()
        };
        let frames = core
            .record
            .messages(&core.undelivered, |id| core.driver.prompt_turn(id))
            .unwrap();
        let [
            DirectAgentOutput::Prompts {
                ledger,
                accepted,
                record,
                undelivered,
                last: true,
            },
        ] = frames.as_slice()
        else {
            panic!("expected one complete prompt record")
        };
        let opening = matches!(
            snapshot.pending.as_ref().map(|p| p.kind),
            Some(PendingKind::Clear { named: false, .. })
        );
        self.listed.clone_from(undelivered);
        self.outbox.snapshot(
            snapshot.run,
            snapshot.conversation,
            opening,
            ledger,
            *accepted,
            record,
            undelivered,
        );
        // This viewer finishes replay immediately and is never inert.
        for id in self.outbox.release() {
            self.dispatch(core, id);
        }
    }

    /// Match the publication boundary in sync_viewers. In particular,
    /// the end of a successful clear comes through a fresh attachment.
    /// Applying its pending change live would return the held messages.
    fn live(&mut self, core: &mut Core) {
        if core.queue_change_unsaved() || core.opening_unsaved() {
            return;
        }
        if core.take_reset_viewers() {
            self.attach(core);
        }
        for event in core.take_fresh() {
            match event {
                DirectAgentOutput::Prompts {
                    undelivered,
                    accepted,
                    last,
                    ..
                } => {
                    self.listed.extend(undelivered);
                    if last {
                        self.outbox.listed(&self.listed, accepted);
                    }
                }
                DirectAgentOutput::PromptsSaved {
                    prompt_ids,
                    accepted,
                } => self.outbox.saved(&prompt_ids, accepted),
                DirectAgentOutput::UserPrompt {
                    prompt_id: Some(id),
                    ..
                } => self.outbox.echo(&id),
                DirectAgentOutput::QueueUpdated { prompts, retracted } => {
                    if let Some(id) = retracted {
                        self.outbox.retracted(&id);
                    }
                    for p in prompts {
                        self.outbox.queued(&p.prompt_id);
                    }
                }
                DirectAgentOutput::PendingChanged { pending } => self.outbox.clearing(matches!(
                    pending.map(|p| p.kind),
                    Some(PendingKind::Clear { named: false, .. })
                )),
                DirectAgentOutput::Exited { .. } => self.outbox.close(),
                _ => {}
            }
        }
    }

    /// A checkpoint the host accepted can outlive the connection on
    /// which it would have acknowledged it. Rebuild from the actual
    /// encoding and the host's positions, with no output tail here.
    fn save(&mut self, core: &mut Core, lose_reply: bool) {
        core.assign(self.written);
        let saved = core.checkpoint_body();
        if lose_reply {
            let end = core.offset();
            *core = from_checkpoint(saved, end);
            core.reconcile(&info_with_output(self.written, self.written, end));
            self.attach(core);
        } else {
            core.checkpoint_accepted(core.input_mark(), core.prompt_acknowledgement());
        }
        assert!(core.record.entries.iter().all(|entry| entry.saved));
    }

    /// The IDs are private to Farhelm. Pair them with the RPC actually
    /// handed over, so the script can answer by RPC and judge by ID. What
    /// waited shares an RPC, but every prompt keeps a fate of its own.
    fn hand_over(&mut self, core: &mut Core) -> Option<(u64, serde_json::Value)> {
        let (start, bytes) = core.next_unsent()?;
        assert_eq!(start, self.written);
        let intent = core.intents.front().expect("input in FIFO order");
        assert_eq!(intent.bytes, bytes);
        let message: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        if message["method"] == "session/prompt" {
            assert_eq!(message["params"]["sessionId"], self.conversation);
            assert!(intent.prompt_id.is_some(), "prompt ID");
            for id in intent.prompts() {
                let next = self.sent.iter().find(|p| {
                    !self.taken_back.contains(*p)
                        && !self.handed.contains(*p)
                        && !self.retired.contains(*p)
                });
                assert_eq!(next, Some(id), "agent got a prompt out of order");
                assert!(self.handed.insert(id.clone()), "sent twice: {id}");
            }
        }
        core.mark_sent(start);
        Some((start + bytes.len() as u64, message))
    }

    /// The write can outlive the link. The lost acknowledgement
    /// must neither repeat the RPC nor let an earlier answer count
    /// as evidence for this write when the journal is read again.
    fn write(&mut self, core: &mut Core, step: PromptStep) -> Option<serde_json::Value> {
        use PromptStep::*;
        core.assign(self.written);
        let saved = core.checkpoint_body();
        core.checkpoint_accepted(core.input_mark(), core.prompt_acknowledgement());
        let (end, message) = self.hand_over(core)?;
        self.written = end;
        if message["method"] == "session/prompt" {
            let ids = core.intents.front().unwrap().prompts().cloned().collect();
            self.pipe.push_back((ids, message["id"].as_u64().unwrap()));
        }
        if matches!(step, ReplayAnswer | DeferredAnswer) {
            // The host journaled the first reply before writing the
            // second prompt. The supervisor learns of the write first,
            // either on adoption or while it has deferred the reply.
            assert_eq!(self.pipe.len(), 1);
            assert_eq!(self.pending.len(), 1);
            let (ids, rpc) = self.pending.pop_front().unwrap();
            let tail = Self::reply(rpc);
            let at = core.offset();
            let replay_end = at + tail.len() as u64;
            if matches!(step, DeferredAnswer) {
                core.defer_at(at);
                core.acknowledged(end, InputOutcome::Written);
                assert!(core.deferral_can_end());
                core.reconcile(&info_with_output(end, end, replay_end));
                core.resume_output();
            } else {
                *core = from_checkpoint(saved, at);
                core.reconcile(&info_with_output(end, end, replay_end));
            }
            stdout(core, &tail, 10);
            assert_eq!(core.offset(), replay_end);
            self.proven.extend(ids);
            if matches!(step, ReplayAnswer) {
                self.attach(core);
            }
        } else if matches!(step, LoseWriteReply) {
            let at = core.offset();
            *core = from_checkpoint(saved, at);
            core.reconcile(&info_with_output(end, end, at));
            self.attach(core);
        } else {
            core.acknowledged(end, InputOutcome::Written);
        }
        Some(message)
    }

    /// Use the same reply live, in the journal and across a gap.
    fn reply(rpc: u64) -> Vec<u8> {
        agent_line(serde_json::json!({
            "jsonrpc":"2.0", "id":rpc, "result":{"stopReason":"end_turn"}
        }))
    }

    /// A split turn can get its live answer because the agent read the
    /// successor. Only answer after consuming everything already on
    /// stdin, so the script never contradicts that ACP assumption.
    fn answer(&mut self, core: &mut Core, lost: bool) {
        if !self.pipe.is_empty() {
            return;
        }
        let Some((ids, rpc)) = self.pending.pop_front() else {
            return;
        };
        let line = Self::reply(rpc);
        if lost {
            // Lose everything up to the newline. The next reply must
            // start on a known line boundary.
            let at = core.offset();
            core.on_gap(at, at + line.len() as u64 - 1, 10);
            stdout(core, b"\n", 10);
        } else {
            stdout(core, &line, 10);
            self.proven.extend(ids);
        }
    }

    /// In these sequences only the first prompt has reached the
    /// agent. Its command can still report progress after the turn
    /// has ended, without the agent having read the next prompt.
    fn update(&mut self, core: &mut Core, step: PromptStep) {
        use PromptStep::*;
        assert_eq!(self.read.len(), 1);
        let update = match step {
            EarlierWork | StartCommand => {
                let (ids, _) = self.pending.front().expect("first prompt still open");
                self.proven.extend(ids.iter().cloned());
                if matches!(step, EarlierWork) {
                    assert_eq!(self.pipe.len(), 1);
                    serde_json::json!({"sessionUpdate":"agent_message_chunk", "content":{"type":"text","text":"working"}})
                } else {
                    serde_json::json!({"sessionUpdate":"tool_call","toolCallId":"build","title":"build","status":"in_progress"})
                }
            }
            LateUpdate => {
                assert!(self.pending.is_empty());
                assert_eq!(self.pipe.len(), 1);
                serde_json::json!({"sessionUpdate":"tool_call_update","toolCallId":"build","status":"failed"})
            }
            _ => unreachable!(),
        };
        stdout(
            core,
            &agent_line(serde_json::json!({
                "jsonrpc":"2.0","method":"session/update",
                "params":{"sessionId":self.conversation,"update":update}
            })),
            10,
        );
        if matches!(step, StartCommand) {
            assert_eq!(core.checkpoint_body().driver["calls"][0]["running"], true);
        }
    }

    /// Keep the agent's reply separate so a send can come between
    /// the request and the answer that names the new conversation.
    fn begin_clear(&mut self, core: &mut Core) {
        if !core.delivered() || !self.pipe.is_empty() || !self.pending.is_empty() {
            return;
        }
        if core
            .on_viewer_input(DirectAgentInput::NewConversation, 10)
            .is_err()
        {
            assert!(core.status().turn.is_some() || !core.driver.queued_prompts().is_empty());
            return;
        }
        let request = self.write(core, PromptStep::Write).expect("clear request");
        assert_eq!(request["method"], "session/new");
        self.opening = Some(request["id"].as_u64().unwrap());
    }

    /// The new conversation's name comes from the agent. Comparing
    /// against the core's own name would miss a send to the old one.
    fn clear(&mut self, core: &mut Core, opens: bool) {
        if self.opening.is_none() {
            self.begin_clear(core);
            if self.opening.is_none() {
                return;
            }
            self.live(core);
            self.step(core, PromptStep::Send);
        }
        let rpc = self.opening.take().unwrap();
        let held = self
            .outbox
            .entries
            .iter()
            .find(|p| p.held())
            .expect("send held until clear")
            .id
            .clone();
        self.attach(core);
        assert!(self.outbox.entries.iter().any(|p| p.id == held && p.held()));
        // A viewer that raced the pending change can still try to
        // send. The runtime must refuse that prompt too.
        let racing = self.id();
        assert!(
            core.on_viewer_input(Self::prompt(&racing, "again"), 10)
                .is_err()
        );
        let reply = if opens {
            self.proven
                .extend(self.read.difference(&self.retired).cloned());
            self.cleared.clone_from(&self.retired);
            self.conversation = format!("new-{rpc}");
            serde_json::json!({"id": rpc, "jsonrpc":"2.0", "result":{"sessionId":self.conversation}})
        } else {
            serde_json::json!({"id":rpc, "jsonrpc":"2.0", "error":{"code":-32603, "message":"no"}})
        };
        stdout(core, &agent_line(reply), 10);
        self.save(core, false);
        self.live(core);
        if opens {
            assert_eq!(self.sent.last(), Some(&held));
        } else {
            self.expected_returns.insert(held, HandedBack::CutOff);
        }
        assert_eq!(
            core.status().conversation.as_ref(),
            Some(&self.conversation)
        );
    }

    /// The host has the first checkpoint. Two more prompts arrive
    /// before the runtime loses the connection or closes for a
    /// Restart that fails. Reopening must leave earlier work running
    /// and retain both missed sends, including the other agent's.
    fn rollback(&mut self, core: &mut Core, failed_restart: bool) {
        self.step(core, PromptStep::Save);
        let queued = core.driver.queued_prompts();
        let mut restored = from_checkpoint(core.checkpoint_body(), core.offset());
        let first = self.sent.len();
        self.step(core, PromptStep::Send);
        self.step(core, PromptStep::OtherAgent);
        self.retired.extend(self.sent[first..].iter().cloned());
        restored.reconcile(&info_with_output(self.written, self.written, core.offset()));
        if failed_restart {
            let handle = serving(std::mem::replace(core, restored));
            handle.close();
            assert!(handle.is_closed());
            // The abandoned copy settles every outstanding prompt.
            // Reopening must leave the original queue untouched.
            let (record, _) = handle.carried_run().prompts.unwrap();
            assert!(record.entries.iter().all(|p| !p.open()));
            core.recover_input(handle.known_run().recovery.unsaved);
        } else {
            restored.warn_about_lost_input(core);
            *core = restored;
        }
        assert_eq!(core.driver.queued_prompts(), queued);
        self.attach(core);
    }

    /// Close before flush. The scripted host accepts the supervisor's
    /// last checkpoint. Only the next supervisor gets to send the input.
    fn supervisor_restart(&mut self, core: &mut Core) {
        self.step(core, PromptStep::Send);
        let handle = serving(std::mem::replace(core, self::core()));
        handle.close_for_stop(Some(tokio::time::Instant::now() + Duration::from_secs(1)));
        assert!(matches!(
            take_input(&handle.shared, self.written),
            Err(Ended::Closed)
        ));
        *core = with_core(&handle, |old| {
            assert!(old.needs_stop_checkpoint());
            from_checkpoint(old.checkpoint_body(), old.offset())
        });
        core.after_supervisor_restart();
        core.reconcile(&info_with_output(self.written, self.written, core.offset()));
        self.attach(core);
    }

    /// A successful Restart changes the run and the pipes. The
    /// conversation, ledger, and history of what the agent received
    /// must survive even a load that replaces the entire transcript.
    fn restart(&mut self, core: &mut Core) {
        if core.queue_change_unsaved() {
            self.step(core, PromptStep::Save);
        }
        let handle = serving(std::mem::replace(core, self::core()));
        handle.close();
        assert!(handle.is_closed());
        let mut carried = handle.carried_run();
        assert_eq!(carried.conversation.as_ref(), Some(&self.conversation));
        if !carried.transcript.is_empty() {
            carried.transcript.push(DirectAgentOutput::Notice {
                kind: NoticeKind::Info,
                text: RESTART_SEPARATOR.into(),
            });
        }
        self.retired.extend(self.sent.iter().cloned());
        self.pipe.clear();
        self.pending.clear();
        self.opening = None;
        for entry in &self.outbox.entries {
            if entry.held() {
                self.expected_returns
                    .insert(entry.id.clone(), HandedBack::CutOff);
            }
        }
        self.run += 1;
        let blob = initial_checkpoint(
            AgentKind::AntigravityAcp,
            None,
            LaunchPlan {
                initial_prompt: None,
                model: None,
                effort: None,
                guarded: false,
                conversation: Some(self.conversation.clone()),
                restart: true,
                ..fixture_plan()
            },
            carried,
            u64::from(self.run),
        )
        .unwrap();
        let restored = checkpoint::decode(&blob).unwrap();
        let (driver, protocol) = crate::direct_agent::restore_driver(
            AgentKind::AntigravityAcp,
            &restored.protocol,
            restored.driver.clone(),
        )
        .unwrap();
        *core = Core::restore(restored, 0, driver, protocol).unwrap();
        core.reconcile(&info_with_output(0, 0, 0));
        assert!(core.begin(1));
        stdout(
            core,
            &agent_line(serde_json::json!({
                "jsonrpc":"2.0","id":0,"result":{"agentCapabilities":{"loadSession":true}}
            })),
            2,
        );
        let request: serde_json::Value =
            serde_json::from_slice(&core.intents.back().unwrap().bytes).unwrap();
        assert_eq!(request["method"], "session/load");
        assert_eq!(request["params"]["sessionId"], self.conversation);
        assert_eq!(core.intents.len(), 2, "only initialize and load");
        self.written = core.intents.iter().map(|i| i.bytes.len() as u64).sum();
        all_written(core);
        stdout(
            core,
            &agent_line(serde_json::json!({
                "jsonrpc":"2.0","id":request["id"],"result":{}
            })),
            3,
        );
        assert_eq!(core.status().phase, DriverPhase::Ready);
        assert!(core.delivered(), "load resent input");
        self.attach(core);
    }

    /// A cancellation holds newer sends until the agent ends the
    /// turn. Taking back 65 newer ones must leave both open IDs and
    /// just the last 64 settled IDs, even after a lost checkpoint reply.
    fn churn(&mut self, core: &mut Core) {
        use PromptStep::*;
        self.step(core, Send);
        self.step(core, Stop);
        self.step(core, Send);
        assert_eq!(core.driver.queued_prompts().len(), 1);
        for _ in 0..65 {
            self.step(core, Send);
            self.step(core, TakeBack);
            // The next Escape is for a row the viewer actually saw.
            self.step(core, Save);
        }
        self.step(core, LoseSaveReply);
        let kept: Vec<_> = core.record.entries.iter().map(|p| &p.prompt_id).collect();
        let expected: Vec<_> = self.sent[..2].iter().chain(&self.sent[3..]).collect();
        assert_eq!(kept, expected);
    }

    /// Check every prefix, including steps inside the long queue
    /// sequence. An exit can hide a false read in a shorter record.
    fn step(&mut self, core: &mut Core, step: PromptStep) {
        use PromptStep::*;
        match step {
            Send | LoseSend => {
                let id = self.id();
                self.mine.insert(id.clone());
                let dispatch = self.outbox.send(
                    id.clone(),
                    "again",
                    Default::default(),
                    None,
                    MidTurnBehavior::Wait,
                );
                if self.opening.is_some() {
                    assert!(!dispatch);
                    assert!(self.outbox.entries.iter().any(|p| p.id == id && p.held()));
                } else if matches!(step, LoseSend) {
                    assert!(dispatch);
                    self.expected_returns.insert(id, HandedBack::CutOff);
                    self.step(core, Reconnect);
                } else {
                    assert!(dispatch);
                    self.dispatch(core, id);
                }
            }
            OtherViewer | OtherAgent => {
                let id = self.id();
                let input = Self::prompt(&id, "again");
                self.sent.push(id);
                if matches!(step, OtherViewer) {
                    if core.queue_change_unsaved() {
                        self.save(core, false);
                    }
                    core.on_viewer_input(input, 10).unwrap();
                    self.step(core, Reconnect);
                } else {
                    core.on_input(input, 10).unwrap();
                }
            }
            Reconnect => {
                if core.queue_change_unsaved() {
                    self.save(core, false);
                }
                self.attach(core);
            }
            FailRestart | LoseHost => self.rollback(core, matches!(step, FailRestart)),
            SupervisorRestart => self.supervisor_restart(core),
            Restart => self.restart(core),
            Stop => {
                if let Some(turn) = core.status().turn {
                    core.on_input(stop(turn.turn), 10).unwrap();
                }
            }
            TakeBack => {
                if core.queue_change_unsaved() {
                    self.step(core, Save);
                }
                if let Some(prompt) = core.driver.queued_prompts().pop() {
                    assert!(self.outbox.take_back(&prompt.prompt_id, || "again"));
                    core.on_viewer_input(take_back(&prompt.prompt_id), 10)
                        .unwrap();
                    assert!(self.taken_back.insert(prompt.prompt_id));
                }
            }
            Save | LoseSaveReply => self.save(core, matches!(step, LoseSaveReply)),
            Write | LoseWriteReply | ReplayAnswer | DeferredAnswer => {
                let written = self.write(core, step);
                if matches!(step, ReplayAnswer | DeferredAnswer) {
                    assert!(written.is_some());
                }
            }
            Read => {
                if let Some((ids, rpc)) = self.pipe.pop_front() {
                    for id in &ids {
                        assert!(self.read.insert(id.clone()), "read twice: {id}");
                    }
                    self.pending.push_back((ids, rpc));
                }
            }
            Answer | LoseAnswer => self.answer(core, matches!(step, LoseAnswer)),
            EarlierWork | StartCommand | LateUpdate => self.update(core, step),
            BeginClear => {
                assert_eq!(self.read.len(), 1);
                assert_eq!(core.record.unread(), 1);
                self.begin_clear(core);
                assert!(self.opening.is_some(), "lost answer blocked the clear");
            }
            News => stdout(
                core,
                &agent_line(serde_json::json!({
                    "jsonrpc":"2.0", "method":"session/update", "params":{
                        "sessionId":self.conversation, "update":{
                            "sessionUpdate":"available_commands_update", "availableCommands":[]
                        }
                    }
                })),
                10,
            ),
            Clear | FailClear => self.clear(core, matches!(step, Clear)),
            Churn => self.churn(core),
            Exit | ExitDuringWrite => {
                if core.queue_change_unsaved() {
                    self.save(core, false);
                }
                if matches!(step, ExitDuringWrite) {
                    self.save(core, false);
                    self.hand_over(core);
                }
                self.live(core);
                // Listing a lost prompt answers the user, but the
                // app must keep its copy until that list is saved.
                let copies: Vec<_> = self
                    .outbox
                    .entries
                    .iter()
                    .filter(|p| p.unsettled())
                    .map(|p| p.id.clone())
                    .collect();
                self.retired.extend(self.sent.iter().cloned());
                core.on_exited(ChildExit::Code(0), 10, false);
                assert!(core.ended());
                assert_eq!(core.record.entries.len(), self.sent.len().min(64));
                // A final viewer send crosses the exit on the wire.
                // Its refusal can arrive after the closed phase.
                let id = self.id();
                assert!(self.outbox.send(
                    id.clone(),
                    "again",
                    Default::default(),
                    None,
                    MidTurnBehavior::Wait
                ));
                assert!(
                    core.on_viewer_input(Self::prompt(&id, "again"), 10)
                        .is_err()
                );
                self.live(core);
                self.outbox.refused(&id);
                self.expected_returns.insert(id, HandedBack::Refused);
                self.check(core);
                for id in copies {
                    assert!(self.outbox.entries.iter().any(|p| p.id == id));
                }
                self.save(core, false);
            }
        }
        self.live(core);
        self.check(core);
    }

    /// The host can know less than the script. A read whose answer
    /// disappeared can still be uncertain, but an unanswered write
    /// alone can never prove a read or rule one out.
    fn check(&self, core: &Core) {
        use crate::direct_agent::prompts::PromptState::*;
        assert_eq!(core.record.ledger, self.ledger);
        let wire: Vec<farhelm_proto::direct_agent::Undelivered> =
            core.undelivered.0.iter().map(Into::into).collect();
        assert_eq!(self.listed, wire);
        let mut ids = BTreeSet::new();
        for item in &self.listed {
            let id = &item.prompt_id;
            assert!(ids.insert(id), "listed twice: {id}");
            assert_eq!(item.text.as_deref(), Some("again"), "{id}");
            assert!(
                self.retired.contains(id) && !self.cleared.contains(id),
                "{id}"
            );
            assert!(
                !self.taken_back.contains(id) && !self.proven.contains(id),
                "{id}"
            );
            assert_eq!(item.uncertain, self.handed.contains(id), "{id}");
            assert!(item.uncertain || !self.read.contains(id), "{id}");
        }
        for entry in &self.outbox.entries {
            assert_eq!(entry.payload, "again");
            if let Some(why) = entry.returned() {
                if why != HandedBack::Possible {
                    assert!(!self.read.contains(&entry.id));
                }
                if why == HandedBack::Retracted {
                    assert!(self.taken_back.contains(&entry.id));
                } else {
                    assert_eq!(self.expected_returns.get(&entry.id), Some(&why));
                }
            }
        }
        for (id, why) in &self.expected_returns {
            let entry = self.outbox.entries.iter().find(|e| &e.id == id);
            assert_eq!(entry.and_then(|e| e.returned()), Some(*why), "{id}");
        }
        assert_eq!(core.record.accepted, self.sent.len() as u64);
        // Check even IDs outside the record. In particular, ending
        // the run after 65 take-backs evicts both open prompts as
        // soon as they settle. They still belong in the list.
        for id in &self.sent {
            if self.retired.contains(id)
                && !self.cleared.contains(id)
                && !self.taken_back.contains(id)
                && !self.read.contains(id)
            {
                assert!(ids.contains(id), "unread and lost: {id}");
            }
        }
        for id in self.sent.iter().rev().take(64) {
            let entry = core.record.get(id).unwrap_or_else(|| panic!("lost {id}"));
            let local = self.outbox.entries.iter().find(|e| &e.id == id);
            if self.taken_back.contains(id) {
                let copy = local.expect("take-back keeps the queue text");
                assert_eq!(
                    copy.returned(),
                    entry.saved.then_some(HandedBack::Retracted),
                    "{id}"
                );
            } else if !core.ended() {
                assert_eq!(
                    local.is_some(),
                    self.mine.contains(id) && !entry.saved,
                    "{id}"
                );
            } else if entry.saved {
                assert!(local.is_none(), "still in the app after save: {id}");
            }
            assert!(!entry.read || self.read.contains(id), "false read: {id}");
            assert!(
                entry.read || !self.proven.contains(id),
                "missed read evidence: {id}"
            );
            assert_eq!(
                entry.state == TakenBack,
                self.taken_back.contains(id),
                "{id}"
            );
            if self.retired.contains(id) {
                let expected = if self.taken_back.contains(id) {
                    TakenBack
                } else if !self.handed.contains(id) {
                    Undelivered
                } else if entry.read {
                    Sent
                } else {
                    Uncertain
                };
                assert_eq!(entry.state, expected, "{id}");
                assert_eq!(
                    ids.contains(id),
                    matches!(expected, Undelivered | Uncertain) && !self.cleared.contains(id),
                    "{id}"
                );
            }
        }
    }
}

/// The agent may exit between any two steps, even after a checkpoint
/// or a pipe write whose acknowledgement never arrived. Each accepted
/// ID must have one fate consistent with what the agent actually read.
/// The app may drop its copy only after a save and must return a lost
/// send or a confirmed take-back, including across lost connections.
/// A failed Restart must preserve the running agent's work. A new
/// run must carry the undelivered list until a clear succeeds.
/// Keep ordinary sequences below the record's eviction threshold.
#[test]
fn one_prompt_has_one_fate() {
    use PromptStep::*;
    let mut choices = vec![
        Send,
        Send,
        Send,
        LoseSend,
        OtherViewer,
        OtherAgent,
        Reconnect,
        Stop,
        TakeBack,
        Save,
        LoseSaveReply,
        Write,
        Write,
        LoseWriteReply,
        Read,
        Read,
        Answer,
        Answer,
        LoseAnswer,
        News,
        Clear,
        FailClear,
    ];
    for seed in 1_u64..=64 {
        // Rollback can accept two more sends per step. Mix it
        // and both kinds of restart into half the sequences.
        if seed == 33 {
            choices.extend([LoseHost, FailRestart, SupervisorRestart, Restart]);
        }
        let mut random = seed;
        let mut steps = match seed {
            1 => vec![Churn],
            2 => vec![
                FailClear,
                Clear,
                Write,
                Read,
                Send,
                LoseWriteReply,
                EarlierWork,
                Read,
                LoseAnswer,
                Answer,
                Reconnect,
            ],
            3 => vec![
                Send,
                Write,
                Read,
                Stop,
                Send,
                OtherAgent,
                TakeBack,
                LoseSaveReply,
                Answer,
                Write,
                Write,
                Read,
                Answer,
            ],
            // Pin the orderings where the two prompts have opposite
            // evidence, even though both have been written.
            4 => vec![Send, Write, Read, Send, Write, EarlierWork],
            5 => vec![
                Send,
                Write,
                Read,
                StartCommand,
                Stop,
                Write,
                Answer,
                Send,
                Write,
                LateUpdate,
            ],
            6 => vec![Send, Write, Read, Send, ReplayAnswer],
            7 => vec![Send, Write, Read, Send, DeferredAnswer],
            // The clear proves the lost reply's prompt was read.
            // Only the second prompt goes to the new conversation.
            8 => vec![
                Send, Write, Read, LoseAnswer, Stop, Write, BeginClear, Send, Clear, Write, Read,
                Answer,
            ],
            // A written prompt, a never-written prompt and a queued
            // prompt cross the same Restart and two load replays.
            9 => vec![
                Send, Write, Send, Stop, OtherAgent, Restart, Reconnect, Restart, FailClear, Clear,
                Write, Read, Answer,
            ],
            10 => vec![
                Send,
                Write,
                Read,
                FailRestart,
                Answer,
                SupervisorRestart,
                Write,
                Read,
                Answer,
                LoseHost,
                LoseSaveReply,
                Restart,
            ],
            11 => vec![
                Send, Write, Read, LoseAnswer, Stop, Write, BeginClear, Send, OtherAgent, Restart,
                Send, Write, Read, Answer,
            ],
            12 => vec![
                Send,
                Write,
                Read,
                Stop,
                Send,
                FailRestart,
                Answer,
                Write,
                Write,
                Read,
                Answer,
            ],
            // The agent can exit before the user asks to Restart.
            // A later successful clear removes even these older losses.
            13 => vec![
                Send,
                Write,
                OtherViewer,
                Exit,
                Restart,
                Clear,
                Write,
                Read,
                Answer,
            ],
            _ => (0..if seed > 32 { 24 } else { 40 })
                .map(|_| {
                    random ^= random << 13;
                    random ^= random >> 7;
                    random ^= random << 17;
                    choices[(random % choices.len() as u64) as usize]
                })
                .collect(),
        };
        steps.push(if seed.is_multiple_of(2) {
            ExitDuringWrite
        } else {
            Exit
        });
        eprintln!("seed {seed}, steps {steps:?}");
        // Status exposes the conversation only for an agent that can
        // reopen it. Check the premise before relying on it after a clear.
        let mut core = core();
        core.begin(1);
        stdout(
            &mut core,
            b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
            2,
        );
        assert_eq!(core.status().conversation.as_deref(), Some("s1"));
        let written = core.intents.iter().map(|i| i.bytes.len() as u64).sum();
        all_written(&mut core);
        let mut agent = ScriptedAgent {
            written,
            run: 1,
            ledger: core.record.ledger.clone(),
            conversation: "s1".into(),
            ..Default::default()
        };
        agent.attach(&mut core);
        for step in steps {
            agent.step(&mut core, step);
        }
    }
}
