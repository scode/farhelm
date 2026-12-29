//! Tests of the SSH sign-in a container host's new address can need before it is saved ([`super::super::new_address`]):
//! where the question shows, what repeats the save, and everything that must end the sign-in without saving.
//!
//! The helm decides whether an address needs a sign-in at all, so these tests answer the first save with its 202 and
//! play the helm's part from there: the pushed question, the pushed result, and the reply to the repeated save.

use farhelm_proto::ui_channel::{
    Collection, CollectionState, KeyedEntry, SshConnectionPurpose, SshQuestion, SshQuestionTarget,
};

use super::*;
use crate::test_support::meta;

/// The attempt the helm names in its 202, and the question it asks. They differ, so an answer sent to the attempt or a
/// cancel sent to the question fails the test.
const ATTEMPT: &str = "move";
const QUESTION: &str = "question-move";
/// The question's answer field, drawn inside the settings dialog here.
const ANSWER: &str = "ssh-sign-in-answer";
const PART: &str = "host-settings-destination-sign-in";

/// The collection of finished sign-ins with `entries`, by attempt.
fn completions(entries: Vec<KeyedEntry>) -> CollectionState {
    let order: Vec<&str> = entries.iter().map(|entry| entry.key.as_str()).collect();
    CollectionState {
        collection: Collection::SshSignInCompletions,
        meta: meta(&order),
        entries,
    }
}

/// The question about `build-box`'s new address, as the helm publishes it.
fn question() -> SshQuestion {
    SshQuestion {
        id: QUESTION.into(),
        attempt: ATTEMPT.into(),
        target: SshQuestionTarget::Host { host: 2 },
        purpose: SshConnectionPurpose::Setup,
        startup: false,
        new_address: Some("newbox".into()),
        prompt: "Verification code:".into(),
        first_prompt: true,
        repeated_prompt: false,
        notice: false,
        link: None,
        expires_at: i64::MAX,
    }
}

/// Push the open questions as `shown`, with the test's own one gone when it is not among them.
fn push_question(helm: &mut FakeHelm, shown: &[SshQuestion], cx: &mut VisualTestContext) {
    let state = crate::sign_in::tests::questions(shown);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: shown
            .is_empty()
            .then(|| QUESTION.to_owned())
            .into_iter()
            .collect(),
    });
    settle(cx);
}

/// The helm publishes how the attempt ended, taking its question away in the same breath: ready, or failed with
/// `reason`.
fn finish(helm: &mut FakeHelm, reason: Option<&str>, cx: &mut VisualTestContext) {
    push_question(helm, &[], cx);
    complete_attempt(helm, reason, cx);
}

/// A setup result can follow either a normal question removal or expiry.
fn complete_attempt(helm: &mut FakeHelm, reason: Option<&str>, cx: &mut VisualTestContext) {
    let value = match reason {
        None => json!({ "attempt": ATTEMPT, "result": "ready" }),
        Some(reason) => json!({ "attempt": ATTEMPT, "result": "failed", "reason": reason }),
    };
    push_completion(helm, value, cx);
}

/// A shared attempt can also deliver a cancellation. Keep its wire value intact.
fn push_completion(helm: &mut FakeHelm, value: serde_json::Value, cx: &mut VisualTestContext) {
    let state = completions(vec![KeyedEntry {
        key: ATTEMPT.into(),
        value,
    }]);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(cx);
}

/// `build-box`'s settings with "newbox" typed as its destination and saved, the save answered with the pending
/// sign-in, and the question shown under the field.
fn asked(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, _, cx) = open_panel(
        cx,
        vec![
            hosts(&reference_hosts()),
            crate::sign_in::tests::questions(&[]),
            completions(Vec::new()),
        ],
    );
    cx.simulate_resize(size(px(TALL.0), px(TALL.1)));
    settle(cx);
    open_from_menu(&mut helm, cx, "host-menu-toggle-2");
    save_newbox(&mut helm, cx);
    push_question(&mut helm, &[question()], cx);
    assert!(drawn(cx, ANSWER), "the premise: the question is shown");
    (helm, cx)
}

/// Failure releases the host but leaves the expired question in the editor. Dismiss must keep the unsaved
/// address without sending either a late answer or a save.
#[gpui::test]
fn expired_address_question_waits_for_dismissal(cx: &mut TestAppContext) {
    let (mut helm, cx) = asked(cx);
    assert!(answer_focused(cx));
    keys(cx, "a b");
    crate::sign_in::tests::expire_question(&mut helm, QUESTION, &[], cx);
    complete_attempt(&mut helm, Some("SSH sign-in question expired"), cx);
    assert_eq!(host_work(cx), None);
    assert!(drawn(cx, "ssh-sign-in-expired"));
    keys(cx, "c enter");
    click(cx, "ssh-sign-in-cancel");
    assert!(!drawn(cx, PART));
    assert_eq!(typed(cx), "newbox");
    assert!(helm.commands().is_empty());
}

/// A quiet end for Update must still release an editor if another save made the typed address
/// match the stored route. Keep the text and explain the interrupted save without replaying it.
#[gpui::test]
fn cancelling_a_shared_check_releases_the_address_editor(cx: &mut TestAppContext) {
    let (mut helm, cx) = asked(cx);
    push_question(&mut helm, &[], cx);
    push_completion(
        &mut helm,
        json!({
            "attempt": ATTEMPT, "result": "cancelled", "reason": "Sign-in stopped."
        }),
        cx,
    );
    assert!(!drawn(cx, PART));
    assert_eq!(typed(cx), "newbox");
    assert_eq!(
        label(cx, "host-settings-destination-error").as_deref(),
        Some("Sign-in stopped.")
    );
    assert_eq!(host_work(cx), None);
    assert!(helm.commands().is_empty());
    click(cx, "host-settings-destination-save");
    destination_save(&mut helm);
}

/// Type "newbox" into the Destination field, save it, and answer that save with the pending sign-in.
fn save_newbox(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    click(cx, "host-settings-edit-destination");
    select_all_text(cx);
    keys(cx, "n e w b o x enter");
    let id = destination_save(helm);
    helm.reply(id, 202, Some(json!({ "attempt": ATTEMPT })));
    settle(cx);
}

/// The one command sent since the last call, which must be the Destination save of "newbox"; its id.
fn destination_save(helm: &mut FakeHelm) -> u64 {
    let (id, path, body) = one_command(helm);
    assert_eq!(path, "/api/hosts/2/destination");
    assert_eq!(body, json!({ "ssh": "newbox" }));
    id
}

/// The one command sent since the last call must be the attempt's cancel; answer it.
fn cancelled(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let (id, path, _) = one_command(helm);
    assert_eq!(path, format!("/api/ssh-sign-in-drafts/{ATTEMPT}/cancel"));
    helm.reply(id, 204, None);
    settle(cx);
}

/// What the Destination field holds in the dialog opened last.
fn typed(cx: &mut VisualTestContext) -> String {
    let dialog = dialog(cx);
    cx.update(|_, cx| dialog.read(cx).destination.draft().value().clone())
}

/// Move focus from the question back into the address field, as Shift+Tab or a click there would.
fn focus_address(cx: &mut VisualTestContext) {
    let dialog = dialog(cx);
    cx.update(|window, cx| {
        let field = dialog.read(cx).input(Field::Destination).input();
        let field = field.focus_handle(cx);
        focus::focus_in_layer(&field, &focus::Mark::take(cx), window, cx);
    });
    settle(cx);
    assert!(field_focused(cx, Field::Destination), "the premise");
}

/// Whether focus is in the question's answer field.
fn answer_focused(cx: &mut VisualTestContext) -> bool {
    let dialog = dialog(cx);
    cx.update(|window, cx| {
        let form = dialog.read(cx).destination_question().cloned();
        form.is_some_and(|form| form.read(cx).first_stop(cx).is_focused(window))
    })
}

/// Why this matters: a container host's new address is confirmed over SSH before it is saved, and SSH may have to ask
/// the user something first (R-S6JK2, R-17698). The answer belongs where the user typed the address, and the save must
/// then finish by itself with exactly that address. Specified: the question shows under the field with focus in its
/// answer, while the typed address counts as unsaved with no save out; Enter answers the question by its own id; once
/// the helm took the answer and reports the sign-in ready, the same save goes out once; its success closes the field
/// with focus on Edit.
#[gpui::test]
fn a_new_address_asks_under_its_field_and_is_saved_after_the_answer(cx: &mut TestAppContext) {
    let (mut helm, cx) = asked(cx);
    assert!(answer_focused(cx), "the question took focus from Save");
    assert!(drawn(cx, PART));
    let dialog = dialog(cx);
    let (saving, unsaved) = cx.update(|_, cx| dialog.read(cx).close_state(cx));
    assert!(!saving && unsaved.connection, "unsaved, with no save out");

    keys(cx, "4 2 enter");
    let (answer, path, body) = one_command(&mut helm);
    assert_eq!(path, format!("/api/ssh-questions/{QUESTION}"));
    assert_eq!(body, json!({ "action": "send", "answer": "42" }));
    helm.reply(answer, 204, None);
    settle(cx);
    finish(&mut helm, None, cx);

    let save = destination_save(&mut helm);
    assert!(!drawn(cx, PART), "the question went with the sign-in");
    push_build_box(
        &mut helm,
        |host| host.destination = Some("newbox".into()),
        cx,
    );
    helm.reply(save, 200, None);
    settle(cx);
    assert_eq!(editing(cx), None, "the saved field closed");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-settings-edit-destination"),
        "the answer was the user's last action, so focus follows the save"
    );
    assert!(helm.commands().is_empty(), "saved once");
}

/// When a push catches up with the address there is no longer a reason to
/// ask about that draft on Close. Both exits now drop the masked answer
/// immediately. A section switch keeps the sign-in and stays safe.
#[gpui::test]
fn a_sign_in_answer_alone_makes_close_and_cancel_destructive(cx: &mut TestAppContext) {
    let (mut helm, cx) = asked(cx);
    push_build_box(
        &mut helm,
        |host| host.destination = Some("newbox".into()),
        cx,
    );
    let editor = dialog(cx);
    assert!(!cx.update(|_, cx| editor.read(cx).connection_unsaved(cx)));
    assert!(answer_focused(cx));
    keys(cx, "4 2");
    assert!(cx.update(|_, cx| editor.read(cx).has_sign_in_answer(cx)));
    check_discard(cx, "host-settings-destination-cancel", true);
    check_discard(cx, "host-settings-close", true);
    check_discard(cx, "host-settings-footer-close", true);
    check_discard(cx, page_button(Page::Permissions), false);
    assert!(helm.commands().is_empty());
}

/// Why this matters: a sign-in the user cancelled or SSH refused must leave the host's address alone and the typed one
/// ready to correct, with SSH's own words as the reason (R-17698, R-9AFPY). Specified: after a failed sign-in nothing is
/// sent, the field stays open with "newbox" and the reason under it, and the host's other settings can be saved again;
/// Save then sends the address afresh.
#[gpui::test]
fn a_failed_sign_in_keeps_the_typed_address_and_says_why(cx: &mut TestAppContext) {
    let (mut helm, cx) = asked(cx);
    finish(&mut helm, Some("Permission denied (publickey)."), cx);
    assert!(helm.commands().is_empty(), "nothing was saved");
    assert!(!drawn(cx, PART));
    assert_eq!(editing(cx), Some(Field::Destination));
    assert_eq!(typed(cx), "newbox");
    assert_eq!(
        label(cx, "host-settings-destination-error").as_deref(),
        Some("Permission denied (publickey).")
    );
    assert_eq!(host_work(cx), None, "the host's key is free again");

    click(cx, "host-settings-destination-save");
    destination_save(&mut helm);
}

/// Why this matters: only the address the sign-in was for may ever be saved (R-G9KB0), and the user must be able to give
/// up at any point without a save arriving later. Specified: editing the address, the field's Cancel, Escape with focus
/// in the address, and Discard on the close question each cancel the attempt by its id and take the question away; a
/// result that arrives anyway sends nothing. An edit keeps the field open with what is typed now.
#[gpui::test]
fn editing_or_giving_up_the_address_ends_the_sign_in(cx: &mut TestAppContext) {
    type GiveUp = fn(&mut VisualTestContext);
    let ways: [(&str, GiveUp); 4] = [
        ("edit", |cx| {
            focus_address(cx);
            keys(cx, "end 2");
        }),
        ("cancel", |cx| click(cx, "host-settings-destination-cancel")),
        ("escape", |cx| {
            focus_address(cx);
            keys(cx, "escape");
        }),
        ("discard", |cx| {
            click(cx, "host-settings-footer-close");
            click(cx, "prompt-confirm");
        }),
    ];
    let (mut helm, cx) = asked(cx);
    for (index, (way, give_up)) in ways.into_iter().enumerate() {
        if index > 0 {
            save_newbox(&mut helm, cx);
            push_question(&mut helm, &[question()], cx);
        }
        give_up(cx);
        cancelled(&mut helm, cx);
        let open = drawn(cx, "host-settings");
        assert_eq!(open, way != "discard", "{way}");
        if open {
            assert!(!drawn(cx, PART), "{way} took the question away");
            assert_eq!(
                editing(cx),
                (way == "edit").then_some(Field::Destination),
                "{way}"
            );
        }
        if way == "edit" {
            assert_eq!(typed(cx), "newbox2");
            click(cx, "host-settings-destination-cancel");
        }
        finish(&mut helm, None, cx);
        assert!(helm.commands().is_empty(), "{way}: nothing saved later");
        // The result stays in the collection, as the helm keeps it for a while; the next round needs a fresh one.
        helm.push(CollectionChanges {
            collection: Collection::SshSignInCompletions,
            meta: meta(&[]),
            upsert: Vec::new(),
            remove: vec![ATTEMPT.to_owned()],
        });
        settle(cx);
    }
}

/// Why this matters: the question sits inside the dialog, so an Escape meant for it must not take the typed address with
/// it (R-6E7NY, R-17698), the same as in Add host. Specified: Escape in the answer, and Escape on the question's Cancel,
/// each cancel the question by its own id and leave the field open; once the helm reports the sign-in cancelled, the
/// question is gone, "newbox" is still typed with the reason under it, and nothing was saved.
#[gpui::test]
fn escape_in_the_question_cancels_only_the_question(cx: &mut TestAppContext) {
    const REASON: &str = "SSH sign-in cancelled";
    let (mut helm, cx) = asked(cx);
    for on_cancel in [false, true] {
        assert!(answer_focused(cx), "the premise: focus is in the answer");
        if on_cancel {
            for _ in 0..8 {
                if focused_id(cx).as_deref() == Some("ssh-sign-in-cancel") {
                    break;
                }
                keys(cx, "tab");
            }
            assert_eq!(focused_id(cx).as_deref(), Some("ssh-sign-in-cancel"));
        }
        keys(cx, "escape");
        let (cancel, path, body) = one_command(&mut helm);
        assert_eq!(path, format!("/api/ssh-questions/{QUESTION}"));
        assert_eq!(body, json!({ "action": "cancel" }));
        assert_eq!(editing(cx), Some(Field::Destination));
        helm.reply(cancel, 204, None);
        settle(cx);

        finish(&mut helm, Some(REASON), cx);
        assert!(!drawn(cx, PART), "the question went");
        assert_eq!(editing(cx), Some(Field::Destination));
        assert_eq!(typed(cx), "newbox");
        assert_eq!(
            label(cx, "host-settings-destination-error").as_deref(),
            Some(REASON)
        );
        assert!(helm.commands().is_empty(), "nothing was saved");

        // The next round starts from a fresh Save of the same address. The helm keeps a result for a while, so the test
        // takes it away first.
        helm.push(CollectionChanges {
            collection: Collection::SshSignInCompletions,
            meta: meta(&[]),
            upsert: Vec::new(),
            remove: vec![ATTEMPT.to_owned()],
        });
        settle(cx);
        if !on_cancel {
            click(cx, "host-settings-destination-save");
            let save = destination_save(&mut helm);
            helm.reply(save, 202, Some(json!({ "attempt": ATTEMPT })));
            settle(cx);
            push_question(&mut helm, &[question()], cx);
        }
    }
}

/// Why this matters: switching sections closes an idle open field, and a user who looks at another section while SSH
/// asks must not lose the address or its question to that (R-48RSY). Specified: after a switch to Permissions and back,
/// the field and the question are still there; when the sign-in succeeds while Permissions is shown, the save goes out.
#[gpui::test]
fn switching_sections_keeps_the_question_and_the_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = asked(cx);
    show(cx, Page::Permissions);
    assert!(!drawn(cx, PART));
    show(cx, Page::Connection);
    assert!(drawn(cx, ANSWER), "the question is still there");
    assert_eq!(typed(cx), "newbox");

    show(cx, Page::Permissions);
    finish(&mut helm, None, cx);
    destination_save(&mut helm);
}

/// Why this matters: a launch dials the host's address, so no Destination save goes out during one (R-9XYC5), and a
/// launch may start while the question waits. Specified: when the sign-in succeeds with a launch in flight, nothing is
/// sent, the row says so and "newbox" stays; Save after the launch sends it.
#[gpui::test]
fn a_launch_started_meanwhile_stops_the_repeated_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = asked(cx);
    let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    finish(&mut helm, None, cx);
    assert!(helm.commands().is_empty(), "nothing went out");
    assert_eq!(
        label(cx, "host-settings-destination-launch"),
        Some(format!("Destination: {}", crate::hosts::LAUNCH_IN_FLIGHT))
    );
    assert_eq!(typed(cx), "newbox");

    helm.reply(launch, 200, None);
    settle(cx);
    click(cx, "host-settings-destination-save");
    destination_save(&mut helm);
}

/// Why this matters: the close question asks about this very address, so a sign-in that succeeds under it must neither
/// save an address the user is about to discard nor lose one they keep (R-VJ0D4, R-2805S). Specified: the result under
/// the open question sends nothing and leaves the question open; Keep editing then sends the save, and Discard closes the
/// dialog with nothing sent.
#[gpui::test]
fn a_sign_in_that_succeeds_under_the_close_question_waits_for_its_answer(cx: &mut TestAppContext) {
    let (mut helm, cx) = asked(cx);
    for keep in [true, false] {
        click(cx, "host-settings-footer-close");
        assert_eq!(
            label(cx, "prompt").as_deref(),
            Some("Discard unsaved changes in Connection?")
        );
        finish(&mut helm, None, cx);
        assert!(helm.commands().is_empty(), "the save waits for the answer");
        assert!(drawn(cx, "prompt"), "and the question stays");
        if keep {
            click(cx, "prompt-cancel");
            let save = destination_save(&mut helm);
            // The next round starts from a sign-in for the same typed address.
            helm.push(CollectionChanges {
                collection: Collection::SshSignInCompletions,
                meta: meta(&[]),
                upsert: Vec::new(),
                remove: vec![ATTEMPT.to_owned()],
            });
            helm.reply(save, 202, Some(json!({ "attempt": ATTEMPT })));
            settle(cx);
        } else {
            click(cx, "prompt-confirm");
            assert!(!any_open(cx), "Discard closed the dialog");
            assert!(helm.commands().is_empty(), "and dropped the save");
        }
    }
}
