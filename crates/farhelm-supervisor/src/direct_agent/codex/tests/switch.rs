//! Script stable app-server exchanges at the boundary where a switch can
//! still be refused, confirmed or left unverified. In particular the
//! server can complete a turn without sending a settings notification.

use super::*;

/// A model read may still be outstanding when the permission becomes
/// active. One prompt must carry both selections, with independent evidence.
#[test]
fn model_and_permission_share_only_the_turn_start() {
    let mut driver = ready();
    pick(&mut driver, "model", "text").unwrap();
    choose_permission(&mut driver, "Read-only");
    let start = only(
        &send(&mut driver, "both", PromptIntent::Default, None),
        "turn/start",
    );
    assert_eq!(start["params"]["model"], "text");
    assert_eq!(start["params"]["sandboxPolicy"]["type"], "readOnly");
    let out = step(
        &mut driver,
        json!({"id":start["id"],"result":{"turn":{"id":"first"}}}),
    );
    read_id(&out);
    let offer = driver.permission_offer(&plan()).unwrap();
    assert_eq!(offer.current.as_deref(), Some("readOnly"));
    assert_eq!(
        offer.summary.source,
        farhelm_proto::direct_agent::permissions::PermissionEvidence::Accepted
    );
    let steer = only(
        &send(&mut driver, "steer", PromptIntent::Default, Some(1)),
        "turn/steer",
    );
    assert!(steer["params"].get("sandboxPolicy").is_none());
}

/// Start with a model that takes recordings. The other model has no
/// advertised effort, so its provider's explicit null matters.
fn ready() -> CodexDriver {
    let mut driver = opening_with_models(json!([
        {"model":"voice","hidden":false,"inputModalities":["audio"],
         "supportedReasoningEfforts":[{"reasoningEffort":"low"},{"reasoningEffort":"high"}]},
        {"model":"text","hidden":false,"displayName":"Text","supportedReasoningEfforts":[]}
    ]));
    let mut root = opened();
    root["model"] = json!("voice");
    root["reasoningEffort"] = json!("low");
    step(&mut driver, json!({"id":6,"result":root}));
    assert_eq!(driver.phase(), DriverPhase::Ready);
    assert!(driver.view().meta.audio_supported);
    driver
}

/// A slash-menu choice alone must never send a request to Codex.
fn pick(driver: &mut CodexDriver, key: &str, value: &str) -> Result<(), String> {
    let mut out = Effects::observed(100);
    let result = driver.on_input(
        DirectAgentInput::SetConfigOption {
            option_id: key.into(),
            value: value.into(),
        },
        &plan(),
        100,
        &mut out,
    );
    assert!(out.outbound.is_empty());
    result
}

/// Leave the first start unaccepted so each test can choose what
/// evidence arrives first. Picking alone can't change plain Restart.
fn starting(key: &str, value: &str) -> (CodexDriver, Value) {
    let mut driver = ready();
    pick(&mut driver, key, value).unwrap();
    let out = send(&mut driver, "first", PromptIntent::Default, None);
    let start = only(&out, "turn/start");
    assert_eq!(start["params"][key], value);
    assert!(driver.settled_config_overrides().is_none());
    (driver, start)
}

/// Count all writes, so an extra start or read can't hide after the
/// expected one.
fn only(out: &Effects, method: &str) -> Value {
    assert_eq!(out.outbound.len(), 1, "expected only {method}");
    let request = sent(out, 0);
    assert_eq!(request["method"], method);
    request
}

/// A root metadata read carries no request for the conversation history.
fn read_id(out: &Effects) -> Value {
    let read = only(out, "thread/read");
    assert_eq!(
        read["params"],
        json!({"threadId":"root","includeTurns":false})
    );
    assert!(read["id"].is_u64());
    read["id"].clone()
}

/// The reply proves delivery but says nothing about the active model.
fn accept(start: &Value) -> Value {
    json!({"id":start["id"],"result":{"turn":{"id":"one"}}})
}

/// Complete only the first turn. A later start may still need its own
/// acceptance and settings report.
fn finish() -> Value {
    json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"one","status":"completed"}}})
}

/// The ID is that of the read, never the accepted start. Use only
/// the settings fields stable Thread exposes.
fn reply(id: &Value, model: &str, effort: Option<&str>) -> Value {
    let mut thread = opened()["thread"].take();
    thread["model"] = json!(model);
    thread["reasoningEffort"] = json!(effort);
    json!({"id":id,"result":{"thread":thread}})
}

/// Notifications carry permission evidence and spell effort differently.
fn report(model: &str, effort: Option<&str>) -> Value {
    let mut update = settings_update("root");
    let settings = &mut update["params"]["threadSettings"];
    settings["model"] = json!(model);
    settings["effort"] = json!(effort);
    settings.as_object_mut().unwrap().remove("reasoningEffort");
    update
}

/// Count warnings separately from ordinary information like a reroute.
fn warnings(out: &Effects) -> Vec<&str> {
    out.events
        .iter()
        .filter_map(|e| match e {
            Event::Notice {
                kind: NoticeKind::Warning,
                text,
            } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// The original start is accepted, with no notification to settle it.
fn checking() -> (CodexDriver, Value) {
    let (mut driver, start) = starting("model", "text");
    assert!(start["params"].get("effort").is_none());
    let out = step(&mut driver, accept(&start));
    assert_eq!(echoes(&out), ["first"]);
    assert!(warnings(&out).is_empty());
    (driver, read_id(&out))
}

/// Check the identity of the released write, since repeating the first
/// prompt would also produce a single turn/start.
fn released(out: &Effects) -> Value {
    let start = only(out, "turn/start");
    assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("next"));
    start
}

/// No more bytes need arrive after a terminal answer. The same step
/// releases a held start on success, mismatch or failure, preserving
/// the difference between a default effort and missing evidence.
#[test]
fn settlement_releases_the_queue() {
    for outcome in [
        "read",
        "notification",
        "mismatch",
        "unsupported",
        "error",
        "absent",
        "provider",
        "id",
        "child",
        "temporary",
    ] {
        let (mut driver, id) = checking();
        assert!(
            send(&mut driver, "next", PromptIntent::Queue, None)
                .outbound
                .is_empty()
        );
        let end = step(&mut driver, finish());
        assert!(end.outbound.is_empty() && warnings(&end).is_empty());
        assert!(driver.view().turn.is_none() && driver.queued("next"));
        let mut answer = reply(&id, "text", None);
        let thread = &mut answer["result"]["thread"];
        match outcome {
            "read" => (),
            "notification" => answer = report("text", None),
            "mismatch" => answer = reply(&id, "other", Some("high")),
            "unsupported" | "error" => {
                let code = if outcome == "unsupported" {
                    -32601
                } else {
                    -32603
                };
                answer = json!({"id":id,"error":{"code":code,"message":"private"}});
            }
            "absent" => {
                thread.as_object_mut().unwrap().remove("reasoningEffort");
            }
            "provider" => thread["modelProvider"] = json!("other"),
            "id" => thread["id"] = json!("other"),
            "child" => thread["parentThreadId"] = json!("other"),
            "temporary" => thread["ephemeral"] = json!(true),
            _ => unreachable!(),
        }
        let out = step_at(&mut driver, answer, 120, 321);
        let start = released(&out);
        assert!(start["params"].get("model").is_none());
        assert!(!driver.queued("next"));
        let view = driver.view();
        let option = &view.meta.config_options[0];
        assert!(option.pending.is_none());
        if matches!(outcome, "read" | "notification") {
            assert_eq!(option.current, "text");
            assert!(warnings(&out).is_empty());
            assert_eq!(
                driver.settled_config_overrides(),
                Some(DirectConfigOverrides {
                    model: Some("text".into()),
                    effort: None,
                    accepted_at: 321
                })
            );
        } else {
            assert!(driver.settled_config_overrides().is_none());
            let notices = warnings(&out);
            assert_eq!(notices.len(), 1, "{outcome}");
            assert!(!notices[0].contains("private"));
            if outcome == "mismatch" {
                assert_eq!(option.current, "other");
                assert_eq!(view.meta.config_options[1].current, "high");
            } else {
                assert_eq!(option.current, "Unknown");
                assert!(notices[0].contains("may have") && notices[0].contains("again"));
            }
        }
        assert!(step(&mut driver, reply(&id, "voice", Some("high"))).is_empty());
    }
}

/// If the provider hasn't published the change yet, the old pair can
/// be stale. Read once more at completion, including when the first
/// answer was delayed until after completion. An unchanged second
/// answer is conclusive and mustn't leave the queue stuck.
#[test]
fn a_stale_read_gets_one_retry_at_completion() {
    for late in [false, true] {
        for changed in [true, false] {
            let (mut driver, id) = checking();
            send(&mut driver, "next", PromptIntent::Queue, None);
            let stale = reply(&id, "voice", Some("low"));
            let (first, second) = if late {
                (finish(), stale)
            } else {
                (stale, finish())
            };
            let out = step(&mut driver, first);
            assert!(out.outbound.is_empty() && warnings(&out).is_empty());
            if !late {
                assert_eq!(driver.next_deadline_ms(), None);
                assert!(driver.view().turn.is_some());
            }
            let out = step(&mut driver, second);
            assert!(warnings(&out).is_empty());
            let retry = read_id(&out);
            assert_ne!(retry, id);
            assert!(driver.queued("next"));
            assert_eq!(driver.next_deadline_ms(), Some(2100));
            assert!(step(&mut driver, reply(&id, "text", None)).is_empty());
            let answer = if changed {
                reply(&retry, "text", None)
            } else {
                reply(&retry, "voice", Some("low"))
            };
            let out = step(&mut driver, answer);
            released(&out);
            assert_eq!(warnings(&out).len(), usize::from(!changed));
            assert_eq!(driver.settled_config_overrides().is_some(), changed);
            assert_eq!(
                driver.view().meta.config_options[0].current,
                if changed { "text" } else { "voice" }
            );
        }
    }
}

/// A start accepted after its own completion gets a final read right
/// away. Retrying even an unchanged result would wait for a turn that
/// can never complete again.
#[test]
fn acceptance_after_completion_gets_one_final_read() {
    let (mut driver, start) = starting("model", "text");
    step(
        &mut driver,
        json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"one"}}}),
    );
    send(&mut driver, "next", PromptIntent::Queue, None);
    assert!(step(&mut driver, finish()).outbound.is_empty());
    let id = read_id(&step(&mut driver, accept(&start)));
    assert!(driver.view().turn.is_none());
    let out = step(&mut driver, reply(&id, "voice", Some("low")));
    assert_eq!(warnings(&out).len(), 1);
    released(&out);
    assert!(driver.settled_config_overrides().is_none());
}

/// A validated report can settle before acceptance, with a read
/// outstanding, or during the wait to retry. The report's own journal
/// position must survive all three races.
#[test]
fn notifications_retire_redundant_reads_and_retries() {
    for order in ["early", "late", "stale"] {
        let (mut driver, start) = starting("model", "text");
        if order == "early" {
            let out = step_at(&mut driver, report("text", None), 100, 150);
            assert!(out.outbound.is_empty());
            assert!(driver.settled_config_overrides().is_none());
            assert!(step(&mut driver, accept(&start)).outbound.is_empty());
        } else {
            let id = read_id(&step(&mut driver, accept(&start)));
            if order == "stale" {
                assert!(
                    step(&mut driver, reply(&id, "voice", Some("low")))
                        .outbound
                        .is_empty()
                );
            }
            step_at(&mut driver, report("text", None), 100, 250);
            assert!(step(&mut driver, reply(&id, "voice", Some("high"))).is_empty());
        }
        let offset = if order == "early" { 150 } else { 250 };
        assert_eq!(
            driver.settled_config_overrides().unwrap().accepted_at,
            offset
        );
        assert_eq!(driver.next_deadline_ms(), None);
        let out = step(&mut driver, finish());
        assert!(out.outbound.is_empty() && warnings(&out).is_empty());
        assert_eq!(driver.view().meta.config_options[0].current, "text");
    }
}

/// A refused clear isn't a queued start. It must leave the read's
/// deadline alone, and the user can clear once that read times out.
#[test]
fn a_clear_alone_waits_for_the_rpc_deadline() {
    let (mut driver, _) = checking();
    step_at(&mut driver, finish(), 10_000, 300);
    let mut out = Effects::default();
    let reason = driver
        .on_input(DirectAgentInput::NewConversation, &plan(), 13_000, &mut out)
        .unwrap_err();
    assert!(reason.contains("moment") && !reason.contains("Escape"));
    assert!(out.is_empty());
    assert_eq!(driver.next_deadline_ms(), Some(60_100));
    driver.on_deadline(60_100, &mut out);
    driver
        .on_input(DirectAgentInput::NewConversation, &plan(), 60_101, &mut out)
        .unwrap();
}

/// A terminal session has no input path left to retry the pick.
#[test]
fn ending_a_run_retires_the_check_without_retry_advice() {
    let (mut driver, _) = checking();
    let mut out = Effects::default();
    driver.on_end(SessionEnd::AgentEnded, 200, &mut out);
    assert!(!driver.settings.awaiting_confirmation());
    assert!(
        warnings(&out)
            .iter()
            .all(|warning| !warning.contains("retry"))
    );
}

/// The prompt strip stays visible after an exit or failure. A live
/// viewer must see the same withdrawal as a later attachment, whether
/// the pick was waiting for input or already on the wire.
#[test]
fn closing_withdraws_the_pick_for_live_and_returning_viewers() {
    for sent in [false, true] {
        for failed in [false, true] {
            let mut driver = if sent {
                checking().0
            } else {
                let mut driver = ready();
                pick(&mut driver, "model", "text").unwrap();
                driver
            };
            assert!(driver.view().meta.selection_phase.is_some());
            let mut out = Effects::default();
            if failed {
                driver.fail("lost the connection".into(), &mut out);
            } else {
                driver.on_end(SessionEnd::AgentEnded, 200, &mut out);
            }
            let snapshot = driver.view().meta;
            assert!(snapshot.selection_phase.is_none());
            assert!(snapshot.config_options.iter().all(|o| o.pending.is_none()));
            let last = out.events.iter().rev().find_map(|event| match event {
                Event::SessionMetaUpdated(meta) => Some(meta),
                _ => None,
            });
            assert_eq!(last, Some(&snapshot));
        }
    }
}

/// A queued start has a two-second budget only once its predecessor
/// ends. Neither taking it back nor issuing a retry can reset the clock.
/// Exercise both orders, with no host output to wake the final release.
#[test]
fn the_first_waiting_start_bounds_the_check() {
    for queued_first in [true, false] {
        let (mut driver, id) = checking();
        let wait = |driver: &mut CodexDriver, prompt: &str, at| {
            let mut out = Effects::observed(at);
            driver
                .on_input(
                    DirectAgentInput::SendPrompt {
                        prompt_id: prompt.into(),
                        synthetic: false,
                        text: "same".into(),
                        steer_turn: None,
                        attachments: vec![],
                        recordings: vec![],
                        intent: PromptIntent::Default,
                    },
                    &plan(),
                    at,
                    &mut out,
                )
                .unwrap();
            assert!(out.outbound.is_empty() && driver.queued(prompt));
        };
        if queued_first {
            wait(&mut driver, "retracted", 200);
        }
        assert_eq!(driver.next_deadline_ms(), Some(60_100));
        let end = step_at(&mut driver, finish(), 10_000, 300);
        assert!(end.outbound.is_empty() && warnings(&end).is_empty());
        assert!(driver.view().turn.is_none());
        if !queued_first {
            assert_eq!(driver.next_deadline_ms(), Some(60_100));
            wait(&mut driver, "retracted", 10_050);
        }
        let deadline = if queued_first { 12_000 } else { 12_050 };
        assert_eq!(driver.next_deadline_ms(), Some(deadline));
        let mut out = Effects::observed(10_100);
        driver
            .on_input(
                DirectAgentInput::Stop {
                    target: StopTarget::Queued {
                        prompt_id: "retracted".into(),
                    },
                },
                &plan(),
                10_100,
                &mut out,
            )
            .unwrap();
        assert!(out.queue_removed && !driver.queued("retracted"));
        assert!(driver.pending_change(&plan()).is_none());
        let reason = driver
            .on_input(
                DirectAgentInput::NewConversation,
                &plan(),
                10_200,
                &mut Effects::default(),
            )
            .unwrap_err();
        assert!(reason.contains("moment") && !reason.contains("Escape"));
        wait(&mut driver, "next", 10_300);
        let retry = read_id(&step_at(
            &mut driver,
            reply(&id, "voice", Some("low")),
            11_000,
            400,
        ));
        assert_eq!(driver.next_deadline_ms(), Some(deadline));
        let mut timeout = Effects::observed(deadline);
        driver.on_deadline(deadline - 1, &mut timeout);
        assert!(timeout.is_empty() && driver.queued("next"));
        driver.on_deadline(deadline, &mut timeout);
        released(&timeout);
        assert_eq!(warnings(&timeout).len(), 1);
        assert!(step(&mut driver, reply(&retry, "text", None)).is_empty());
        assert!(driver.settled_config_overrides().is_none());
    }
}

/// A slow provider can take far longer than two seconds while a turn
/// runs. The RPC deadline still wins if less than two seconds remain
/// when the turn completes.
#[test]
fn the_read_deadline_survives_a_long_turn() {
    for timeout in [true, false] {
        let (mut driver, id) = checking();
        send(&mut driver, "next", PromptIntent::Queue, None);
        let mut out = Effects::observed(59_000);
        driver.on_deadline(59_000, &mut out);
        assert!(out.is_empty());
        assert!(
            step_at(&mut driver, finish(), 59_001, 300)
                .outbound
                .is_empty()
        );
        assert_eq!(driver.next_deadline_ms(), Some(60_100));
        let out = if timeout {
            let mut out = Effects::observed(60_100);
            driver.on_deadline(60_100, &mut out);
            out
        } else {
            step_at(&mut driver, reply(&id, "text", None), 60_099, 400)
        };
        released(&out);
        assert_eq!(warnings(&out).len(), usize::from(timeout));
        assert_eq!(driver.settled_config_overrides().is_none(), timeout);
    }
}

/// The last known effort was Low. After an unverified High, choosing
/// Low again must send it explicitly with the unchanged model. A
/// recording queued under that model still needs fresh media evidence.
#[test]
fn an_effort_retry_names_the_model() {
    let (mut driver, start) = starting("effort", "high");
    let id = read_id(&step(&mut driver, accept(&start)));
    let mut out = Effects::observed(100);
    driver
        .on_input(
            DirectAgentInput::SendPrompt {
                prompt_id: "audio".into(),
                intent: PromptIntent::Queue,
                steer_turn: None,
                synthetic: false,
                text: "preamble".into(),
                attachments: vec!["/sample.wav".into()],
                recordings: vec![],
            },
            &plan(),
            100,
            &mut out,
        )
        .unwrap();
    assert!(driver.queued("audio"));
    step(&mut driver, finish());
    let out = step(
        &mut driver,
        json!({"id":id,"error":{"code":-32601,"message":"unsupported"}}),
    );
    assert!(out.outbound.is_empty());
    assert_eq!(out.refused_prompts.len(), 1);
    assert_eq!(out.refused_prompts[0].prompt_id, "audio");
    assert_eq!(out.refused_prompts[0].attachments, ["/sample.wav"]);
    let meta = driver.view().meta;
    assert!(!meta.audio_supported);
    assert_eq!(meta.config_options[0].current, "Unknown");
    assert!(meta.config_options.iter().all(|o| o.pending.is_none()));
    pick(&mut driver, "effort", "low").unwrap();
    let next = only(
        &send(&mut driver, "retry", PromptIntent::Default, None),
        "turn/start",
    );
    assert_eq!(next["params"]["model"], "voice");
    assert_eq!(next["params"]["effort"], "low");
    let check = read_id(&step(
        &mut driver,
        json!({"id":next["id"],"result":{"turn":{"id":"two"}}}),
    ));
    let out = step(&mut driver, reply(&check, "voice", Some("low")));
    assert!(warnings(&out).is_empty());
    assert!(driver.view().meta.audio_supported);
    assert_eq!(
        driver.settled_config_overrides().unwrap().effort.as_deref(),
        Some("low")
    );
}

/// An attempted model is unsafe even as an implicit destination for
/// an effort choice. A clear may carry only the last saved pair.
#[test]
fn a_failed_model_switch_needs_a_new_model_or_clear() {
    for previous in [false, true] {
        let mut driver = ready();
        if previous {
            pick(&mut driver, "effort", "high").unwrap();
            let start = only(
                &send(&mut driver, "saved", PromptIntent::Default, None),
                "turn/start",
            );
            let id = read_id(&step(&mut driver, accept(&start)));
            step(&mut driver, reply(&id, "voice", Some("high")));
            step(&mut driver, finish());
        }
        let saved = driver.settled_config_overrides();
        assert_eq!(saved.is_some(), previous);
        pick(&mut driver, "model", "text").unwrap();
        let start = only(
            &send(&mut driver, "change", PromptIntent::Default, None),
            "turn/start",
        );
        let id = read_id(&step(
            &mut driver,
            json!({"id":start["id"],"result":{"turn":{"id":"change"}}}),
        ));
        step(
            &mut driver,
            json!({"id":id,"error":{"code":-32601,"message":"unsupported"}}),
        );
        step(
            &mut driver,
            json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"change","status":"completed"}}}),
        );
        assert_eq!(driver.settled_config_overrides(), saved);
        assert!(pick(&mut driver, "effort", "low").is_err());
        pick(&mut driver, "model", "voice").unwrap();
        let options = driver.view().meta.config_options;
        assert_eq!(options[0].pending.as_deref(), Some("voice"));
        assert!(options[1].pending.is_none());
        let mut out = Effects::observed(100);
        driver
            .on_input(DirectAgentInput::NewConversation, &plan(), 100, &mut out)
            .unwrap();
        let config = only(&out, "config/read");
        let out = step(
            &mut driver,
            json!({"id":config["id"],"result":{
            "config":{"model_provider":"openai","developer_instructions":null,"default_permissions":null},"layers":[]}}),
        );
        let clear = only(&out, "thread/start");
        if previous {
            assert_eq!(clear["params"]["model"], "voice");
            assert_eq!(clear["params"]["config"]["model_reasoning_effort"], "high");
        } else {
            assert!(clear["params"].get("model").is_none());
            assert!(
                clear["params"]["config"]
                    .get("model_reasoning_effort")
                    .is_none()
            );
        }
        let mut fresh = opened();
        fresh["thread"]["id"] = json!("fresh");
        assert!(step(&mut driver, json!({"id":clear["id"],"result":fresh})).fresh_transcript);
        assert!(step(&mut driver, reply(&id, "text", None)).is_empty());
        assert_eq!(driver.view().meta.config_options[0].current, "example");
    }
}

/// A newer pick belongs to the next start even when the previous one
/// fails. Repeating the pair that just succeeded, on the other hand,
/// must leave no override to send or confirm.
#[test]
fn a_newer_pick_survives_unless_it_matches_the_report() {
    for outcome in ["confirmed", "repeated", "rejected"] {
        let (mut driver, start) = starting("model", "text");
        let pick_again = outcome == "repeated";
        pick(
            &mut driver,
            "model",
            if pick_again { "text" } else { "voice" },
        )
        .unwrap();
        if !pick_again {
            pick(&mut driver, "effort", "high").unwrap();
        }
        send(&mut driver, "next", PromptIntent::Queue, None);
        let out = if outcome == "rejected" {
            let out = step(
                &mut driver,
                json!({"id":start["id"],"error":{"code":-32602,"message":"rejected"}}),
            );
            assert_eq!(out.refused_prompts[0].prompt_id, "first");
            assert!(driver.settled_config_overrides().is_none());
            out
        } else {
            let id = read_id(&step(&mut driver, accept(&start)));
            step(&mut driver, finish());
            step(&mut driver, reply(&id, "text", None))
        };
        let next = released(&out);
        if pick_again {
            assert!(
                next["params"].get("model").is_none() && next["params"].get("effort").is_none()
            );
            let ordinary = step(
                &mut driver,
                json!({"id":next["id"],"result":{"turn":{"id":"two"}}}),
            );
            assert!(ordinary.outbound.is_empty() && warnings(&ordinary).is_empty());
        } else {
            assert_eq!(next["params"]["model"], "voice");
            assert_eq!(next["params"]["effort"], "high");
        }
    }
}

/// A metadata answer changes the thread default only. Transient
/// routing controls steer attachments until this turn ends.
#[test]
fn a_reroute_outlives_the_read_but_not_the_turn() {
    let (mut driver, id) = checking();
    step(
        &mut driver,
        json!({"method":"model/rerouted","params":{"threadId":"root","turnId":"one","toModel":"voice"}}),
    );
    step(&mut driver, reply(&id, "text", None));
    assert_eq!(
        driver.settled_config_overrides().unwrap().model.as_deref(),
        Some("text")
    );
    assert_eq!(driver.view().meta.config_options[0].current, "voice");
    assert!(driver.view().meta.audio_supported);
    step(&mut driver, finish());
    assert_eq!(driver.view().meta.config_options[0].current, "text");
    assert!(!driver.view().meta.audio_supported);
}

/// A reroute can arrive on either side of a failed confirmation. Keep
/// its evidence for steering without advertising a confirmed model.
#[test]
fn a_reroute_cannot_confirm_a_failed_switch() {
    for first in [true, false] {
        let (mut driver, id) = checking();
        let reroute = json!({"method":"model/rerouted","params":{"threadId":"root","turnId":"one","toModel":"voice"}});
        let failure = json!({"id":id,"error":{"code":-32601,"message":"unsupported"}});
        let (a, b) = if first {
            (reroute, failure)
        } else {
            (failure, reroute)
        };
        step(&mut driver, a);
        let out = step(&mut driver, b);
        let meta = driver.view().meta;
        assert!(meta.audio_supported);
        assert!(meta.unverified.is_some());
        assert_eq!(meta.config_options[0].current, "Unknown");
        assert!(
            out.events
                .iter()
                .any(|e| matches!(e, DirectAgentOutput::SessionMetaUpdated(m) if m == &meta))
        );
        step(&mut driver, finish());
        assert_eq!(driver.view().meta.config_options[0].current, "Unknown");
        assert!(!driver.view().meta.audio_supported);
    }
}

/// A goal can overtake even the acknowledgement of our turn. Neither
/// a new read nor an answer to our old read could then prove which
/// settings belonged to that turn.
#[test]
fn a_successor_prevents_attribution_to_the_old_turn() {
    for order in ["unaccepted", "checking", "confirmed"] {
        let (mut driver, start) = starting("model", "text");
        step(
            &mut driver,
            json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"one"}}}),
        );
        let id = if order == "unaccepted" {
            None
        } else {
            Some(read_id(&step(&mut driver, accept(&start))))
        };
        if order == "confirmed" {
            step(&mut driver, reply(id.as_ref().unwrap(), "text", None));
        }
        step(&mut driver, finish());
        let goal = step(
            &mut driver,
            json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"goal"}}}),
        );
        assert!(goal.outbound.is_empty());
        let out = if let Some(id) = id {
            assert!(step(&mut driver, reply(&id, "text", None)).is_empty());
            goal
        } else {
            step(&mut driver, accept(&start))
        };
        assert!(out.outbound.is_empty());
        assert_eq!(driver.active_turn.as_deref(), Some("goal"));
        assert_eq!(warnings(&out).len(), usize::from(order != "confirmed"));
        assert_eq!(
            driver.settled_config_overrides().is_some(),
            order == "confirmed"
        );
        assert_eq!(driver.next_deadline_ms(), None);
    }
}

/// A start echo can simultaneously permit a steer and both metadata
/// reads. A late acceptance reply must do none of that work again.
#[test]
fn one_echo_can_write_a_read_a_steer_and_a_child_lookup() {
    let (mut driver, start) = starting("model", "text");
    assert_eq!(driver.step_bound().messages, 20);
    send(&mut driver, "steer", PromptIntent::Default, Some(1));
    assert!(driver.queued("steer"));
    // Stage a provisional child directly so the lookup first becomes
    // eligible on this step, without an intervening driver wakeup.
    driver.roster.observe(
        "root",
        "item/started",
        &json!({"threadId":"root","turnId":"one","item":{
            "id":"activity","type":"subAgentActivity","agentThreadId":"worker","kind":"started"
        }}),
        Some(100),
    );
    let echo = json!({"method":"item/started","params":{"threadId":"root","turnId":"one","item":{
        "type":"userMessage","clientId":start["params"]["clientUserMessageId"]
    }}});
    let out = step(&mut driver, echo);
    assert_eq!(echoes(&out), ["first"]);
    assert_eq!(out.outbound.len(), 3);
    let requests = [sent(&out, 0), sent(&out, 1), sent(&out, 2)];
    for thread in ["root", "worker"] {
        assert!(requests.iter().any(|m| m["method"] == "thread/read"
            && m["params"] == json!({"threadId":thread,"includeTurns":false})));
    }
    assert!(
        requests
            .iter()
            .any(|m| m["method"] == "turn/steer" && m["params"]["expectedTurnId"] == "one")
    );
    assert!(step(&mut driver, accept(&start)).is_empty());
}

/// Simulate rapid clears whose old subscriptions have yet to answer.
/// They compete for slots without blocking input to the current root.
fn leave_unanswered(driver: &mut CodexDriver, count: usize) {
    for n in 0..count {
        driver
            .request(
                Call::Unsubscribe,
                json!({"threadId":format!("old-{n}")}),
                100,
                &mut Effects::default(),
            )
            .unwrap();
    }
}

/// Keep the last two slots for a prompt and an interrupt, and reserve
/// the third against child reads so a check normally fits too.
#[test]
fn pending_calls_leave_room_for_a_steer_and_stop() {
    for count in [MAX_PENDING - 3, MAX_PENDING - 2] {
        let (mut driver, start) = starting("model", "text");
        leave_unanswered(&mut driver, count);
        let out = step(&mut driver, accept(&start));
        if count == MAX_PENDING - 3 {
            read_id(&out);
        } else {
            assert!(out.outbound.is_empty());
            assert_eq!(warnings(&out).len(), 1);
            assert_eq!(driver.view().meta.config_options[0].current, "Unknown");
        }
        assert_eq!(driver.pending.len(), MAX_PENDING - 2);
        only(
            &send(&mut driver, "steer", PromptIntent::Default, Some(1)),
            "turn/steer",
        );
        only(
            &stop(&mut driver, StopTarget::Turn { turn: 1 }),
            "turn/interrupt",
        );
        assert_eq!(driver.pending.len(), MAX_PENDING);
    }
    let mut driver = ready();
    leave_unanswered(&mut driver, MAX_PENDING - 3);
    let out = step(
        &mut driver,
        json!({"method":"item/started","params":{"threadId":"root","turnId":"one",
        "item":{"id":"activity","type":"subAgentActivity","agentThreadId":"worker","kind":"started"}}}),
    );
    assert!(out.outbound.is_empty());
    let id = driver.pending[0].id;
    let out = step(
        &mut driver,
        json!({"id":id,"result":{"status":"notSubscribed"}}),
    );
    assert_eq!(only(&out, "thread/read")["params"]["threadId"], "worker");
}

/// Deferred Stop already targets this start. The first write after
/// acceptance must be the interrupt even though a check is due too.
#[test]
fn deferred_stop_precedes_the_read() {
    let (mut driver, start) = starting("model", "text");
    assert!(
        stop(&mut driver, StopTarget::Turn { turn: 1 })
            .outbound
            .is_empty()
    );
    let out = step(&mut driver, accept(&start));
    assert_eq!(out.outbound.len(), 2);
    assert_eq!(sent(&out, 0)["method"], "turn/interrupt");
    assert_eq!(sent(&out, 1)["method"], "thread/read");
}

/// Guarded needs every real settings update checked even after a
/// metadata reply confirmed the exact pair the user asked for.
#[test]
fn confirmation_cannot_mask_widened_permissions() {
    for confirmed in [true, false] {
        let (mut driver, id) = checking();
        if confirmed {
            step(&mut driver, reply(&id, "text", None));
        }
        assert_eq!(driver.settled_config_overrides().is_some(), confirmed);
        let mut update = report("text", None);
        update["params"]["threadSettings"]["sandboxPolicy"] = json!({"type":"dangerFullAccess"});
        let out = step(&mut driver, update);
        assert!(out.withdraw_unsent && driver.view().yolo_latched);
        assert_eq!(only(&out, "turn/interrupt")["params"]["turnId"], "one");
        assert!(driver.lost_session());
        assert!(step(&mut driver, reply(&id, "text", None)).is_empty());
        assert!(driver.lost_session());
    }
}

/// After a gap, neither a late reply nor a stale-read retry may save a
/// choice. Even a new read proving activity and model must still wait
/// for independent permission evidence through the recovery deadline.
#[test]
fn a_gap_invalidates_both_stages_of_a_check() {
    for stale in [false, true] {
        let (mut driver, id) = checking();
        if stale {
            let out = step(&mut driver, reply(&id, "voice", Some("low")));
            assert!(out.outbound.is_empty() && warnings(&out).is_empty());
        }
        assert!(driver.settings.awaiting_confirmation());
        let scan = start_scan(&mut driver);
        assert!(!driver.settings.awaiting_confirmation());
        assert_eq!(driver.view().meta.config_options[0].current, "Unknown");
        let deadline = driver.next_deadline_ms().unwrap();
        assert_eq!(deadline, 15_100);
        send(&mut driver, "next", PromptIntent::Queue, None);
        let last = history(&mut driver, scan, "completed", json!([]));
        assert_ne!(last, id);
        assert!(live_step(&mut driver, reply(&id, "text", None)).is_empty());
        let mut root = reply(&last, "text", None);
        root["result"]["thread"]["status"] = json!({"type":"idle"});
        let out = live_step(&mut driver, root);
        assert!(out.outbound.is_empty() && !out.withdraw_unsent);
        assert!(driver.queued("next"));
        assert!(driver.settled_config_overrides().is_none());
        assert_eq!(driver.next_deadline_ms(), Some(deadline));
        let mut out = Effects::observed(deadline);
        driver.on_deadline(deadline, &mut out);
        assert!(out.withdraw_unsent);
        assert!(
            matches!(driver.phase(),DriverPhase::Failed(reason) if reason.contains("permission settings"))
        );
    }
}

/// A thread settings update after a gap confirms the defaults. It
/// cannot rule out a turn-only reroute lost in the gap. Wait until the
/// next turn before showing a reading against those defaults.
#[test]
fn context_waits_out_a_turn_with_missing_output() {
    let mut driver = running();
    expect_context(&mut driver, usage("one"), Some((42_000, 100_000)));
    let scan = start_scan(&mut driver);
    let last = history(&mut driver, scan, "inProgress", json!([]));
    activity(&mut driver, last, json!({"type":"active","activeFlags":[]}));
    step(&mut driver, report("example", None));
    assert!(driver.recovery.is_none());
    assert!(step(&mut driver, usage("one")).is_empty());
    step(&mut driver, finish());
    assert!(driver.view().meta.context.is_none());
    step(
        &mut driver,
        json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"next"}}}),
    );
    expect_context(&mut driver, usage("next"), Some((42_000, 100_000)));
}

/// Replaying an intact journal lacks live timestamps, but the model
/// evidence survives. A later call must replace the previous reading.
#[test]
fn context_accepts_an_undated_turn_in_an_intact_journal() {
    let mut driver = running();
    expect_context(&mut driver, usage("one"), Some((42_000, 100_000)));
    step(&mut driver, finish());
    let start = json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"next"}}});
    driver.on_line(
        &serde_json::to_vec(&start).unwrap(),
        Some(&[]),
        &plan(),
        100,
        &mut Effects::default(),
        300,
    );
    assert!(driver.input.active().unwrap().uncertain);
    let mut next = usage("next");
    next["params"]["tokenUsage"]["modelContextWindow"] = json!(200_000);
    expect_context(&mut driver, next, Some((42_000, 200_000)));
}

/// A queued goal may begin while the previous turn still owns a
/// steer's reply. Its model evidence starts with its own notification,
/// even if the preceding turn missed a reroute.
#[test]
fn a_held_successor_does_not_inherit_missing_model_evidence() {
    let mut driver = running();
    driver.settings.context_interrupted = true;
    let steer = only(
        &send(&mut driver, "steer", PromptIntent::Default, Some(1)),
        "turn/steer",
    );
    step(&mut driver, finish());
    step(
        &mut driver,
        json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"next"}}}),
    );
    // A second loss after observing the successor changes the answer.
    // A late reroute of the predecessor can't resolve it.
    let mut interrupted = CodexDriver::restore(driver.save()).unwrap();
    interrupted.settings.context_interrupted = true;
    step(
        &mut interrupted,
        json!({"method":"model/rerouted","params":{"threadId":"root","turnId":"one","toModel":"other"}}),
    );
    let reply = json!({"id":steer["id"],"result":{"turnId":"one"}});
    step(&mut interrupted, reply.clone());
    assert!(step(&mut interrupted, usage("next")).is_empty());
    step(&mut driver, reply);
    expect_context(&mut driver, usage("next"), Some((42_000, 100_000)));
}

/// A run can end without a pending pick to trigger a settings update.
/// Both attached viewers and later snapshots must lose the reading.
#[test]
fn closing_withdraws_context_even_without_a_pick() {
    for failed in [false, true] {
        let mut driver = running();
        expect_context(&mut driver, usage("one"), Some((42_000, 100_000)));
        let mut restored = CodexDriver::restore(driver.save()).unwrap();
        restored.on_restored(
            crate::direct_agent::checkpoint::FORMAT_V13,
            false,
            true,
            &mut Effects::default(),
        );
        assert!(restored.view().meta.context.is_none());
        let mut out = Effects::default();
        if failed {
            driver.fail("lost the connection".into(), &mut out);
        } else {
            driver.on_end(SessionEnd::AgentEnded, 200, &mut out);
        }
        let snapshot = driver.view().meta;
        assert!(snapshot.context.is_none());
        let last = out.events.iter().rev().find_map(|event| match event {
            Event::SessionMetaUpdated(meta) => Some(meta),
            _ => None,
        });
        assert_eq!(last, Some(&snapshot));
    }
}

/// A choice for the next start leaves the current model alone. Once the
/// request is out, neither a late sample nor a failed confirmation can
/// identify the model. Only new evidence can restore the meter.
#[test]
fn context_waits_for_the_effective_model() {
    for confirmed in [false, true] {
        let mut driver = ready();
        let first = only(
            &send(&mut driver, "first", PromptIntent::Default, None),
            "turn/start",
        );
        step(&mut driver, accept(&first));
        expect_context(&mut driver, usage("one"), Some((42_000, 100_000)));
        let original = driver.view().meta.context;
        step(&mut driver, report("voice", Some("high")));
        assert_eq!(driver.view().meta.context, original);
        step(&mut driver, finish());
        assert_eq!(driver.view().meta.context, original);
        pick(&mut driver, "model", "text").unwrap();
        assert_eq!(driver.view().meta.context, original);
        let start = only(
            &send(&mut driver, "next", PromptIntent::Default, None),
            "turn/start",
        );
        assert!(driver.view().meta.context.is_none());
        let id = read_id(&step(
            &mut driver,
            json!({"id":start["id"],"result":{"turn":{"id":"two"}}}),
        ));
        assert!(step(&mut driver, usage("two")).is_empty());
        if confirmed {
            step(&mut driver, reply(&id, "text", None));
        } else {
            step(
                &mut driver,
                json!({"id":id,"error":{"code":-32601,"message":"unsupported"}}),
            );
            assert!(driver.view().meta.unverified.is_some());
            assert!(step(&mut driver, usage("two")).is_empty());
            step(&mut driver, report("text", None));
        }
        assert!(driver.view().meta.context.is_none());
        expect_context(&mut driver, usage("two"), Some((42_000, 100_000)));
        step(&mut driver, report("voice", Some("low")));
        assert!(driver.view().meta.context.is_none());
    }
}

/// An effort change keeps the model, so the user shouldn't lose the meter
/// while Codex confirms it. A viewer can also join or Farhelm can restart
/// in that gap. A failed confirmation still withdraws the reading, and so
/// does a report that names another model after all.
#[test]
fn an_effort_change_keeps_context() {
    for confirmed in [true, false] {
        let mut driver = ready();
        let first = only(
            &send(&mut driver, "first", PromptIntent::Default, None),
            "turn/start",
        );
        step(&mut driver, accept(&first));
        expect_context(&mut driver, usage("one"), Some((42_000, 100_000)));
        let original = driver.view().meta.context;
        step(&mut driver, finish());
        pick(&mut driver, "effort", "high").unwrap();
        let start = only(
            &send(&mut driver, "next", PromptIntent::Default, None),
            "turn/start",
        );
        assert_eq!(start["params"]["model"], "voice");
        assert_eq!(driver.view().meta.context, original);
        let id = read_id(&step(
            &mut driver,
            json!({"id":start["id"],"result":{"turn":{"id":"two"}}}),
        ));
        let mut later = usage("two");
        let sample = &mut later["params"]["tokenUsage"]["last"];
        sample["totalTokens"] = json!(43_000);
        sample["inputTokens"] = json!(41_000);
        expect_context(&mut driver, later, Some((43_000, 100_000)));
        let latest = driver.view().meta.context;

        let mut restored = CodexDriver::restore(driver.save()).unwrap();
        restored.on_restored(
            crate::direct_agent::checkpoint::FORMAT_V13,
            false,
            false,
            &mut Effects::default(),
        );
        assert_eq!(restored.view().meta.context, latest);
        step(&mut restored, report("text", None));
        assert!(restored.view().meta.context.is_none());

        if confirmed {
            step(&mut driver, reply(&id, "voice", Some("high")));
            assert_eq!(driver.view().meta.context, latest);
        } else {
            step(
                &mut driver,
                json!({"id":id,"error":{"code":-32601,"message":"unsupported"}}),
            );
            assert!(driver.view().meta.unverified.is_some());
            assert!(driver.view().meta.context.is_none());
        }
    }
}

/// Ordinary turns share a window. A turn-only reroute can change it twice,
/// once on the way out and once on return. Neither old reading may reappear.
#[test]
fn context_survives_idle_but_not_a_reroute_or_return() {
    let mut driver = running();
    expect_context(&mut driver, usage("one"), Some((42_000, 100_000)));
    let original = driver.view().meta.context;
    step(&mut driver, finish());
    let mut late = usage("one");
    late["params"]["tokenUsage"]["modelContextWindow"] = json!(200_000);
    assert!(step(&mut driver, late).is_empty());
    step(
        &mut driver,
        json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"two"}}}),
    );
    assert_eq!(driver.view().meta.context, original);
    let route = json!({"method":"model/rerouted","params":{"threadId":"root","turnId":"two","toModel":"other"}});
    step(&mut driver, route.clone());
    assert!(driver.view().meta.context.is_none());
    expect_context(&mut driver, usage("two"), Some((42_000, 100_000)));
    step(&mut driver, route);
    assert_eq!(driver.view().meta.context, original);
    let mut done = finish();
    done["params"]["turn"]["id"] = json!("two");
    step(&mut driver, done);
    assert!(driver.view().meta.context.is_none());
}

/// A goal can finish before the pending start gets its ID. That reply
/// may identify a different turn even if both used the same model.
#[test]
fn context_cannot_follow_a_replaced_turn_id() {
    let mut driver = running();
    step(&mut driver, finish());
    let start = only(
        &send(&mut driver, "next", PromptIntent::Default, None),
        "turn/start",
    );
    step(
        &mut driver,
        json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"goal"}}}),
    );
    expect_context(&mut driver, usage("goal"), Some((42_000, 100_000)));
    step(
        &mut driver,
        json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"goal","status":"completed"}}}),
    );
    let mut late = usage("goal");
    late["params"]["tokenUsage"]["modelContextWindow"] = json!(200_000);
    assert!(step(&mut driver, late).is_empty());
    step(
        &mut driver,
        json!({"id":start["id"],"result":{"turn":{"id":"mine"}}}),
    );
    assert_eq!(driver.active_turn.as_deref(), Some("mine"));
    assert!(driver.view().meta.context.is_none());
}

/// The old conversation still owns the reading when a clear is refused.
/// A fresh root on the same model must wait for its own report.
#[test]
fn context_follows_only_a_committed_clear() {
    let mut driver = running();
    expect_context(&mut driver, usage("one"), Some((42_000, 100_000)));
    step(&mut driver, finish());
    for root in ["root", "new"] {
        let mut out = Effects::observed(100);
        driver
            .on_input(DirectAgentInput::NewConversation, &plan(), 100, &mut out)
            .unwrap();
        let config = only(&out, "config/read");
        let start = only(
            &step(
                &mut driver,
                json!({"id":config["id"],"result":{"config":{"model_provider":"openai"},"layers":[]}}),
            ),
            "thread/start",
        );
        let mut candidate = opened();
        candidate["thread"]["id"] = json!(root);
        let out = step(&mut driver, json!({"id":start["id"],"result":candidate}));
        assert_eq!(out.fresh_transcript, root == "new");
        assert_eq!(driver.view().meta.context.is_some(), root == "root");
    }
}
