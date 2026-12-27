//! Tests of what a Save of the Tensorlake key does before it sends the key: the check, the question it can lead to, and
//! how both key forms, the footer and closing Settings treat them.
//!
//! Farhelm keeps one key. A key of another project saved in its place leaves every sandbox of the first one running and
//! costing money, with nothing in Farhelm that can stop it. So the user hears about it before the old key is gone.
//!
//! The helpers are those of the section's own tests (`super::tensorlake_tests`) and the dialog's (`super::tests`).

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::tensorlake::{KeyCheck, RecordedEntry};
use farhelm_proto::ui_channel::Preferences;
use gpui::{TestAppContext, VisualTestContext};
use serde_json::json;

use super::Section;
use super::recipe_tests::pressable;
use super::tensorlake_tests::{account, one_account_save, one_key_check, press, show_tensorlake};
use super::tests::{
    CREDENTIALS_SAVE, DIALOG_BODY, TENSORLAKE_DISCARD, TENSORLAKE_SAVE, available, click_section,
    drawn, fill, into_view, label_of, open_rail, open_rail_serving, painted, preference_work,
    section_button, sent, shows_whole,
};
use crate::test_support::{any_open, click, focused_id, keys, settle};

/// The saved key belongs to both pages. Neither changing page nor trying to import a
/// configuration may release the other form or dismiss an unanswered removal question.
#[gpui::test]
fn clear_holds_the_other_form_and_import_until_cancelled(cx: &mut TestAppContext) {
    let (mut transfers, served) = farhelm_helm_client::fake::transfers::FakeTransfers::new();
    let (mut helm, cx, _gear) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    super::tensorlake_tests::show_a_saved_key(&mut helm, cx);
    press(cx, "tensorlake-key-clear");
    click_section(cx, Section::Credentials);
    answer_credentials(&mut helm, cx);
    assert!(busy(cx, "tensorlake-key-clear"));
    assert!(
        label_of(cx, "tensorlake-key-working")
            .unwrap()
            .contains("Settings → Tensorlake")
    );
    click_section(cx, Section::Transfer);
    click(cx, super::transfer::IMPORT_ID);
    settle(cx);
    assert!(!cx.did_prompt_for_paths());
    assert!(
        label_of(cx, super::transfer::IMPORT_OUTCOME_ID)
            .unwrap()
            .starts_with("Not imported: confirm or cancel the Tensorlake API key prompt")
    );
    assert!(transfers.take().is_empty());
    click_section(cx, Section::Tensorlake);
    press(cx, "prompt-cancel");
    click_section(cx, Section::Credentials);
    // Each visit refreshes the catalog. This must be the only request after Cancel.
    answer_credentials(&mut helm, cx);
    assert_eq!(pressable(cx, "tensorlake-key-clear"), Some(true));
    assert_eq!(sent(&mut helm), []);
}

/// What the question says for [`ask`]'s two entries.
const QUESTION: &str = "Farhelm couldn't confirm that this key can see: sandbox farhelm-host-k7q2, snapshot snap-1 for \
                        recipe rust-dev. If you save this key, Farhelm keeps them on record, but may not be able to \
                        manage or delete them. They may keep costing money.";

/// Settings → Tensorlake with no key saved and `key` typed.
fn typed<'a>(cx: &'a mut TestAppContext, key: &str) -> (FakeHelm, &'a mut VisualTestContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let read = show_tensorlake(&mut helm, cx);
    helm.reply(read.id, 200, Some(account(false, false)));
    settle(cx);
    fill(cx, "tensorlake-key", key);
    (helm, cx)
}

/// Answer the check `id` with a sandbox and a snapshot the key was not confirmed to see.
fn ask(helm: &mut FakeHelm, cx: &mut VisualTestContext, id: u64) {
    let check = KeyCheck {
        unconfirmed: vec![
            RecordedEntry::HostSandbox {
                name: "farhelm-host-k7q2".into(),
            },
            RecordedEntry::Snapshot {
                recipe: "rust-dev".into(),
                id: "snap-1".into(),
            },
        ],
    };
    helm.reply(id, 200, Some(serde_json::to_value(check).unwrap()));
    settle(cx);
}

/// Whether the control `id` is drawn busy, which keeps focus on it (R-7P3DR), rather than disabled.
fn busy(cx: &mut VisualTestContext, id: &str) -> bool {
    available(cx, id) == Some(true) && pressable(cx, id) == Some(false)
}

/// Answer the one read that showing Credentials sends, with an empty catalog.
fn answer_credentials(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let reads = sent(helm);
    assert_eq!(reads.len(), 1, "{reads:?}");
    assert_eq!(reads[0].path, "/api/credentials");
    helm.reply(reads[0].id, 200, Some(json!([])));
    settle(cx);
}

/// Specified: Save sends only the check, with the typed key in its body, and holds the form as a save does: Saving,
/// Save busy, no Discard. A key with something unconfirmed is not saved. The form asks, names what it could not
/// confirm, and starts on Cancel, so Enter keeps the old key and the typed one. Save again and "Save anyway" saves
/// exactly the key that was checked.
#[gpui::test]
fn a_key_that_may_lose_sandboxes_is_saved_only_after_the_question(cx: &mut TestAppContext) {
    let (mut helm, cx) = typed(cx, "fictional-other-key");
    click(cx, TENSORLAKE_SAVE);
    let (check, key) = one_key_check(&mut helm);
    assert_eq!(key, "fictional-other-key");
    assert_eq!(preference_work(cx), None, "no save is out yet");
    assert!(busy(cx, TENSORLAKE_SAVE), "Save is busy, not disabled");
    assert!(!drawn(cx, TENSORLAKE_DISCARD), "Discard is not offered");
    assert!(drawn(cx, "tensorlake-key-working"));

    ask(&mut helm, cx, check);
    assert_eq!(label_of(cx, "prompt").as_deref(), Some(QUESTION));
    assert_eq!(sent(&mut helm), [], "nothing is saved yet");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(!drawn(cx, TENSORLAKE_DISCARD), "Cancel is the way back");
    keys(cx, "enter");
    assert!(!drawn(cx, "prompt"));
    assert_eq!(sent(&mut helm), [], "Enter keeps the old key");
    assert!(
        drawn(cx, TENSORLAKE_DISCARD),
        "the typed key is a draft again"
    );
    assert_eq!(focused_id(cx).as_deref(), Some(TENSORLAKE_SAVE));

    click(cx, TENSORLAKE_SAVE);
    let (check, key) = one_key_check(&mut helm);
    assert_eq!(key, "fictional-other-key", "the typed key was kept");
    ask(&mut helm, cx, check);
    click(cx, "prompt-confirm");
    let (save, body) = one_account_save(&mut helm);
    assert_eq!(body, json!({ "api_key": "fictional-other-key" }));
    helm.reply(save, 200, Some(account(true, false)));
    settle(cx);
    assert_eq!(
        label_of(cx, "tensorlake-key-outcome").as_deref(),
        Some("API key saved")
    );
}

/// Most users have one sandbox or snapshot there at most, so the question has to read right for one as well.
/// Specified: for one unconfirmed entry, the question speaks of it in the singular.
#[gpui::test]
fn the_key_question_reads_right_for_one_entry(cx: &mut TestAppContext) {
    let (mut helm, cx) = typed(cx, "fictional-other-key");
    click(cx, TENSORLAKE_SAVE);
    let (check, _) = one_key_check(&mut helm);
    assert_eq!(
        label_of(cx, "tensorlake-key-working").as_deref(),
        Some("Checking which of Farhelm's sandboxes and snapshots this key can see…")
    );
    let answer = KeyCheck {
        unconfirmed: vec![RecordedEntry::HostSandbox {
            name: "farhelm-host-k7q2".into(),
        }],
    };
    helm.reply(check, 200, Some(serde_json::to_value(answer).unwrap()));
    settle(cx);
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some(
            "Farhelm couldn't confirm that this key can see sandbox farhelm-host-k7q2. If you save this key, Farhelm \
             keeps it on record, but may not be able to manage or delete it, and it may keep costing money."
        )
    );
}

/// The check can take 20 seconds. In the ordered lane it would hold every session launch and settings change behind it
/// (R-17MA0).
/// Specified: with the check unanswered, the create-without-asking switch's save goes out and is answered. The fake
/// helm answers ordered commands only in order, so this fails if the check is one of them. The key's own save, sent
/// once the check answers, is then refused by nothing.
#[gpui::test]
fn other_commands_go_through_while_a_key_check_hangs(cx: &mut TestAppContext) {
    let (mut helm, cx) = typed(cx, "fictional-key");
    click(cx, TENSORLAKE_SAVE);
    let (check, _) = one_key_check(&mut helm);
    press(cx, super::tensorlake::ASK_ID);
    let (switch, body) = one_account_save(&mut helm);
    assert_eq!(body, json!({ "create_without_asking": true }));
    helm.reply(switch, 200, Some(account(false, true)));
    settle(cx);
    assert_eq!(preference_work(cx), None, "the switch was saved meanwhile");
    helm.reply(check, 200, Some(json!({ "unconfirmed": [] })));
    settle(cx);
    let (_, body) = one_account_save(&mut helm);
    assert_eq!(body, json!({ "api_key": "fictional-key" }));
}

/// A check that failed says nothing about the key, and saving it anyway would skip the warning silently.
/// Specified: a refused check shows the helm's words in the form, saves nothing, and leaves the key to save again.
#[gpui::test]
fn a_failed_key_check_saves_nothing_and_says_why(cx: &mut TestAppContext) {
    let (mut helm, cx) = typed(cx, "fictional-key");
    click(cx, TENSORLAKE_SAVE);
    let (check, _) = one_key_check(&mut helm);
    helm.reply(check, 500, Some(json!("the recipes could not be read")));
    settle(cx);
    assert_eq!(sent(&mut helm), [], "nothing is saved");
    assert_eq!(
        label_of(cx, "tensorlake-key-outcome").as_deref(),
        Some("the recipes could not be read")
    );
    click(cx, TENSORLAKE_SAVE);
    let (_, key) = one_key_check(&mut helm);
    assert_eq!(key, "fictional-key");
}

/// Both forms write the one key. A Clear or another Save from the second form, in between, would make the question
/// speak of a saved key that is gone.
/// Specified: while a key typed in Tensorlake is checked, and while its question waits, the Credentials form's Test,
/// Clear and Save send nothing, and it says where the key is checked and then where the answer is due. It names Cancel
/// only once there is one to press. Leaving the page keeps the question. Back there, Cancel frees both forms.
#[gpui::test]
fn the_other_key_form_waits_for_the_check_and_its_question(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let read = show_tensorlake(&mut helm, cx);
    helm.reply(read.id, 200, Some(account(true, false)));
    settle(cx);
    for read in sent(&mut helm) {
        assert_eq!(read.path, "/api/tensorlake/orphans");
        helm.reply(
            read.id,
            200,
            Some(super::tensorlake_sandbox_tests::leftover_list(&[], &[])),
        );
    }
    click(cx, section_button(Section::Credentials));
    answer_credentials(&mut helm, cx);
    fill(cx, "tensorlake-key", "fictional-second-draft");
    click(cx, section_button(Section::Tensorlake));
    fill(cx, "tensorlake-key", "fictional-other-key");
    click(cx, TENSORLAKE_SAVE);
    let (check, _) = one_key_check(&mut helm);
    click(cx, section_button(Section::Credentials));
    answer_credentials(&mut helm, cx);
    for answered in [false, true] {
        if answered {
            let before = focused_id(cx);
            ask(&mut helm, cx, check);
            assert!(!drawn(cx, "prompt"), "the question waits in its own form");
            assert_eq!(focused_id(cx), before, "and takes no focus (R-EV4ZQ)");
        }
        for control in [
            "tensorlake-key-test",
            "tensorlake-key-clear",
            CREDENTIALS_SAVE,
        ] {
            assert!(busy(cx, control), "{control} waits, answered: {answered}");
        }
        assert_eq!(
            label_of(cx, "tensorlake-key-working").as_deref(),
            Some(if answered {
                "A new key in Settings → Tensorlake is waiting for your answer. Choose Save anyway or Cancel there."
            } else {
                "Checking a new key in Settings → Tensorlake…"
            })
        );
        press(cx, "tensorlake-key-clear");
        assert_eq!(sent(&mut helm), [], "Clear sends nothing");
    }
    click(cx, section_button(Section::Tensorlake));
    assert_eq!(label_of(cx, "prompt").as_deref(), Some(QUESTION));
    into_view(cx, "prompt-cancel");
    click(cx, "prompt-cancel");
    assert!(!drawn(cx, "prompt"), "Cancel closed the question");
    for section in [Section::Tensorlake, Section::Credentials] {
        click_section(cx, section);
        assert!(!busy(cx, "tensorlake-key-clear"));
        assert_eq!(available(cx, "tensorlake-key-clear"), Some(true));
        assert!(!drawn(cx, "tensorlake-key-working"));
    }
}

/// Closing Settings with Save must not slip a key past the question, nor close over it.
/// Specified: from another page, Close and Save sends the check; when it has to ask, Settings stays open on Tensorlake
/// with the question on screen and nothing saved. Close again asks its own question: Save there stays on the key
/// question and sends nothing, and Discard closes Settings with the key and the question gone and nothing saved.
#[gpui::test]
fn a_closing_save_stops_at_the_key_question(cx: &mut TestAppContext) {
    let (mut helm, cx) = typed(cx, "fictional-other-key");
    click_section(cx, Section::Sessions);
    click(cx, "settings-close");
    click(cx, "prompt-confirm");
    let (check, _) = one_key_check(&mut helm);
    assert!(any_open(cx), "the close waits for the check");
    ask(&mut helm, cx, check);
    crate::test_support::show_next_frame(cx);
    assert_eq!(label_of(cx, "prompt").as_deref(), Some(QUESTION));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    for shown in ["prompt", "prompt-cancel"] {
        assert!(shows_whole(cx, shown, DIALOG_BODY), "{shown} is on screen");
    }
    assert_eq!(sent(&mut helm), []);

    let close_question = "Save changes before closing?";
    for save in [true, false] {
        click(cx, "settings-close");
        assert!(painted(cx).contains(close_question));
        click(
            cx,
            if save {
                "prompt-confirm"
            } else {
                "prompt-alternative-0"
            },
        );
        assert_eq!(sent(&mut helm), [], "neither answer saves the key");
        if save {
            assert!(!painted(cx).contains(close_question));
            assert_eq!(label_of(cx, "prompt").as_deref(), Some(QUESTION));
        }
    }
    assert!(!any_open(cx), "Discard closed Settings");
}

/// The inline question normally focuses Cancel. A click into Search before the check even starts
/// must keep focus there, with the question still available and no key sent for storage.
#[gpui::test]
fn a_later_key_question_leaves_focus_in_search(cx: &mut TestAppContext) {
    let (mut helm, cx) = typed(cx, "fictional-other-key");
    click_section(cx, Section::Terminal);
    fill(cx, super::file_types::ID, "md, pdf");
    click_section(cx, Section::Tensorlake);
    super::tests::focus_search_before_next_save(&mut helm, cx);
    let (check, key) = one_key_check(&mut helm);
    assert_eq!(key, "fictional-other-key");
    ask(&mut helm, cx, check);
    crate::test_support::show_next_frame(cx);
    assert_eq!(label_of(cx, "prompt").as_deref(), Some(QUESTION));
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    cx.simulate_input("terminal");
    settle(cx);
    assert!(drawn(cx, "settings-search-heading"));
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    assert_eq!(sent(&mut helm), []);
}

/// A search can hide both the key question and its section. Explain where to find it without
/// copying the key, and keep the original question available when the user clears the search.
#[gpui::test]
fn a_key_question_behind_search_waits_for_an_answer(cx: &mut TestAppContext) {
    let (mut helm, cx) = typed(cx, "fictional-other-key");
    super::tests::ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    let (check, _) = one_key_check(&mut helm);
    click(cx, "settings-search-field");
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    cx.simulate_input("checkout folder");
    settle(cx);
    assert!(!drawn(cx, section_button(Section::Tensorlake)));
    ask(&mut helm, cx, check);
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    assert!(drawn(cx, "settings-search-heading"));
    let outcome = super::tests::close_outcome(cx);
    assert!(
        outcome.contains("Tensorlake") && outcome.contains("key"),
        "{outcome}"
    );
    assert!(!outcome.contains("fictional-other-key"));
    keys(cx, "escape");
    assert_eq!(label_of(cx, "prompt").as_deref(), Some(QUESTION));
    assert!(!drawn(cx, "settings-close-outcome"));
    assert_eq!(sent(&mut helm), []);
}

/// An import resets every Settings page. One that went ahead over the key question would dismiss it unanswered and drop
/// the typed key (R-818J3).
/// Specified: with the question open, Import configuration… opens no panel and says why on its line. A file chosen from
/// a panel that was already open sends nothing and posts the notice, with the question's page still shown. The question
/// still waits after both.
#[gpui::test]
fn an_import_waits_for_the_key_question(cx: &mut TestAppContext) {
    for panel_first in [false, true] {
        let (mut transfers, served) = farhelm_helm_client::fake::transfers::FakeTransfers::new();
        let (mut helm, cx, _gear) =
            open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
        let read = show_tensorlake(&mut helm, cx);
        helm.reply(read.id, 200, Some(account(false, false)));
        settle(cx);
        if panel_first {
            click_section(cx, Section::Transfer);
            click(cx, super::transfer::IMPORT_ID);
            settle(cx);
            assert!(cx.did_prompt_for_paths(), "premise: the panel is open");
            click_section(cx, Section::Tensorlake);
        }
        fill(cx, "tensorlake-key", "fictional-other-key");
        click(cx, TENSORLAKE_SAVE);
        let (check, _) = one_key_check(&mut helm);
        ask(&mut helm, cx, check);
        if panel_first {
            cx.simulate_path_prompt_response(|_| {
                Some(vec!["/fixture/configuration.tar.gz".into()])
            });
            settle(cx);
            super::transfer_tests::assert_import_dropped(cx);
        } else {
            click_section(cx, Section::Transfer);
            click(cx, super::transfer::IMPORT_ID);
            settle(cx);
            assert!(!cx.did_prompt_for_paths(), "no panel opens");
            let line =
                label_of(cx, super::transfer::IMPORT_OUTCOME_ID).expect("the refusal's line");
            assert!(
                line.starts_with("Not imported: confirm or cancel the Tensorlake API key prompt"),
                "{line}"
            );
            click_section(cx, Section::Tensorlake);
        }
        assert!(transfers.take().is_empty(), "nothing is sent to inspect");
        assert_eq!(sent(&mut helm), [], "nothing else is sent");
        assert_eq!(label_of(cx, "prompt").as_deref(), Some(QUESTION));
    }
}

/// Escape while the check is out is a close that waits for the save (R-NR1D5), and the check is part of that save. The
/// question then has to stop the close, or nobody would see that the key was not saved.
/// Specified: Save, then Escape: Settings stays with nothing asked. The check's question then stands on the page with
/// focus on Cancel, and Escape on it only cancels it. With nothing unconfirmed instead, the save goes out and its
/// answer closes Settings.
#[gpui::test]
fn a_close_waits_for_the_check_and_stops_at_its_question(cx: &mut TestAppContext) {
    let (mut helm, cx) = typed(cx, "fictional-other-key");
    for asks in [true, false] {
        click(cx, TENSORLAKE_SAVE);
        let (check, _) = one_key_check(&mut helm);
        keys(cx, "escape");
        assert!(any_open(cx) && !drawn(cx, "prompt"), "the close waits");
        if asks {
            ask(&mut helm, cx, check);
            assert_eq!(label_of(cx, "prompt").as_deref(), Some(QUESTION));
            assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
            keys(cx, "escape");
            assert!(any_open(cx) && !drawn(cx, "prompt"), "Escape is Cancel");
        } else {
            helm.reply(check, 200, Some(json!({ "unconfirmed": [] })));
            settle(cx);
            assert!(any_open(cx), "the close waits for the save as well");
            let (save, _) = one_account_save(&mut helm);
            helm.reply(save, 200, Some(account(true, false)));
            settle(cx);
            assert!(!any_open(cx), "and goes on once it is done");
        }
    }
    assert!(
        sent(&mut helm)
            .iter()
            .all(|command| command.method == Method::Get),
        "only the new key's reads follow"
    );
}

/// Discarding a replacement key has to release both editors' shared hold. Otherwise the unanswered question can
/// still offer to save the discarded key or leave the other editor locked for the rest of this opening.
#[gpui::test]
fn discard_drops_the_key_question_before_showing_an_export_failure(cx: &mut TestAppContext) {
    use super::transfer_tests::{assert_export_shown, fail_under_question, hold_save_panel};
    let (mut fake, served) = farhelm_helm_client::fake::transfers::FakeTransfers::new();
    let (mut helm, cx, _) = open_rail_serving(cx, &Preferences::default(), vec![], Some(served));
    let read = show_tensorlake(&mut helm, cx);
    helm.reply(read.id, 200, Some(account(true, false)));
    settle(cx);
    for read in sent(&mut helm) {
        assert_eq!(read.path, "/api/tensorlake/orphans");
        helm.reply(
            read.id,
            200,
            Some(super::tensorlake_sandbox_tests::leftover_list(&[], &[])),
        );
    }
    hold_save_panel(cx);
    click_section(cx, Section::Tensorlake);
    fill(cx, "tensorlake-key", "fictional-replacement");
    click(cx, TENSORLAKE_SAVE);
    let (check, _) = one_key_check(&mut helm);
    ask(&mut helm, cx, check);
    assert_eq!(label_of(cx, "prompt").as_deref(), Some(QUESTION));
    click_section(cx, Section::Credentials);
    answer_credentials(&mut helm, cx);
    assert!(busy(cx, "tensorlake-key-clear"));
    click(cx, "settings-close");
    assert!(painted(cx).contains("Save changes before closing?"));
    fail_under_question(&mut fake, cx);
    click(cx, "prompt-alternative-0");
    assert_export_shown(cx);
    assert_eq!(sent(&mut helm), [], "the key was not saved");
    for section in [Section::Tensorlake, Section::Credentials] {
        click_section(cx, section);
        assert!(!drawn(cx, "prompt"));
        assert!(!drawn(cx, "tensorlake-key-working"));
        assert_eq!(pressable(cx, "tensorlake-key-clear"), Some(true));
    }
    click(cx, "settings-close");
    assert!(!any_open(cx), "the discarded key leaves no draft");
}
