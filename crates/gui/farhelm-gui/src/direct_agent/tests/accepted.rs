//! A message the agent accepted during a turn but hasn't added to the conversation yet (R-F20D9, R-HCKBW).
//!
//! The host keeps it in the queue listing, so the easy mistake is to treat it as one more queued message: count it on
//! the strip, offer to take it back, or hold dictation for it. The agent already has it, so none of that is true. What
//! it shares with the queue is its place below the conversation and the host's limits. The tests here go through the
//! places where the two differ.

use farhelm_proto::direct_agent::{
    DIRECT_AGENT_MAX_QUEUED_PROMPTS, DirectAgentOutput as Event, PromptWait, QueuedPrompt, WaitsOn,
};

use super::super::view::{ACCEPTED_ID, HELD_ID, HELD_SUFFIX, QUEUE_FULL_TEXT};
use super::*;

/// The host's listing of `accepted` steers followed by `held` prompts, IDs counting up from 1 across both.
fn list(accepted: &[&str], held: &[&str]) -> Vec<QueuedPrompt> {
    let mut prompts = queue(accepted, 1);
    for prompt in &mut prompts {
        prompt.wait = Some(PromptWait {
            on: WaitsOn::CurrentStep,
            since_ms: None,
        });
    }
    prompts.extend(queue(held, accepted.len() as u64 + 1));
    prompts
}

/// [`list`] as a live update.
fn listing(accepted: &[&str], held: &[&str]) -> Event {
    Event::QueueUpdated {
        prompts: list(accepted, held),
        retracted: None,
    }
}

/// A steering agent's running turn, reattached with [`list`] waiting.
fn steering_with(accepted: &[&str], held: &[&str]) -> Event {
    let Event::Snapshot(mut snapshot) = steering_turn() else {
        unreachable!()
    };
    snapshot.queued_prompts = list(accepted, held);
    Event::Snapshot(snapshot)
}

/// A message sent into turn 1, as [`Harness::sent`] reports it.
fn steer(text: &str) -> (DirectAgentInput, bool) {
    let (mut input, delivered) = send_prompt(text);
    let DirectAgentInput::SendPrompt { steer_turn, .. } = &mut input else {
        unreachable!()
    };
    *steer_turn = Some(1);
    (input, delivered)
}

/// Whether a fresh frame draws the listed prompt `id` with the row's `kind` of element ID.
fn drawn(h: &mut Harness<'_>, kind: &str, id: &str) -> bool {
    h.has_element(&format!("{kind}-{id}"))
}

/// Why: R-F20D9. The user has to see that the message is out of their hands but not read yet. Calling it queued would
/// promise a take-back that can't happen, and dropping the row would look as if the message had got lost.
///
/// Spec: `guide` sent into a turn and then accepted is drawn below the conversation as `guide` alone, without `queued`
/// there or on the strip, and nothing is still on its way. Up finds it once. When the agent adds it to the conversation
/// the waiting row goes and Up still finds it once.
#[gpui::test]
fn an_accepted_steer_waits_below_without_being_queued(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(steering_turn());
    h.choose();
    h.submit("guide");
    assert_eq!(h.sent(), [steer("guide")]);
    let id = h.id_of("guide");
    h.send_ours(listing(&["guide"], &[]));
    h.present();
    assert!(h.in_flight().is_empty());
    assert!(h.held().is_empty());
    assert!(drawn(&mut h, ACCEPTED_ID, &id));
    assert!(!drawn(&mut h, HELD_ID, &id));
    let (texts, labels) = h.painted();
    assert!(labels.iter().any(|label| label == "guide"), "{labels:?}");
    assert!(
        !labels.iter().any(|label| label.contains(HELD_SUFFIX)),
        "{labels:?}"
    );
    assert!(
        !texts.iter().any(|text| text.ends_with(" queued")),
        "{texts:?}"
    );
    assert_eq!(h.history(), ["guide"]);

    h.fake().output(echo("guide", Some(id.clone())));
    h.send(listing(&[], &[]));
    h.present();
    assert!(!drawn(&mut h, ACCEPTED_ID, &id));
    assert_eq!(h.history(), ["guide"]);
}

/// Why: R-ATSYP, R-DBDAA. Escape takes back what can be taken back and otherwise stops the agent. An accepted message
/// is no longer the user's to take back, and it may be another window's, so a press that spent itself on it would leave
/// the agent working.
///
/// Spec: with only an accepted message waiting, whether listed live or on reattach, the first Escape or Ctrl+C in an
/// empty editor stops the turn.
#[gpui::test]
fn the_first_press_stops_the_turn_past_an_accepted_steer(cx: &mut TestAppContext) {
    for live in [false, true] {
        for key in ["escape", "ctrl-c"] {
            let mut app = cx.new_app();
            let mut h = harness(&mut app);
            if live {
                h.attach(steering_turn());
                h.send(listing(&["theirs"], &[]));
            } else {
                h.attach(steering_with(&["theirs"], &[]));
            }
            h.choose();
            h.present();
            assert!(h.editor_focused());
            assert!(drawn(&mut h, ACCEPTED_ID, "1"), "the premise");
            keys(h.cx, key);
            assert_eq!(h.sent(), [stop(1)], "{key}, live: {live}");
            app.quit();
        }
    }
}

/// Why: R-ATSYP. The queued message behind an accepted one is still the newest thing the user can take back.
///
/// Spec: with `guide` accepted and `later` queued, the strip counts one. Ctrl+C stops the turn. Escape takes back
/// `later`, and with that cleared from the editor the next Escape stops the turn.
#[gpui::test]
fn escape_still_takes_back_a_queued_message_beside_an_accepted_one(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(steering_with(&["guide"], &["later"]));
    h.choose();
    h.present();
    assert!(h.editor_focused());
    assert_eq!(h.held(), ["later"]);
    let (texts, _) = h.painted();
    assert!(
        texts.iter().any(|text| text.ends_with("1 queued")),
        "{texts:?}"
    );
    keys(h.cx, "ctrl-c");
    assert_eq!(h.sent(), [stop(1)]);
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(2)]);
    h.send(Event::QueueUpdated {
        prompts: list(&["guide"], &[]),
        retracted: Some("2".into()),
    });
    h.present();
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("later"));
    keys(h.cx, "ctrl-c");
    h.present();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [stop(1)]);
}

/// Why: R-HCKBW. A take-back can cross the agent's acceptance. The message stays with the agent then, and the app must
/// neither put a second copy in the editor nor keep waiting for an answer that won't come.
///
/// Spec: Escape asks for the held `guide`, and the host answers that the agent accepted it. The take-back is over, the
/// editor stays empty, and the next Escape stops the turn.
#[gpui::test]
fn acceptance_ends_a_take_back_that_came_too_late(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(steering_with(&[], &["guide"]));
    h.choose();
    h.present();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    assert_eq!(h.read(|view, _| view.retracting()).as_deref(), Some("1"));
    h.send(listing(&["guide"], &[]));
    h.present();
    assert_eq!(h.read(|view, _| view.retracting()), None);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
    assert!(h.sent().is_empty());
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [stop(1)]);
}

/// Why: R-DBDAA. Escape right after a send names the message, since the app can't know what became of it. Once the
/// agent accepts it that stop is a stop of the turn. Losing it here would tell the user nothing happened, and restarting
/// its clock would hide a turn that ignores it.
///
/// Spec: Escape on `guide` still on its way shows `Stopping`. Acceptance four seconds later changes nothing on the
/// line, and ten seconds after the press it says that the turn still runs.
#[gpui::test]
fn a_stop_that_named_a_steer_goes_on_after_acceptance(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pin_timing();
    h.attach(steering_turn());
    h.choose();
    h.submit("guide");
    assert_eq!(h.sent(), [steer("guide")]);
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [take_back_if_waiting()]);
    assert!(h.activity_painted().contains("Stopping"));
    advance(h.cx, Duration::from_secs(4));
    h.send_ours(listing(&["guide"], &[]));
    assert!(h.in_flight().is_empty(), "the premise: accepted");
    assert!(h.activity_painted().contains("Stopping"));
    advance(h.cx, Duration::from_secs(6));
    assert!(h.activity_painted().contains("Still running"));
}

/// Why: R-P8XKC, R-27FD6. Dictation holds its automatic send only when the message would end up behind something the
/// user can still change. An accepted message is not that, and holding for it would leave a spoken steer sitting in the
/// editor during a long step.
///
/// Spec: with an accepted message waiting, a recording finished during the turn goes into it by itself, also when the
/// agent accepts another message or adds the waiting one to the conversation while the recording uploads. A message
/// that joins the queue meanwhile still holds the recording in the editor.
#[gpui::test]
fn dictation_sends_past_an_accepted_steer(cx: &mut TestAppContext) {
    for (case, meanwhile, goes) in [
        ("nothing", vec![], true),
        ("accepted", vec![listing(&["guide", "more"], &[])], true),
        ("added", vec![listing(&[], &[]), user_prompt("guide")], true),
        ("queued", vec![listing(&["guide"], &["later"])], false),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(steering_with(&["guide"], &[]));
        h.choose();
        h.present();
        let upload = h.voice_upload("listen");
        for event in meanwhile {
            h.send_ours(event);
        }
        upload.answer(Ok("/srv/one.wav".to_owned()));
        h.present();
        assert_eq!(h.read(|view, _| view.chips()).is_empty(), goes, "{case}");
        if !goes {
            assert!(h.sent().is_empty(), "{case}");
            continue;
        }
        let (mut expected, delivered) = recorded_prompt("listen", "/srv/one.wav", Some(0..6));
        let DirectAgentInput::SendPrompt { steer_turn, .. } = &mut expected else {
            unreachable!()
        };
        *steer_turn = Some(1);
        assert_eq!(h.sent(), [(expected, delivered)], "{case}");
    }
}

/// Why: R-ACCKR. The host counts an accepted message toward its limit of 16 until the agent adds it, and one sent
/// straight into the turn counts from the moment the host takes it. Without the same count here the app would empty the
/// editor for a message that is certain to come back.
///
/// Spec: with 15 accepted messages a 16th goes into the turn. While it is still on its way, and again once it is
/// accepted, neither Enter nor Ctrl+Enter sends a 17th. Each says that the queue is full and keeps the draft.
#[gpui::test]
fn accepted_steers_fill_the_host_queue(cx: &mut TestAppContext) {
    let texts: Vec<String> = (1..DIRECT_AGENT_MAX_QUEUED_PROMPTS)
        .map(|n| format!("p{n}"))
        .collect();
    let mut texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let mut h = harness(cx);
    h.attach(steering_with(&texts, &[]));
    h.choose();
    h.submit("last fits");
    assert_eq!(h.sent(), [steer("last fits")]);
    h.type_in("one more");
    texts.push("last fits");
    for accepted in [false, true] {
        if accepted {
            h.send_ours(listing(&texts, &[]));
            assert!(h.in_flight().is_empty(), "the premise");
        }
        for key in ["enter", "ctrl-enter"] {
            keys(h.cx, key);
            let case = format!("{key}, accepted: {accepted}");
            assert!(h.sent().is_empty(), "{case}");
            assert_eq!(
                h.read(|view, cx| view.draft(cx)).as_deref(),
                Some("one more"),
                "{case}"
            );
            assert_eq!(
                test_support::label(h.cx, REFUSAL_ID).as_deref(),
                Some(QUEUE_FULL_TEXT),
                "{case}"
            );
        }
    }
}

/// Why: R-A70GF, R-WP6AH. The app keeps its own copy of a message only while it could be the last one. The host's copy
/// of an accepted message is safe once saved, and dropping ours before that could lose the text. Warning about it on
/// quit would be a false alarm as soon as the agent has it, like for a message with a row.
///
/// Spec: `guide` counts as unfinished until the agent accepts it. The app still keeps its copy until the host says the
/// message is saved. After a reconnect whose snapshot still lists it as accepted the copy is gone too. Nothing comes
/// back to the editor or is sent again.
#[gpui::test]
fn a_saved_accepted_steer_is_not_unfinished_work(cx: &mut TestAppContext) {
    for reconnect in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(steering_turn());
        h.choose();
        h.submit("guide");
        assert_eq!(h.sent(), [steer("guide")]);
        let id = h.id_of("guide");
        assert_eq!(h.read(|_, cx| crate::drafts::unfinished(cx)), ["s1"]);
        if reconnect {
            h.fake().drop_proven_link();
            settle(h.cx);
            h.attach_ours(steering_with(&["guide"], &[]));
        } else {
            let update = h.read(|view, _| answering(view, listing(&["guide"], &[])));
            h.fake().output(update);
            settle(h.cx);
            assert!(h.read(|_, cx| crate::drafts::unfinished(cx)).is_empty());
            assert!(h.read(|view, _| view.holds_submitted_work()), "not saved");
            h.send(saved(vec![id]));
        }
        h.present();
        assert!(!h.read(|view, _| view.holds_submitted_work()));
        assert!(h.read(|_, cx| crate::drafts::unfinished(cx)).is_empty());
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some(""));
        assert!(!h.has_element(NOTE_ID));
        assert!(h.sent().is_empty());
        app.quit();
    }
}
