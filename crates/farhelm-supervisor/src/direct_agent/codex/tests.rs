//! Script the server one line at a time. Normally round-trip the driver
//! between lines so a lost correlation field shows up at its first use.
//! Recovery tests choose the adoption point because it discards pages.

mod compact;
mod switch;

use super::*;
use crate::direct_agent::checkpoint::tests::fixture_plan;
use farhelm_proto::direct_agent::{
    DirectAgentOutput as Event, IfWaiting, PromptIntent, StopTarget, WaitsOn,
};

/// Start a new thread with instructions but no launch prompt. Nothing
/// beyond the opening handshake should be needed to reach Ready.
fn plan() -> LaunchPlan {
    LaunchPlan {
        initial_prompt: None,
        conversation: None,
        model: None,
        effort: None,
        ..fixture_plan()
    }
}

/// Drive one real decoding step and verify the write-ahead reservation
/// against the actual serialized messages, including their newlines.
fn step(driver: &mut CodexDriver, message: Value) -> Effects {
    *driver = CodexDriver::restore(driver.save()).unwrap();
    live_step(driver, message)
}

/// Continue a single supervisor's stream, keeping any private history
/// pages in memory until the scan completes.
fn live_step(driver: &mut CodexDriver, message: Value) -> Effects {
    step_at(driver, message, 100, 200)
}

/// Vary observation time independently of journal position. Deadlines
/// use the former and the ordering of switches for Restart uses the latter.
fn step_at(driver: &mut CodexDriver, message: Value, now: u64, offset: u64) -> Effects {
    let mut out = Effects::observed(now);
    driver.on_line(
        &serde_json::to_vec(&message).unwrap(),
        Some(&[]),
        &plan(),
        now,
        &mut out,
        offset,
    );
    let bound = driver.step_bound();
    assert!(out.outbound.len() <= bound.messages);
    assert!(out.outbound.iter().map(|m| m.bytes.len()).sum::<usize>() <= bound.bytes);
    out
}

/// Decode only a whole Codex line. A stray ACP version tag would
/// indicate the wrong protocol's encoding got onto this stream.
fn sent(out: &Effects, index: usize) -> Value {
    let bytes = &out.outbound[index].bytes;
    assert_eq!(bytes.last(), Some(&b'\n'));
    let message = rpc::decode(bytes).unwrap();
    assert!(message.get("jsonrpc").is_none());
    message
}

/// Stop immediately before gateway authorization, the last point
/// before provider-dependent work may start.
fn waiting_for_gateway() -> CodexDriver {
    let mut driver = CodexDriver::new(17);
    let mut out = Effects::observed(100);
    driver.begin(&plan(), &mut out);
    assert_eq!(out.outbound.len(), 1);
    let init = sent(&out, 0);
    assert_eq!(init["method"], "initialize");
    assert_eq!(init["params"]["capabilities"]["explicitGatewayOauth"], true);
    assert_eq!(init["params"]["capabilities"]["experimentalApi"], false);
    let out = step(
        &mut driver,
        json!({"id":init["id"],"result":{"codexHome":"/codex"}}),
    );
    assert_eq!(out.outbound.len(), 2);
    assert_eq!(sent(&out, 0), json!({"method":"initialized"}));
    assert_eq!(sent(&out, 1)["method"], "account/gatewayOAuth/read");
    driver
}

/// Check the RPC order and instruction boundary before making the
/// root authoritative. Never adopt identity from thread/started.
fn opening() -> CodexDriver {
    opening_with_models(json!([]))
}

/// Keep the handshake identical when a test needs actual menu choices.
fn opening_with_models(models: Value) -> CodexDriver {
    let mut driver = waiting_for_gateway();
    let gateway = json!({"providerId":"openai","required":false,"status":null,"error":null});
    let out = step(&mut driver, json!({"id":2,"result":gateway}));
    assert_eq!(sent(&out, 0)["method"], "model/list");
    let out = step(
        &mut driver,
        json!({"id":3,"result":{"data":models,"nextCursor":null}}),
    );
    assert_eq!(sent(&out, 0)["method"], "configRequirements/read");
    let out = step(&mut driver, json!({"id":4,"result":{"requirements":null}}));
    let read = sent(&out, 0);
    assert_eq!(read["method"], "config/read");
    assert_eq!(
        read["params"],
        json!({"cwd":plan().cwd,"includeLayers":true})
    );
    let settings = json!({"config":{"model_provider":"openai","developer_instructions":"existing","private":"do not copy"},"layers":[]});
    let out = step(&mut driver, json!({"id":5,"result":settings}));
    let start = sent(&out, 0);
    assert_eq!(start["method"], "thread/start");
    assert_eq!(
        start["params"]["developerInstructions"],
        "existing\n\nFarhelm instructions pointer"
    );
    assert_eq!(start["params"]["ephemeral"], false);
    assert_eq!(start["params"]["approvalsReviewer"], "auto_review");
    assert!(start["params"].get("baseInstructions").is_none());
    assert!(!start.to_string().contains("do not copy"));
    assert!(!driver.save().to_string().contains("existing"));
    step(
        &mut driver,
        json!({"method":"thread/started","params":{"thread":{"id":"child"}}}),
    );
    assert_eq!(driver.phase(), DriverPhase::Starting);
    assert_eq!(driver.unconfirmed_conversation(), None);
    driver
}

/// Both copies of the folder and provider need to agree with the
/// earlier read for this to be a usable Guarded opening.
fn opened() -> Value {
    json!({
        "thread":{"id":"root","cwd":plan().cwd,"modelProvider":"openai","parentThreadId":null,"ephemeral":false,"source":"appServer"},
        "model":"example","reasoningEffort":null,"modelProvider":"openai","cwd":plan().cwd,
        "approvalPolicy":"on-request","approvalsReviewer":"auto_review",
        "sandbox":{"type":"workspaceWrite","networkAccess":false,"excludeTmpdirEnvVar":false,"excludeSlashTmp":false,"writableRoots":[]}
    })
}

/// Use the real handshake and the exact same mode identities as the
/// viewer. A selection alone must never write a turn to the agent.
fn choose_permission(driver: &mut CodexDriver, name: &str) {
    choose_for(driver, name, &plan());
}

/// A Full access launch must retain its own profile checks on the way
/// back to a restricted setting.
fn choose_for(driver: &mut CodexDriver, name: &str, launch: &LaunchPlan) {
    use farhelm_proto::direct_agent::permissions::*;
    let offer = driver.permission_offer(launch).expect("native options");
    assert_eq!(offer.unavailable, None);
    let id = offer
        .choices
        .iter()
        .find(|c| c.name == name)
        .unwrap()
        .id
        .clone();
    let mut out = Effects::observed(100);
    driver
        .change_permission(
            &PermissionChange {
                binding: PermissionBinding {
                    viewer: [1; 16],
                    run: [2; 16],
                    conversation: 0,
                    revision: 1,
                },
                request: [offer.pending.map_or(1, |p| p.request[0] + 1); 16],
                target: PermissionTarget::Choose(id),
            },
            launch,
            &mut out,
        )
        .unwrap();
    assert!(out.outbound.is_empty());
}

/// A staged elevation must be replaceable or cancellable before the
/// viewer sends a new prompt. Neither a Stop nor a gap proves acceptance.
#[test]
fn only_a_new_accepted_turn_can_change_permissions() {
    for case in [
        "cancel",
        "replace",
        "lost",
        "stop",
        "ambiguous",
        "autonomous",
    ] {
        let mut driver = opening();
        step(&mut driver, json!({"id":6,"result":opened()}));
        choose_permission(&mut driver, "Full access");
        let offer = driver.permission_offer(&plan()).unwrap();
        assert!(offer.summary.pending_elevation);
        assert!(!offer.pending.unwrap().dispatched);
        if case == "autonomous" {
            let out = step(
                &mut driver,
                json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"other"}}}),
            );
            assert!(driver.permission_offer(&plan()).unwrap().pending.is_none());
            assert!(
                out.events
                    .iter()
                    .any(|e| matches!(e,Event::Notice {text,..} if text.contains("expired")))
            );
            continue;
        }
        if case == "cancel" {
            choose_permission(&mut driver, "Workspace write");
        }
        if case == "replace" {
            choose_permission(&mut driver, "Read-only");
        }
        let start = sent(&send(&mut driver, "one", PromptIntent::Default, None), 0);
        let policy = &start["params"]["sandboxPolicy"];
        match case {
            "cancel" => assert!(policy.is_null()),
            "replace" => assert_eq!(policy, &json!({"type":"readOnly","networkAccess":false})),
            "lost" => {
                let mut out = Effects::observed(200);
                driver.on_gap(&[], &plan(), 200, &mut out);
            }
            "ambiguous" => {
                step(
                    &mut driver,
                    json!({"id":start["id"],"error":{"code":-32000,"message":"outcome unknown"}}),
                );
            }
            "stop" => {
                stop(&mut driver, StopTarget::Turn { turn: 1 });
            }
            _ => unreachable!(),
        }
        let offer = driver.permission_offer(&plan()).unwrap();
        assert!(!offer.summary.accepted_unrestricted);
        if case == "stop" {
            // Stop requests an interrupt. Only a subsequent start reply
            // can establish acceptance, and a lost reply never does.
            assert_eq!(driver.phase(), DriverPhase::Ready);
            assert!(offer.pending.unwrap().dispatched);
            assert!(!offer.summary.guarded(false));
            let mut lost = CodexDriver::restore(driver.save()).unwrap();
            lost.on_gap(&[], &plan(), 150, &mut Effects::observed(150));
            let warning = lost.permission_offer(&plan()).unwrap().summary;
            assert!(warning.possible_bypass && !warning.accepted_unrestricted);
            let reply = step(
                &mut driver,
                json!({"id":start["id"],"result":{"turn":{"id":"mine"}}}),
            );
            assert_eq!(sent(&reply, 0)["method"], "turn/interrupt");
            assert_eq!(sent(&reply, 0)["params"]["turnId"], "mine");
            assert!(
                driver
                    .permission_offer(&plan())
                    .unwrap()
                    .summary
                    .accepted_unrestricted
            );
        } else if matches!(case, "lost" | "ambiguous") {
            assert!(!offer.summary.guarded(false));
            assert!(offer.pending.is_none());
            step(
                &mut driver,
                json!({"id":start["id"],"result":{"turn":{"id":"late"}}}),
            );
            let late = driver.permission_offer(&plan()).unwrap();
            assert!(!late.summary.accepted_unrestricted);
            assert_ne!(late.current.as_deref(), Some("dangerFullAccess"));
            assert!(!late.summary.guarded(false));
        }
    }
}

/// A prompt echo can prove receipt without proving that the server
/// accepted the override. Losing the answer must leave no way to
/// continue under permissions the viewer never saw confirmed.
#[test]
fn a_prompt_echo_cannot_confirm_an_override() {
    let mut driver = opening();
    step(&mut driver, json!({"id":6,"result":opened()}));
    choose_permission(&mut driver, "Full access");
    let start = sent(&send(&mut driver, "first", PromptIntent::Default, None), 0);
    step(
        &mut driver,
        json!({"method":"item/started","params":{"threadId":"root","turnId":"mine","item":{"type":"userMessage","clientId":start["params"]["clientUserMessageId"]}}}),
    );
    let offer = driver.permission_offer(&plan()).unwrap();
    assert!(!offer.summary.accepted_unrestricted);
    assert!(offer.pending.unwrap().dispatched);
    let mut out = Effects::observed(150);
    driver.on_gap(&[], &plan(), 150, &mut out);
    assert!(matches!(driver.phase(), DriverPhase::Failed(_)));
    assert!(
        driver
            .permission_offer(&plan())
            .unwrap()
            .summary
            .possible_bypass
    );
}

/// Old formats have no permission RPC correlation. Pin the format 14
/// record and reject flipping the dispatch bit on a saved turn.
#[test]
fn the_saved_override_requires_its_pending_start() {
    let mut driver = opening();
    step(&mut driver, json!({"id":6,"result":opened()}));
    choose_permission(&mut driver, "Full access");
    send(&mut driver, "first", PromptIntent::Default, None);
    let mut saved = driver.save();
    assert_eq!(
        saved["permissions"],
        json!({
            "active":"Workspace","source":"reported","requirements_ok":true,"eligible":true,
            "candidate":false,"exclude_slash":false,"exclude_env":false,"observed":false,
            "accepted":false,"possible":false,
            "pick":{"mode":"Full","request":vec![1;16],"dispatched":true}
        })
    );
    assert!(state_fits_format(13, &saved).is_err());
    assert!(state_fits_format(14, &saved).is_ok());
    CodexDriver::restore(saved.clone()).unwrap();
    saved["permissions"]["pick"]["dispatched"] = false.into();
    assert!(CodexDriver::restore(saved).is_err());
}

/// Reports lack a turn ID. Both the old and requested policy are legal
/// before the reply, in either order. Afterwards the reply decides which
/// one is authoritative, independently of the last report we saw.
#[test]
fn permission_reports_straddle_acceptance_and_refusal() {
    for accepted in [true, false] {
        for first_full in [true, false] {
            for after_full in [true, false] {
                let mut driver = opening();
                step(&mut driver, json!({"id":6,"result":opened()}));
                choose_permission(&mut driver, "Full access");
                let start = sent(&send(&mut driver, "first", PromptIntent::Default, None), 0);
                assert_eq!(start["params"]["sandboxPolicy"]["type"], "dangerFullAccess");
                assert_eq!(start["params"]["approvalPolicy"], "never");
                let report = |full: bool| {
                    let mut message = settings_update("root");
                    if full {
                        let settings = &mut message["params"]["threadSettings"];
                        settings["sandboxPolicy"] = json!({"type":"dangerFullAccess"});
                        settings["approvalPolicy"] = json!("never");
                    }
                    message
                };
                let mut child = report(true);
                child["params"]["threadId"] = json!("child");
                step(&mut driver, child);
                let waiting = driver.permission_offer(&plan()).unwrap();
                assert!(!waiting.summary.observed_unrestricted);
                assert!(waiting.pending.unwrap().dispatched);
                for full in [first_full, !first_full] {
                    step(&mut driver, report(full));
                    assert_eq!(driver.phase(), DriverPhase::Ready);
                }
                let reply = if accepted {
                    json!({"id":start["id"],"result":{"turn":{"id":"turn"}}})
                } else {
                    json!({"id":start["id"],"error":{"code":-32602,"message":"refused"}})
                };
                step(&mut driver, reply);
                let offer = driver.permission_offer(&plan()).unwrap();
                assert!(offer.summary.observed_unrestricted);
                assert_eq!(offer.summary.accepted_unrestricted, accepted);
                assert!(offer.pending.is_none());
                step(&mut driver, report(after_full));
                assert_eq!(driver.phase() == DriverPhase::Ready, accepted == after_full);
                assert!(
                    driver
                        .permission_offer(&plan())
                        .unwrap()
                        .summary
                        .observed_unrestricted
                );
                if accepted == after_full {
                    let current = driver.permission_offer(&plan()).unwrap();
                    assert_eq!(
                        current.summary.source,
                        farhelm_proto::direct_agent::permissions::PermissionEvidence::Reported
                    );
                    step(&mut driver, report(!after_full));
                    assert_ne!(driver.phase(), DriverPhase::Ready);
                }
            }
        }
    }
}

/// The two temporary directories have independent permissions. A
/// detour through Full access must never widen either one on return.
#[test]
fn workspace_exclusions_survive_a_full_access_turn() {
    for slash in [true, false] {
        for env in [true, false] {
            let mut driver = opening();
            let mut initial = opened();
            initial["sandbox"]["excludeSlashTmp"] = json!(slash);
            initial["sandbox"]["excludeTmpdirEnvVar"] = json!(env);
            step(&mut driver, json!({"id":6,"result":initial}));
            choose_permission(&mut driver, "Full access");
            let full = sent(&send(&mut driver, "full", PromptIntent::Default, None), 0);
            step(
                &mut driver,
                json!({"id":full["id"],"result":{"turn":{"id":"first"}}}),
            );
            step(
                &mut driver,
                json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"first","status":"completed"}}}),
            );
            choose_permission(&mut driver, "Workspace write");
            let back = sent(&send(&mut driver, "back", PromptIntent::Default, None), 0);
            let params = &back["params"];
            assert_eq!(params["approvalPolicy"], "on-request");
            assert_eq!(params["approvalsReviewer"], "auto_review");
            assert_eq!(
                params["sandboxPolicy"],
                json!({"type":"workspaceWrite","writableRoots":[],"networkAccess":false,"excludeSlashTmp":slash,"excludeTmpdirEnvVar":env})
            );
            step(
                &mut driver,
                json!({"id":back["id"],"result":{"turn":{"id":"second"}}}),
            );
            let mut report = settings_update("root");
            report["params"]["threadSettings"]["sandboxPolicy"] = params["sandboxPolicy"].clone();
            step(&mut driver, report.clone());
            assert_eq!(driver.phase(), DriverPhase::Ready);
            let offer = driver.permission_offer(&plan()).unwrap();
            assert!(offer.summary.accepted_unrestricted);
            assert!(!offer.summary.observed_unrestricted);
            // Changing either exclusion on its own must not pass a check
            // that only compares the sandbox type.
            for (field, changed) in [("excludeSlashTmp", !slash), ("excludeTmpdirEnvVar", !env)] {
                let mut drift = CodexDriver::restore(driver.save()).unwrap();
                let mut update = report.clone();
                update["params"]["threadSettings"]["sandboxPolicy"][field] = json!(changed);
                step(&mut drift, update);
                assert_ne!(drift.phase(), DriverPhase::Ready);
            }
        }
    }
}

/// Exercise the full handshake on an unrestricted launch so the
/// disclosure and managed-policy cases see the same opening evidence.
fn full_opening(source: &str) -> (CodexDriver, LaunchPlan) {
    let launch = LaunchPlan {
        guarded: false,
        guarded_reviewer: None,
        ..plan()
    };
    let mut driver = CodexDriver::new(17);
    driver.begin(&launch, &mut Effects::observed(100));
    let mut message = |id: u64, result: Value| {
        let mut out = Effects::observed(100);
        driver.on_line(
            &serde_json::to_vec(&json!({"id":id,"result":result})).unwrap(),
            Some(&[]),
            &launch,
            100,
            &mut out,
            id,
        );
        out
    };
    message(1, json!({"codexHome":"/codex"}));
    message(
        2,
        json!({"providerId":"openai","required":false,"status":null,"error":null}),
    );
    message(3, json!({"data":[],"nextCursor":null}));
    let requirements = if source == "requirements" {
        json!({"allowedPermissionProfiles":[],"defaultPermissions":null})
    } else if source == "sandbox" {
        json!({"allowedPermissionProfiles":null,"defaultPermissions":null,"allowedSandboxModes":["danger-full-access"]})
    } else if source == "approval" {
        json!({"allowedPermissionProfiles":null,"defaultPermissions":null,"allowedApprovalPolicies":["never"]})
    } else {
        Value::Null
    };
    message(4, json!({"requirements":requirements}));
    let mut config = json!({"config":{"model_provider":"openai","default_permissions":null},"layers":[{"name":{"type":"project"},"config":{}}]});
    if source == "config" {
        config["config"]["default_permissions"] = json!("managed");
    }
    if source == "project" {
        config["layers"][0]["config"]["default_permissions"] = json!("managed");
    }
    message(5, config);
    let mut result = opened();
    result["sandbox"] = json!({"type":"dangerFullAccess"});
    result["approvalPolicy"] = json!("never");
    message(6, result);
    assert_eq!(driver.phase(), DriverPhase::Ready);

    (driver, launch)
}

/// A Full access launch does not establish that a restricted override
/// would be honored. Check each source of a profile independently.
#[test]
fn managed_profiles_withhold_both_restricted_choices_on_yolo() {
    for source in [
        "requirements",
        "config",
        "project",
        "sandbox",
        "approval",
        "none",
    ] {
        let (mut driver, launch) = full_opening(source);
        let offer = driver.permission_offer(&launch).unwrap();
        assert!(offer.summary.observed_unrestricted);
        for name in ["Read-only", "Workspace write"] {
            assert_eq!(
                offer.choices.iter().any(|c| c.name == name),
                source == "none"
            );
        }
        if source != "none" {
            assert!(offer.unavailable.is_some());
            assert!(
                offer
                    .choices
                    .iter()
                    .any(|c| Some(&c.id) == offer.current.as_ref() && c.name == "Full access")
            );
        }
        if source == "none" {
            choose_for(&mut driver, "Workspace write", &launch);
            let mut out = Effects::observed(100);
            driver
                .on_input(
                    DirectAgentInput::SendPrompt {
                        prompt_id: "first".into(),
                        intent: PromptIntent::Default,
                        steer_turn: None,
                        synthetic: false,
                        text: "hello".into(),
                        attachments: vec![],
                        recordings: vec![],
                    },
                    &launch,
                    100,
                    &mut out,
                )
                .unwrap();
            let request = sent(&out, 0);
            for key in ["excludeSlashTmp", "excludeTmpdirEnvVar"] {
                assert_eq!(request["params"]["sandboxPolicy"][key], true);
            }
        }
    }
}

/// A gap can hide a permission change even without an outstanding
/// request. Only a new root report can restore a green shield.
#[test]
fn a_gap_withdraws_permission_evidence_until_the_root_reports() {
    let mut driver = opening();
    step(&mut driver, json!({"id":6,"result":opened()}));
    assert!(
        driver
            .permission_offer(&plan())
            .unwrap()
            .summary
            .guarded(false)
    );
    driver.on_gap(&[], &plan(), 100, &mut Effects::observed(100));
    live_step(&mut driver, settings_update("child"));
    let offer = driver.permission_offer(&plan()).unwrap();
    assert!(!offer.summary.guarded(false));
    assert!(offer.current.is_none());
    live_step(&mut driver, settings_update("root"));
    assert!(
        driver
            .permission_offer(&plan())
            .unwrap()
            .summary
            .guarded(false)
    );
}

/// Even a choice that has yet to reach Codex changes what the viewer
/// expects from the next prompt. Clearing it requires disclosure.
#[test]
fn a_staged_restriction_cannot_disappear_on_clear() {
    let (mut driver, launch) = full_opening("none");
    let mut out = Effects::observed(100);
    choose_for(&mut driver, "Read-only", &launch);
    let offer = driver.permission_offer(&launch).unwrap();
    assert_eq!(offer.restore_on_clear.unwrap().name, "Full access");
    assert!(
        driver
            .on_input(DirectAgentInput::NewConversation, &launch, 110, &mut out)
            .is_err()
    );
    assert!(driver.permission_offer(&launch).unwrap().pending.is_some());
}

/// `/clear` leaves background work running, so that work alone must not
/// refuse the clear that also restores permissions. It still holds back a
/// pick, which would change permissions under work already under way.
#[test]
fn background_work_blocks_a_pick_but_not_a_restoring_clear() {
    use farhelm_proto::direct_agent::permissions::*;
    let mut driver = opening();
    step(&mut driver, json!({"id":6,"result":opened()}));
    choose_permission(&mut driver, "Read-only");
    let start = sent(&send(&mut driver, "first", PromptIntent::Default, None), 0);
    step(
        &mut driver,
        json!({"id":start["id"],"result":{"turn":{"id":"first"}}}),
    );
    step(
        &mut driver,
        json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"first","status":"completed"}}}),
    );
    link_worker(&mut driver);
    let offer = driver.permission_offer(&plan()).unwrap();
    assert!(offer.unavailable.is_some());
    assert_eq!(offer.clear_unavailable, None);
    let change = |target| PermissionChange {
        request: [4; 16],
        binding: PermissionBinding {
            viewer: [1; 16],
            run: [2; 16],
            conversation: 0,
            revision: 2,
        },
        target,
    };
    let mut out = Effects::observed(100);
    let pick = change(PermissionTarget::Choose("dangerFullAccess".into()));
    assert!(driver.change_permission(&pick, &plan(), &mut out).is_err());
    assert!(out.outbound.is_empty());
    let clear = change(PermissionTarget::RestoreOnClear);
    driver
        .change_permission(&clear, &plan(), &mut out)
        .expect("background work leaves the clear available");
    assert_eq!(sent(&out, 0)["method"], "config/read");
    let offer = driver.permission_offer(&plan()).unwrap();
    assert!(offer.clear_unavailable.is_some(), "one clear at a time");
}

/// A failed clear must leave the current policy untouched. A fresh
/// root must use the original launch settings even after a live pick.
#[test]
fn permission_clear_requires_disclosure_and_checks_the_new_root() {
    use farhelm_proto::direct_agent::permissions::*;
    for valid in [false, true] {
        let mut driver = opening();
        step(&mut driver, json!({"id":6,"result":opened()}));
        choose_permission(&mut driver, "Full access");
        let start = sent(&send(&mut driver, "first", PromptIntent::Default, None), 0);
        step(
            &mut driver,
            json!({"id":start["id"],"result":{"turn":{"id":"first"}}}),
        );
        step(
            &mut driver,
            json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"first","status":"completed"}}}),
        );
        let offer = driver.permission_offer(&plan()).unwrap();
        assert_eq!(offer.restore_on_clear.unwrap().name, "Workspace write");
        let mut out = Effects::observed(100);
        assert!(
            driver
                .on_input(DirectAgentInput::NewConversation, &plan(), 100, &mut out)
                .is_err()
        );
        let change = PermissionChange {
            request: [4; 16],
            binding: PermissionBinding {
                viewer: [1; 16],
                run: [2; 16],
                conversation: 0,
                revision: 2,
            },
            target: PermissionTarget::RestoreOnClear,
        };
        // A live request, even for the same root, can make this
        // disclosure stale. The adapter must check under the input lock.
        let mut busy = CodexDriver::restore(driver.save()).unwrap();
        step(
            &mut busy,
            json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"goal"}}}),
        );
        assert!(
            busy.permission_offer(&plan())
                .unwrap()
                .unavailable
                .is_some()
        );
        assert!(busy.change_permission(&change, &plan(), &mut out).is_err());
        assert!(out.outbound.is_empty());
        driver
            .change_permission(&change, &plan(), &mut out)
            .unwrap();
        assert!(
            driver
                .change_permission(&change, &plan(), &mut out)
                .is_err()
        );
        let config = sent(&out, 0);
        let out = step(
            &mut driver,
            json!({"id":config["id"],"result":{"config":{"model_provider":"openai"},"layers":[]}}),
        );
        let open = sent(&out, 0);
        assert_eq!(open["params"]["sandbox"], "workspace-write");
        let mut result = opened();
        result["thread"]["id"] = json!("new");
        if !valid {
            result["sandbox"]["networkAccess"] = json!(true);
        }
        let out = step(&mut driver, json!({"id":open["id"],"result":result}));
        assert_eq!(out.fresh_transcript, valid);
        let offer = driver.permission_offer(&plan()).unwrap();
        assert_eq!(
            offer.current.as_deref(),
            Some(if valid {
                "workspaceWrite"
            } else {
                "dangerFullAccess"
            })
        );
        assert!(offer.summary.accepted_unrestricted);
    }
}

/// A server request sharing our numeric ID, its text spelling and a
/// repeated reply cannot consume the pending gateway read. Timeout must
/// survive adoption and permanently bar a late successful answer. Name
/// the sign-in check in the notice so the user knows what failed.
#[test]
fn only_the_outstanding_gateway_reply_can_unlock_setup() {
    let mut driver = waiting_for_gateway();
    let deadline = driver.next_deadline_ms().unwrap();
    for id in [json!(2), json!("2")] {
        let out = step(&mut driver, json!({"method":"unknown","id":id,"params":{}}));
        assert_eq!(sent(&out, 0)["id"], id);
        assert_eq!(sent(&out, 0)["error"]["code"], -32601);
    }
    let out = step(&mut driver, json!({"id":1,"result":{"codexHome":"/codex"}}));
    assert!(out.outbound.is_empty());
    assert!(step(&mut driver, json!({"id":"2","result":{}})).is_empty());
    assert_eq!(driver.next_deadline_ms(), Some(deadline));
    let mut out = Effects::default();
    driver.on_deadline(deadline - 1, &mut out);
    assert!(out.is_empty());
    driver.on_deadline(deadline, &mut out);
    assert!(out.withdraw_unsent);
    assert!(matches!(driver.phase(), DriverPhase::Failed(reason)
            if reason.contains("timed out") && reason.contains("check gateway sign-in")
                && reason.contains("may have taken effect")
                && !reason.contains("gatewayOAuth")));
    assert_eq!(driver.next_deadline_ms(), None);
    assert!(step(&mut driver,json!({"id":2,"result":{"providerId":"openai","required":false,"status":null,"error":null}})).outbound.is_empty());
}

/// A late settings event for a child cannot end the root. An actual
/// root widening must fence further writes and interrupt exactly the
/// root's turn, even after the supervisor restarts. The warning must
/// survive too. No user turn was accepted, so Restart isn't available.
#[test]
fn widening_interrupts_only_the_running_root_and_latches_the_warning() {
    let mut driver = opening();
    step(&mut driver, json!({"id":6,"result":opened()}));
    assert_eq!(driver.phase(), DriverPhase::Ready);
    assert_eq!(driver.unconfirmed_conversation(), Some("root"));
    assert_eq!(driver.view().conversation, None);
    for thread in ["root", "child"] {
        step(
            &mut driver,
            json!({"method":"turn/started","params":{"threadId":thread,"turn":{"id":format!("{thread}-turn")}}}),
        );
    }
    let widening = |thread: &str| json!({"method":"thread/settings/updated","params":{"threadId":thread,"threadSettings":{"sandboxPolicy":{"type":"dangerFullAccess"}}}});
    assert!(step(&mut driver, widening("child")).is_empty());
    assert!(!driver.view().yolo_latched);
    let out = step(&mut driver, widening("root"));
    assert!(out.withdraw_unsent);
    assert_eq!(out.outbound.len(), 1);
    assert_eq!(out.outbound[0].kind, OutboundKind::Cancel);
    let interrupt = sent(&out, 0);
    assert_eq!(interrupt["method"], "turn/interrupt");
    assert_eq!(
        interrupt["params"],
        json!({"threadId":"root","turnId":"root-turn"})
    );
    assert!(step(&mut driver, widening("root")).outbound.is_empty());
    driver.after_supervisor_restart();
    assert!(driver.lost_session());
    assert!(driver.view().yolo_latched);
    assert!(matches!(driver.phase(), DriverPhase::Failed(reason)
        if reason.contains("may keep running even if the turn is interrupted")
            && reason.contains("Stop or Replace")));
}

/// The widening can arrive before either source of the turn ID. Across
/// adoption the pending start gives authority only to interrupt once,
/// never to echo the message, publish the root or reopen the session.
#[test]
fn widening_before_the_turn_id_interrupts_once_in_either_order() {
    for notification_first in [false, true] {
        let (mut driver, start) = starting_turn();
        let widening = json!({"method":"thread/settings/updated","params":{
            "threadId":"root","threadSettings":{"sandboxPolicy":{"type":"dangerFullAccess"}}
        }});
        let failure = step(&mut driver, widening);
        assert!(failure.withdraw_unsent && failure.outbound.is_empty());
        assert!(driver.lost_session());
        assert_eq!(driver.next_deadline_ms(), None);

        for unrelated in [
            json!({"method":"turn/started","params":{"threadId":"child","turn":{"id":"child-turn"}}}),
            json!({"id":start["id"].as_u64().unwrap() - 1,"result":{"turn":{"id":"stale"}}}),
            json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":""}}}),
        ] {
            assert!(step(&mut driver, unrelated).outbound.is_empty());
        }
        let notification = json!({"method":"turn/started","params":{
            "threadId":"root","turn":{"id":"active"}
        }});
        let reply = json!({"id":start["id"],"result":{"turn":{"id":"active"}}});
        let (first, second) = if notification_first {
            (notification, reply)
        } else {
            (reply, notification)
        };
        let out = step(&mut driver, first);
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(out.outbound[0].kind, OutboundKind::Cancel);
        let interrupt = sent(&out, 0);
        assert_eq!(interrupt["method"], "turn/interrupt");
        assert_eq!(
            interrupt["params"],
            json!({"threadId":"root","turnId":"active"})
        );
        assert!(echoes(&out).is_empty());
        assert!(step(&mut driver, second).is_empty());
        assert!(driver.lost_session() && driver.view().yolo_latched);
        assert_eq!(driver.view().conversation, None);
        assert_eq!(driver.next_deadline_ms(), None);
    }
}

/// A goal can start independently of the outstanding prompt. Contain
/// each live turn once, including when the reply names a different
/// turn. Neither a duplicate nor a finished turn needs an interrupt.
#[test]
fn a_goal_does_not_settle_the_failed_start() {
    let begin =
        |id: &str| json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":id}}});
    let finish = |id: &str| json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":id,"status":"completed"}}});
    for (finished, successor) in [(false, false), (true, false), (true, true)] {
        let (mut driver, start) = starting_turn();
        step(&mut driver, begin("goal"));
        if finished {
            step(&mut driver, finish("goal"));
        }
        if successor {
            step(&mut driver, begin("next"));
        }
        let failure = step(
            &mut driver,
            json!({"method":"thread/settings/updated","params":{
                "threadId":"root","threadSettings":{"sandboxPolicy":{"type":"dangerFullAccess"}}
            }}),
        );
        assert!(driver.lost_session());
        if finished && !successor {
            assert!(failure.outbound.is_empty());
        } else {
            assert_eq!(
                sent(&failure, 0)["params"]["turnId"],
                if successor { "next" } else { "goal" }
            );
        }
        let reply = |id: &str| json!({"id":start["id"],"result":{"turn":{"id":id}}});
        let mut duplicate = CodexDriver::restore(driver.save()).unwrap();
        assert!(step(&mut duplicate, reply("goal")).is_empty());
        assert!(step(&mut driver, begin("goal")).is_empty());
        if successor {
            assert!(step(&mut driver, reply("next")).is_empty());
        } else {
            let out = step(&mut driver, reply("mine"));
            assert_eq!(sent(&out, 0)["params"]["turnId"], "mine");
            assert!(step(&mut driver, begin("mine")).is_empty());
        }
    }
}

/// A missed deadline and an internal error both leave delivery
/// uncertain. Removing the pending RPC must not lose its turn ID
/// when that ID finally arrives, even after a goal notification.
#[test]
fn an_inconclusive_start_still_interrupts_late_work() {
    for timeout in [false, true] {
        let (mut driver, start) = starting_turn();
        let error = json!({"id":start["id"],"error":{"code":-32603,"message":"internal"}});
        if timeout {
            let deadline = driver.next_deadline_ms().unwrap();
            driver.on_deadline(deadline, &mut Effects::default());
            assert!(driver.lost_session());
        }
        step(&mut driver, error);
        assert!(driver.lost_session());
        assert_eq!(driver.next_deadline_ms(), None);
        let goal =
            json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"goal"}}});
        let out = step(&mut driver, goal);
        assert_eq!(sent(&out, 0)["params"]["turnId"], "goal");
        let reply = json!({"id":start["id"],"result":{"turn":{"id":"mine"}}});
        let out = step(&mut driver, reply.clone());
        assert_eq!(sent(&out, 0)["params"]["turnId"], "mine");
        assert!(step(&mut driver, reply).is_empty());
        assert!(driver.lost_session());
    }
}

/// Rejection ends the outstanding start. The next root notification
/// cannot identify that request and must not trigger a stale interrupt.
#[test]
fn a_rejected_start_retires_the_late_interrupt() {
    let (mut driver, start) = starting_turn();
    step(
        &mut driver,
        json!({"method":"thread/settings/updated","params":{
            "threadId":"root","threadSettings":{"sandboxPolicy":{"type":"dangerFullAccess"}}
        }}),
    );
    let rejection = json!({"id":start["id"],"error":{"code":-32602,"message":"invalid"}});
    assert!(step(&mut driver, rejection).is_empty());
    let next = json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"later"}}});
    assert!(step(&mut driver, next).is_empty());
    assert!(driver.lost_session());
}

/// A plausible thread ID alone proves neither root identity nor the
/// promised permissions. A bad result must leave no capture to publish.
#[test]
fn unsafe_opening_never_publishes_a_root() {
    let waiting = opening();
    for (pointer, value) in [
        ("/thread/parentThreadId", json!("parent")),
        ("/thread/ephemeral", json!(true)),
        ("/thread/id", json!("a".repeat(129))),
        ("/thread/modelProvider", json!("other")),
        ("/sandbox/networkAccess", json!(true)),
        ("/approvalsReviewer", json!("user")),
    ] {
        let mut bad = opened();
        *bad.pointer_mut(pointer).unwrap() = value;
        let mut driver = CodexDriver::restore(waiting.save()).unwrap();
        let out = step(&mut driver, json!({"id":6,"result":bad}));
        assert!(
            matches!(driver.phase(), DriverPhase::Failed(_)),
            "{pointer}"
        );
        assert!(out.outbound.is_empty());
        assert!(driver.root.is_none());
    }
}

/// Mixed envelopes and repeated fields must not reduce to whichever
/// interpretation happens to permit work.
#[test]
fn ambiguous_gateway_responses_fail_without_echoing_private_data() {
    for line in [
        r#"{"id":2,"result":{"required":true,"required":false,"providerId":"openai","error":null,"status":null}}"#,
        r#"{"id":2,"method":"example","result":{}}"#,
        r#"{"id":2,"result":{},"error":{"code":-32600,"message":"secret"}}"#,
        r#"{"id":2,"error":{"code":-32600,"message":"secret"}}"#,
    ] {
        let mut driver = waiting_for_gateway();
        let mut out = Effects::default();
        driver.on_line(line.as_bytes(), Some(&[]), &plan(), 100, &mut out, 200);
        assert!(out.outbound.is_empty());
        assert!(matches!(driver.phase(), DriverPhase::Failed(_)));
        assert!(!driver.save().to_string().contains("secret"));
    }
}

/// Bare invalid-request codes are ambiguous. Only the documented
/// discriminator warrants a provider-specific explanation. Identify the
/// failed action without requiring the user to know the protocol.
#[test]
fn provider_failures_depend_on_structured_data() {
    let mut error = json!({"code":-32600,"message":"modelProviderMismatch"});
    assert!(!rpc::failure("thread/start", &error).contains("different model provider"));
    error["data"] = json!({"type":"modelProviderMismatch"});
    let failure = rpc::failure("thread/start", &error);
    assert!(failure.contains("start a conversation"));
    assert!(failure.contains("different model provider"));
    assert!(!failure.contains("thread/start"));
}

/// A message can fit as text and overflow only after escaping. Refusal
/// leaves neither an oversized write-ahead entry nor a pending RPC.
#[test]
fn escaping_cannot_overflow_the_host_input_budget() {
    let mut driver = CodexDriver::new(17);
    let mut out = Effects::default();
    let params = json!({"developerInstructions":"\0".repeat(agent_host::protocol::MAX_INPUT/6)});
    assert!(driver.request(Call::Start, params, 100, &mut out).is_err());
    assert!(out.outbound.is_empty());
    assert!(driver.pending.is_empty());
}

/// Use identical text throughout. Correlation by contents would put
/// the wrong prompt in the transcript as soon as a steer passed Queue.
fn send(
    driver: &mut CodexDriver,
    id: &str,
    intent: PromptIntent,
    steer_turn: Option<u64>,
) -> Effects {
    send_text(driver, id, "same", intent, steer_turn)
}

fn send_text(
    driver: &mut CodexDriver,
    id: &str,
    text: &str,
    intent: PromptIntent,
    steer_turn: Option<u64>,
) -> Effects {
    let mut out = Effects::observed(100);
    driver
        .on_input(
            DirectAgentInput::SendPrompt {
                prompt_id: id.into(),
                intent,
                steer_turn,
                synthetic: false,
                text: text.into(),
                attachments: vec![],
                recordings: vec![],
            },
            &plan(),
            100,
            &mut out,
        )
        .unwrap();
    out
}

/// Stop through the same input boundary as a viewer. Preserve any
/// deferred stop across adoption before the next RPC answer.
fn stop(driver: &mut CodexDriver, target: StopTarget) -> Effects {
    let mut out = Effects::observed(100);
    driver
        .on_input(DirectAgentInput::Stop { target }, &plan(), 100, &mut out)
        .unwrap();
    out
}

/// Leave the first prompt's acceptance unsettled. A turn number
/// already exists for controls, but Restart must still be unavailable
/// and no row may release the sending app's outbox entry.
fn starting_turn() -> (CodexDriver, Value) {
    let mut driver = opening();
    step(&mut driver, json!({"id":6,"result":opened()}));
    assert_eq!(driver.phase(), DriverPhase::Ready);
    let out = send(&mut driver, "viewer-first", PromptIntent::Default, None);
    let start = sent(&out, 0);
    assert_eq!(start["method"], "turn/start");
    assert!(!start.to_string().contains("viewer-first"));
    assert_eq!(
        out.outbound[0].client_user_message_id.as_deref(),
        start["params"]["clientUserMessageId"].as_str()
    );
    assert!(start["params"]["clientUserMessageId"].is_string());
    assert!(
        out.events
            .iter()
            .any(|e| matches!(e, Event::TurnStarted { turn: 1, .. }))
    );
    assert!(echoes(&out).is_empty());
    assert_eq!(driver.prompt_turn("viewer-first"), Some(1));
    assert_eq!(driver.view().conversation, None);
    (driver, start)
}

/// A Codex user row is evidence of delivery. Count every occurrence
/// so a duplicated echo cannot hide behind a successful read.
fn echoes(out: &Effects) -> Vec<&str> {
    out.events
        .iter()
        .filter_map(|event| match event {
            Event::UserPrompt { prompt_id, .. } => {
                Some(prompt_id.as_deref().expect("submitted row"))
            }
            _ => None,
        })
        .collect()
}

/// The item Codex reports when it adds `message` (an RPC we sent) to the
/// conversation. Only this shows that the model got a steer.
fn added(message: &Value, thread: &str, turn: &str, state: &str) -> Value {
    json!({"method":format!("item/{state}"),"params":{"threadId":thread,"turnId":turn,
        "item":{"type":"userMessage","id":"u","content":[],
            "clientId":message["params"]["clientUserMessageId"]}}})
}

/// The reply to a steer. Codex holds the message from here on.
fn accept(steer: &Value, turn: &str) -> Value {
    json!({"id":steer["id"],"result":{"turnId":turn}})
}

/// Every listed prompt, and whether Codex already accepted it.
fn listed(driver: &CodexDriver) -> Vec<(String, bool)> {
    driver
        .queued_prompts()
        .into_iter()
        .map(|p| {
            let accepted = driver.prompt_wait(&p.prompt_id) == Some(WaitsOn::CurrentStep);
            (p.prompt_id, accepted)
        })
        .collect()
}

/// The prompts Codex accepted and then left unread.
fn abandoned(out: &Effects) -> Vec<&str> {
    out.abandoned_prompts
        .iter()
        .map(|p| p.prompt_id.as_str())
        .collect()
}

/// Generate both orders of the reply/completion race for successful
/// and refused steers, with or without taking back the held steer.
/// A steer Codex accepted after the turn was over was never read, so
/// it ends up uncertain instead of in the conversation.
/// The queued start must run exactly once, after both have settled.
#[test]
fn one_prompt_has_one_fate() {
    for bits in 0..8 {
        let early_end = bits & 1 != 0;
        let reject = bits & 2 != 0;
        let retract = bits & 4 != 0;
        let (mut driver, start) = starting_turn();
        let out = step(
            &mut driver,
            json!({"id":start["id"],"result":{"turn":{"id":"t"}}}),
        );
        assert_eq!(out.read_prompts, ["viewer-first"]);
        assert_eq!(echoes(&out), ["viewer-first"]);
        assert_eq!(driver.view().conversation.as_deref(), Some("root"));
        let original = driver.view().turn.unwrap();
        assert!(
            send(&mut driver, "later", PromptIntent::Queue, None)
                .outbound
                .is_empty()
        );
        let out = send(&mut driver, "viewer-steer", PromptIntent::Default, Some(1));
        let steer = sent(&out, 0);
        assert_eq!(steer["method"], "turn/steer");
        assert_eq!(steer["params"]["expectedTurnId"], "t");
        assert_ne!(
            start["params"]["clientUserMessageId"],
            steer["params"]["clientUserMessageId"]
        );
        assert!(!steer.to_string().contains("viewer-steer"));
        assert!(out.events.is_empty());
        assert!(
            send(&mut driver, "held", PromptIntent::Default, Some(1))
                .outbound
                .is_empty()
        );
        assert_eq!(
            driver
                .queued_prompts()
                .iter()
                .map(|q| q.prompt_id.as_str())
                .collect::<Vec<_>>(),
            ["later", "held"]
        );
        let mut effects = Vec::new();
        if retract {
            effects.push(stop(
                &mut driver,
                StopTarget::Queued {
                    prompt_id: "held".into(),
                },
            ));
        }
        let end = json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"t","status":"completed"}}});
        if early_end {
            effects.push(step(&mut driver, end.clone()));
            assert!(driver.queued("later") && !driver.queued("held"));
        }
        let reply = if reject {
            json!({"id":steer["id"],"error":{"code":-32600,"message":"refused"}})
        } else {
            json!({"id":steer["id"],"result":{"turnId":"t"}})
        };
        effects.push(step(&mut driver, reply.clone()));
        assert!(step(&mut driver, reply).is_empty());
        if !early_end {
            let next = effects.last().unwrap().outbound.first().map(|_| {
                let next = sent(effects.last().unwrap(), 0);
                assert_eq!(next["method"], "turn/steer");
                assert_eq!(next["params"]["expectedTurnId"], "t");
                next
            });
            assert_eq!(next.is_some(), !retract);
            if !reject {
                assert_eq!(listed(&driver)[0], ("viewer-steer".into(), true));
                effects.push(step(&mut driver, added(&steer, "root", "t", "started")));
            }
            assert_eq!(driver.view().turn, Some(original));
            assert_eq!(driver.prompt_turn("viewer-steer"), (!reject).then_some(1));
            if let Some(next) = next {
                effects.push(step(&mut driver, accept(&next, "t")));
                effects.push(step(&mut driver, added(&next, "root", "t", "completed")));
            }
            effects.push(step(&mut driver, end));
        }
        let mut rows = vec![];
        let mut starts = vec![];
        let mut finished = vec![];
        for event in effects.iter().flat_map(|o| &o.events) {
            match event {
                Event::UserPrompt {
                    prompt_id: Some(id),
                    ..
                } => rows.push(id.as_str()),
                Event::TurnStarted { turn, .. } => starts.push(*turn),
                Event::TurnFinished { turn, .. } => finished.push(*turn),
                _ => {}
            }
        }
        assert_eq!(starts, [2]);
        assert_eq!(finished, [1]);
        assert!(!rows.contains(&"later"));
        for (id, read, left, refused, taken) in [
            (
                "viewer-steer",
                !reject && !early_end,
                !reject && early_end,
                reject,
                false,
            ),
            (
                "held",
                !retract && !early_end,
                false,
                !retract && early_end,
                retract,
            ),
        ] {
            assert_eq!(
                effects
                    .iter()
                    .flat_map(abandoned)
                    .filter(|&row| row == id)
                    .count(),
                usize::from(left)
            );
            assert_eq!(
                rows.iter().filter(|&&row| row == id).count(),
                usize::from(read)
            );
            assert_eq!(
                effects
                    .iter()
                    .flat_map(|o| &o.read_prompts)
                    .filter(|p| p.as_str() == id)
                    .count(),
                usize::from(read)
            );
            assert_eq!(
                effects
                    .iter()
                    .flat_map(|o| &o.refused_prompts)
                    .filter(|p| p.prompt_id == id)
                    .count(),
                usize::from(refused)
            );
            assert_eq!(
                effects
                    .iter()
                    .filter(|o| o.taken_back.as_deref() == Some(id))
                    .count(),
                usize::from(taken)
            );
        }
        let writes: Vec<_> = effects
            .iter()
            .flat_map(|o| &o.outbound)
            .map(|m| m.prompt_id.as_deref())
            .collect();
        assert_eq!(writes.last(), Some(&Some("later")));
        assert_eq!(writes.len(), 1 + usize::from(!early_end && !retract));
        assert_eq!(driver.prompt_turn("later"), Some(2));
        assert!(driver.queued_prompts().is_empty());
        assert!(stop(&mut driver, StopTarget::Turn { turn: 1 }).is_empty());
        let start = sent(effects.last().unwrap(), 0);
        let out = step(
            &mut driver,
            json!({"id":start["id"],"result":{"turn":{"id":"second"}}}),
        );
        assert_eq!(echoes(&out), ["later"]);
        assert_eq!(out.read_prompts, ["later"]);
    }
}

/// Why: a steer used to appear in the conversation once Codex accepted
/// it, which looked as if the model had read it minutes before it did.
///
/// Specified: an accepted steer stays in the listing, first, as waiting for
/// the current step, and neither counts as read nor has a row. The same
/// item in another thread or turn, or with another ID, changes nothing. Its
/// own item adds it at that place, before or after the reply and across an
/// adoption, and a repeat of the item or a late reply changes nothing. Several
/// accepted messages can be read in one step or in different ones.
#[test]
fn only_its_own_item_reads_an_accepted_steer() {
    for item_first in [false, true] {
        let mut driver = running();
        let a = sent(&send(&mut driver, "a", PromptIntent::Default, Some(1)), 0);
        assert!(listed(&driver).is_empty(), "sent, and not yet accepted");
        send(&mut driver, "later", PromptIntent::Queue, None);
        if item_first {
            let out = step(&mut driver, added(&a, "root", "one", "started"));
            assert_eq!(echoes(&out), ["a"]);
            assert_eq!(out.read_prompts, ["a"]);
            assert!(step(&mut driver, accept(&a, "one")).is_empty());
            assert_eq!(listed(&driver), [("later".into(), false)]);
            continue;
        }
        let out = step(&mut driver, accept(&a, "one"));
        assert!(echoes(&out).is_empty() && out.read_prompts.is_empty());
        assert!(matches!(
            &out.events[..],
            [Event::QueueUpdated {
                retracted: None,
                ..
            }]
        ));
        let b = sent(&send(&mut driver, "b", PromptIntent::Default, Some(1)), 0);
        step(&mut driver, accept(&b, "one"));
        let c = sent(&send(&mut driver, "c", PromptIntent::Default, Some(1)), 0);
        step(&mut driver, accept(&c, "one"));
        let all = ["a", "b", "c"].map(|id| (id.to_string(), true));
        let waiting = [&all[..], &[("later".to_string(), false)]].concat();
        assert_eq!(listed(&driver), waiting);

        let mut other = a.clone();
        other["params"]["clientUserMessageId"] = json!("someone-else");
        for proof in [
            added(&a, "worker", "one", "started"),
            added(&a, "root", "two", "started"),
            added(&other, "root", "one", "started"),
        ] {
            let out = step(&mut driver, proof);
            assert!(echoes(&out).is_empty() && out.read_prompts.is_empty());
            assert_eq!(listed(&driver), waiting);
        }

        // Codex adds two at one step and the third at a later one.
        for message in [&a, &b] {
            let out = step(&mut driver, added(message, "root", "one", "started"));
            assert_eq!(echoes(&out).len(), 1);
            assert!(matches!(
                &out.events[..],
                [Event::QueueUpdated { .. }, Event::UserPrompt { .. }]
            ));
            assert!(step(&mut driver, added(message, "root", "one", "completed")).is_empty());
        }
        assert_eq!(listed(&driver), waiting[2..]);
        let out = step(&mut driver, added(&c, "root", "one", "completed"));
        assert_eq!(echoes(&out), ["c"]);
        assert_eq!(listed(&driver), waiting[3..]);
    }
}

/// Why: Codex 0.180.0 drops an accepted message on an interrupt without
/// saying so. Farhelm used to leave it in the conversation as delivered.
///
/// Specified: however the turn or the run ends, each steer accepted and not
/// read is handed to the runtime once as abandoned, with its text, and
/// leaves the listing. It is never read, refused or dropped as unsent. A
/// queued message goes on as it would have.
#[test]
fn an_accepted_steer_left_unread_is_abandoned_with_its_turn() {
    for end in ["interrupted", "completed", "failed", "exit"] {
        let mut driver = running();
        let steer = sent(&send(&mut driver, "a", PromptIntent::Default, Some(1)), 0);
        step(&mut driver, accept(&steer, "one"));
        send(&mut driver, "later", PromptIntent::Queue, None);
        let out = if end == "exit" {
            let mut out = Effects::observed(200);
            driver.on_end(SessionEnd::AgentEnded, 200, &mut out);
            out
        } else {
            step(
                &mut driver,
                json!({"method":"turn/completed","params":{"threadId":"root",
                    "turn":{"id":"one","status":end}}}),
            )
        };
        assert_eq!(abandoned(&out), ["a"], "{end}");
        assert_eq!(out.abandoned_prompts[0].text, "same");
        assert!(echoes(&out).is_empty() && out.read_prompts.is_empty());
        assert!(out.refused_prompts.is_empty());
        assert!(!out.dropped_prompts.iter().any(|(p, _)| p.prompt_id == "a"));
        assert!(listed(&driver).is_empty());
        if end != "exit" {
            assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("later"));
            // A straggling item has nothing left to prove.
            let late = step(&mut driver, added(&steer, "root", "one", "started"));
            assert!(echoes(&late).is_empty());
        }
    }
}

/// Why: Codex can answer a steer after it finished the turn. Listing that
/// steer would show it for a moment as an ordinary queued message, which
/// the user could then try to take back.
///
/// Specified: the late reply abandons the steer with the turn, and no
/// listing in that step names it.
#[test]
fn a_steer_accepted_after_the_turn_is_never_listed() {
    let mut driver = running();
    let steer = sent(&send(&mut driver, "a", PromptIntent::Default, Some(1)), 0);
    let done = json!({"method":"turn/completed","params":{"threadId":"root",
        "turn":{"id":"one","status":"completed"}}});
    let out = step(&mut driver, done);
    assert!(
        !out.events
            .iter()
            .any(|e| matches!(e, Event::TurnFinished { .. })),
        "the premise: the turn waits for the steer's reply"
    );
    let out = step(&mut driver, accept(&steer, "one"));
    assert_eq!(abandoned(&out), ["a"]);
    for event in &out.events {
        if let Event::QueueUpdated { prompts, .. } = event {
            assert!(prompts.is_empty(), "{prompts:?}");
        }
    }
    assert!(
        out.events
            .iter()
            .any(|e| matches!(e, Event::TurnFinished { .. }))
    );
}

/// Why: one Escape or Ctrl+C has to stop the turn when the only message
/// left is one Codex already has, since nothing can take that one back.
///
/// Specified: taking back an accepted steer changes nothing. Naming it in a
/// stop interrupts the turn it joined, even with another message queued.
#[test]
fn an_accepted_steer_cannot_be_taken_back() {
    for queued in [false, true] {
        let mut driver = running();
        let steer = sent(&send(&mut driver, "a", PromptIntent::Default, Some(1)), 0);
        step(&mut driver, accept(&steer, "one"));
        if queued {
            send(&mut driver, "later", PromptIntent::Queue, None);
        }
        let before = listed(&driver);
        let out = stop(
            &mut driver,
            StopTarget::Queued {
                prompt_id: "a".into(),
            },
        );
        assert!(out.is_empty());
        assert_eq!(listed(&driver), before);
        let out = stop(
            &mut driver,
            StopTarget::Prompt {
                prompt_id: "a".into(),
                if_waiting: Some(IfWaiting::TakeBack),
            },
        );
        assert_eq!(out.taken_back, None);
        assert_eq!(sent(&out, 0)["method"], "turn/interrupt");
        assert_eq!(listed(&driver), before);
    }
}

/// Why: messages sent straight to Codex never counted toward the queue's
/// limit, so one long command could collect any number of them.
///
/// Specified: during one step sixteen messages fit, whether Codex accepted
/// them, one is unanswered or they are queued. The next, sent or queued, is
/// refused with the full-queue reason and changes nothing. Once Codex adds
/// one to the conversation there is room again.
#[test]
fn accepted_steers_count_toward_the_queue_limits() {
    let mut driver = running();
    let mut first = None;
    for index in 0..13 {
        let steer = send(
            &mut driver,
            &format!("s{index}"),
            PromptIntent::Default,
            Some(1),
        );
        let steer = sent(&steer, 0);
        step(&mut driver, accept(&steer, "one"));
        first.get_or_insert(steer);
    }
    send(&mut driver, "q0", PromptIntent::Queue, None);
    send(&mut driver, "q1", PromptIntent::Queue, None);
    let last = sent(&send(&mut driver, "s13", PromptIntent::Default, Some(1)), 0);
    let refused = |driver: &mut CodexDriver, intent, steer_turn| {
        let before = driver.save();
        let mut out = Effects::observed(100);
        let why = driver
            .on_input(
                DirectAgentInput::SendPrompt {
                    prompt_id: "seventeenth".into(),
                    intent,
                    steer_turn,
                    synthetic: false,
                    text: "same".into(),
                    attachments: vec![],
                    recordings: vec![],
                },
                &plan(),
                100,
                &mut out,
            )
            .unwrap_err();
        assert!(out.is_empty());
        assert_eq!(driver.save(), before);
        why
    };
    for answered in [false, true] {
        if answered {
            step(&mut driver, accept(&last, "one"));
        }
        for (intent, turn) in [
            (PromptIntent::Default, Some(1)),
            (PromptIntent::Queue, None),
        ] {
            let why = refused(&mut driver, intent, turn);
            assert!(why.contains("too many prompts"), "{why}");
        }
    }
    step(
        &mut driver,
        added(&first.unwrap(), "root", "one", "started"),
    );
    let out = send(&mut driver, "seventeenth", PromptIntent::Default, Some(1));
    assert_eq!(sent(&out, 0)["method"], "turn/steer");
}

/// A goal turn and a submitted start may race. A matching echo proves
/// ownership even without the reply. A child echo and turn/started
/// alone must never send an interrupt to a guessed target.
#[test]
fn stop_waits_for_start_ownership() {
    let (mut driver, start) = starting_turn();
    assert!(
        stop(&mut driver, StopTarget::Turn { turn: 1 })
            .outbound
            .is_empty()
    );
    let out = step(
        &mut driver,
        json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"peer"}}}),
    );
    assert!(out.outbound.is_empty());
    let echo = |thread: &str| json!({"method":"item/started","params":{"threadId":thread,"turnId":"peer","item":{"type":"userMessage","clientId":start["params"]["clientUserMessageId"]}}});
    assert!(step(&mut driver, echo("child")).is_empty());
    let out = step(&mut driver, echo("root"));
    assert_eq!(out.read_prompts, ["viewer-first"]);
    assert_eq!(echoes(&out), ["viewer-first"]);
    assert_eq!(sent(&out, 0)["method"], "turn/interrupt");
    assert_eq!(sent(&out, 0)["params"]["turnId"], "peer");
    assert!(
        step(
            &mut driver,
            json!({"id":start["id"],"result":{"turn":{"id":"peer"}}})
        )
        .is_empty()
    );
    assert!(stop(&mut driver, StopTarget::Turn { turn: 1 }).is_empty());
}

/// Stop by the steer's prompt ID must never cancel work that didn't
/// take that message, even if the click beat the rejection.
#[test]
fn stop_by_steer_waits_for_its_answer() {
    for accept in [false, true] {
        let (mut driver, start) = starting_turn();
        step(
            &mut driver,
            json!({"id":start["id"],"result":{"turn":{"id":"peer"}}}),
        );
        let steer = sent(
            &send(&mut driver, "steer", PromptIntent::Default, Some(1)),
            0,
        );
        let target = StopTarget::Prompt {
            prompt_id: "steer".into(),
            if_waiting: None,
        };
        assert!(stop(&mut driver, target.clone()).outbound.is_empty());
        let reply = if accept {
            json!({"id":steer["id"],"result":{"turnId":"peer"}})
        } else {
            json!({"id":steer["id"],"error":{"code":-32600,"message":"refused"}})
        };
        let out = step(&mut driver, reply);
        if accept {
            assert_eq!(sent(&out, 0)["method"], "turn/interrupt");
            assert_eq!(sent(&out, 0)["params"]["turnId"], "peer");
        } else {
            assert_eq!(out.refused_prompts[0].prompt_id, "steer");
            assert!(out.outbound.is_empty());
        }
        assert!(stop(&mut driver, target).is_empty());
    }
}

/// Ctrl+C names both the steer and the turn on screen. Even if
/// Codex refuses the steer, that turn must get exactly one interrupt.
#[test]
fn ctrl_c_stops_the_turn_before_the_steer_answer() {
    for accept in [false, true] {
        let (mut driver, start) = starting_turn();
        step(
            &mut driver,
            json!({"id":start["id"],"result":{"turn":{"id":"peer"}}}),
        );
        let steer = sent(
            &send(&mut driver, "steer", PromptIntent::Default, Some(1)),
            0,
        );
        assert_eq!(steer["method"], "turn/steer");
        let target = StopTarget::Prompt {
            prompt_id: "steer".into(),
            if_waiting: Some(IfWaiting::Turn(1)),
        };
        let out = stop(&mut driver, target);
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(sent(&out, 0)["method"], "turn/interrupt");
        assert_eq!(sent(&out, 0)["params"]["turnId"], "peer");
        let reply = if accept {
            json!({"id":steer["id"],"result":{"turnId":"peer"}})
        } else {
            json!({"id":steer["id"],"error":{"code":-32600,"message":"refused"}})
        };
        let out = step(&mut driver, reply);
        assert!(out.outbound.is_empty());
        if accept {
            assert!(echoes(&out).is_empty());
            let out = step(&mut driver, added(&steer, "root", "peer", "started"));
            assert_eq!(echoes(&out), ["steer"]);
        } else {
            assert_eq!(out.refused_prompts[0].prompt_id, "steer");
        }
    }
}

/// Escape names the steer, so it can retry a failed turn stop only
/// if the press followed the failure and Codex accepts that steer.
/// Presses before or during the first interrupt are already spent.
#[test]
fn only_a_fresh_stop_by_steer_retries_a_failed_interrupt() {
    enum Press {
        Before,
        Pending,
        After,
    }
    for press in [Press::Before, Press::Pending, Press::After] {
        for accepted in [false, true] {
            let (mut driver, start) = starting_turn();
            step(
                &mut driver,
                json!({"id":start["id"],"result":{"turn":{"id":"peer"}}}),
            );
            let steer = sent(
                &send(&mut driver, "steer", PromptIntent::Default, Some(1)),
                0,
            );
            assert_eq!(steer["method"], "turn/steer");
            let prompt = StopTarget::Prompt {
                prompt_id: "steer".into(),
                if_waiting: None,
            };
            if matches!(press, Press::Before) {
                assert!(stop(&mut driver, prompt.clone()).outbound.is_empty());
            }
            let first = sent(&stop(&mut driver, StopTarget::Turn { turn: 1 }), 0);
            assert_eq!(first["method"], "turn/interrupt");
            if matches!(press, Press::Pending) {
                assert!(stop(&mut driver, prompt.clone()).outbound.is_empty());
            }
            let failure = step(
                &mut driver,
                json!({"id":first["id"],"error":{"code":-32600,"message":"refused"}}),
            );
            assert!(failure.outbound.is_empty());
            if matches!(press, Press::After) {
                assert!(stop(&mut driver, prompt).outbound.is_empty());
            }
            let reply = if accepted {
                json!({"id":steer["id"],"result":{"turnId":"peer"}})
            } else {
                json!({"id":steer["id"],"error":{"code":-32600,"message":"refused"}})
            };
            let out = step(&mut driver, reply);
            if accepted {
                assert!(echoes(&out).is_empty());
                assert_eq!(listed(&driver), [("steer".into(), true)]);
            } else {
                assert_eq!(out.refused_prompts[0].prompt_id, "steer");
            }
            if matches!(press, Press::After) && accepted {
                assert_eq!(out.outbound.len(), 1);
                assert_eq!(sent(&out, 0)["method"], "turn/interrupt");
                assert_eq!(sent(&out, 0)["params"], first["params"]);
                assert_ne!(sent(&out, 0)["id"], first["id"]);
            } else {
                assert!(out.outbound.is_empty());
            }
        }
    }
}

/// A timeout can also mean the answer got lost. Only an explicit
/// stop can retry, even after adoption. Neither a second press while
/// pending nor a stale rejection can cause an extra interrupt.
#[test]
fn a_failed_interrupt_allows_one_explicit_retry() {
    for timeout in [false, true] {
        let (mut driver, start) = starting_turn();
        step(
            &mut driver,
            json!({"id":start["id"],"result":{"turn":{"id":"peer"}}}),
        );
        let target = StopTarget::Turn { turn: 1 };
        let first = sent(&stop(&mut driver, target.clone()), 0);
        assert_eq!(first["method"], "turn/interrupt");
        assert!(stop(&mut driver, target.clone()).is_empty());
        let reject = json!({"id":first["id"],"error":{"code":-32600,"message":"refused"}});
        let out = if timeout {
            let deadline = driver.next_deadline_ms().unwrap();
            let mut out = Effects::observed(deadline);
            driver.on_deadline(deadline, &mut out);
            out
        } else {
            step(&mut driver, reject.clone())
        };
        assert!(out.outbound.is_empty());
        assert!(driver.next_deadline_ms().is_none());
        let mut adopted = CodexDriver::restore(driver.save()).unwrap();
        // The turn may be stopping despite the timeout. A new message
        // cannot join it just because another stop is now allowed.
        let mut blocked = Effects::default();
        let steer = DirectAgentInput::SendPrompt {
            prompt_id: "late".into(),
            intent: PromptIntent::Default,
            steer_turn: Some(1),
            synthetic: false,
            text: "more work".into(),
            attachments: vec![],
            recordings: vec![],
        };
        assert!(adopted.on_input(steer, &plan(), 100, &mut blocked).is_err());
        assert!(blocked.is_empty());
        let again = sent(&stop(&mut adopted, target.clone()), 0);
        assert_ne!(again["id"], first["id"]);
        assert_eq!(again["method"], "turn/interrupt");
        assert_eq!(again["params"], first["params"]);
        assert!(step(&mut adopted, reject).is_empty());
        assert!(stop(&mut adopted, target.clone()).is_empty());
        step(&mut adopted, json!({"id":again["id"],"result":{}}));
        assert!(stop(&mut adopted, target).is_empty());
    }
}

/// A turn can end before the failed interrupt reaches us. An error
/// for it must not allow a duplicate stop of the next turn.
#[test]
fn a_late_interrupt_error_cannot_rearm_a_new_turn() {
    let (mut driver, start) = starting_turn();
    step(
        &mut driver,
        json!({"id":start["id"],"result":{"turn":{"id":"first"}}}),
    );
    let first = sent(&stop(&mut driver, StopTarget::Turn { turn: 1 }), 0);
    step(
        &mut driver,
        json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"first","status":"completed"}}}),
    );
    step(
        &mut driver,
        json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"next"}}}),
    );
    let target = StopTarget::Turn { turn: 2 };
    let second = sent(&stop(&mut driver, target.clone()), 0);
    assert_eq!(second["params"]["turnId"], "next");
    assert!(
        step(
            &mut driver,
            json!({"id":first["id"],"error":{"code":-32600,"message":"refused"}})
        )
        .is_empty()
    );
    assert!(stop(&mut driver, target).is_empty());
}

/// A rejected start cannot lend its pending controls to a goal turn.
/// Return both the start and its held steer through the runtime's
/// attachment-aware refusal path. Neither earned a transcript row.
#[test]
fn a_rejected_start_never_steers_or_stops_a_goal_turn() {
    let (mut driver, start) = starting_turn();
    assert!(
        send(&mut driver, "held", PromptIntent::Default, Some(1))
            .outbound
            .is_empty()
    );
    assert!(
        stop(&mut driver, StopTarget::Turn { turn: 1 })
            .outbound
            .is_empty()
    );
    step(
        &mut driver,
        json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"goal"}}}),
    );
    let out = step(
        &mut driver,
        json!({"id":start["id"],"error":{"code":-32600,"message":"refused"}}),
    );
    assert!(out.dropped_prompts.is_empty());
    assert_eq!(
        out.refused_prompts
            .iter()
            .map(|p| p.prompt_id.as_str())
            .collect::<Vec<_>>(),
        ["viewer-first", "held"]
    );
    assert!(out.read_prompts.is_empty());
    assert!(echoes(&out).is_empty());
    assert!(out.outbound.is_empty());
    assert_eq!(driver.prompt_turn("viewer-first"), None);
    let goal = driver.view().turn.unwrap();
    assert_eq!((goal.turn, goal.started_at_ms), (2, 100));
    assert!(out.events.iter().any(|e| matches!(
        e,
        Event::TurnFinished {
            turn: 1,
            stop_reason: farhelm_proto::direct_agent::StopReason::Error,
            ..
        }
    )));
    let out = stop(&mut driver, StopTarget::Turn { turn: 2 });
    assert_eq!(sent(&out, 0)["params"]["turnId"], "goal");
}

/// The first peer turn to appear can belong to a goal. Neither its
/// completion nor its model change applies to the user's pending start.
/// An echo and a reply are equally conclusive, even when the matching
/// turn announcement trails the proof of delivery.
#[test]
fn an_accepted_start_keeps_its_controls_after_a_goal_finished() {
    for bits in 0..8 {
        let announce = bits & 1 != 0;
        let echo = bits & 2 != 0;
        let stopping = bits & 4 != 0;
        let (mut driver, start) = starting_turn();
        let begin = |id: &str| json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":id}}});
        let switch = |id: &str, model: &str| json!({"method":"model/rerouted","params":{"threadId":"root","turnId":id,"toModel":model}});
        step(&mut driver, begin("goal"));
        step(&mut driver, switch("goal", "other"));
        assert_eq!(driver.view().meta.config_options[0].current, "other");
        send(&mut driver, "before", PromptIntent::Default, Some(1));
        let end = step(
            &mut driver,
            json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"goal","status":"completed"}}}),
        );
        assert!(end.refused_prompts.is_empty());
        assert!(driver.queued("before"));
        if stopping {
            assert!(
                stop(&mut driver, StopTarget::Turn { turn: 1 })
                    .outbound
                    .is_empty()
            );
        } else {
            send(&mut driver, "after", PromptIntent::Default, Some(1));
            assert!(driver.queued("after"));
        }
        if announce {
            step(&mut driver, begin("mine"));
            step(&mut driver, switch("mine", "routed"));
        }
        let proof = if echo {
            json!({"method":"item/started","params":{"threadId":"root","turnId":"mine","item":{"type":"userMessage","clientId":start["params"]["clientUserMessageId"]}}})
        } else {
            json!({"id":start["id"],"result":{"turn":{"id":"mine"}}})
        };
        let out = step(&mut driver, proof);
        assert_eq!(driver.phase(), DriverPhase::Ready);
        assert_eq!(driver.view().turn.unwrap().turn, 1);
        assert_eq!(
            driver.view().meta.config_options[0].current,
            if announce { "routed" } else { "example" }
        );
        assert_eq!(echoes(&out), ["viewer-first"]);
        assert_eq!(out.outbound.len(), 1);
        let request = sent(&out, 0);
        if stopping {
            assert_eq!(request["method"], "turn/interrupt");
            assert_eq!(request["params"]["turnId"], "mine");
        } else {
            assert_eq!(request["method"], "turn/steer");
            assert_eq!(request["params"]["expectedTurnId"], "mine");
            assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("before"));
        }
        if !announce {
            assert!(step(&mut driver, begin("mine")).outbound.is_empty());
            assert_eq!(driver.view().turn.unwrap().turn, 1);
        }
    }
}

/// A different turn ID proves ownership only if the earlier candidate
/// ended and no other successor is known. Never send a held steer on
/// the strength of conflicting evidence.
#[test]
fn a_start_cannot_displace_a_live_or_conflicting_peer_turn() {
    let begin =
        |id: &str| json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":id}}});
    for successor in [false, true] {
        let (mut driver, start) = starting_turn();
        step(&mut driver, begin("goal"));
        if successor {
            step(
                &mut driver,
                json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"goal","status":"completed"}}}),
            );
            step(&mut driver, begin("other"));
        }
        let out = step(
            &mut driver,
            json!({"id":start["id"],"result":{"turn":{"id":"mine"}}}),
        );
        assert!(driver.lost_session());
        assert!(echoes(&out).is_empty());
    }
}

/// Codex can continue a goal after completion while the previous
/// prompt's reply is still in flight. Keep the row inside the old
/// turn and let the goal take precedence over the queued start,
/// including when the goal itself already finished before adoption.
#[test]
fn a_goal_can_follow_completion_before_the_prompt_reply() {
    for (steer, short) in [(false, false), (true, false), (true, true)] {
        let (mut driver, start) = starting_turn();
        let begin = |id: &str| json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":id}}});
        let finish = |id: &str| json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":id,"status":"completed"}}});
        step(&mut driver, begin("first"));
        let accept = json!({"id":start["id"],"result":{"turn":{"id":"first"}}});
        let (reply, expected) = if steer {
            step(&mut driver, accept);
            let request = sent(
                &send(&mut driver, "steer", PromptIntent::Default, Some(1)),
                0,
            );
            (
                json!({"id":request["id"],"result":{"turnId":"first"}}),
                "steer",
            )
        } else {
            (accept, "viewer-first")
        };
        send(&mut driver, "later", PromptIntent::Queue, None);
        assert!(driver.queued("later"));
        step(&mut driver, finish("first"));
        step(&mut driver, begin("goal"));
        step(
            &mut driver,
            json!({"method":"model/rerouted","params":{"threadId":"root","turnId":"goal","toModel":"routed"}}),
        );
        assert_eq!(driver.view().meta.config_options[0].current, "example");
        assert_eq!(driver.view().turn.unwrap().turn, 1);
        assert_eq!(
            driver.input.containment_turn(driver.active_turn.as_deref()),
            Some("goal")
        );
        if short {
            step(&mut driver, finish("goal"));
            assert_eq!(
                driver.input.containment_turn(driver.active_turn.as_deref()),
                None
            );
        }
        let out = step(&mut driver, reply);
        assert_eq!(driver.phase(), DriverPhase::Ready);
        if steer {
            // The turn ended before anything showed that Codex read it.
            assert!(echoes(&out).is_empty());
            assert_eq!(abandoned(&out), [expected]);
        } else {
            assert_eq!(echoes(&out), [expected]);
        }
        let boundaries = out
            .events
            .iter()
            .filter_map(|event| match event {
                Event::UserPrompt { .. } => Some(0),
                Event::TurnFinished { turn: 1, .. } => Some(1),
                Event::TurnStarted {
                    turn: 2,
                    started_at_ms: 100,
                } => Some(2),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(boundaries, [0, 1, 2][usize::from(steer)..]);
        let released = if short {
            out
        } else {
            assert!(out.outbound.is_empty());
            assert_eq!(driver.active_turn.as_deref(), Some("goal"));
            assert_eq!(driver.view().meta.config_options[0].current, "routed");
            step(&mut driver, finish("goal"))
        };
        assert_eq!(released.outbound.len(), 1);
        assert_eq!(released.outbound[0].prompt_id.as_deref(), Some("later"));
        assert_eq!(driver.view().turn.unwrap().turn, 3);
    }
}

/// Leave two prompts waiting for a new turn, then let it start. Return the
/// step that hands them over and the `turn/start` among its messages.
fn hand_over_waiting(held_by: &str) -> (CodexDriver, Effects, Value) {
    let hold = |driver: &mut CodexDriver, intent| {
        for (id, text) in [("one", "first"), ("two", "second")] {
            let out = send_text(driver, id, text, intent, None);
            assert!(out.outbound.is_empty());
            assert!(driver.queued(id), "{held_by}");
        }
    };
    let (mut driver, out) = match held_by {
        "startup" => {
            let mut driver = opening();
            hold(&mut driver, PromptIntent::Default);
            let out = step(&mut driver, json!({"id":6,"result":opened()}));
            (driver, out)
        }
        "an unanswered start" => {
            let (mut driver, start) = starting_turn();
            hold(&mut driver, PromptIntent::Default);
            step(
                &mut driver,
                json!({"id":start["id"],"result":{"turn":{"id":"one"}}}),
            );
            let out = step(&mut driver, turn_completed("one"));
            (driver, out)
        }
        "a running turn" => {
            let mut driver = running();
            hold(&mut driver, PromptIntent::Queue);
            let out = step(&mut driver, turn_completed("one"));
            (driver, out)
        }
        _ => unreachable!(),
    };
    let mut starts = (0..out.outbound.len())
        .filter(|&i| sent(&out, i)["method"] == "turn/start")
        .collect::<Vec<_>>();
    let index = starts.pop().expect("a turn started");
    assert!(starts.is_empty(), "{held_by}: a turn each");
    let message = &out.outbound[index];
    assert_eq!(message.prompt_id.as_deref(), Some("one"));
    assert_eq!(message.joined, ["two"]);
    assert!(driver.queued_prompts().is_empty());
    let start = sent(&out, index);
    driver = CodexDriver::restore(driver.save()).unwrap();
    (driver, out, start)
}

/// Codex's own report that a root turn ended.
fn turn_completed(turn: &str) -> Value {
    json!({"method":"turn/completed","params":{"threadId":"root",
        "turn":{"id":turn,"status":"completed"}}})
}

/// Why: R-ACCKR. Farhelm handed Codex one waiting message per turn, so it
/// answered the first without the corrections behind it, and the last
/// waited for every turn before it. That happened to messages queued with
/// Ctrl+Enter and to those no open turn could take.
///
/// Specified: whether two prompts waited for the session to start, for an
/// unanswered start or for a running turn, they go in one `turn/start`, a
/// blank line between them. Codex's acceptance gives each its own row, in
/// the order they were sent, and counts both as read. They share the turn,
/// so a stop naming the second interrupts it.
#[test]
fn what_waited_starts_one_turn() {
    for held_by in ["startup", "an unanswered start", "a running turn"] {
        let (mut driver, out, start) = hand_over_waiting(held_by);
        let part = |text| json!({"type":"text","text":text,"text_elements":[]});
        assert_eq!(
            start["params"]["input"],
            json!([part("first"), part("\n\nsecond")]),
            "{held_by}"
        );
        let started = out
            .events
            .iter()
            .filter(|e| matches!(e, Event::TurnStarted { .. }));
        assert_eq!(started.count(), 1, "{held_by}");
        assert!(echoes(&out).is_empty(), "{held_by}: nothing accepted yet");

        let out = step(
            &mut driver,
            json!({"id":start["id"],"result":{"turn":{"id":"next"}}}),
        );
        assert_eq!(echoes(&out), ["one", "two"], "{held_by}");
        assert_eq!(out.read_prompts, ["one", "two"], "{held_by}");
        let turn = driver.view().turn.expect("the turn runs").turn;
        for id in ["one", "two"] {
            assert_eq!(driver.prompt_turn(id), Some(turn), "{held_by}: {id}");
        }
        let out = stop(
            &mut driver,
            StopTarget::Prompt {
                prompt_id: "two".into(),
                if_waiting: Some(IfWaiting::TakeBack),
            },
        );
        assert_eq!(out.taken_back, None, "{held_by}");
        assert_eq!(sent(&out, 0)["method"], "turn/interrupt", "{held_by}");
    }
}

/// Why: R-ACCKR. Codex takes or refuses a message as a whole. Returning only
/// the first prompt in it would lose the words of the others.
///
/// Specified: when Codex refuses a start with two prompts, both come back
/// in order, neither gets a row, and the turn is over.
#[test]
fn a_refused_shared_start_returns_every_prompt() {
    let (mut driver, _, start) = hand_over_waiting("a running turn");
    let out = step(
        &mut driver,
        json!({"id":start["id"],"error":{"code":-32602,"message":"rejected"}}),
    );
    let refused: Vec<_> = out
        .refused_prompts
        .iter()
        .map(|p| (p.prompt_id.as_str(), p.text.as_str()))
        .collect();
    assert_eq!(refused, [("one", "first"), ("two", "second")]);
    assert!(echoes(&out).is_empty() && out.read_prompts.is_empty());
    assert!(driver.view().turn.is_none());
}

/// Why: R-ACCKR. A message with a recording the model can't hear never goes
/// to Codex. Sharing a turn must not make the messages around it pay for
/// that, or send Codex the message without its recording.
///
/// Specified: of three queued prompts, the second has an audio file and the
/// model takes none. It comes back alone with the reason as a warning, and
/// the other two start one turn.
#[test]
fn a_prompt_that_cannot_go_leaves_the_others_together() {
    let mut driver = running();
    for (id, attachments) in [
        ("one", vec![]),
        ("audio", vec![String::from("/note.wav")]),
        ("two", vec![]),
    ] {
        let mut out = Effects::observed(100);
        driver
            .on_input(
                DirectAgentInput::SendPrompt {
                    prompt_id: id.into(),
                    intent: PromptIntent::Queue,
                    synthetic: false,
                    text: "same".into(),
                    attachments,
                    steer_turn: None,
                    recordings: vec![],
                },
                &plan(),
                100,
                &mut out,
            )
            .unwrap();
    }
    let out = step(&mut driver, turn_completed("one"));
    assert_eq!(out.refused_prompts.len(), 1);
    assert_eq!(out.refused_prompts[0].prompt_id, "audio");
    assert_eq!(out.refused_prompts[0].attachments, ["/note.wav"]);
    assert!(out.events.iter().any(|e| matches!(e,
        Event::Notice { text, .. } if text.contains("no confirmed audio support"))));
    assert_eq!(out.outbound.len(), 1);
    assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("one"));
    assert_eq!(out.outbound[0].joined, ["two"]);
    assert!(!sent(&out, 0).to_string().contains("note.wav"));
}

/// The app may have saved a queued start long before the RPC goes
/// out. Return its files by ID if Codex rejects it after handoff.
#[test]
fn rejected_queued_start_keeps_its_files_until_refusal() {
    let (mut driver, start) = starting_turn();
    let mut out = Effects::observed(100);
    let files = vec![String::from("/document.txt")];
    driver
        .on_input(
            DirectAgentInput::SendPrompt {
                prompt_id: "later".into(),
                intent: PromptIntent::Queue,
                synthetic: false,
                text: "same".into(),
                attachments: files.clone(),
                steer_turn: None,
                recordings: vec![],
            },
            &plan(),
            100,
            &mut out,
        )
        .unwrap();
    assert!(driver.queued("later"));
    assert!(out.outbound.is_empty());
    step(
        &mut driver,
        json!({"id":start["id"],"result":{"turn":{"id":"first"}}}),
    );
    let out = step(
        &mut driver,
        json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"first","status":"completed"}}}),
    );
    let next = sent(&out, 0);
    assert_eq!(next["method"], "turn/start");
    assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("later"));
    assert!(echoes(&out).is_empty());
    let refusal = json!({"id":next["id"],"error":{"code":-32602,"message":"rejected"}});
    let out = step(&mut driver, refusal.clone());
    assert!(echoes(&out).is_empty());
    assert!(out.dropped_prompts.is_empty());
    assert_eq!(out.refused_prompts.len(), 1);
    assert_eq!(out.refused_prompts[0].prompt_id, "later");
    assert_eq!(out.refused_prompts[0].attachments, files);
    assert!(driver.view().turn.is_none());
    assert!(step(&mut driver, refusal).is_empty());
}

/// When an upload disappears before handoff there's no peer reply to
/// await. The next write needs a fresh step reservation after adoption.
#[test]
fn local_refusal_defers_the_next_write() {
    let (mut driver, _) = starting_turn();
    assert!(
        send(&mut driver, "later", PromptIntent::Queue, None)
            .outbound
            .is_empty()
    );
    let mut out = Effects::default();
    driver.on_prompt_lost("viewer-first", 200, &mut out);
    assert!(out.outbound.is_empty());
    assert!(driver.pending_prompt("viewer-first").is_none());
    let mut driver = CodexDriver::restore(driver.save()).unwrap();
    assert_eq!(driver.next_deadline_ms(), Some(200));
    let mut out = Effects::observed(200);
    driver.on_deadline(200, &mut out);
    assert_eq!(out.outbound.len(), 1);
    assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("later"));
    assert_eq!(sent(&out, 0)["method"], "turn/start");
}

// ---- Decisions and work outside the root turn -----------------------------

/// Start a known turn, so a missing callback can't be explained by a
/// pending start or a different active root.
fn running() -> CodexDriver {
    let (mut driver, start) = starting_turn();
    let out = step(
        &mut driver,
        json!({"id":start["id"],"result":{"turn":{"id":"one"}}}),
    );
    assert_eq!(out.read_prompts, ["viewer-first"]);
    driver
}

/// Include both documented spawn links. The preview and child text
/// should never appear in a checkpoint or a root event.
fn worker() -> Value {
    json!({"id":"worker","parentThreadId":"root","agentNickname":"Reader",
        "source":{"subAgent":{"thread_spawn":{"parent_thread_id":"root"}}},
        "status":{"type":"active","activeFlags":[]},"preview":"private preview"})
}

/// A turn announcement may arrive before the relationship. Only the
/// latter makes this an eligible origin for a permission request.
fn link_worker(driver: &mut CodexDriver) {
    step(
        driver,
        json!({"method":"turn/started","params":{"threadId":"worker","turn":{"id":"two"}}}),
    );
    assert!(driver.view().subagents.rows.is_empty());
    let out = step(
        driver,
        json!({"method":"thread/started","params":{"thread":worker()}}),
    );
    assert_eq!(driver.view().subagents.background_count, 1);
    assert!(
        out.events
            .iter()
            .any(|e| matches!(e,Event::SubagentsUpdated(s) if s.background_count==1))
    );
}

/// Ask for a known turn-scoped grant. Use identical item IDs across
/// threads and let the caller choose an independently typed RPC ID.
fn access(id: Value, thread: &str, turn: &str) -> Value {
    json!({"method":"item/permissions/requestApproval","id":id,"params":{
        "threadId":thread,"turnId":turn,"itemId":"tool","startedAtMs":3,
        "environmentId":null,"cwd":"/project",
        "permissions":{"network":{"enabled":true},"fileSystem":null}}})
}

/// A pending child permission means Waiting, even when the main
/// conversation still accepts steers. A stop between turns has to
/// answer exactly the chosen permission, never interrupt the child.
#[test]
fn a_child_wait_never_holds_the_root() {
    let mut driver = running();
    let out = step(&mut driver, access(json!("2"), "worker", "two"));
    assert_eq!(sent(&out, 0)["result"]["permissions"], json!({}));
    link_worker(&mut driver);
    let out = step(&mut driver, access(json!("3"), "worker", "two"));
    assert!(out.outbound.is_empty());
    assert_eq!(driver.open_work().waiting, 1);
    let view = driver.view();
    assert!(view.pending_permissions[0].child);
    assert_eq!(view.subagents.background_count, 0);
    assert_eq!(
        view.subagents.rows[0].state,
        farhelm_proto::direct_agent::SubagentState::Waiting
    );
    let stop_child = StopTarget::Request {
        request_id: view.pending_permissions[0].request_id.clone(),
    };
    assert!(stop(&mut driver, stop_child.clone()).is_empty());
    let steer = sent(
        &send(&mut driver, "steer", PromptIntent::Default, Some(1)),
        0,
    );
    assert_eq!(steer["params"]["expectedTurnId"], "one");
    step(
        &mut driver,
        json!({"id":steer["id"],"result":{"turnId":"one"}}),
    );
    step(
        &mut driver,
        json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"one","status":"completed"}}}),
    );
    assert_eq!(driver.open_work().turn, None);
    assert_eq!(driver.view().pending_permissions, view.pending_permissions);
    let out = stop(&mut driver, stop_child);
    assert_eq!(out.outbound.len(), 1);
    assert_eq!(
        sent(&out, 0),
        json!({"id":"3","result":{"scope":"turn","permissions":{}}})
    );
    assert_eq!(driver.open_work().waiting, 0);
    assert_eq!(driver.view().subagents.background_count, 1);
}

/// Two requests with the same printed ID belong to different turns.
/// Stop must answer only the root callback. Even subsequent callbacks
/// on the interrupted turn can't become grants.
#[test]
fn a_root_stop_cancels_its_requests_only() {
    let mut driver = running();
    link_worker(&mut driver);
    step(&mut driver, access(json!(4), "root", "one"));
    step(&mut driver, access(json!("4"), "worker", "two"));
    assert_eq!(driver.open_work().waiting, 2);
    let held = send(&mut driver, "held", PromptIntent::Default, Some(1));
    assert!(held.outbound.is_empty() && driver.queued("held"));
    let out = stop(&mut driver, StopTarget::Turn { turn: 1 });
    assert_eq!(out.outbound.len(), 2);
    assert_eq!(sent(&out, 0)["method"], "turn/interrupt");
    assert_eq!(
        sent(&out, 1),
        json!({"id":4,"result":{"scope":"turn","permissions":{}}})
    );
    assert_eq!(driver.open_work().waiting, 1);
    assert!(driver.view().pending_permissions[0].child);
    let out = step(&mut driver, access(json!(5), "root", "one"));
    assert_eq!(sent(&out, 0)["result"]["permissions"], json!({}));
    let out = step(
        &mut driver,
        json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"one","status":"interrupted"}}}),
    );
    assert_eq!(out.refused_prompts[0].prompt_id, "held");
    assert_eq!(driver.open_work().waiting, 1);
    step(
        &mut driver,
        json!({"method":"thread/status/changed","params":{"threadId":"worker","status":{"type":"idle"}}}),
    );
    assert_eq!(driver.open_work().waiting, 0);
}

/// An answer to the root's permission releases one held steer in the
/// same admitted step. The answer precedes the prompt and neither can
/// be reproduced by repeating the viewer's click.
#[test]
fn an_answer_releases_the_held_steer_once() {
    let mut driver = running();
    step(&mut driver, access(json!("server-id"), "root", "one"));
    let request = driver.view().pending_permissions.remove(0);
    assert!(
        send(&mut driver, "held", PromptIntent::Default, Some(1))
            .outbound
            .is_empty()
    );
    let answer = DirectAgentInput::RespondPermission {
        request_id: request.request_id,
        option_id: "all".into(),
    };
    let mut out = Effects::observed(110);
    driver
        .on_input(answer.clone(), &plan(), 110, &mut out)
        .unwrap();
    assert_eq!(out.outbound.len(), 2);
    assert_eq!(
        sent(&out, 0),
        json!({"id":"server-id","result":{"scope":"turn","permissions":{"network":{"enabled":true}}}})
    );
    assert_eq!(sent(&out, 1)["params"]["expectedTurnId"], "one");
    assert_eq!(out.outbound[1].prompt_id.as_deref(), Some("held"));
    let mut out = Effects::default();
    assert!(driver.on_input(answer, &plan(), 110, &mut out).is_err());
    assert!(out.is_empty());
}

/// A steer sent before the viewer sees a blocking form waits for
/// resolution. A nonblocking form stays answerable without delaying
/// the steer. Neither lets an unbound prompt join the current turn.
#[test]
fn only_blocking_forms_pause_input() {
    for blocking in [false, true] {
        let mut driver = running();
        let out = step(
            &mut driver,
            json!({"method":"item/tool/requestUserInput","id":9,"params":{
            "threadId":"root","turnId":"one","itemId":"question","isBlocking":blocking,"autoResolutionMs":null,
            "questions":[{"id":"name","header":"Name","question":"Which name?","isSecret":false,"isOther":false,"options":null}]}}),
        );
        assert!(out.outbound.is_empty());
        assert_eq!(driver.view().pending_questions[0].blocking, blocking);
        assert_eq!(driver.open_work().waiting, usize::from(blocking));
        let later = send(&mut driver, "later", PromptIntent::Default, None);
        assert!(later.outbound.is_empty());
        assert!(driver.queued("later"));
        let immediate = send(&mut driver, "steer", PromptIntent::Default, Some(1));
        assert_eq!(driver.queued("steer"), blocking);
        if blocking {
            assert!(immediate.outbound.is_empty());
        }
        assert_eq!(driver.view().pending_questions.len(), 1);
        let resolved = step(
            &mut driver,
            json!({"method":"serverRequest/resolved","params":{"threadId":"root","requestId":9}}),
        );
        assert!(driver.view().pending_questions.is_empty());
        let released = if blocking {
            resolved
        } else {
            assert!(resolved.outbound.is_empty());
            immediate
        };
        assert_eq!(released.outbound.len(), 1);
        assert_eq!(released.outbound[0].prompt_id.as_deref(), Some("steer"));
        let steer = sent(&released, 0);
        assert_eq!(steer["method"], "turn/steer");
        assert_eq!(steer["params"]["expectedTurnId"], "one");
        let accepted = step(
            &mut driver,
            json!({"id":steer["id"],"result":{"turnId":"one"}}),
        );
        assert!(accepted.outbound.is_empty());
        assert!(driver.queued("later"));
        let next = step(
            &mut driver,
            json!({"method":"turn/completed","params":{"threadId":"root","turn":{"id":"one","status":"completed"}}}),
        );
        assert_eq!(next.outbound.len(), 1);
        assert_eq!(next.outbound[0].prompt_id.as_deref(), Some("later"));
        assert_eq!(sent(&next, 0)["method"], "turn/start");
    }
}

/// Activity without a parent permits a single metadata read. A reply
/// must match that lookup after adoption and cannot leak the preview,
/// import child text, or claim a child under a different root. The
/// task path seen before the lookup names the row once the reply links
/// it, and the reply's nickname doesn't replace it (R-ZE9PQ).
#[test]
fn a_metadata_read_never_fetches_child_history() {
    let mut driver = running();
    let activity = json!({"method":"item/started","params":{"threadId":"root","turnId":"one",
        "item":{"id":"activity","type":"subAgentActivity","agentThreadId":"worker",
            "agentPath":"/root/ui/review","kind":"started"}}});
    let out = step(&mut driver, activity.clone());
    assert_eq!(out.outbound.len(), 1);
    let read = sent(&out, 0);
    assert_eq!(read["method"], "thread/read");
    assert_eq!(
        read["params"],
        json!({"threadId":"worker","includeTurns":false})
    );
    assert!(step(&mut driver, activity).outbound.is_empty());
    assert!(driver.view().subagents.rows.is_empty());
    let mut bad = driver.save();
    bad["child_read"] = json!("someone-else");
    assert!(CodexDriver::restore(bad).is_err());
    let out = step(
        &mut driver,
        json!({"id":read["id"],"result":{"thread":worker()}}),
    );
    assert_eq!(worker()["agentNickname"], "Reader");
    assert_eq!(driver.view().subagents.rows[0].label, "ui/review");
    assert!(!json!(out.events).to_string().contains("private preview"));
    let out = step(
        &mut driver,
        json!({"method":"item/completed","params":{"threadId":"worker","turnId":"two",
        "item":{"id":"text","type":"agentMessage","text":"private text"}}}),
    );
    assert!(out.events.is_empty());
    assert!(!driver.save().to_string().contains("private "));
    let mut bad = driver.save();
    bad["roster"]["children"][0]["parent"] = json!("someone-else");
    assert!(CodexDriver::restore(bad).is_err());
}

/// A session running through an update keeps the name an older build
/// saved, since nothing else says what it should be. The next path has
/// to replace it without a new checkpoint format (R-ZE9PQ, R-AE47K).
///
/// Spec: a saved nickname and a saved `/root/` label both load and show
/// as they were. A later path renames the row for viewers, keeping its
/// key and the exact origin and words of a request already on screen. A
/// new request uses the new name.
#[test]
fn an_adopted_child_takes_the_next_task_path() {
    for old in ["Reader", "/root/old/task"] {
        let mut driver = running();
        link_worker(&mut driver);
        let mut saved = driver.save();
        saved["roster"]["children"][0]["label"] = json!(old);
        let mut driver = CodexDriver::restore(saved).unwrap();
        let before = driver.view().subagents.rows[0].clone();
        assert_eq!(before.label, old);
        step(&mut driver, access(json!("3"), "worker", "two"));
        let asked = driver.view().pending_permissions;
        assert!(asked[0].title.contains(old), "{}", asked[0].title);

        let out = step(
            &mut driver,
            json!({"method":"item/started","params":{"threadId":"root","turnId":"one","item":{
                "id":"activity","type":"subAgentActivity","agentThreadId":"worker",
                "agentPath":"/root/ui/review","kind":"started"}}}),
        );
        assert!(out.outbound.is_empty(), "a name needs no lookup");
        let Some(Event::SubagentsUpdated(sent_rows)) = out
            .events
            .iter()
            .find(|e| matches!(e, Event::SubagentsUpdated(_)))
        else {
            panic!("viewers never heard the name: {:?}", out.events);
        };
        assert_eq!(sent_rows, &driver.view().subagents);
        assert_eq!(sent_rows.rows[0].label, "ui/review");
        assert_eq!(sent_rows.rows[0].key, before.key);
        assert_eq!(driver.view().pending_permissions, asked);

        step(&mut driver, access(json!("4"), "worker", "two"));
        let asked = driver.view().pending_permissions;
        assert_eq!(asked.len(), 2);
        assert!(asked[1].child);
        assert!(
            asked[1].title.contains("ui/review") && !asked[1].title.contains("/root/"),
            "{}",
            asked[1].title
        );
    }
}

/// A lost callback withdrawal can make even a previously safe grant
/// reach the wrong request. Retire decisions and clocks together.
#[test]
fn a_gap_retires_every_decision() {
    let mut driver = running();
    link_worker(&mut driver);
    step(&mut driver, access(json!(1), "worker", "two"));
    step(&mut driver, access(json!(2), "root", "one"));
    assert_eq!(driver.open_work().waiting, 2);
    let mut out = Effects::default();
    driver.on_gap(&[], &plan(), 110, &mut out);
    assert_eq!(driver.open_work().waiting, 0);
    assert_eq!(
        out.events
            .iter()
            .filter(|e| matches!(e, Event::PermissionResolved { .. }))
            .count(),
        2
    );
    assert!(driver.view().subagents.incomplete);
    assert_eq!(driver.view().subagents.background_count, 0);
    assert_eq!(out.outbound.len(), 2);
    assert_eq!(sent(&out, 0)["method"], "thread/turns/list");
    assert_eq!(sent(&out, 1)["method"], "thread/read");
    assert_eq!(
        sent(&out, 1)["params"],
        json!({"threadId":"worker","includeTurns":false})
    );
    assert!(
        out.outbound
            .iter()
            .all(|m| m.kind == OutboundKind::Protocol)
    );
}

/// Late metadata from the first lookup must not link the second
/// child. Keep the root usable and avoid polling on repeated activity.
#[test]
fn child_metadata_timeouts_advance_without_polling() {
    let mut driver = running();
    let activity = |who: &str| {
        json!({"method":"item/started","params":{
        "threadId":"root","turnId":"one","item":{"id":who,"type":"subAgentActivity",
        "agentThreadId":who,"kind":"started"}}})
    };
    let first = sent(&step(&mut driver, activity("worker")), 0);
    assert_eq!(first["params"]["threadId"], "worker");
    assert!(step(&mut driver, activity("second")).outbound.is_empty());
    let deadline = driver.next_deadline_ms().unwrap();
    let mut out = Effects::observed(deadline);
    driver.on_deadline(deadline, &mut out);
    let second = sent(&out, 0);
    assert_eq!(second["params"]["threadId"], "second");
    assert_ne!(first["id"], second["id"]);
    let late = step(
        &mut driver,
        json!({"id":first["id"],"result":{"thread":worker()}}),
    );
    assert!(late.is_empty());
    let out = step(
        &mut driver,
        json!({"id":second["id"],"result":{"thread":worker()}}),
    );
    assert!(out.outbound.is_empty());
    assert!(driver.view().subagents.rows.is_empty());
    assert!(driver.view().subagents.incomplete);
    assert!(step(&mut driver, activity("worker")).outbound.is_empty());
    assert_eq!(driver.next_deadline_ms(), None);
    assert_eq!(driver.phase(), DriverPhase::Ready);
}

/// If an upload disappears after a goal started, rejecting the local
/// start must preserve the goal's clock and keep Queue behind it.
#[test]
fn local_refusal_preserves_an_unsolicited_turn() {
    let (mut driver, _) = starting_turn();
    send(&mut driver, "later", PromptIntent::Queue, None);
    step(
        &mut driver,
        json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"goal"}}}),
    );
    assert!(driver.pending_prompt("viewer-first").is_some());
    let mut out = Effects::observed(200);
    driver.on_prompt_lost("viewer-first", 200, &mut out);
    assert!(out.events.iter().any(|e| matches!(
        e,
        Event::TurnFinished {
            turn: 1,
            stop_reason: farhelm_proto::direct_agent::StopReason::Error,
            ..
        }
    )));
    let mut adopted = CodexDriver::restore(driver.save()).unwrap();
    adopted.on_deadline(200, &mut out);
    assert!(out.outbound.is_empty());
    assert!(adopted.queued("later"));
    let goal = adopted.view().turn.unwrap();
    assert_eq!((goal.turn, goal.started_at_ms), (2, 100));
    let interrupt = stop(&mut adopted, StopTarget::Turn { turn: 2 });
    assert_eq!(sent(&interrupt, 0)["params"]["turnId"], "goal");
}

/// A safer opening reply cannot undo an earlier loss of authority.
/// Adoption between the two must preserve the failure, without letting
/// a child's update contaminate the root's permissions.
#[test]
fn settings_before_the_opening_reply_are_checked_against_the_eventual_root() {
    for thread in [Some("root"), Some("child"), None] {
        let mut driver = opening();
        let start = driver.pending[0].id;
        step(
            &mut driver,
            json!({"method":"thread/settings/updated","params":{
                "threadId":thread,"threadSettings":{"sandboxPolicy":{"type":"dangerFullAccess"}}
            }}),
        );
        step(&mut driver, json!({"id":start,"result":opened()}));
        assert_eq!(
            driver.phase() == DriverPhase::Ready,
            thread == Some("child")
        );
        assert_eq!(driver.view().yolo_latched, thread == Some("root"));
    }
}

/// A refused launch can leave its process alive. Its row must not
/// continue to claim Guarded access after an unrestricted report.
#[test]
fn unrestricted_opening_latches_even_when_refused() {
    let mut driver = opening();
    let start = driver.pending[0].id;
    let mut result = opened();
    result["sandbox"] = json!({"type":"dangerFullAccess"});
    step(&mut driver, json!({"id":start,"result":result}));
    assert!(matches!(driver.phase(), DriverPhase::Failed(_)));
    assert!(driver.view().yolo_latched);
    assert!(driver.view().conversation.is_none());
}

/// An opening can fail before we know which thread is ours. Dropping
/// the oldest report to make room could hide a widening on the root.
/// A checkpoint cannot bypass the bound or invent an opening.
#[test]
fn early_permission_reports_require_a_pending_opening_and_bounded_space() {
    let mut unrelated = waiting_for_gateway();
    unrelated.early_failures.insert("root".into(), true);
    assert!(CodexDriver::restore(unrelated.save()).is_err());

    let mut driver = opening();
    for id in 0..MAX_PENDING {
        driver.early_failures.insert(format!("thread-{id}"), true);
    }
    let mut excessive = CodexDriver::restore(driver.save()).unwrap();
    excessive.early_failures.insert("extra".into(), true);
    assert!(CodexDriver::restore(excessive.save()).is_err());

    let report = json!({"method":"thread/settings/updated","params":{
        "threadId":"extra","threadSettings":{"sandboxPolicy":{"type":"dangerFullAccess"}}
    }});
    step(&mut driver, report);
    assert!(
        matches!(driver.phase(), DriverPhase::Failed(reason) if reason.contains("too many permission changes"))
    );
}

// ---- Lost output on the same stream --------------------------------------

/// Only a live settings report on the selected thread can reestablish
/// containment after lost output. Neither history nor a child's identical
/// settings can take its place.
fn settings_update(thread: &str) -> Value {
    let mut settings = opened();
    settings["sandboxPolicy"] = settings["sandbox"].take();
    settings["activePermissionProfile"] = Value::Null;
    json!({"method":"thread/settings/updated","params":{"threadId":thread,"threadSettings":settings}})
}

/// The scan must address only the current root and must not send the
/// outstanding submission again. The caller controls all reply IDs.
fn start_scan(driver: &mut CodexDriver) -> Value {
    let mut out = Effects::observed(100);
    driver.on_gap(&[], &plan(), 100, &mut out);
    assert!(!out.withdraw_unsent);
    assert_eq!(out.outbound.len(), 1);
    assert!(
        out.events
            .iter()
            .any(|e| matches!(e, Event::TurnUncertain { turn: 1 }))
    );
    let read = sent(&out, 0);
    assert_eq!(read["method"], "thread/turns/list");
    assert_eq!(read["params"]["threadId"], "root");
    assert_eq!(read["params"]["sortDirection"], "desc");
    read["id"].clone()
}

/// Stop before the last read. Even a complete page of history can't
/// authorize release of a queued message.
fn history(driver: &mut CodexDriver, id: Value, status: &str, items: Value) -> Value {
    let page = json!({"data":[{"id":"one","status":status}],"nextCursor":null});
    let out = live_step(driver, json!({"id":id,"result":page}));
    assert_eq!(out.outbound.len(), 1);
    let read = sent(&out, 0);
    assert_eq!(read["method"], "thread/items/list");
    assert_eq!(read["params"]["threadId"], "root");
    assert_eq!(read["params"]["turnId"], "one");
    let out = live_step(
        driver,
        json!({"id":read["id"],"result":{"data":items,"nextCursor":null}}),
    );
    assert_eq!(out.outbound.len(), 1);
    let check = sent(&out, 0);
    assert_eq!(check["method"], "thread/read");
    assert_eq!(
        check["params"],
        json!({"threadId":"root","includeTurns":false})
    );
    check["id"].clone()
}

/// A final metadata read checks current activity independently of the
/// captured turn statuses. It carries no sandbox or reviewer.
fn activity(driver: &mut CodexDriver, id: Value, status: Value) -> Effects {
    let mut thread = opened()["thread"].take();
    thread["status"] = status;
    live_step(driver, json!({"id":id,"result":{"thread":thread}}))
}

/// Losing the steer reply is ambiguous. A matching client ID in the
/// original turn proves delivery once. An older queue entry must wait
/// through an adoption, the history merge and the final activity check.
#[test]
fn recovery_settles_a_steer_before_releasing_the_queue() {
    let mut driver = running();
    assert!(
        send(&mut driver, "next", PromptIntent::Queue, None)
            .outbound
            .is_empty()
    );
    let steer = sent(&send(&mut driver, "now", PromptIntent::Default, Some(1)), 0);
    assert_eq!(steer["method"], "turn/steer");
    let first = start_scan(&mut driver);
    let deadline = driver.next_deadline_ms();
    let out = step(
        &mut driver,
        json!({"id":first,"result":{"data":[],"nextCursor":null}}),
    );
    let restarted = sent(&out, 0);
    assert_eq!(restarted["method"], "thread/turns/list");
    assert_ne!(restarted["id"], first);
    assert_eq!(driver.next_deadline_ms(), deadline);
    let item = json!({"turnId":"one","item":{"type":"userMessage","id":"u","clientId":steer["params"]["clientUserMessageId"]}});
    let last = history(
        &mut driver,
        restarted["id"].clone(),
        "completed",
        json!([item]),
    );
    assert!(
        live_step(&mut driver, settings_update("root"))
            .outbound
            .is_empty()
    );
    let out = activity(&mut driver, last, json!({"type":"idle"}));
    assert_eq!(echoes(&out), ["now"]);
    assert_eq!(out.read_prompts, ["now"]);
    assert!(out.events.iter().any(|e| matches!(
        e,
        Event::TurnFinished {
            turn: 1,
            finished_at_ms: None,
            ..
        }
    )));
    assert_eq!(out.outbound.len(), 1);
    assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("next"));
    assert_eq!(sent(&out, 0)["method"], "turn/start");
    let late = step(
        &mut driver,
        json!({"id":steer["id"],"result":{"turnId":"one"}}),
    );
    assert!(echoes(&late).is_empty());
    assert!(late.outbound.is_empty());
}

/// Why: lost output can hide the item of any accepted message. Recovery
/// used to look only for the one still without a reply, so an earlier one
/// would have waited forever.
///
/// Specified: of two accepted messages and one unanswered, history shows the
/// first and the unanswered one. Both are added once, in history's order.
/// The other accepted one goes on waiting while its turn runs, and its item
/// still settles it afterwards.
#[test]
fn recovery_reads_every_accepted_steer_history_shows() {
    let mut driver = running();
    let [a, b] = ["a", "b"].map(|id| {
        let steer = sent(&send(&mut driver, id, PromptIntent::Default, Some(1)), 0);
        step(&mut driver, accept(&steer, "one"));
        steer
    });
    let c = sent(&send(&mut driver, "c", PromptIntent::Default, Some(1)), 0);
    let id = start_scan(&mut driver);
    // Codex lists the newest item first.
    let item = |message: &Value, id: &str| {
        let mut entry = added(message, "root", "one", "completed")["params"].clone();
        entry["item"]["id"] = json!(id);
        entry
    };
    let last = history(
        &mut driver,
        id,
        "inProgress",
        json!([item(&c, "u2"), item(&a, "u1")]),
    );
    live_step(&mut driver, settings_update("root"));
    let out = activity(&mut driver, last, json!({"type":"active","activeFlags":[]}));
    assert_eq!(echoes(&out), ["a", "c"]);
    assert_eq!(out.read_prompts, ["a", "c"]);
    assert!(abandoned(&out).is_empty());
    assert_eq!(driver.phase(), DriverPhase::Ready);
    assert_eq!(listed(&driver), [("b".into(), true)]);
    let out = step(&mut driver, added(&b, "root", "one", "started"));
    assert_eq!(echoes(&out), ["b"]);
}

/// Codex ends turn "one" on the live stream.
fn turn_ended() -> Value {
    json!({"method":"turn/completed","params":{"threadId":"root",
        "turn":{"id":"one","status":"completed"}}})
}

/// Whether this step told viewers that turn 1 is over.
fn finished(out: &Effects) -> bool {
    out.events
        .iter()
        .any(|e| matches!(e, Event::TurnFinished { turn: 1, .. }))
}

/// Why: a supervisor that was down can replay the turn's end right behind
/// the gap, before it has read any history. Taking that end as proof that
/// Codex dropped an accepted message reported one it had read as possibly
/// lost, and left it out of the conversation.
///
/// Specified: the turn stays open, with the message still waiting, until the
/// history is merged, also across an adoption in between. If history shows
/// the message, it is read once, inside its turn. If not, it is abandoned
/// before the turn's end. Both hold when the page still calls the turn
/// running. The queue goes on only then.
#[test]
fn a_turn_that_ends_during_recovery_waits_for_history() {
    for bits in 0..8 {
        let shown = bits & 1 != 0;
        let adopted = bits & 2 != 0;
        let status = if bits & 4 != 0 {
            "inProgress"
        } else {
            "completed"
        };
        let mut driver = running();
        let steer = sent(&send(&mut driver, "a", PromptIntent::Default, Some(1)), 0);
        step(&mut driver, accept(&steer, "one"));
        send(&mut driver, "later", PromptIntent::Queue, None);
        let mut read = start_scan(&mut driver);
        let out = live_step(&mut driver, turn_ended());
        assert!(!finished(&out) && abandoned(&out).is_empty() && out.outbound.is_empty());
        assert_eq!(
            listed(&driver),
            [("a".into(), true), ("later".into(), false)]
        );
        if adopted {
            let out = step(
                &mut driver,
                json!({"id":read,"result":{"data":[],"nextCursor":null}}),
            );
            read = sent(&out, 0)["id"].clone();
        }
        let items = if shown {
            json!([added(&steer, "root", "one", "completed")["params"]])
        } else {
            json!([])
        };
        let last = history(&mut driver, read, status, items);
        assert!(
            live_step(&mut driver, settings_update("root"))
                .outbound
                .is_empty()
        );
        let out = activity(&mut driver, last, json!({"type":"idle"}));
        assert_eq!(driver.phase(), DriverPhase::Ready);
        let end = out
            .events
            .iter()
            .position(|e| matches!(e, Event::TurnFinished { turn: 1, .. }))
            .expect("the merge ends the turn");
        let settled = out
            .events
            .iter()
            .position(|e| match e {
                Event::UserPrompt { .. } => shown,
                Event::QueueUpdated { .. } => !shown,
                _ => false,
            })
            .expect("the steer is settled");
        assert!(settled < end);
        let (read, left): (&[&str], &[&str]) = if shown { (&["a"], &[]) } else { (&[], &["a"]) };
        assert_eq!(echoes(&out), read);
        assert_eq!(out.read_prompts, read);
        assert_eq!(abandoned(&out), left);
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("later"));
    }
}

/// Why: the finished turn can also be waiting for a reply. That reply used
/// to end it, and gave up on the message accepted before.
///
/// Specified: a reply that comes during the scan settles only its own
/// message, whether Codex accepted or refused it. Both accepted ones then
/// wait for history, which settles each on its own evidence.
#[test]
fn a_late_reply_during_recovery_leaves_the_turn_to_history() {
    for refused in [false, true] {
        let mut driver = running();
        let a = sent(&send(&mut driver, "a", PromptIntent::Default, Some(1)), 0);
        step(&mut driver, accept(&a, "one"));
        let b = sent(&send(&mut driver, "b", PromptIntent::Default, Some(1)), 0);
        let first = start_scan(&mut driver);
        assert!(!finished(&step(&mut driver, turn_ended())));
        let reply = if refused {
            json!({"id":b["id"],"error":{"code":-32600,"message":"refused"}})
        } else {
            accept(&b, "one")
        };
        let out = step(&mut driver, reply);
        assert!(!finished(&out) && abandoned(&out).is_empty());
        assert_eq!(out.refused_prompts.len(), usize::from(refused));
        let waiting = [("a".to_string(), true), ("b".to_string(), true)];
        assert_eq!(listed(&driver), waiting[..2 - usize::from(refused)]);
        // Viewers hear about the one that now waits.
        assert_eq!(
            out.events
                .iter()
                .any(|e| matches!(e, Event::QueueUpdated { prompts, .. } if prompts.len() == 2)),
            !refused
        );
        let out = step(
            &mut driver,
            json!({"id":first,"result":{"data":[],"nextCursor":null}}),
        );
        let read = sent(&out, 0)["id"].clone();
        let item = added(&a, "root", "one", "completed")["params"].clone();
        let last = history(&mut driver, read, "completed", json!([item]));
        live_step(&mut driver, settings_update("root"));
        let out = activity(&mut driver, last, json!({"type":"idle"}));
        assert_eq!(driver.phase(), DriverPhase::Ready);
        assert_eq!(echoes(&out), ["a"]);
        assert_eq!(out.read_prompts, ["a"]);
        let left: &[&str] = if refused { &[] } else { &["b"] };
        assert_eq!(abandoned(&out), left);
        assert!(finished(&out));
        assert!(listed(&driver).is_empty());
    }
}

/// Why: a finished turn with nothing left to wait for can't be restored, so
/// one must never outlast its last message, not even until the scan is done.
///
/// Specified: the message's own live item, arriving after the turn's end,
/// shows it and ends the turn in the same step.
#[test]
fn the_last_item_ends_a_turn_held_for_history() {
    let mut driver = running();
    let steer = sent(&send(&mut driver, "a", PromptIntent::Default, Some(1)), 0);
    step(&mut driver, accept(&steer, "one"));
    start_scan(&mut driver);
    assert!(!finished(&step(&mut driver, turn_ended())));
    let out = step(&mut driver, added(&steer, "root", "one", "completed"));
    assert_eq!(echoes(&out), ["a"]);
    assert!(abandoned(&out).is_empty());
    assert!(finished(&out));
    assert!(driver.view().turn.is_none());
}

/// A goal starts turn `id` on the live stream.
fn goal_turn(id: &str) -> Value {
    json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":id}}})
}

/// Why: a goal can start its next turn while the finished one still waits
/// for history. Keeping it back refused its requests without showing them,
/// left it without a Stop, and failed the session at the turn after it.
///
/// Specified: the finished turn ends and gives its accepted messages up as
/// uncertain, at once or, when a reply is still due, with that reply. The
/// goal's turn is then an ordinary running one: its request waits for the
/// user, Stop interrupts it, and another turn can follow. History that
/// shows the message after all adds nothing.
#[test]
fn a_goal_turn_replaces_a_turn_held_for_history() {
    for reply_due in [false, true] {
        let mut driver = running();
        let a = sent(&send(&mut driver, "a", PromptIntent::Default, Some(1)), 0);
        step(&mut driver, accept(&a, "one"));
        let b = reply_due.then(|| sent(&send(&mut driver, "b", PromptIntent::Default, Some(1)), 0));
        let first = start_scan(&mut driver);
        assert!(!finished(&live_step(&mut driver, turn_ended())));
        let mut out = live_step(&mut driver, goal_turn("two"));
        if let Some(b) = b {
            assert!(!finished(&out), "the reply can still refuse its message");
            out = live_step(&mut driver, accept(&b, "one"));
        }
        let left: &[&str] = if reply_due { &["a", "b"] } else { &["a"] };
        assert_eq!(abandoned(&out), left);
        let boundaries: Vec<_> = out
            .events
            .iter()
            .filter_map(|e| match e {
                Event::TurnFinished { turn, .. } => Some(("end", *turn)),
                Event::TurnStarted { turn, .. } => Some(("start", *turn)),
                _ => None,
            })
            .collect();
        assert_eq!(boundaries, [("end", 1), ("start", 2)]);

        let out = live_step(&mut driver, access(json!(1), "root", "two"));
        assert!(out.outbound.is_empty(), "the request isn't refused");
        assert_eq!(driver.open_work().waiting, 1);
        let out = stop(&mut driver, StopTarget::Turn { turn: 2 });
        let interrupt = (0..out.outbound.len())
            .map(|i| sent(&out, i))
            .find(|m| m["method"] == "turn/interrupt")
            .expect("Stop reaches the goal's turn");
        assert_eq!(interrupt["params"]["turnId"], "two");
        live_step(
            &mut driver,
            json!({"method":"turn/completed","params":{"threadId":"root",
                "turn":{"id":"two","status":"interrupted"}}}),
        );
        live_step(&mut driver, goal_turn("three"));
        assert_eq!(driver.phase(), DriverPhase::Ready);
        assert_eq!(driver.view().turn.unwrap().turn, 3);

        let item = added(&a, "root", "one", "completed")["params"].clone();
        let check = history_of(
            &mut driver,
            first,
            &[
                ("three", "inProgress", json!([])),
                ("two", "interrupted", json!([])),
                ("one", "completed", json!([item])),
            ],
        );
        live_step(&mut driver, settings_update("root"));
        let out = activity(
            &mut driver,
            check,
            json!({"type":"active","activeFlags":[]}),
        );
        assert_eq!(driver.phase(), DriverPhase::Ready);
        assert!(echoes(&out).is_empty() && out.read_prompts.is_empty());
        assert_eq!(driver.view().turn.unwrap().turn, 3);
    }
}

/// Serve the whole scan for several turns, newest first, and return the ID
/// of its last read.
fn history_of(driver: &mut CodexDriver, id: Value, turns: &[(&str, &str, Value)]) -> Value {
    let data: Vec<_> = turns
        .iter()
        .map(|(id, status, _)| json!({"id":id,"status":status}))
        .collect();
    let page = json!({"data":data,"nextCursor":null});
    let mut read = sent(&live_step(driver, json!({"id":id,"result":page})), 0);
    for (turn, _, items) in turns {
        assert_eq!(read["params"]["turnId"], *turn);
        let page = json!({"data":items,"nextCursor":null});
        read = sent(
            &live_step(driver, json!({"id":read["id"],"result":page})),
            0,
        );
    }
    assert_eq!(read["method"], "thread/read");
    read["id"].clone()
}

/// Why: the history can be the only answer to a message whose reply was
/// lost. Ending its finished turn at that message put the rest of the
/// turn's output below its end, or into the goal's next turn.
///
/// Specified: for an unanswered start and an unanswered steer, the message
/// and everything after it in the turn come before the turn's end. A turn
/// that a goal started meanwhile begins after that.
#[test]
fn history_completes_a_turn_before_its_end() {
    for (steer, goal) in [(false, false), (false, true), (true, false), (true, true)] {
        let (mut driver, message) = if steer {
            let mut driver = running();
            let message = sent(&send(&mut driver, "b", PromptIntent::Default, Some(1)), 0);
            (driver, message)
        } else {
            let (mut driver, message) = starting_turn();
            step(&mut driver, goal_turn("one"));
            (driver, message)
        };
        let first = start_scan(&mut driver);
        assert!(!finished(&live_step(&mut driver, turn_ended())));
        let answer = json!({"turnId":"one",
            "item":{"id":"answer","type":"agentMessage","text":"the answer"}});
        let prompt = added(&message, "root", "one", "completed")["params"].clone();
        let mut turns = vec![("one", "completed", json!([answer, prompt]))];
        if goal {
            live_step(&mut driver, goal_turn("two"));
            turns.insert(0, ("two", "inProgress", json!([])));
        }
        let check = history_of(&mut driver, first, &turns);
        live_step(&mut driver, settings_update("root"));
        let status = if goal {
            json!({"type":"active","activeFlags":[]})
        } else {
            json!({"type":"idle"})
        };
        let out = activity(&mut driver, check, status);
        assert_eq!(driver.phase(), DriverPhase::Ready);
        let order: Vec<_> = out
            .events
            .iter()
            .filter_map(|e| match e {
                Event::UserPrompt { .. } => Some("prompt"),
                Event::AssistantTextDelta { .. } => Some("answer"),
                Event::TurnFinished { turn: 1, .. } => Some("end"),
                Event::TurnStarted { turn: 2, .. } => Some("next"),
                _ => None,
            })
            .collect();
        let expected = ["prompt", "answer", "end", "next"];
        assert_eq!(order, expected[..3 + usize::from(goal)], "steer {steer}");
    }
}

/// Why: viewers read "Turn cancelled" under a turn that Codex had completed,
/// only because reading the history failed afterwards.
///
/// Specified: when the scan times out, a turn held for it ends once, with the
/// reason Codex gave, after its message is given up as uncertain. While the
/// turn's own start is unanswered, that end can be a goal's, so the turn
/// still counts as cancelled.
#[test]
fn a_failed_scan_keeps_the_reason_a_turn_ended() {
    for steer in [true, false] {
        let mut driver = if steer {
            let mut driver = running();
            let a = sent(&send(&mut driver, "a", PromptIntent::Default, Some(1)), 0);
            step(&mut driver, accept(&a, "one"));
            driver
        } else {
            let (mut driver, _) = starting_turn();
            step(&mut driver, goal_turn("one"));
            driver
        };
        start_scan(&mut driver);
        assert!(!finished(&live_step(&mut driver, turn_ended())));
        // Without this, a driver that ignored the end would pass too, since
        // an unknown end also reads as cancelled.
        assert!(driver.finish_held());
        let deadline = driver.next_deadline_ms().expect("the scan is bounded");
        let mut out = Effects::observed(deadline);
        driver.on_deadline(deadline, &mut out);
        assert!(matches!(driver.phase(), DriverPhase::Failed(_)));
        let left: &[&str] = if steer { &["a"] } else { &[] };
        assert_eq!(abandoned(&out), left);
        let ends: Vec<_> = out
            .events
            .iter()
            .filter_map(|e| match e {
                Event::TurnFinished { stop_reason, .. } => Some(*stop_reason),
                _ => None,
            })
            .collect();
        let reason = if steer {
            farhelm_proto::direct_agent::StopReason::EndTurn
        } else {
            farhelm_proto::direct_agent::StopReason::Cancelled
        };
        assert_eq!(ends, [reason]);
    }
}

/// Why: the agent can exit between a turn's end and the reply to a steer,
/// and the turn must not look as if it ran until then.
///
/// Specified: without lost output, the turn ends once, with the reason Codex
/// gave and the time it ended, not the time of the exit.
#[test]
fn an_exit_keeps_the_time_a_turn_ended() {
    let mut driver = running();
    send(&mut driver, "a", PromptIntent::Default, Some(1));
    assert!(!finished(&step(&mut driver, turn_ended())));
    let mut out = Effects::observed(200);
    driver.on_end(SessionEnd::AgentEnded, 200, &mut out);
    let ends: Vec<_> = out
        .events
        .iter()
        .filter(|e| matches!(e, Event::TurnFinished { .. }))
        .collect();
    assert!(
        matches!(
            ends[..],
            [Event::TurnFinished {
                turn: 1,
                stop_reason: farhelm_proto::direct_agent::StopReason::EndTurn,
                finished_at_ms: Some(100),
            }]
        ),
        "{ends:?}"
    );
}

/// Permission uncertainty still permits recording evidence that the
/// agent received a message. Without a root report the original timer
/// must interrupt that work, even after adoption with no RPC pending.
#[test]
fn history_cannot_confirm_permissions() {
    let (mut driver, start) = starting_turn();
    let id = start_scan(&mut driver);
    let deadline = driver.next_deadline_ms().unwrap();
    assert!(
        send(&mut driver, "next", PromptIntent::Queue, None)
            .outbound
            .is_empty()
    );
    live_step(&mut driver, settings_update("child"));
    let item = json!({"turnId":"one","item":{"type":"userMessage","id":"u","clientId":start["params"]["clientUserMessageId"]}});
    let last = history(&mut driver, id, "inProgress", json!([item]));
    let out = activity(&mut driver, last, json!({"type":"active","activeFlags":[]}));
    assert_eq!(echoes(&out), ["viewer-first"]);
    assert!(out.outbound.is_empty());
    assert!(!out.withdraw_unsent);
    driver = CodexDriver::restore(driver.save()).unwrap();
    assert_eq!(driver.next_deadline_ms(), Some(deadline));
    let mut out = Effects::observed(deadline);
    driver.on_deadline(deadline, &mut out);
    assert!(out.withdraw_unsent);
    assert_eq!(out.outbound.len(), 1);
    assert_eq!(sent(&out, 0)["method"], "turn/interrupt");
    assert_eq!(sent(&out, 0)["params"]["turnId"], "one");
    assert!(
        matches!(driver.phase(),DriverPhase::Failed(reason) if reason.contains("permission settings"))
    );
    assert!(CodexDriver::restore(driver.save()).unwrap().lost_session());
}

/// A settings notification can trail even a fast metadata reply. Keep
/// the queue fenced across adoption until that exact root confirms.
#[test]
fn recovery_accepts_root_settings_after_history() {
    let mut driver = running();
    let id = start_scan(&mut driver);
    let last = history(&mut driver, id, "completed", json!([]));
    let out = activity(&mut driver, last, json!({"type":"idle"}));
    assert!(out.outbound.is_empty());
    assert!(
        send(&mut driver, "next", PromptIntent::Queue, None)
            .outbound
            .is_empty()
    );
    let mut incomplete = driver.save();
    incomplete["recovery"]["history_checked"] = json!(false);
    assert!(CodexDriver::restore(incomplete).is_err());
    assert!(
        step(&mut driver, settings_update("child"))
            .outbound
            .is_empty()
    );
    let out = step(&mut driver, settings_update("root"));
    assert_eq!(out.outbound.len(), 1);
    assert_eq!(out.outbound[0].prompt_id.as_deref(), Some("next"));
    assert_eq!(sent(&out, 0)["method"], "turn/start");
}

/// Waiting for evidence must never postpone containment of an actual
/// widening, or allow a late report to outrun the deadline callback.
#[test]
fn recovery_rejects_unsafe_or_late_settings_after_history() {
    for widening in [false, true] {
        let mut driver = running();
        let id = start_scan(&mut driver);
        let last = history(&mut driver, id, "inProgress", json!([]));
        let out = activity(&mut driver, last, json!({"type":"active","activeFlags":[]}));
        assert!(out.outbound.is_empty());
        let mut report = settings_update("root");
        let deadline = driver.next_deadline_ms().unwrap();
        let now = if widening {
            report["params"]["threadSettings"]["sandboxPolicy"] =
                json!({"type":"dangerFullAccess"});
            deadline - 1
        } else {
            deadline
        };
        let mut out = Effects::observed(now);
        driver.on_line(
            &serde_json::to_vec(&report).unwrap(),
            Some(&[]),
            &plan(),
            now,
            &mut out,
            200,
        );
        assert!(driver.lost_session());
        assert_eq!(driver.view().yolo_latched, widening);
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(sent(&out, 0)["method"], "turn/interrupt");
    }
}

/// The same numeric RPC ID on either side of a gap can denote two
/// different requests. Retire the old handle, preserve the fresh one
/// and never authorize it from historical activity alone.
#[test]
fn recovery_preserves_only_a_fresh_live_decision() {
    let mut driver = running();
    let ask = access(json!(77), "root", "one");
    step(&mut driver, ask.clone());
    let old = driver.view().pending_permissions[0].request_id.clone();
    let id = start_scan(&mut driver);
    assert!(driver.view().pending_permissions.is_empty());
    live_step(&mut driver, ask);
    let fresh = driver.view().pending_permissions[0].request_id.clone();
    assert_ne!(fresh, old);
    let grant = |d: &mut CodexDriver, request_id: String| {
        let mut out = Effects::observed(100);
        let input = DirectAgentInput::RespondPermission {
            request_id,
            option_id: "all".into(),
        };
        let result = d.on_input(input, &plan(), 100, &mut out);
        (result, out)
    };
    let (result, out) = grant(&mut driver, fresh.clone());
    assert!(result.is_err());
    assert!(out.outbound.is_empty());
    let last = history(&mut driver, id, "inProgress", json!([]));
    live_step(&mut driver, settings_update("root"));
    let out = activity(
        &mut driver,
        last,
        json!({"type":"active","activeFlags":["waitingOnApproval"]}),
    );
    assert!(out.outbound.is_empty());
    assert_eq!(driver.phase(), DriverPhase::Ready);
    assert!(driver.view().turn.unwrap().uncertain);
    assert!(grant(&mut driver, old).0.is_err());
    let (result, out) = grant(&mut driver, fresh);
    result.unwrap();
    assert_eq!(
        sent(&out, 0),
        json!({"id":77,"result":{"scope":"turn","permissions":{"network":{"enabled":true}}}})
    );
}

/// If a user mutation is still in our hands, the runtime needs an
/// immediate withdrawal. A later history read would leave a window for
/// that mutation to reach Codex with unknown permissions.
#[test]
fn recovery_never_leaves_an_unsent_mutation_in_flight() {
    for kind in [
        OutboundKind::Prompt,
        OutboundKind::PermissionAnswer,
        OutboundKind::QuestionResponse,
    ] {
        let (mut driver, _) = starting_turn();
        let mut out = Effects::observed(100);
        driver.on_gap(&[kind], &plan(), 100, &mut out);
        assert!(out.withdraw_unsent);
        assert!(out.outbound.is_empty());
        assert!(driver.lost_session());
        assert_eq!(driver.next_deadline_ms(), None);
    }
}

/// The error is deliberately private even for an actionable failure.
/// Only the structured reason can change the guidance.
fn mcp(name: &str, status: &str) -> Value {
    json!({"method":"mcpServer/startupStatus/updated","params":{
        "threadId":"root", "name":name, "environmentId":null, "status":status,
        "error":"private error", "failureReason":null
    }})
}

/// A warning about a server is independent of the compatibility notice.
/// Check the kind too, since checkout notices would disappear at Ready.
fn warning(out: &Effects) -> &str {
    let [
        Event::Notice {
            kind: NoticeKind::Warning,
            text,
        },
    ] = &out.events[..]
    else {
        panic!("expected one warning, got {:?}", out.events);
    };
    text
}

/// A failure can precede the opening reply. Publish it once as soon
/// as the thread is known, then suppress duplicates after adoption.
#[test]
fn mcp_failure_before_start_reaches_the_transcript_once() {
    let mut driver = opening();
    let early = mcp("search", "failed");
    assert!(step(&mut driver, early.clone()).is_empty());
    let out = step(&mut driver, json!({"id":6,"result":opened()}));
    assert!(
        matches!(&out.events[..], [Event::Notice { kind: NoticeKind::Warning, text }, ..] if text.contains("search") && text.contains("configuration"))
    );
    assert!(step(&mut driver, early).is_empty());
}

/// The default startup can interleave multiple servers before any user
/// work. A retry rearms just that registration, even after adoption.
#[test]
fn mcp_startup_is_quiet_until_a_server_fails() {
    let mut driver = opening();
    step(&mut driver, json!({"id":6,"result":opened()}));
    assert_eq!(driver.phase(), DriverPhase::Ready);
    for status in ["starting", "ready"] {
        for name in ["search", "files"] {
            assert!(step(&mut driver, mcp(name, status)).is_empty());
        }
    }
    assert!(!driver.warned);
    let mut failure = mcp("search", "failed");
    failure["params"]["failureReason"] = "reauthenticationRequired".into();
    let out = step(&mut driver, failure.clone());
    assert!(warning(&out).contains("Sign in"));
    assert!(!warning(&out).contains("private"));
    assert!(step(&mut driver, failure.clone()).is_empty());
    let mut other = failure.clone();
    other["params"]["environmentId"] = "other".into();
    assert!(warning(&step(&mut driver, other.clone())).contains("Sign in"));
    for retry in ["starting", "ready"] {
        assert!(step(&mut driver, mcp("search", retry)).is_empty());
        assert!(step(&mut driver, other.clone()).is_empty());
        assert!(warning(&step(&mut driver, failure.clone())).contains("Sign in"));
    }
    let mut request = failure;
    request["id"] = json!("request");
    assert_eq!(
        sent(&step(&mut driver, request), 0)["error"]["code"],
        -32601
    );
    assert_eq!(driver.phase(), DriverPhase::Ready);
    assert!(!driver.save().to_string().contains("private"));
    assert!(!driver.warned);
}

/// Stopping a turn doesn't shut down its servers. After a protocol
/// failure the same cancellation is expected and shouldn't add noise.
#[test]
fn mcp_cancellation_during_a_turn_stop_is_unexpected() {
    let mut driver = running();
    assert_eq!(
        sent(&stop(&mut driver, StopTarget::Turn { turn: 1 }), 0)["method"],
        "turn/interrupt"
    );
    assert!(warning(&step(&mut driver, mcp("active", "cancelled"))).contains("configuration"));
    driver.fail("broken stream".into(), &mut Effects::default());
    assert!(matches!(driver.phase(), DriverPhase::Failed(_)));
    assert!(step(&mut driver, mcp("another", "cancelled")).is_empty());
}

/// Two different names can have the same display prefix. Neither
/// truncation nor a duplicate can change which key is evicted first.
#[test]
fn mcp_failures_evict_the_oldest_attempt() {
    let mut driver = opening();
    let failure = |i| mcp(&format!("{}{i}", "x".repeat(256)), "failed");
    for i in 0..65 {
        assert!(step(&mut driver, failure(i)).is_empty());
    }
    let saved = driver.save();
    let early = saved["early_mcp_failures"].as_array().unwrap();
    assert_eq!(early.len(), 64);
    let mut invalid = saved.clone();
    invalid["early_mcp_failures"][0]["label"] = "x".repeat(500).into();
    assert!(CodexDriver::restore(invalid).is_err());
    let out = step(&mut driver, json!({"id":6,"result":opened()}));
    let shown = out.events.iter().filter(|e| {
        matches!(e, Event::Notice {kind:NoticeKind::Warning,text} if text.contains("bytes cut"))
    });
    assert_eq!(shown.count(), 64);
    assert!(step(&mut driver, failure(1)).is_empty());
    assert!(warning(&step(&mut driver, failure(0))).contains("bytes cut"));
    assert!(step(&mut driver, failure(2)).is_empty());
    assert!(warning(&step(&mut driver, failure(1))).contains("bytes cut"));
    let mut saved = driver.save();
    // A 65th distinct key violates the size bound on its own.
    let mut extra = early[0].clone();
    extra["server"] = json!(vec![0u8; 32]);
    saved["mcp_failures"].as_array_mut().unwrap().push(extra);
    assert!(CodexDriver::restore(saved).is_err());
}

/// A warning or a child event cannot spend the root's one diagnostic.
/// Even on the first unknown method only a protocol name may reach logs.
#[farhelm_testtrace::test]
fn unknown_updates_log_only_the_method_once() {
    let capture = farhelm_testtrace::current_capture().unwrap();
    for (method, expected) in [
        ("thread/newUpdate", "thread/newUpdate"),
        (
            "mcpServer/startupStatus/updated",
            "mcpServer/startupStatus/updated",
        ),
        ("/private/file", "unknown"),
        ("private\nvalue", "unknown"),
        ("sk-private", "unknown"),
    ] {
        let mut driver = opening();
        step(&mut driver, json!({"id":6,"result":opened()}));
        let before = capture.snapshot().unwrap().events().len();
        for thread in [Value::Null, json!("child")] {
            for method in [
                "warning",
                "thread/newUpdate",
                "mcpServer/startupStatus/updated",
            ] {
                let mut note = mcp("private", "failed");
                note["params"]["threadId"] = thread.clone();
                note["method"] = method.into();
                assert!(step(&mut driver, note).is_empty());
            }
        }
        let warn = |message: Value| json!({"method":"warning","params":{"threadId":"root","message":message}});
        assert!(
            warning(&step(&mut driver, warn(json!("Usage is high.")))).contains("Usage is high.")
        );
        let prose = "Model `example` not found. Using fallback metadata; performance may suffer.";
        assert!(warning(&step(&mut driver, warn(json!(prose)))).contains(prose));
        let long = step(&mut driver, warn(json!("Usage is high. ".repeat(80))));
        assert!(warning(&long).contains("bytes cut"));
        assert!(warning(&long).len() <= 512 + "Codex warning — ".len());
        for message in [
            json!("private\u{202e}"),
            json!("Bearer private"),
            json!("/private/file"),
            Value::Null,
        ] {
            let out = step(&mut driver, warn(message));
            assert!(warning(&out).contains("hid the details"));
            assert!(!warning(&out).contains("private"));
        }
        let out = step(&mut driver, mcp("/private/file", "failed"));
        assert!(warning(&out).starts_with("An MCP server (name hidden) didn't start."));
        assert_eq!(capture.snapshot().unwrap().events().len(), before);
        let mut unknown = mcp("private", "future");
        unknown["method"] = method.into();
        let out = step(&mut driver, unknown);
        assert!(matches!(
            &out.events[..],
            [Event::Notice {
                kind: NoticeKind::Info,
                ..
            }]
        ));
        assert!(
            step(
                &mut driver,
                json!({"method":"other","params":{"threadId":"root"}})
            )
            .is_empty()
        );
        let logs = capture.snapshot().unwrap();
        let [event] = &logs.events()[before..] else {
            panic!("expected exactly one unknown-update diagnostic");
        };
        assert_eq!(event.fields.len(), 2);
        assert_eq!(event.fields["method"], expected);
        assert_eq!(event.fields["message"], "Unhandled Codex update");
    }
}

/// The thread total includes earlier calls. Cached input and reasoning are
/// already included in the last call's input and output respectively.
fn usage(turn: &str) -> Value {
    json!({"method":"thread/tokenUsage/updated","params":{
        "threadId":"root","turnId":turn,"tokenUsage":{
            "total":{"totalTokens":300_000,"inputTokens":290_000,"outputTokens":10_000,
                "cachedInputTokens":500,"reasoningOutputTokens":100},
            "last":{"totalTokens":42_000,"inputTokens":40_000,"outputTokens":2_000,
                "cachedInputTokens":500,"reasoningOutputTokens":100},
            "modelContextWindow":100_000
        }
    }})
}

/// Usage has exactly one observable effect. Existing viewers and a viewer
/// joining now must see the same metadata without another prompt or write.
fn expect_context(driver: &mut CodexDriver, message: Value, expected: Option<(u64, u64)>) {
    let mut before = driver.view();
    before.meta.context = expected.map(|(used, size)| {
        farhelm_proto::direct_agent::ContextUsage::new(used, size).expect("valid expected reading")
    });
    let mut out = step(driver, message);
    assert_eq!(driver.view(), before);
    assert_eq!(
        std::mem::take(&mut out.events),
        [Event::SessionMetaUpdated(before.meta)]
    );
    assert!(out.is_empty());
}

/// Context tracks the latest call, even when compaction shrinks it.
/// A genuinely full call is valid. Repeating a reading must not redraw.
#[test]
fn context_reports_the_latest_call_only() {
    let mut driver = running();
    expect_context(&mut driver, usage("one"), Some((42_000, 100_000)));
    assert!(step(&mut driver, usage("one")).is_empty());
    for (used, size) in [(100_000, 100_000), (4_000, 100_000), (4_000, 200_000)] {
        let mut message = usage("one");
        let sample = &mut message["params"]["tokenUsage"];
        sample["modelContextWindow"] = json!(size);
        sample["last"]["totalTokens"] = json!(used);
        sample["last"]["inputTokens"] = json!(used - 2_000);
        expect_context(&mut driver, message, Some((used, size)));
    }
}

/// Waiting for a permission decision leaves the same call on screen.
/// Opening the request must keep the reading available on reconnect.
#[test]
fn context_survives_a_permission_wait() {
    let mut driver = running();
    expect_context(&mut driver, usage("one"), Some((42_000, 100_000)));
    let reading = driver.view().meta.context;
    step(&mut driver, access(json!(3), "root", "one"));
    assert_eq!(driver.open_work().waiting, 1);
    assert_eq!(driver.view().meta.context, reading);
}

/// An invalid pair says nothing. In contrast a valid pair with no
/// credible breakdown can be a synthetic fill reporting only the delta.
/// Keeping the old reading then would imply it still describes the call.
#[test]
fn context_distinguishes_bad_pairs_from_synthetic_fills() {
    let mut driver = running();
    let reading = Some((42_000, 100_000));
    expect_context(&mut driver, usage("one"), reading);
    let before = driver.view();
    for path in [
        "/params/tokenUsage/last/totalTokens",
        "/params/tokenUsage/modelContextWindow",
    ] {
        for bad in [
            Value::Null,
            json!(-1),
            json!(1.5),
            json!("4"),
            json!(u64::MAX),
        ] {
            let mut message = usage("one");
            *message.pointer_mut(path).unwrap() = bad;
            assert!(step(&mut driver, message).is_empty());
        }
    }
    for pair in [
        json!({}),
        json!({"modelContextWindow":100}),
        json!({"last":{"totalTokens":1}}),
        json!({"last":{"totalTokens":0},"modelContextWindow":0}),
        json!({"last":{"totalTokens":2},"modelContextWindow":1}),
    ] {
        let mut message = usage("one");
        message["params"]["tokenUsage"] = pair;
        assert!(step(&mut driver, message).is_empty());
    }
    assert_eq!(driver.view(), before);
    for last in [
        json!({"totalTokens":2_000,"inputTokens":0,"outputTokens":0}),
        json!({"totalTokens":0,"inputTokens":0,"outputTokens":0}),
        json!({"totalTokens":5,"inputTokens":0,"outputTokens":5}),
        json!({"totalTokens":5,"inputTokens":6,"outputTokens":-1}),
        json!({"totalTokens":5,"inputTokens":4,"outputTokens":2}),
        json!({"totalTokens":5,"inputTokens":5}),
        json!({"totalTokens":5,"outputTokens":1}),
        json!({"totalTokens":5,"inputTokens":i64::MAX,"outputTokens":1}),
    ] {
        let mut message = usage("one");
        message["params"]["tokenUsage"]["last"] = last;
        expect_context(&mut driver, message.clone(), None);
        assert!(step(&mut driver, message).is_empty());
        expect_context(&mut driver, usage("one"), reading);
    }
}

/// A plausible number cannot establish ownership of a turn. In
/// particular a notification before the start reply must not be
/// buffered and applied once the launch prompt is accepted.
#[test]
fn context_requires_a_confirmed_root_and_current_turn() {
    let (mut driver, start) = starting_turn();
    step(
        &mut driver,
        json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"one"}}}),
    );
    assert_eq!(driver.unconfirmed_conversation(), Some("root"));
    assert!(step(&mut driver, usage("one")).is_empty());
    step(
        &mut driver,
        json!({"id":start["id"],"result":{"turn":{"id":"one"}}}),
    );
    assert_eq!(driver.view().conversation.as_deref(), Some("root"));
    for (field, value) in [
        ("threadId", Some("child")),
        ("turnId", Some("stale")),
        ("threadId", None),
        ("turnId", None),
    ] {
        let mut message = usage("one");
        if let Some(id) = value {
            message["params"][field] = json!(id);
        } else {
            message["params"].as_object_mut().unwrap().remove(field);
        }
        assert!(step(&mut driver, message).is_empty());
    }
    assert!(driver.view().meta.context.is_none());
    expect_context(&mut driver, usage("one"), Some((42_000, 100_000)));
    let scan = start_scan(&mut driver);
    assert!(driver.view().meta.context.is_none());
    live_step(&mut driver, usage("one"));
    assert!(driver.view().meta.context.is_none());
    let last = history(&mut driver, scan, "completed", json!([]));
    activity(&mut driver, last, json!({"type":"idle"}));
    step(&mut driver, settings_update("root"));
    assert!(driver.view().meta.context.is_none());
    step(
        &mut driver,
        json!({"method":"turn/started","params":{"threadId":"root","turn":{"id":"next"}}}),
    );
    // The policy report above completes recovery, but lacks the effort
    // field needed to confirm the model. Usage can't supply that evidence.
    assert!(step(&mut driver, usage("next")).is_empty());
    let mut report = settings_update("root");
    let settings = &mut report["params"]["threadSettings"];
    settings["effort"] = settings["reasoningEffort"].take();
    settings.as_object_mut().unwrap().remove("reasoningEffort");
    step(&mut driver, report);
    assert!(driver.view().meta.context.is_none());
    expect_context(&mut driver, usage("next"), Some((42_000, 100_000)));
}

/// Each effort appears twice in the menu but once in the saved catalog.
/// A legal catalog can therefore leave no room for a live metadata update.
/// Usage alone must not replace the viewer's options with a shorter list.
#[test]
fn context_never_trims_the_model_menu() {
    let efforts: Vec<_> = (0..400)
        .map(|i| json!({"reasoningEffort":format!("{i:0180}")}))
        .collect();
    let mut driver = opening_with_models(
        json!([{"model":"example","hidden":false,"supportedReasoningEfforts":efforts}]),
    );
    step(&mut driver, json!({"id":6,"result":opened()}));
    let start = sent(&send(&mut driver, "first", PromptIntent::Default, None), 0);
    step(
        &mut driver,
        json!({"id":start["id"],"result":{"turn":{"id":"one"}}}),
    );
    assert!(!crate::direct_agent::transcript::context_fits(
        &driver.view().meta
    ));
    assert!(step(&mut driver, usage("one")).is_empty());
    assert!(driver.view().meta.context.is_some());
    let mut fill = usage("one");
    fill["params"]["tokenUsage"]["last"] = json!({"totalTokens":2000});
    assert!(step(&mut driver, fill).is_empty());
    assert!(driver.view().meta.context.is_none());
}
