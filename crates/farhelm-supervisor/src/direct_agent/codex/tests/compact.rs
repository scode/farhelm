//! The compact RPC doesn't identify a turn. Replay each event from
//! checkpoint state so the test also exercises the evidence needed
//! when the supervisor disappears between any two events.

use super::*;
use farhelm_proto::direct_agent::{ContextSource, ContextUsage};

/// Start with an accepted user prompt and an ordinary reading. The
/// fresh thread supplies the responder version under test.
fn idle(version: &str) -> CodexDriver {
    let mut driver = opening();
    driver.settings.compact.initialize(&json!({
        "userAgent":"farhelm/0.180.0 (fixture)", "platformFamily":"unix","platformOs":"linux"
    }));
    let mut result = opened();
    result["thread"]["cliVersion"] = version.into();
    step(&mut driver, json!({"id":6,"result":result}));
    assert!(!driver.view().meta.compact_supported);
    let start = send(&mut driver, "first", PromptIntent::Default, None);
    let id = sent(&start, 0)["id"].clone();
    step(&mut driver, json!({"id":id,"result":{"turn":{"id":"one"}}}));
    step(&mut driver, usage("one"));
    step(
        &mut driver,
        json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"one","status":"completed"}}}),
    );
    let meta = driver.view().meta;
    assert_eq!(meta.context, ContextUsage::new(42_000, 100_000));
    assert!(meta.compact_supported);
    driver
}

/// Runtime tests exercise the run and conversation check before the
/// input reaches this boundary.
fn request(driver: &mut CodexDriver) -> Result<Effects, String> {
    let mut out = Effects::observed(100);
    driver.on_input(
        DirectAgentInput::Compact {
            request_id: "viewer-request".into(),
            run: farhelm_proto::FailedRun::Id([1; 16]),
            conversation: 0,
        },
        &plan(),
        100,
        &mut out,
    )?;
    Ok(out)
}

/// The only outbound message is a root-scoped mutation. Leave the
/// response pending so a notification can win the race.
fn dispatched(driver: &mut CodexDriver) {
    let out = request(driver).unwrap();
    assert_eq!(out.outbound.len(), 1);
    assert_eq!(out.outbound[0].kind, OutboundKind::Compact);
    assert!(out.outbound[0].prompt_id.is_none());
    let rpc = sent(&out, 0);
    assert_eq!(
        rpc,
        json!({"id":8,"method":"thread/compact/start","params":{"threadId":"root"}})
    );
    assert_eq!(out.events, [Event::SessionMetaUpdated(driver.view().meta)]);
    driver.compact_assigned(Some(1024));
}

/// The empty acknowledgement alone leaves the viewer waiting.
fn accepted(driver: &mut CodexDriver) {
    dispatched(driver);
    assert!(step(driver, json!({"id":8,"result":{}})).is_empty());
    assert_busy(driver);
}

/// A running operation hides both the old meter and its internal
/// peer turn, while preserving the Restart target.
fn assert_busy(driver: &CodexDriver) {
    let view = driver.view();
    assert_eq!(view.meta.compact.unwrap().status, CompactStatus::Running);
    assert_eq!(view.meta.context, None);
    assert!(view.turn.is_none());
    assert_eq!(view.conversation.as_deref(), Some("root"));
}

/// Keep both boundaries on the same peer turn, distinct from the
/// last accepted prompt.
fn turn(status: &str) -> Value {
    let method = if status == "inProgress" {
        "turn/started"
    } else {
        "turn/completed"
    };
    json!({"method":method,"params":{"threadId":"root","turn":{
        "id":"compact","clientTurnId":null,"items":[],"status":status,"error":null
    }}})
}

/// Only this item ID can complete the replacement in these fixtures.
fn item(method: &str) -> Value {
    json!({"method":method,"params":{"threadId":"root","turnId":"compact",
        "item":{"type":"contextCompaction","id":"replacement"}}})
}

/// Sanitized reports in the order observed with app-server 0.180.0.
/// The cumulative count belongs to earlier calls.
fn report() -> Value {
    let mut message = usage("compact");
    let usage = &mut message["params"]["tokenUsage"];
    usage["modelContextWindow"] = json!(258_400);
    usage["last"] = json!({"totalTokens":34_498,"inputTokens":0,"cachedInputTokens":0,
        "cacheWriteInputTokens":0,"outputTokens":0,"reasoningOutputTokens":0});
    message
}

/// Observe the stream without allowing a hidden second prompt or a
/// synthetic turn boundary to pass unnoticed.
fn observe(driver: &mut CodexDriver, event: Value) {
    let out = step(driver, event);
    assert!(out.outbound.is_empty());
    assert!(
        out.events.iter().all(|e| matches!(
            e,
            Event::SessionMetaUpdated(_)
                | Event::Notice {
                    kind: NoticeKind::Info,
                    ..
                }
        )),
        "{:?}",
        out.events
    );
    assert_busy(driver);
}

/// Stop just before a usage notification can first be attributed
/// to the replacement.
fn inside_item(version: &str) -> CodexDriver {
    let mut driver = idle(version);
    accepted(&mut driver);
    observe(&mut driver, turn("inProgress"));
    observe(&mut driver, item("item/started"));
    driver
}

/// The item completion can mark an installed replacement even when
/// a later hook aborts the turn.
fn settle(driver: &mut CodexDriver, status: &str, outcome: CompactStatus) {
    observe(driver, item("item/completed"));
    end(driver, status, outcome);
}

/// Settlement must update already attached viewers and the next
/// snapshot together, without adding an empty completion to history.
fn end(driver: &mut CodexDriver, status: &str, outcome: CompactStatus) {
    let out = step(driver, turn(status));
    let view = driver.view();
    assert_eq!(view.meta.compact.as_ref().unwrap().status, outcome);
    assert_eq!(
        out.events.last(),
        Some(&Event::SessionMetaUpdated(view.meta))
    );
    assert!(
        out.events
            .iter()
            .all(|e| matches!(e, Event::SessionMetaUpdated(_)))
    );
    assert!(out.outbound.is_empty());
    assert_eq!(driver.next_deadline_ms(), None);
}

/// One report between the two item boundaries becomes visible only
/// on success. A later ordinary report with identical counts changes
/// the label and must reach the viewer.
#[test]
fn manual_compaction_publishes_one_verified_estimate() {
    let mut driver = inside_item("0.180.0");
    observe(&mut driver, report());
    assert!(state_fits_format(16, &driver.save()).is_err());
    assert!(state_fits_format(17, &driver.save()).is_ok());
    settle(&mut driver, "completed", CompactStatus::Succeeded);
    let pair = driver.view().meta.context.unwrap();
    assert_eq!(
        (pair.used, pair.size, pair.source),
        (34_498, 258_400, ContextSource::CodexEstimate)
    );
    let mut start = turn("inProgress");
    start["params"]["turn"]["id"] = json!("next");
    step(&mut driver, start);
    assert!(driver.view().meta.compact.is_none());
    assert_eq!(driver.view().meta.context, Some(pair));
    let mut actual = report();
    actual["params"]["turnId"] = json!("next");
    actual["params"]["tokenUsage"]["last"]["inputTokens"] = json!(34_498);
    expect_context(&mut driver, actual, Some((34_498, 258_400)));
}

/// The same shape can describe a synthetic fill whose increment is
/// below capacity. Even an otherwise successful turn mustn't publish
/// that, a duplicate, a stale report or an out-of-range count.
#[test]
fn ambiguous_usage_never_supplies_an_estimate() {
    let mut samples = vec![
        vec![],
        vec![report(), report()],
        vec![usage("compact")],
        // The local path reports the summary call before recomputation.
        vec![usage("compact"), report()],
    ];
    for (field, value) in [
        ("/tokenUsage/total/totalTokens", json!(258_400)),
        ("/tokenUsage/last/totalTokens", json!(0)),
        ("/tokenUsage/last/totalTokens", json!(258_401)),
        ("/tokenUsage/last/totalTokens", json!(u64::MAX)),
        ("/tokenUsage/last/inputTokens", json!(1)),
        ("/tokenUsage/last/outputTokens", json!(1)),
        ("/tokenUsage/last/cacheWriteInputTokens", json!(1)),
        ("/tokenUsage/last/cachedInputTokens", Value::Null),
        ("/tokenUsage/last/reasoningOutputTokens", json!(-1)),
        ("/tokenUsage/modelContextWindow", json!(0)),
        ("/tokenUsage/modelContextWindow", json!(u64::MAX)),
        ("/threadId", json!("child")),
        ("/turnId", json!("one")),
    ] {
        let mut event = report();
        *event["params"].pointer_mut(field).unwrap() = value;
        samples.push(vec![event]);
    }
    samples.push(vec![report(),json!({"method":"model/rerouted","params":{"threadId":"root","turnId":"compact","toModel":"other"}})]);
    for events in samples {
        let mut driver = inside_item("0.180.0");
        for event in events {
            observe(&mut driver, event);
        }
        let saved = driver.save();
        assert!(
            saved["settings"]["compact"]["pending"]
                .get("sample")
                .is_none()
        );
        settle(&mut driver, "completed", CompactStatus::Succeeded);
        assert_eq!(driver.view().meta.context, None);
    }
}

/// An update should keep the meter. Only a fresh thread can identify
/// the responder independently of the handshake. On resume, even a
/// plausible creator version must neither grant nor revoke estimates.
#[test]
fn estimates_use_the_live_responder_version() {
    use super::super::compact::{Peer, State};

    for (version, eligible) in [
        ("0.179.9", false),
        ("0.180.0-alpha.1", false),
        ("", false),
        ("0.180", false),
        ("0.181.0junk", false),
        ("0.180.0", true),
        ("0.180.0+build", true),
        ("0.180.1", true),
        ("0.181.0-alpha.1", true),
        ("0.181.0", true),
        ("1.0.0", true),
    ] {
        let mut driver = inside_item(version);
        observe(&mut driver, report());
        settle(&mut driver, "completed", CompactStatus::Succeeded);
        assert_eq!(
            driver.view().meta.context.map(|c| c.source),
            eligible.then_some(ContextSource::CodexEstimate),
            "{version}"
        );

        let mut state = State::default();
        state.initialize(&json!({
            "userAgent":format!("farhelm/{version} (fixture) farhelm/1.0.0"),
            "platformFamily":"unix", "platformOs":"linux"
        }));
        let creator = if eligible { "0.179.9" } else { "1.0.0" };
        state.opened(&json!({"cliVersion":creator}), true);
        let expected = if eligible { Peer::V180 } else { Peer::Stable };
        assert_eq!(state.peer, Some(expected), "{version}");
    }
}

/// A stale item, a lost boundary, a change of goal and a failed turn
/// cannot all be described as successful compaction without a meter.
#[test]
fn uncertain_compaction_never_publishes_staged_context() {
    for event in [
        turn("inProgress"),
        item("item/started"),
        json!({"method":"thread/goal/updated","params":{"threadId":"root","goal":{"status":"active"}}}),
    ] {
        let mut driver = inside_item("0.180.0");
        observe(&mut driver, report());
        observe(&mut driver, event);
        settle(&mut driver, "completed", CompactStatus::Uncertain);
        assert_eq!(driver.view().meta.context, None);
    }
    for (status, early) in [
        ("failed", CompactStatus::Failed),
        ("interrupted", CompactStatus::Stopped),
    ] {
        let mut driver = inside_item("0.180.0");
        end(&mut driver, status, early);
        let mut driver = inside_item("0.180.0");
        observe(&mut driver, report());
        settle(&mut driver, status, CompactStatus::Uncertain);
        assert_eq!(driver.view().meta.context, None);
    }
    let mut driver = inside_item("0.180.0");
    observe(&mut driver, report());
    let mut stripped = driver.save();
    assert!(omit_context(&mut stripped));
    let mut adopted = CodexDriver::restore(stripped).unwrap();
    settle(&mut adopted, "completed", CompactStatus::Succeeded);
    assert_eq!(adopted.view().meta.context, None);
}

/// No new authority follows from loading an old host. Reject a staged
/// permission and a second request without touching the first one.
#[test]
fn compaction_requires_a_live_idle_root() {
    let mut old = running();
    step(
        &mut old,
        json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"one","status":"completed"}}}),
    );
    assert!(!old.view().meta.compact_supported);
    assert!(request(&mut old).is_err());
    let mut driver = idle("0.180.0");
    choose_permission(&mut driver, "Full access");
    let before = driver.save();
    assert!(request(&mut driver).is_err());
    assert_eq!(driver.save(), before);
    let mut driver = idle("0.180.0");
    accepted(&mut driver);
    assert!(request(&mut driver).is_err());
    assert!(
        driver
            .on_input(
                DirectAgentInput::NewConversation,
                &plan(),
                100,
                &mut Effects::default()
            )
            .is_err()
    );
    assert_busy(&driver);
}

/// Stop must wait for the actual compact item. A stale target is
/// harmless, and expiry can't turn a missing completion into a retry.
#[test]
fn compaction_stop_and_timeout_do_not_retry() {
    let mut driver = idle("0.180.0");
    accepted(&mut driver);
    let target = |id: &str| StopTarget::Compact {
        request_id: id.into(),
    };
    assert!(stop(&mut driver, target("other")).is_empty());
    assert!(stop(&mut driver, target("viewer-request")).is_empty());
    observe(&mut driver, turn("inProgress"));
    let interrupt = step(&mut driver, item("item/started"));
    assert_eq!(sent(&interrupt, 0)["method"], "turn/interrupt");
    assert_eq!(sent(&interrupt, 0)["params"]["turnId"], "compact");
    observe(&mut driver, report());
    end(&mut driver, "interrupted", CompactStatus::Stopped);
    assert_eq!(driver.view().meta.context, None);
    let mut driver = inside_item("0.180.0");
    observe(&mut driver, report());
    let mut out = Effects::default();
    assert_eq!(driver.next_deadline_ms(), Some(100 + 30 * 60_000));
    driver.on_deadline(100 + 5 * 60_000, &mut out);
    assert!(out.is_empty());
    assert_busy(&driver);
    driver.on_deadline(driver.next_deadline_ms().unwrap(), &mut out);
    assert_eq!(
        driver.view().meta.compact.unwrap().status,
        CompactStatus::Uncertain
    );
    assert_eq!(driver.view().meta.context, None);
    assert!(out.outbound.iter().all(|m| m.kind == OutboundKind::Cancel));
}

/// History can restore normal conversation activity after a gap. It
/// cannot prove the staged report was the only one. Losing the
/// connection during recovery must leave an explicit unknown result.
#[test]
fn output_loss_invalidates_a_staged_compaction() {
    let mut driver = inside_item("0.180.0");
    observe(&mut driver, report());
    let mut loss = Effects::observed(100);
    driver.on_gap(&[], &plan(), 100, &mut loss);
    assert_eq!(sent(&loss, 0)["method"], "thread/turns/list");
    let saved = driver.save();
    let pending = &saved["settings"]["compact"]["pending"];
    assert!(pending.get("sample").is_none());
    assert_eq!(pending["ambiguous"], true);
    let mut adopted = CodexDriver::restore(saved).unwrap();
    let mut end = Effects::observed(200);
    adopted.on_end(SessionEnd::ProtocolBroken, 200, &mut end);
    let meta = adopted.view().meta;
    assert!(!meta.compact_supported);
    assert_eq!(meta.compact.unwrap().status, CompactStatus::Uncertain);
    assert_eq!(meta.context, None);
    assert!(end.outbound.is_empty());
}

/// A conclusive method refusal disables the live capability. A late
/// result cannot reopen the operation or release a deferred Stop.
#[test]
fn compact_refusal_withdraws_live_support() {
    let mut driver = idle("0.180.0");
    let out = request(&mut driver).unwrap();
    let id = sent(&out, 0)["id"].clone();
    driver.compact_assigned(Some(1024));
    step(
        &mut driver,
        json!({"id":id,"error":{"code":-32601,"message":"method not found"}}),
    );
    let meta = driver.view().meta;
    assert!(!meta.compact_supported);
    assert_eq!(meta.compact.unwrap().status, CompactStatus::Failed);
    assert!(step(&mut driver, json!({"id":id,"result":{}})).is_empty());
    assert!(request(&mut driver).is_err());
}

/// The RPC handler and the task that starts the turn run independently.
/// Restore at each event, including after the turn, the item and Stop,
/// before delivering the empty acknowledgement.
#[test]
fn compaction_notifications_can_precede_acceptance() {
    for early_item in [false, true] {
        let mut driver = idle("0.180.0");
        dispatched(&mut driver);
        observe(&mut driver, turn("inProgress"));
        if early_item {
            observe(&mut driver, item("item/started"));
        }
        observe(&mut driver, json!({"id":8,"result":{}}));
        if !early_item {
            observe(&mut driver, item("item/started"));
        }
        observe(&mut driver, report());
        settle(&mut driver, "completed", CompactStatus::Succeeded);
        assert_eq!(driver.view().meta.context.unwrap().used, 34_498);
    }
    let mut driver = idle("0.180.0");
    dispatched(&mut driver);
    observe(&mut driver, turn("inProgress"));
    observe(&mut driver, item("item/started"));
    assert!(stop(&mut driver, compact_target()).is_empty());
    let interrupt = step(&mut driver, json!({"id":8,"result":{}}));
    assert_interrupt(&interrupt);
    end(&mut driver, "interrupted", CompactStatus::Stopped);
}

/// An explicit Stop must address the original peer turn exactly once.
fn assert_interrupt(out: &Effects) {
    assert_eq!(out.outbound.len(), 1);
    let interrupt = sent(out, 0);
    assert_eq!(interrupt["method"], "turn/interrupt");
    assert_eq!(
        interrupt["params"],
        json!({"threadId":"root","turnId":"compact"})
    );
}

/// Use the operation ID from request(), never its hidden turn number.
fn compact_target() -> StopTarget {
    StopTarget::Compact {
        request_id: "viewer-request".into(),
    }
}

/// Ambiguity after a match removes the reading, but Stop still has
/// an owner. A goal that intervened before the item is different.
#[test]
fn stop_survives_lost_compaction_outcome() {
    let goal = json!({"method":"thread/goal/updated","params":{"threadId":"root","goal":{"status":"active"}}});
    for gap in [false, true] {
        let mut driver = inside_item("0.180.0");
        if gap {
            driver.on_gap(&[], &plan(), 100, &mut Effects::default());
        } else {
            observe(&mut driver, goal.clone());
        }
        let mut adopted = CodexDriver::restore(driver.save()).unwrap();
        assert_interrupt(&stop(&mut adopted, compact_target()));
    }
    let mut driver = idle("0.180.0");
    accepted(&mut driver);
    observe(&mut driver, turn("inProgress"));
    observe(&mut driver, goal);
    observe(&mut driver, item("item/started"));
    assert!(stop(&mut driver, compact_target()).is_empty());
}

/// Recover one dedicated turn after the previous ordinary prompt.
/// The history entry can prove which turn to stop, never how much
/// context remains. Leave the final thread/activity read outstanding.
fn recover_history(driver: &mut CodexDriver, running: bool) -> Value {
    let mut loss = Effects::observed(100);
    driver.on_gap(&[], &plan(), 100, &mut loss);
    let scan = sent(&loss, 0);
    assert_eq!(scan["method"], "thread/turns/list");
    let status = if running { "inProgress" } else { "completed" };
    let out = live_step(
        driver,
        json!({"id":scan["id"],"result":{"data":[
        {"id":"compact","status":status},{"id":"one","status":"completed"}],"nextCursor":null}}),
    );
    let items = sent(&out, 0);
    assert_eq!(items["method"], "thread/items/list");
    assert_eq!(items["params"]["turnId"], "compact");
    let mut entry = item("item/started")["params"].take();
    if !running {
        entry["completedAtMs"] = json!(123);
    }
    let out = live_step(
        driver,
        json!({"id":items["id"],"result":{"data":[entry],"nextCursor":null}}),
    );
    let check = sent(&out, 0);
    assert_eq!(check["method"], "thread/read");
    check["id"].clone()
}

/// The final read travels after the mutation on the same stream.
/// Losing both notifications and even the reply still allows an
/// uncertain result after verified recovery. A root read can't
/// restore coverage of lost background work.
#[test]
fn recovery_to_idle_releases_compaction_without_inventing_success() {
    for acknowledged in [false, true] {
        for early_settings in [false, true] {
            let mut driver = idle("0.180.0");
            if acknowledged {
                accepted(&mut driver);
            } else {
                dispatched(&mut driver);
            }
            let last = recover_history(&mut driver, false);
            if early_settings {
                live_step(&mut driver, settings_update("root"));
            }
            assert_busy(&driver);
            let out = activity(&mut driver, last, json!({"type":"idle"}));
            assert!(out.outbound.is_empty());
            assert!(
                out.events
                    .iter()
                    .all(|e| matches!(e, Event::SessionMetaUpdated(_))),
                "{:?}",
                out.events
            );
            if !early_settings {
                assert_busy(&driver);
                let out = step(&mut driver, settings_update("root"));
                assert!(out.outbound.is_empty());
            }
            let mut driver = CodexDriver::restore(driver.save()).unwrap();
            assert_eq!(driver.phase(), DriverPhase::Ready);
            assert_eq!(driver.next_deadline_ms(), None);
            let meta = driver.view().meta;
            assert_eq!(meta.compact.unwrap().status, CompactStatus::Uncertain);
            assert!(meta.context.is_none());
            assert!(step(&mut driver, json!({"id":8,"result":{}})).is_empty());
            step(
                &mut driver,
                json!({"method":"thread/goal/cleared","params":{"threadId":"root"}}),
            );
            assert!(!driver.view().meta.compact_supported);
            let out = send(&mut driver, "after-gap", PromptIntent::Default, None);
            assert_eq!(sent(&out, 0)["method"], "turn/start");
        }
    }
}

/// A gap after a matched turn can hide item/started. A single open
/// compact item on that turn restores only the deferred Stop target.
#[test]
fn recovered_item_authorizes_only_stop() {
    let mut driver = idle("0.180.0");
    accepted(&mut driver);
    observe(&mut driver, turn("inProgress"));
    let last = recover_history(&mut driver, true);
    assert!(stop(&mut driver, compact_target()).is_empty());
    live_step(&mut driver, settings_update("root"));
    let out = activity(&mut driver, last, json!({"type":"active","activeFlags":[]}));
    assert_interrupt(&out);
    observe(&mut driver, report());
    settle(&mut driver, "completed", CompactStatus::Uncertain);
    assert!(driver.view().meta.context.is_none());
}

/// A prepared prefix and a later foreground pass can share a turn.
/// There is no single replacement item to attribute the estimate to.
#[test]
fn two_compaction_items_do_not_publish_an_estimate() {
    let mut driver = inside_item("0.180.0");
    observe(&mut driver, report());
    observe(&mut driver, item("item/completed"));
    for method in ["item/started", "item/completed"] {
        let mut next = item(method);
        next["params"]["item"]["id"] = json!("foreground");
        observe(&mut driver, next);
    }
    end(&mut driver, "completed", CompactStatus::Uncertain);
    assert!(driver.view().meta.context.is_none());
}

/// An unsolicited turn can start before the host finishes delivering
/// Compact. Its automatic compaction is neither the requested operation
/// nor a safe target for the viewer's Stop, even after adoption.
#[test]
fn earlier_work_cannot_settle_or_receive_compact_stop() {
    for (assigned, withdrawable) in [(false, true), (true, true), (true, false)] {
        let mut driver = idle("0.180.0");
        let request = request(&mut driver).unwrap();
        assert_eq!(request.outbound[0].kind, OutboundKind::Compact);
        if assigned {
            driver.compact_assigned(Some(1024));
        }
        let mut out = Effects::observed(100);
        out.compact_withdrawable = withdrawable;
        driver.on_line(
            &serde_json::to_vec(&turn("inProgress")).unwrap(),
            Some(&[OutboundKind::Compact]),
            &plan(),
            100,
            &mut out,
            200,
        );
        assert!(out.outbound.is_empty());
        assert!(driver.view().turn.is_some());
        if withdrawable {
            driver.compact_assigned(None);
            let restored = CodexDriver::restore(driver.save()).unwrap();
            assert_eq!(
                restored.view().meta.compact.unwrap().status,
                CompactStatus::Failed
            );
            continue;
        }
        step(&mut driver, json!({"id":8,"result":{}}));
        step(&mut driver, item("item/started"));
        assert!(
            stop(
                &mut driver,
                StopTarget::Compact {
                    request_id: "viewer-request".into()
                }
            )
            .outbound
            .is_empty()
        );
        step(&mut driver, item("item/completed"));
        step(&mut driver, turn("completed"));
        assert_busy(&driver);
        let restored = CodexDriver::restore(driver.save()).unwrap();
        assert_busy(&restored);
        assert_eq!(restored.settings.compact.start, Some(1024));
    }
}

/// A turn of Codex's own begins after the host promised to deliver
/// Compact. The viewer sees both, and the compaction owns neither the
/// turn's outcome nor its Stop.
fn beside_an_earlier_turn() -> (CodexDriver, u64) {
    let mut driver = idle("0.180.0");
    request(&mut driver).unwrap();
    driver.compact_assigned(Some(1024));
    let mut out = Effects::observed(100);
    assert!(!out.compact_withdrawable);
    driver.on_line(
        &serde_json::to_vec(&turn("inProgress")).unwrap(),
        Some(&[OutboundKind::Compact]),
        &plan(),
        100,
        &mut out,
        200,
    );
    let view = driver.view();
    assert!(view.meta.compacting());
    let turn = view.turn.expect("the viewer sees Codex's own turn").turn;
    (driver, turn)
}

/// A gap or an ending while both run must say what became of the turn the
/// viewer watched start. Otherwise its row keeps working forever and
/// text lost in the gap goes unmentioned.
#[test]
fn compaction_does_not_hide_the_end_of_an_earlier_turn() {
    let (driver, turn) = beside_an_earlier_turn();
    let adopt = || CodexDriver::restore(driver.save()).unwrap();
    let mut out = Effects::observed(101);
    adopt().on_gap(&[], &plan(), 101, &mut out);
    assert!(
        out.events
            .iter()
            .any(|e| matches!(e, Event::TurnUncertain { turn: t, .. } if *t == turn)),
        "{:?}",
        out.events
    );
    let mut out = Effects::observed(101);
    adopt().on_end(SessionEnd::ProtocolBroken, 101, &mut out);
    let finished: Vec<_> = out
        .events
        .iter()
        .filter(|e| matches!(e, Event::TurnFinished { .. }))
        .collect();
    assert!(
        matches!(finished.as_slice(), [Event::TurnFinished { turn: t, .. }] if *t == turn),
        "{:?}",
        out.events
    );
}

/// Codex can turn the request down because it is already working. That
/// must end only the compaction. Treating it as a broken connection would
/// take the earlier turn down too. The update has to describe the model
/// serving that turn, as a reattachment would, or the desktop refuses a
/// recording the turn accepts.
#[test]
fn a_refusal_beside_an_earlier_turn_ends_only_the_compaction() {
    let (driver, turn) = beside_an_earlier_turn();
    let mut saved = driver.save();
    saved["settings"]["models"] = json!([{"model":"voice","label":"Voice","efforts":[],
        "default_effort":null,"audio":true,"image":false}]);
    let mut driver = CodexDriver::restore(saved).unwrap();
    step(
        &mut driver,
        json!({"method":"model/rerouted","params":{"threadId":"root","turnId":"compact","toModel":"voice"}}),
    );
    assert!(driver.view().meta.audio_supported);
    let out = step(
        &mut driver,
        json!({"id":8,"error":{"code":-32600,"message":"busy"}}),
    );
    let view = driver.view();
    assert_eq!(out.events, [Event::SessionMetaUpdated(view.meta.clone())]);
    assert!(view.meta.audio_supported);
    assert_eq!(view.meta.compact.unwrap().status, CompactStatus::Failed);
    assert_eq!(view.turn.unwrap().turn, turn);
    assert_interrupt(&stop(&mut driver, StopTarget::Turn { turn }));
}
