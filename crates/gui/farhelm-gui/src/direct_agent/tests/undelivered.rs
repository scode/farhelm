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
    h.fake().drop_proven_link();
    settle(h.cx);
    let DirectAgentOutput::Snapshot(mut opened) = snapshot(vec![], None, vec![]) else {
        unreachable!()
    };
    opened.conversation = 1;
    h.attach(DirectAgentOutput::Snapshot(opened));
    assert!(h.read(|v, _| v.is_live()));
    assert!(h.history().is_empty());
}
