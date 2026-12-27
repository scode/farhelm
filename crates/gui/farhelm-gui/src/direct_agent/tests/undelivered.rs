//! Recall must work in a new window, with no copy of what the previous one typed.
//! Only the prompt list and the rows of this attachment can supply the history.

use super::*;
use farhelm_proto::direct_agent::{After, Undelivered as Listed};

/// Use an ID independent of the message. A transcript row with that ID already
/// accounts for a listed message even when its display text differs.
fn listed(id: &str, text: Option<&str>, after: After) -> Listed {
    Listed {
        prompt_id: id.into(),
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
    h.fake().attach();
    h.fake().output(snapshot(rows, None, vec![]));
    h.fake().output(messages(
        vec![
            listed("gone", Some("lost anchor"), After::Prompt("trimmed".into())),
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
}

/// Reaching the list doesn't prove the host has saved it. Up still shows
/// one copy per ID on both sides of the save. If the host omitted text the
/// outbox fills in the same slot instead of appending a second copy.
/// That local text needs a warning on Quit or Replace until the ID goes away.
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
    h.send(messages(
        vec![
            listed(&local, None, After::First),
            listed(&saved, Some("saved"), After::First),
        ],
        false,
    ));
    assert!(h.read(|v, _| v.holds_submitted_work()));
    assert_eq!(h.history(), ["local", "saved"]);
    h.send(DirectAgentOutput::PromptsSaved {
        prompt_ids: vec![local, saved],
        accepted: 2,
    });
    assert!(!h.read(|v, _| v.holds_submitted_work()));
    assert_eq!(h.history(), ["local", "saved"]);
    assert_eq!(h.read(|_, cx| crate::drafts::unfinished(cx)), ["s1"]);
    assert!(h.read(|_, cx| crate::drafts::replacement_loss("s1", cx)));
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
/// back to that text. The loss warning has to outlive the notice.
#[gpui::test]
fn a_return_in_history_still_needs_a_warning(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![], turn_one(), vec![]));
    h.choose();
    assert!(h.editor_focused());
    h.submit("first");
    assert_eq!(h.sent(), [send_prompt("first")]);
    h.type_in("second");
    h.refuse("first");
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("second"));
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("second")]);
    h.send_ours(queue_updated(&["second"], 1));
    h.present();
    assert_eq!(h.history(), ["first", "second"]);
    assert!(h.read(|_, cx| crate::drafts::prompt_text("s1", cx).is_none()));
    assert_eq!(h.read(|_, cx| crate::drafts::unfinished(cx)), ["s1"]);
    assert!(h.read(|_, cx| crate::drafts::replacement_loss("s1", cx)));
}

/// A failed launch scan can hide an interruption. Warn before losing the
/// saved queue or first message in that case, even with no editor open.
/// An ordinary wait for a first status does not invalidate delivery.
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
        assert_eq!(drafts::unfinished(cx), ["a:s", "b:s"]);
        assert!(drafts::replacement_loss("a:s", cx));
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
