//! The host's record lets a fresh viewer rebuild history. A viewer that also
//! saw the original send can fill omissions and restore the user's chip names.

use super::*;
use crate::direct_agent::view::{Delivery, unavailable_messages};
use farhelm_proto::direct_agent::{After, Undelivered as Listed};
use farhelm_proto::ui_channel::SessionRow;

/// Only interruption makes an ordinary saved queue a recovery source. Give
/// the query the row the pane would read after a reboot and a second outage.
fn interrupted_row() -> SessionRow {
    let mut row: SessionRow =
        serde_json::from_value(test_support::session_entry("s1").value).unwrap();
    row.stale = true;
    row.info.status = farhelm_proto::SessionStatus::Interrupted;
    row
}

/// The app can still own one entry of the last queue, and the launch copy can
/// identify another. Neither should appear twice. A separate send of the same
/// words still gets its own Copy, and files alone get only a count.
#[gpui::test]
fn unavailable_messages_match_the_last_queue_by_id(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![], turn_one(), vec![]));
    h.choose();
    h.submit("same");
    let id = h.id_of("same");
    assert_eq!(h.sent(), [send_prompt("same")]);
    h.cx.update(|_, cx| crate::drafts::keep_initial("s1", "original\t".into(), cx));
    let mut prompts = queue(&["expanded", "same", "same", ""], 1);
    prompts[0].prompt_id = "initial-test-ledger".into();
    prompts[1].prompt_id = id.clone();
    prompts[3].attachments.push("/host/only".into());
    // Bypass deliver()'s automatic save. This is the gap where both the
    // outbox and the interrupted queue can offer the second message.
    h.fake().output(DirectAgentOutput::QueueUpdated {
        prompts,
        retracted: None,
    });
    settle(h.cx);
    assert!(h.read(|view, _| view.holds_submitted_work()));
    let row = interrupted_row();
    let items = h.read(|_, cx| unavailable_messages("s1", &row, cx));
    assert_eq!(items.len(), 4);
    assert!(items[0].first);
    assert_eq!(items[0].text, "original\t");
    assert_eq!(items[1].id, format!("prompt-{id}"));
    assert_eq!(items[1].text, "same");
    assert_eq!(items[2].text, "same");
    assert_ne!(items[1].id, items[2].id);
    assert_eq!(items[3].files, 1);
    assert!(items[3].text.is_empty());
    assert!(
        items
            .iter()
            .all(|item| item.delivery == Delivery::Uncertain)
    );
    assert!(h.sent().is_empty());
}

/// A return becomes the kept draft. The note can outlive a subsequent edit,
/// but the edited text must not inherit the original message's delivery status.
#[gpui::test]
fn unavailable_messages_follow_the_put_back_draft(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![], None, vec![]));
    h.choose();
    h.submit("first");
    assert_eq!(h.sent(), [send_prompt("first")]);
    h.refuse("first");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("first"));
    let row = interrupted_row();
    let items = h.read(|_, cx| unavailable_messages("s1", &row, cx));
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].delivery, Delivery::NotSent);
    assert_eq!(items[0].text, "first");
    keys(h.cx, "end");
    h.type_in("x");
    let items = h.read(|_, cx| unavailable_messages("s1", &row, cx));
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].delivery, Delivery::Draft);
    assert_eq!(items[0].text, "firstx");
}

/// The host removes a saved prompt from the queue before the agent answers.
/// Filtering in that gap must leave Quit able to name a later refusal without
/// treating the saved queue itself as unfinished input.
#[gpui::test]
fn a_filtered_queue_keeps_its_name_until_acceptance(cx: &mut TestAppContext) {
    use crate::drafts;
    use crate::session_list::tests::{change, listing_meta};
    let mut rows = direct_sessions();
    rows.entries[0].value["title"] = "release".into();
    rows.entries[0].value["host_name"] = "build".into();
    let mut h = harness_with_sessions(cx, rows, vec![]);
    h.attach(steering_turn());
    h.choose();
    h.present();
    assert!(h.editor_focused());
    h.type_in("later");
    keys(h.cx, "ctrl-enter");
    let id = h.id_of("later");
    h.send_ours(queue_updated(&["later"], 1));
    assert_eq!(h.held(), ["later"]);
    assert!(h.read(|_, cx| drafts::unfinished(cx)).is_empty());
    let mut filtered = listing_meta(&[], 1, false);
    filtered.counts.as_mut().unwrap().matching = Some(0);
    h.helm.push(change(filtered, &[], &["s1"]));
    settle(h.cx);
    assert!(h.read(|_, cx| drafts::hidden_label("s1", cx)).is_some());
    h.send(queue_updated(&[], 1));
    assert!(h.held().is_empty());
    assert!(h.read(|_, cx| drafts::unfinished(cx)).is_empty());
    h.send(prompt_refused(&id));
    h.present();
    h.read(|_, cx| {
        assert_eq!(drafts::unfinished(cx), ["s1"]);
        let store = crate::session::current_store(cx).unwrap();
        let rows = store.read(cx).collections();
        assert!(rows.get::<SessionRow>("s1").is_none());
        let label = drafts::hidden_label("s1", cx).unwrap();
        assert_eq!(label.title.raw(), "release");
        assert_eq!(label.host_name(rows).unwrap().raw(), "build");
    });
}

/// A parked editor writes no draft when a message comes back. A Replace
/// card observing the draft store must still hear both the save that
/// clears the warning and the refusal that brings it back.
#[gpui::test]
fn a_hidden_chats_save_and_refusal_notify_draft_observers(cx: &mut TestAppContext) {
    use crate::drafts;
    let mut h = harness(cx);
    h.attach(steering_turn());
    h.choose();
    h.present();
    assert!(h.editor_focused());
    h.type_in("later");
    keys(h.cx, "ctrl-enter");
    let id = h.id_of("later");
    h.hide_chat_tab();
    assert!(h.read(|_, cx| drafts::replacement_loss("s1", cx)));

    let observed = std::rc::Rc::new(std::cell::Cell::new(None));
    let latest = observed.clone();
    let _observer = h.cx.update(|_, cx| {
        cx.observe_global::<drafts::PromptDrafts>(move |cx| {
            latest.set(Some(drafts::replacement_loss("s1", cx)));
        })
    });
    h.send_ours(queue_updated(&["later"], 1));
    assert_eq!(h.held(), ["later"]);
    assert_eq!(observed.take(), Some(false));
    h.send(queue_updated(&[], 1));
    assert!(h.held().is_empty());
    assert!(!h.read(|_, cx| drafts::replacement_loss("s1", cx)));
    h.send(prompt_refused(&id));
    assert!(h.read(|_, cx| drafts::prompt_text("s1", cx).is_none()));
    assert_eq!(observed.get(), Some(true));
}

/// A replacement can arrive through the list alone, without a mounted
/// editor. A chat inherits the draft and returns, and only the first
/// message addressed to it can be retired by its own attachment. A
/// subsequent terminal inherits none of that chat's input.
#[gpui::test]
fn a_listed_replacement_separates_launch_copies_and_keeps_the_chat_draft(cx: &mut TestAppContext) {
    use crate::drafts;
    use farhelm_proto::ui_channel::{Collection, CollectionChanges};

    let key = "s1";
    let (mut helm, connection) = test_support::started(cx);
    let mut rows = direct_sessions();
    let entry = &mut rows.entries[0];
    entry.value["id"] = serde_json::json!(key);
    entry.value["agent_instance"] = serde_json::Value::Null;
    let mut replacement = entry.clone();
    replacement.value["agent_instance"] = serde_json::json!("second");
    let push = |entry| CollectionChanges {
        collection: Collection::Sessions,
        meta: test_support::meta(&[key]),
        upsert: vec![entry],
        remove: vec![],
    };
    helm.connect(vec![rows]);
    cx.run_until_parked();
    assert!(test_support::current(&connection, cx).is_some());
    let row: SessionRow = serde_json::from_value(replacement.value.clone()).unwrap();
    let old = cx.update(|cx| {
        let old = drafts::waiting(key, cx);
        drafts::keep_initial(key, "old launch".into(), cx);
        old.borrow_mut()
            .observe_initial("old", None, Some(false), cx);
        assert_eq!(old.borrow().initial(), Some(("old launch", true)));
        let mut draft = drafts::PromptDraft::default();
        draft.draft.text = "unsent".into();
        draft
            .attachments
            .push((crate::host_text::HostText::from_host("f"), "/host/f".into()));
        drafts::keep_prompt(key, draft.clone(), cx);
        drafts::prompt_history_mut(key, cx).push(draft);
        drafts::outbox(key, cx).refuse_before_draw();
        // The reply leads the list. It mustn't inherit the old refusal.
        drafts::keep_launch_message(&row.info, None, "new launch".into(), cx);
        assert_eq!(old.borrow().initial(), Some(("old launch", true)));
        old
    });
    helm.push(push(replacement));
    cx.run_until_parked();
    cx.update(|cx| {
        old.borrow_mut().initial_taken_back(cx);
        let active = drafts::last_queue(key, cx).unwrap();
        assert_eq!(active.borrow().initial(), Some(("new launch", false)));
        active.borrow_mut().initial_taken_back(cx);
        let items = unavailable_messages(key, &row, cx);
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].text, "unsent");
        assert_eq!(items[0].files, 1);
        assert!(items[1].earlier);
        assert_eq!(items[1].text, "old launch");
        assert_eq!(items[1].delivery, Delivery::NotSent);
        assert_eq!(items[2].text, "private return");
        assert_eq!(drafts::prompt_history(key, cx).len(), 1);
    });
    let mut terminal = test_support::session_entry(key);
    terminal.value["id"] = serde_json::json!(key);
    terminal.value["agent_instance"] = serde_json::json!("third");
    let row: SessionRow = serde_json::from_value(terminal.value.clone()).unwrap();
    assert_eq!(
        row.info.agent_kind.stream_kind(),
        farhelm_proto::StreamKind::Grid
    );
    helm.push(push(terminal));
    cx.run_until_parked();
    cx.update(|cx| {
        assert!(drafts::prompt(key, cx).is_none());
        assert!(drafts::prompt_history(key, cx).is_empty());
        assert!(drafts::existing_outbox(key, cx).is_none());
        assert!(!drafts::unfinished_session(key, cx));
        assert!(unavailable_messages(key, &row, cx).is_empty());
    });
}

/// A delayed launch reply can supply names after a completed read has
/// already settled the only input. Neither text nor name should survive.
#[gpui::test]
fn an_early_read_leaves_no_launch_label(cx: &mut TestAppContext) {
    use crate::drafts;
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![echo("first", Some("initial-test-ledger".into()))],
        None,
        vec![],
    ));
    h.cx.update(|_, cx| {
        let mut row = interrupted_row();
        row.info.id = "s1".into();
        let queue = drafts::last_queue("s1", cx).unwrap();
        drafts::keep_launch_message(
            &row.info,
            Some((row.host, crate::host_text::HostText::from_host("build"))),
            "first".into(),
            cx,
        );
        assert!(queue.borrow().initial().is_none());
        assert!(drafts::hidden_label("s1", cx).is_none());
    });
}

/// Once the view is gone, only the upload can retire the filtered name.
/// A successful transfer instead leaves a chip that still needs the name.
#[gpui::test]
fn a_filtered_upload_keeps_its_label_only_for_a_landed_chip(cx: &mut TestAppContext) {
    use crate::drafts;
    use crate::session_list::tests::{change, listing_meta};
    for success in [false, true] {
        let mut h = harness(cx);
        h.attach(snapshot(vec![], None, vec![]));
        h.choose();
        h.drop_file(&real_file());
        let upload = h.upload(UploadSource::File(real_file()));
        let old = h.view.downgrade();
        h.show_other_session("s2");
        assert!(old.upgrade().is_none());
        let mut filtered = listing_meta(&[], 1, false);
        filtered.counts.as_mut().unwrap().matching = Some(0);
        h.helm.push(change(filtered, &[], &["s1"]));
        settle(h.cx);
        assert!(!upload.abandoned());
        assert!(h.read(|_, cx| drafts::hidden_label("s1", cx)).is_some());
        assert!(h.read(|_, cx| drafts::unfinished(cx)).is_empty());
        upload.answer(if success {
            Ok("/srv/late".into())
        } else {
            Err(TransferError::File("read error".into()))
        });
        settle(h.cx);
        h.read(|_, cx| {
            assert_eq!(drafts::unfinished(cx).contains(&"s1".to_owned()), success);
            assert_eq!(drafts::hidden_label("s1", cx).is_some(), success);
        });
    }
}

/// Escape can return the launch prompt itself. From then on it is an ordinary draft (R-ACCKR).
/// Whatever the user does with that draft, the launch copy must not come back at exit and
/// call the message undelivered. Someone who had already sent a corrected version would
/// be told to send it again, and Quit and Replace would warn about nothing.
#[gpui::test]
fn taking_back_the_first_message_leaves_only_its_draft(cx: &mut TestAppContext) {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Then {
        Keep,
        Edit,
        Resend,
        Clear,
    }
    for then in [Then::Keep, Then::Edit, Then::Resend, Then::Clear] {
        let mut h = harness(cx);
        let id = "initial-test-ledger";
        let DirectAgentOutput::Snapshot(mut initial) = steering_turn() else {
            unreachable!()
        };
        initial.queued_prompts = queue(&["original"], 1);
        initial.queued_prompts[0].prompt_id = id.into();
        measure_queued(&mut initial.queued_prompts[0]);
        h.cx.update(|_, cx| crate::drafts::keep_initial("s1", "original".into(), cx));
        h.attach(DirectAgentOutput::Snapshot(initial));
        h.choose();
        h.present();
        assert!(h.editor_focused());
        assert_eq!(h.held(), ["original"]);
        let row = interrupted_row();
        let items = h.read(|_, cx| unavailable_messages("s1", &row, cx));
        assert!(items[0].first, "the premise: the launch copy is offered");
        keys(h.cx, "escape");
        assert_eq!(
            h.sent(),
            [(
                DirectAgentInput::Stop {
                    target: StopTarget::Queued {
                        prompt_id: id.into()
                    }
                },
                true
            )]
        );
        h.send(DirectAgentOutput::QueueUpdated {
            prompts: vec![],
            retracted: Some(id.into()),
        });
        h.present();
        assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("original"));
        let items = h.read(|_, cx| unavailable_messages("s1", &row, cx));
        assert_eq!(items.len(), 1);
        assert!(!items[0].first);
        assert_eq!(items[0].text, "original");
        assert_eq!(items[0].delivery, Delivery::NotSent);
        let left = match then {
            Then::Keep => Some("original"),
            Then::Edit | Then::Resend => {
                keys(h.cx, "end");
                h.type_in("!");
                Some("original!")
            }
            Then::Clear => {
                keys(h.cx, "ctrl-c");
                None
            }
        };
        let left = if then == Then::Resend {
            keys(h.cx, "enter");
            let again = h.id_of("original!");
            // A turn is running, so this steers it. Only that it went out matters here.
            assert!(matches!(
                h.sent().as_slice(),
                [(DirectAgentInput::SendPrompt { text, .. }, _)] if text == "original!"
            ));
            h.send(echo("original!", Some(again.clone())));
            h.send(saved(vec![again]));
            None
        } else {
            left
        };
        h.present();
        // The attach recorded the launch message as waiting. Nothing about it is open by now.
        h.send(DirectAgentOutput::Exited {
            code: Some(1),
            signal: None,
        });
        h.present();
        // A create reply can be later still. It names a message the user already has back.
        h.cx.update(|_, cx| crate::drafts::keep_initial("s1", "original".into(), cx));
        h.read(|_, cx| {
            let items = unavailable_messages("s1", &row, cx);
            assert_eq!(
                items
                    .iter()
                    .map(|item| item.text.as_str())
                    .collect::<Vec<_>>(),
                left.into_iter().collect::<Vec<_>>(),
                "{then:?}"
            );
            assert!(items.iter().all(|item| item.delivery == Delivery::Draft));
            let lost = left.is_some();
            assert_eq!(!crate::drafts::unfinished(cx).is_empty(), lost, "{then:?}");
            assert_eq!(crate::drafts::replacement_loss("s1", cx), lost, "{then:?}");
        });
    }
}

/// Use an ID independent of the message. A transcript row with that ID already
/// accounts for a listed message even when its display text differs.
fn listed(id: &str, text: Option<&str>, after: After) -> Listed {
    Listed {
        prompt_id: id.into(),
        synthetic: false,
        text: text.map(str::to_owned),
        after,
        attachments: Vec::new(),
        missing_files: 0,
        uncertain: false,
    }
}

/// Use one frame for either phase of R-6A50T so the test can exercise
/// recall with and without an initial record.
fn messages(entries: Vec<Listed>, initial: bool) -> DirectAgentOutput {
    let record = if initial {
        entries
            .iter()
            .map(|entry| PromptEntry {
                turn: None,
                prompt_id: entry.prompt_id.clone(),
                state: if entry.uncertain {
                    PromptState::Uncertain
                } else {
                    PromptState::Undelivered
                },
                read: false,
                saved: true,
            })
            .collect()
    } else {
        Vec::new()
    };
    DirectAgentOutput::Prompts {
        ledger: "test-ledger".into(),
        accepted: entries.len() as u64,
        record,
        undelivered: entries,
        last: true,
    }
}

/// A fresh viewer can recover the messages even when their warnings and
/// anchors have scrolled away. A replay has no IDs. All its rows together
/// provide one anchor, and a surviving echo wins over the list by ID.
/// A successful clear removes the listed files along with the messages.
#[gpui::test]
fn up_recalls_undelivered_prompts_in_place_until_clear(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let rows = vec![
        echo("older", None),
        echo("replayed", None),
        echo("echoed", Some("id".into())),
        echo("newest", Some("later".into())),
    ];
    let mut echoed = listed("id", Some("echoed"), After::First);
    echoed.uncertain = true;
    let mut lost = listed("gone", Some("lost anchor"), After::Prompt("trimmed".into()));
    lost.attachments.push("/srv/lost.txt".into());
    h.fake().attach();
    h.fake().output(snapshot(rows, None, vec![]));
    h.fake().output(messages(
        vec![
            lost,
            listed("first", Some("before"), After::First),
            listed("old", Some("after replay"), After::LastWithoutId),
            echoed,
            listed("new", Some("after echo"), After::Prompt("id".into())),
        ],
        true,
    ));
    h.fake().replay_complete();
    h.present();
    assert!(h.read(|view, _| view.is_live()));
    h.choose();
    let expected = [
        "lost anchor",
        "before",
        "older",
        "replayed",
        "after replay",
        "echoed",
        "after echo",
        "newest",
    ];
    assert_eq!(h.history(), expected);
    assert!(h.read(|_, cx| crate::drafts::unfinished(cx)).is_empty());
    assert!(!h.read(|_, cx| crate::drafts::replacement_loss("s1", cx)));
    for text in expected.into_iter().rev() {
        keys(h.cx, "up");
        assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some(text));
    }
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/lost.txt"]);
    for _ in expected {
        keys(h.cx, "down");
    }
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some(""));
    h.submit("/clear");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(
        h.history(),
        expected,
        "requesting a clear doesn't discard the list"
    );
    h.fake().drop_proven_link();
    settle(h.cx);
    let DirectAgentOutput::Snapshot(mut opened) = snapshot(vec![], None, vec![]) else {
        unreachable!()
    };
    opened.conversation = 1;
    h.attach(DirectAgentOutput::Snapshot(opened));
    assert!(h.read(|v, _| v.is_live()));
    assert!(h.history().is_empty());
    keys(h.cx, "up");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some(""));
    assert!(h.read(|v, _| v.chips()).is_empty());
    assert!(h.sent().is_empty());
}

/// Reaching the list doesn't prove the host has saved it. Up still shows
/// one copy per ID on both sides of the save. If the host omitted text the
/// outbox fills in the same slot instead of appending a second copy.
/// Before save the local send is still outstanding. Afterwards only Up
/// points to that text, so the retained copy cannot trigger a warning or
/// appear on the unavailable card. Before save that card still has the
/// host's delivery verdict for each message, even one missing its text.
#[gpui::test]
fn a_live_list_uses_local_text_only_while_its_id_survives(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![], None, vec![]));
    h.choose();
    h.submit("local");
    h.submit("saved");
    let local = h.id_of("local");
    let saved = h.id_of("saved");
    assert_eq!(h.sent(), [send_prompt("local"), send_prompt("saved")]);
    let mut possible = listed(&saved, Some("saved"), After::First);
    possible.uncertain = true;
    h.send(messages(
        vec![listed(&local, None, After::First), possible],
        false,
    ));
    assert!(h.read(|v, _| v.holds_submitted_work()));
    assert_eq!(h.history(), ["local", "saved"]);
    assert_eq!(h.read(|_, cx| crate::drafts::unfinished(cx)), ["s1"]);
    assert!(h.read(|_, cx| crate::drafts::replacement_loss("s1", cx)));
    let row = interrupted_row();
    let items = h.read(|_, cx| unavailable_messages("s1", &row, cx));
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].text, "local");
    assert_eq!(items[0].delivery, Delivery::NotSent);
    assert_eq!(items[1].text, "saved");
    assert_eq!(items[1].delivery, Delivery::Uncertain);
    h.send(DirectAgentOutput::PromptsSaved {
        prompt_ids: vec![local, saved],
        accepted: 2,
    });
    assert!(!h.read(|v, _| v.holds_submitted_work()));
    assert!(
        h.read(|_, cx| unavailable_messages("s1", &row, cx))
            .is_empty()
    );
    assert_eq!(h.history(), ["local", "saved"]);
    h.present();
    assert!(!h.has_element(NOTE_ID));
    assert!(h.read(|_, cx| crate::drafts::unfinished(cx)).is_empty());
    assert!(!h.read(|_, cx| crate::drafts::replacement_loss("s1", cx)));
    h.fake().drop_proven_link();
    settle(h.cx);
    let DirectAgentOutput::Snapshot(mut opened) = snapshot(vec![], None, vec![]) else {
        unreachable!()
    };
    opened.conversation = 1;
    h.attach(DirectAgentOutput::Snapshot(opened));
    assert!(h.read(|v, _| v.is_live()));
    assert!(h.history().is_empty());
    assert!(h.read(|_, cx| crate::drafts::unfinished(cx)).is_empty());
    assert!(!h.read(|_, cx| crate::drafts::replacement_loss("s1", cx)));
}

/// A later send dismisses the refusal notice, leaving Up as the only way
/// back to that text. History alone must not keep the loss warning alive,
/// even when the failed prompt has no other copy.
#[gpui::test]
fn a_return_in_history_stops_warning_after_the_notice_retires(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![], turn_one(), vec![]));
    h.choose();
    assert!(h.editor_focused());
    h.submit("first");
    assert_eq!(h.sent(), [send_prompt("first")]);
    h.type_in("s");
    h.refuse("first");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("s"));
    // Isolate the refusal. Otherwise the next draft alone would make both
    // checks pass even if the loss check ignored every recovery notice.
    keys(h.cx, "backspace");
    h.present();
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some(""));
    assert!(h.has_element(NOTE_ID));
    assert_eq!(h.read(|_, cx| crate::drafts::unfinished(cx)), ["s1"]);
    assert!(h.read(|_, cx| crate::drafts::replacement_loss("s1", cx)));
    h.type_in("second");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("second")]);
    h.send_ours(queue_updated(&["second"], 1));
    h.present();
    assert_eq!(h.history(), ["first", "second"]);
    assert!(h.read(|_, cx| crate::drafts::prompt_text("s1", cx).is_none()));
    assert!(!h.has_element(NOTE_ID));
    h.show_other_session("s2");
    h.remount_advertising(settings());
    assert!(h.editor_focused());
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some(""));
    assert!(!h.has_element(NOTE_ID));
    assert!(h.read(|_, cx| crate::drafts::unfinished(cx)).is_empty());
    assert!(!h.read(|_, cx| crate::drafts::replacement_loss("s1", cx)));
    keys(h.cx, "up");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("first"));
    assert!(h.read(|_, cx| crate::drafts::unfinished(cx)).is_empty());
}

/// An unreliable status offers Copy first message. Only an interruption
/// offers the saved queue for copying. Waiting for the first status offers
/// neither, so it mustn't turn an ordinary saved queue into unfinished work.
#[gpui::test]
fn recovery_protects_messages_while_the_last_status_is_unreliable(cx: &mut TestAppContext) {
    use crate::drafts;

    let (mut helm, connection) = test_support::started(cx);
    let mut rows = test_support::sessions(&["a:s", "b:s", "c:s"]);
    for row in &mut rows.entries {
        row.value["status"] = serde_json::json!({"state": "unknown"});
    }
    for row in &mut rows.entries[..2] {
        row.value["unknown_authoritative"] = serde_json::json!(true);
    }
    helm.connect(vec![rows]);
    cx.run_until_parked();
    assert!(test_support::current(&connection, cx).is_some());
    cx.update(|cx| {
        for key in ["a:s", "c:s"] {
            drafts::waiting(key, cx).borrow_mut().messages = queue(&["waiting"], 1);
        }
        for key in ["b:s", "c:s"] {
            drafts::keep_initial(key, "first".into(), cx);
        }
        assert_eq!(drafts::unfinished(cx), ["b:s"]);
        assert!(!drafts::replacement_loss("a:s", cx));
        assert!(drafts::replacement_loss("b:s", cx));
        assert!(!drafts::replacement_loss("c:s", cx));
    });
}

/// A reboot can leave the desktop as the only place to copy even a saved
/// queue. The same bare ID on another host must keep its own delivery status.
/// Nothing from either host can trigger a warning after a UI session reset.
#[gpui::test]
fn interrupted_queues_need_recovery_until_reset(cx: &mut TestAppContext) {
    use crate::drafts;

    let (mut helm, connection) = test_support::started(cx);
    let mut rows = test_support::sessions(&["a:s", "b:s", "c:s"]);
    for row in &mut rows.entries[..2] {
        row.value["status"] = serde_json::json!({"state": "interrupted"});
    }
    helm.connect(vec![rows]);
    cx.run_until_parked();
    assert!(test_support::current(&connection, cx).is_some());
    cx.update(|cx| {
        for key in ["c:s", "b:s", "a:s"] {
            drafts::waiting(key, cx).borrow_mut().messages = queue(&["waiting"], 1);
        }
        assert_eq!(drafts::unfinished(cx), ["a:s", "b:s"]);
        assert!(drafts::replacement_loss("a:s", cx));
        assert!(!drafts::replacement_loss("c:s", cx));
        drafts::keep_initial("a:s", "also failed".into(), cx);
        assert_eq!(drafts::unfinished(cx), ["a:s", "b:s"]);
    });
    helm.break_channel();
    cx.run_until_parked();
    assert!(test_support::current(&connection, cx).is_none());
    cx.update(|cx| {
        assert!(drafts::unfinished(cx).is_empty());
        assert!(!drafts::replacement_loss("a:s", cx));
    });
}

/// Put a genuine omission alongside the layout tests' ordinary returns.
/// The latter keep their files and no longer produce a reminder of their own.
pub(super) fn missing_file(h: &mut Harness<'_>) {
    let mut lost = listed("missing", None, After::First);
    lost.missing_files = 1;
    h.send(messages(vec![lost], false));
    h.present();
    h.assert_missing_files("Re-attach 1 missing file.");
}

/// Report one more prompt whose files Up can't bring back, with names long enough to wrap in a narrow pane. Return the
/// whole reminder, which names files 1 to the end of `files`, so a later call must carry on where the last one ended.
/// Keep the names distinct so a clipped first name cannot pass as the complete accessible label.
pub(super) fn long_missing_files(
    h: &mut Harness<'_>,
    files: std::ops::RangeInclusive<usize>,
) -> String {
    let name = |n| format!("{}notes.txt", format!("missing file {n} ").repeat(8));
    let end = *files.end();
    let mut lost = listed(&format!("missing-{end}"), None, After::First);
    lost.attachments = files.map(|n| format!("/srv/{}", name(n))).collect();
    h.send(messages(vec![lost], false));
    h.present();
    let names: Vec<_> = (1..=end).map(name).collect();
    format!("Re-attach the missing files {}.", names.join(", "))
}

/// Missing text can't be assumed to be empty. With no local copy there is
/// nothing to send, but the reminder can still identify each known file.
#[gpui::test]
fn omitted_text_names_each_unavailable_file_without_inventing_a_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![], None, vec![]));
    h.choose();
    assert!(h.editor_focused());
    let mut lost = listed("lost", None, After::First);
    lost.attachments = vec!["/srv/log\u{202e}.txt".into(), "/srv/notes.txt".into()];
    h.send(messages(vec![lost], false));
    h.present();
    let label = test_support::label(h.cx, super::super::view::MISSING_FILES_ID).unwrap();
    assert!(
        label.contains("log<U+202E>.txt") && label.contains("notes.txt"),
        "{label}"
    );
    assert!(!label.contains('\u{202e}'));
    assert!(h.history().is_empty());
    keys(h.cx, "up enter");
    assert!(h.read(|v, _| v.chips()).is_empty());
    assert!(h.sent().is_empty());
}

/// A count replaces the paths when even those didn't fit. Nothing here
/// gives Up a file to restore, but the user still needs to know how many.
#[gpui::test]
fn a_file_count_alone_gives_a_reminder_but_no_history_entry(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![], None, vec![]));
    h.choose();
    let mut lost = listed("lost", None, After::First);
    lost.missing_files = 2;
    h.send(messages(vec![lost], false));
    h.present();
    h.assert_missing_files("Re-attach 2 missing files.");
    assert!(h.editor_focused());
    assert!(h.history().is_empty());
    keys(h.cx, "up enter");
    assert!(h.sent().is_empty());
}

/// A checkpoint can beat both the echo and the report of loss. Once saved,
/// the send should stop parking the view. The later list can still need the
/// recording, its instruction range and the local name of the preceding chip.
#[gpui::test]
fn a_save_before_loss_without_an_echo_keeps_the_recording(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![], None, vec![]));
    h.choose();
    assert!(h.editor_focused());
    h.attach_file(real_file(), "/srv/Cargo-2.toml");
    h.type_in("é");
    h.voice_upload("Read").answer(Ok("/srv/voice.wav".into()));
    h.present();
    let text = "é\nRead";
    let mut expected = send_prompt_with(text, &["/srv/Cargo-2.toml", "/srv/voice.wav"]);
    let DirectAgentInput::SendPrompt { recordings, .. } = &mut expected.0 else {
        unreachable!()
    };
    recordings.push(farhelm_proto::direct_agent::PromptRecording {
        attachment: 1,
        duration_ms: 6_000,
        instruction: Some(3..7),
    });
    keys(h.cx, "enter");
    assert_eq!(h.sent().as_slice(), std::slice::from_ref(&expected));
    let id = h.id_of(text);
    h.send(saved(vec![id.clone()]));
    assert!(!h.read(|v, _| v.holds_submitted_work()));
    let mut lost = listed(&id, Some(text), After::First);
    lost.uncertain = true;
    lost.attachments = vec!["/srv/Cargo-2.toml".into(), "/srv/voice.wav".into()];
    h.send(messages(vec![lost], false));
    h.present();
    assert!(!h.read(|v, _| v.holds_submitted_work()));
    assert_eq!(h.history(), [text]);
    keys(h.cx, "up");
    assert_eq!(
        h.read(|v, _| v.chips()),
        ["/srv/Cargo-2.toml", "/srv/voice.wav"]
    );
    assert!(
        h.painted()
            .1
            .iter()
            .any(|label| label == "Remove attachment Cargo.toml")
    );
    assert!(h.sent().is_empty());
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [expected]);
}

/// The queue can be the only copy on screen when Escape asks for a saved
/// message. Renaming the chip to the host's collision-free basename on the
/// way back would make it look like a different attachment.
#[gpui::test]
fn taking_back_a_saved_queue_entry_keeps_the_local_chip_name(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![], turn_one(), vec![]));
    h.choose();
    assert!(h.editor_focused());
    let path = "/srv/Cargo-2.toml";
    h.attach_file(real_file(), path);
    h.submit("check");
    assert_eq!(h.sent(), [send_prompt_with("check", &[path])]);
    let id = h.id_of("check");
    let mut prompts = queue(&["check"], 1);
    prompts[0].prompt_id = id.clone();
    prompts[0].attachments.push(path.into());
    measure_queued(&mut prompts[0]);
    // The standard queue fixture also delivers PromptsSaved.
    h.send(DirectAgentOutput::QueueUpdated {
        prompts,
        retracted: None,
    });
    h.present();
    assert_eq!(h.held(), ["check"]);
    assert!(!h.read(|v, _| v.holds_submitted_work()));
    keys(h.cx, "escape");
    assert_eq!(
        h.sent(),
        [(
            DirectAgentInput::Stop {
                target: StopTarget::Queued {
                    prompt_id: SENT_ID.into()
                }
            },
            true
        )]
    );
    h.send(DirectAgentOutput::QueueUpdated {
        prompts: vec![],
        retracted: Some(id),
    });
    h.present();
    assert_eq!(h.read(|v, _| v.chips()), [path]);
    assert!(
        h.painted()
            .1
            .iter()
            .any(|label| label == "Remove attachment Cargo.toml")
    );
    assert!(h.sent().is_empty());
}

/// A list entry with the echo's ID doesn't add a second choice. A different
/// ID with the same text but other files does. Neither send may borrow the
/// draft's chip, even after a round trip through Down.
#[gpui::test]
fn identical_text_distinguishes_files_but_an_echo_and_its_listing_are_one(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let row = DirectAgentOutput::UserPrompt {
        prompt_id: Some("old".into()),
        synthetic: false,
        text: "same".into(),
        attachments: vec!["/srv/first".into()],
        recordings: Vec::new(),
    };
    h.attach(snapshot(vec![row], None, vec![]));
    h.choose();
    assert!(h.editor_focused());
    let mut old = listed("old", Some("same"), After::First);
    old.uncertain = true;
    old.attachments = vec!["/srv/first".into()];
    let mut new = listed("new", Some("same"), After::Prompt("old".into()));
    new.attachments = vec!["/srv/second".into()];
    h.send(messages(vec![old, new], false));
    assert_eq!(h.history(), ["same", "same"]);
    h.attach_file(real_file(), "/srv/mine");
    h.type_in("draft");
    for (key, path) in [
        ("up", "/srv/second"),
        ("up", "/srv/first"),
        ("down", "/srv/second"),
        ("down", "/srv/mine"),
    ] {
        keys(h.cx, key);
        assert_eq!(h.read(|v, _| v.chips()), [path]);
    }
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("draft"));
    keys(h.cx, "up up");
    assert!(h.sent().is_empty());
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt_with("same", &["/srv/first"])]);
    keys(h.cx, "up up");
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/mine"]);
}

/// A list entry can lack paths even after saving. The local copy is useful
/// only while that entry survives. It must not outlive the host's bound or
/// keep the view waiting for another acknowledgement.
#[gpui::test]
fn eviction_retires_a_local_file_fallback(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![], None, vec![]));
    h.choose();
    assert!(h.editor_focused());
    h.attach_file(real_file(), "/srv/only");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt_with("", &["/srv/only"])]);
    let id = h.id_of("");
    let mut lost = listed(&id, None, After::First);
    lost.missing_files = 1;
    h.send(messages(vec![lost], false));
    h.send(saved(vec![id]));
    h.present();
    assert!(!h.read(|v, _| v.holds_submitted_work()));
    assert!(!h.has_element(super::super::view::MISSING_FILES_ROW_ID));
    keys(h.cx, "up");
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/only"]);
    keys(h.cx, "down");
    let replacements = (0..farhelm_proto::direct_agent::DIRECT_AGENT_MAX_UNDELIVERED)
        .map(|i| listed(&i.to_string(), Some("newer"), After::First))
        .collect();
    h.send(messages(replacements, false));
    assert_eq!(h.history(), ["newer"]);
    keys(h.cx, "up up");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("newer"));
    assert!(h.read(|v, _| v.chips()).is_empty());
    assert!(h.sent().is_empty());
}

/// The only thing identifying the displaced draft is its pending upload.
/// Editing the recalled text moves that slot into history before the view
/// goes away. Completion must leave the edited prompt and the other chat alone.
#[gpui::test]
fn an_upload_only_draft_displaced_before_completion_survives_without_a_view(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![user_prompt("earlier")], None, vec![]));
    h.choose();
    assert!(h.editor_focused());
    h.drop_file(&real_file());
    let upload = h.upload(UploadSource::File(real_file()));
    keys(h.cx, "up");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("earlier"));
    h.type_in("!");
    assert_eq!(h.kept_draft(), Some(("earlier!".into(), vec![])));
    assert_eq!(h.history(), ["earlier"]);
    assert!(h.sent().is_empty());
    let old = h.view.downgrade();
    h.show_other_session("s2");
    assert!(old.upgrade().is_none());
    assert!(!upload.abandoned());
    upload.answer(Ok("/srv/late".into()));
    settle(h.cx);
    assert!(h.read(|v, _| v.chips()).is_empty());
    assert_eq!(h.kept_draft(), Some(("earlier!".into(), vec![])));
    h.remount();
    h.attach(snapshot(vec![], None, vec![]));
    h.choose();
    assert!(h.editor_focused());
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("earlier!"));
    assert_eq!(h.history(), [""]);
    keys(h.cx, "up");
    assert!(h.sent().is_empty());
    h.send_chips("", vec!["/srv/late".into()]);
}

/// A full recalled entry must refuse a drop even when the displaced draft
/// has room. A later accepted drop on a different entry ends the walk and
/// keeps the original draft as a separate choice.
#[gpui::test]
fn a_refused_drop_during_recall_preserves_both_drafts(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let paths: Vec<_> = (0..32).map(|i| format!("/srv/{i}")).collect();
    let full = DirectAgentOutput::UserPrompt {
        prompt_id: Some("full".into()),
        synthetic: false,
        text: "full".into(),
        attachments: paths.clone(),
        recordings: vec![],
    };
    h.attach(snapshot(vec![user_prompt("older"), full], None, vec![]));
    h.choose();
    assert!(h.editor_focused());
    h.attach_file(real_file(), "/srv/mine");
    h.type_in("draft");
    keys(h.cx, "up");
    assert_eq!(h.read(|v, _| v.chips()), paths);
    h.drop_file(&real_file());
    h.assert_attachment_note(ONE_REFUSED);
    h.assert_uploads_done();
    assert_eq!(h.read(|v, _| v.chips()), paths);
    keys(h.cx, "down");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("draft"));
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/mine"]);
    keys(h.cx, "up up");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("older"));
    h.attach_file(real_file(), "/srv/new");
    keys(h.cx, "down");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("older"));
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/new"]);
    keys(h.cx, "up");
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/mine"]);
    assert!(h.sent().is_empty());
    h.send_chips("draft", vec!["/srv/mine".into()]);
}

/// Up takes a copy of the entry. If the upload updates only the stored
/// draft, Enter sends the copy without the file the user dropped.
#[gpui::test]
fn an_upload_finishing_on_the_recalled_draft_goes_out_with_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![user_prompt("earlier")], None, vec![]));
    h.choose();
    assert!(h.editor_focused());
    h.type_in("mine");
    h.drop_file(&real_file());
    let upload = h.upload(UploadSource::File(real_file()));
    keys(h.cx, "up");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("earlier"));
    h.type_in("!");
    assert_eq!(h.history(), ["earlier", "mine"]);
    keys(h.cx, "up");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("mine"));
    assert!(h.read(|v, _| v.chips()).is_empty());
    upload.answer(Ok("/srv/late".into()));
    h.present();
    assert!(h.sent().is_empty());
    h.send_chips("mine", vec!["/srv/late".into()]);
}

/// An upload can make an empty entry recallable just behind the one on
/// screen. Up must reach that new file in one step, and Down must come
/// back to the same words. The late chip belongs only to history, so
/// it cannot bring up the unfinished-input question.
#[gpui::test]
fn a_late_file_only_entry_does_not_move_the_walk(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![user_prompt("earlier")], None, vec![]));
    h.choose();
    assert!(h.editor_focused());
    h.drop_file(&real_file());
    let upload = h.upload(UploadSource::File(real_file()));
    keys(h.cx, "up");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("earlier"));
    h.type_in("!");
    keys(h.cx, "ctrl-c");
    assert_eq!(h.history(), ["earlier", "earlier!"]);
    assert!(h.read(|_, cx| crate::drafts::unfinished(cx)).is_empty());
    keys(h.cx, "up");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("earlier!"));
    upload.answer(Ok("/srv/late".into()));
    h.present();
    assert_eq!(h.history(), ["earlier", "", "earlier!"]);
    assert!(h.read(|v, _| v.chips()).is_empty());
    keys(h.cx, "up");
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/late"]);
    keys(h.cx, "down");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("earlier!"));
    keys(h.cx, "down");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some(""));
    assert!(h.read(|v, _| v.chips()).is_empty());
    assert!(h.read(|_, cx| crate::drafts::unfinished(cx)).is_empty());
    assert!(h.sent().is_empty());
}

/// Move the draft owning the recording to history by editing a different prompt.
/// The new draft stays in the editor. Quit and Replace tests must clear it themselves to
/// isolate the history-only case (R-WP6AH, R-CR7XB).
fn displaced_recording(h: &mut Harness<'_>) -> FakeAnswer<String> {
    h.attach(snapshot(vec![user_prompt("earlier")], None, vec![]));
    h.choose();
    assert!(h.editor_focused());
    h.type_in("é");
    let upload = h.voice_upload("Listen");
    keys(h.cx, "up");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("earlier"));
    h.type_in("!");
    assert_eq!(h.history(), ["earlier", "é"]);
    upload
}

/// The bar must retain both the reason and the path, including after reopening the folder.
/// Send needs that path to reuse the file in the same session (R-37E83).
fn moved_recording(h: &mut Harness<'_>) -> recordings::Kept {
    let kept = h.kept_recording().expect("recording on the bar");
    assert_eq!(kept.reason, Some(Stopped::NotSent(Undelivered::DraftMoved)));
    assert_eq!(
        h.cx.update(|_, cx| recordings::host_path(kept.id, cx))
            .as_deref(),
        Some("/srv/late.wav")
    );
    kept
}

/// History alone cannot protect audio. A new Send must attach the original host
/// file to the current draft exactly once, without posting the prompt.
#[gpui::test]
fn a_late_recording_stays_on_the_bar(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    displaced_recording(&mut h).answer(Ok("/srv/late.wav".into()));
    h.present();
    let kept = moved_recording(&mut h);
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("earlier!"));
    assert!(h.read(|v, _| v.chips()).is_empty());
    keys(h.cx, "up");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("é"));
    assert!(h.read(|v, _| v.chips()).is_empty());
    keys(h.cx, "down");
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, |v, cx| v.voice_attach(kept.id, None, cx)));
    h.present();
    h.assert_uploads_done();
    assert_eq!(h.kept_recording(), None);
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/late.wav"]);
    assert!(h.sent().is_empty());
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [recorded_prompt(
            "earlier!\nListen",
            "/srv/late.wav",
            Some(9..15)
        )]
    );
}

/// A command fill changes the displayed spelling without ending the walk.
/// Neither that copy nor the stored entry can take delivery of the recording.
#[gpui::test]
fn a_late_recording_preserves_a_command_fill(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(vec![user_prompt("earlier")], None, vec![]),
        settings(),
    ));
    h.choose();
    h.type_in("/model");
    keys(h.cx, "escape");
    let upload = h.voice_upload("Listen");
    keys(h.cx, "up");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("earlier"));
    h.type_in("!");
    keys(h.cx, "up");
    keys(h.cx, "enter");
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("/model "));
    upload.answer(Ok("/srv/late.wav".into()));
    h.present();
    moved_recording(&mut h);
    assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("/model "));
    assert!(h.read(|v, _| v.chips()).is_empty());
    assert_eq!(h.history(), ["earlier", "/model"]);
    h.read(|_, cx| {
        let [saved] = crate::drafts::prompt_history("s1", cx) else {
            panic!("only the displaced draft belongs to local history");
        };
        assert!(saved.recordings.is_empty());
        assert!(saved.attachments.is_empty());
    });
    assert!(h.sent().is_empty());
}

/// Unlike viewing a history entry, editing it resumes its uploads. Enter
/// leaves the audio for the next draft and must not send a second prompt.
#[gpui::test]
fn recalled_recordings_follow_an_edit_or_a_submission(cx: &mut TestAppContext) {
    for send in [false, true] {
        let mut h = harness(cx);
        let upload = displaced_recording(&mut h);
        keys(h.cx, "up");
        assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("é"));
        if send {
            keys(h.cx, "enter");
            assert_eq!(h.sent(), [send_prompt("é")]);
        } else {
            h.type_in("!");
        }
        upload.answer(Ok("/srv/late.wav".into()));
        h.present();
        assert_eq!(h.kept_recording(), None);
        assert_eq!(h.read(|v, _| v.chips()), ["/srv/late.wav"]);
        let expected = if send { "Listen" } else { "é!\nListen" };
        assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some(expected));
        assert!(h.sent().is_empty());
    }
}

/// Exercise the retained draft checks for Quit and skipped Replace (R-WP6AH, R-CR7XB).
/// Reopen the saved recording from disk and send to a different session, where
/// the old path is useless. Only the original audio can produce the upload.
#[gpui::test]
fn a_displaced_recording_survives_quit_and_can_move_to_another_session(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let mut h = harness(cx);
    h.cx.update(|_, cx| recordings::open(folder.path().to_owned(), cx));
    let upload = displaced_recording(&mut h);
    keys(h.cx, "ctrl-c");
    assert!(h.read(|_, cx| crate::drafts::unfinished(cx).is_empty()));
    assert!(!h.read(|_, cx| crate::drafts::replacement_loss("s1", cx)));
    upload.answer(Ok("/srv/late.wav".into()));
    h.present();
    let kept = moved_recording(&mut h);
    assert!(h.read(|_, cx| recordings::is_saved(kept.id, cx)));
    h.cx.update(|_, cx| {
        recordings::install(cx);
        recordings::open(folder.path().to_owned(), cx);
    });
    settle(h.cx);
    let reopened = moved_recording(&mut h);
    assert_eq!(reopened.id, kept.id);

    let (mut requests, transfers) = FakeTransfers::new();
    let queue = h.read(|v, _| v.attachments().downgrade());
    h.cx.update(|_, cx| {
        recordings::sending(reopened.id, "s2", None, cx).unwrap();
        assert!(recordings::host_path(reopened.id, cx).is_none());
        assert!(recordings::upload(
            reopened.id,
            "voice.wav".into(),
            Some(transfers),
            queue,
            cx
        ));
    });
    settle(h.cx);
    let mut uploads = requests.take();
    assert_eq!(uploads.len(), 1);
    let FakeTransfer::Upload {
        session,
        source,
        answer,
        ..
    } = uploads.remove(0)
    else {
        panic!("expected a new upload");
    };
    assert_eq!(session, "s2");
    let wav = crate::voice::wav(&vec![0; 6 * crate::voice::SAMPLE_RATE as usize]);
    assert_eq!(source, UploadSource::Bytes(wav));
    answer.answer(Ok("/srv/new.wav".into()));
    settle(h.cx);
}

/// Recalling an upload's owner and editing it takes the upload back from history.
/// Sending before completion leaves the slot with the successor, as for a fresh draft.
#[gpui::test]
fn recalled_uploads_follow_an_edit_or_a_submission(cx: &mut TestAppContext) {
    for send in [false, true] {
        let mut h = harness(cx);
        h.attach(snapshot(vec![user_prompt("earlier")], None, vec![]));
        h.choose();
        h.type_in("mine");
        h.drop_file(&real_file());
        let upload = h.upload(UploadSource::File(real_file()));
        keys(h.cx, "up");
        h.type_in("!");
        keys(h.cx, "up");
        assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("mine"));
        if send {
            keys(h.cx, "enter");
            assert_eq!(h.sent(), [send_prompt("mine")]);
        } else {
            h.type_in("!");
        }
        upload.answer(Ok("/srv/late".into()));
        h.present();
        assert_eq!(h.read(|v, _| v.chips()), ["/srv/late"]);
        assert!(h.sent().is_empty());
    }
}

/// A closed run has nowhere to attach a replacement file. Keep its count in
/// the note, without promising an action the user cannot take.
#[gpui::test]
fn a_closed_run_folds_missing_files_into_the_note(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![], None, vec![]));
    h.choose();
    missing_file(&mut h);
    h.send(DirectAgentOutput::Exited {
        code: Some(0),
        signal: None,
    });
    h.present();
    assert!(!h.has_element(super::super::view::MISSING_FILES_ROW_ID));
    assert_eq!(
        test_support::label(h.cx, NOTE_ID).as_deref(),
        Some("Missing from prompt history: 1 file.")
    );
}

/// The session list can hide a row between the host reporting an interruption and
/// Quit first checking for unfinished work. Neither the filter nor a missing view
/// should create or erase a recovery offer. Only the next status can resolve it.
#[gpui::test]
fn filtering_preserves_the_last_queue_and_launch_recovery_offer(cx: &mut TestAppContext) {
    use crate::drafts;
    use farhelm_proto::ui_channel::{Collection, CollectionChanges, ListCounts};

    let (mut helm, connection) = test_support::started(cx);
    let keys = ["a:s", "b:s", "c:s", "d:s"];
    let mut ordinary = test_support::sessions(&keys);
    for entry in &mut ordinary.entries {
        entry.value["status"] = serde_json::json!({"state": "idle"});
    }
    helm.connect(vec![ordinary.clone()]);
    cx.run_until_parked();
    assert!(test_support::current(&connection, cx).is_some());
    cx.update(|cx| {
        for key in ["a:s", "b:s"] {
            drafts::waiting(key, cx).borrow_mut().messages = queue(&["waiting"], 1);
        }
        for key in ["c:s", "d:s"] {
            drafts::keep_initial(key, "first".into(), cx);
        }
        assert!(drafts::unfinished(cx).is_empty());
    });

    let hide = || {
        let mut meta = test_support::meta(&[]);
        meta.counts = Some(ListCounts {
            total: 4,
            matching: Some(0),
            truncated: false,
        });
        CollectionChanges {
            collection: Collection::Sessions,
            meta,
            upsert: vec![],
            remove: keys.iter().map(|key| (*key).to_owned()).collect(),
        }
    };
    let show = |rows: CollectionState| CollectionChanges {
        collection: rows.collection,
        meta: rows.meta,
        upsert: rows.entries,
        remove: vec![],
    };

    // No view or exit check observes these statuses before the filter takes effect.
    let mut interrupted = ordinary.clone();
    for index in [0, 2] {
        interrupted.entries[index].value["status"] = serde_json::json!({"state": "interrupted"});
    }
    helm.push(show(interrupted));
    helm.push(hide());
    cx.run_until_parked();
    cx.update(|cx| {
        let store = crate::session::current_store(cx).unwrap();
        assert!(
            store
                .read(cx)
                .collections()
                .get::<farhelm_proto::ui_channel::SessionRow>("a:s")
                .is_none()
        );
        assert_eq!(drafts::unfinished(cx), ["a:s", "c:s"]);
        for key in keys {
            assert_eq!(
                drafts::replacement_loss(key, cx),
                matches!(key, "a:s" | "c:s"),
                "{key}"
            );
        }
    });
    helm.push(show(ordinary));
    helm.push(hide());
    cx.run_until_parked();
    cx.update(|cx| {
        assert!(drafts::unfinished(cx).is_empty());
        assert!(keys.iter().all(|key| !drafts::replacement_loss(key, cx)));
        assert_eq!(
            drafts::last_queue("a:s", cx).unwrap().borrow().messages[0].text,
            "waiting"
        );
        assert_eq!(
            drafts::last_queue("c:s", cx).unwrap().borrow().initial(),
            Some(("first", false))
        );
    });
}

/// A new queue can contain the same words as the interrupted one. Only a
/// reattachment to the old prompts inherits the warning. A complete listing
/// that proves deletion must also silence an offscreen draft through the next
/// filter. If the same session returns, its draft is still there.
#[gpui::test]
fn hidden_recovery_expires_with_the_queue_or_session(cx: &mut TestAppContext) {
    use crate::drafts;
    use farhelm_proto::ui_channel::{Collection, CollectionChanges, ListCounts};

    let (mut helm, connection) = test_support::started(cx);
    let mut rows = test_support::sessions(&["a:s", "b:s"]);
    for row in &mut rows.entries {
        row.value["status"] = serde_json::json!({"state": "interrupted"});
    }
    helm.connect(vec![rows]);
    cx.run_until_parked();
    assert!(test_support::current(&connection, cx).is_some());
    cx.update(|cx| {
        drafts::waiting("a:s", cx)
            .borrow_mut()
            .replace_messages(&queue(&["waiting"], 1));
        drafts::keep_initial("b:s", "first".into(), cx);
    });
    let empty = |total, remove| {
        let mut meta = test_support::meta(&[]);
        meta.counts = Some(ListCounts {
            total,
            matching: Some(0),
            truncated: false,
        });
        CollectionChanges {
            collection: Collection::Sessions,
            meta,
            upsert: vec![],
            remove,
        }
    };
    helm.push(empty(2, vec!["a:s".into(), "b:s".into()]));
    cx.run_until_parked();
    cx.update(|cx| {
        let remounted = drafts::waiting("a:s", cx);
        remounted
            .borrow_mut()
            .replace_messages(&queue(&["waiting"], 1));
        assert_eq!(drafts::unfinished(cx), ["a:s", "b:s"]);
        remounted
            .borrow_mut()
            .replace_messages(&queue(&["waiting"], 2));
        assert_eq!(drafts::unfinished(cx), ["b:s"]);
        assert!(!drafts::replacement_loss("a:s", cx));
        assert!(drafts::hidden_label("a:s", cx).is_some());
        remounted.borrow_mut().replace_messages(&[]);
        drafts::settled_input("a:s", &remounted, cx);
        assert!(drafts::hidden_label("a:s", cx).is_none());
    });
    cx.update(|cx| {
        let mut draft = drafts::PromptDraft::default();
        draft.draft.text = "still here".into();
        drafts::keep_prompt("a:s", draft, cx);
        assert_eq!(drafts::unfinished(cx), ["a:s", "b:s"]);
    });
    // Nothing changes in the empty list except the scope it covers.
    helm.push(CollectionChanges {
        meta: test_support::meta(&[]),
        ..empty(0, vec![])
    });
    helm.push(empty(0, vec![]));
    cx.run_until_parked();
    cx.update(|cx| {
        assert!(!crate::session::proven_gone("b:s", cx));
        assert!(drafts::unfinished(cx).is_empty());
        assert!(!drafts::replacement_loss("b:s", cx));
        assert!(!drafts::replacement_loss("a:s", cx));
        assert_eq!(drafts::prompt_text("a:s", cx), Some("still here"));
    });
    helm.push(CollectionChanges {
        upsert: test_support::sessions(&["a:s"]).entries,
        meta: test_support::meta(&["a:s"]),
        ..empty(1, vec![])
    });
    helm.push(empty(1, vec!["a:s".into()]));
    cx.run_until_parked();
    cx.update(|cx| {
        assert_eq!(drafts::unfinished(cx), ["a:s"]);
        assert!(drafts::replacement_loss("a:s", cx));
    });
}
