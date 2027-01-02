//! Tests of Replace with in the real main view over the helm client's fake: what it opens with, the warning about its
//! source and the precondition a press sends, and how its reply settles, alike with plain Replace's.
//!
//! The fleet is the entry tests' (`entry_tests::window_with`): session `a` runs on host9 as its recorded install, and is
//! the open session unless a test opens another.

use std::time::Duration;

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::launcher::{LaunchTemplate, TemplateFields};
use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry, Preferences, SessionRow};
use farhelm_proto::{FailedRun, LaunchHarness};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::json;

use super::draft::{Mode, Tab};
use super::entry::{open_clone, open_new, open_replace_with, quick_launch_available};
use super::entry_tests::{destination, window_with};
use super::folder_default_tests::edit_draft;
use super::view::Launcher;
use super::view_tests::{
    answer_catalog, click_in_body, draft, launch_help, name_of, read, shown_refusal,
};
use crate::local_state;
use crate::operations::{OpKey, Work};
use crate::session_list::tests::{
    Fixture, change, listing, listing_meta, preferences_state, session,
};
use crate::test_support::{self, any_open, focused_id, keys, settle};

/// Open Replace with of `key`, as the row menu's handler would, and settle.
fn replace_with(cx: &mut VisualTestContext, key: &str) -> bool {
    let opened = cx.update(|window, cx| open_replace_with(key, window, cx));
    settle(cx);
    opened
}

/// The Replace requests (`POST /api/sessions/{id}/replace`) the window sent since the last call. Every other command
/// is answered at once, so a Replace's reply can wait. The catalog read fails: the fleet's sessions carry the helm
/// fixture's Codex launch, whose stored model an empty catalog would refuse, and an unread catalog refuses no choice.
fn replaces(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    cx.run_until_parked();
    let mut sent = Vec::new();
    for command in helm.commands() {
        if command.path.ends_with("/replace") {
            sent.push(command);
        } else {
            answer_read(helm, &command);
        }
    }
    settle(cx);
    sent
}

/// Answer a command that is not a Replace, as [`replaces`] describes. The fake helm takes replies in the order the
/// commands came, so a test that holds a Replace back has to hold the reads sent after it too, and call this once the
/// Replace is answered.
fn answer_read(helm: &mut FakeHelm, command: &FakeCommand) {
    if command.path.ends_with("launch-catalog") {
        helm.reply(
            command.id,
            503,
            Some(json!("catalog unavailable in this test")),
        );
    } else {
        helm.reply(command.id, 200, None);
    }
}

/// Press Launch on the open Replace with and return the one Replace it sent, checking that it sent exactly one and hid.
pub(super) fn pressed(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> FakeCommand {
    pressed_by(helm, cx, |cx| test_support::click(cx, "launcher-launch"))
}

/// [`pressed`], with a frame presented while the button is down, as in any click a person holds for a moment. The
/// press itself can change what Launch offers (it settles a typed model), and Replace with launches only what a
/// presented frame showed.
fn pressed_across_a_frame(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> FakeCommand {
    pressed_by(helm, cx, |cx| {
        test_support::show_next_frame(cx);
        let at = test_support::bounds(cx, "launcher-launch").center();
        cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        test_support::show_next_frame(cx);
        assert_eq!(
            test_support::center(cx, "launcher-launch"),
            at,
            "Launch moved under the press"
        );
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        test_support::check(cx);
    })
}

/// The one Replace that `press` sent.
fn pressed_by(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    press: impl FnOnce(&mut VisualTestContext),
) -> FakeCommand {
    assert!(
        replaces(helm, cx).is_empty(),
        "the premise: nothing sent yet"
    );
    press(cx);
    let sent = replaces(helm, cx);
    let [replace] = &sent[..] else {
        panic!(
            "one press sent one Replace, not {} (the launcher says {:?})",
            sent.len(),
            name_of(cx, "launcher-refusal")
        );
    };
    assert!(!any_open(cx), "the launcher hid while its Replace is out");
    replace.clone()
}

/// Distinguish a warning about stopping a live agent from the one that survives its exit.
fn assert_running_warning(cx: &mut VisualTestContext) {
    let warning = name_of(cx, "launcher-source-warning").expect("the source is running");
    assert!(warning.contains("replacing kills the agent"), "{warning}");
}

/// Check the whole accessible warning so a stale claim about a running agent or tab cannot pass.
fn assert_conversation_warning(cx: &mut VisualTestContext) {
    assert_eq!(
        name_of(cx, "launcher-source-warning").as_deref(),
        Some(
            "Replacing deletes this session. You won't be able to use Restart on it to reopen this conversation."
        )
    );
}

/// The launcher must drop the live warning when the agent exits and its last tab closes, even beside an inline
/// question. Keep the fixture's Resume offer so replacing still costs the user a way back to the conversation.
fn a_exits(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let exited = session("a")
        .host(9)
        .restart_offer("resume")
        .status(json!({"state": "exited", "exit_code": 0}));
    helm.push(change(
        listing_meta(&["a", "b", "c", "d"], 5, false),
        &[exited],
        &[],
    ));
    settle(cx);
    assert_conversation_warning(cx);
}

/// R-VXX1F: the launcher "pre-filled with the source's host, existing directory, title and launch", and R-8885F:
/// keeping the source's own host (Clone is the way to start a session on a different host). Starting it elsewhere would
/// be refused by the helm, so the host must be held. Specified: Replace with of a opens in Replace with mode on host9,
/// held, in a's folder, named "a".
#[gpui::test]
fn replace_with_prefills_the_source_and_holds_its_host(cx: &mut TestAppContext) {
    let (_helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"), "Replace with opened");
    let draft = draft(cx);
    assert_eq!(draft.mode, Mode::ReplaceWith { source: "a".into() });
    assert_eq!(destination(cx), (Some(9), "/home/user/src/a".to_owned()));
    assert_eq!(draft.name.value(), "a");
    assert!(
        !test_support::frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some("launcher-host")),
        "the host picker is not offered; the host is held"
    );
}

/// Replace with's name shows the hidden characters of the source's title spelled out, before and after an edit beside
/// them, and the replacement gets exactly that title. Why: the title can come from an agent, and a field that hides or
/// reorders part of it shows a name the replacement will not have (R-07RYQ, R-YQCPT).
#[gpui::test]
fn replace_with_spells_out_the_hidden_characters_of_its_name(cx: &mut TestAppContext) {
    for typed in ["", "x"] {
        let mut window = cx.new_app();
        let (mut helm, cx) = window_with(&mut window, Some("a"));
        let source = session("a").host(9).title("fix\u{202e} login");
        let mut changes = change(
            listing_meta(&["a", "b", "c", "d"], 5, false),
            &[source],
            &[],
        );
        changes.upsert[0].value["host_identity"] = json!("identity9");
        helm.push(changes);
        settle(cx);
        assert!(replace_with(cx, "a"));
        let field = |cx: &mut VisualTestContext| {
            read(cx, |launcher, _, cx| launcher.name.text(cx).to_string())
        };
        assert_eq!(field(cx), "fix<U+202E> login");
        if !typed.is_empty() {
            click_in_body(cx, "launcher-name");
            keys(cx, "end");
            cx.simulate_input(typed);
            settle(cx);
            assert_eq!(field(cx), format!("fix<U+202E> login{typed}"));
        }
        let body = pressed(&mut helm, cx).body.expect("a body");
        let title = json!(format!("fix\u{202e} login{typed}"));
        assert_eq!(body["with"]["title"], title);
    }
}

/// Give the live Replace source a checkout whose working directory is below
/// its root. The hint follows the directory the launch would actually use.
fn source_in_checkout(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    key: &'static str,
    host: i64,
    cwd: &str,
) {
    let source = session(key).host(host).cwd(cwd);
    let mut pushed = change(
        listing_meta(&["a", "b", "c", "d"], 5, false),
        &[source],
        &[],
    );
    pushed.upsert[0].value["host_identity"] = json!(format!("identity{host}"));
    pushed.upsert[0].value["canonical_cwd"] = json!("/work/widget/lib");
    pushed.upsert[0].value["working_copy"] = json!({
        "id": "checkout-1",
        "repo": {"owner": "acme", "name": "widget"},
        "canonical_path": "/work/widget",
        "origin_session_id": key
    });
    helm.push(pushed);
    settle(cx);
}

/// Answer the existing membership-only check, without browsing the directory.
/// The launcher must get the answer about the path it will actually send.
fn answer_folder_check(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    path: &str,
    resolved: &str,
) {
    assert!(replaces(helm, cx).is_empty());
    test_support::advance(cx, Duration::from_millis(160));
    let commands = helm.commands();
    let [check] = &commands[..] else {
        panic!("expected just the folder check, got {commands:?}");
    };
    assert_eq!(check.path, "/api/browse-directory");
    let body = check.body.as_ref().expect("the folder check sends a path");
    assert_eq!(body["cwd"], json!(path));
    assert_eq!(body["membership_only"], json!(true));
    helm.reply(
        check.id,
        200,
        Some(json!({"cwd": resolved, "parent": null, "children": [], "truncated": false})),
    );
    settle(cx);
}

/// Keeping the source's subdirectory also keeps its checkout changes, so the
/// launcher names the checkout under Folder once the folder check confirms the
/// source's alias still leads into it. Replace with holds the folder (R-8885F: its destination stays the source's), so
/// the Folder is shown read-only, with no Where switch to start a fresh clone instead.
#[gpui::test]
fn replace_with_explains_the_sources_checkout_under_folder(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    source_in_checkout(&mut helm, cx, "a", 9, "/linked/widget/lib");
    assert!(replace_with(cx, "a"));
    assert_eq!(destination(cx), (Some(9), "/linked/widget/lib".into()));
    let folder = "launcher-replacement-checkout-folder";
    let mark = "launcher-replacement-checkout-mark";
    let help = "This session's managed checkout of acme/widget. The replacement keeps working in it, with its changes.";
    assert_eq!(name_of(cx, folder), None, "the source alias needs checking");
    answer_folder_check(&mut helm, cx, "/linked/widget/lib", "/work/widget/lib");
    assert_eq!(name_of(cx, folder).as_deref(), Some(help));
    assert_eq!(
        name_of(cx, mark).as_deref(),
        Some("Managed checkout of acme/widget")
    );
    let shown = |id: &str, cx: &mut VisualTestContext| {
        test_support::frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some(id))
    };
    assert!(
        shown("launcher-folder-held", cx),
        "the folder is shown read-only"
    );
    assert!(
        !shown("launcher-folder", cx),
        "and not as an editable field"
    );
    assert!(
        !shown("launcher-where-row", cx),
        "no switch to a managed checkout"
    );
}

/// A draft already triggers the loss warning, so its presence alone
/// cannot protect a second message returned while SDK consent saves.
/// Require another press even when every visible warning stayed the same.
#[gpui::test]
fn claude_replace_keeps_recovery_that_arrives_during_consent(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::CollectionChanges;
    let (mut helm, cx) = window_with(cx, Some("a"));
    source_in_checkout(&mut helm, cx, "a", 9, "/linked/widget/lib");
    assert!(replace_with(cx, "a"));
    assert!(replaces(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-harness-Claude (Farhelm)");
    settle(cx);
    answer_folder_check(&mut helm, cx, "/linked/widget/lib", "/work/widget/lib");
    cx.update(|_, cx| {
        let mut draft = crate::drafts::PromptDraft::default();
        draft.draft.text = "unfinished".into();
        crate::drafts::keep_prompt("a", draft, cx);
    });
    settle(cx);
    test_support::show_next_frame(cx);
    test_support::click(cx, "launcher-launch");
    settle(cx);
    test_support::click(cx, "prompt-confirm");
    settle(cx);
    let writes = helm.commands();
    let [write] = writes.as_slice() else {
        panic!("expected a save: {writes:?}")
    };
    assert_eq!(write.path, "/api/preferences");
    cx.update(|_, cx| crate::drafts::outbox("a", cx).refuse_before_draw());
    let mut prefs = crate::session_list::tests::preferences(&["a"], Some("a"));
    prefs.entries[0].value["allow_claude_direct"] = json!(true);
    helm.push(CollectionChanges {
        collection: prefs.collection,
        meta: prefs.meta,
        upsert: prefs.entries,
        remove: vec![],
    });
    settle(cx);
    helm.reply(write.id, 204, None);
    settle(cx);
    assert!(replaces(&mut helm, cx).is_empty());
    test_support::show_next_frame(cx);
    test_support::click(cx, "launcher-launch");
    assert_eq!(replaces(&mut helm, cx).len(), 1);
}

/// Replace can delete the source. A press made before the first
/// resolution is shown must authorize neither Replace nor its YOLO
/// retry. A subsequent refusal keeps the retry pinned but withdraws
/// the promise that the alias still leads into the checkout.
#[gpui::test]
fn claude_replace_waits_for_the_resolved_folder(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::CollectionChanges;
    for yolo in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with(&mut app, Some("a"));
        source_in_checkout(&mut helm, cx, "a", 9, "/linked/widget/lib");
        let mut prefs = crate::session_list::tests::preferences(&["a"], Some("a"));
        prefs.entries[0].value["allow_claude_direct"] = json!(true);
        helm.push(CollectionChanges {
            collection: prefs.collection,
            meta: prefs.meta,
            upsert: prefs.entries,
            remove: vec![],
        });
        settle(cx);
        assert!(replace_with(cx, "a"));
        assert!(replaces(&mut helm, cx).is_empty());
        test_support::click(cx, "launcher-harness-Claude (Farhelm)");
        settle(cx);
        assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::ClaudeDirect));
        // Launch can beat the debounce. Answer in FIFO order so the
        // question is already on screen when the lookup completes.
        let button = if yolo {
            edit_draft(cx, |draft| {
                draft.choose_permissions(Some(farhelm_proto::LaunchPermission::Yolo));
            });
            let first = pressed(&mut helm, cx);
            assert!(first.body.unwrap()["with"]["expected_cwd"].is_null());
            ask_about_yolo(&mut helm, cx, first.id);
            "prompt-confirm"
        } else {
            "launcher-launch"
        };
        test_support::advance(cx, Duration::from_millis(160));
        let checks = helm.commands();
        let [check] = checks.as_slice() else {
            panic!("expected the pending folder check: {checks:?}");
        };
        assert_eq!(check.path, "/api/browse-directory");
        test_support::show_next_frame(cx);
        assert!(
            name_of(cx, "launcher-claude-trust")
                .unwrap()
                .contains("Launching here")
        );
        let at = test_support::center(cx, button);
        helm.reply(
            check.id,
            200,
            Some(json!({"cwd":"/work/widget/lib",
            "parent":null,"children":[],"truncated":false})),
        );
        settle(cx);
        assert_eq!(test_support::center(cx, button), at);
        cx.update(|window, cx| test_support::click_before_redraw(at, window, cx));
        assert!(
            replaces(&mut helm, cx).is_empty(),
            "unseen target, yolo={yolo}"
        );
        test_support::show_next_frame(cx);
        assert!(
            name_of(cx, "launcher-claude-trust")
                .unwrap()
                .contains("/work/widget/lib")
        );
        let hint = "launcher-replacement-checkout-folder";
        assert!(name_of(cx, hint).is_some());
        test_support::click(cx, button);
        let sent = replaces(&mut helm, cx);
        assert_eq!(sent.len(), 1);
        assert_eq!(
            sent[0].body.as_ref().unwrap()["with"]["expected_cwd"],
            "/work/widget/lib"
        );
        helm.reply_marked(
            sent[0].id,
            409,
            vec![crate::operations::HelmMarker::CreateUnaccepted],
            Some(json!("The folder changed.")),
        );
        settle(cx);
        assert_eq!(name_of(cx, hint), None);
        assert!(
            name_of(cx, "launcher-claude-trust")
                .unwrap()
                .contains("/work/widget/lib")
        );
    }
}

/// A source's recorded alias can now name some other directory. In that
/// case leaving Folder as it opened would not preserve the source checkout.
#[gpui::test]
fn replace_with_does_not_promise_a_repointed_checkout_folder(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    source_in_checkout(&mut helm, cx, "a", 9, "/linked/widget/lib");
    assert!(replace_with(cx, "a"));
    assert_eq!(destination(cx), (Some(9), "/linked/widget/lib".into()));
    answer_folder_check(&mut helm, cx, "/linked/widget/lib", "/unrelated/lib");
    assert_eq!(name_of(cx, "launcher-replacement-checkout-folder"), None);
    assert_eq!(name_of(cx, "launcher-replacement-checkout-mark"), None);
}

/// R-J31VM, R-ANVG2: having been launched as a managed checkout does not mean that the source still uses one. `a` keeps
/// its launch provenance (`github_repo`) here on purpose and has no current checkout (`working_copy`). Its folder is
/// spelled differently from its real path, so no hint could show until the folder check confirms that the two match, and
/// its absence before then means nothing. Specified: Replace with of `a`, which is in no managed checkout, shows neither
/// a checkout's name nor its mark once the check has answered with its real folder.
#[gpui::test]
fn replace_with_of_an_unmanaged_source_has_no_checkout_hint(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    let source = session("a").host(9).unmanaged();
    let mut pushed = change(
        listing_meta(&["a", "b", "c", "d"], 5, false),
        &[source],
        &[],
    );
    pushed.upsert[0].value["canonical_cwd"] = json!("/home/user/src/widgets");
    assert!(
        !pushed.upsert[0].value["github_repo"].is_null(),
        "the premise: it was launched as a managed checkout"
    );
    helm.push(pushed);
    settle(cx);
    assert!(replace_with(cx, "a"));
    answer_folder_check(&mut helm, cx, "/home/user/src/a", "/home/user/src/widgets");
    assert_eq!(name_of(cx, "launcher-replacement-checkout-folder"), None);
    assert_eq!(name_of(cx, "launcher-replacement-checkout-mark"), None);
}

/// The launch button is the confirmation of the source's delete, so it must say what that delete stops, and the request
/// must authorize only that (R-2PHC8; the old `replace_with_warning`). Specified: with a running, the
/// launcher shows Replace's warning ending "the session launched here takes its place.", and Launch sends one
/// `POST /api/sessions/a/replace` whose create targets host9 in a's folder and whose guard is unconditional (both
/// the agent and a tab were shown), the progress pill then saying "Replacing". If the helm asks about YOLO, the
/// permanent answer takes the warning from that press so a later restart cannot broaden what the host write authorizes.
#[gpui::test]
fn replace_with_warns_about_a_running_source_and_sends_its_guard(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let warning = name_of(cx, "launcher-source-warning").unwrap_or_default();
    // The fixture's row lists one open tab, which the warning names first, as plain Replace's question does.
    assert!(
        warning.contains("Still running — replacing kills the agent")
            && warning.ends_with("the session launched here takes its place."),
        "{warning}"
    );
    let replace = pressed(&mut helm, cx);
    assert_eq!(replace.path, "/api/sessions/a/replace");
    let body = replace.body.expect("a Replace carries a body");
    assert_eq!(body["with"]["host"], json!(9));
    assert_eq!(body["with"]["cwd"], json!("/home/user/src/a"));
    assert_eq!(body["only_if_nothing_alive"], json!(false));
    assert_eq!(body["only_if_agent_ended"], json!(false));
    assert!(body.get("refuse_if_tabs_open").is_none());
    test_support::advance(cx, std::time::Duration::from_millis(2_100));
    assert_eq!(
        name_of(cx, "launch-progress").as_deref(),
        Some("Replacing “a” on host9…")
    );
    // The source's row and header show the same wait as for a plain Replace.
    assert_eq!(
        cx.update(|_, cx| {
            crate::session_list::outcome::waited_seconds("a", crate::operations::Work::Replace, cx)
        }),
        Some(2)
    );
    helm.reply_marked(
        replace.id,
        409,
        vec![crate::operations::HelmMarker::YoloConfirmation],
        Some(json!("YOLO launches on host9 need --yolo")),
    );
    settle(cx);
    a_exits(&mut helm, cx);
    assert!(replaces(&mut helm, cx).is_empty());
    test_support::click(cx, "prompt-alternative-1");
    cx.run_until_parked();
    let sent = helm.commands();
    let [write] = &sent[..] else {
        panic!("expected only the host setting, got {sent:?}");
    };
    assert_eq!(write.path, "/api/hosts/9/yolo-without-asking");
    helm.push(change(
        listing_meta(&["a", "b", "c", "d"], 5, false),
        &[session("a").host(9)],
        &[],
    ));
    settle(cx);
    assert_running_warning(cx);
    helm.reply(write.id, 200, Some(json!({})));
    let [retry] = &replaces(&mut helm, cx)[..] else {
        panic!("one retry")
    };
    assert_eq!(
        retry.body.as_ref().unwrap()["only_if_nothing_alive"],
        json!(true)
    );
}

/// The source's last tab closes while the launcher is open. The new warning covers the running agent alone,
/// so launching from it cannot authorize closing another tab that opens during replacement.
#[gpui::test]
fn replace_with_guards_against_new_tabs_when_the_warning_names_only_the_agent(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let warning = name_of(cx, "launcher-source-warning").expect("the source is running");
    assert!(warning.contains("terminal tab"), "{warning}");
    let mut update = change(
        listing_meta(&["a", "b", "c", "d"], 5, false),
        &[session("a").host(9)],
        &[],
    );
    update.upsert[0].value["host_identity"] = json!("identity9");
    helm.push(update);
    settle(cx);
    let warning = name_of(cx, "launcher-source-warning").expect("the agent still runs");
    assert!(warning.contains("replacing kills the agent"), "{warning}");
    assert!(!warning.contains("terminal tab"), "{warning}");
    let body = pressed(&mut helm, cx)
        .body
        .expect("a Replace carries a body");
    assert_eq!(body["only_if_nothing_alive"], json!(false));
    assert_eq!(body["only_if_agent_ended"], json!(false));
    assert_eq!(body["refuse_if_tabs_open"], json!(true));
}

/// Replace with can launch from a direct agent's Error while its process still runs. Only the failed run in
/// the warning may be stopped, and a tab opened after launch must still prevent source removal.
#[gpui::test]
fn replace_with_keeps_the_failed_run_and_no_tabs_from_its_warning(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let run = "ab".repeat(16);
    let mut update = change(
        listing_meta(&["a", "b", "c", "d"], 5, false),
        &[session("a").host(9).failed_direct(&run)],
        &[],
    );
    update.upsert[0].value["host_identity"] = json!("identity9");
    helm.push(update);
    settle(cx);
    let warning = name_of(cx, "launcher-source-warning").expect("the process might still run");
    assert!(
        warning.contains("agent failed and may still be running"),
        "{warning}"
    );
    assert!(!warning.contains("terminal tab"), "{warning}");
    let body = pressed(&mut helm, cx)
        .body
        .expect("a Replace carries a body");
    assert_eq!(body["failed_run"], json!(run));
    assert_eq!(body["refuse_if_tabs_open"], json!(true));
    assert_eq!(body["only_if_agent_ended"], json!(false));
    assert_eq!(body["only_if_nothing_alive"], json!(false));
}

/// An exit with no tabs leaves just the conversation warning. One press still sends `only_if_nothing_alive`,
/// since agreeing to lose that link cannot authorize stopping a restarted agent or closing a new tab.
#[gpui::test]
fn replace_with_follows_the_source_and_sends_the_guard_it_shows(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    assert_running_warning(cx);
    a_exits(&mut helm, cx);
    let body = pressed(&mut helm, cx).body.expect("a body");
    assert_eq!(body["only_if_nothing_alive"], json!(true));
}

/// Warn about losing Restart on the source even if the user enters its conversation ID. The listing
/// carries only the Resume offer, so the launcher can't tell this ID from one for a different conversation.
#[gpui::test]
fn replace_with_keeps_the_warning_when_a_conversation_id_is_supplied(cx: &mut TestAppContext) {
    const CONVERSATION: &str = "01923a94-8d70-7a50-8000-000000000001";
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    a_exits(&mut helm, cx);
    edit_draft(cx, |d| d.edit_conversation(CONVERSATION.into()));
    assert_eq!(draft(cx).active_conversation(), Some(CONVERSATION));
    assert_conversation_warning(cx);
    let body = pressed(&mut helm, cx).body.expect("a body");
    assert_eq!(body["with"]["conversation"], CONVERSATION);
    assert_eq!(body["only_if_nothing_alive"], true);
}

/// A late Resume offer can make Restart on an interrupted session the only thing left to lose. Both listings
/// require the same Delete guard, so that guard alone cannot establish that the warning was on screen for Enter.
#[gpui::test]
fn replace_with_waits_for_the_conversation_warning_after_a_late_resume_offer(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    let interrupted = |offer| {
        change(
            listing_meta(&["a", "b", "c", "d"], 5, false),
            &[session("a")
                .host(9)
                .status(json!({"state": "interrupted"}))
                .restart_offer(offer)],
            &[],
        )
    };
    assert!(replace_with(cx, "a"));
    helm.push(interrupted("not_captured"));
    settle(cx);
    assert!(replaces(&mut helm, cx).is_empty());
    const CHIP: &str = "launcher-harness-Codex";
    tab_to_chip(cx, CHIP);
    test_support::show_next_frame(cx);
    assert_eq!(name_of(cx, "launcher-source-warning"), None);
    assert!(shown_refusal(cx).is_none());

    // Draw the updated form without presenting it. The first Enter must not carry over to the new warning.
    helm.push(interrupted("resume"));
    settle(cx);
    assert_conversation_warning(cx);
    assert_eq!(focused_id(cx).as_deref(), Some(CHIP));
    cx.simulate_keystrokes("enter");
    assert!(replaces(&mut helm, cx).is_empty());
    assert_eq!(focused_id(cx).as_deref(), Some(CHIP));
    keys(cx, "enter");
    assert_eq!(only_replace(&mut helm, cx)["only_if_nothing_alive"], true);
}

/// Present the changed offer while Replace is still down. An unpresented frame would already
/// refuse the release, even if a held click could accept a warning that appeared mid-press.
/// Return the request from a fresh click so the caller can check what it authorized.
fn replace_after_held_click(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    update_source: impl FnOnce(&mut FakeHelm, &mut VisualTestContext),
) -> serde_json::Value {
    use gpui::{Modifiers, MouseButton};

    assert!(replaces(helm, cx).is_empty());
    assert!(shown_refusal(cx).is_none());
    test_support::show_next_frame(cx);
    let down = test_support::center(cx, "launcher-launch");
    cx.simulate_mouse_move(down, None, Modifiers::none());
    cx.simulate_mouse_down(down, MouseButton::Left, Modifiers::none());
    update_source(helm, cx);
    assert!(shown_refusal(cx).is_none());
    test_support::show_next_frame(cx);

    // Adding a warning can move the footer. Release on Replace even when it moved.
    let up = test_support::center(cx, "launcher-launch");
    cx.simulate_mouse_move(up, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(up, MouseButton::Left, Modifiers::none());
    settle(cx);
    for command in helm.commands() {
        assert!(!command.path.ends_with("/replace"), "{command:?}");
        assert_ne!(command.method, farhelm_helm_client::Method::Delete);
        answer_read(helm, &command);
    }
    assert!(any_open(cx));
    let replace = pressed(helm, cx);
    assert_eq!(replace.path, "/api/sessions/a/replace");
    replace.body.expect("a Replace carries a body")
}

/// A late Resume offer leaves the Delete guard unchanged. Only a click begun after the
/// conversation warning appeared may give up Restart on the exited session.
#[gpui::test]
fn replace_with_ignores_a_click_held_across_a_late_resume_offer(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    list_exited(&mut helm, cx, 0);
    assert_eq!(name_of(cx, "launcher-source-warning"), None);
    let body = replace_after_held_click(&mut helm, cx, a_exits);
    assert_eq!(body["only_if_nothing_alive"], true);
}

/// Two failed runs show the same words. Before submission only a fresh click may
/// accept the second run, even if its warning looks familiar (R-2PHC8).
#[gpui::test]
fn replace_with_ignores_a_click_held_across_failed_runs(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    list_source(&mut helm, cx, Source::Failed(1));
    let warning = name_of(cx, "launcher-source-warning");
    let body = replace_after_held_click(&mut helm, cx, |helm, cx| {
        list_source(helm, cx, Source::Failed(2));
        assert_eq!(name_of(cx, "launcher-source-warning"), warning);
    });
    assert_eq!(body["failed_run"], json!(run_id(2)));
}

/// The failed agent already warrants a warning. A tab opening during the press broadens
/// what Replace can stop. Only a fresh click may close that tab along with the same run.
#[gpui::test]
fn replace_with_ignores_a_click_held_while_a_tab_opens(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    list_source(&mut helm, cx, Source::Failed(1));
    let body = replace_after_held_click(&mut helm, cx, |helm, cx| {
        list_source(helm, cx, Source::FailedWithTabs(1, 1));
    });
    assert_eq!(body["failed_run"], json!(run_id(1)));
    assert!(body.get("refuse_if_tabs_open").is_none(), "{body}");
}

/// Open Replace with under Skip for an exited direct agent that can still resume. Losing Restart
/// already warrants a warning, so a draft changes the words without adding a line.
fn replace_ended_agent(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let source = session("a")
        .host(9)
        .agent_kind("antigravity-acp")
        .launch(super::restart_with_tests::direct_launch())
        .restart_offer("resume")
        .status(json!({"state": "exited", "exit_code": 0}));
    let mut sessions = listing(&["a"], &[source]);
    sessions.entries[0].value["host_identity"] = json!("identity9");
    let main = test_support::open_main(
        cx,
        vec![
            sessions,
            super::view_tests::fixture_hosts(&[0, 8]),
            preferences_state(Preferences {
                skip_session_confirmations: Some(true),
                ..Default::default()
            }),
        ],
    );
    let (mut helm, cx) = (main.helm, main.cx);
    assert!(replace_with(cx, "a"));
    assert!(replaces(&mut helm, cx).is_empty());
    assert_conversation_warning(cx);
    (helm, cx)
}

/// A blank prompt and an old message under Up should leave the conversation
/// warning intact. They add no draft warning or reason to refuse the launch.
#[gpui::test]
fn replace_with_keeps_only_the_conversation_warning_for_history(cx: &mut TestAppContext) {
    let (mut helm, cx) = replace_ended_agent(cx);
    cx.update(|_, cx| crate::session_list::lifecycle_tests::keep_history_and_whitespace("a", cx));
    settle(cx);
    test_support::show_next_frame(cx);
    assert_conversation_warning(cx);
    test_support::click(cx, "launcher-launch");
    assert_eq!(only_replace(&mut helm, cx)["only_if_nothing_alive"], true);
}

/// Stage a late draft independently of the listing. Draw its warning but leave presentation to
/// the caller so a test can press a key before the user has seen the change.
fn add_draft(cx: &mut VisualTestContext) {
    cx.update(|_, cx| {
        let mut draft = crate::drafts::PromptDraft::default();
        draft.draft.text = "private words".into();
        crate::drafts::keep_prompt("a", draft, cx);
        assert!(crate::drafts::replacement_loss("a", cx));
    });
    settle(cx);
    assert_eq!(
        name_of(cx, "launcher-source-warning").as_deref(),
        Some(
            "Replacing deletes this session. You won't be able to use Restart on it to reopen this conversation. \
             You'll lose any unsent draft or copies of failed or unconfirmed messages."
        )
    );
}

/// A refused press carries no consent. A visible draft must not hide the reason
/// that pressing Replace again cannot start the session.
#[gpui::test]
fn a_draft_leaves_the_wrapper_refusal_visible(cx: &mut TestAppContext) {
    let (mut helm, cx) = replace_ended_agent(cx);
    add_draft(cx);
    edit_draft(cx, |draft| draft.edit_wrapper("'unclosed".into()));
    test_support::click(cx, "launcher-launch");
    assert!(replaces(&mut helm, cx).is_empty());
    assert!(shown_refusal(cx).is_some_and(|reason| reason.contains("wrapper prefix")));
}

/// An unchanged Delete guard and an already visible warning do not authorize draft loss. Even
/// under Skip, only the fresh press after the combined warning is shown can replace the session.
#[gpui::test]
fn replace_with_waits_for_the_draft_warning(cx: &mut TestAppContext) {
    assert_waits_for_loss(cx, add_draft);
}

/// A late launch reply can put the only recovery copy on a session whose conversation
/// warning was already visible. The old frame must not authorize that additional loss.
#[gpui::test]
fn replace_with_waits_for_the_recovery_warning(cx: &mut TestAppContext) {
    assert_waits_for_loss(cx, |cx| {
        cx.update(|_, cx| {
            crate::drafts::keep_initial("a", "private words".into(), cx);
            assert!(crate::drafts::prompt_text("a", cx).is_none());
            assert!(crate::drafts::replacement_loss("a", cx));
        });
        settle(cx);
    });
}

/// Draw the new warning without presenting it. Only the second press can carry consent
/// to lose the local text, which must stay out of both the warning and the request.
fn assert_waits_for_loss(cx: &mut TestAppContext, add_text: impl FnOnce(&mut VisualTestContext)) {
    let (mut helm, cx) = replace_ended_agent(cx);
    tab_to_chip(cx, "launcher-launch");
    test_support::show_next_frame(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));
    assert!(shown_refusal(cx).is_none());
    add_text(cx);
    let warning = name_of(cx, "launcher-source-warning").unwrap();
    assert!(
        warning.contains("use Restart on it") && warning.contains("failed or unconfirmed messages")
    );
    assert!(!warning.contains("private words"));
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));
    cx.simulate_keystrokes("space");
    assert!(replaces(&mut helm, cx).is_empty());
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));
    keys(cx, "space");
    let body = only_replace(&mut helm, cx);
    assert_eq!(body["only_if_nothing_alive"], true);
    assert!(!body.to_string().contains("private words"));
}

/// A successful setup write survives a late draft. Replacing the old session still needs a new
/// press, since the setup answer never showed that loss.
#[gpui::test]
fn a_draft_arriving_during_hook_setup_stops_replacement(cx: &mut TestAppContext) {
    let (mut helm, cx) = replace_ended_agent(cx);
    offer_grok_setup(&mut helm, cx);
    assert_conversation_warning(cx);
    test_support::click(cx, "prompt-confirm");
    settle(cx);
    let [write] = &helm.commands()[..] else {
        panic!("expected only the setup write");
    };
    assert_eq!(write.path, "/api/agent-hook-setup/grok");
    add_draft(cx);
    helm.reply(write.id, 204, None);
    assert!(replaces(&mut helm, cx).is_empty());
    assert!(
        name_of(cx, "launcher-hook-setup-saved")
            .unwrap()
            .contains("Conversation tracking setup saved")
    );
    assert!(shown_refusal(cx).unwrap().contains("unsent draft"));
    assert_eq!(
        pressed(&mut helm, cx).body.unwrap()["only_if_nothing_alive"],
        true
    );
}

/// A permanent YOLO answer writes before it retries. A draft arriving during that write
/// stops the retry, and the form still has to say the host now skips the YOLO question.
#[gpui::test]
fn a_draft_arriving_during_a_yolo_save_stops_replacement(cx: &mut TestAppContext) {
    let (mut helm, cx) = replace_ended_agent(cx);
    edit_draft(cx, |draft| {
        draft.choose_permissions(Some(farhelm_proto::LaunchPermission::Yolo));
    });
    let refused = pressed(&mut helm, cx);
    ask_about_yolo(&mut helm, cx, refused.id);
    assert_conversation_warning(cx);
    assert!(replaces(&mut helm, cx).is_empty());
    test_support::click(cx, "prompt-alternative-1");
    cx.run_until_parked();
    let [write] = &helm.commands()[..] else {
        panic!("expected only the host setting before the retry");
    };
    assert_eq!(write.path, "/api/hosts/9/yolo-without-asking");
    add_draft(cx);
    helm.reply(write.id, 200, Some(json!({})));
    assert!(replaces(&mut helm, cx).is_empty());
    assert!(
        name_of(cx, "launcher-yolo-setting-saved")
            .unwrap()
            .contains("without asking")
    );
    assert!(shown_refusal(cx).unwrap().contains("unsent draft"));
}

/// Open Replace with for running session `a` on host9. The quick-launch shortcut applies these fields
/// without changing the source warning. Leave the catalog read pending so each test controls its reply.
fn with_marked_template(
    cx: &mut TestAppContext,
    source: Fixture,
    fields: TemplateFields,
) -> (FakeHelm, &mut VisualTestContext) {
    let (helm, cx) = window_with_marked_template(cx, source, fields);
    assert!(replace_with(cx, "a"));
    assert!(name_of(cx, "launcher-source-warning").is_some());
    (helm, cx)
}

/// The main view with `source` as its one session and a template of `fields` on the quick-launch chord. The caller
/// opens the launcher it tests, so Replace with and Restart with can start from the same window.
pub(super) fn window_with_marked_template(
    cx: &mut TestAppContext,
    source: Fixture,
    fields: TemplateFields,
) -> (FakeHelm, &mut VisualTestContext) {
    let mut sessions = listing(&["a"], &[source.host(9)]);
    sessions.entries[0].value["host_identity"] = json!("identity9");
    let template = LaunchTemplate {
        name: "marked".into(),
        fields,
    };
    let main = test_support::open_main(
        cx,
        vec![
            sessions,
            super::view_tests::fixture_hosts(&[0, 8]),
            preferences_state(Preferences {
                quick_launch_template: Some(template.name.clone()),
                ..Default::default()
            }),
            CollectionState {
                collection: Collection::Templates,
                meta: test_support::meta(&[&template.name]),
                entries: vec![KeyedEntry {
                    key: template.name.clone(),
                    value: json!(template),
                }],
            },
        ],
    );
    (main.helm, main.cx)
}

/// A template selecting only Bash leaves no permission question between a mistaken press and Replace.
fn with_shell_template(
    cx: &mut TestAppContext,
    source: Fixture,
) -> (FakeHelm, &mut VisualTestContext) {
    with_marked_template(
        cx,
        source,
        TemplateFields {
            agent: Some(LaunchHarness::Bash),
            ..Default::default()
        },
    )
}

/// A refused Replace takes Space to explain why. A catalog reply that repairs Cursor with the waiting
/// template must leave that press harmless until the user sees Bash and the available button together.
#[gpui::test]
fn replace_waits_for_the_template_repair_to_be_shown(cx: &mut TestAppContext) {
    let (mut helm, cx) = with_shell_template(cx, session("a").cursor_agent());
    test_support::click(cx, "launcher-launch");
    assert!(shown_refusal(cx).unwrap().contains("Cursor"));
    keys(cx, crate::actions::QUICK_LAUNCH_CHORD);
    test_support::show_next_frame(cx);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Cursor));
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));

    // Draw the repaired launch, but don't run the next-frame callbacks before the key.
    answer_catalog(&mut helm, cx, Some(json!([])));
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Bash));
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));
    cx.simulate_keystrokes("space");
    assert!(replaces(&mut helm, cx).is_empty());

    keys(cx, "space");
    let sent = replaces(&mut helm, cx);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].body.as_ref().unwrap()["with"]["launch"]["harness"],
        "bash"
    );
}

/// A click can still reach the old button before a redraw. Failing the catalog read keeps the saved
/// Codex model valid and lets the template apply immediately. Both launches are available, so checking
/// availability and the source warning alone would accept the click.
#[gpui::test]
fn replace_ignores_a_click_on_codex_after_a_template_selected_bash(cx: &mut TestAppContext) {
    let (mut helm, cx) = with_shell_template(cx, session("a"));
    answer_catalog(&mut helm, cx, None);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(
        launch_help(cx).as_deref(),
        Some(
            crate::session_list::menu_tests::with_cleanup_warning(
                "Start this session, then delete the old one and its state"
            )
            .as_str()
        )
    );
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, "launcher-launch");
    cx.update(|window, cx| {
        crate::templates::quick_launch(window, cx);
        let launcher = super::entry::open_launcher(window, cx).unwrap();
        assert_eq!(
            launcher.read(cx).draft.agent.harness,
            Some(LaunchHarness::Bash)
        );
        test_support::click_before_redraw(at, window, cx);
    });
    assert!(replaces(&mut helm, cx).is_empty());
    assert_eq!(
        pressed(&mut helm, cx).body.unwrap()["with"]["launch"]["harness"],
        "bash"
    );
}

/// Give the chip focus without choosing it. A click would change the draft before the Enter under test.
pub(crate) fn tab_to_chip(cx: &mut VisualTestContext, id: &str) {
    for _ in 0..50 {
        if focused_id(cx).as_deref() == Some(id) {
            break;
        }
        keys(cx, "tab");
    }
    assert_eq!(focused_id(cx).as_deref(), Some(id));
}

/// Replace with ends the old session, so replacing it on a model the user had already typed over would cost them both
/// (R-BFTM7). Specified, for a, stored on Codex's gpt-5: `my-model` typed, the click sends one Replace with
/// `my-model`, straight from the field or after Tab; Claude's `sonnet` typed under Codex and clicked away sends nothing
/// and asks for a model, and the first click after choosing Claude sends `sonnet`.
#[gpui::test]
fn replace_with_uses_the_model_typed_in_the_field(cx: &mut TestAppContext) {
    for (typed, tab_first, agent) in [
        ("my-model", false, None),
        ("my-model", true, None),
        ("sonnet", true, Some("launcher-harness-Claude")),
    ] {
        let mut window = cx.new_app();
        let (mut helm, cx) = window_with(&mut window, Some("a"));
        assert!(replace_with(cx, "a"));
        answer_catalog(&mut helm, cx, Some(super::view_tests::model_catalog()));
        click_in_body(cx, "launcher-model");
        cx.simulate_input(typed);
        settle(cx);
        if tab_first {
            keys(cx, "tab");
        }
        if let Some(agent) = agent {
            test_support::click(cx, "launcher-launch");
            assert!(replaces(&mut helm, cx).is_empty(), "Codex has no {typed}");
            assert_eq!(
                shown_refusal(cx).as_deref(),
                Some("Not launched. Choose a model before launching")
            );
            test_support::click(cx, agent);
        }
        if tab_first {
            assert_eq!(draft(cx).agent.model.as_deref(), Some(typed));
        }
        let body = pressed_across_a_frame(&mut helm, cx)
            .body
            .expect("a Replace has a body");
        assert_eq!(body["with"]["launch"]["model"], json!(typed), "{body}");
    }
}

/// A click over before any frame could show the model it applied may not replace a session, and least of all on the
/// model the user had typed over. Specified, for a, stored on Codex's gpt-5: `my-model` typed and Launch clicked with
/// no frame between press and release sends nothing; the next click sends one Replace with `my-model`.
#[gpui::test]
fn a_click_too_quick_to_show_the_typed_model_replaces_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    answer_catalog(&mut helm, cx, Some(super::view_tests::model_catalog()));
    click_in_body(cx, "launcher-model");
    cx.simulate_input("my-model");
    settle(cx);
    test_support::click(cx, "launcher-launch");
    assert!(replaces(&mut helm, cx).is_empty());
    assert_eq!(draft(cx).agent.model.as_deref(), Some("my-model"));
    let body = pressed(&mut helm, cx).body.expect("a Replace has a body");
    assert_eq!(body["with"]["launch"]["model"], json!("my-model"), "{body}");
}

/// Enter on a harness chip supplies the missing choice itself. Waiting for another press here would
/// break the launcher's choose-and-launch gesture.
#[gpui::test]
fn replace_accepts_enter_on_the_chip_that_repairs_the_draft(cx: &mut TestAppContext) {
    let (mut helm, cx) = with_shell_template(cx, session("a").cursor_agent());
    answer_catalog(&mut helm, cx, Some(json!([])));
    assert!(launch_help(cx).unwrap().contains("Cursor"));
    tab_to_chip(cx, "launcher-shells-Bash");
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Cursor));
    keys(cx, "enter");
    let sent = replaces(&mut helm, cx);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].body.as_ref().unwrap()["with"]["launch"]["harness"],
        "bash"
    );
}

/// Choose Grok explicitly after answering the catalog read. Only a pick followed by a successful
/// read of the disabled setting offers the launch answers.
fn offer_grok_setup(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    settle(cx);
    let [read] = &helm.commands()[..] else {
        panic!("expected one hook setup read");
    };
    assert_eq!(read.path, "/api/agent-hook-setup/grok");
    helm.reply(read.id, 200, Some(json!({"enabled": false})));
    settle(cx);
}

/// Launch pressed while the setup setting is read replaces the old session once the read finds nothing to ask, without
/// another press: that press was the confirmation of the delete (R-2PHC8). Specified, for Enter on Grok Build 2.x's
/// button and for a click on Launch: no Replace before the answer and one after it. A second press that is refused (a
/// click on Launch with an unfinished quote in the wrapper command, removed again before the answer) takes the first one
/// back: nothing is replaced or deleted. It must be the refusal that does so, not an edit, so the canceled line stays
/// away.
#[gpui::test]
fn replace_pressed_while_the_setup_setting_is_read_replaces_once(cx: &mut TestAppContext) {
    use super::view_tests::{GROK, answer_read as answer_setting, enter_on_grok, grok_read};
    for (click, refused) in [(false, false), (true, false), (false, true)] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with(&mut app, Some("a"));
        assert!(replace_with(cx, "a"));
        assert!(replaces(&mut helm, cx).is_empty());
        let read = if click {
            test_support::click(cx, GROK);
            let read = grok_read(&mut helm, cx);
            test_support::click(cx, "launcher-launch");
            read
        } else {
            enter_on_grok(&mut helm, cx)
        };
        if refused {
            let hold = |cx: &mut VisualTestContext, held: Option<String>| {
                cx.update(|_, cx| {
                    let launcher = crate::layers::last_opened::<super::view::Launcher>(cx)
                        .expect("a launcher is open");
                    launcher.update(cx, |launcher, cx| {
                        launcher.draft.edit_wrapper(held.unwrap_or_default());
                        cx.notify();
                    });
                });
                settle(cx);
            };
            hold(cx, Some("env 'open".into()));
            assert!(
                !super::view_tests::has_node(cx, "launcher-canceled"),
                "the premise: no edit ended the first press"
            );
            test_support::click(cx, "launcher-launch");
            assert!(shown_refusal(cx).is_some(), "the premise: refused");
            hold(cx, None);
        }
        // The helm answers in order, so what was sent meanwhile is answered after the setting.
        let meanwhile = helm.commands();
        assert!(
            meanwhile
                .iter()
                .all(|command| !command.path.ends_with("/replace")),
            "nothing is replaced before the answer: {meanwhile:?}"
        );
        answer_setting(&mut helm, cx, read, Some(true));
        for command in &meanwhile {
            answer_read(&mut helm, command);
        }
        let sent = replaces(&mut helm, cx);
        assert_eq!(sent.len(), usize::from(!refused), "{sent:?}");
    }
}

/// The remembered press may end only what its frame warned about. Specified: a's agent has exited when Enter is pressed
/// on Grok Build 2.x, and a is listed as running again. If that comes during the read, the Replace still says that it
/// covers an ended agent only, so the host refuses it. If it comes in the instant before the press, with no frame
/// between, the press is ignored and nothing is sent.
#[gpui::test]
fn a_replace_that_waited_for_the_setup_setting_keeps_the_warning_it_showed(
    cx: &mut TestAppContext,
) {
    use super::view_tests::{GROK, answer_read as answer_setting, grok_read};
    for before_the_press in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with(&mut app, Some("a"));
        assert!(replace_with(cx, "a"));
        a_exits(&mut helm, cx);
        assert!(replaces(&mut helm, cx).is_empty());
        tab_to_chip(cx, GROK);
        test_support::show_next_frame(cx);
        let running = change(
            listing_meta(&["a", "b", "c", "d"], 6, false),
            &[session("a").host(9)],
            &[],
        );
        if before_the_press {
            helm.push(running);
            cx.run_until_parked();
            cx.simulate_keystrokes("enter");
        } else {
            keys(cx, "enter");
            helm.push(running);
        }
        test_support::show_next_frame(cx);
        assert_running_warning(cx);
        let read = grok_read(&mut helm, cx);
        answer_setting(&mut helm, cx, read, Some(true));
        let sent = replaces(&mut helm, cx);
        if before_the_press {
            // The new warning was drawn for the key but never shown, so the press covers no source and is ignored.
            assert!(sent.is_empty(), "{sent:?}");
        } else {
            let [replace] = &sent[..] else {
                panic!("one Replace, not {sent:?}");
            };
            assert_eq!(
                replace.body.as_ref().unwrap()["only_if_nothing_alive"],
                json!(true)
            );
        }
    }
}

/// A template can add an initial prompt without changing Grok, the destination or the source warning.
/// Both setup answers warn about the deletion and background jobs because either can replace the source.
/// Replace without must wait for that prompt to appear even when a click reaches the previous answer.
#[gpui::test]
fn replace_from_hook_setup_waits_for_the_applied_template(cx: &mut TestAppContext) {
    const ANSWER: &str = "prompt-alternative-1";
    const MESSAGE: &str = "Describe the project";
    let (mut helm, cx) = with_marked_template(
        cx,
        session("a"),
        TemplateFields {
            agent: Some(LaunchHarness::GrokBuild),
            prompt: Some(MESSAGE.into()),
            ..Default::default()
        },
    );
    answer_catalog(&mut helm, cx, Some(json!([])));
    offer_grok_setup(&mut helm, cx);
    for (id, label, action) in [
        (
            "prompt-confirm",
            "Set up and replace",
            "Turn on automatic conversation tracking for this agent on all hosts, start this session, then delete the old one and its state",
        ),
        (
            ANSWER,
            "Replace without",
            "Start this session, then delete the old one and its state. Farhelm will ask about setup again next time.",
        ),
    ] {
        assert_eq!(name_of(cx, id).as_deref(), Some(label));
        assert_eq!(
            crate::session_list::host_rail::tests::hover_help(cx, id),
            Some(crate::session_list::menu_tests::with_cleanup_warning(
                action
            )),
            "{label}"
        );
    }
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::GrokBuild));
    assert_eq!(draft(cx).active_prompt(), None);
    assert_eq!(
        launch_help(cx).as_deref(),
        Some(
            crate::session_list::menu_tests::with_cleanup_warning(
                "Start this session, then delete the old one and its state"
            )
            .as_str()
        )
    );
    test_support::show_next_frame(cx);

    let at = test_support::center(cx, ANSWER);
    cx.update(|window, cx| {
        crate::templates::quick_launch(window, cx);
        let launcher = super::entry::open_launcher(window, cx).unwrap();
        assert_eq!(launcher.read(cx).draft.active_prompt(), Some(MESSAGE));
        test_support::click_before_redraw(at, window, cx);
    });
    assert!(replaces(&mut helm, cx).is_empty());
    assert_eq!(focused_id(cx).as_deref(), Some(ANSWER));

    // The click focused the answer. A key in the redraw before presentation still cannot take it.
    cx.simulate_keystrokes("space");
    assert!(replaces(&mut helm, cx).is_empty());
    assert_eq!(focused_id(cx).as_deref(), Some(ANSWER));
    keys(cx, "space");
    let sent = replaces(&mut helm, cx);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].body.as_ref().unwrap()["with"]["prompt"], MESSAGE);
}

/// Saving hook setup takes time. A later warning about a restarted source cannot authorize deleting it.
#[gpui::test]
fn a_hook_setup_answer_keeps_the_replace_warning_it_showed(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    a_exits(&mut helm, cx);
    assert!(replaces(&mut helm, cx).is_empty());

    offer_grok_setup(&mut helm, cx);
    test_support::click(cx, "prompt-confirm");
    settle(cx);
    let [write] = &helm.commands()[..] else {
        panic!("expected only the hook setting write before replacement");
    };
    assert_eq!(write.path, "/api/agent-hook-setup/grok");
    assert_eq!(write.body, Some(json!({"enabled": true})));

    helm.push(change(
        listing_meta(&["a", "b", "c", "d"], 6, false),
        &[session("a").host(9)],
        &[],
    ));
    test_support::show_next_frame(cx);
    assert_running_warning(cx);
    helm.reply(write.id, 204, None);
    let [replace] = &replaces(&mut helm, cx)[..] else {
        panic!("successful setup sends one replacement");
    };
    assert_eq!(
        replace.body.as_ref().unwrap()["only_if_nothing_alive"],
        json!(true)
    );
}

/// A setup answer that cannot replace the session names the button that is shown, Replace, not Launch. Why: the sentence
/// tells the user what to press, and the dialog has no Launch. Specified: with the host's YOLO setting still being saved
/// (staged by its count, as in `a_setup_answer_waits_for_a_yolo_save_and_says_so`), "Replace without" replaces nothing and
/// says so in those words.
#[gpui::test]
fn a_stopped_hook_setup_answer_names_the_replace_button(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    assert!(replaces(&mut helm, cx).is_empty());
    offer_grok_setup(&mut helm, cx);
    test_support::show_next_frame(cx);
    cx.update(|_, cx| {
        let launcher = crate::layers::last_opened::<Launcher>(cx).expect("a launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher.yolo_writes_in_flight = 1;
            cx.notify();
        });
    });
    settle(cx);
    test_support::click(cx, "prompt-alternative-1");
    assert!(replaces(&mut helm, cx).is_empty());
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(
            "Not launched. Farhelm was still saving the host's YOLO setting. Press Replace again once it finishes."
        )
    );
}

/// The helm lists `replacement` on host9 in `source`'s place (it creates the replacement and deletes the source
/// before it answers), then answers Replace `id` with the replacement and no delete notice. `order` is the listing
/// after the swap. The push must keep the current selection until the success has settled.
fn replaced(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    id: u64,
    source: &str,
    replacement: &'static str,
    order: &[&str],
) {
    let before = selected(cx);
    helm.push(change(
        listing_meta(order, order.len() as u64, false),
        &[session(replacement).host(9)],
        &[source],
    ));
    settle(cx);
    assert_eq!(
        selected(cx),
        before,
        "the replacement is listed before the reply"
    );
    helm.reply(
        id,
        200,
        // The reply is the replacement's own session with no delete notice beside its fields (`SessionReplaceReply`).
        Some(session(replacement).host(9).entry().value),
    );
    settle(cx);
}

/// A filtered-out source can still be replaced under the nothing-alive guard.
/// Its cleanup notice needs the opening title, never the edited replacement name.
/// Even an untitled source still has a host.
#[gpui::test]
fn replace_with_keeps_the_hidden_sources_labels_for_cleanup(cx: &mut TestAppContext) {
    for (title, expected) in [("original", "original on host9"), ("", "host9")] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with(&mut app, Some("c"));
        let row = session("a").host(9).title(title);
        let mut push = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[row], &[]);
        push.upsert[0].value["host_identity"] = json!("identity9");
        helm.push(push);
        settle(cx);
        assert!(replace_with(cx, "a"));
        edit_draft(cx, |draft| draft.edit_name("replacement".into()));
        let partial = crate::session_list::host_rail::tests::filtered(&["b", "c", "d"], 5, 3);
        helm.push(change(partial, &[], &["a"]));
        settle(cx);
        assert!(cx.update(|_, cx| crate::session::title("a", cx)).is_none());
        let replace = pressed(&mut helm, cx);
        assert_eq!(replace.body.unwrap()["only_if_nothing_alive"], json!(true));
        let mut reply = session("replacement").host(9).entry().value;
        reply["delete_notice"] = json!("The checkout stayed at /work/a.");
        helm.reply(replace.id, 200, Some(reply));
        settle(cx);
        assert_eq!(
            name_of(cx, "session-delete-notice-context-0").as_deref(),
            Some(expected)
        );
    }
}

/// The window's open session.
fn selected(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|_, cx| local_state::selected(cx))
}

/// Replace with has "exactly Replace's create-then-delete contract": its replacement opens where plain Replace's does,
/// only while its source is still the open session, which the selection rules keep open through the helm's removal of
/// it until the reply. With a open, typing after submission leaves it selected. A success whose listing drops a
/// and lists a2 last (so fallback would pick another row) still opens a2;
/// then, a Replace with of a2 answered after c was opened (with no key press, so only the open session differs), the
/// success leaves c open.
#[gpui::test]
fn replace_with_opens_its_replacement_only_where_the_source_was_open(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let replace = pressed(&mut helm, cx);
    keys(cx, "x");
    assert_eq!(
        selected(cx).as_deref(),
        Some("a"),
        "typing keeps the source open"
    );
    replaced(&mut helm, cx, replace.id, "a", "a2", &["b", "c", "d", "a2"]);
    assert_eq!(selected(cx).as_deref(), Some("a2"));

    assert!(replace_with(cx, "a2"));
    let replace = pressed(&mut helm, cx);
    cx.update(|_, cx| local_state::select("c", cx));
    settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("c"), "the premise: c is open");
    replaced(
        &mut helm,
        cx,
        replace.id,
        "a2",
        "a3",
        &["b", "c", "d", "a3"],
    );
    assert_eq!(selected(cx).as_deref(), Some("c"));
}

/// The completion of Replace with leaves the keyboard with the terminal the user actually switched to.
#[gpui::test]
fn replace_with_leaves_the_keyboard_in_the_session_switched_to(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let replace = pressed(&mut helm, cx);
    test_support::click(cx, "session-row-c");
    assert_eq!(selected(cx).as_deref(), Some("c"), "the premise: c is open");
    assert!(
        test_support::terminal_focused(cx),
        "c's terminal has the keyboard"
    );
    replaced(&mut helm, cx, replace.id, "a", "a2", &["b", "c", "d", "a2"]);
    assert!(
        cx.update(|_, cx| super::entry::new_available(cx)),
        "the reply freed the launcher"
    );
    assert_eq!(selected(cx).as_deref(), Some("c"));
    assert!(
        test_support::terminal_focused(cx),
        "the keyboard stayed in c's terminal"
    );
}

/// A definite missing-folder refusal leaves the original destination eligible for another press once it has been
/// repaired outside the launcher. The fake scripts the host's changed answer without requiring a draft edit.
#[gpui::test]
fn replace_with_can_retry_the_unchanged_draft_after_a_folder_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let folder_error = "working directory does not exist: /home/user/src/a";
    let first = pressed(&mut helm, cx);
    helm.reply_marked(
        first.id,
        409,
        vec![crate::operations::HelmMarker::CreateUnaccepted],
        Some(json!(folder_error)),
    );
    settle(cx);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(format!("Not launched. {folder_error}").as_str())
    );
    assert!(name_of(cx, "launcher-folder-problem").is_some());
    let retry = pressed(&mut helm, cx);
    assert_eq!(
        retry.body, first.body,
        "the retry keeps the original folder and launch choices"
    );
    replaced(&mut helm, cx, retry.id, "a", "a2", &["b", "c", "d", "a2"]);
    assert_eq!(selected(cx).as_deref(), Some("a2"));
}

/// A complete fleet push may remove the source before Replace with is refused. Keep the source selected while
/// the request waits, then show the refusal and fall back by visit history rather than listing order.
#[gpui::test]
fn a_refused_replace_with_falls_back_after_the_source_disappears(cx: &mut TestAppContext) {
    use crate::session_list::tests::preferences;
    use farhelm_proto::ui_channel::CollectionChanges;

    let (mut helm, cx) = window_with(cx, Some("a"));
    let history = preferences(&["a", "c"], Some("a"));
    helm.push(CollectionChanges {
        collection: history.collection,
        meta: history.meta,
        upsert: history.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert!(replace_with(cx, "a"));
    let replace = pressed(&mut helm, cx);
    helm.push(change(
        listing_meta(&["b", "c", "d"], 3, false),
        &[],
        &["a"],
    ));
    settle(cx);
    assert!(!crate::session_list::menu_tests::drawn(cx, "session-row-a"));
    assert_eq!(
        selected(cx).as_deref(),
        Some("a"),
        "the unanswered Replace keeps its source selected"
    );

    helm.reply_marked(
        replace.id,
        403,
        vec![crate::operations::HelmMarker::CreateUnaccepted],
        Some(json!("replacement refused after external removal")),
    );
    settle(cx);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. replacement refused after external removal")
    );
    assert_eq!(selected(cx).as_deref(), Some("c"));
}

/// The YOLO question belongs to the launcher, not to the source: a host that asks before YOLO launches refuses the
/// Replace with until the user answers, and that refusal must not show on the source's row and header as a failed
/// Replace, before or after a Cancel (the old `nonblocking-launch.spec.ts` case "Replace with YOLO cancellation leaves
/// no source failure"). Replace with's warning stays beside the question, since its answers launch with the warning's
/// guard. Specified: the refusal brings the launcher back with the question and the warning; the store holds no line
/// for a then, nor after Cancel.
#[gpui::test]
fn the_yolo_question_of_a_replace_with_leaves_no_failure_on_the_source(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let replace = pressed(&mut helm, cx);
    helm.reply_marked(
        replace.id,
        409,
        vec![crate::operations::HelmMarker::YoloConfirmation],
        Some(json!("YOLO launches on host9 need --yolo")),
    );
    settle(cx);
    assert!(any_open(cx), "the premise: the launcher is back");
    assert!(
        test_support::frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some("prompt-cancel")),
        "the premise: it asks the question"
    );
    assert!(
        name_of(cx, "launcher-source-warning").is_some(),
        "the warning stays beside the question"
    );
    let line = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| crate::session_list::outcome::current_line("a", cx))
    };
    assert_eq!(line(cx), None, "no failure on the source while asked");
    a_exits(&mut helm, cx);
    test_support::click(cx, "prompt-cancel");
    assert!(replaces(&mut helm, cx).is_empty(), "Cancel sends nothing");
    assert!(name_of(cx, "prompt-cancel").is_none());
    assert_eq!(line(cx), None, "nor after Cancel");
}

/// A refused Replace with comes back in the launcher with its draft, as any refused launch does, and the source's row
/// keeps the same words through the operation store, as a refused plain Replace's does (R-FZD2N: "exactly Replace's
/// contract and failure reporting"). Specified: a 409 with the helm's words brings the launcher back showing "Not
/// launched. <words>", and the store's line for a is that Replace refusal.
#[gpui::test]
fn a_refused_replace_with_comes_back_and_stays_on_the_source(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let replace = pressed(&mut helm, cx);
    helm.reply(replace.id, 409, Some(json!("a is busy on the host")));
    settle(cx);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. a is busy on the host")
    );
    let line = cx.update(|_, cx| crate::session_list::outcome::current_line("a", cx));
    let line = line.expect("the source's row has a line");
    assert_eq!(line.work, crate::operations::Work::Replace);
    assert_eq!(line.message.raw(), "a is busy on the host");
}

/// Replace with a and answer that the new session exists but a could not be removed. With `moved_on`, a key press
/// after Launch means that the user is doing something else by then. Returns the helm's words.
fn replaced_but_kept(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    moved_on: bool,
) -> &'static str {
    const KEPT: &str = "The new session started, but the original (older) session couldn't be removed: \
                        the session is alive. Delete the original when you're ready.";
    assert!(replace_with(cx, "a"));
    let replace = pressed(helm, cx);
    if moved_on {
        keys(cx, "x");
    }
    helm.reply_marked(
        replace.id,
        500,
        vec![crate::operations::HelmMarker::ReplacementExists],
        Some(json!(KEPT)),
    );
    settle(cx);
    KEPT
}

/// A partial Replace reports the new session in prose only. Keep Copy with the form rather than
/// attaching the message to the old session or trying to extract an ID from that prose.
#[gpui::test]
fn a_partial_replacement_keeps_the_submitted_first_message(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    edit_draft(cx, |draft| draft.edit_prompt("new work".into()));
    let replace = pressed(&mut helm, cx);
    assert_eq!(replace.body.as_ref().unwrap()["with"]["prompt"], "new work");
    helm.reply_marked(
        replace.id,
        500,
        vec![crate::operations::HelmMarker::ReplacementExists],
        Some(json!("The old session is still here.")),
    );
    settle(cx);
    test_support::click(cx, "copy-unidentified-0");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("new work")
    );
    assert!(replaces(&mut helm, cx).is_empty());
}

/// A marked conflict can be read away from the original's row. The launcher's
/// alert must announce which session to delete, without a false failure prefix
/// or an invitation to start another replacement (R-Q8HQG).
#[gpui::test]
fn partial_replace_alert_identifies_the_original(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let replace = pressed(&mut helm, cx);
    let words = "The new session started. Delete the original (older) session when you're ready. \
                 Farhelm couldn't remove it: confirmation required";
    helm.reply_marked(
        replace.id,
        409,
        vec![crate::operations::HelmMarker::ReplacementExists],
        Some(json!(words)),
    );
    settle(cx);
    let alert = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-refusal"))
        .expect("the launcher shows the partial result");
    assert_eq!(alert.role, Some(crate::components::Role::Alert));
    assert_eq!(alert.label.as_deref(), Some(words));
    assert_eq!(
        test_support::announced(cx, "launcher-refusal-words"),
        Some((words.into(), gpui::accesskit::Live::Polite))
    );
}

/// A Replace with whose new session started must not say "Not launched.", which invites a second agent on the same
/// prompt in the same folder (R-Q8HQG). Specified: a 500 with the helm's marker brings the launcher back with the
/// helm's words alone and posts no notice, and the source's row keeps those words as its Replace outcome (R-FZD2N).
#[gpui::test]
fn a_replacement_that_started_is_not_called_not_launched(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    let kept = replaced_but_kept(&mut helm, cx, false);
    assert!(any_open(cx), "the launcher came back");
    assert_eq!(shown_refusal(cx).as_deref(), Some(kept));
    assert!(cx.update(|_, cx| crate::notices::posted(cx)).is_empty());
    let line = cx.update(|_, cx| crate::session_list::outcome::current_line("a", cx));
    let line = line.expect("the source's row has a line");
    assert_eq!(line.work, crate::operations::Work::Replace);
    assert_eq!(line.message.raw(), kept);
}

/// A user who has moved on reads only the notice, so it must say that the new session started. "Didn't start" would
/// invite another launch, and "may still start" would hide a session that is already running (R-Q8HQG). Specified: the
/// one notice posted says so, and its Open launcher brings the launcher back with the helm's words alone.
#[gpui::test]
fn a_replacement_that_started_has_its_own_notice(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    let kept = replaced_but_kept(&mut helm, cx, true);
    assert!(!any_open(cx), "the premise: the launcher waits");
    let posted = cx.update(|_, cx| crate::notices::posted(cx));
    assert!(
        matches!(posted.as_slice(), [crate::notices::Notice::WaitingLaunch(launch)] if launch.kind == crate::notices::LaunchNotice::ReplacementStarted)
    );
    let words = posted[0].text();
    assert!(words.contains("“a”"), "{words}");
    assert!(
        words.contains("The new session started") && words.contains("may still be there"),
        "{words}"
    );
    test_support::click(cx, "notice-open-launcher-ReplacementStarted");
    assert_eq!(shown_refusal(cx).as_deref(), Some(kept));
    assert!(
        cx.update(|_, cx| crate::notices::posted(cx)).is_empty(),
        "the notice went"
    );
}

/// Leave Replace with showing the refusal for a busy source and return the plain Replace request's ID.
/// The two actions share the source's operation key, so answering that request can make the draft
/// eligible without changing a choice.
fn with_busy_source(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, u64) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    cx.update(|window, cx| {
        crate::session_list::replace::send(
            "a",
            farhelm_proto::DeleteGuard::Unconditional,
            crate::session_list::replace_yolo::Surface::Row,
            window.window_handle(),
            cx,
        )
    });
    let busy = replaces(&mut helm, cx);
    assert_eq!(busy.len(), 1, "the premise: a plain Replace of a is out");
    test_support::click(cx, "launcher-launch");
    assert!(replaces(&mut helm, cx).is_empty(), "nothing more was sent");
    assert!(any_open(cx), "the launcher stays");
    let said = name_of(cx, "launcher-refusal").unwrap_or_default();
    assert!(
        said.contains("Wait for the current action on this session to finish"),
        "{said}"
    );
    test_support::show_next_frame(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));
    (helm, cx, busy[0].id)
}

/// A press of Replace while its source is busy explains the refusal. Once the operation ends,
/// only a fresh press after the available button appears may send the request.
#[gpui::test]
fn replace_with_waits_while_its_source_is_busy(cx: &mut TestAppContext) {
    let (mut helm, cx, busy_id) = with_busy_source(cx);
    helm.reply(busy_id, 409, Some(json!("plain replace refused")));
    settle(cx);
    assert!(shown_refusal(cx).is_none());
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));
    cx.simulate_keystrokes("enter");
    assert!(replaces(&mut helm, cx).is_empty());
    keys(cx, "enter");
    assert_eq!(replaces(&mut helm, cx).len(), 1);
}

/// A click on a refused Replace cannot authorize deletion just because the source is free by the time
/// the click arrives. No template changed, so only the availability the user saw distinguishes the presses.
#[gpui::test]
fn replace_ignores_a_click_on_the_busy_source_before_redraw(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    assert!(replaces(&mut helm, cx).is_empty());

    // Use the operation store's hold so we can release the source and click in one update.
    // Settling a reply from the fake helm would give the launcher time to redraw its button.
    let key = OpKey::session("a");
    let operations = cx.update(|_, cx| {
        let operations = crate::session::current_operations(cx).unwrap();
        operations
            .update(cx, |store, cx| store.hold(&key, Work::Replace, cx))
            .unwrap();
        operations
    });
    settle(cx);
    assert_eq!(
        launch_help(cx).as_deref(),
        Some("Wait for the current action on this session to finish")
    );
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, "launcher-launch");
    cx.update(|window, cx| {
        operations.update(cx, |store, cx| store.release(&key, cx));
        assert!(operations.read(cx).in_flight(&key).is_none());
        test_support::click_before_redraw(at, window, cx);
    });
    assert!(replaces(&mut helm, cx).is_empty());
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));
    assert_eq!(pressed(&mut helm, cx).path, "/api/sessions/a/replace");
}

/// Enter on the already chosen chip repairs nothing. When a reply makes Replace available,
/// the chip must wait for presentation just like the footer, then launch on a fresh Enter.
#[gpui::test]
fn replace_on_the_selected_chip_waits_for_the_source_to_appear_ready(cx: &mut TestAppContext) {
    const CHIP: &str = "launcher-harness-Codex";
    let (mut helm, cx, busy_id) = with_busy_source(cx);
    tab_to_chip(cx, CHIP);
    test_support::show_next_frame(cx);
    let chip = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(CHIP))
        .expect("the Codex chip");
    assert!(chip.flags.focused);
    assert_eq!(chip.toggled, Some(gpui::Toggled::True));
    assert!(
        shown_refusal(cx)
            .unwrap()
            .contains("Wait for the current action on this session to finish")
    );

    // Let GPUI draw the newly available action, keeping the next-frame callbacks pending for Enter.
    helm.reply(busy_id, 409, Some(json!("plain replace refused")));
    settle(cx);
    assert!(shown_refusal(cx).is_none());
    assert_eq!(focused_id(cx).as_deref(), Some(CHIP));
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    cx.simulate_keystrokes("enter");
    assert!(replaces(&mut helm, cx).is_empty());

    assert_eq!(focused_id(cx).as_deref(), Some(CHIP));
    keys(cx, "enter");
    let sent = replaces(&mut helm, cx);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].body.as_ref().unwrap()["with"]["launch"]["harness"],
        "codex"
    );
}

/// Replace with deletes its source only through its launch button; anything else leaves the source alone (the old
/// `replace.spec.ts` case "cancelling a replace-with composer leaves the source untouched and creates nothing").
/// Specified: Replace with of a closed by Escape sends nothing, and a stays the open session.
#[gpui::test]
fn cancelling_replace_with_sends_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    keys(cx, "escape");
    assert!(!any_open(cx), "the premise: Escape closed it");
    assert!(replaces(&mut helm, cx).is_empty());
    assert_eq!(selected(cx).as_deref(), Some("a"));
}

// ---- A timeout, and a refusal before sending ---------------------------------------------------------------------------

/// A Replace with can succeed after the helm's deadline. Its source row shows the wait even while the launcher
/// is hidden, and reopening from the notice mustn't invite a second launch by saying "Not launched." The source
/// stays locked for editing through both, even though the launcher's own request has finished.
#[gpui::test]
fn a_timed_out_replace_with_settles_its_row_before_the_launcher_returns(cx: &mut TestAppContext) {
    use crate::session_list::replace::{ReplaceLock, lock_state};

    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    assert_eq!(cx.update(|_, cx| lock_state("a", cx)), None);
    let replace = pressed(&mut helm, cx);
    assert_eq!(
        cx.update(|_, cx| lock_state("a", cx)),
        Some(ReplaceLock::InFlight)
    );
    super::launch_tests::times_out_after_moving_on(
        &mut helm,
        cx,
        replace.id,
        "a",
        crate::operations::Work::Replace,
    );
    assert_eq!(
        cx.update(|_, cx| lock_state("a", cx)),
        Some(ReplaceLock::TimedOut)
    );
}

/// Whether a's row reports the refused Stop of the next test.
fn reports_the_stop(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| crate::session_list::outcome::current_line("a", cx))
        .is_some_and(|line| {
            line.work == crate::operations::Work::Stop && line.message.raw() == "stop refused here"
        })
}

/// A Replace with refused before anything is sent leaves the source's row as it was, an earlier Stop's report included
/// (nonblocking-launch.spec's "a locally refused Replace with preserves the source's earlier Stop report"). Why: a press
/// that sent nothing has no outcome of its own to put on the row. Specified: a's Stop, from its row menu, is refused
/// with "stop refused here"; then Replace with of a, given a wrapper prefix that does not parse, is pressed: nothing is
/// sent, the launcher says why, and a's line is still that Stop refusal.
#[gpui::test]
fn a_locally_refused_replace_with_keeps_the_sources_stop_report(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    replaces(&mut helm, cx);
    test_support::click(cx, "session-menu-a");
    test_support::click(cx, "session-menu-stop");
    // a's agent is working, so its Stop asks first; the answer is not what is under test.
    test_support::click(cx, "prompt-confirm");
    cx.run_until_parked();
    let mut stopped = false;
    for command in helm.commands() {
        if command.path == "/api/sessions/a/stop" {
            helm.reply(command.id, 409, Some(json!("stop refused here")));
            stopped = true;
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    settle(cx);
    assert!(stopped, "the premise: a's Stop was sent");
    assert!(
        reports_the_stop(cx),
        "the premise: a's row reports its Stop"
    );

    assert!(replace_with(cx, "a"));
    edit_draft(cx, |draft| draft.edit_wrapper("'unclosed".into()));
    test_support::click(cx, "launcher-launch");
    cx.run_until_parked();
    let launches: Vec<String> = helm
        .commands()
        .into_iter()
        .filter(|command| command.method == farhelm_helm_client::Method::Post)
        .map(|command| command.path)
        .filter(|path| {
            path == "/api/sessions"
                || path.ends_with("/replace")
                || path.ends_with("/resume")
                || path.contains("/environment")
        })
        .collect();
    assert_eq!(launches, Vec::<String>::new(), "nothing was sent");
    assert!(
        shown_refusal(cx).is_some_and(|refusal| refusal.contains("wrapper prefix")),
        "the launcher says why: {:?}",
        shown_refusal(cx)
    );
    assert!(reports_the_stop(cx), "a's row still reports its Stop");
}

// ---- The warning beside the answers ---------------------------------------------------------------------------------

/// An ended source with no way back to the conversation has no warning until its first tab opens.
fn list_exited(helm: &mut FakeHelm, cx: &mut VisualTestContext, tabs: usize) {
    let row = session("a")
        .host(9)
        .status(json!({"state": "exited", "exit_code": 0}))
        .restart_offer("not_captured")
        .tabs(tabs);
    helm.push(change(
        listing_meta(&["a", "b", "c", "d"], 5, false),
        &[row],
        &[],
    ));
    settle(cx);
}

/// Open either confirmation before a tab appears. Scroll to the answers so a warning
/// mistakenly left at the beginning of the question would be out of view.
fn question_without_tabs(helm: &mut FakeHelm, cx: &mut VisualTestContext, hook: bool) {
    assert!(replace_with(cx, "a"));
    list_exited(helm, cx, 0);
    assert!(replaces(helm, cx).is_empty());
    if hook {
        offer_grok_setup(helm, cx);
    } else {
        let refused = pressed(helm, cx);
        ask_about_yolo(helm, cx, refused.id);
    }
    tab_to_chip(cx, "prompt-confirm");
    keys(cx, "end");
    assert_eq!(name_of(cx, "launcher-source-warning"), None);
}

/// Replace with deletes the source just as plain Replace does. Even the guarded alternative must describe
/// a replacement so there's no suggestion the user will end up with both sessions.
#[gpui::test]
fn replace_with_names_the_replacement_in_every_yolo_answer(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let first = pressed(&mut helm, cx);
    super::yolo_tests::refuse_for_yolo(&mut helm, cx, first.id);
    super::yolo_tests::assert_yolo_answers(
        cx,
        "Replace",
        (
            "Replace as guarded instead",
            "Replace this session with a fresh one in guarded mode",
        ),
        (
            "Replace as YOLO anyway",
            "Replace this session with a fresh one in YOLO mode, where the agent acts without asking",
        ),
    );
}

/// Both questions authorize closing tabs. Even at minimum size, a newly opened tab
/// must be visible beside the answers without moving the user's focus.
#[test]
fn a_late_tab_stays_in_view_beside_the_replace_answers() {
    use super::view_tests::{paints_words_whole, with_real_text_system};
    for hook in [false, true] {
        with_real_text_system(|cx| {
            let (mut helm, cx) = window_with(cx, Some("a"));
            question_without_tabs(&mut helm, cx, hook);
            cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
            settle(cx);
            keys(cx, "end");
            let answers = |cx: &mut VisualTestContext| {
                assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
                assert!(paints_words_whole(cx, "prompt-cancel", "Cancel"));
                let answer = if hook {
                    "Set up and replace"
                } else {
                    "Replace as YOLO anyway"
                };
                assert!(paints_words_whole(cx, "prompt-confirm", answer), "{answer}");
            };
            answers(cx);
            if !hook {
                assert!(!paints_words_whole(cx, "yolo-consequence", "In YOLO mode"));
            }
            list_exited(&mut helm, cx, 1);
            // Even if the setup question fits, the warning must stay outside its scroller.
            assert!(
                test_support::bounds(cx, "launcher-source-warning").bottom()
                    <= test_support::bounds(cx, "launcher-notices").top()
            );
            assert!(paints_words_whole(
                cx,
                "launcher-source-warning",
                "1 terminal tab"
            ));
            answers(cx);
        });
    }
}

/// In a window too short for the pinned parts the whole card scrolls. A change brings
/// the warning into view once. Manual scrolling after that must stick.
#[test]
fn a_changed_replace_warning_reveals_the_footer_once() {
    use super::view_tests::{paints_words_whole, with_real_text_system};
    use gpui::{Modifiers, ScrollDelta, ScrollEvent, point, px, size};
    with_real_text_system(|cx| {
        let (mut helm, cx) = window_with(cx, Some("a"));
        question_without_tabs(&mut helm, cx, false);
        cx.simulate_resize(size(px(720.), px(210.)));
        settle(cx);
        let scroll_up = |cx: &mut VisualTestContext| {
            let card = test_support::bounds(cx, "launcher");
            cx.simulate_event(ScrollEvent {
                position: point(card.left() + px(4.), card.center().y),
                delta: ScrollDelta::Pixels(point(px(0.), px(1000.))),
                modifiers: Modifiers::none(),
                ..Default::default()
            });
            settle(cx);
            assert!(test_support::bounds(cx, "launcher-notices").top() > card.bottom());
        };
        scroll_up(cx);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        list_exited(&mut helm, cx, 1);
        assert!(paints_words_whole(
            cx,
            "launcher-source-warning",
            "1 terminal tab"
        ));
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        scroll_up(cx);
        assert!(!paints_words_whole(
            cx,
            "launcher-source-warning",
            "1 terminal tab"
        ));
    });
}

/// Applying a typed model dismisses the question and unpins its warning on mouse down.
/// Launch must stay under that same press until the release.
#[gpui::test]
fn applying_a_model_keeps_launch_still_over_a_pinned_warning(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    answer_catalog(&mut helm, cx, Some(super::view_tests::model_catalog()));
    let refused = pressed(&mut helm, cx);
    ask_about_yolo(&mut helm, cx, refused.id);
    click_in_body(cx, "launcher-model");
    assert!(test_support::focus_in(cx, "launcher-model"));
    cx.simulate_input("my-model");
    settle(cx);
    assert_running_warning(cx);
    assert!(name_of(cx, "prompt-confirm").is_some());
    let sent = pressed_across_a_frame(&mut helm, cx);
    assert_eq!(
        sent.body.unwrap()["with"]["launch"]["model"],
        json!("my-model")
    );
}

// ---- An open question keeps the failed run it was asked about -------------------------------------------------------

/// What the helm lists for source `a` in the failed-run tests, with no terminal tab unless it says otherwise.
#[derive(Clone, Copy, Debug)]
enum Source {
    /// The agent works.
    Running,
    /// The direct agent's run with this id byte failed, and its process may still run.
    Failed(u8),
    /// [`Source::Failed`] with the given number of open terminal tabs.
    FailedWithTabs(u8, usize),
}

/// A failed run's id as requests and listings spell it.
fn run_id(byte: u8) -> String {
    format!("{byte:02x}").repeat(16)
}

/// Make the helm list `a` as `source`, and check that the launcher's warning says so. The launcher must be open: the
/// tests below are about what a user looking at that warning agreed to.
fn list_source(helm: &mut FakeHelm, cx: &mut VisualTestContext, source: Source) {
    push_source(helm, cx, source);
    let warning = name_of(cx, "launcher-source-warning").expect("the source may still run");
    let (failed, tab) = match source {
        Source::Running => (false, false),
        Source::Failed(_) => (true, false),
        Source::FailedWithTabs(_, tabs) => (true, tabs != 0),
    };
    assert_eq!(
        warning.contains("agent failed and may still be running"),
        failed,
        "{source:?}: {warning}"
    );
    assert_eq!(
        warning.contains("terminal tab"),
        tab,
        "{source:?}: {warning}"
    );
}

/// [`list_source`] without looking at the launcher, for a listing that arrives while it is hidden. The warning cannot
/// tell one failed run from another, so check in the store that the listing arrived: without a newer run listed, an
/// answer that keeps the first one proves nothing.
fn push_source(helm: &mut FakeHelm, cx: &mut VisualTestContext, source: Source) {
    let a = session("a").host(9);
    let (row, run) = match source {
        // The kind `failed_direct` sets: a session keeps its agent across a restart.
        Source::Running => (a.agent_kind("antigravity-acp"), None),
        Source::Failed(byte) => (a.failed_direct(&run_id(byte)), Some(byte)),
        Source::FailedWithTabs(byte, tabs) => {
            (a.failed_direct(&run_id(byte)).tabs(tabs), Some(byte))
        }
    };
    let mut update = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[row], &[]);
    update.upsert[0].value["host_identity"] = json!("identity9");
    helm.push(update);
    settle(cx);
    let listed = cx.update(|_, cx| {
        crate::session::current_store(cx)
            .expect("the window has a store")
            .read(cx)
            .collections()
            .get::<SessionRow>("a")
            .expect("a is listed")
            .info
            .failed_run_guard()
    });
    assert_eq!(
        listed,
        run.map(|byte| FailedRun::Id([byte; 16])),
        "{source:?} is listed"
    );
}

/// Refuse Replace `id` because host9 asks before YOLO launches, which brings the launcher back with the question.
fn ask_about_yolo(helm: &mut FakeHelm, cx: &mut VisualTestContext, id: u64) {
    helm.reply_marked(
        id,
        409,
        vec![crate::operations::HelmMarker::YoloConfirmation],
        Some(json!("YOLO launches on host9 need --yolo")),
    );
    settle(cx);
    assert!(
        name_of(cx, "prompt-confirm").is_some(),
        "the premise: the launcher is back with its YOLO question"
    );
}

/// Launch Replace with while the source is listed as `submitted`, list each of `shown` while the YOLO question waits,
/// then give the one-time answer. Returns the body of the Replace that answer sent.
fn yolo_answer(cx: &mut TestAppContext, submitted: Source, shown: &[Source]) -> serde_json::Value {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    list_source(&mut helm, cx, submitted);
    let refused = pressed(&mut helm, cx);
    ask_about_yolo(&mut helm, cx, refused.id);
    for source in shown {
        list_source(&mut helm, cx, *source);
    }
    // The click presents the last listing first, so an answer that followed it would send its run.
    test_support::click(cx, "prompt-confirm");
    only_replace(&mut helm, cx)
}

/// Open the hook-setup question while the source is listed as `asked`, list each of `shown` while it waits, then
/// launch without setting anything up. Returns the body of the Replace that answer sent.
fn hook_answer(cx: &mut TestAppContext, asked: Source, shown: &[Source]) -> serde_json::Value {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    list_source(&mut helm, cx, asked);
    assert!(replaces(&mut helm, cx).is_empty());
    offer_grok_setup(&mut helm, cx);
    assert_eq!(
        name_of(cx, "prompt-alternative-1").as_deref(),
        Some("Replace without"),
        "the premise: the hook-setup question is open"
    );
    for source in shown {
        list_source(&mut helm, cx, *source);
    }
    test_support::click(cx, "prompt-alternative-1");
    only_replace(&mut helm, cx)
}

/// The body of the one Replace the answer just given sent.
fn only_replace(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> serde_json::Value {
    let [replace] = &replaces(helm, cx)[..] else {
        panic!("the answer sends one Replace");
    };
    replace.body.clone().expect("a Replace carries a body")
}

/// Check that `body` may stop exactly failed run `run`, and closes no tab.
fn assert_stops_only(body: &serde_json::Value, run: u8) {
    assert_eq!(body["failed_run"], json!(run_id(run)), "{body}");
    assert_eq!(body["refuse_if_tabs_open"], json!(true), "{body}");
}

/// Every failed direct agent gets the same warning words, so nothing beside an open YOLO question shows that the source
/// restarted and failed again. An answer that followed the listing would kill a run the user never knew about, while
/// plain Replace's question refuses it (R-2PHC8). Specified: a Replace refused over run 1 is retried for run 1 after
/// run 2 is listed.
#[gpui::test]
fn a_yolo_answer_keeps_the_failed_run_that_was_submitted(cx: &mut TestAppContext) {
    let body = yolo_answer(cx, Source::Failed(1), &[Source::Failed(2)]);
    assert_stops_only(&body, 1);
    assert_eq!(body["confirm_yolo"], json!(true));
}

/// A spell of work between two failures visibly changes the warning and back. That must not make the question forget
/// its run: the words the user ends up looking at are the ones they started with.
#[gpui::test]
fn a_yolo_answer_keeps_its_failed_run_across_a_restart(cx: &mut TestAppContext) {
    let body = yolo_answer(cx, Source::Failed(1), &[Source::Running, Source::Failed(2)]);
    assert_stops_only(&body, 1);
}

/// A Replace submitted while its source works names no failed run, so the question takes the first one it shows. After
/// that the next failure looks the same as the first, and is refused like any other newer run.
#[gpui::test]
fn a_yolo_answer_keeps_the_first_failed_run_its_question_showed(cx: &mut TestAppContext) {
    let body = yolo_answer(cx, Source::Running, &[Source::Failed(1), Source::Failed(2)]);
    assert_stops_only(&body, 1);
}

/// Only the failed run is held. A warning that visibly changed still decides the answer (R-6DWQA): once the source
/// works again and the launcher says so, the answer covers a working agent and names no failed run.
#[gpui::test]
fn a_yolo_answer_follows_a_failed_source_that_works_again(cx: &mut TestAppContext) {
    let body = yolo_answer(cx, Source::Failed(1), &[Source::Running]);
    assert!(body.get("failed_run").is_none(), "{body}");
    assert_eq!(body["refuse_if_tabs_open"], json!(true));
    assert_eq!(body["only_if_agent_ended"], json!(false));
}

/// The tabs in the warning stay live beside a held run. Specified: with a tab shown at the press and none at the
/// answer, the retry still names run 1 but no longer allows closing a tab.
#[gpui::test]
fn a_yolo_answer_holds_the_failed_run_but_not_its_tabs(cx: &mut TestAppContext) {
    let body = yolo_answer(cx, Source::FailedWithTabs(1, 1), &[Source::Failed(2)]);
    assert_stops_only(&body, 1);
}

/// Both counts authorize closing tabs. Only a change in the words can invalidate this press.
/// Keep the pointer over the answer through presentation so a miss cannot explain the result.
fn hold_across_tab_change(helm: &mut FakeHelm, cx: &mut VisualTestContext, answer: &'static str) {
    use gpui::{Modifiers, MouseButton};
    test_support::show_next_frame(cx);
    let warning = |cx: &mut VisualTestContext| name_of(cx, "launcher-source-warning").unwrap();
    assert!(warning(cx).starts_with("1 terminal tab is"));
    let at = test_support::center(cx, answer);
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    list_source(helm, cx, Source::FailedWithTabs(1, 2));
    test_support::show_next_frame(cx);
    assert!(warning(cx).starts_with("2 terminal tabs are"));
    assert_eq!(test_support::center(cx, answer), at);
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    assert!(replaces(helm, cx).is_empty());
    assert!(name_of(cx, answer).is_some());

    test_support::click(cx, answer);
    let body = only_replace(helm, cx);
    assert_eq!(body["failed_run"], json!(run_id(1)));
    assert!(body.get("refuse_if_tabs_open").is_none(), "{body}");
}

/// A YOLO retry deletes the original. A changed tab count requires a fresh answer even for the same failed run.
#[gpui::test]
fn a_yolo_answer_held_across_a_tab_count_change_does_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    list_source(&mut helm, cx, Source::FailedWithTabs(1, 1));
    let refused = pressed(&mut helm, cx);
    ask_about_yolo(&mut helm, cx, refused.id);
    hold_across_tab_change(&mut helm, cx, "prompt-confirm");
}

/// Replace without bypasses the setup write but still deletes the original. It too needs a fresh answer.
#[gpui::test]
fn a_hook_answer_held_across_a_tab_count_change_does_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    list_source(&mut helm, cx, Source::FailedWithTabs(1, 1));
    assert!(replaces(&mut helm, cx).is_empty());
    offer_grok_setup(&mut helm, cx);
    hold_across_tab_change(&mut helm, cx, "prompt-alternative-1");
}

/// Push host 9, which `a` runs on, as another installation of Farhelm, connected as before.
pub(super) fn reinstall_the_sources_host(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let mut hosts = super::view_tests::fixture_hosts(&[0, 8]);
    let host = &mut hosts.entries[1].value;
    assert_eq!(host["id"], json!(9), "the premise: the source's host");
    host["identity"] = json!("replacement-installation");
    host["state"]["identity"] = host["identity"].clone();
    host["incarnation"] = json!(host["incarnation"].as_u64().unwrap() + 1);
    helm.push(farhelm_proto::ui_channel::CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: Vec::new(),
    });
    settle(cx);
}

/// A question from an old host installation becomes a refusal before the form starts waiting.
/// Calling it a question would invite the user to give consent that no longer applies.
#[gpui::test]
fn a_stale_yolo_marker_posts_a_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let request = pressed(&mut helm, cx);
    keys(cx, "x");
    reinstall_the_sources_host(&mut helm, cx);
    super::yolo_tests::refuse_for_yolo(&mut helm, cx, request.id);
    assert_eq!(
        test_support::notice_words(cx).as_deref(),
        Some("Couldn't replace “a”.")
    );
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert!(shown_refusal(cx).is_some());
    assert_eq!(name_of(cx, "prompt-confirm"), None);
}

/// Advice to press a button that is not on screen sends the user looking for it. In Replace with the main button reads
/// "Replace" (R-V600X). Specified: when the host turns out to be another installation under the open question, the
/// permanent answer writes nothing and the reason asks for another press of Replace.
#[gpui::test]
fn a_yolo_answer_for_another_installation_names_the_replace_button(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let refused = pressed(&mut helm, cx);
    ask_about_yolo(&mut helm, cx, refused.id);
    reinstall_the_sources_host(&mut helm, cx);
    test_support::click(cx, "prompt-alternative-1");
    settle(cx);
    assert!(
        helm.commands()
            .iter()
            .all(|sent| sent.path != "/api/hosts/9/yolo-without-asking"),
        "nothing was written"
    );
    assert_eq!(
        name_of(cx, "launcher-refusal").as_deref(),
        Some(
            "Not launched. Couldn't verify that this is still the same host. Press Replace again to confirm."
        )
    );
}

/// The source can fail again while the request is out and the launcher hidden, before there is a question to watch the
/// listing. The run therefore comes from the refused request. The permanent answer is used here because it also checks,
/// before and after it writes the host setting, that the launcher would still send what it showed. A held run that
/// differs from the listed one must not read as a changed launch.
#[gpui::test]
fn a_permanent_yolo_answer_keeps_the_failed_run_its_request_named(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    list_source(&mut helm, cx, Source::Failed(1));
    let refused = pressed(&mut helm, cx);
    push_source(&mut helm, cx, Source::Failed(2));
    ask_about_yolo(&mut helm, cx, refused.id);
    assert!(replaces(&mut helm, cx).is_empty());

    test_support::click(cx, "prompt-alternative-1");
    cx.run_until_parked();
    let [write] = &helm.commands()[..] else {
        panic!("expected only the host setting before the retry");
    };
    assert_eq!(write.path, "/api/hosts/9/yolo-without-asking");
    push_source(&mut helm, cx, Source::Failed(3));
    helm.reply(write.id, 200, Some(json!({})));
    assert_stops_only(&only_replace(&mut helm, cx), 1);
}

/// Hook setup asks its question before anything is sent, so it holds the run listed when it opened. Its answers launch
/// the Replace too, under the same unchanging words (R-2PHC8).
#[gpui::test]
fn a_hook_setup_answer_keeps_the_failed_run_its_question_opened_on(cx: &mut TestAppContext) {
    let body = hook_answer(cx, Source::Failed(1), &[Source::Failed(2)]);
    assert_stops_only(&body, 1);
}

/// Picking an agent asks nothing yet: the question comes only once the settings read says setup is off. Specified: run 1
/// is listed at the pick, run 2 when the read answers and the question opens, and run 3 while it waits. The answer is
/// for run 2, the one the question opened on.
#[gpui::test]
fn a_hook_setup_question_holds_no_failed_run_before_it_opens(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    list_source(&mut helm, cx, Source::Failed(1));
    assert!(replaces(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    settle(cx);
    let [read] = &helm.commands()[..] else {
        panic!("expected one hook setup read");
    };
    list_source(&mut helm, cx, Source::Failed(2));
    assert_eq!(
        name_of(cx, "prompt-alternative-1"),
        None,
        "the premise: nothing is asked while the read is out"
    );
    helm.reply(read.id, 200, Some(json!({"enabled": false})));
    settle(cx);
    list_source(&mut helm, cx, Source::Failed(3));
    test_support::click(cx, "prompt-alternative-1");
    assert_stops_only(&only_replace(&mut helm, cx), 2);
}

/// As for YOLO, a spell of work between two failures does not release the held run.
#[gpui::test]
fn a_hook_setup_answer_keeps_its_failed_run_across_a_restart(cx: &mut TestAppContext) {
    let body = hook_answer(cx, Source::Failed(1), &[Source::Running, Source::Failed(2)]);
    assert_stops_only(&body, 1);
}

/// A question opened on a working source holds the first failure it shows.
#[gpui::test]
fn a_hook_setup_answer_keeps_the_first_failed_run_its_question_showed(cx: &mut TestAppContext) {
    let body = hook_answer(cx, Source::Running, &[Source::Failed(1), Source::Failed(2)]);
    assert_stops_only(&body, 1);
}

/// The hook-setup question keeps following a warning that visibly changed (R-6DWQA).
#[gpui::test]
fn a_hook_setup_answer_follows_a_failed_source_that_works_again(cx: &mut TestAppContext) {
    let body = hook_answer(cx, Source::Failed(1), &[Source::Running]);
    assert!(body.get("failed_run").is_none(), "{body}");
    assert_eq!(body["refuse_if_tabs_open"], json!(true));
    assert_eq!(body["only_if_agent_ended"], json!(false));
}

/// The open launcher itself follows the source until Launch is pressed, a newer failed run included, although the
/// warning reads the same: the accepted gap in R-2PHC8. This pins where the held run starts. The same launcher that
/// sends run 2 here refuses to move past it once a question is open.
#[gpui::test]
fn replace_with_follows_a_newer_failed_run_until_it_is_submitted(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    list_source(&mut helm, cx, Source::Failed(1));
    list_source(&mut helm, cx, Source::Failed(2));
    let body = pressed(&mut helm, cx).body.expect("a body");
    assert_stops_only(&body, 2);
}

/// Pressing Launch beside an open YOLO question asks again from what the launcher shows now, so it is a new submission
/// under the accepted gap in R-2PHC8 and not an answer. Specified: with run 1 held by the question and run 2 listed, the
/// new request names run 2 and claims no YOLO confirmation.
#[gpui::test]
fn launch_beside_a_yolo_question_submits_for_the_listed_failed_run(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    list_source(&mut helm, cx, Source::Failed(1));
    let refused = pressed(&mut helm, cx);
    ask_about_yolo(&mut helm, cx, refused.id);
    list_source(&mut helm, cx, Source::Failed(2));
    let body = pressed(&mut helm, cx).body.expect("a body");
    assert_stops_only(&body, 2);
    assert_eq!(body["confirm_yolo"], json!(false), "{body}");
}

// ---- Forms waiting for the user --------------------------------------------------------------------------------------

/// The refusal the helm gives in these tests, naming the session so that two waiting forms can be told apart.
fn refusal_of(key: &str) -> String {
    format!("Not launched. {key} was refused")
}

/// Open Replace with of `key`, name the replacement "`key` kept", launch it, move on, and have the helm refuse it: its
/// form then waits for the user behind the notice.
fn refused_replace_with(helm: &mut FakeHelm, cx: &mut VisualTestContext, key: &str) {
    assert!(replace_with(cx, key));
    edit_draft(cx, |draft| draft.edit_name(format!("{key} kept")));
    let replace = pressed(helm, cx);
    assert_eq!(replace.path, format!("/api/sessions/{key}/replace"));
    keys(cx, "x");
    helm.reply(replace.id, 409, Some(json!(format!("{key} was refused"))));
    settle(cx);
    assert!(
        !any_open(cx) && notice_posted(cx),
        "the premise: {key}'s refused form waits behind the notice"
    );
}

/// Check that the open launcher is `key`'s waiting form: its own source, its edited name and its own refusal. Then
/// close it.
fn assert_waiting_form(cx: &mut VisualTestContext, key: &str) {
    let draft = draft(cx);
    assert_eq!(draft.mode, Mode::ReplaceWith { source: key.into() });
    assert_eq!(draft.name.value(), &format!("{key} kept"));
    assert_eq!(shown_refusal(cx), Some(refusal_of(key)));
    keys(cx, "escape");
    assert!(!any_open(cx), "Escape closed {key}'s form");
}

/// Whether the notice offering a refused launch is showing.
fn notice_posted(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| crate::notices::waiting_launch(cx).is_some())
}

/// Launching Replace with deletes the session its form was opened for, even if the new Name has changed. So
/// "Replace with…" on e must never open the form left waiting for a, or the user who fills it in for e loses a
/// (R-G2CDR). Specified: with a's refused form waiting, Replace with of e opens a fresh form for e and the notice stays;
/// after Escape, Replace with of a brings back a's form with its edited name and refusal, and the notice goes.
#[gpui::test]
fn replace_with_never_opens_another_sessions_waiting_form(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    refused_replace_with(&mut helm, cx, "a");

    assert!(replace_with(cx, "e"));
    let fresh = draft(cx);
    assert_eq!(fresh.mode, Mode::ReplaceWith { source: "e".into() });
    assert_eq!(fresh.name.value(), "fix login");
    assert_eq!(shown_refusal(cx), None);
    keys(cx, "escape");
    assert!(notice_posted(cx), "a's form still waits");

    assert!(replace_with(cx, "a"));
    assert!(!notice_posted(cx), "nothing waits behind the notice now");
    assert_waiting_form(cx, "a");
}

/// Two refused forms share one notice, so opening one must not take away the way to the other. Specified: with a's form
/// refused first and e's after it, Replace with of a brings back a's and leaves the notice up, and Open launcher then
/// brings back e's and takes the notice down.
#[gpui::test]
fn two_refused_forms_can_both_be_reached(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    refused_replace_with(&mut helm, cx, "a");
    refused_replace_with(&mut helm, cx, "e");
    assert!(replace_with(cx, "a"));
    assert!(notice_posted(cx), "e's form still waits");
    assert_waiting_form(cx, "a");
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert!(!notice_posted(cx));
    assert_waiting_form(cx, "e");
}

const OPEN_NOTICE: &str = "notice-open-launcher-LaunchNotStarted";

/// Press on a's notice while e's replacement is out. The press itself moves the user on,
/// so e's refusal takes over that same banner. Leave the button down across presentation.
fn hold_across_refusal<'a>(
    cx: &'a mut TestAppContext,
    button: &'static str,
) -> (
    FakeHelm,
    &'a mut VisualTestContext,
    std::rc::Rc<crate::notices::WaitingLaunch>,
) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    refused_replace_with(&mut helm, cx, "a");
    assert!(replace_with(cx, "e"));
    edit_draft(cx, |draft| draft.edit_name("e kept".into()));
    let replace = pressed(&mut helm, cx);
    assert_eq!(replace.path, "/api/sessions/e/replace");
    test_support::show_next_frame(cx);
    let first = cx.update(|_, cx| crate::notices::waiting_launch(cx).unwrap());
    assert_eq!(first.name.as_ref().unwrap().raw(), "a");
    let at = test_support::center(cx, button);
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    helm.reply(replace.id, 409, Some(json!("e was refused")));
    test_support::show_next_frame(cx);
    assert!(!any_open(cx));
    let second = cx.update(|_, cx| crate::notices::waiting_launch(cx).unwrap());
    assert_ne!(first.form, second.form);
    assert_eq!(second.name.as_ref().unwrap().raw(), "fix login");
    assert_eq!(
        name_of(cx, "notice-more-LaunchNotStarted").as_deref(),
        Some("(+1 more waiting)")
    );
    (helm, cx, first)
}

/// The count can move a button. Finish over its new position so a miss can't explain a no-op.
fn release_notice(cx: &mut VisualTestContext, button: &'static str) {
    let at = test_support::center(cx, button);
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
}

/// A click on a's notice must reopen a even if e takes over before release. Only a fresh
/// click may open e's replacement, which would delete a different session.
#[gpui::test]
fn open_launcher_keeps_the_form_shown_at_mouse_down(cx: &mut TestAppContext) {
    let (_helm, cx, _) = hold_across_refusal(cx, OPEN_NOTICE);
    release_notice(cx, OPEN_NOTICE);
    assert_waiting_form(cx, "a");
    test_support::click(cx, OPEN_NOTICE);
    assert_waiting_form(cx, "e");
}

/// Dismissing a's report cannot hide e's new failure. Both drafts must remain reachable.
#[gpui::test]
fn dismiss_leaves_a_newer_launch_notice_up(cx: &mut TestAppContext) {
    const DISMISS: &str = "notice-dismiss-LaunchNotStarted";
    let (_helm, cx, _) = hold_across_refusal(cx, DISMISS);
    release_notice(cx, DISMISS);
    assert!(notice_posted(cx));
    test_support::click(cx, OPEN_NOTICE);
    assert_waiting_form(cx, "e");
    assert!(replace_with(cx, "a"));
    assert_waiting_form(cx, "a");
}

/// After two changes the press is too old even if the original form is on offer again.
/// Repost it directly so both forms still wait and no intervening click ends the gesture.
#[gpui::test]
fn open_launcher_ignores_a_press_across_two_changes(cx: &mut TestAppContext) {
    let (_helm, cx, first) = hold_across_refusal(cx, OPEN_NOTICE);
    cx.update(|_, cx| crate::notices::post(crate::notices::Notice::WaitingLaunch(first), cx));
    test_support::show_next_frame(cx);
    assert_eq!(name_of(cx, "notice-more-LaunchNotStarted"), None);
    release_notice(cx, OPEN_NOTICE);
    assert!(!any_open(cx));
    test_support::click(cx, OPEN_NOTICE);
    assert_waiting_form(cx, "a");
}

/// Open launcher goes through the waiting forms newest first, since the newest is the one the user was last told about.
/// Specified: with a's form refused first and e's after it, the first press opens e's, the second a's, and the notice
/// goes with the last. Its words follow the next form in place, without announcing the count.
#[gpui::test]
fn open_launcher_takes_the_newest_waiting_form_first(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    // Neither agent nor folder distinguishes these forms.
    let other = session("e")
        .host(9)
        .title("fix login")
        .cwd("/home/user/src/a");
    let mut push = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[other], &[]);
    push.upsert[0].value["host_identity"] = json!("identity9");
    helm.push(push);
    settle(cx);
    let sequence = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| crate::notices::posted_with_sequence(cx)[0].0)
    };
    refused_replace_with(&mut helm, cx, "a");
    let first = sequence(cx);
    refused_replace_with(&mut helm, cx, "e");
    let second = sequence(cx);
    assert_ne!(first, second, "the second form is a new report");
    let id = format!("notice-words-{second}");
    assert_eq!(
        test_support::announced(cx, &id),
        Some((
            "Couldn't replace “fix login”.".into(),
            gpui::accesskit::Live::Polite
        ))
    );
    assert_eq!(
        name_of(cx, "notice-more-LaunchNotStarted").as_deref(),
        Some("(+1 more waiting)")
    );
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert_eq!(
        name_of(cx, "launcher").as_deref(),
        Some("Replace session · fix login")
    );
    assert_waiting_form(cx, "e");
    assert_eq!(sequence(cx), second);
    assert_eq!(
        test_support::announced(cx, &id),
        Some((
            "Couldn't replace “a”.".into(),
            gpui::accesskit::Live::Polite
        ))
    );
    assert_eq!(name_of(cx, "notice-more-LaunchNotStarted"), None);
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert_eq!(
        name_of(cx, "launcher").as_deref(),
        Some("Replace session · a")
    );
    assert!(!notice_posted(cx));
    assert_waiting_form(cx, "a");
}

/// The kinds of the window's launch notices, in order. Any other notice breaks the callers' premise.
fn kinds(cx: &mut VisualTestContext) -> Vec<crate::notices::LaunchNotice> {
    cx.update(|_, cx| {
        crate::notices::posted(cx)
            .into_iter()
            .map(|notice| {
                let crate::notices::Notice::WaitingLaunch(launch) = notice else {
                    panic!("unexpected notice: {notice:?}")
                };
                launch.kind
            })
            .collect()
    })
}

/// A refused launch and one that may still start have different notices, so two can be up together, each with its own
/// Open launcher. Each order below guards something else: the second button must work beside the first, and the first
/// must open the older form, which is not the newest one waiting. Specified: with a's Replace refused and e's timed out
/// after it, both notices show. The second one's button opens e's form and leaves a's notice up. With e's timed out
/// once more, the first one's button opens a's form and leaves e's notice up.
#[gpui::test]
fn two_kinds_of_launch_notice_each_open_their_own_form(cx: &mut TestAppContext) {
    use crate::notices::LaunchNotice::{MayStillStart, NotStarted};
    let (mut helm, cx) = window_with(cx, Some("a"));
    let time_out_e = |cx: &mut VisualTestContext, helm: &mut FakeHelm| {
        assert!(replace_with(cx, "e"));
        let replace = pressed(helm, cx);
        keys(cx, "x");
        helm.reply(replace.id, 504, Some(json!("e timed out")));
        settle(cx);
        assert_eq!(
            kinds(cx),
            [NotStarted, MayStillStart],
            "the premise: both notices are up"
        );
    };
    refused_replace_with(&mut helm, cx, "a");
    time_out_e(cx, &mut helm);
    test_support::click(cx, "notice-open-launcher-LaunchMayStillStart");
    assert_eq!(draft(cx).mode, Mode::ReplaceWith { source: "e".into() });
    assert_eq!(shown_refusal(cx).as_deref(), Some("e timed out"));
    keys(cx, "escape");
    assert_eq!(kinds(cx), [NotStarted], "a's form still waits");

    time_out_e(cx, &mut helm);
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert_waiting_form(cx, "a");
    assert_eq!(kinds(cx), [MayStillStart], "e's form still waits");
}

/// Both replies are 504s. Only the launch still waiting can report a late failure. Open its older draft first
/// to catch a button that opens the newest draft regardless of notice (R-G2CDR).
#[gpui::test]
fn only_the_launch_still_waiting_points_to_notifications(cx: &mut TestAppContext) {
    use crate::notices::LaunchNotice::{MayStillStart, StillWaiting};
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let a = pressed(&mut helm, cx);
    keys(cx, "x");
    super::launch_tests::reply_at_bound(&mut helm, a.id);
    settle(cx);

    assert!(replace_with(cx, "e"));
    let e = pressed(&mut helm, cx);
    keys(cx, "x");
    helm.reply(e.id, 504, Some(json!("Lost the answer for e.")));
    settle(cx);
    assert_eq!(kinds(cx), [StillWaiting, MayStillStart]);
    let words = cx.update(|_, cx| crate::notices::posted(cx));
    assert!(words[0].text().contains("Notifications"), "{words:?}");
    assert!(!words[1].text().contains("Notifications"), "{words:?}");

    test_support::click(cx, "notice-open-launcher-LaunchStillWaiting");
    assert_eq!(draft(cx).mode, Mode::ReplaceWith { source: "a".into() });
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(super::launch_tests::TIMED_OUT)
    );
    keys(cx, "escape");
    assert_eq!(kinds(cx), [MayStillStart]);
    test_support::click(cx, "notice-open-launcher-LaunchMayStillStart");
    assert_eq!(draft(cx).mode, Mode::ReplaceWith { source: "e".into() });
    assert_eq!(shown_refusal(cx).as_deref(), Some("Lost the answer for e."));
    assert!(kinds(cx).is_empty());
}

/// Dismissing the notice says "not now", not "throw my draft away" (R-G2CDR). It must not leave New or quick launches
/// waiting for a form they cannot bring back either, since nothing on screen would say why (R-BSNBS). Specified: with
/// a's and e's refused forms waiting, renaming a and opening e leave the notice dismissed. A quick launch is still
/// available, New opens a fresh form, and Replace with of a brings back a's.
#[gpui::test]
fn a_dismissed_replace_with_form_stays_and_blocks_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    refused_replace_with(&mut helm, cx, "a");
    refused_replace_with(&mut helm, cx, "e");
    test_support::click(cx, "notice-dismiss-LaunchNotStarted");
    assert!(!notice_posted(cx), "the premise: dismissed");
    let mut push = change(
        listing_meta(&["a", "b", "c", "d"], 5, false),
        &[session("a").host(9).tabs(1).title("renamed")],
        &[],
    );
    push.upsert[0].value["host_identity"] = json!("identity9");
    helm.push(push);
    settle(cx);
    assert!(!notice_posted(cx), "the rename respected Dismiss");
    assert!(replace_with(cx, "e"));
    assert_waiting_form(cx, "e");
    assert!(!notice_posted(cx), "opening e left a's notice dismissed");
    assert!(!cx.update(super::entry::bring_back_waiting_new));
    assert!(cx.update(|_, cx| quick_launch_available(cx)));
    assert!(cx.update(open_new));
    settle(cx);
    assert_eq!((draft(cx).mode, shown_refusal(cx)), (Mode::New, None));
    keys(cx, "escape");
    assert!(replace_with(cx, "a"));
    assert_waiting_form(cx, "a");
}

/// One launch is out at a time (R-S5F31). A waiting form opened from its notice meanwhile must not take that launch's
/// place, or its refusal would come back to nothing and its draft would be lost. Specified: with a's form waiting and
/// e's Replace out, Open launcher brings back a's form; Launch names the pending launch as its reason, on hover and
/// after a press, and sends nothing; once e's Replace is refused, a's Launch is available again, and after Escape e's
/// form comes back through the notice.
#[gpui::test]
fn a_waiting_form_cannot_launch_over_a_busy_one(cx: &mut TestAppContext) {
    const PENDING: &str = "Wait for the pending launch to finish";
    let (mut helm, cx) = window_with(cx, Some("a"));
    refused_replace_with(&mut helm, cx, "a");
    assert!(replace_with(cx, "e"));
    edit_draft(cx, |draft| draft.edit_name("e kept".into()));
    let busy = pressed(&mut helm, cx);

    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    settle(cx);
    assert_eq!(draft(cx).mode, Mode::ReplaceWith { source: "a".into() });
    assert_eq!(launch_help(cx).as_deref(), Some(PENDING));
    test_support::click(cx, "launcher-launch");
    let queued = helm.commands();
    assert!(
        queued
            .iter()
            .all(|command| !command.path.ends_with("/replace")),
        "no Replace was sent, saw {queued:?}"
    );
    assert_eq!(
        shown_refusal(cx),
        Some(format!("Not launched. {PENDING}")),
        "and the press says why"
    );

    helm.reply(busy.id, 409, Some(json!("e was refused")));
    for read in &queued {
        answer_read(&mut helm, read);
    }
    settle(cx);
    assert_eq!(
        draft(cx).mode,
        Mode::ReplaceWith { source: "a".into() },
        "e's refusal opened nothing over a's form"
    );
    cx.simulate_mouse_move(
        gpui::point(gpui::px(0.), gpui::px(0.)),
        None,
        gpui::Modifiers::none(),
    );
    assert_eq!(
        launch_help(cx).as_deref(),
        Some(
            crate::session_list::menu_tests::with_cleanup_warning(
                "Start this session, then delete the old one and its state"
            )
            .as_str()
        ),
        "a's Launch is available again"
    );
    keys(cx, "escape");
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert_waiting_form(cx, "e");
}

/// Until launchers could wait for the user one per form, no form was open while a launch was out, so the template
/// shortcut had nothing to change then. A waiting form opened meanwhile is an ordinary open launcher and takes it
/// (R-Y78T9), but must still not launch (R-S5F31). Specified: with a's Replace with form waiting and the create of a's
/// Clone out, Open launcher brings back a's form; the chord of a Bash template turns its harness from Codex to Bash and
/// keeps its name; Launch still names the pending launch, and a press on it sends nothing.
#[gpui::test]
fn the_template_chord_changes_a_waiting_form_while_a_launch_is_out(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with_marked_template(
        cx,
        session("a").unmanaged().not_launched_as_checkout(),
        TemplateFields {
            agent: Some(LaunchHarness::Bash),
            ..Default::default()
        },
    );
    refused_replace_with(&mut helm, cx, "a");
    assert!(cx.update(|window, cx| open_clone("a", window, cx)));
    settle(cx);
    // A command launches without a model, which the empty catalog that `press` answers with would refuse. And a is a
    // plain folder above, since the Clone of a managed checkout waits for the preview of its folder first.
    edit_draft(cx, |draft| {
        draft.choose_tab(Tab::Command);
        draft.edit_command("true".into());
        draft.choose_command_yolo(false);
    });
    super::launch_tests::press(&mut helm, cx, "/api/sessions");

    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    settle(cx);
    assert_eq!(draft(cx).agent.harness, Some(LaunchHarness::Codex));
    keys(cx, crate::actions::QUICK_LAUNCH_CHORD);
    settle(cx);
    let changed = draft(cx);
    assert_eq!(changed.mode, Mode::ReplaceWith { source: "a".into() });
    assert_eq!(changed.agent.harness, Some(LaunchHarness::Bash));
    assert_eq!(changed.name.value(), "a kept");

    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Wait for the pending launch to finish")
    );
    let queued = helm.commands();
    assert!(
        queued
            .iter()
            .all(|command| command.path != "/api/sessions" && !command.path.ends_with("/replace")),
        "nothing was launched, saw {queued:?}"
    );
}

/// Leave a's YOLO question behind its notice. Only a launch for a different action or session can start now.
fn waiting_yolo(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    let asked = pressed(&mut helm, cx);
    keys(cx, "x");
    super::yolo_tests::refuse_for_yolo(&mut helm, cx, asked.id);
    assert!(notice_posted(cx), "the premise: a's question waits");
    (helm, cx)
}

/// Open a's waiting question while e's Replace is out. Leave e's reply to the test so it can check that
/// a's confirmation is still there and that e's refusal has somewhere to go.
fn yolo_beside_replace(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, u64) {
    let (mut helm, cx) = waiting_yolo(cx);
    assert!(replace_with(cx, "e"));
    edit_draft(cx, |draft| draft.edit_name("e kept".into()));
    let busy = pressed(&mut helm, cx);

    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    settle(cx);
    assert_eq!(
        name_of(cx, "prompt").as_deref(),
        Some("Confirm YOLO launch")
    );
    assert!(cx.update(|_, cx| super::launch::busy(cx)));
    (helm, cx, busy.id)
}

/// The permanent answer changes a host setting even before it launches. All three answers must wait, while
/// Cancel still dismisses just the question and leaves both drafts reachable (R-G2CDR).
#[gpui::test]
fn a_waiting_forms_yolo_answer_does_not_launch_over_a_busy_one(cx: &mut TestAppContext) {
    let (mut helm, cx, busy) = yolo_beside_replace(cx);
    for (id, label) in [
        ("prompt-confirm", "Replace as YOLO anyway"),
        ("prompt-alternative-0", "Replace as guarded instead"),
        (
            "prompt-alternative-1",
            "Replace, and don't ask again on this host",
        ),
    ] {
        super::pending_tests::check_waiting_answer(cx, id, label);
    }
    assert!(shown_refusal(cx).is_none());
    test_support::click(cx, "prompt-cancel");
    assert!(name_of(cx, "prompt").is_none());
    assert!(any_open(cx));
    let queued = helm.commands();
    assert!(
        queued
            .iter()
            .all(|command| !command.path.ends_with("/replace")
                && !command.path.ends_with("/yolo-without-asking")),
        "{queued:?}"
    );
    helm.reply(busy, 409, Some(json!("e was refused")));
    for read in &queued {
        answer_read(&mut helm, read);
    }
    settle(cx);
    keys(cx, "escape");
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert_waiting_form(cx, "e");
}

/// Replace normally submits anew beside YOLO. Until the other launch ends it must instead explain the
/// refusal above the open question. Enter in a field supersedes a shortcut refusal just like Launch,
/// and an edit invalidates consent.
#[gpui::test]
fn enter_keeps_the_waiting_yolo_question_until_an_edit(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = yolo_beside_replace(cx);
    keys(cx, crate::actions::QUICK_LAUNCH_CHORD);
    assert_eq!(
        name_of(cx, "launcher-note").as_deref(),
        Some("No template is marked ⚡ for quick launch")
    );
    click_in_body(cx, "launcher-name");
    assert!(super::view_tests::shown_name_focus_and_selection(cx).0);
    keys(cx, "enter");
    assert!(name_of(cx, "launcher-note").is_none());
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Wait for the pending launch to finish")
    );
    assert!(name_of(cx, "prompt-confirm").is_some());
    assert!(super::view_tests::shown_name_focus_and_selection(cx).0);
    cx.simulate_input("x");
    settle(cx);
    assert!(draft(cx).name.value().contains('x'));
    assert!(name_of(cx, "prompt-confirm").is_none());
    assert!(shown_refusal(cx).is_none());
    assert!(
        helm.commands()
            .iter()
            .all(|command| !command.path.ends_with("/replace"))
    );
}

/// A hidden quick launch can give up without a single create or operation-store change. The waiting form
/// must release its answers and clear its alert even then, without sending the refused press as a retry
/// or taking a new answer before the user can see that it is enabled.
#[gpui::test]
fn a_hidden_preparation_ending_releases_the_yolo_question(cx: &mut TestAppContext) {
    let (mut helm, cx) = waiting_yolo(cx);
    cx.update(|window, cx| {
        assert!(super::view::prepare_unseen(
            super::launch_tests::command_draft(),
            crate::focus::Mark::take(cx),
            |_, _, _| super::view::Prepared::Show {
                note: super::view::Note::Banner(
                    crate::host_text::HostSentence::new("incomplete").text("Choose a host")
                ),
                notice: None,
            },
            window,
            cx,
        ));
    });
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert!(name_of(cx, "prompt-confirm").is_some());
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Wait for the pending launch to finish")
    );
    assert!(
        test_support::frame(cx)
            .iter()
            .any(|node| { node.element_id.as_deref() == Some("prompt-confirm") && node.disabled })
    );
    test_support::show_next_frame(cx);
    assert!(replaces(&mut helm, cx).is_empty());
    assert!(!cx.update(|_, cx| super::launch::busy(cx)));
    assert!(shown_refusal(cx).is_none());
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Replace as YOLO anyway")
    );
    // The new frame has been drawn but not presented. The click helper would present it first.
    let at = test_support::center(cx, "prompt-confirm");
    cx.simulate_click(at, gpui::Modifiers::none());
    assert!(replaces(&mut helm, cx).is_empty());
    test_support::click(cx, "prompt-confirm");
    assert_eq!(only_replace(&mut helm, cx)["confirm_yolo"], true);
}

/// Drafts end at a reset of the connection (R-J76YW), however many wait. A form that outlived one would launch from what
/// the old connection knew. Specified: with a's and e's refused forms waiting, a reset withdraws their notice, and
/// Replace with of a then opens a fresh form.
#[gpui::test]
fn a_reset_drops_every_waiting_form(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    refused_replace_with(&mut helm, cx, "a");
    refused_replace_with(&mut helm, cx, "e");
    assert_eq!(
        test_support::notice_words(cx).as_deref(),
        Some("Couldn't replace “fix login”.")
    );
    helm.break_channel();
    helm.connect(vec![listing(&["a"], &[session("a").host(9)])]);
    settle(cx);
    assert!(!notice_posted(cx));
    assert!(replace_with(cx, "a"));
    assert_eq!(draft(cx).name.value(), "a");
    assert_eq!(shown_refusal(cx), None);
}

/// Keep the same host, session and status. An answer must still distinguish the two agents.
fn replace_running_source(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let row = session("a")
        .host(9)
        .agent_kind("antigravity-acp")
        .agent_instance("second");
    let mut update = change(listing_meta(&["a", "b", "c", "d"], 5, false), &[row], &[]);
    update.upsert[0].value["host_identity"] = json!("identity9");
    helm.push(update);
    settle(cx);
}

/// A press can straddle a replacement that leaves the form and the
/// consequences unchanged. Show the change before accepting a new press.
#[gpui::test]
fn replace_with_ignores_a_click_held_across_agents(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    list_source(&mut helm, cx, Source::Running);
    let body = replace_after_held_click(&mut helm, cx, |helm, cx| {
        replace_running_source(helm, cx);
        assert!(
            name_of(cx, "launcher-source-warning")
                .unwrap()
                .contains("main program was replaced")
        );
    });
    assert_eq!(body["expected_agent_instance"], "second");
}

/// Once the form shows the replacement, another press must explain what's blocking
/// the launch now. Reviewing the new agent again won't settle a pending host change.
#[gpui::test]
fn replace_with_explains_a_refusal_after_the_agent_changes(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(replace_with(cx, "a"));
    replace_running_source(&mut helm, cx);
    assert!(
        name_of(cx, "launcher-source-warning")
            .unwrap()
            .contains("main program was replaced")
    );
    super::launch_tests::start_host_change(cx, super::launch_tests::HostChange::Remove);
    let busy = "Wait for the host change to finish";
    assert_eq!(launch_help(cx).as_deref(), Some(busy));
    test_support::click(cx, "launcher-launch");
    assert_eq!(shown_refusal(cx), Some(format!("Not launched. {busy}")));
    assert!(replaces(&mut helm, cx).is_empty());
}

/// A YOLO confirmation can wait behind its notice for as long as the user wants.
/// Reopening the form after a replacement must leave no answer to that old question.
#[gpui::test]
fn a_waiting_replace_with_drops_the_old_agents_question(cx: &mut TestAppContext) {
    let (mut helm, cx) = waiting_yolo(cx);
    replace_running_source(&mut helm, cx);
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    settle(cx);
    assert!(name_of(cx, "prompt").is_none());
    assert!(
        name_of(cx, "launcher-source-warning")
            .unwrap()
            .contains("main program was replaced")
    );
    let request = pressed(&mut helm, cx);
    let body = request.body.unwrap();
    assert_eq!(body["expected_agent_instance"], "second");
    assert_ne!(body["confirm_yolo"], true);
}
