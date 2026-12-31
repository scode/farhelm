//! Tests of the launcher's folder check in the real main view over the helm client's fake: when it asks, what it sends,
//! what it says under the folder field, and which answers it ignores; plus the same marking for a refused launch.
//!
//! The launcher opens on New with a complete Command tab draft so that only the destination can hold up Launch. The fake
//! answers only when told, so each test holds the check's answer until it has set up the moment it arrives in.

use std::time::Duration;

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ui_channel::HostStateView;
use gpui::{TestAppContext, VisualTestContext};
use serde_json::json;

use super::draft::{LaunchDraft, Tab};
use super::folder_default_tests::push_host;
use super::view_tests::{
    Field, answer_catalog, click_in_body, draft, fixture_hosts, focused, launcher_on,
    launcher_with_hosts, name_of, read, shown_refusal,
};
use crate::layers;
use crate::test_support::{self, settle};

/// New on host1 in `folder`, on the Command tab with a complete command.
fn draft_in(folder: &str) -> LaunchDraft {
    let mut draft = LaunchDraft::new(Some(1), folder.into(), None);
    draft.choose_tab(Tab::Command);
    draft.edit_command("true".into());
    draft.choose_command_yolo(false);
    draft
}

/// The folder checks (`POST /api/browse-directory`) the window sent since the last call (the fake hands each command
/// out once).
fn checks(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    cx.run_until_parked();
    helm.commands()
        .into_iter()
        .filter(|command| command.path == "/api/browse-directory")
        .collect()
}

/// The line under the folder field, if any.
fn problem(cx: &mut VisualTestContext) -> Option<String> {
    name_of(cx, "launcher-folder-problem")
}

/// Type `text` as the folder, as an edit of the draft.
fn edit_folder(cx: &mut VisualTestContext, text: &str) {
    cx.update(|_, cx| {
        let launcher =
            layers::last_opened::<super::view::Launcher>(cx).expect("a launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher.draft.edit_folder(text.to_owned());
            cx.notify();
        });
    });
    settle(cx);
}

/// Enter can launch the typed path while the suggestions are open. The remedy must already be visible and
/// accessible then, even offline. The launcher must send no folder check until the path is corrected, even
/// after the deadline, and only a connected host gets that check (R-S6C04, R-E2B4V).
#[gpui::test]
fn invalid_folder_edits_warn_without_checking_the_host(cx: &mut TestAppContext) {
    for (host, connected) in [(1, true), (3, false)] {
        let mut window = cx.new_app();
        let mut opened = draft_in("/src");
        opened.host = Some(host);
        let (mut helm, cx) = launcher_with_hosts(&mut window, opened, fixture_hosts(&[0, 2]));
        answer_catalog(&mut helm, cx, Some(json!([])));
        assert_eq!(
            read(cx, |launcher, _, cx| {
                let chosen = launcher.chosen_host(cx).unwrap();
                (
                    chosen.id,
                    matches!(chosen.state, HostStateView::Connected { .. }),
                )
            }),
            (host, connected)
        );
        click_in_body(cx, "launcher-folder");
        let left = test_support::bounds(cx, "launcher-folder-list").left();
        for (path, warning) in [
            ("", "⚠ Choose a folder"),
            (
                "app",
                "⚠ Start the folder with / or ~/, for example ~/projects/app",
            ),
            (
                "~other",
                "⚠ ~user isn't supported. Use ~, or start the folder with / or ~/",
            ),
        ] {
            assert!(focused(cx, Field::Folder));
            test_support::select_all_text(cx);
            if path.is_empty() {
                test_support::keys(cx, "backspace");
            } else {
                cx.simulate_input(path);
                settle(cx);
            }
            assert_eq!(draft(cx).folder.value(), path);
            let nodes = test_support::frame(cx);
            let line = nodes
                .iter()
                .find(|n| n.element_id.as_deref() == Some("launcher-folder-problem"))
                .expect("the warning is drawn before advancing time");
            assert_eq!(line.role, Some(gpui::Role::Label));
            assert_eq!(test_support::spoken(line), Some(warning));
            let list = test_support::bounds(cx, "launcher-folder-list");
            assert_eq!(list.left(), left, "suggestions moved sideways for {path:?}");
            assert!(
                !list.intersects(&line.bounds),
                "suggestions cover {warning}"
            );
            test_support::advance(cx, Duration::from_millis(160));
            assert!(checks(&mut helm, cx).is_empty(), "{path:?}");
        }
        assert!(focused(cx, Field::Folder));
        test_support::select_all_text(cx);
        cx.simulate_input("~/app");
        settle(cx);
        assert_eq!(draft(cx).folder.value(), "~/app");
        assert_eq!(problem(cx), None);
        test_support::advance(cx, Duration::from_millis(160));
        let sent = checks(&mut helm, cx);
        assert_eq!(sent.len(), usize::from(connected));
        if connected {
            assert_eq!(sent[0].body.as_ref().unwrap()["cwd"], json!("~/app"));
        }
    }
}

/// A host can report a missing folder that the user is about to create. The check waits for edits to settle,
/// names the host under the field and still lets Launch try (R-6S59J, R-WEB5Y). A refusal for another reason
/// leaves the mark in place until the next folder edit.
#[gpui::test]
fn a_missing_folder_is_said_under_the_field(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, draft_in("/nope"));
    answer_catalog(&mut helm, cx, Some(json!([])));
    test_support::advance(cx, Duration::from_millis(100));
    assert!(checks(&mut helm, cx).is_empty(), "not before 150 ms");
    test_support::advance(cx, Duration::from_millis(60));
    let sent = checks(&mut helm, cx);
    let [check] = &sent[..] else {
        panic!("one check, not {}", sent.len());
    };
    let body = check.body.clone().expect("a check carries a body");
    assert_eq!(body["host"], json!(1));
    assert_eq!(body["cwd"], json!("/nope"));
    assert_eq!(body["membership_only"], json!(true));
    assert_eq!(
        problem(cx),
        None,
        "the premise: nothing said before the answer"
    );
    helm.reply(
        check.id,
        400,
        Some(json!("working directory does not exist: /nope")),
    );
    settle(cx);
    assert_eq!(
        problem(cx).as_deref(),
        Some("⚠ This folder does not exist on host1.")
    );
    test_support::click(cx, "launcher-launch");
    cx.run_until_parked();
    let creates: Vec<FakeCommand> = helm
        .commands()
        .into_iter()
        .filter(|command| command.path == "/api/sessions")
        .collect();
    let [create] = &creates[..] else {
        panic!(
            "the warning did not stop Launch, so one create, not {}",
            creates.len()
        );
    };
    // Refused for another reason, the launcher comes back on the same folder, still marked.
    helm.reply(create.id, 409, Some(json!("host1 is busy")));
    settle(cx);
    assert_eq!(
        problem(cx).as_deref(),
        Some("⚠ This folder does not exist on host1."),
        "the premise: back on the marked folder"
    );
    edit_folder(cx, "/tmp");
    assert_eq!(
        problem(cx),
        None,
        "the line goes with the folder it was about"
    );
}

/// "An answer for an earlier host, connection or path is discarded", and checks stay one at a time, as the old
/// launcher's did (its "a stale check is dropped and checks remain serial while a reply is held"): a slow host must not
/// collect a read per pause in typing. Specified: with the check of `/nope` out, editing the folder to `/tmp` and
/// waiting past 150 ms sends nothing more; the held answer ("does not exist") then says nothing, since it is about
/// `/nope`, and the check of `/tmp` goes out at once; its usable answer says nothing either.
#[gpui::test]
fn checks_are_serial_and_a_stale_answer_is_discarded(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, draft_in("/nope"));
    answer_catalog(&mut helm, cx, Some(json!([])));
    test_support::advance(cx, Duration::from_millis(160));
    let first = checks(&mut helm, cx);
    assert_eq!(first.len(), 1, "the premise: the first check is out");
    edit_folder(cx, "/tmp");
    test_support::advance(cx, Duration::from_millis(300));
    assert!(
        checks(&mut helm, cx).is_empty(),
        "no second check while the first is out"
    );
    helm.reply(
        first[0].id,
        400,
        Some(json!("working directory does not exist: /nope")),
    );
    settle(cx);
    assert_eq!(problem(cx), None, "the stale answer says nothing");
    let second = checks(&mut helm, cx);
    let [check] = &second[..] else {
        panic!(
            "one new check once the first answered, not {}",
            second.len()
        );
    };
    assert_eq!(
        check.body.as_ref().map(|body| body["cwd"].clone()),
        Some(json!("/tmp"))
    );
    helm.reply(
        check.id,
        200,
        Some(json!({"cwd": "/tmp", "parent": "/", "children": [], "truncated": false})),
    );
    settle(cx);
    assert_eq!(problem(cx), None);
}

/// "Permission errors, timeouts, busy hosts and other inconclusive answers show no warning": a folder that may well
/// exist must not be marked. The supervisor reports a permission error as "not usable", which is one of its folder
/// phrasings, so the check must treat it as inconclusive (the old case "an inconclusive folder check shows no warning"
/// used that very answer). Specified: a "not usable ... (permission denied)" answer says nothing under the field, and
/// neither does a 504 timeout to the check that follows an edit.
#[gpui::test]
fn an_inconclusive_answer_says_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, draft_in("/slow"));
    answer_catalog(&mut helm, cx, Some(json!([])));
    test_support::advance(cx, Duration::from_millis(160));
    let sent = checks(&mut helm, cx);
    assert_eq!(sent.len(), 1, "the premise: the check is out");
    helm.reply(
        sent[0].id,
        400,
        Some(json!(
            "working directory is not usable: /slow (permission denied)"
        )),
    );
    settle(cx);
    assert_eq!(problem(cx), None, "a permission error is inconclusive");
    edit_folder(cx, "/slower");
    test_support::advance(cx, Duration::from_millis(160));
    let sent = checks(&mut helm, cx);
    assert_eq!(sent.len(), 1, "the premise: the next check is out");
    helm.reply(sent[0].id, 504, Some(json!("the host timed out")));
    settle(cx);
    assert_eq!(problem(cx), None, "a timeout is inconclusive");
}

/// A folder can disappear between a successful check and a launch. A host's refusal at launch must mark
/// the field and name the host even when the earlier check found a usable folder (R-6F1W6).
#[gpui::test]
fn a_folder_refusal_marks_the_field(cx: &mut TestAppContext) {
    let (_helm, cx) = refused_for_its_folder(cx);
    assert_eq!(
        problem(cx).as_deref(),
        Some("⚠ This path is not a folder on host1.")
    );
}

/// The host's refusal belongs to one connection. A restart could have mounted the folder again, so reconnecting
/// clears the mark at once and a successful check leaves it clear. The refusal beside Launch still explains
/// what happened to that launch (R-6F1W6, R-Q8HQG).
#[gpui::test]
fn a_folder_refusals_mark_ends_with_the_connection(cx: &mut TestAppContext) {
    let (mut helm, cx) = refused_for_its_folder(cx);
    let refusal = shown_refusal(cx);
    assert!(refusal.is_some(), "the premise: the refusal shows");
    push_host(&mut helm, cx, &[0], "1", false);
    assert_eq!(problem(cx), None, "nothing is known on the new connection");
    assert_eq!(shown_refusal(cx), refusal, "beside Launch it stays");
    test_support::advance(cx, Duration::from_millis(160));
    answer_usable(&mut helm, cx);
    assert_eq!(problem(cx), None, "the folder is usable now");
    assert_eq!(shown_refusal(cx), refusal);
}

/// Answer the one folder check that is out: `/etc/hosts` is a usable directory. A reconnect reads the host's history
/// again before the check, and the helm answers in order, so whatever else is out gets an empty answer on the way.
fn answer_usable(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    cx.run_until_parked();
    let mut answered = 0;
    for command in helm.commands() {
        let body = (command.path == "/api/browse-directory").then(
            || json!({"cwd": "/etc/hosts", "parent": "/etc", "children": [], "truncated": false}),
        );
        answered += usize::from(body.is_some());
        helm.reply(command.id, 200, body);
    }
    assert_eq!(answered, 1, "the premise: the check was out");
    settle(cx);
}

/// A launcher on host1 whose check found `/etc/hosts` usable and whose launch the helm then refused because it is not a
/// directory, with the field marked for it.
fn refused_for_its_folder(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = launcher_on(cx, draft_in("/etc/hosts"));
    answer_catalog(&mut helm, cx, Some(json!([])));
    test_support::advance(cx, Duration::from_millis(160));
    answer_usable(&mut helm, cx);
    assert_eq!(problem(cx), None, "the premise: the check found it usable");
    test_support::click(cx, "launcher-launch");
    cx.run_until_parked();
    let creates: Vec<FakeCommand> = helm
        .commands()
        .into_iter()
        .filter(|command| command.path == "/api/sessions")
        .collect();
    let [create] = &creates[..] else {
        panic!("one create, not {}", creates.len());
    };
    helm.reply(
        create.id,
        409,
        Some(json!(
            "create refused: working directory is not a directory: /etc/hosts"
        )),
    );
    settle(cx);
    assert!(problem(cx).is_some(), "the premise: the field is marked");
    (helm, cx)
}
