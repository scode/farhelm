//! Messages typed during `/clear` belong to the very next conversation on this run. A reconnect can
//! miss that conversation entirely. Check both the editor and the wire (R-ATSYP, R-A70GF).

use super::super::view::{SKIPPED_ID, SKIPPED_ROW_ID};
use super::*;

/// Model a clear on either side of the switch (`named`, R-BWGME). An older supervisor
/// could still allow cancellation after switching, so only `named` tells the app
/// whether the host can take a prompt for the new conversation.
fn clear(named: bool) -> PendingChange {
    PendingChange {
        id: if named { 6 } else { 5 },
        kind: PendingKind::Clear {
            can_give_up: true,
            named,
        },
    }
}

/// A nonzero count lets a test distinguish the same conversation from a return to an older checkpoint.
const OLD: u64 = 3;

/// A snapshot with no rows to infer a clear from. Only the run, conversation number and pending step count.
fn conversation(number: u64, pending: Option<PendingChange>) -> DirectAgentOutput {
    let DirectAgentOutput::Snapshot(mut state) = snapshot(Vec::new(), None, Vec::new()) else {
        unreachable!()
    };
    state.conversation = number;
    state.pending = pending;
    DirectAgentOutput::Snapshot(state)
}

/// Drop the attachment without giving it a last event. The next snapshot is the first word on the clear.
fn reconnect(h: &mut Harness<'_>, next: DirectAgentOutput) {
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(next);
}

/// Stop just after dispatch. Until the first pending change comes back only this viewer knows to hold a send.
fn start_clear(h: &mut Harness<'_>) {
    h.attach(conversation(OLD, None));
    h.choose();
    assert!(h.editor_focused());
    h.submit("/clear");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(h.draft_text(), "");
}

/// A missing wire input could also mean the editor refused the send. Check that the app took it and showed it.
fn submit_held(h: &mut Harness<'_>, text: &str) {
    assert!(h.editor_focused());
    h.submit(text);
    assert!(h.sent().is_empty(), "sent {text} to the old conversation");
    assert_eq!(h.draft_text(), "");
    assert!(h.painted().1.contains(&format!("{text}  sending…")));
}

/// The last setting's start and finish can reach the viewer after it asked to clear.
/// Neither answers the clear. Releasing the hold on either would send the next
/// message to the old conversation if the host refused the clear.
#[gpui::test]
fn a_late_setting_cannot_release_the_hold_for_clear(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    start_clear(&mut h);
    submit_held(&mut h, "first");
    h.send(DirectAgentOutput::PendingChanged {
        pending: Some(PendingChange {
            id: 4,
            kind: PendingKind::Settings,
        }),
    });
    submit_held(&mut h, "second");
    h.send(DirectAgentOutput::PendingChanged { pending: None });
    submit_held(&mut h, "third");
    assert_eq!(h.in_flight(), ["first", "second", "third"]);
    h.send(DirectAgentOutput::PendingChanged {
        pending: Some(clear(false)),
    });
    reconnect(&mut h, conversation(OLD + 1, None));
    assert_eq!(
        h.sent(),
        [
            hold_prompt("first"),
            hold_prompt("second"),
            send_prompt("third")
        ]
    );
}

/// The user can press Enter before the app hears that the host is opening a conversation. Neither that
/// news nor another look at the same conversation releases a message. The complete catch-up for the next
/// count on this run releases both once, in order, as one group, so that the agent reads the second with
/// the first instead of after answering it. New input then goes straight through even while the host is
/// still applying the new conversation's settings.
#[gpui::test]
fn a_clear_releases_messages_only_into_the_new_conversation(cx: &mut TestAppContext) {
    for pending in [None, Some(clear(true))] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        start_clear(&mut h);
        submit_held(&mut h, "first");
        let first = h.id_of("first");
        h.send(DirectAgentOutput::PendingChanged {
            pending: Some(clear(false)),
        });
        submit_held(&mut h, "second");
        let second = h.id_of("second");

        reconnect(&mut h, conversation(OLD, Some(clear(false))));
        assert!(h.sent().is_empty());
        assert_eq!(h.in_flight(), ["first", "second"]);
        assert_eq!(h.draft_text(), "");

        // The snapshot names the right conversation, but a send still needs the record's ledger and count.
        h.fake().drop_proven_link();
        settle(h.cx);
        let next = conversation(OLD + 1, pending);
        let DirectAgentOutput::Snapshot(state) = &next else {
            unreachable!()
        };
        let record = saved_record(state);
        h.fake().attach();
        h.fake().output(next);
        settle(h.cx);
        assert!(h.sent().is_empty());
        h.fake().output(record);
        settle(h.cx);
        assert!(!h.read(|view, _| view.is_live()));
        assert!(h.sent().is_empty(), "replay has not ended");
        h.fake().replay_complete();
        h.present();
        assert_eq!(h.sent(), [hold_prompt("first"), send_prompt("second")]);
        assert_eq!(h.sent_ids, [first, second]);
        assert!(h.editor_focused());
        h.submit("third");
        assert_eq!(h.sent(), [send_prompt("third")]);
        app.quit();
    }
}

/// Another window cleared again while this one was away. The first snapshot back skips the
/// intended conversation altogether. Both messages must come back once, with an explanation
/// even beside a newer draft or after only the count of messages in history remains.
#[gpui::test]
fn a_reattach_past_the_intended_conversation_returns_both_messages(cx: &mut TestAppContext) {
    for occupied in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(conversation(OLD, Some(clear(false))));
        h.choose();
        h.attach_file(real_file(), "/srv/notes");
        assert_eq!(h.read(|view, _| view.chips()), ["/srv/notes"]);
        submit_held(&mut h, "first");
        assert!(h.read(|view, _| view.chips()).is_empty());
        submit_held(&mut h, "second");
        if occupied {
            assert!(h.editor_focused());
            h.type_in("new draft");
            assert_eq!(h.draft_text(), "new draft");
        }
        assert_eq!(h.in_flight(), ["first", "second"]);

        // Replaying the same snapshot again gives a stray hold another chance to send or
        // duplicate a return. Check both the wire and the recovered copies on each visit.
        for _ in 0..2 {
            reconnect(&mut h, conversation(OLD + 2, None));
            assert!(h.read(|view, _| view.is_live() && !view.is_inert()));
            h.present();
            assert!(h.sent().is_empty());
            assert!(h.in_flight().is_empty());
            let Some((Some(gpui::Role::Label), Some(note))) = h.exposed(NOTE_ID) else {
                panic!("missing prompt recovery note");
            };
            let Some((Some(gpui::Role::Label), Some(reason))) = h.exposed(SKIPPED_ID) else {
                panic!("missing skipped conversation explanation");
            };
            assert_eq!(
                reason,
                "2 prompts weren't sent because the conversation changed again."
            );
            if occupied {
                assert_eq!(h.draft_text(), "new draft");
                assert!(h.read(|view, _| view.chips()).is_empty());
                assert_eq!(h.history(), ["first", "second"]);
                assert!(note.contains("first") && note.contains("1 other"), "{note}");
                assert!(!h.has_element(super::super::view::MISSING_FILES_ID));
                assert!(h.editor_focused());
                keys(h.cx, "up up");
                assert_eq!(h.draft_text(), "first");
                assert_eq!(h.read(|v, _| v.chips()), ["/srv/notes"]);
                keys(h.cx, "down down");
                assert_eq!(h.draft_text(), "new draft");
                assert!(h.read(|v, _| v.chips()).is_empty());
                assert!(h.sent().is_empty());
            } else {
                assert_eq!(h.draft_text(), "first");
                assert_eq!(h.read(|view, _| view.chips()), ["/srv/notes"]);
                assert_eq!(h.history(), ["second"]);
                assert!(
                    note.starts_with("This prompt is back in the editor. 1 more"),
                    "{note}"
                );
                assert!(!h.has_element(super::super::view::MISSING_FILES_ID));
            }
        }
        if !occupied {
            assert!(h.editor_focused());
            keys(h.cx, "ctrl-c");
            // The original chip was 0. Removing the restored chip retires the editor note.
            assert!(h.has_element("direct-agent-chip-1"));
            click(h.cx, "direct-agent-chip-1");
            assert_eq!(h.draft_text(), "");
            assert!(h.read(|view, _| view.chips()).is_empty());
            let note = test_support::label(h.cx, NOTE_ID).unwrap_or_default();
            assert!(note.contains("1 prompt"), "{note}");
            let reason = test_support::label(h.cx, SKIPPED_ID).unwrap();
            assert_eq!(
                reason,
                "1 prompt wasn't sent because the conversation changed again."
            );
            assert!(h.sent().is_empty());
        }
        app.quit();
    }
}

/// A message already asked to stop can come back beside a prompt held for a clear.
/// Both the count and the reason for the second return must fit even if the first
/// message fills the two lines available for the quote (R-A70GF).
#[test]
fn a_skipped_conversation_leaves_the_count_visible() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(conversation(OLD, None));
        h.choose();
        let long = format!("review{}", " review this change".repeat(8));
        h.submit(&long);
        assert_eq!(h.sent(), [send_prompt(&long)]);
        h.stop_newest();
        h.submit("/clear");
        assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
        submit_held(&mut h, "second");
        h.type_in("draft");
        reconnect(&mut h, conversation(OLD + 2, None));
        h.cx.update(|_, cx| {
            h.pane.update(cx, |pane, cx| {
                pane.width = px(320.);
                cx.notify();
            });
            text_size::step(30, cx);
        });
        settle(h.cx);
        let nodes = test_support::frame(h.cx);
        let label = test_support::label(h.cx, NOTE_ID).unwrap();
        assert!(label.contains("review this change"));
        check_warning(
            &nodes,
            super::super::view::NOTE_ROW_ID,
            NOTE_ID,
            &label,
            "This prompt wasn't sent, and 1 ",
        );
        let reason = "1 prompt wasn't sent because the conversation changed again.";
        check_warning(&nodes, SKIPPED_ROW_ID, SKIPPED_ID, reason, reason);
    });
}

/// The sending row tells the user the app took their message. Until it actually goes out,
/// the activity line must still explain why that message is waiting.
#[gpui::test]
fn a_held_message_leaves_the_unanswered_clear_on_the_activity_line(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(conversation(OLD, Some(clear(false))));
    h.choose();
    submit_held(&mut h, "mine");
    advance(h.cx, Duration::from_secs(2));
    h.present();
    assert_eq!(
        h.exposed(ACTIVITY_LINE_ID),
        Some((
            Some(gpui::Role::Label),
            Some("Starting a new conversation".into())
        ))
    );
    assert!(!h.animates());
    assert!(h.painted().1.iter().any(|row| row == "mine  sending…"));
    reconnect(&mut h, conversation(OLD + 1, None));
    assert_eq!(h.sent(), [send_prompt("mine")]);
    assert_eq!(
        h.exposed(ACTIVITY_LINE_ID),
        Some((Some(gpui::Role::Label), Some("Sending".into())))
    );
}

/// A complete replay under the unreachable card identifies the destination but cannot send.
/// A second attachment must still see that exact conversation before the veil lifts. After
/// the first write, even another attachment to that conversation must never repeat it.
/// Both requested and unexpected second advances must explain the skipped conversation.
#[gpui::test]
fn a_clear_under_the_veil_waits_for_the_same_conversation_to_be_live(cx: &mut TestAppContext) {
    for (number, unexpected) in [(OLD + 1, false), (OLD + 2, false), (OLD + 2, true)] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        start_clear(&mut h);
        submit_held(&mut h, "mine");
        let id = h.id_of("mine");
        let view = h.view.clone();
        h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
        reconnect(&mut h, conversation(OLD + 1, Some(clear(true))));
        assert!(h.read(|view, _| view.is_live() && view.is_inert()));
        assert!(h.sent().is_empty());
        h.send(DirectAgentOutput::PendingChanged { pending: None });
        assert_eq!(h.in_flight(), ["mine"]);
        let DirectAgentOutput::Snapshot(mut next) = conversation(number, None) else {
            unreachable!()
        };
        next.unexpected_reset = unexpected;
        reconnect(&mut h, DirectAgentOutput::Snapshot(next));
        assert!(h.read(|view, _| view.is_live() && view.is_inert()));
        assert!(h.sent().is_empty());
        h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
        h.present();
        if number == OLD + 1 {
            assert_eq!(h.sent(), [send_prompt("mine")]);
            assert_eq!(h.sent_ids, [id]);
            reconnect(&mut h, conversation(number, None));
        } else {
            let reason = test_support::label(h.cx, SKIPPED_ID).unwrap();
            assert_eq!(
                reason,
                "1 prompt wasn't sent because the conversation changed again."
            );
        }
        assert!(h.sent().is_empty());
        assert_eq!(h.draft_text(), "mine");
        app.quit();
    }
}

/// Giving up on a clear and starting another can leave the conversation number
/// unchanged. Only messages typed for the replacement may follow it when it opens.
#[gpui::test]
fn a_replacement_clear_at_the_same_number_starts_a_new_batch(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(conversation(OLD, Some(clear(false))));
    h.choose();
    submit_held(&mut h, "first");
    reconnect(
        &mut h,
        conversation(
            OLD,
            Some(PendingChange {
                id: 7,
                ..clear(false)
            }),
        ),
    );
    assert!(h.sent().is_empty());
    assert!(h.in_flight().is_empty());
    assert_eq!(h.draft_text(), "first");
    keys(h.cx, "ctrl-c");
    submit_held(&mut h, "second");
    reconnect(&mut h, conversation(OLD + 1, None));
    assert_eq!(h.sent(), [send_prompt("second")]);
}

/// A second clear can start and fail before the unreachable card lifts. Even though the
/// conversation number stays put, the new clear must cancel the pending release for good.
#[gpui::test]
fn another_clear_under_the_veil_returns_a_message_ready_to_send(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    start_clear(&mut h);
    submit_held(&mut h, "mine");
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
    reconnect(&mut h, conversation(OLD + 1, None));
    assert!(h.read(|view, _| view.is_live() && view.is_inert()));
    assert_eq!(h.in_flight(), ["mine"]);
    assert!(h.sent().is_empty());
    h.send(DirectAgentOutput::PendingChanged {
        pending: Some(PendingChange {
            id: 7,
            ..clear(false)
        }),
    });
    h.present();
    assert!(h.in_flight().is_empty());
    h.send(DirectAgentOutput::PendingChanged { pending: None });
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
    h.present();
    assert!(h.read(|view, _| view.is_live() && !view.is_inert()));
    assert!(h.sent().is_empty());
    assert_eq!(h.draft_text(), "mine");
}

/// A snapshot can be the first news of another viewer's clear. A failed clear, an older checkpoint or a
/// different or unknown run can't authorize delivery. Even the next number needs a known matching run.
#[gpui::test]
fn a_clear_without_a_new_conversation_on_this_run_returns_the_message(cx: &mut TestAppContext) {
    for next in [
        conversation(OLD, None),
        conversation(OLD - 1, Some(clear(false))),
        conversation(OLD + 1, Some(clear(false))),
        of_run(FailedRun::Id([8; 16]), conversation(OLD + 1, None)),
        of_run(FailedRun::Unknown, conversation(OLD + 1, None)),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(conversation(OLD, Some(clear(false))));
        h.choose();
        submit_held(&mut h, "mine");
        reconnect(&mut h, next);
        assert!(h.read(|view, _| view.is_live() && !view.is_inert()));
        assert!(h.sent().is_empty());
        assert!(h.in_flight().is_empty());
        assert_eq!(h.draft_text(), "mine");
        app.quit();
    }
}

/// A clear can end on the live attachment without ever replacing the conversation. A refusal before the
/// first pending change and a failure after it both give the message back. Neither holds up the next send.
#[gpui::test]
fn a_refused_or_failed_clear_returns_the_message_and_allows_another_send(cx: &mut TestAppContext) {
    for refused in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        start_clear(&mut h);
        submit_held(&mut h, "mine");
        if refused {
            h.send(DirectAgentOutput::ClearRefused {
                text: clear_refused(ClearObstacle::Working.reason()),
            });
        } else {
            h.send(DirectAgentOutput::PendingChanged {
                pending: Some(clear(false)),
            });
            h.send(DirectAgentOutput::PendingChanged { pending: None });
        }
        h.present();
        assert!(h.sent().is_empty());
        assert!(h.in_flight().is_empty());
        assert_eq!(h.draft_text(), "mine", "refused: {refused}");
        if refused {
            assert_eq!(h.history(), ["/clear"]);
        }
        assert!(h.editor_focused());
        keys(h.cx, "ctrl-c");
        h.submit("for the old conversation");
        assert_eq!(h.sent(), [send_prompt("for the old conversation")]);
        app.quit();
    }
}

/// The host never saw this prompt. Escape must take it back locally with its files and leave the clear
/// alone. Opening the conversation afterwards must release just the older prompt.
#[gpui::test]
fn escape_takes_back_only_the_newest_message_held_for_clear(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(conversation(OLD, Some(clear(false))));
    h.choose();
    submit_held(&mut h, "first");
    h.attach_file(real_file(), "/srv/notes");
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/notes"]);
    submit_held(&mut h, "second");
    assert!(h.read(|view, _| view.chips()).is_empty());
    h.present();
    keys(h.cx, "escape");
    assert!(h.sent().is_empty());
    assert_eq!(h.draft_text(), "second");
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/notes"]);
    reconnect(&mut h, conversation(OLD + 1, None));
    assert_eq!(h.sent(), [send_prompt("first")]);
    assert_eq!(h.draft_text(), "second");
}

/// Escape asks to give up on the clear. A message typed before the answer still belongs to the new
/// conversation. Losing the agent's answer has the same effect as a stop once the pending change goes.
/// In either case, another viewer of the old conversation must be able to send normally.
#[gpui::test]
fn giving_up_or_losing_the_clear_returns_even_a_late_message(cx: &mut TestAppContext) {
    for stop in [true, false] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(conversation(OLD, Some(clear(false))));
        h.choose();
        if stop {
            advance(h.cx, Duration::from_secs(2));
            h.present();
            assert_eq!(
                h.exposed(ACTIVITY_LINE_ID),
                Some((
                    Some(gpui::Role::Label),
                    Some("Starting a new conversation".into())
                ))
            );
            assert!(h.editor_focused());
            keys(h.cx, "escape");
            assert_eq!(
                h.sent(),
                [(
                    DirectAgentInput::Stop {
                        target: StopTarget::Pending {
                            id: clear(false).id
                        },
                    },
                    true
                )]
            );
        }
        submit_held(&mut h, "late");
        if !stop {
            h.notice(NoticeKind::OutputLost);
        }
        h.send(DirectAgentOutput::PendingChanged { pending: None });
        h.present();
        assert!(h.sent().is_empty());
        assert_eq!(h.draft_text(), "late");
        h.remount();
        h.attach(conversation(OLD, None));
        h.choose();
        assert!(h.editor_focused());
        assert_eq!(h.draft_text(), "late");
        keys(h.cx, "ctrl-c");
        h.submit("next");
        assert_eq!(h.sent(), [send_prompt("next")]);
        app.quit();
    }
}

/// Another sender can fill the host queue while this viewer waits for the new conversation. Check the
/// bound again on release. With one slot left, only the first message goes out, and the second comes back.
#[gpui::test]
fn messages_held_for_clear_use_only_the_room_left_in_the_new_queue(cx: &mut TestAppContext) {
    use farhelm_proto::direct_agent::DIRECT_AGENT_MAX_QUEUED_PROMPTS;

    let mut h = harness(cx);
    start_clear(&mut h);
    submit_held(&mut h, "fits");
    submit_held(&mut h, "too many");
    let queued: Vec<_> = (1..DIRECT_AGENT_MAX_QUEUED_PROMPTS)
        .map(|n| format!("other {n}"))
        .collect();
    let texts: Vec<_> = queued.iter().map(String::as_str).collect();
    reconnect(
        &mut h,
        holding(conversation(OLD + 1, Some(clear(true))), &texts),
    );
    assert_eq!(h.held(), queued);
    assert_eq!(h.sent(), [send_prompt("fits")]);
    assert_eq!(h.draft_text(), "too many");
}

/// The host's queue has a byte limit, and a group has to fit it whole (R-ACCKR). Sending more in one group would make
/// the host refuse a message it had taken one by one before.
///
/// Spec: of three held messages of 50 KB, the first two go as one group and the third by itself behind them. None comes
/// back.
#[gpui::test]
fn messages_held_for_clear_go_in_groups_the_host_can_queue(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    start_clear(&mut h);
    let texts = ["a", "b", "c"].map(|letter| letter.repeat(50_000));
    for text in &texts {
        h.paste_text(text);
        keys(h.cx, "enter");
        assert!(h.sent().is_empty());
        assert_eq!(h.draft_text(), "");
    }
    reconnect(&mut h, conversation(OLD + 1, None));
    assert_eq!(
        h.sent(),
        [
            hold_prompt(&texts[0]),
            send_prompt(&texts[1]),
            send_prompt(&texts[2])
        ]
    );
    assert_eq!(h.draft_text(), "");
}

/// Push through the channel so the test catches a read of the old state.
fn host_state(h: &mut Harness<'_>, state: Option<farhelm_proto::ui_channel::HostStateView>) {
    let mut hosts = hosts_naming("build-box");
    if let Some(state) = state {
        let host = hosts
            .entries
            .iter_mut()
            .find(|row| row.value["id"] == 2)
            .unwrap();
        host.value["state"] = serde_json::to_value(state).unwrap();
    }
    h.helm.push(farhelm_proto::ui_channel::CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: vec![],
    });
    settle(h.cx);
}

/// A replacement clear can reach exactly the same conversation number.
fn takeover(h: &mut Harness<'_>) {
    host_state(
        h,
        Some(farhelm_proto::ui_channel::HostStateView::OwnedElsewhere {
            host_identity: "identity2".into(),
            owner: farhelm_proto::HelmOwnerRefusal {
                tag: "other".into(),
                owner_revision: "rev".into(),
                connected: true,
                last_connected_at: 1,
            },
            suspending_observed_at: None,
        }),
    );
}

/// Neither a pending clear nor a batch ready under the veil may send on take-back.
/// Even an occupied editor must leave both messages recoverable with their files.
#[gpui::test]
fn takeover_returns_even_ready_prompts_before_the_veil_lifts(cx: &mut TestAppContext) {
    use crate::direct_agent::view::{Delivery, unavailable_messages};
    for (ready, occupied) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut app = cx.new_app();
        let mut h = harness_with(&mut app, vec![hosts_naming("build-box")]);
        h.attach(conversation(OLD, Some(clear(false))));
        h.choose();
        h.attach_file(real_file(), "/srv/notes");
        submit_held(&mut h, "first");
        submit_held(&mut h, "second");
        if occupied {
            h.type_in("draft");
        }
        let view = h.view.clone();
        h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
        if ready {
            reconnect(&mut h, conversation(OLD + 1, None));
        }
        assert_eq!(h.in_flight(), ["first", "second"]);
        takeover(&mut h);
        assert_eq!(h.draft_text(), if occupied { "draft" } else { "" });
        let row = serde_json::from_value(test_support::session_entry("s1").value).unwrap();
        let items = h.read(|_, cx| unavailable_messages("s1", &row, cx));
        let mut items = items.into_iter();
        if occupied {
            let draft = items.next().unwrap();
            assert_eq!(draft.text, "draft");
            assert_eq!(draft.delivery, Delivery::Draft);
        }
        for text in ["first", "second"] {
            let item = items.next().unwrap();
            assert_eq!(item.text, text);
            assert_eq!(item.delivery, Delivery::NotSent);
        }
        assert!(items.next().is_none());
        host_state(&mut h, None);
        reconnect(&mut h, conversation(OLD + 1, None));
        h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
        h.present();
        assert!(h.sent().is_empty());
        if occupied {
            assert_eq!(h.draft_text(), "draft");
            assert_eq!(h.history(), ["first", "second"]);
            h.choose();
            keys(h.cx, "up up");
        } else {
            assert_eq!(h.history(), ["second"]);
        }
        assert_eq!(h.draft_text(), "first");
        assert_eq!(h.read(|v, _| v.chips()), ["/srv/notes"]);
        app.quit();
    }
}

/// An ordinary outage leaves the immediate successor eligible for delivery.
#[gpui::test]
fn a_network_outage_keeps_the_clear_hold(cx: &mut TestAppContext) {
    let mut h = harness_with(cx, vec![hosts_naming("build-box")]);
    start_clear(&mut h);
    submit_held(&mut h, "mine");
    host_state(
        &mut h,
        Some(farhelm_proto::ui_channel::HostStateView::Unreachable {
            cause: "transport-failure".into(),
            last_error: "offline".into(),
        }),
    );
    host_state(
        &mut h,
        Some(farhelm_proto::ui_channel::HostStateView::Connecting {
            attempt: 1,
            stage: farhelm_proto::ui_channel::ConnectionStage::ConnectingToHost,
            last_error: None,
        }),
    );
    host_state(&mut h, None);
    reconnect(&mut h, conversation(OLD + 1, None));
    assert_eq!(h.sent(), [send_prompt("mine")]);
}

/// A filter can remove the only row linking an outbox to its host. Exercise both a known
/// host and an outbox created before its row arrived. Neither may follow a UI reset.
#[gpui::test]
fn takeover_finds_hidden_outboxes_only_in_the_current_ui(cx: &mut TestAppContext) {
    use crate::drafts;
    use farhelm_proto::ui_channel::{Collection, CollectionChanges, ListCounts};
    let mut sessions = test_support::sessions(&["s1", "hidden", "other"]);
    sessions.entries[0] = direct_sessions().entries.remove(0);
    sessions.entries[2].value["host"] = serde_json::json!(1);
    let mut h = harness_with_sessions(cx, sessions, vec![hosts_naming("build-box")]);
    start_clear(&mut h);
    submit_held(&mut h, "mounted");
    let listed = |key: &str, cx: &gpui::App| {
        crate::session::current_store(cx)
            .unwrap()
            .read(cx)
            .collections()
            .get::<farhelm_proto::ui_channel::SessionRow>(key)
            .is_some()
    };
    assert!(!h.read(|_, cx| listed("late", cx)));
    let [hidden, late, other] =
        h.cx.update(|_, cx| ["hidden", "late", "other"].map(|key| drafts::outbox(key, cx)));
    h.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: test_support::meta(&["s1", "hidden", "other", "late"]),
        upsert: vec![test_support::session_entry("late")],
        remove: vec![],
    });
    settle(h.cx);
    assert!(h.read(|_, cx| listed("late", cx) && listed("hidden", cx)));
    let mut meta = test_support::meta(&["s1", "other"]);
    meta.counts = Some(ListCounts {
        total: 4,
        matching: Some(2),
        truncated: false,
    });
    h.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta,
        upsert: vec![],
        remove: vec!["hidden".into(), "late".into()],
    });
    settle(h.cx);
    assert!(h.read(|_, cx| !listed("late", cx) && !listed("hidden", cx)));
    for outbox in [&hidden, &late, &other] {
        outbox.hold_without_view();
    }
    takeover(&mut h);
    assert_eq!(h.draft_text(), "mounted");
    assert!(!hidden.return_held());
    assert!(!late.return_held());
    assert!(other.return_held());
    h.helm.break_channel();
    settle(h.cx);
    h.helm.connect(vec![
        direct_sessions(),
        empty_preferences(),
        hosts_naming("build-box"),
    ]);
    settle(h.cx);
    let fresh = h.cx.update(|_, cx| drafts::outbox("hidden", cx));
    fresh.hold_without_view();
    takeover(&mut h);
    assert!(fresh.return_held());
}
