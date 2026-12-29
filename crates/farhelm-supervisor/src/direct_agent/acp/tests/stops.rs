//! What a stop does to each thing it can name (R-HCKBW): a turn, the turn
//! of a prompt, a permission request between turns, or a change the agent
//! has not answered.
//!
//! The rule every test here guards one side of: a stop acts on what the
//! viewer saw, and changes nothing once that is gone, whatever has taken
//! its place. A stop that acted on "whatever is in the way" would cancel
//! the next turn, refuse a question the user never read, or drop a change
//! that was about to be confirmed.
//!
//! Stops of the open turn itself are tested with the turn, in the parent
//! module.

use super::*;

// ---- The user's side --------------------------------------------------------------

/// Stop the turn that the prompt with `text` started; if that prompt still
/// waits, follow the waiting branch chosen by the viewer.
fn stop_prompt(text: &str, if_waiting: Option<IfWaiting>) -> DirectAgentInput {
    DirectAgentInput::Stop {
        target: StopTarget::Prompt {
            prompt_id: id_of(text),
            if_waiting,
        },
    }
}

/// Refuse the permission request viewers know as `request_id`.
fn stop_request(request_id: &str) -> DirectAgentInput {
    DirectAgentInput::Stop {
        target: StopTarget::Request {
            request_id: request_id.to_string(),
        },
    }
}

/// Give up on the change shown under `id`.
fn stop_pending(id: u64) -> DirectAgentInput {
    DirectAgentInput::Stop {
        target: StopTarget::Pending { id },
    }
}

fn set_model(value: &str) -> DirectAgentInput {
    DirectAgentInput::SetConfigOption {
        option_id: "model".to_string(),
        value: value.to_string(),
    }
}

fn set_mode(mode_id: &str) -> DirectAgentInput {
    DirectAgentInput::SetMode {
        mode_id: mode_id.to_string(),
    }
}

/// What viewers are shown the driver waits for between turns.
fn pending(agent: &Agent) -> Option<PendingChange> {
    agent.driver.pending_change(&agent.plan)
}

/// The ID of the pending change, which has to be of kind `kind`.
fn pending_id(agent: &Agent, kind: PendingKind) -> u64 {
    let shown = pending(agent).expect("premise: a change is pending");
    assert_eq!(shown.kind, kind, "premise");
    shown.id
}

/// Send `input`, which must be accepted, reach no agent and tell viewers
/// nothing: what a stop whose target is gone does.
fn assert_ignored(agent: &mut Agent, input: DirectAgentInput, why: &str) {
    let (sent, events) = (agent.sent.len(), agent.events.len());
    agent
        .input(input)
        .expect("a stop without a target is accepted");
    assert_eq!(agent.sent[sent..], [] as [Value; 0], "{why}: sent");
    assert_eq!(agent.events[events..], [], "{why}: told viewers");
}

/// How many times the agent was told to cancel.
fn cancels(agent: &Agent) -> usize {
    agent
        .methods()
        .iter()
        .filter(|method| *method == "session/cancel")
        .count()
}

/// An idle agent that takes prompts only between turns.
fn between_turns() -> Agent {
    let mut agent = Agent::with_adapter(&BETWEEN_TURNS, plan());
    agent.open(json!({}), json!({}));
    agent
}

// ---- Turns ------------------------------------------------------------------------

/// Why: a stop that means "the open turn" hits the next one when the turn
/// on screen ends while the key travels, and the user loses work they had
/// queued on purpose. That was accepted once and then fixed on the
/// maintainer's word; naming the turn is the fix.
///
/// Spec: with turn 1 over and a queued prompt's turn 2 open, a stop of
/// turn 1 sends nothing, tells viewers nothing and leaves turn 2 running;
/// a stop of turn 2 cancels it.
#[test]
fn a_stop_of_an_ended_turn_leaves_the_next_one_running() {
    let mut agent = between_turns();
    agent.input(prompt("first")).expect("prompt");
    agent.input(prompt("second")).expect("queued");
    agent.answer("session/prompt", json!({ "stopReason": "end_turn" }));
    assert_eq!(prompts_sent(&agent), ["first", "second"], "premise");
    assert_eq!(
        agent.driver.view().turn.map(|turn| turn.turn),
        Some(2),
        "premise: the queued prompt's turn is open"
    );

    assert_ignored(&mut agent, stop(1), "turn 1 is over");
    assert_eq!(agent.driver.view().turn.map(|turn| turn.turn), Some(2));

    agent.input(stop(2)).expect("the open turn");
    assert_eq!(cancels(&agent), 1);
}

/// Why: right after a send the app knows its prompt's ID and no turn
/// number yet, and that is exactly when a user notices a mistake. An agent
/// that takes prompts mid-turn starts a new turn for one, so the older
/// turn the frame still shows is the wrong thing to name.
///
/// Spec: a stop of a prompt cancels the turn it started, on an idle agent
/// and when it split a running turn. A stop of the older prompt, whose
/// turn the split ended, changes nothing.
#[test]
fn a_stop_of_a_prompt_ends_the_turn_it_started() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("first")).expect("prompt");
    agent.input(stop_prompt("first", None)).expect("stop");
    assert_eq!(cancels(&agent), 1, "the prompt's own turn");

    let mut split = Agent::new(plan());
    split.open(json!({}), json!({}));
    split.input(prompt("first")).expect("prompt");
    let first = split.driver.view().turn.expect("premise: a turn").turn;
    split.input(prompt("second")).expect("mid-turn prompt");
    let second = split.driver.view().turn.expect("premise: a turn").turn;
    assert!(second > first, "premise: the prompt started its own turn");
    assert_ignored(
        &mut split,
        stop_prompt("first", Some(IfWaiting::Turn(second))),
        "its turn is over",
    );
    split.input(stop_prompt("second", None)).expect("stop");
    assert_eq!(cancels(&split), 1);
}

/// Why: a prompt the app shows as on its way may already wait in the
/// host's queue. Only the app knows whether the user meant to cancel
/// the turn that the prompt waits behind (R-DBDAA).
///
/// Spec: with turn 1 open and a prompt queued behind it, a stop of the
/// prompt that names no older turn changes nothing, and so does one naming
/// a turn that is not open; one naming turn 1 cancels turn 1 and leaves
/// the prompt queued. A prompt that never existed, or whose turn is over,
/// does nothing even when an open turn is named beside it.
#[test]
fn a_stop_of_a_waiting_prompt_does_what_the_viewer_asked_for() {
    let mut agent = between_turns();
    agent.input(prompt("first")).expect("prompt");
    let first = agent.expect_request("session/prompt");
    agent.input(prompt("second")).expect("queued");
    assert_eq!(agent.driver.queued_prompts().len(), 1, "premise: it waits");

    assert_ignored(&mut agent, stop_prompt("second", None), "it waits");
    assert_ignored(
        &mut agent,
        stop_prompt("second", Some(IfWaiting::Turn(7))),
        "no turn 7",
    );
    assert_ignored(
        &mut agent,
        stop_prompt("never", Some(IfWaiting::Turn(1))),
        "no such prompt",
    );
    agent
        .input(stop_prompt("second", Some(IfWaiting::Turn(1))))
        .expect("the older turn");
    assert_eq!(cancels(&agent), 1);
    assert_eq!(agent.driver.queued_prompts().len(), 1, "still queued");

    agent.line(json!({ "jsonrpc": "2.0", "id": first, "result": { "stopReason": "cancelled" } }));
    assert_eq!(prompts_sent(&agent), ["first", "second"], "premise");
    assert_ignored(
        &mut agent,
        stop_prompt("first", Some(IfWaiting::Turn(2))),
        "its turn is over",
    );
}

/// Escape on a prompt still on its way has two possible effects. The
/// release step decides which, even when the viewer has seen no update.
/// A stop based on an actual queue update can only ever take it back.
#[test]
fn escape_takes_back_a_waiting_send_or_stops_its_own_turn() {
    let escape = || stop_prompt("next", Some(IfWaiting::TakeBack));
    for released in [false, true] {
        let mut agent = between_turns();
        agent.input(prompt("first")).unwrap();
        agent.input(prompt("next")).unwrap();
        assert_eq!(agent.driver.queued_prompts(), listed(&["next"]));
        if released {
            agent.answer("session/prompt", json!({"stopReason":"end_turn"}));
            assert_eq!(prompts_sent(&agent), ["first", "next"]);
            assert_ignored(&mut agent, take_back(&id_of("next")), "already sent");
        }
        let turn = agent.expect_request("session/prompt");
        let from = agent.events.len();
        agent.input(escape()).unwrap();
        assert!(agent.driver.queued_prompts().is_empty());
        if released {
            assert_eq!(cancels(&agent), 1);
            assert_eq!(agent.queue_removals, 0);
            agent.line(json!({"jsonrpc":"2.0","id":turn,"result":{"stopReason":"cancelled"}}));
        } else {
            assert_eq!(cancels(&agent), 0);
            assert_eq!(agent.driver.view().turn.unwrap().turn, 1);
            assert_eq!(agent.queue_removals, 1);
            assert_eq!(
                events_since(&agent, from),
                [queue_update(&[], Some("next"))]
            );
            agent.answer("session/prompt", json!({"stopReason":"end_turn"}));
            assert_eq!(prompts_sent(&agent), ["first"]);
        }
        agent.input(prompt("later")).unwrap();
        assert_ignored(&mut agent, escape(), "already settled");
        assert_ignored(&mut agent, take_back(&id_of("next")), "already settled");
    }
}

/// Why: R-A6JEC keeps every request that names a conversation ID past the
/// bound from going out. A stop aimed at a turn that is already gone sends
/// nothing, so there is nothing to refuse, and a warning would answer a
/// press that needed none.
///
/// Spec: restored with a 200-byte conversation ID and turn 1 open, a stop
/// of turn 1 is refused naming the bound, and a stop of turn 7 is ignored.
/// With no turn open, a stop of a permission request is accepted, answers
/// it cancelled, and a stop of an unanswered setting change retires it.
#[test]
fn stops_that_name_no_conversation_work_past_the_id_bound() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("go")).expect("prompt");
    restore_past_the_bound(&mut agent);
    let refusal = agent.input(stop(1)).expect_err("names the conversation");
    assert!(refusal.contains("128 bytes"), "{refusal}");
    assert_ignored(&mut agent, stop(7), "no turn 7");

    let mut idle = idle(plan());
    idle.input(set_model("pro")).expect("a setting change");
    idle.line(permission_request(6));
    restore_past_the_bound(&mut idle);
    let request = idle.driver.view().pending_permissions[0].request_id.clone();
    let sent = idle.sent.len();
    idle.input(stop_request(&request)).expect("no conversation");
    assert_eq!(idle.sent[sent..], [cancelled_answer(6)]);
    let id = pending_id(&idle, PendingKind::Settings);
    idle.input(stop_pending(id)).expect("no conversation");
    assert_eq!(pending(&idle), None);
}

/// Replace the driver by one restored from its own state with a
/// conversation ID past the bound, as an older Farhelm could save it.
fn restore_past_the_bound(agent: &mut Agent) {
    let mut saved = agent.driver.save();
    saved["session_id"] = json!("x".repeat(200));
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("an old session stays readable");
}

// ---- Permission requests between turns --------------------------------------------

/// Why: with no turn open a request holds every prompt (R-7SXR6), so the
/// user needs a way past it. It must refuse the request on screen only: a
/// second one may have arrived while the key travelled, and refusing it
/// would answer a question the user never read.
///
/// Spec: with two requests pending between turns and a prompt held behind
/// them, a stop of the first answers it cancelled for the agent and for
/// viewers, and leaves the second waiting and the prompt held. Repeating
/// it changes nothing. A stop of the second answers it, and only then the
/// prompt goes out.
#[test]
fn a_stop_refuses_only_the_permission_request_it_names() {
    let mut agent = idle(plan());
    agent.line(permission_request(6));
    let first = agent.driver.view().pending_permissions[0]
        .request_id
        .clone();
    agent.line(permission_request(7));
    let second = agent.driver.view().pending_permissions[1]
        .request_id
        .clone();
    agent.input(prompt("held")).expect("held");
    assert!(prompts_sent(&agent).is_empty(), "premise: the prompt waits");

    let (sent, events) = (agent.sent.len(), agent.events.len());
    agent.input(stop_request(&first)).expect("stop");
    assert_eq!(agent.sent[sent..], [cancelled_answer(6)]);
    assert!(
        matches!(
            &events_since(&agent, events)[..],
            [DirectAgentOutput::PermissionResolved { request_id, outcome: PermissionOutcome::Cancelled, .. }]
                if *request_id == first
        ),
        "{:?}",
        events_since(&agent, events)
    );
    assert_eq!(
        agent.driver.view().pending_permissions[0].request_id,
        second,
        "the one that came later still waits"
    );
    assert_eq!(agent.driver.queued_prompts().len(), 1, "still held");
    assert_ignored(&mut agent, stop_request(&first), "already refused");

    let sent = agent.sent.len();
    agent.input(stop_request(&second)).expect("stop");
    assert_eq!(agent.sent[sent], cancelled_answer(7));
    assert_eq!(prompts_sent(&agent), ["held"], "nothing is in its way now");
}

/// Why: a request a turn made is refused by stopping that turn. Refused on
/// its own, it would leave the turn running for a user who asked for the
/// agent to stop, and a request shown between turns can only have come
/// before the turn a viewer has not seen yet.
///
/// Spec: with a turn open and a request pending, a stop of the request
/// changes nothing.
#[test]
fn a_stop_of_a_request_does_nothing_while_a_turn_is_open() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("go")).expect("prompt");
    agent.line(permission_request(6));
    let request = agent.driver.view().pending_permissions[0]
        .request_id
        .clone();
    assert_ignored(&mut agent, stop_request(&request), "a turn is open");
    assert_eq!(agent.driver.view().pending_permissions.len(), 1);
}

// ---- Setting changes --------------------------------------------------------------

/// Why: the agent may have switched models although it never answered.
/// The late answer is ignored, so nothing else would replace a reading of
/// the old model's window until the agent reports usage again.
///
/// Spec: giving up on a model change clears the context reading for the
/// viewers. Giving up on an effort or a mode change keeps it, since
/// neither has a window of its own.
#[test]
fn giving_up_on_a_model_change_forgets_the_context_reading() {
    for (change, kept) in [
        (set_model("pro"), false),
        (
            DirectAgentInput::SetConfigOption {
                option_id: "thinking".into(),
                value: "low".into(),
            },
            true,
        ),
        (set_mode("auto"), true),
    ] {
        let mut agent = idle(plan());
        agent.update(json!({"sessionUpdate": "usage_update", "used": 1, "size": 10}));
        let reading = ContextUsage::new(1, 10);
        assert_eq!(agent.driver.view().meta.context, reading, "premise");
        agent.input(change.clone()).expect("a setting change");
        let id = pending_id(&agent, PendingKind::Settings);
        agent.events.clear();
        agent.input(stop_pending(id)).expect("stop");
        let meta = agent.driver.view().meta;
        assert_eq!(meta.context, reading.filter(|_| kept), "{change:?}");
        let published = agent
            .events
            .contains(&DirectAgentOutput::SessionMetaUpdated(meta));
        assert_eq!(published, !kept, "{change:?}: {:?}", agent.events);
    }
}

/// Why: a change the agent never answers refuses every `/clear` for the
/// rest of the run (R-2G0T3). Until now only lost output or a Restart
/// ended that. The user has to be able to, and to be told that the agent
/// may have made the change all the same.
///
/// Spec: with a model change and then a mode change unanswered, viewers
/// are shown one pending change; a stop of it warns once, naming both and
/// saying Farhelm stopped waiting, and nothing is pending. `/clear`, which
/// was refused before, then opens a new conversation. The late answers are
/// ignored.
#[test]
fn giving_up_on_setting_changes_lets_a_clear_through() {
    let mut agent = idle(plan());
    agent.input(set_model("pro")).expect("a setting change");
    let late = agent.expect_request("session/set_config_option");
    agent.input(set_mode("auto")).expect("a mode change");
    agent
        .input(DirectAgentInput::NewConversation)
        .expect_err("premise: a clear waits for the changes' answers");
    let id = pending_id(&agent, PendingKind::Settings);
    let sent = agent.sent.len();
    agent.events.clear();

    agent.input(stop_pending(id)).expect("stop");
    assert_eq!(agent.sent.len(), sent, "the agent is told nothing");
    assert_eq!(
        warnings(&agent),
        [
            "Farhelm stopped waiting for confirmation and cannot tell whether the agent made \
             these changes: setting model to Pro, setting permissions to Auto"
        ]
    );
    assert_eq!(pending(&agent), None);

    agent
        .input(DirectAgentInput::NewConversation)
        .expect("nothing is in the way");
    agent.expect_request("session/new");
    agent.events.clear();
    agent.line(json!({ "jsonrpc": "2.0", "id": late, "result": { "configOptions": [] } }));
    assert_eq!(agent.events, [], "the late answer is ignored");
}

/// Why: a change is confirmed within milliseconds as a rule, so a stop can
/// easily arrive after the answer and after the next change went out. The
/// ID is what keeps it off that next one.
///
/// Spec: a stop of an answered change leaves a newer unanswered one
/// pending and says nothing. A stop of the first of two unanswered changes
/// retires the first alone.
#[test]
fn giving_up_on_a_change_leaves_a_later_one_alone() {
    let mut agent = idle(plan());
    agent.input(set_model("pro")).expect("a setting change");
    let answered = pending_id(&agent, PendingKind::Settings);
    agent.answer("session/set_config_option", json!({}));
    assert_eq!(pending(&agent), None, "premise: it was answered");
    agent.input(set_model("flash")).expect("another change");
    let next = pending_id(&agent, PendingKind::Settings);
    assert_ignored(&mut agent, stop_pending(answered), "it was answered");
    assert_eq!(pending_id(&agent, PendingKind::Settings), next);

    agent.input(set_mode("auto")).expect("a later change");
    let later = pending_id(&agent, PendingKind::Settings);
    assert!(later > next, "premise: IDs grow");
    agent.events.clear();
    agent.input(stop_pending(next)).expect("stop");
    let warned = warnings(&agent);
    assert!(
        warned.len() == 1 && warned[0].ends_with("setting model to Flash"),
        "{warned:?}"
    );
    assert_eq!(pending_id(&agent, PendingKind::Settings), later);
}

/// Why: a setting sent during a turn is still unanswered when the turn
/// ends, and from then on it is what keeps `/clear` out. Viewers must hear
/// of it then, and not before: while a turn runs, the turn is what there
/// is to stop.
///
/// Spec: a model change sent during a turn is not shown as pending; once
/// the turn is over it is, and stopping it retires it.
#[test]
fn a_change_sent_during_a_turn_is_pending_once_the_turn_is_over() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({ "configOptions": config() }));
    agent.input(prompt("go")).expect("prompt");
    let turn = agent.expect_request("session/prompt");
    agent.input(set_model("pro")).expect("a setting change");
    assert_eq!(pending(&agent), None, "the turn comes first");

    agent.line(json!({ "jsonrpc": "2.0", "id": turn, "result": { "stopReason": "end_turn" } }));
    assert!(agent.driver.view().turn.is_none(), "premise: it is over");
    let id = pending_id(&agent, PendingKind::Settings);
    agent.input(stop_pending(id)).expect("stop");
    assert_eq!(pending(&agent), None);
}

/// Why: R-3CZP5's YOLO latch counts a switch whose answer nobody will read
/// as made, since the agent may well have made it. Giving up is one more
/// way not to read the answer, and must be no softer than lost output, or
/// the session would show an asking mode while the agent runs without
/// asking.
///
/// Spec: with a switch to `yolo` unanswered, a stop of it warns that the
/// outcome is unknown and that `yolo` is treated as current, shows `yolo`
/// and latches.
#[test]
fn giving_up_on_a_switch_that_does_not_ask_counts_it_as_made() {
    let mut agent = idle(plan());
    assert!(!agent.driver.view().yolo_latched, "premise: not latched");
    agent.input(set_mode("yolo")).expect("a mode change");
    let id = pending_id(&agent, PendingKind::Settings);
    agent.events.clear();
    agent.input(stop_pending(id)).expect("stop");
    assert_eq!(
        warnings(&agent),
        [
            "Farhelm stopped waiting for confirmation and cannot tell whether the agent made \
             this change: setting permissions to Bypass permissions",
            "Farhelm treats mode Bypass permissions as current in case the agent switched. \
             It may bypass permission checks.",
        ]
    );
    let view = agent.driver.view();
    assert_eq!(view.meta.current_mode.as_deref(), Some("yolo"));
    assert!(view.yolo_latched);
}

// ---- Clears -----------------------------------------------------------------------

/// Why: an agent that never answers `session/new` held the user and every
/// message they sent until a Restart. Giving up has to leave the
/// conversation as it was, with those messages going to it, and the
/// agent's late answer must not move the session after all (R-BWGME).
///
/// Spec: Guarded or not, with a clear's opening unanswered and a prompt
/// held for it, a stop of the clear warns that the conversation was not
/// cleared because Farhelm stopped waiting, stays ready in `s1` and sends
/// it the prompt. The late answer naming `s2` changes nothing: no fresh
/// transcript, still `s1`.
#[test]
fn giving_up_on_a_clear_before_it_opens_keeps_the_conversation() {
    for guarded in [false, true] {
        let mut agent = idle(LaunchPlan { guarded, ..plan() });
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears");
        let new = agent.expect_request("session/new");
        agent.input(prompt("held")).expect("held");
        assert!(prompts_sent(&agent).is_empty(), "premise: it is held");
        let id = pending_id(
            &agent,
            PendingKind::Clear {
                can_give_up: true,
                named: false,
            },
        );
        agent.events.clear();

        agent.input(stop_pending(id)).expect("stop");
        assert_eq!(
            warnings(&agent),
            [
                "The conversation was not cleared: Farhelm stopped waiting for the agent to start \
                 a new one. This conversation continues."
            ],
            "guarded {guarded}"
        );
        assert_eq!(agent.driver.state.phase, Phase::Ready);
        assert_eq!(
            conversation_prompts(&agent),
            [("s1".to_string(), "held".to_string())]
        );
        agent.line(json!({ "jsonrpc": "2.0", "id": new, "result": { "sessionId": "s2" } }));
        assert_eq!(agent.fresh_transcripts, 0, "guarded {guarded}");
        assert_eq!(
            agent.driver.view().conversation.as_deref(),
            Some("s1"),
            "guarded {guarded}: a late answer to a forgotten clear"
        );
    }
}

/// Why: once the agent has named the new conversation there is no way
/// back, and only its settings are still open. Without Guarded nothing
/// about them is a promise, so the user can go on at once, told that they
/// may differ (R-BWGME).
///
/// Spec: with `s2` open and its model being set again, a stop naming the
/// clear's opening, which is over, changes nothing; one of the step shown
/// warns about model and effort, leaves the session ready in `s2`, and
/// sends it the prompt held meanwhile. The setup's late answer is ignored.
#[test]
fn giving_up_on_a_clear_being_set_up_goes_on_in_the_new_conversation() {
    let mut agent = idle(LaunchPlan {
        model: Some("pro".to_string()),
        ..plan()
    });
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    let opening = pending_id(
        &agent,
        PendingKind::Clear {
            can_give_up: true,
            named: false,
        },
    );
    agent.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": config() }),
    );
    let late = agent.expect_request("session/set_config_option");
    agent.input(prompt("held")).expect("held");
    let setup = pending_id(
        &agent,
        PendingKind::Clear {
            can_give_up: true,
            named: true,
        },
    );
    assert_ignored(&mut agent, stop_pending(opening), "it has opened");
    agent.events.clear();

    agent.input(stop_pending(setup)).expect("stop");
    assert_eq!(
        warnings(&agent),
        [
            "Farhelm stopped waiting for the agent to finish setting up the new conversation. Its \
             model or effort may not match the previous conversation."
        ]
    );
    assert_eq!(agent.driver.state.phase, Phase::Ready);
    assert_eq!(
        conversation_prompts(&agent),
        [("s2".to_string(), "held".to_string())]
    );
    agent.events.clear();
    agent.line(json!({ "jsonrpc": "2.0", "id": late, "result": { "configOptions": [] } }));
    assert_eq!(agent.events, [], "the late answer is ignored");
}

/// Why: a Guarded conversation goes on only once the agent has confirmed
/// its asking mode, and an answer about the model or effort can still
/// report that the mode changed (R-3CZP5). Given up in the middle, nobody
/// would read it. So there is no giving up from the moment the new
/// conversation has a name, and viewers are told, since they then point
/// the user at Restart instead.
///
/// Spec: in a Guarded run with a model of its own, each step of the setup
/// (the mode, the model, then the effort) shows a pending clear that can't be given up;
/// a stop of it is accepted and changes nothing, a held prompt stays held,
/// and the clear then finishes on the agent's answers.
#[test]
fn a_guarded_clear_being_set_up_cannot_be_given_up() {
    let mut agent = idle(LaunchPlan {
        guarded: true,
        model: Some("pro".to_string()),
        ..plan()
    });
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }),
    );
    agent.input(prompt("held")).expect("held");
    refuses_to_give_up(&mut agent, "mode");
    confirm_auto(&mut agent);
    for setting in ["model", "thinking"] {
        refuses_to_give_up(&mut agent, setting);
        agent.answer("session/set_config_option", json!({}));
    }
    assert_eq!(
        conversation_prompts(&agent),
        [("s2".to_string(), "held".to_string())]
    );
    assert_eq!(pending(&agent), None);
}

/// Check that a Guarded clear waiting for the agent to set `setting` can't
/// be given up: viewers are told so, a stop changes nothing, and the
/// prompts stay held.
fn refuses_to_give_up(agent: &mut Agent, setting: &str) {
    assert_eq!(
        agent.sent.last().expect("a setup step")["params"]["configId"],
        setting,
        "premise: the step under way"
    );
    let id = pending_id(
        agent,
        PendingKind::Clear {
            can_give_up: false,
            named: true,
        },
    );
    assert_ignored(agent, stop_pending(id), setting);
    assert!(prompts_sent(agent).is_empty(), "{setting}: still held");
}
