//! What survived a broken attachment (R-A70GF). Exercise the real input path
//! and the complete catch-up. A note alone would not prove we didn't retry.

use super::super::slash::{self, Builtin, Entry};
use super::super::view::{ACTION_NOTE_ID, SETTING_UNCONFIRMED_TEXT};
use super::slash_menu::{compact_menu, compact_state, only_compact};
use super::*;
use farhelm_proto::direct_agent::{CompactStatus, DirectAgentOutput as Event};

const STOP: &str = "The stop may not have gone through.";
const MODEL: &str = "The model change may not have gone through.";
const QUEUED: &str = "The message is still queued: mine";
const SENT: &str = "The message already went to the agent: mine";
const SENT_WITH_STOP: &str =
    "The message went to the agent. The stop may not have gone through. Sent: mine";

/// Internal recovery opens another stream. Ordinary recovery keeps the same handle.
fn cut(h: &mut Harness<'_>, internal: bool) {
    assert!(h.read(|v, _| v.is_live()));
    if internal {
        h.undecodable();
        h.restart_after(1, RUNGS[0]);
    } else {
        h.fake().drop_proven_link();
        settle(h.cx);
    }
    assert!(h.read(|v, _| v.reconnecting()));
}

/// A missing row only proves anything once the stream has completed catch-up.
#[track_caller]
fn note(h: &mut Harness<'_>, expected: Option<&str>) {
    h.present();
    assert!(!h.read(|v, _| v.reconnecting()));
    assert_eq!(
        test_support::label(h.cx, ACTION_NOTE_ID).as_deref(),
        expected
    );
    assert!(h.sent().is_empty(), "replayed an action");
}

/// Give the editor keyboard focus on a live stream before sending a command.
fn opened(cx: &mut TestAppContext, state: Event) -> Harness<'_> {
    let mut h = harness(cx);
    h.attach(state);
    h.choose();
    assert!(h.editor_focused());
    h
}

/// Give the same settings before and after the break so a missing option
/// can't masquerade as a change that hasn't taken effect.
fn running() -> Event {
    advertising(snapshot(vec![], turn_one(), vec![]), settings())
}

/// With no turn or wait, the agent can accept a clear as well.
fn idle() -> Event {
    advertising(snapshot(vec![], None, vec![]), settings())
}

/// A setting can still be waiting under a higher ID after another setting changes.
fn pending(id: u64, kind: PendingKind) -> Event {
    let Event::Snapshot(mut s) = idle() else {
        unreachable!()
    };
    s.pending = Some(PendingChange { id, kind });
    Event::Snapshot(s)
}

/// A disconnected press has a known outcome even if the previous one doesn't.
/// Show both, replay neither and never start the new attachment's stop clock.
#[gpui::test]
fn offline_stop_is_separate_from_a_stop_in_flight(cx: &mut TestAppContext) {
    for (key, name) in [("escape", "Escape"), ("ctrl-c", "Ctrl+C")] {
        for earlier in [false, true] {
            for (internal, changed) in [(false, false), (false, true), (true, false), (true, true)]
            {
                let mut app = cx.new_app();
                let mut h = opened(&mut app, running());
                if earlier {
                    keys(h.cx, "escape");
                    assert_eq!(h.sent(), [stop(1)]);
                }
                h.present();
                cut(&mut h, internal);
                press_shown(h.cx, key, true);
                assert!(!h.has_element("offline-stop"));
                keys(h.cx, key);
                let expected =
                    format!("{name} didn't stop the agent. The session was disconnected.");
                assert_eq!(
                    test_support::announced(h.cx, "offline-stop"),
                    Some((expected.clone(), gpui::accesskit::Live::Polite))
                );
                assert!(h.sent().is_empty());
                let mut turn = turn_one().unwrap();
                if changed {
                    turn.turn = 2;
                }
                h.attach(advertising(
                    snapshot(vec![], Some(turn), vec![]),
                    settings(),
                ));
                note(&mut h, (earlier && !changed).then_some(STOP));
                assert!(h.activity_painted().contains("Working"));
                assert_eq!(test_support::label(h.cx, "offline-stop"), Some(expected));
                keys(h.cx, key);
                assert_eq!(h.sent(), [stop(if changed { 2 } else { 1 })]);
                assert!(!h.has_element("offline-stop"));
                app.quit();
            }
        }
    }
}

/// The lost link doesn't turn idle keys, taking back a prompt or clearing a
/// draft into stop attempts. Only a fresh Ctrl+C in the empty editor qualifies.
#[gpui::test]
fn offline_stop_respects_editor_priority(cx: &mut TestAppContext) {
    let mut h = opened(cx, idle());
    h.present();
    cut(&mut h, false);
    keys(h.cx, "escape ctrl-c");
    assert!(!h.has_element("offline-stop"));
    h.attach(holding(running(), &["waiting"]));
    h.choose();
    h.type_in("draft");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("draft"));
    h.present();
    cut(&mut h, false);
    test_support::select_all_text(h.cx);
    keys(h.cx, "ctrl-c");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("draft"));
    assert!(!h.has_element("offline-stop"));
    keys(h.cx, "right");
    keys(h.cx, "escape ctrl-c");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some(""));
    assert!(!h.has_element("offline-stop"));
    keys(h.cx, "ctrl-c");
    assert!(h.has_element("offline-stop"));
    assert!(h.sent().is_empty());
}

/// Even with a turn on screen before the break, the press must belong
/// to this chat. Neither an inactive window nor a covered editor qualifies.
#[gpui::test]
fn offline_stop_requires_the_active_chat(cx: &mut TestAppContext) {
    for cover in [Cover::PinnedInactive, Cover::Veil, Cover::Tab] {
        let mut app = cx.new_app();
        let mut h = opened(&mut app, running());
        h.present();
        let uncover = h.cover(cover);
        cut(&mut h, false);
        keys(h.cx, "ctrl-c");
        assert!(!h.has_element("offline-stop"));
        uncover(&mut h);
        keys(h.cx, "ctrl-c");
        assert!(h.has_element("offline-stop"));
        assert!(h.sent().is_empty());
        app.quit();
    }
}

/// A chat keeps working after the user switches away. If the link drops there, the chat they come back
/// to shows newer work than they last saw. Judge the keys by that work, or they'd stay silent
/// over a running turn or claim they failed to stop an idle agent.
///
/// A second outage before the chat is back on screen must also go by the latest attachment's work.
#[gpui::test]
fn offline_stop_follows_work_that_changed_out_of_view(cx: &mut TestAppContext) {
    for (covered, cover) in [("veil", Cover::Veil), ("tab", Cover::Tab)] {
        for key in ["escape", "ctrl-c"] {
            for busy in [false, true] {
                for internal in [false, true] {
                    for reattached in [false, true] {
                        let mut app = cx.new_app();
                        let mut h = opened(&mut app, if busy { idle() } else { running() });
                        h.present();
                        let uncover = h.cover(cover);
                        if reattached {
                            cut(&mut h, false);
                            h.attach(if busy { running() } else { idle() });
                        } else {
                            h.send(if busy {
                                turn_one_started()
                            } else {
                                turn_one_done()
                            });
                        }
                        assert_eq!(h.read(|v, _| v.transcript().turn().is_some()), busy);
                        cut(&mut h, internal);
                        uncover(&mut h);
                        assert!(h.editor_focused());
                        keys(h.cx, key);
                        assert_eq!(
                            h.has_element("offline-stop"),
                            busy,
                            "{covered} {key} {internal} {reattached}"
                        );
                        assert!(h.sent().is_empty());
                        app.quit();
                    }
                }
            }
        }
    }
}

/// Escape can give up on a setting or `/clear` only once it has waited long enough for the chat to say so.
/// A hidden chat isn't drawn, so nothing on screen marks that moment. If the link drops after it, Escape
/// must still explain itself. A change that hasn't waited that long was never offered (R-DBDAA).
#[gpui::test]
fn offline_escape_counts_a_change_that_waited_out_of_view(cx: &mut TestAppContext) {
    let clear = PendingKind::Clear {
        can_give_up: true,
        named: false,
    };
    for kind in [PendingKind::Settings, clear] {
        for cover in [Cover::Veil, Cover::Tab] {
            for (waited, named) in [
                (Duration::from_millis(500), false),
                (Duration::from_secs(5), true),
            ] {
                for internal in [false, true] {
                    let mut app = cx.new_app();
                    let mut h = opened(&mut app, idle());
                    h.present();
                    let uncover = h.cover(cover);
                    h.send(Event::PendingChanged {
                        pending: Some(PendingChange { id: 5, kind }),
                    });
                    advance(h.cx, waited);
                    cut(&mut h, internal);
                    uncover(&mut h);
                    keys(h.cx, "escape");
                    assert_eq!(
                        h.has_element("offline-stop"),
                        named,
                        "{kind:?} {waited:?} {internal}"
                    );
                    assert!(h.sent().is_empty());
                    app.quit();
                }
            }
        }
    }
}

/// An approval covers a permission request but leaves a turn stoppable.
/// Offline Escape must make the same distinction without dispatching either.
#[gpui::test]
fn offline_stop_distinguishes_a_covered_request_from_a_turn(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;
    for busy in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness_with(&mut app, vec![waiting(&[])]);
        h.attach(snapshot(
            vec![],
            turn_one().filter(|_| busy),
            vec![three_way_ask("r1", None)],
        ));
        h.choose();
        h.present();
        cut(&mut h, false);
        let uncover = h.cover(Cover::ApprovalCard);
        keys(h.cx, "escape");
        assert_eq!(h.has_element("offline-stop"), busy);
        uncover(&mut h);
        assert!(h.sent().is_empty());
        app.quit();
    }
}

/// Only the last presented frame can explain the user's intent. A redraw
/// overtaken by the outage must neither invent a stop nor hide one.
#[gpui::test]
fn offline_stop_ignores_an_unpresented_replacement(cx: &mut TestAppContext) {
    for busy in [false, true] {
        let mut app = cx.new_app();
        let mut h = opened(&mut app, if busy { running() } else { idle() });
        h.present();
        h.send(if busy {
            turn_one_done()
        } else {
            turn_one_started()
        });
        test_support::redraw(h.cx);
        assert_eq!(h.read(|v, _| v.escape_shows_a_queued_prompt()), None);
        cut(&mut h, false);
        keys(h.cx, "escape");
        assert_eq!(h.has_element("offline-stop"), busy);
        assert!(h.sent().is_empty());
        app.quit();
    }
}

/// An early draw still gets its callback if the frame request replaces it.
/// An idle chat that stayed idle on screen must not claim Escape failed.
#[gpui::test]
fn offline_stop_rechecks_a_draw_replaced_during_presentation(cx: &mut TestAppContext) {
    let mut h = opened(cx, idle());
    h.present();
    h.send(turn_one_started());
    test_support::redraw(h.cx);
    assert_eq!(h.read(|v, _| v.escape_shows_a_queued_prompt()), None);
    let view = h.view.clone();
    // As in a platform frame request, no draw intervenes between the
    // change and the callbacks waiting for the frame.
    let callbacks = h.cx.update(|window, cx| {
        view.update(cx, |v, cx| v.deliver_now(turn_one_done(), cx));
        window.simulate_next_frame(cx)
    });
    assert!(callbacks > 0);
    test_support::redraw(h.cx);
    cut(&mut h, false);
    keys(h.cx, "escape ctrl-c");
    assert!(!h.has_element("offline-stop"));
    assert!(h.sent().is_empty());
}

/// The queue can still list a prompt the user already asked for. The next
/// Escape was offered the turn, so losing the link must explain that press.
#[gpui::test]
fn offline_stop_skips_an_already_requested_prompt(cx: &mut TestAppContext) {
    let mut h = opened(cx, holding(running(), &["waiting"]));
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    h.present();
    cut(&mut h, false);
    keys(h.cx, "escape");
    assert!(h.has_element("offline-stop"));
    assert!(h.sent().is_empty());
}

/// A permission or setting alone was never a Ctrl+C target. Only Escape
/// should explain the failed attempt, even after automatic retries run out.
#[gpui::test]
fn offline_stop_over_a_request_or_change_is_escape_only(cx: &mut TestAppContext) {
    for state in [
        snapshot(vec![], None, vec![three_way_ask("r1", None)]),
        pending(5, PendingKind::Settings),
    ] {
        let mut app = cx.new_app();
        let mut h = opened(&mut app, state.clone());
        for (fault, ms) in (1..).zip(RUNGS) {
            h.undecodable();
            h.restart_after(fault, ms);
            h.attach(state.clone());
        }
        h.choose();
        advance(h.cx, Duration::from_secs(2));
        h.present();
        h.undecodable();
        h.ended_on_the_undecodable_band();
        keys(h.cx, "ctrl-c");
        assert!(!h.has_element("offline-stop"));
        keys(h.cx, "escape");
        assert!(h.has_element("offline-stop"));
        app.quit();
    }
}

/// A reused ID alone is insufficient to identify a request or turn. In contrast
/// the Settings ID can advance without releasing the wait Escape named.
#[gpui::test]
fn stops_follow_the_target_across_both_kinds_of_break(cx: &mut TestAppContext) {
    for internal in [false, true] {
        for target in [
            StopTarget::Turn { turn: 1 },
            StopTarget::Request {
                request_id: "r1".into(),
            },
            StopTarget::Pending { id: 5 },
        ] {
            let state = |changed: bool| match &target {
                StopTarget::Turn { .. } => {
                    let mut turn = turn_one().unwrap();
                    if changed {
                        turn.started_at_ms = 42;
                    }
                    snapshot(vec![], Some(turn), vec![])
                }
                StopTarget::Request { .. } => {
                    let mut ask = three_way_ask("r1", None);
                    if changed {
                        ask.title = "Something else".into();
                    }
                    snapshot(vec![], None, vec![ask])
                }
                StopTarget::Pending { .. } => {
                    pending(if changed { 6 } else { 5 }, PendingKind::Settings)
                }
                _ => unreachable!(),
            };
            let mut app = cx.new_app();
            let mut h = opened(&mut app, state(false));
            advance(h.cx, Duration::from_secs(2));
            h.present();
            keys(h.cx, "escape");
            assert_eq!(
                h.sent(),
                [(
                    DirectAgentInput::Stop {
                        target: target.clone()
                    },
                    true
                )]
            );
            cut(&mut h, internal);
            h.attach(state(false));
            note(&mut h, Some(STOP));
            cut(&mut h, false);
            h.attach(state(true));
            note(
                &mut h,
                matches!(target, StopTarget::Pending { .. }).then_some(STOP),
            );
            cut(&mut h, false);
            h.attach(idle());
            note(&mut h, None);
            app.quit();
        }
    }
}

/// Both ways of taking back a message name its ID. Only Escape before its
/// echo can also have stopped a turn. Releasing the queue later ends the note.
#[gpui::test]
fn a_take_back_reports_delivery_without_stopping_again(cx: &mut TestAppContext) {
    for internal in [false, true] {
        for sending in [false, true] {
            for outcome in [
                PromptState::Waiting,
                PromptState::Sent,
                PromptState::TakenBack,
            ] {
                let mut app = cx.new_app();
                let mut h = opened(
                    &mut app,
                    if sending {
                        running()
                    } else {
                        holding(running(), &["mine"])
                    },
                );
                let id = if sending {
                    h.submit("mine");
                    assert_eq!(h.sent(), [send_prompt("mine")]);
                    h.id_of("mine")
                } else {
                    "1".into()
                };
                h.present();
                keys(h.cx, "escape");
                assert_eq!(
                    h.sent(),
                    [if sending {
                        take_back_if_waiting()
                    } else {
                        retract(1)
                    }]
                );
                cut(&mut h, internal);
                match outcome {
                    PromptState::Waiting => {
                        let mut prompts = queue(&["mine"], 1);
                        prompts[0].prompt_id = id;
                        measure_queued(&mut prompts[0]);
                        let state = holding_prompts(running(), prompts);
                        h.attach(state.clone());
                        note(&mut h, Some(QUEUED));
                        assert!(!h.read(|v, _| v.parks_on_switch()));
                        h.remount();
                        h.attach(state);
                        note(&mut h, Some(QUEUED));
                        h.send(queue_updated(&[], 1));
                        note(&mut h, None);
                    }
                    PromptState::Sent => {
                        h.attach(snapshot(
                            vec![echo("mine", Some(id)), turn_one_started()],
                            turn_one(),
                            vec![],
                        ));
                        note(&mut h, Some(if sending { SENT_WITH_STOP } else { SENT }));
                        h.send(turn_one_done());
                        note(&mut h, (!sending).then_some(SENT));
                    }
                    PromptState::TakenBack => {
                        h.attach_taken_back(running(), &id);
                        note(&mut h, None);
                    }
                    _ => unreachable!(),
                }
                app.quit();
            }
        }
    }
}

/// The echo transfers responsibility for the stop out of the outbox. Test
/// both sides of that boundary, with the prompt row missing on reattach.
#[gpui::test]
fn prompt_stops_use_the_newest_sent_record(cx: &mut TestAppContext) {
    for escape in [true, false] {
        for echoed in [true, false] {
            for (open, newer) in [(false, false), (true, false), (true, true)] {
                let mut app = cx.new_app();
                let mut h = opened(&mut app, idle());
                h.submit("mine");
                assert_eq!(h.sent(), [send_prompt("mine")]);
                let id = h.id_of("mine");
                h.present();
                keys(h.cx, if escape { "escape" } else { "ctrl-c" });
                assert_eq!(
                    h.sent(),
                    [stop_prompt(SENT_ID, escape.then_some(IfWaiting::TakeBack))]
                );
                if echoed {
                    h.send(echo("mine", Some(id.clone())));
                    h.send(turn_one_started());
                }
                cut(&mut h, false);
                let mut turn = turn_one().unwrap();
                if newer {
                    turn.turn = 2;
                }
                h.fake().attach();
                h.fake()
                    .output(snapshot(vec![], open.then_some(turn), vec![]));
                let sent = |prompt_id| PromptEntry {
                    turn: None,
                    prompt_id,
                    state: PromptState::Sent,
                    saved: true,
                    read: true,
                };
                let mut record = vec![sent(id)];
                if newer {
                    record.push(sent("later".into()));
                }
                h.fake().output(Event::Prompts {
                    ledger: "test-ledger".into(),
                    accepted: record.len() as u64,
                    record,
                    undelivered: vec![],
                    last: true,
                });
                h.fake().replay_complete();
                let expected = if escape { SENT_WITH_STOP } else { STOP };
                note(&mut h, (open && !newer).then_some(expected));
                app.quit();
            }
        }
    }
}

/// More than one prompt can join the same turn. A later steer mustn't
/// hide an unresolved stop when the reattached transcript lost both rows.
#[gpui::test]
fn a_stop_follows_a_steer_past_a_later_send(cx: &mut TestAppContext) {
    let mut h = opened(cx, steering_turn());
    h.present();
    h.submit("mine");
    let id = h.id_of("mine");
    assert!(matches!(
        h.sent().as_slice(),
        [(
            DirectAgentInput::SendPrompt {
                steer_turn: Some(1),
                ..
            },
            true
        )]
    ));
    h.present();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [stop_prompt(SENT_ID, Some(IfWaiting::TakeBack))]);
    cut(&mut h, false);
    h.fake().attach();
    h.fake().output(steering_turn());
    let joined = |prompt_id| PromptEntry {
        prompt_id,
        turn: Some(1),
        state: PromptState::Sent,
        saved: true,
        read: true,
    };
    h.fake().output(Event::Prompts {
        ledger: "test-ledger".into(),
        accepted: 2,
        record: vec![joined(id), joined("later".into())],
        undelivered: vec![],
        last: true,
    });
    h.fake().replay_complete();
    note(&mut h, Some(SENT_WITH_STOP));
}

/// Ctrl+C explicitly named the older turn if the prompt had to wait. It
/// must never claim that the waiting message was taken back.
#[gpui::test]
fn a_prompt_stop_can_still_name_the_older_turn(cx: &mut TestAppContext) {
    for internal in [false, true] {
        let mut app = cx.new_app();
        let mut h = opened(&mut app, running());
        h.submit("mine");
        assert_eq!(h.sent(), [send_prompt("mine")]);
        h.present();
        keys(h.cx, "ctrl-c");
        assert_eq!(h.sent(), [stop_prompt(SENT_ID, Some(IfWaiting::Turn(1)))]);
        cut(&mut h, internal);
        h.attach_ours(holding(running(), &["mine"]));
        note(&mut h, Some(STOP));
        h.send(turn_one_done());
        note(&mut h, None);
        app.quit();
    }
}

/// A queue report can cross Ctrl+C on the wire. The message may start
/// either side of a break, so its own turn still needs the stop warning.
#[gpui::test]
fn a_queue_report_does_not_settle_a_prompt_stop(cx: &mut TestAppContext) {
    for internal in [false, true] {
        for started in [false, true] {
            let mut app = cx.new_app();
            let mut h = opened(&mut app, running());
            h.submit("mine");
            assert_eq!(h.sent(), [send_prompt("mine")]);
            let id = h.id_of("mine");
            h.present();
            keys(h.cx, "ctrl-c");
            assert_eq!(h.sent(), [stop_prompt(SENT_ID, Some(IfWaiting::Turn(1)))]);
            h.send_ours(queue_updated(&["mine"], 1));
            let start = || Event::TurnStarted {
                turn: 2,
                started_at_ms: 2,
            };
            if started {
                h.send(turn_one_done());
                h.send(queue_updated(&[], 1));
                h.fake().output(echo("mine", Some(id.clone())));
                h.send(start());
            }
            cut(&mut h, internal);
            h.attach(snapshot(
                vec![echo("mine", Some(id)), start()],
                Some(ActiveTurn {
                    turn: 2,
                    started_at_ms: 2,
                    uncertain: false,
                }),
                vec![],
            ));
            note(&mut h, Some(STOP));
            app.quit();
        }
    }
}

/// Escape can take the message back after Ctrl+C asked to stop the older
/// turn. A reply to Escape must not erase the uncertainty about that stop.
#[gpui::test]
fn a_retraction_does_not_settle_the_older_turns_stop(cx: &mut TestAppContext) {
    for internal in [false, true] {
        let mut app = cx.new_app();
        let mut h = opened(&mut app, running());
        h.submit("mine");
        assert_eq!(h.sent(), [send_prompt("mine")]);
        let id = h.id_of("mine");
        h.present();
        keys(h.cx, "ctrl-c");
        assert_eq!(h.sent(), [stop_prompt(SENT_ID, Some(IfWaiting::Turn(1)))]);
        h.send_ours(queue_updated(&["mine"], 1));
        h.present();
        keys(h.cx, "escape");
        assert_eq!(
            h.sent(),
            [(
                DirectAgentInput::Stop {
                    target: StopTarget::Queued {
                        prompt_id: SENT_ID.into()
                    },
                },
                true
            )]
        );
        h.send(Event::QueueUpdated {
            prompts: vec![],
            retracted: Some(id.clone()),
        });
        cut(&mut h, internal);
        h.attach_taken_back(running(), &id);
        note(&mut h, Some(STOP));
        h.send(turn_one_done());
        note(&mut h, None);
        app.quit();
    }
}

/// A snapshot shows an applied clear by conversation number and an applied
/// setting by its advertised value. Waiting changes need no warning either.
#[gpui::test]
fn commands_are_checked_against_the_new_session(cx: &mut TestAppContext) {
    for internal in [false, true] {
        for (command, input, message, kind) in [
            (
                "/model carbon",
                set_config("model", "carbon"),
                MODEL,
                PendingKind::Settings,
            ),
            (
                "/effort high",
                set_config("effort", "high"),
                "The effort change may not have gone through.",
                PendingKind::Settings,
            ),
            (
                "/clear",
                (DirectAgentInput::NewConversation, true),
                "/clear may not have gone through.",
                PendingKind::Clear {
                    named: false,
                    can_give_up: true,
                },
            ),
        ] {
            for pending_now in [false, true] {
                let mut app = cx.new_app();
                let mut h = opened(&mut app, idle());
                h.submit(command);
                assert_eq!(h.sent(), std::slice::from_ref(&input));
                cut(&mut h, internal);
                if pending_now {
                    h.attach(pending(5, kind));
                    note(&mut h, None);
                    h.send(Event::PendingChanged { pending: None });
                } else {
                    h.attach(idle());
                    note(&mut h, Some(message));
                }
                cut(&mut h, false);
                let Event::Snapshot(mut now) = idle() else {
                    unreachable!()
                };
                if !pending_now {
                    now.conversation += 1;
                    now.meta.config_options[0].current = "carbon".into();
                    now.meta.config_options[1].current = "high".into();
                }
                h.attach(Event::Snapshot(now));
                note(&mut h, None);
                app.quit();
            }
        }
    }
}

/// A reconnect can show the attempted model in the strip without confirming that the command took effect.
/// Keep the note until the host reports a pending or current value, even when both displays look alike.
#[gpui::test]
fn an_unverified_pick_does_not_settle_a_setting(cx: &mut TestAppContext) {
    let mut h = opened(cx, idle());
    h.submit("/model carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    cut(&mut h, false);
    let mut meta = settings();
    for option in &mut meta.config_options {
        option.current = "Unknown".into();
    }
    meta.unverified = Some(farhelm_proto::direct_agent::UnverifiedSelection {
        model: "carbon".into(),
        effort: Some("high".into()),
    });
    h.attach(advertising(snapshot(vec![], None, vec![]), meta.clone()));
    assert_eq!(
        h.settings_shown()[0],
        strip::pair("Model", "Gemini 4 Carbon")
    );
    note(&mut h, Some(MODEL));
    meta.config_options[0].pending = Some("carbon".into());
    meta.selection_phase = Some(farhelm_proto::direct_agent::SelectionPhase::NextStart);
    h.send(Event::SessionMetaUpdated(meta));
    note(&mut h, None);
}

/// A missing wait during a turn leaves the setting unresolved (R-ZE9PQ). Even a queue
/// update during the turn doesn't answer a setting. An actual value or an
/// observed pending change does, including one ending at a different value.
#[gpui::test]
fn a_change_during_a_turn_can_still_be_pending(cx: &mut TestAppContext) {
    for queued in [false, true] {
        for applied in [false, true] {
            let mut app = cx.new_app();
            let mut h = opened(&mut app, running());
            h.submit("/model carbon");
            assert_eq!(h.sent(), [set_config("model", "carbon")]);
            if queued {
                h.send(queue_updated(&["next"], 1));
            }
            cut(&mut h, false);
            h.attach(if queued {
                holding(running(), &["next"])
            } else {
                running()
            });
            note(&mut h, Some(MODEL));
            let mut meta = settings();
            if applied {
                meta.config_options[0].current = "carbon".into();
            }
            h.send(Event::SessionMetaUpdated(meta));
            note(&mut h, (!applied).then_some(MODEL));
            h.send(turn_one_done());
            note(&mut h, (!applied).then_some(MODEL));
            h.send(Event::PendingChanged {
                pending: Some(PendingChange {
                    id: 9,
                    kind: PendingKind::Settings,
                }),
            });
            note(&mut h, None);
            h.send(Event::PendingChanged { pending: None });
            cut(&mut h, false);
            h.attach(idle());
            note(&mut h, None);
            app.quit();
        }
    }
}

/// A live answer that didn't give us what we asked for shouldn't turn into
/// a warning about a later, unrelated break in the connection.
#[gpui::test]
fn a_live_outcome_ends_tracking(cx: &mut TestAppContext) {
    let mut h = opened(cx, running());
    h.submit("/model carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    h.send(turn_one_done());
    h.send(Event::SessionMetaUpdated(settings()));
    h.submit("/clear");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    h.fail_clear(8);
    cut(&mut h, false);
    h.attach(idle());
    note(&mut h, None);
}

/// Closing a view is deliberate. Only a break before the switch can
/// interrupt a live stop or setting. A new UI session forgets both.
#[gpui::test]
fn a_switch_preserves_only_interrupted_actions(cx: &mut TestAppContext) {
    for broken in [false, true] {
        let mut app = cx.new_app();
        let mut h = opened(&mut app, running());
        h.submit("/model carbon");
        assert_eq!(h.sent(), [set_config("model", "carbon")]);
        h.present();
        keys(h.cx, "escape");
        assert_eq!(h.sent(), [stop(1)]);
        if broken {
            cut(&mut h, false);
        }
        assert!(!h.read(|v, _| v.parks_on_switch()));
        h.remount();
        h.attach(running());
        let both = format!("{MODEL} {STOP}");
        note(&mut h, broken.then_some(both.as_str()));
        h.helm.break_channel();
        settle(h.cx);
        assert!(h.cx.update(|_, cx| h.session.read(cx).is_retired()));
        h.helm.connect(vec![direct_sessions(), empty_preferences()]);
        settle(h.cx);
        h.session = test_support::current(&h.connection, h.cx).unwrap();
        h.remount();
        h.attach(running());
        note(&mut h, None);
        app.quit();
    }
}

/// Start a model change on a transcript long enough that the editor can
/// stay in view while the agent's answer lands off screen (R-Q76YA).
fn changing_model(cx: &mut TestAppContext, above: bool) -> Harness<'_> {
    let mut h = opened(
        cx,
        advertising(snapshot(vec![long_reply(100)], None, vec![]), settings()),
    );
    if above {
        keys(h.cx, "shift-pageup");
    }
    h.submit("/model carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    let (offset, extent) = h.scroll();
    assert!(extent > px(0.));
    assert_eq!(offset > -extent, above);
    assert_eq!(h.read(|v, _| v.following()), !above);
    h
}

/// Finishing a recording can race the end of a setting wait. The two
/// messages must survive the same frame even if no refusal came by name.
#[gpui::test]
fn a_recording_keeps_the_unconfirmed_setting_note(cx: &mut TestAppContext) {
    let mut h = changing_model(cx, true);
    h.type_in("draft");
    let upload = h.voice_upload("Listen");
    h.send(Event::PendingChanged {
        pending: Some(PendingChange {
            id: 5,
            kind: PendingKind::Settings,
        }),
    });
    assert!(!h.read(|v, _| v.following()));
    h.send(Event::PendingChanged { pending: None });
    upload.answer(Ok("/srv/one.wav".into()));
    h.present();
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some(SETTING_UNCONFIRMED_TEXT)
    );
    assert!(h.has_element(VOICE_NOTE_ID));
}

/// A lone setting is removed when refused. Its escaped reason must still
/// reach the editor, even above the fold. General warnings have no such
/// connection to our input, and a new run has none to the old refusal.
#[gpui::test]
fn a_setting_refusal_reaches_the_editor_without_moving_the_reader(cx: &mut TestAppContext) {
    for above in [false, true] {
        let mut app = cx.new_app();
        let mut h = changing_model(&mut app, above);
        let offset = h.scroll().0;
        let warning = || Event::Notice {
            kind: NoticeKind::Warning,
            text: "unrelated".into(),
        };
        h.send(warning());
        h.present();
        assert_eq!(test_support::label(h.cx, REFUSAL_ID), None);
        h.send(Event::Notice {
            kind: NoticeKind::InputRefused,
            text: "busy\u{202e}".into(),
        });
        h.present();
        assert_eq!(
            test_support::label(h.cx, REFUSAL_ID).as_deref(),
            Some("busy<U+202E>")
        );
        h.send(warning());
        h.present();
        assert_eq!(
            test_support::label(h.cx, REFUSAL_ID).as_deref(),
            Some("busy<U+202E>")
        );
        if above {
            assert_eq!(h.scroll().0, offset);
        }
        cut(&mut h, false);
        h.attach(of_run(FailedRun::Id([8; 16]), idle()));
        assert_eq!(test_support::label(h.cx, REFUSAL_ID), None);
        note(&mut h, None);
        app.quit();
    }
}

/// Ending the wait, even with Escape, doesn't establish whether the change
/// took effect. Only a reader away from the latest output needs the hint.
/// A fresh run must not direct them to the previous one's warnings.
#[gpui::test]
fn a_setting_wait_can_end_out_of_sight(cx: &mut TestAppContext) {
    for (above, escape) in [(false, false), (true, false), (true, true)] {
        let mut app = cx.new_app();
        let mut h = changing_model(&mut app, above);
        h.send(Event::PendingChanged {
            pending: Some(PendingChange {
                id: 5,
                kind: PendingKind::Settings,
            }),
        });
        advance(h.cx, Duration::from_secs(2));
        h.present();
        assert_eq!(
            test_support::label(h.cx, ACTIVITY_LINE_ID).as_deref(),
            Some("Waiting for the agent to confirm a setting")
        );
        if escape {
            assert!(h.editor_focused());
            keys(h.cx, "escape");
            assert_eq!(
                h.sent(),
                [(
                    DirectAgentInput::Stop {
                        target: StopTarget::Pending { id: 5 }
                    },
                    true
                )]
            );
        }
        let offset = h.scroll().0;
        assert_eq!(test_support::label(h.cx, REFUSAL_ID), None);
        h.send(Event::PendingChanged { pending: None });
        h.present();
        assert_eq!(
            test_support::label(h.cx, REFUSAL_ID).as_deref(),
            above.then_some(SETTING_UNCONFIRMED_TEXT)
        );
        if above {
            assert_eq!(h.scroll().0, offset);
        }
        cut(&mut h, false);
        h.attach(of_run(FailedRun::Id([8; 16]), idle()));
        assert_eq!(test_support::label(h.cx, REFUSAL_ID), None);
        app.quit();
    }
}

/// A switch back to the displayed model does not need a warning when the
/// wait ends. Neither does a switch the agent confirmed during the wait.
#[gpui::test]
fn the_displayed_model_needs_no_hint_after_the_wait(cx: &mut TestAppContext) {
    for switch_back in [false, true] {
        let mut app = cx.new_app();
        let mut h = changing_model(&mut app, true);
        if switch_back {
            h.submit("/model neon");
            assert_eq!(h.sent(), [set_config("model", "neon")]);
        }
        h.send(Event::PendingChanged {
            pending: Some(PendingChange {
                id: 5,
                kind: PendingKind::Settings,
            }),
        });
        if !switch_back {
            let mut meta = settings();
            meta.config_options[0].current = "carbon".into();
            h.send(Event::SessionMetaUpdated(meta));
        }
        assert!(!h.read(|v, _| v.following()));
        h.send(Event::PendingChanged { pending: None });
        h.present();
        assert_eq!(test_support::label(h.cx, REFUSAL_ID), None);
        app.quit();
    }
}

/// A refused clear names the action. A generic refusal names neither
/// outstanding setting. Keep the host's words escaped and after our own.
/// On reconnect the note takes over, so the editor must retire its copy.
#[gpui::test]
fn refusal_text_survives_the_rebuilt_transcript(cx: &mut TestAppContext) {
    let mut h = opened(cx, idle());
    h.submit("/clear");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    h.send(Event::ClearRefused {
        text: clear_refused("busy\u{202e}"),
    });
    cut(&mut h, false);
    h.attach(idle());
    note(&mut h, Some("/clear was refused: busy<U+202E>"));
    h.choose();
    test_support::select_all_text(h.cx);
    h.submit("go");
    assert_eq!(h.sent(), [send_prompt("go")]);
    note(&mut h, None);
    h.send_ours(user_prompt("go"));
    h.send(turn_one_started());
    h.submit("/model carbon");
    h.submit("/effort high");
    assert_eq!(
        h.sent(),
        [set_config("model", "carbon"), set_config("effort", "high")]
    );
    h.send(Event::Notice {
        kind: NoticeKind::InputRefused,
        text: "unsafe\u{202e}".into(),
    });
    h.present();
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some("unsafe<U+202E>")
    );
    cut(&mut h, false);
    h.attach(running());
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID),
        None,
        "only the reconnect note quotes it"
    );
    note(
        &mut h,
        Some(
            "The model change may not have gone through. The effort change may not have gone through. An action was refused: unsafe<U+202E>",
        ),
    );
    h.choose();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [stop(1)]);
    note(&mut h, None);
    h.send(turn_one_done());
    cut(&mut h, false);
    h.attach(idle());
    note(&mut h, None);
}

/// A refused command must leave both the note and the local refusal
/// visible. Changing another option doesn't acknowledge the warning either.
#[gpui::test]
fn only_a_sent_change_of_the_same_setting_replaces_it(cx: &mut TestAppContext) {
    let mut h = opened(cx, running());
    h.submit("/model carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    cut(&mut h, false);
    h.attach(running());
    h.choose();
    h.submit("/clear");
    assert!(h.has_element(CLEAR_REFUSAL_ID));
    note(&mut h, Some(MODEL));
    test_support::select_all_text(h.cx);
    h.submit("/effort high");
    assert_eq!(h.sent(), [set_config("effort", "high")]);
    note(&mut h, Some(MODEL));
    h.submit("/model carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    note(&mut h, None);
}

/// Once the idle host has shown that it isn't waiting for the model, a
/// subsequent effort change can't answer the missing model command.
#[gpui::test]
fn a_later_effort_wait_does_not_answer_a_lost_model_change(cx: &mut TestAppContext) {
    let mut h = opened(cx, idle());
    h.submit("/model carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    cut(&mut h, false);
    h.attach(idle());
    note(&mut h, Some(MODEL));
    h.choose();
    h.submit("/effort high");
    assert_eq!(h.sent(), [set_config("effort", "high")]);
    h.send(Event::PendingChanged {
        pending: Some(PendingChange {
            id: 9,
            kind: PendingKind::Settings,
        }),
    });
    note(&mut h, Some(MODEL));
    h.send(Event::PendingChanged { pending: None });
    note(&mut h, Some(MODEL));
}

/// The displayed model can lag both commands. If only the first reaches
/// the host, the old display was no evidence that the second succeeded.
#[gpui::test]
fn switching_back_before_the_first_model_reply_can_be_interrupted(cx: &mut TestAppContext) {
    let mut h = opened(cx, idle());
    h.submit("/model carbon");
    h.submit("/model neon");
    assert_eq!(
        h.sent(),
        [set_config("model", "carbon"), set_config("model", "neon")]
    );
    h.send(Event::SessionMetaUpdated(settings()));
    cut(&mut h, false);
    let mut meta = settings();
    meta.config_options[0].current = "carbon".into();
    h.attach(advertising(snapshot(vec![], None, vec![]), meta));
    note(&mut h, Some(MODEL));
}

/// The first reconnect can't settle a change hidden by the turn. Switching
/// back then losing the second command still needs its own warning.
#[gpui::test]
fn switching_back_while_the_turn_hides_the_first_change(cx: &mut TestAppContext) {
    let mut h = opened(cx, running());
    h.submit("/model carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    cut(&mut h, false);
    h.attach(running());
    note(&mut h, Some(MODEL));
    h.choose();
    h.submit("/model neon");
    assert_eq!(h.sent(), [set_config("model", "neon")]);
    note(&mut h, None);
    cut(&mut h, false);
    let mut meta = settings();
    meta.config_options[0].current = "carbon".into();
    h.attach(advertising(snapshot(vec![], None, vec![]), meta));
    note(&mut h, Some(MODEL));
}

/// An old effort wait can become visible again when a turn ends. It
/// predates the model command even if it wasn't visible at dispatch.
#[gpui::test]
fn a_wait_hidden_by_a_turn_cannot_answer_a_new_setting(cx: &mut TestAppContext) {
    let mut h = opened(cx, pending(5, PendingKind::Settings));
    h.send(turn_one_started());
    h.send(Event::PendingChanged { pending: None });
    h.submit("/model carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    cut(&mut h, false);
    h.attach(running());
    note(&mut h, Some(MODEL));
    h.send(turn_one_done());
    h.send(Event::PendingChanged {
        pending: Some(PendingChange {
            id: 5,
            kind: PendingKind::Settings,
        }),
    });
    note(&mut h, Some(MODEL));
    h.send(Event::PendingChanged { pending: None });
    note(&mut h, Some(MODEL));
}

/// A rebuilt supervisor can forget a wait it showed before saving it.
/// After an idle snapshot that number can belong to our new command.
#[gpui::test]
fn a_rebuilt_run_can_reuse_a_wait_after_an_idle_snapshot(cx: &mut TestAppContext) {
    let mut h = opened(cx, pending(5, PendingKind::Settings));
    cut(&mut h, false);
    h.attach(idle());
    note(&mut h, None);
    h.submit("/model carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    cut(&mut h, false);
    h.attach(pending(5, PendingKind::Settings));
    note(&mut h, None);
}

/// A queued take-back that lost the race to delivery stays worth knowing
/// even after the agent exits. Only our own Restart acknowledges it.
#[gpui::test]
fn a_delivered_message_outlives_the_run(cx: &mut TestAppContext) {
    for restart_here in [false, true] {
        let mut app = cx.new_app();
        let mut h = opened(&mut app, holding(running(), &["mine"]));
        keys(h.cx, "escape");
        assert_eq!(h.sent(), [retract(1)]);
        cut(&mut h, false);
        h.attach(snapshot(
            vec![
                echo("mine", Some("1".into())),
                Event::Exited {
                    code: Some(0),
                    signal: None,
                },
            ],
            None,
            vec![],
        ));
        note(&mut h, Some(SENT));
        if restart_here {
            h.cx.update(|_, cx| crate::session_list::restart::send("s1", true, cx));
            assert!(h.cx.update(|_, cx| crate::session_list::restart::in_flight("s1", cx)));
        }
        h.remount();
        h.attach(of_run(FailedRun::Id([8; 16]), idle()));
        note(&mut h, (!restart_here).then_some(SENT));
        app.quit();
    }
}

/// Force the maximum two lines in the layout fixtures. The accessible
/// name still needs the entire reason after reconnecting.
pub(super) fn with_refusal(h: &mut Harness<'_>) {
    // A bare InputRefused could be a permission answer. Give it a real
    // outstanding stop, leaving the layout fixture's draft untouched.
    h.sent();
    h.present();
    assert!(h.editor_focused());
    h.read(|view, _| view.stop_for_layout());
    assert_eq!(h.sent(), [stop(1)]);
    let text = "The host refused this operation. ".repeat(20);
    h.send(Event::Notice {
        kind: NoticeKind::InputRefused,
        text: text.clone(),
    });
    cut(h, false);
    h.attach(running());
    h.choose();
    assert!(
        test_support::label(h.cx, ACTION_NOTE_ID)
            .unwrap()
            .contains(text.trim())
    );
    assert!(h.editor_focused());
}

/// A message, a clear, or taking back another queued prompt acknowledges
/// the previous note. None should have to wait for the new action's reply.
#[gpui::test]
fn another_send_dismisses_the_note_at_once(cx: &mut TestAppContext) {
    for (command, input) in [
        ("go", send_prompt("go")),
        ("/clear", (DirectAgentInput::NewConversation, true)),
        ("", retract(1)),
    ] {
        let mut app = cx.new_app();
        let mut h = opened(&mut app, idle());
        h.submit("/model carbon");
        assert_eq!(h.sent(), [set_config("model", "carbon")]);
        cut(&mut h, false);
        h.attach(if command.is_empty() {
            holding(running(), &["other"])
        } else {
            idle()
        });
        h.choose();
        note(&mut h, Some(MODEL));
        if command.is_empty() {
            keys(h.cx, "escape");
        } else {
            h.submit(command);
        }
        assert_eq!(h.sent(), [input]);
        note(&mut h, None);
        app.quit();
    }
}

/// Starting another turn can hide a wait (R-ZE9PQ). Sending the next
/// prompt need not give the viewer an idle event.
#[gpui::test]
fn starting_another_turn_does_not_answer_a_setting(cx: &mut TestAppContext) {
    for (idle_first, queued) in [(true, false), (false, true), (false, false)] {
        let mut app = cx.new_app();
        let mut h = opened(&mut app, if idle_first { idle() } else { running() });
        h.submit("/model carbon");
        assert_eq!(h.sent(), [set_config("model", "carbon")]);
        if idle_first {
            h.send(Event::PendingChanged {
                pending: Some(PendingChange {
                    id: 6,
                    kind: PendingKind::Settings,
                }),
            });
        } else if queued {
            h.send(queue_updated(&["later"], 1));
            h.send(turn_one_done());
            h.send(queue_updated(&[], 1));
        } else {
            h.send(Event::TurnFinished {
                turn: 1,
                stop_reason: StopReason::Superseded,
                finished_at_ms: Some(1),
            });
        }
        // Deliver the host's step in order, without the ordinary fake's
        // intervening save between the prompt and its TurnStarted.
        h.fake().output(echo("later", Some("1".into())));
        h.send(Event::TurnStarted {
            turn: 2,
            started_at_ms: 2,
        });
        if idle_first {
            h.send(Event::PendingChanged { pending: None });
        }
        let now = Some(ActiveTurn {
            turn: 2,
            started_at_ms: 2,
            uncertain: false,
        });
        assert_eq!(h.read(|v, _| v.transcript().turn()), now);
        cut(&mut h, false);
        h.attach(advertising(snapshot(vec![], now, vec![]), settings()));
        note(&mut h, Some(MODEL));
        app.quit();
    }
}

/// Even if we haven't seen the prompt echoed yet, the host may already
/// be in its turn. A different answer at the end retires the change.
#[gpui::test]
fn a_setting_can_outrun_the_prompt_echo(cx: &mut TestAppContext) {
    let mut h = opened(cx, idle());
    h.submit("go");
    h.submit("/model carbon");
    assert_eq!(h.sent(), [send_prompt("go"), set_config("model", "carbon")]);
    h.send_ours(user_prompt("go"));
    h.send(turn_one_started());
    h.send(turn_one_done());
    h.send(Event::SessionMetaUpdated(settings()));
    cut(&mut h, false);
    h.attach(idle());
    note(&mut h, None);
}

/// The old wait might end before the host even sees a second command.
/// Its answer must not acknowledge the new one.
#[gpui::test]
fn a_previous_pending_setting_cannot_answer_a_new_one(cx: &mut TestAppContext) {
    for reconnect_during_wait in [None, Some(5), Some(4)] {
        let mut app = cx.new_app();
        let mut h = opened(&mut app, pending(5, PendingKind::Settings));
        h.submit("/model carbon");
        assert_eq!(h.sent(), [set_config("model", "carbon")]);
        if let Some(id) = reconnect_during_wait {
            cut(&mut h, false);
            h.attach(pending(id, PendingKind::Settings));
            note(&mut h, Some(MODEL));
        }
        h.send(Event::PendingChanged { pending: None });
        cut(&mut h, false);
        h.attach(idle());
        note(&mut h, Some(MODEL));
        app.quit();
    }
}

/// An unrelated refusal doesn't make a note. If both an action and a
/// permission choice could have prompted the refusal, neither gets the blame.
#[gpui::test]
fn a_refusal_may_answer_a_permission(cx: &mut TestAppContext) {
    for changing in [false, true] {
        let mut app = cx.new_app();
        let mut h = opened(&mut app, running());
        if changing {
            h.submit("/model carbon");
            assert_eq!(h.sent(), [set_config("model", "carbon")]);
        }
        h.send(Event::PermissionRequested(three_way_ask("r1", None)));
        h.present();
        assert!(test_support::drawn(h.cx, ASK_BAR_ID));
        advance(h.cx, ASK_GUARD);
        keyboard(&mut h, "alt-1", false);
        assert_eq!(h.sent(), [answered("r1", "o-once")]);
        h.send(Event::Notice {
            kind: NoticeKind::InputRefused,
            text: "busy".into(),
        });
        h.present();
        assert_eq!(
            test_support::label(h.cx, REFUSAL_ID),
            None,
            "the permission answer could have been refused"
        );
        cut(&mut h, false);
        h.attach(running());
        note(
            &mut h,
            changing.then_some(
                "The model change may not have gone through. An action was refused: busy",
            ),
        );
        app.quit();
    }
}

/// Only one action could have prompted this refusal. Preserve the
/// reason instead of guessing, and forget it on a send before the break.
#[gpui::test]
fn a_live_refusal_does_not_leave_a_spurious_warning(cx: &mut TestAppContext) {
    for stop_turn in [false, true] {
        for sent in [false, true] {
            let mut app = cx.new_app();
            let mut h = opened(&mut app, if stop_turn { running() } else { idle() });
            if stop_turn {
                keys(h.cx, "escape");
                assert_eq!(h.sent(), [stop(1)]);
            } else {
                h.submit("/model carbon");
                assert_eq!(h.sent(), [set_config("model", "carbon")]);
            }
            h.send(Event::Notice {
                kind: NoticeKind::InputRefused,
                text: "busy".into(),
            });
            if sent {
                h.submit("go");
                assert_eq!(h.sent(), [send_prompt("go")]);
            }
            cut(&mut h, false);
            h.attach(if stop_turn { running() } else { idle() });
            note(&mut h, (!sent).then_some("An action was refused: busy"));
            app.quit();
        }
    }
}

/// On the first reattach the host confirms the wait. If that stream
/// breaks before its replay marker, the next view must still check it.
#[gpui::test]
fn a_second_drop_during_catch_up_survives_switching(cx: &mut TestAppContext) {
    let mut h = opened(cx, idle());
    h.submit("/model carbon");
    assert_eq!(h.sent(), [set_config("model", "carbon")]);
    cut(&mut h, false);
    h.fake().attach();
    h.send(pending(5, PendingKind::Settings));
    assert!(!h.read(|v, _| v.is_live()));
    h.fake().drop_link();
    settle(h.cx);
    assert!(h.read(|v, _| v.reconnecting()));
    h.remount();
    h.attach(idle());
    note(&mut h, Some(MODEL));
}

/// The first evidence of delivery can come from another run. The old
/// prompt record travels with the conversation even though its turns don't.
#[gpui::test]
fn the_replacement_can_report_delivery(cx: &mut TestAppContext) {
    let mut h = opened(cx, holding(running(), &["mine"]));
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    cut(&mut h, false);
    h.attach(of_run(
        FailedRun::Id([8; 16]),
        snapshot(vec![echo("mine", Some("1".into()))], None, vec![]),
    ));
    note(&mut h, Some(SENT));
}

/// Escape on the sending row and on the resulting turn both asked to
/// stop the same work. Only one stop sentence should use the limited space.
#[gpui::test]
fn stopping_the_same_prompt_twice_says_it_once(cx: &mut TestAppContext) {
    let mut h = opened(cx, idle());
    h.submit("mine");
    assert_eq!(h.sent(), [send_prompt("mine")]);
    let id = h.id_of("mine");
    h.present();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [take_back_if_waiting()]);
    h.send(echo("mine", Some(id.clone())));
    h.send(turn_one_started());
    h.present();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [stop(1)]);
    cut(&mut h, false);
    h.attach(snapshot(
        vec![echo("mine", Some(id)), turn_one_started()],
        turn_one(),
        vec![],
    ));
    note(&mut h, Some(SENT_WITH_STOP));
}

/// Name each message in a series of take-backs separately and lead
/// with how many share each outcome, before a long quote can hide it.
#[gpui::test]
fn several_take_backs_share_one_note(cx: &mut TestAppContext) {
    for waiting in [false, true] {
        let mut app = cx.new_app();
        let mut h = opened(&mut app, holding(running(), &["first", "second"]));
        for id in [2, 1] {
            h.present();
            keys(h.cx, "escape");
            assert_eq!(h.sent(), [retract(id)]);
        }
        cut(&mut h, false);
        if waiting {
            h.attach(holding(running(), &["first", "second"]));
            note(&mut h, Some("2 messages are still queued: second · first"));
        } else {
            h.attach(snapshot(
                vec![
                    echo("first", Some("1".into())),
                    echo("second", Some("2".into())),
                ],
                None,
                vec![],
            ));
            note(
                &mut h,
                Some("2 messages already went to the agent: second · first"),
            );
        }
        app.quit();
    }
}

/// Stop can beat the host's first word about a compaction. Metadata about
/// something else must not settle it. Only the host naming the request can,
/// and a refused request leaves no stop to claim another action's refusal.
#[gpui::test]
fn an_early_compact_stop_waits_for_its_own_request(cx: &mut TestAppContext) {
    for refused in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.open_menu(compact_menu(), "/co");
        h.menu_stands_still();
        h.click_row(&slash::row_id(&Entry::Builtin(Builtin::Compact)));
        let id = only_compact(&mut h);
        h.present();
        assert!(h.editor_focused());
        keys(h.cx, "escape");
        assert_eq!(
            h.sent(),
            [(
                DirectAgentInput::Stop {
                    target: StopTarget::Compact {
                        request_id: id.clone()
                    }
                },
                true
            )]
        );
        h.send(Event::SessionMetaUpdated(compact_menu()));
        let state = if refused {
            h.send(Event::CompactRefused {
                request_id: id.clone(),
                text: "A form is waiting.".into(),
            });
            h.send(Event::Notice {
                kind: NoticeKind::InputRefused,
                text: "busy".into(),
            });
            compact_menu()
        } else {
            let state = compact_state(&id, CompactStatus::Running);
            h.send(Event::SessionMetaUpdated(state.clone()));
            state
        };
        cut(&mut h, false);
        h.attach(advertising(snapshot(vec![], None, vec![]), state));
        note(&mut h, (!refused).then_some(STOP));
        if !refused {
            h.send(Event::SessionMetaUpdated(compact_state(
                &id,
                CompactStatus::Stopped,
            )));
            note(&mut h, None);
        }
        app.quit();
    }
}
