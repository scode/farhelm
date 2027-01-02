//! Play a clear one reply at a time. The driver holds prompts from
//! other agents during setup. The runtime keeps the viewer's own prompts
//! out of this queue and owns the undelivered list (R-BWGME).

use super::*;
use farhelm_proto::direct_agent::permissions::PermissionTarget;

const SET: &str = "session/set_config_option";

/// Give Restart a saved pair distinguishable from the new conversation's
/// defaults, and a context sample that belongs only to the old one.
fn before_clear(guarded: bool) -> Agent {
    let mut agent = idle(LaunchPlan { guarded, ..plan() });
    switch(&mut agent, "model", "pro");
    let mode = if guarded { "auto" } else { "default" };
    agent.answer(SET, json!({"configOptions":menu(mode,"pro","high")}));
    agent.update(json!({"sessionUpdate":"usage_update","used":3,"size":10}));
    assert_eq!(agent.driver.view().meta.context, ContextUsage::new(3, 10));
    assert_eq!(
        agent.driver.settled_config_overrides(),
        pair(Some("pro"), Some("high"))
    );
    agent.events.clear();
    agent
}

/// Every listing replaces the full menu, even in a mode reply.
fn menu(mode: &str, model: &str, effort: &str) -> Value {
    with_mode(config_at(model, effort), mode_option(mode))
}

/// Some tests put activity from both conversations between a request
/// and its reply. Keep the request ID even when we answer the agent.
fn reply(agent: &mut Agent, id: &Value, result: Value) {
    agent.line(json!({"jsonrpc":"2.0","id":id,"result":result}));
}

/// Require the exact next setup request and its target. Until its reply
/// the old conversation must remain the only one visible to viewers.
#[track_caller]
fn waiting(agent: &mut Agent, option: &str, value: &str) -> Value {
    let id = agent.expect_request(SET);
    assert_eq!(
        agent.sent.last().unwrap()["params"],
        json!({"sessionId":"s2","configId":option,"value":value})
    );
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s1"));
    assert_eq!(agent.driver.state.phase, Phase::Clearing);
    assert_eq!(agent.fresh_transcripts, 0);
    assert!(conversation_prompts(agent).is_empty());
    assert_eq!(agent.driver.next_deadline_ms(), None);
    id
}

/// The runtime supplies only the prefix of a notification past its
/// line limit. The guard must survive the switch (R-2G0T3).
fn large_update(agent: &mut Agent) {
    agent.dropped(DROPPED_UPDATE);
    assert_eq!(
        agent.driver.state.tool_state_lost,
        Some(ToolStateLoss::DroppedNotification)
    );
}

/// Enough choices to put the encoded menu near 1.4 MiB, past the live
/// stream's limit. Two such menus exceed the candidate budget.
fn large_menu() -> Value {
    let mut options = menu("accept-edits", "flash", "low");
    let choices: Vec<_> = (0..64)
        .map(|n| json!({"value":n.to_string(),"name":"x".repeat(320)}))
        .collect();
    for n in 0..61 {
        options
            .as_array_mut()
            .unwrap()
            .push(json!({"id":format!("extra{n}"),"currentValue":"0","options":choices}));
    }
    assert!((1_300_000..1_600_000).contains(&serde_json::to_vec(&options).unwrap().len()));
    options
}

/// A stale report can have no session ID. It still belongs to the old
/// conversation, but it casts the same doubt on a confirmed asking mode.
fn report(agent: &mut Agent, session: Option<&str>, options: Value) {
    let mut params =
        json!({"update":{"sessionUpdate":"config_option_update","configOptions":options}});
    if let Some(id) = session {
        params["sessionId"] = json!(id);
    }
    agent.line(json!({"jsonrpc":"2.0","method":"session/update","params":params}));
}

/// Cases vary one interruption to the exchange, so an unexpected extra
/// setting or a premature prompt shows up at the same boundary in every row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Case {
    Ordinary,
    OldMode(&'static str),
    EarlyUpdate(Option<&'static str>),
    Stale(Option<&'static str>),
    AfterModel(Option<&'static str>),
    DuringRepeat(Option<&'static str>),
    MissingMode,
    ModelChangesMode,
    RefusedAuto { adopt: bool },
    OtherAskingMode,
    OtherModel,
    OldActivity,
    NewActivity,
    LargeUpdate,
    LargeMenu,
    Slow,
    Adopt,
}

/// The maintainer's condition for keeping the old conversation on
/// failure is that a healthy clear always works. In particular, stray
/// updates, early tool use and slow replies must never cost the user a
/// clear. Every row checks the whole exchange up to the first prompt.
#[test]
fn a_healthy_clear_always_switches_after_the_last_reply() {
    use Case::*;
    for case in [
        Ordinary,
        OldMode("accept-edits"),
        OldMode("yolo"),
        EarlyUpdate(Some("s2")),
        EarlyUpdate(None),
        Stale(Some("s2")),
        Stale(None),
        AfterModel(Some("s2")),
        AfterModel(None),
        DuringRepeat(Some("s2")),
        DuringRepeat(None),
        MissingMode,
        ModelChangesMode,
        RefusedAuto { adopt: false },
        RefusedAuto { adopt: true },
        OtherAskingMode,
        OtherModel,
        OldActivity,
        NewActivity,
        LargeUpdate,
        LargeMenu,
        Slow,
        Adopt,
    ] {
        for guarded in [true, false] {
            eprintln!("{case:?}, guarded {guarded}");
            let mut agent = before_clear(guarded);
            // While the candidate opens, the old conversation can
            // still be in the very mode that a stale menu repeats.
            let old_mode = match case {
                OldMode(mode) => Some(mode),
                EarlyUpdate(_) | Stale(_) | AfterModel(_) | DuringRepeat(_) => Some("accept-edits"),
                _ => None,
            };
            if let Some(mode) = old_mode {
                report(&mut agent, Some("s1"), menu(mode, "pro", "high"));
                live_change(&mut agent, PermissionTarget::RestoreOnClear).unwrap();
            } else {
                agent.input(DirectAgentInput::NewConversation).unwrap();
            }
            agent.expect_request("session/new");
            agent.input(prompt("held")).unwrap();
            assert_eq!(agent.driver.queued_prompts().len(), 1);
            assert_eq!(agent.driver.next_deadline_ms(), None);
            intermission(&mut agent, case);
            let opening = if matches!(case, Ordinary | OldMode(_) | RefusedAuto { .. }) {
                "default"
            } else {
                "accept-edits"
            };
            let options = if case == LargeMenu {
                large_menu()
            } else {
                menu(opening, "flash", "low")
            };
            agent.answer(
                "session/new",
                json!({"sessionId":"s2","configOptions":options}),
            );
            let stale = || menu("accept-edits", "pro", "high");
            let mut confirmed = opening;
            if guarded {
                waiting(&mut agent, "mode", "auto");
                intermission(&mut agent, case);
                if let RefusedAuto { adopt } = case {
                    report(&mut agent, Some("s2"), stale());
                    if adopt {
                        adopt_driver(&mut agent);
                    }
                    agent.fail(SET, "auto is unavailable");
                } else {
                    if let EarlyUpdate(session) = case {
                        report(&mut agent, session, stale());
                    }
                    confirm_auto(&mut agent);
                    confirmed = "auto";
                }
            }
            let model = waiting(&mut agent, "model", "pro");
            intermission(&mut agent, case);
            match case {
                Stale(session) | DuringRepeat(session) => report(&mut agent, session, stale()),
                EarlyUpdate(session) if !guarded => report(&mut agent, session, stale()),
                MissingMode => report(&mut agent, Some("s2"), config()),
                Adopt | OtherModel | OtherAskingMode => {
                    agent.line(update_in("s2", mode_update(opening)))
                }
                OldActivity => old_activity(&mut agent),
                NewActivity => candidate_activity(&mut agent),
                LargeUpdate => large_update(&mut agent),
                _ => {}
            }
            let model_mode = if case == ModelChangesMode {
                opening
            } else {
                confirmed
            };
            reply(
                &mut agent,
                &model,
                json!({"configOptions":menu(model_mode,"pro","low")}),
            );
            waiting(&mut agent, "thinking", "high");
            intermission(&mut agent, case);
            if let AfterModel(session) = case {
                report(&mut agent, session, stale());
            }
            agent.answer(SET, json!({"configOptions":menu(confirmed,"pro","high")}));
            let doubt = matches!(
                case,
                Stale(_)
                    | DuringRepeat(_)
                    | AfterModel(_)
                    | MissingMode
                    | ModelChangesMode
                    | RefusedAuto { .. }
                    | OtherModel
                    | OtherAskingMode
                    | Adopt
            );
            let mut kept = "pro";
            if guarded && doubt {
                waiting(&mut agent, "mode", confirmed);
                intermission(&mut agent, case);
                if let DuringRepeat(session) = case {
                    report(&mut agent, session, stale());
                }
                if case == OtherAskingMode {
                    confirmed = "default";
                }
                if case == OtherModel {
                    kept = "flash";
                }
                agent.answer(SET, json!({"configOptions":menu(confirmed,kept,"high")}));
            }
            let view = agent.driver.view();
            assert_eq!(view.conversation.as_deref(), Some("s2"));
            assert_eq!(view.meta.current_mode.as_deref(), Some(confirmed));
            if guarded {
                assert!(matches!(confirmed, "auto" | "default"));
            }
            assert_eq!(view.meta.context, None);
            assert_eq!(view.meta.config_options[0].current, kept);
            assert_eq!(view.meta.config_options[1].current, "high");
            assert_eq!(
                agent.driver.settled_config_overrides(),
                pair(Some(kept), Some("high"))
            );
            assert_eq!(agent.fresh_transcripts, 1);
            assert_eq!(agent.driver.pending_change(&agent.plan), None);
            assert_eq!(conversation_prompts(&agent), [("s2".into(), "held".into())]);
            let methods: Vec<_> = methods_from_new(&agent, 1)
                .into_iter()
                .filter(|m| m != "<reply>")
                .collect();
            let mut expected = vec!["session/new"];
            if guarded {
                expected.push(SET);
            }
            expected.extend([SET, SET]);
            if guarded && doubt {
                expected.push(SET);
            }
            expected.push("session/prompt");
            assert_eq!(methods, expected);
            if old_mode.is_some() {
                let restored = if guarded {
                    "Permissions returned to Auto"
                } else {
                    "Skip permissions stays on"
                };
                assert!(
                    agent
                        .notices()
                        .iter()
                        .any(|(_, text)| text.contains(restored)),
                    "{:?}",
                    agent.notices()
                );
            }
            if guarded && case == OtherAskingMode {
                assert!(warnings(&agent).iter().any(|s| s.contains("Default")));
            }
            if guarded && case == OtherModel {
                assert!(warnings(&agent).iter().any(|s| s.contains("Flash")));
            }
            if case == NewActivity {
                check_first_turn(&mut agent);
            }
            if case == LargeUpdate {
                assert!(!unseen_call_held_or_refused(
                    &mut agent,
                    "lost",
                    IGNORED_MESSAGE
                ));
            }
        }
    }
}

/// Replace the driver at a request boundary without losing the fake
/// peer's actual message history.
fn adopt_driver(agent: &mut Agent) {
    agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).unwrap();
}

/// Advance the fake clock an hour per reply, or replace the supervisor
/// while the agent is silent. Neither may settle the outstanding request.
fn intermission(agent: &mut Agent, case: Case) {
    match case {
        Case::Slow => agent.now += 3_600_000,
        Case::Adopt => adopt_driver(agent),
        _ => return,
    }
    assert_eq!(agent.driver.next_deadline_ms(), None);
    assert!(conversation_prompts(agent).is_empty());
}

/// The old conversation is live until the switch. In particular a new
/// menu there must not redirect the settings already being carried.
fn old_activity(agent: &mut Agent) {
    agent.update(started("old", "in_progress"));
    assert_eq!(tool_events(&agent.events).len(), 1);
    report(agent, Some("s1"), menu("plan", "flash", "low"));
    assert_eq!(
        agent.driver.view().meta.current_mode.as_deref(),
        Some("plan")
    );
    agent.update(json!({"sessionUpdate":"usage_update","used":7,"size":10}));
    assert_eq!(agent.driver.view().meta.context, ContextUsage::new(7, 10));
    agent.line(ask("old", json!({"toolCallId":"old"})));
    assert!(answered_cancelled(agent, "old"));
    assert!(!warnings(agent).is_empty());
}

/// Early work must neither appear over the old transcript nor drop a
/// healthy clear. Even repeated requests leave just one warning per
/// kind, for the new transcript alone.
fn candidate_activity(agent: &mut Agent) {
    let from = agent.events.len();
    agent.line(update_in("s2", started("early", "in_progress")));
    agent.line(update_in(
        "s2",
        json!({"sessionUpdate":"tool_call_update","toolCallId":"early","status":"completed"}),
    ));
    agent.line(update_in("s2",json!({"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"early reply"}})));
    agent.line(update_in("s2",json!({"sessionUpdate":"available_commands_update","availableCommands":[{"name":"review"}]})));
    for id in ["a", "b"] {
        let mut request = ask(id, json!({"toolCallId":"early"}));
        request["params"]["sessionId"] = json!("s2");
        agent.line(request);
        assert!(answered_cancelled(agent, id));
        let mut form = questions::note_form(json!(format!("form-{id}")));
        form["params"]["sessionId"] = json!("s2");
        agent.line(form);
        let answer = agent.sent.last().unwrap();
        assert_eq!(answer["id"], format!("form-{id}"));
        assert_eq!(answer["result"]["action"], "cancel");
    }
    assert_eq!(agent.driver.open_work().waiting, 0);
    assert!(agent.driver.view().meta.commands.is_empty());
    assert!(agent.events[from..].is_empty());
}

/// The discarded tool messages may have held details of a request.
/// Only the first turn needs a fresh start before offering Allow.
fn check_first_turn(agent: &mut Agent) {
    let turn = agent.expect_request("session/prompt");
    assert_eq!(agent.driver.view().meta.commands.len(), 1);
    assert_eq!(warnings(agent).len(), 2, "{:?}", warnings(agent));
    assert_eq!(
        warnings(agent)[0],
        "Farhelm refused a permission request while the new conversation was being set up."
    );
    assert!(
        !warnings(agent)
            .iter()
            .any(|w| w.contains("What should I use?"))
    );
    agent.events.clear();
    assert!(!unseen_call_held_or_refused(
        agent,
        "first",
        "after tool activity during the new conversation's setup, so Farhelm cannot tell \
         exactly what the request would allow"
    ));
    assert!(!warnings(agent).iter().any(|w| w.contains("/clear")));
    agent.line(update_in("s2", started("fresh", "in_progress")));
    let mut ask = ask("shown", json!({"toolCallId":"fresh"}));
    ask["params"]["sessionId"] = json!("s2");
    agent.line(ask);
    let request = agent.driver.view().pending_permissions.pop().unwrap();
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: request.request_id,
            option_id: "o0".into(),
        })
        .unwrap();
    assert_eq!(
        agent.sent.last().unwrap()["result"]["outcome"]["optionId"],
        "allow"
    );
    reply(agent, &turn, json!({"stopReason":"end_turn"}));
    agent.input(prompt("next")).unwrap();
    assert!(unseen_call_can_be_asked_about(agent, "second"));
}

// ---- Interrupting setup ----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Opening,
    Mode,
    Model,
    Effort,
    Repeat,
}

/// The response to the request outstanding at a particular stage, or
/// the interruption that takes its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    Refusal,
    BadId,
    NoAskingChoice,
    Gap { unsent: bool, dropped: bool },
    Stop,
    Closed,
    Bare,
    NotAsking,
    UpdateOnly,
    RepeatError { adopt: bool },
    Unnamed,
    ModelReply,
    TooLarge,
    Unreadable,
}

/// Every failed clear leaves the old conversation open. It gets the
/// queued prompt unless the agent has stopped reading, in which case
/// the warning must explain why no more prompts will reach it. Check
/// the prompt's destination because the view alone would miss an early
/// dispatch. A gap independently costs the old run its live evidence.
#[test]
fn a_dropped_clear_keeps_the_old_conversation() {
    use Failure::*;
    use Stage::*;
    let mut cases = vec![
        (false, Opening, Refusal),
        (false, Opening, BadId),
        (true, Opening, NoAskingChoice),
        (true, Opening, Stop),
        (true, Mode, Stop),
        (true, Model, Stop),
        (true, Effort, Stop),
        (true, Model, Closed),
        (true, Mode, Refusal),
        (true, Mode, Bare),
        (true, Mode, NotAsking),
        (true, Mode, UpdateOnly),
        (true, Repeat, RepeatError { adopt: false }),
        (true, Repeat, RepeatError { adopt: true }),
        (true, Repeat, Unnamed),
        (true, Repeat, ModelReply),
        (false, Model, TooLarge),
        (true, Mode, TooLarge),
        (true, Model, Unreadable),
    ];
    for (guarded, stage) in [
        (true, Opening),
        (true, Mode),
        (true, Model),
        (true, Effort),
        (false, Opening),
        (false, Model),
    ] {
        for unsent in [true, false] {
            for dropped in [true, false] {
                cases.push((guarded, stage, Gap { unsent, dropped }));
            }
        }
    }
    for (guarded, stage, failure) in cases {
        eprintln!("guarded {guarded}, {stage:?}, {failure:?}");
        let mut agent = before_clear(guarded);
        agent.update(
            json!({"sessionUpdate":"plan","entries":[{"content":"old","status":"pending"}]}),
        );
        let old = agent.driver.view();
        assert_eq!(old.plan.len(), 1);
        agent.input(DirectAgentInput::NewConversation).unwrap();
        let id = agent.expect_request("session/new").as_u64().unwrap();
        agent.input(prompt("held")).unwrap();
        if stage != Opening {
            let options = if failure == TooLarge {
                large_menu()
            } else {
                menu("yolo", "flash", "low")
            };
            agent.answer(
                "session/new",
                json!({"sessionId":"s2","configOptions":options}),
            );
            if guarded {
                waiting(&mut agent, "mode", "auto");
                if stage != Mode {
                    confirm_auto(&mut agent);
                }
            }
            if stage != Mode {
                waiting(&mut agent, "model", "pro");
            }
            if matches!(stage, Effort | Repeat) {
                if matches!(failure, RepeatError { .. } | Unnamed) {
                    let session = (failure != Unnamed).then_some("s2");
                    report(&mut agent, session, menu("yolo", "pro", "high"));
                }
                let mode = if failure == ModelReply {
                    "accept-edits"
                } else {
                    "auto"
                };
                agent.answer(SET, json!({"configOptions":menu(mode,"pro","low")}));
                waiting(&mut agent, "thinking", "high");
                if stage == Repeat {
                    agent.answer(SET, json!({}));
                    waiting(&mut agent, "mode", "auto");
                }
            }
            agent.line(update_in(
                "s2",
                json!({"sessionUpdate":"usage_update","used":9,"size":10}),
            ));
            agent.line(update_in("s2",json!({"sessionUpdate":"available_commands_update","availableCommands":[{"name":"private"}]})));
        }
        assert_eq!(agent.driver.queued_prompts().len(), 1);
        assert_eq!(agent.driver.view().conversation, old.conversation);
        assert_eq!(agent.driver.view().meta.context, old.meta.context);
        assert!(agent.driver.view().meta.commands.is_empty());
        assert!(prompts_sent(&agent).is_empty());
        assert!(warnings(&agent).is_empty());
        let method = if stage == Opening { "session/new" } else { SET };
        let step = agent.expect_request(method);
        match failure {
            BadId => agent.answer(method, json!({"sessionId":"s1"})),
            NoAskingChoice => agent.answer(
                method,
                json!({"sessionId":"s2","configOptions":[unrestricted_only()]}),
            ),
            Refusal => agent.fail(method, "unavailable"),
            Bare | Unnamed => agent.answer(SET, json!({})),
            NotAsking | ModelReply => {
                agent.answer(SET, json!({"configOptions":[mode_option("accept-edits")]}))
            }
            UpdateOnly => {
                agent.line(update_in("s2", mode_update("auto")));
                agent.fail(SET, "refused");
            }
            RepeatError { adopt } => {
                if adopt {
                    adopt_driver(&mut agent);
                }
                agent.fail(SET, "refused");
            }
            Gap { unsent, dropped } => {
                let pending = [*agent.kinds.last().unwrap()];
                let unsent = if unsent { &pending[..] } else { &[] };
                let mut out = agent.live_step();
                if dropped {
                    agent.driver.on_dropped(
                        br#"{"jsonrpc":"2.0","id":7,"result":{"#,
                        unsent,
                        &agent.plan,
                        agent.now,
                        &mut out,
                    );
                } else {
                    agent
                        .driver
                        .on_gap(unsent, &agent.plan, agent.now, &mut out);
                }
                agent.take(out);
            }
            Stop => agent
                .input(DirectAgentInput::Stop {
                    target: StopTarget::Pending { id },
                })
                .unwrap(),
            Closed => {
                let mut out = agent.live_step();
                agent
                    .driver
                    .on_undelivered(OutboundKind::ClearSetup, &agent.plan, &mut out);
                assert_eq!(out.dropped_prompts.len(), 1);
                assert_eq!(out.dropped_prompts[0].0.text, "held");
                agent.take(out);
            }
            TooLarge => report(&mut agent, Some("s2"), large_menu()),
            Unreadable => {
                let mut saved = agent.driver.save();
                let options = &mut saved["clear"]["candidate"]["settings"]["config_options"];
                assert!(options.is_array());
                *options = json!(false);
                agent.driver = AcpDriver::restore(&ADAPTER, saved).unwrap();
                assert!(agent.driver.next_deadline_ms().unwrap() <= agent.now);
                agent.answer(SET, json!({"configOptions":menu("auto","pro","high")}));
                assert!(prompts_sent(&agent).is_empty());
                assert_eq!(agent.driver.state.phase, Phase::Clearing);
                adopt_driver(&mut agent);
                let mut out = agent.live_step();
                agent.driver.on_deadline(agent.now, &mut out);
                agent.take(out);
                assert_eq!(agent.driver.next_deadline_ms(), None);
            }
        }
        let view = agent.driver.view();
        assert_eq!(agent.driver.state.phase, Phase::Ready);
        assert_eq!(agent.driver.pending_change(&agent.plan), None);
        assert!(agent.driver.queued_prompts().is_empty());
        assert_eq!(agent.fresh_transcripts, 0);
        assert!(errors(&agent).is_empty());
        assert_eq!(view.conversation, old.conversation);
        assert_eq!(view.plan, old.plan);
        assert_eq!(view.meta.commands, old.meta.commands);
        assert_eq!(view.meta.config_options, old.meta.config_options);
        assert_eq!(
            agent.driver.settled_config_overrides(),
            pair(Some("pro"), Some("high"))
        );
        let offer = agent.driver.permission_offer(&agent.plan).unwrap();
        assert_eq!(offer.summary.observed_unrestricted, failure == Unnamed);
        assert_eq!(view.yolo_latched, failure == Unnamed);
        assert!(!offer.summary.possible_bypass);
        if matches!(failure, Gap { .. }) {
            assert!(view.meta.context.is_none());
            assert!(offer.current.is_none());
            assert_eq!(agent.driver.state.tool_state_lost, Some(ToolStateLoss::Gap));
        } else {
            assert_eq!(view.meta.context, old.meta.context);
            if failure == Unnamed {
                assert_eq!(offer.current.as_deref(), Some("yolo"));
            } else {
                assert_eq!(view.meta, old.meta);
            }
        }
        let notices = warnings(&agent);
        let drops: Vec<_> = notices
            .iter()
            .filter(|s| s.starts_with("The conversation was not cleared:"))
            .collect();
        assert_eq!(drops.len(), 1, "{notices:?}");
        if failure == Closed {
            assert_eq!(
                drops[0],
                "The conversation was not cleared: the agent stopped reading its input. \
                 This conversation stays open, but the agent can't take more prompts."
            );
        } else {
            assert!(drops[0].ends_with("This conversation continues."));
        }
        let reason = match failure {
            Gap { .. } => "lost",
            Closed => "stopped reading",
            Stop => "stopped waiting",
            TooLarge => "too large",
            Unreadable => "saved settings",
            BadId => "already had",
            Refusal if stage == Opening => "unavailable",
            _ => "Guarded",
        };
        assert!(drops[0].contains(reason), "{notices:?}");
        let saved = agent.driver.save();
        let sent = agent.sent.len();
        reply(
            &mut agent,
            &step,
            json!({"sessionId":"s2","configOptions":menu("auto","pro","high")}),
        );
        assert_eq!(agent.driver.save(), saved);
        assert_eq!(agent.sent.len(), sent);
        if failure == Closed {
            assert!(prompts_sent(&agent).is_empty());
        } else {
            assert_eq!(conversation_prompts(&agent), [("s1".into(), "held".into())]);
        }
    }
}

// ---- Permission evidence ---------------------------------------------------------

/// Keep observation distinct from a switch and from an unanswered
/// request. Neither type of report about a dropped candidate belongs
/// in the run's warning history.
#[test]
fn only_a_switch_publishes_the_candidates_unrestricted_modes() {
    for guarded in [true, false] {
        for switched in [true, false] {
            for commit in [true, false] {
                let mut agent = before_clear(guarded);
                agent.input(DirectAgentInput::NewConversation).unwrap();
                let id = agent.expect_request("session/new").as_u64().unwrap();
                let mode = if switched { "accept-edits" } else { "yolo" };
                agent.answer(
                    "session/new",
                    json!({"sessionId":"s2","configOptions":menu(mode,"flash","low")}),
                );
                report(&mut agent, Some("s2"), menu("yolo", "flash", "low"));
                adopt_driver(&mut agent);
                let prior = agent.driver.permission_offer(&agent.plan).unwrap().summary;
                assert!(!prior.observed_unrestricted && !prior.possible_bypass);
                assert!(!agent.driver.view().yolo_latched);
                if commit {
                    if guarded {
                        confirm_auto(&mut agent);
                    }
                    waiting(&mut agent, "model", "pro");
                    agent.answer(SET, json!({}));
                    waiting(&mut agent, "thinking", "high");
                    agent.answer(SET, json!({}));
                } else {
                    agent
                        .input(DirectAgentInput::Stop {
                            target: StopTarget::Pending { id },
                        })
                        .unwrap();
                }
                let view = agent.driver.view();
                assert_eq!(
                    view.conversation.as_deref(),
                    Some(if commit { "s2" } else { "s1" })
                );
                let summary = agent.driver.permission_offer(&agent.plan).unwrap().summary;
                assert_eq!(summary.observed_unrestricted, commit);
                assert_eq!(view.yolo_latched, commit && switched);
                assert!(!summary.possible_bypass);
            }
        }
    }
}

/// The old run both reported unrestricted use and left a later switch
/// unconfirmed. Returning to Auto cannot erase either warning.
#[test]
fn a_clear_keeps_both_bypass_warnings() {
    let mut agent = idle(LaunchPlan {
        guarded: true,
        ..plan()
    });
    agent.update(mode_update("yolo"));
    agent.update(mode_update("auto"));
    live_change(&mut agent, PermissionTarget::Choose("yolo".into())).unwrap();
    agent.answer(SET, json!({}));
    agent.update(mode_update("auto"));
    for session in ["s1", "s2"] {
        if session == "s2" {
            agent.input(DirectAgentInput::NewConversation).unwrap();
            agent.answer(
                "session/new",
                json!({"sessionId":"s2","configOptions":[mode_option("auto")]}),
            );
        }
        assert_eq!(agent.driver.view().conversation.as_deref(), Some(session));
        let summary = agent.driver.permission_offer(&agent.plan).unwrap().summary;
        assert!(summary.observed_unrestricted && summary.possible_bypass);
        assert!(agent.driver.view().yolo_latched);
    }
}

/// The user authorized restoration only on a successful clear. After a
/// refusal they need to see the old mode and be offered restoration again.
#[test]
fn a_refusal_keeps_the_old_mode_and_its_offer() {
    let mut agent = idle(LaunchPlan {
        guarded: true,
        ..plan()
    });
    live_change(&mut agent, PermissionTarget::Choose("yolo".into())).unwrap();
    agent.answer(SET, json!({"configOptions":[mode_option("yolo")]}));
    let before = agent.driver.permission_offer(&agent.plan).unwrap();
    assert!(before.can_restore() && before.summary.observed_unrestricted);
    assert_eq!(before.current.as_deref(), Some("yolo"));
    live_change(&mut agent, PermissionTarget::RestoreOnClear).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":[mode_option("plan")]}),
    );
    agent.fail(SET, "not now");
    assert_eq!(agent.driver.permission_offer(&agent.plan).unwrap(), before);
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s1"));
}

/// The agent can repeat its opening state before applying the requested
/// change. This cannot discredit a confirmation that has yet to arrive.
#[test]
fn a_repeated_opening_mode_needs_only_the_first_confirmation() {
    let mut agent = idle(LaunchPlan {
        guarded: true,
        ..plan()
    });
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":[mode_option("accept-edits")]}),
    );
    waiting(&mut agent, "mode", "auto");
    agent.line(update_in("s2", mode_update("accept-edits")));
    confirm_auto(&mut agent);
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
    assert_eq!(methods_from_new(&agent, 1), ["session/new", SET]);
}

/// Default is itself an asking mode. A definite refusal of Auto
/// leaves the opening reply standing, so it cannot cost the user a clear.
#[test]
fn a_refused_auto_keeps_the_confirmed_default() {
    let mut agent = idle(LaunchPlan {
        guarded: true,
        ..plan()
    });
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":menu("default","flash","low")}),
    );
    waiting(&mut agent, "mode", "auto");
    agent.fail(SET, "not available");
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
    assert_eq!(
        agent.driver.view().meta.current_mode.as_deref(),
        Some("default")
    );
}

/// Without an opening menu the old choices suffice to ask for Auto.
/// The reply, even after adoption, supplies the new conversation's proof.
#[test]
fn a_mode_reply_can_guard_a_conversation_opened_without_settings() {
    let mut agent = idle(LaunchPlan {
        guarded: true,
        ..plan()
    });
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer("session/new", json!({"sessionId":"s2"}));
    waiting(&mut agent, "mode", "auto");
    adopt_driver(&mut agent);
    confirm_auto(&mut agent);
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
    assert_eq!(
        agent.driver.view().meta.current_mode.as_deref(),
        Some("auto")
    );
}

/// An unaddressed request may refer to the old conversation. Cancel
/// it there without stopping setup or leaving a warning in the new one.
#[test]
fn an_unaddressed_request_cannot_hold_a_clear() {
    let mut agent = idle(LaunchPlan {
        guarded: true,
        ..plan()
    });
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":[mode_option("plan")]}),
    );
    let mode = waiting(&mut agent, "mode", "auto");
    let mut request = ask("unnamed", json!({"title":"read"}));
    request["params"]
        .as_object_mut()
        .unwrap()
        .remove("sessionId");
    agent.line(request);
    assert!(answered_cancelled(&agent, "unnamed"));
    assert_eq!(warnings(&agent).len(), 1);
    agent.events.clear();
    reply(
        &mut agent,
        &mode,
        json!({"configOptions":menu("auto","flash","low")}),
    );
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
    assert!(warnings(&agent).is_empty());
}

// ---- Reports beside the replies -------------------------------------------------

/// Force one last permission check after confirmation of Pro and High.
/// Its reply may change the menu again, so keep the earlier listing
/// under the test's control for comparison and warning labels.
fn awaiting_repeat(confirmed: Value, adopt: bool) -> Agent {
    let mut agent = before_clear(true);
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":menu("plan","flash","low")}),
    );
    confirm_auto(&mut agent);
    waiting(&mut agent, "model", "pro");
    agent.line(update_in("s2", mode_update("plan")));
    agent.answer(SET, json!({"configOptions":menu("auto","pro","low")}));
    waiting(&mut agent, "thinking", "high");
    agent.answer(SET, json!({"configOptions":confirmed}));
    waiting(&mut agent, "mode", "auto");
    if adopt {
        adopt_driver(&mut agent);
    }
    agent
}

/// Put Pro just beyond a full group of choices, and optionally its
/// control just beyond a full menu. The small labels keep this well
/// below the separate byte limit for candidate settings.
fn menu_with_late_model(id: &str, current: Option<&str>, late_control: bool) -> Value {
    let pair = config_at("flash", "high");
    let mut model = pair[0].clone();
    model["id"] = json!(id);
    if let Some(current) = current {
        model["currentValue"] = json!(current);
    } else {
        model.as_object_mut().unwrap().remove("currentValue");
    }
    let mut first = vec![pair[0]["options"][0].clone()];
    first.extend((1..MAX_KEPT_LIST).map(|i| json!({"value":format!("choice-{i}")})));
    model["options"] = json!([
        {"group":"first","options":first},
        {"group":"last","options":[pair[0]["options"][1]]}
    ]);
    assert_eq!(model["options"][0]["options"].as_array().unwrap().len(), 64);
    assert_eq!(model["options"][1]["options"][0]["value"], "pro");
    let mut options = vec![pair[1].clone()];
    if late_control {
        options.extend((1..MAX_KEPT_LIST).map(|i| {
            json!({
                "id":format!("other-{i}"),"currentValue":"x","options":[{"value":"x"}]
            })
        }));
    }
    options.push(model);
    options.push(mode_option("auto"));
    assert_eq!(options[0]["currentValue"], "high");
    assert_eq!(options[if late_control { 64 } else { 1 }]["id"], id);
    Value::Array(options)
}

/// Check both sides of the menu bound. The driver must still know
/// the model the agent kept, without growing the menu sent to viewers.
fn check_late_model(agent: &Agent, id: &str, kept: &str) {
    let view = agent.driver.view();
    assert_eq!(view.conversation.as_deref(), Some("s2"));
    let options = &view.meta.config_options;
    assert!(options.len() <= MAX_KEPT_LIST);
    assert_eq!(options[0].category, ConfigCategory::Effort);
    assert_eq!(options[0].current, "high");
    let model = options.last().unwrap();
    assert_eq!(model.category, ConfigCategory::Model);
    assert_eq!(model.id, id);
    assert_eq!(model.current, kept);
    assert!(model.choices.len() <= MAX_KEPT_LIST);
    assert_eq!(
        agent.driver.settled_config_overrides(),
        pair(Some(kept), Some("high"))
    );
    if kept == "flash" {
        assert_eq!(
            warnings(agent),
            ["The new conversation didn't use model Pro. It reports Flash."]
        );
    } else {
        assert!(warnings(agent).is_empty(), "{:?}", warnings(agent));
    }
}

/// Opening must find the carried model in the full offer. In particular
/// an adoption after the request must preserve enough of the menu for a
/// bare success to confirm that model and leave effort to its own reply.
#[test]
fn a_clear_carries_a_model_past_the_menu_and_choice_limits() {
    for late_control in [false, true] {
        let mut agent = before_clear(false);
        agent.input(DirectAgentInput::NewConversation).unwrap();
        let options = menu_with_late_model("model", Some("flash"), late_control);
        agent.answer(
            "session/new",
            json!({"sessionId":"s2","configOptions":options}),
        );
        waiting(&mut agent, "model", "pro");
        adopt_driver(&mut agent);
        agent.answer(SET, json!({}));
        waiting(&mut agent, "thinking", "high");
        agent.answer(SET, json!({}));
        check_late_model(&agent, "model", "pro");
    }
}

/// A listing must distinguish a refusal from a confirmation, even when
/// the only confirmation is an offer beyond the first group. A repeated
/// mode reply can also rename the model control. In either case a real
/// refusal still has to name and save the reported alternative.
#[test]
fn a_model_beyond_the_menu_limit_can_be_confirmed_or_refused() {
    for repeat in [false, true] {
        for current in [Some("pro"), Some("flash"), None] {
            for late_control in [false, true] {
                let id = if repeat { "new-model" } else { "model" };
                let mut agent = if repeat {
                    awaiting_repeat(menu("auto", "pro", "high"), true)
                } else {
                    let mut agent = before_clear(false);
                    agent.input(DirectAgentInput::NewConversation).unwrap();
                    agent.answer("session/new", json!({"sessionId":"s2"}));
                    waiting(&mut agent, "model", "pro");
                    adopt_driver(&mut agent);
                    agent
                };
                let options = menu_with_late_model(id, current, late_control);
                agent.answer(SET, json!({"configOptions":options}));
                if repeat {
                    assert_eq!(
                        agent.driver.view().meta.current_mode.as_deref(),
                        Some("auto")
                    );
                }
                check_late_model(&agent, id, current.unwrap_or("pro"));
            }
        }
    }
}

/// Two controls for the same setting, but only the second states a
/// value. On opening the other setting can push that value out of a
/// full menu. Before a repeat the value is already past the prefix.
fn multiple_controls(setting: Carried, full: bool, before_repeat: bool) -> Value {
    let pair = config_at("pro", "high");
    let (category, id, other) = match setting {
        Carried::Model => ("model", "model", pair[1].clone()),
        Carried::Effort => ("thought_level", "thinking", pair[0].clone()),
    };
    let (current, label) = match (setting, before_repeat) {
        (Carried::Model, false) => ("flash", "Flash"),
        (Carried::Model, true) => ("pro", "Pro"),
        (Carried::Effort, false) => ("low", "Low"),
        (Carried::Effort, true) => ("high", "High"),
    };
    let mut options = vec![json!({
        "id":"unstated", "category":category, "options":[{"value":"lite","name":"Lite"}]
    })];
    if full {
        options.extend((0..62).map(|i| {
            json!({
                "id":format!("extra-{i}"),"currentValue":"x","options":[{"value":"x"}]
            })
        }));
    }
    options.push(json!({
        "id":id, "category":category, "currentValue":current,
        "options":[{"value":current,"name":label}]
    }));
    if before_repeat {
        options.insert(1, other);
    } else {
        options.push(other);
    }
    if full {
        assert_eq!(
            options[if before_repeat { 64 } else { 63 }]["currentValue"],
            current
        );
    }
    options.push(mode_option("auto"));
    Value::Array(options)
}

/// The active values in the first view and the pair Restart sees must
/// agree. In particular an earlier offer alone must not hide either.
fn check_reported_pair(agent: &Agent, model: &str, effort: &str) {
    let view = agent.driver.view();
    assert_eq!(view.conversation.as_deref(), Some("s2"));
    let options = &view.meta.config_options;
    assert!(options.len() <= MAX_KEPT_LIST);
    assert!(!options.iter().any(|option| option.id == "unstated"));
    for (category, value) in [
        (ConfigCategory::Model, model),
        (ConfigCategory::Effort, effort),
    ] {
        let option = options.iter().find(|option| option.category == category);
        assert_eq!(
            option.map(|o| o.current.as_str()),
            Some(value),
            "{category:?}"
        );
    }
    assert_eq!(
        agent.driver.settled_config_overrides(),
        pair(Some(model), Some(effort))
    );
}

/// When a saved choice is unavailable, keep the fallback the agent
/// reported even if another setting would displace it from the prefix.
#[test]
fn an_unstated_control_cannot_displace_the_only_reported_fallback() {
    for (setting, model, effort, unavailable) in [
        (Carried::Model, "flash", "high", "model pro"),
        (Carried::Effort, "pro", "low", "effort high"),
    ] {
        for full in [false, true] {
            let mut agent = before_clear(false);
            agent.input(DirectAgentInput::NewConversation).unwrap();
            let options = multiple_controls(setting, full, false);
            agent.answer(
                "session/new",
                json!({"sessionId":"s2","configOptions":options}),
            );
            check_reported_pair(&agent, model, effort);
            let notices = warnings(&agent);
            assert_eq!(notices.len(), 1, "{notices:?}");
            assert!(notices[0].contains(unavailable), "{notices:?}");
        }
    }
}

/// A repeated mode request can change the only value the preceding
/// reply confirmed. An earlier unstated control on either side of the
/// comparison cannot erase that change or supply the warning's labels.
#[test]
fn a_repeat_compares_the_first_reported_model_and_effort() {
    for (setting, model, effort, warning) in [
        (
            Carried::Model,
            "flash",
            "high",
            "The new conversation didn't use model Pro. It reports Flash.",
        ),
        (
            Carried::Effort,
            "pro",
            "low",
            "The new conversation didn't use effort High. It reports Low.",
        ),
    ] {
        for full in [false, true] {
            for adopt in [false, true] {
                for options in [
                    menu("auto", model, effort),
                    multiple_controls(setting, full, false),
                    conflicting_controls(setting, true),
                ] {
                    let mut agent = awaiting_repeat(multiple_controls(setting, full, true), adopt);
                    agent.answer(SET, json!({"configOptions":options}));
                    check_reported_pair(&agent, model, effort);
                    assert_eq!(warnings(&agent), [warning]);
                }
            }
        }
    }
}

/// Fill the prefix with an offer but no active value for this setting.
/// The next two controls disagree. Only the first one's report will
/// show as active unless a request establishes a value ahead of it.
fn conflicting_controls(setting: Carried, first_offers: bool) -> Value {
    let mut options = multiple_controls(setting, true, false);
    let (wanted, label, active) = match setting {
        Carried::Model => ("pro", "Pro", "flash"),
        Carried::Effort => ("high", "High", "low"),
    };
    let choices = json!([{"value":wanted,"name":label}]);
    if first_offers {
        options[0]["id"] = json!("first");
        options[0]["options"] = choices.clone();
    }
    let late = json!({
        "id":"last","category":options[0]["category"],
        "currentValue":wanted,"options":choices
    });
    let entries = options.as_array_mut().unwrap();
    let other = entries.remove(64);
    entries.insert(1, other);
    entries.insert(65, late);
    assert!(options[0].get("currentValue").is_none());
    assert_eq!(options[64]["currentValue"], active);
    assert_eq!(options[65]["currentValue"], wanted);
    options
}

/// A later matching report cannot skip the request that makes the
/// carried choice active. Once the first control accepts, it takes
/// precedence over both reports, even after adoption.
#[test]
fn a_clear_sets_the_first_offer_despite_a_later_matching_report() {
    for (setting, wanted) in [(Carried::Model, "pro"), (Carried::Effort, "high")] {
        for adopt in [false, true] {
            let mut agent = before_clear(false);
            agent.input(DirectAgentInput::NewConversation).unwrap();
            let options = conflicting_controls(setting, true);
            assert_eq!(options[0]["options"][0]["value"], wanted);
            agent.answer(
                "session/new",
                json!({"sessionId":"s2","configOptions":options}),
            );
            waiting(&mut agent, "first", wanted);
            if adopt {
                adopt_driver(&mut agent);
            }
            agent.answer(SET, json!({}));
            if setting == Carried::Model {
                waiting(&mut agent, "thinking", "high");
                agent.answer(SET, json!({}));
            }
            check_reported_pair(&agent, "pro", "high");
            assert_eq!(agent.driver.view().meta.config_options[0].id, "first");
            assert!(warnings(&agent).is_empty(), "{:?}", warnings(&agent));
        }
    }
}

/// A successful effort request can replace the model menu too. The
/// opening confirmed Pro, so losing it is a fallback even though the
/// only request the driver sent after opening was for High.
#[test]
fn an_effort_reply_can_withdraw_the_confirmed_model() {
    for adopt in [false, true] {
        for (reports_flash, offers_pro) in [(true, false), (false, false), (false, true)] {
            let mut agent = before_clear(false);
            agent.input(DirectAgentInput::NewConversation).unwrap();
            let opening = conflicting_controls(Carried::Effort, true);
            assert_eq!(opening[1]["category"], "model");
            assert_eq!(opening[1]["currentValue"], "pro");
            agent.answer(
                "session/new",
                json!({"sessionId":"s2","configOptions":opening}),
            );
            waiting(&mut agent, "first", "high");
            if adopt {
                adopt_driver(&mut agent);
            }
            let mut options = config_at("flash", "high");
            options[1]["id"] = json!("first");
            if !offers_pro {
                assert_eq!(
                    options[0]["options"].as_array_mut().unwrap().pop().unwrap()["value"],
                    "pro"
                );
                assert_eq!(
                    options[0]["options"],
                    json!([{"value":"flash","name":"Flash"}])
                );
            }
            if !reports_flash {
                options[0].as_object_mut().unwrap().remove("currentValue");
            }
            agent.answer(SET, json!({"configOptions":options}));
            assert_eq!(methods_from_new(&agent, 1), ["session/new", SET]);
            if offers_pro {
                check_reported_pair(&agent, "pro", "high");
                assert!(warnings(&agent).is_empty(), "{:?}", warnings(&agent));
            } else if reports_flash {
                check_reported_pair(&agent, "flash", "high");
                assert_eq!(
                    warnings(&agent),
                    ["The new conversation didn't use model Pro. It reports Flash."]
                );
            } else {
                let view = agent.driver.view();
                assert_eq!(view.conversation.as_deref(), Some("s2"));
                assert_eq!(view.meta.config_options.len(), 1);
                assert_eq!(view.meta.config_options[0].id, "first");
                assert_eq!(view.meta.config_options[0].current, "high");
                assert_eq!(
                    agent.driver.settled_config_overrides(),
                    pair(None, Some("high"))
                );
                assert_eq!(
                    warnings(&agent),
                    ["The new conversation didn't use model Pro. It no longer offers that choice."]
                );
            }
        }
    }
}

/// Without an opening listing, the model menu is borrowed. Only a
/// successful request can establish Pro before the effort reply.
/// A display update and adoption must leave that distinction intact.
#[test]
fn an_effort_reply_compares_only_a_confirmed_model() {
    for accepted in [true, false] {
        let mut agent = before_clear(false);
        agent.input(DirectAgentInput::NewConversation).unwrap();
        agent.answer("session/new", json!({"sessionId":"s2"}));
        waiting(&mut agent, "model", "pro");
        if accepted {
            agent.answer(SET, json!({}));
        } else {
            agent.fail(SET, "model refused");
        }
        waiting(&mut agent, "thinking", "high");
        let displayed = if accepted { "flash" } else { "pro" };
        report(&mut agent, Some("s2"), config_at(displayed, "low"));
        adopt_driver(&mut agent);
        agent.answer(SET, json!({"configOptions":config_at("flash","high")}));
        check_reported_pair(&agent, "flash", "high");
        let notices = warnings(&agent);
        assert_eq!(notices.len(), 1, "{notices:?}");
        if accepted {
            assert_eq!(
                notices[0],
                "The new conversation didn't use model Pro. It reports Flash."
            );
        } else {
            assert!(notices[0].contains("model refused"), "{notices:?}");
        }
    }
}

/// If the old conversation had no model to carry, a change to the
/// agent's own default cannot reject a user choice or create one.
#[test]
fn an_effort_reply_can_change_an_uncarried_default() {
    let mut agent = idle(plan());
    report(
        &mut agent,
        Some("s1"),
        json!([config()[1], mode_option("default")]),
    );
    let old = agent.driver.view().meta.config_options;
    assert_eq!(old.len(), 1);
    assert_eq!(old[0].category, ConfigCategory::Effort);
    assert_eq!(agent.driver.settled_config_overrides(), None);
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":config_at("pro","high")}),
    );
    waiting(&mut agent, "thinking", "low");
    adopt_driver(&mut agent);
    agent.answer(SET, json!({"configOptions":config()}));
    let view = agent.driver.view();
    assert_eq!(view.conversation.as_deref(), Some("s2"));
    assert_eq!(view.meta.config_options[0].current, "flash");
    assert_eq!(view.meta.config_options[1].current, "low");
    assert_eq!(agent.driver.settled_config_overrides(), None);
    assert!(warnings(&agent).is_empty(), "{:?}", warnings(&agent));
}

/// A single effort reply can change the model and put permissions in
/// doubt. The warning must wait for the repeat and survive adoption.
#[test]
fn an_effort_fallback_cannot_settle_a_mode_in_doubt() {
    let mut agent = before_clear(true);
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":menu("auto","pro","low")}),
    );
    waiting(&mut agent, "thinking", "high");
    agent.answer(SET, json!({"configOptions":menu("plan","flash","high")}));
    waiting(&mut agent, "mode", "auto");
    assert!(warnings(&agent).is_empty());
    adopt_driver(&mut agent);
    agent.answer(SET, json!({"configOptions":menu("auto","flash","high")}));
    check_reported_pair(&agent, "flash", "high");
    assert_eq!(
        agent.driver.view().meta.current_mode.as_deref(),
        Some("auto")
    );
    assert_eq!(
        warnings(&agent),
        ["The new conversation didn't use model Pro. It reports Flash."]
    );
}

/// Accepting a choice only on a later control can still leave the
/// active setting unchanged. Warn about the actual fallback and save
/// it for Restart, even when both controls share an ID.
#[test]
fn a_later_acceptance_cannot_hide_the_active_setting() {
    for (setting, wanted, model, effort, warning) in [
        (
            Carried::Model,
            "pro",
            "flash",
            "high",
            "The new conversation didn't use model Pro. It reports Flash.",
        ),
        (
            Carried::Effort,
            "high",
            "pro",
            "low",
            "The new conversation didn't use effort High. It reports Low.",
        ),
    ] {
        for shared in [false, true] {
            for listing in [false, true] {
                let mut agent = before_clear(false);
                agent.input(DirectAgentInput::NewConversation).unwrap();
                let mut options = conflicting_controls(setting, false);
                if shared {
                    options[64]["id"] = json!("last");
                }
                agent.answer(
                    "session/new",
                    json!({"sessionId":"s2","configOptions":options}),
                );
                waiting(&mut agent, "last", wanted);
                adopt_driver(&mut agent);
                if listing {
                    agent.answer(SET, json!({"configOptions":options}));
                } else {
                    agent.answer(SET, json!({}));
                    if setting == Carried::Model {
                        waiting(&mut agent, "thinking", "high");
                        adopt_driver(&mut agent);
                        agent.answer(SET, json!({}));
                    }
                }
                check_reported_pair(&agent, model, effort);
                assert_eq!(warnings(&agent), [warning]);
            }
        }
    }
}

/// Repeating the same listing must not undo an earlier fallback.
/// Pro is still offered before the first stated value and reported
/// after it. Neither changes the active Flash nor warrants a second
/// warning when the agent confirms permissions.
#[test]
fn an_unchanged_repeat_keeps_the_active_fallback() {
    let mut agent = before_clear(true);
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":menu("plan","flash","low")}),
    );
    confirm_auto(&mut agent);
    waiting(&mut agent, "model", "pro");
    agent.answer(SET, json!({"configOptions":menu("auto","flash","low")}));
    waiting(&mut agent, "thinking", "high");
    agent.line(update_in("s2", mode_update("plan")));
    let options = conflicting_controls(Carried::Model, true);
    agent.answer(SET, json!({"configOptions":options}));
    waiting(&mut agent, "mode", "auto");
    assert!(warnings(&agent).is_empty());
    adopt_driver(&mut agent);
    agent.answer(SET, json!({"configOptions":options}));
    check_reported_pair(&agent, "flash", "high");
    assert_eq!(
        warnings(&agent),
        ["The new conversation didn't use model Pro. It reports Flash."]
    );
}

/// The same earlier confirmation picks which late choice to retain
/// when the final reply still offers Pro but leaves the value out.
#[test]
fn a_repeat_retains_a_late_offer_of_the_reported_model() {
    for extra_offer in [false, true] {
        let mut agent = awaiting_repeat(multiple_controls(Carried::Model, true, true), true);
        let mut options = menu_with_late_model("new-model", None, true);
        if extra_offer {
            // Neither model control states a value. Only the last one
            // still offers the previously confirmed choice.
            options[1] =
                json!({"id":"other-model","category":"model","options":[{"value":"lite"}]});
        }
        agent.answer(SET, json!({"configOptions":options}));
        check_late_model(&agent, "new-model", "pro");
    }
}

/// A mode reply can omit the current model and effort while still
/// offering both, even under new option IDs. The choice IDs survive
/// adoption and that rename. Taking the first choices would change
/// the pair Restart asks for and warn about a refusal that never came.
#[test]
fn a_repeated_mode_reply_can_leave_confirmed_choices_unstated() {
    for (model, effort, adopt) in [
        ("model", "thinking", false),
        ("new-model", "thinking", false),
        ("model", "new-effort", true),
        ("new-model", "new-effort", true),
    ] {
        let mut agent = awaiting_repeat(menu("auto", "pro", "high"), adopt);

        let mut options = menu("auto", "pro", "high");
        options[0]["id"] = json!(model);
        options[1]["id"] = json!(effort);
        assert_eq!(options[0]["options"][0]["value"], "flash");
        assert_eq!(options[1]["options"][0]["options"][0]["value"], "low");
        for (index, choice) in [(0, "pro"), (1, "high")] {
            assert_eq!(
                options[index]
                    .as_object_mut()
                    .unwrap()
                    .remove("currentValue"),
                Some(json!(choice))
            );
        }
        agent.answer(SET, json!({"configOptions":options}));
        let view = agent.driver.view();
        assert_eq!(view.conversation.as_deref(), Some("s2"));
        assert_eq!(view.meta.current_mode.as_deref(), Some("auto"));
        assert_eq!(view.meta.config_options[0].id, model);
        assert_eq!(view.meta.config_options[0].current, "pro");
        assert_eq!(view.meta.config_options[1].id, effort);
        assert_eq!(view.meta.config_options[1].current, "high");
        assert_eq!(
            agent.driver.settled_config_overrides(),
            pair(Some("pro"), Some("high"))
        );
        assert!(warnings(&agent).is_empty(), "{:?}", warnings(&agent));
    }
}

/// Reading the first matching ID can hide a real effort change or
/// invent one. Even the labels in the warning must come from the two
/// effort controls, since unrelated choices can have the same IDs.
#[test]
fn repeated_mode_reports_the_actual_effort_when_ids_collide() {
    let mut confirmed = menu("auto", "pro", "high");
    confirmed.as_array_mut().unwrap().insert(
        1,
        json!({
            "id":"thinking", "category":"other", "currentValue":"high",
            "options":[{"value":"high","name":"Other High"},{"value":"low","name":"Other Low"}]
        }),
    );
    assert_eq!(confirmed[1]["id"], confirmed[2]["id"]);
    assert_eq!(confirmed[1]["category"], "other");
    assert_eq!(confirmed[2]["category"], "thought_level");
    assert_eq!(confirmed[2]["currentValue"], "high");
    for adopt in [false, true] {
        let mut agent = awaiting_repeat(confirmed.clone(), adopt);
        let mut changed = confirmed.clone();
        changed[2]["currentValue"] = json!("low");
        changed[2]["options"] = json!([{"value":"low","name":"Low"}]);
        assert_eq!(changed[1]["currentValue"], "high");
        agent.answer(SET, json!({"configOptions":changed}));
        let view = agent.driver.view();
        assert_eq!(view.conversation.as_deref(), Some("s2"));
        assert_eq!(view.meta.current_mode.as_deref(), Some("auto"));
        let shown = &view.meta.config_options;
        assert_eq!(shown[0].current, "pro");
        assert_eq!(shown[1].category, ConfigCategory::Other);
        assert_eq!(shown[1].current, "high");
        assert_eq!(shown[2].category, ConfigCategory::Effort);
        assert_eq!(shown[2].current, "low");
        assert_eq!(
            warnings(&agent),
            ["The new conversation didn't use effort High. It reports Low."]
        );
        assert_eq!(
            agent.driver.settled_config_overrides(),
            pair(Some("pro"), Some("low"))
        );

        // Conversely, sharing the model ID must not make Pro look
        // like the effort reported in an otherwise unchanged menu.
        let mut agent = awaiting_repeat(menu("auto", "pro", "high"), adopt);
        let mut unchanged = menu("auto", "pro", "high");
        unchanged[1]["id"] = json!("model");
        assert_eq!(unchanged[0]["id"], unchanged[1]["id"]);
        assert_eq!(unchanged[0]["category"], "model");
        assert_eq!(unchanged[1]["category"], "thought_level");
        agent.answer(SET, json!({"configOptions":unchanged}));
        let view = agent.driver.view();
        assert_eq!(view.conversation.as_deref(), Some("s2"));
        assert_eq!(view.meta.current_mode.as_deref(), Some("auto"));
        assert_eq!(view.meta.config_options[0].current, "pro");
        assert_eq!(view.meta.config_options[1].current, "high");
        assert!(warnings(&agent).is_empty(), "{:?}", warnings(&agent));
        assert_eq!(
            agent.driver.settled_config_overrides(),
            pair(Some("pro"), Some("high"))
        );
    }
}

/// Even during setup an invalid form is a protocol error. The next
/// valid form is cancelled because the user can't see this conversation
/// yet. Adoption between the two must keep both explanations private
/// until the switch, without including any of the questions (R-FW5K0).
#[test]
fn candidate_forms_validate_before_cancellation() {
    let mut agent = before_clear(false);
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":menu("default","flash","low")}),
    );
    let model = waiting(&mut agent, "model", "pro");
    for (id, mode) in [(41, "url"), (42, "form"), (43, "url"), (44, "form")] {
        let mut request = questions::note_form(json!(id));
        request["params"]["sessionId"] = json!("s2");
        request["params"]["mode"] = json!(mode);
        let sent = agent.sent.len();
        agent.line(request);
        assert_eq!(agent.sent.len(), sent + 1);
        let answer = &agent.sent[sent];
        assert_eq!(answer["id"], id);
        assert_eq!(agent.kinds.last(), Some(&OutboundKind::Protocol));
        if mode == "url" {
            assert_eq!(answer["error"]["code"], -32602);
            assert!(answer.get("result").is_none());
            assert!(!answer.to_string().contains("What should I use?"));
        } else {
            assert_eq!(
                answer,
                &json!({"jsonrpc":"2.0","id":id,"result":{"action":"cancel"}})
            );
        }
        assert!(agent.driver.view().pending_questions.is_empty());
        assert_eq!(agent.driver.state.phase, Phase::Clearing);
        assert!(warnings(&agent).is_empty());
        adopt_driver(&mut agent);
    }
    reply(
        &mut agent,
        &model,
        json!({"configOptions":menu("default","pro","high")}),
    );
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
    assert_eq!(agent.fresh_transcripts, 1);
    assert_eq!(
        warnings(&agent),
        [
            "The agent asked for input in a way Farhelm doesn't support, so it was refused.",
            "The agent asked a question while the new conversation was being set up, so it was cancelled.",
        ]
    );
}

/// An unusable request ID cannot be echoed, even in a refusal. Its
/// warning is the only explanation the viewer gets. Keep it for the
/// candidate's transcript across adoption, once for either request kind.
#[test]
fn an_unusable_request_id_is_reported_once_in_the_new_conversation() {
    for forms in [[true, true], [false, false], [true, false]] {
        let mut agent = before_clear(false);
        agent.input(DirectAgentInput::NewConversation).unwrap();
        agent.answer(
            "session/new",
            json!({"sessionId":"s2","configOptions":menu("default","flash","low")}),
        );
        waiting(&mut agent, "model", "pro");
        let sent = agent.sent.len();
        for form in forms {
            let mut request = if form {
                questions::note_form(json!({"nested":1}))
            } else {
                ask(
                    &"x".repeat(DIRECT_AGENT_MAX_ID_BYTES + 1),
                    json!({"title":"read"}),
                )
            };
            request["params"]["sessionId"] = json!("s2");
            agent.line(request);
            assert_eq!(agent.sent.len(), sent);
            assert_eq!(agent.driver.open_work().waiting, 0);
            assert!(warnings(&agent).is_empty());
            adopt_driver(&mut agent);
        }
        agent.answer(SET, json!({"configOptions":menu("default","pro","high")}));
        assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
        assert_eq!(agent.fresh_transcripts, 1);
        assert_eq!(
            warnings(&agent),
            [
                "While setting up the new conversation, Farhelm ignored a request with an invalid ID."
            ]
        );
    }
}

/// The agent may advertise a setting as active before applying it or
/// omit the effort just before its turn. Neither can skip a request.
#[test]
fn a_menu_update_cannot_confirm_or_withdraw_a_carried_choice() {
    let mut agent = before_clear(true);
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":menu("default","flash","low")}),
    );
    waiting(&mut agent, "mode", "auto");
    report(&mut agent, Some("s2"), menu("default", "pro", "high"));
    agent.fail(SET, "already in Default");
    waiting(&mut agent, "model", "pro");
    report(
        &mut agent,
        Some("s2"),
        json!([mode_option("default"), config()[0]]),
    );
    agent.answer(SET, json!({}));
    waiting(&mut agent, "thinking", "high");
    agent.answer(SET, json!({}));
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
    assert_eq!(agent.driver.view().meta.config_options.len(), 1);
    assert_eq!(agent.driver.view().meta.config_options[0].current, "pro");
}

/// On fallback Restart gets exactly the values confirmed by replies.
/// A stale update may change the display but can neither invent a model
/// from the old conversation nor overwrite a reported fallback.
#[test]
fn only_replies_supply_the_pair_after_a_refusal() {
    for listed in [true, false] {
        let mut agent = before_clear(false);
        agent.input(DirectAgentInput::NewConversation).unwrap();
        agent.answer("session/new", json!({"sessionId":"s2"}));
        waiting(&mut agent, "model", "pro");
        if listed {
            agent.answer(SET, json!({"configOptions":config()}));
            report(&mut agent, Some("s2"), config_at("pro", "low"));
        } else {
            agent.fail(SET, "model unavailable");
        }
        waiting(&mut agent, "thinking", "high");
        adopt_driver(&mut agent);
        agent.answer(SET, json!({}));
        assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
        let meta = agent.driver.view().meta;
        let shown = meta
            .config_options
            .iter()
            .find(|v| v.id == "model")
            .map(|v| v.current.as_str());
        assert_eq!(shown, listed.then_some("pro"));
        assert_eq!(meta.config_options.last().unwrap().current, "high");
        report(&mut agent, Some("s2"), config_at("pro", "low"));
        assert_eq!(
            agent.driver.settled_config_overrides(),
            pair(listed.then_some("flash"), Some("high"))
        );
    }
}

/// A bare success confirms just the requested setting. If the old
/// conversation reused an ID for effort and model, keeping every entry
/// with that ID would carry the old effort even after an explicit refusal.
#[test]
fn a_bare_model_success_cannot_confirm_effort_under_the_same_id() {
    for effort_first in [true, false] {
        let mut agent = before_clear(false);
        let mut options = menu("default", "pro", "high");
        options[1]["id"] = json!("model");
        if effort_first {
            options.as_array_mut().unwrap().swap(0, 1);
        }
        report(&mut agent, Some("s1"), options);
        let old = agent.driver.view().meta.config_options;
        assert_eq!(old.len(), 2);
        assert_eq!(old[0].id, old[1].id);
        assert_eq!(old[0].current, if effort_first { "high" } else { "pro" });
        agent.input(DirectAgentInput::NewConversation).unwrap();
        agent.answer("session/new", json!({"sessionId":"s2"}));
        waiting(&mut agent, "model", "pro");
        agent.answer(SET, json!({}));
        waiting(&mut agent, "model", "high");
        adopt_driver(&mut agent);
        agent.fail(SET, "effort unavailable");
        let view = agent.driver.view();
        assert_eq!(view.conversation.as_deref(), Some("s2"));
        assert_eq!(view.meta.config_options.len(), 1);
        assert_eq!(view.meta.config_options[0].category, ConfigCategory::Model);
        assert_eq!(view.meta.config_options[0].current, "pro");
        assert_eq!(
            agent.driver.settled_config_overrides(),
            pair(Some("pro"), None)
        );
        assert!(
            warnings(&agent)
                .iter()
                .any(|w| w.contains("effort unavailable"))
        );
    }
}

/// The reply lists effort first even though the request was for the
/// model. Omitting the current model counts as acceptance while Pro is
/// still offered, even when both controls have the same ID across adoption.
#[test]
fn a_model_reply_can_leave_its_value_unstated_beside_an_effort_with_the_same_id() {
    for adopt in [false, true] {
        let mut agent = before_clear(false);
        let mut options = menu("default", "pro", "high");
        options[1]["id"] = json!("model");
        options.as_array_mut().unwrap().swap(0, 1);
        report(&mut agent, Some("s1"), options.clone());
        agent.input(DirectAgentInput::NewConversation).unwrap();
        agent.answer("session/new", json!({"sessionId":"s2"}));
        waiting(&mut agent, "model", "pro");
        if adopt {
            adopt_driver(&mut agent);
        }
        assert_eq!(options[0]["id"], options[1]["id"]);
        assert_eq!(options[0]["category"], "thought_level");
        assert_eq!(options[0]["currentValue"], "high");
        assert_eq!(options[1]["category"], "model");
        assert_eq!(options[1]["options"][1]["value"], "pro");
        assert_eq!(
            options[1].as_object_mut().unwrap().remove("currentValue"),
            Some(json!("pro"))
        );
        agent.answer(SET, json!({"configOptions":options}));
        let view = agent.driver.view();
        assert_eq!(view.conversation.as_deref(), Some("s2"));
        let shown = &view.meta.config_options;
        assert_eq!(shown.len(), 2);
        assert_eq!(shown[0].category, ConfigCategory::Effort);
        assert_eq!(shown[0].current, "high");
        assert_eq!(shown[1].category, ConfigCategory::Model);
        assert_eq!(shown[1].current, "pro");
        assert!(warnings(&agent).is_empty(), "{:?}", warnings(&agent));
        assert_eq!(
            agent.driver.settled_config_overrides(),
            pair(Some("pro"), Some("high"))
        );
    }
}

/// Without a current value the first item is only a display default.
/// The reply can confirm the requested choice by still offering it.
/// Otherwise neither the first view nor Restart has a model to use.
/// That distinction must survive adoption before the bare effort reply.
#[test]
fn a_model_reply_without_a_value_confirms_only_an_offered_choice() {
    for offered in [true, false] {
        let mut agent = before_clear(false);
        agent.input(DirectAgentInput::NewConversation).unwrap();
        agent.answer("session/new", json!({"sessionId":"s2"}));
        waiting(&mut agent, "model", "pro");
        let mut options = config();
        assert_eq!(
            options[0].as_object_mut().unwrap().remove("currentValue"),
            Some(json!("flash"))
        );
        assert_eq!(options[0]["options"][0]["value"], "flash");
        assert_eq!(options[0]["options"][1]["value"], "pro");
        if !offered {
            options[0]["options"][1] = json!({"value":"lite","name":"Lite"});
        }
        agent.answer(SET, json!({"configOptions":options}));
        waiting(&mut agent, "thinking", "high");
        assert!(warnings(&agent).is_empty());
        adopt_driver(&mut agent);
        agent.answer(SET, json!({}));
        let view = agent.driver.view();
        assert_eq!(view.conversation.as_deref(), Some("s2"));
        let choices: Vec<_> = view
            .meta
            .config_options
            .iter()
            .map(|option| (option.id.as_str(), option.current.as_str()))
            .collect();
        if offered {
            assert_eq!(choices, [("model", "pro"), ("thinking", "high")]);
            assert!(warnings(&agent).is_empty());
        } else {
            assert_eq!(choices, [("thinking", "high")]);
            let notices = warnings(&agent);
            assert_eq!(notices.len(), 1, "{notices:?}");
            assert!(
                notices[0].contains("model") && notices[0].contains("no longer offers that choice"),
                "{notices:?}"
            );
        }
        let expected = pair(offered.then_some("pro"), Some("high"));
        assert_eq!(agent.driver.settled_config_overrides(), expected);
        report(&mut agent, Some("s2"), config_at("flash", "low"));
        assert_eq!(agent.driver.view().meta.config_options[0].current, "flash");
        assert_eq!(agent.driver.settled_config_overrides(), expected);
    }
}

/// A malformed notification gives no evidence about the mode. A bare
/// model success leaves the last confirmation standing, but a permission
/// request about an unseen call must still be refused.
#[test]
fn a_damaged_update_cannot_contradict_a_confirmed_mode() {
    let mut agent = idle(LaunchPlan {
        guarded: true,
        model: Some("pro".into()),
        ..plan()
    });
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":[mode_option("plan")]}),
    );
    confirm_auto(&mut agent);
    waiting(&mut agent, "model", "pro");
    agent.raw(br#"{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s2","update":{"sessionUpdate":"config_option_update","configOptions":["#);
    agent.answer(SET, json!({}));
    waiting(&mut agent, "thinking", "low");
    agent.answer(SET, json!({}));
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
    assert_eq!(methods_from_new(&agent, 1), ["session/new", SET, SET, SET]);
    assert!(!unseen_call_held_or_refused(
        &mut agent,
        "damaged",
        IGNORED_MESSAGE
    ));
}

/// Activity on the old conversation can update its reading right up
/// to the switch. A candidate's reports must never overwrite it.
#[test]
fn only_the_old_conversations_usage_survives_a_drop() {
    let mut agent = before_clear(true);
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":[mode_option("plan")]}),
    );
    confirm_auto(&mut agent);
    waiting(&mut agent, "model", "pro");
    agent.update(json!({"sessionUpdate":"usage_update","used":6,"size":10}));
    agent.answer(SET, json!({}));
    waiting(&mut agent, "thinking", "high");
    agent.line(update_in(
        "s2",
        json!({"sessionUpdate":"usage_update","used":9,"size":10}),
    ));
    assert_eq!(agent.driver.view().meta.context, ContextUsage::new(6, 10));
    agent
        .input(DirectAgentInput::Stop {
            target: StopTarget::Pending {
                id: agent.driver.pending_change(&agent.plan).unwrap().id,
            },
        })
        .unwrap();
    assert_eq!(agent.driver.view().meta.context, ContextUsage::new(6, 10));
}

/// A chatty candidate must not flood the log, leak text to the old
/// viewer or spend the run's one compatibility notice (R-GB1W8).
#[farhelm_testtrace::test]
fn candidate_logs_leave_the_runs_notice_available() {
    let mut agent = clearing_saved_choices(config());
    waiting(&mut agent, "model", "pro");
    let capture = farhelm_testtrace::current_capture().unwrap();
    let before = capture.snapshot().unwrap().events().len();
    let from = agent.events.len();
    let kinds = [
        "agent_message_chunk",
        "agent_thought_chunk",
        "plan",
        "new_kind",
    ];
    for _ in 0..100 {
        for kind in kinds {
            agent.line(update_in(
                "s2",
                json!({"sessionUpdate":kind,"content":{"type":"text","text":"early"}}),
            ));
        }
    }
    assert!(agent.events[from..].is_empty());
    let logs = capture.snapshot().unwrap();
    let events = &logs.events()[before..];
    assert_eq!(events.len(), kinds.len());
    for (event, kind) in events.iter().zip(kinds) {
        assert_eq!(event.fields["kind"], kind);
        assert_eq!(event.fields.len(), 2);
    }
    agent.answer(SET, json!({"configOptions":config_at("pro","high")}));
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
    agent.events.clear();
    for _ in 0..2 {
        agent.line(update_in("s2", json!({"sessionUpdate":"new_kind"})));
    }
    assert_eq!(
        agent.notices(),
        [(NoticeKind::Info, UNKNOWN_UPDATE.to_string())]
    );
}
