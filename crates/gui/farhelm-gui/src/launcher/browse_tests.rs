//! Browse in the real launcher over the helm client's fake. A read holds competing actions only until its
//! answer or cancellation. Navigation leaves Folder alone, and a pick commits the host's resolved path.
//!
//! Ported from the old `e2e/tests/sidebar.spec.ts` ("composer path actions keep typing inert and browse the selected
//! remote host", "composer rejects held and queued stale browse activation after destination changes", and Browse's
//! place in "composer destination block keeps host, browse, folder, and grouped choices together") and
//! `launcher-enter.spec.ts` ("launcher action-button Enter keeps reset browse and cancel") at reference commit
//! `24bc0580`.

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};
use farhelm_proto::{LaunchHarness, LaunchPermission};
use gpui::{Modifiers, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point, px};
use serde_json::{Value, json};

use super::draft::{DestinationKind, Install, LaunchDraft};
use super::replace_with_tests::tab_to_chip;
use super::view_tests::{
    Field, click_in_body, draft, fixture_hosts, focused, has_node, launcher_with_hosts, name_of,
    option_name, search_focused, search_text, target_in_body,
};
use crate::test_support::{self, focused_id, keys, settle};

/// Wheel inside the launcher body so tests can reach clipped rows or change the scroll position without changing focus.
pub(super) fn scroll_body(cx: &mut VisualTestContext, delta_y: f32) {
    let at = test_support::center(cx, "launcher-body");
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.), px(delta_y))),
        ..Default::default()
    });
    settle(cx);
}

/// New on host1 in `/tmp`.
fn new_in_tmp(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "/tmp".into(), None),
        fixture_hosts(&[0]),
    )
}

/// Answer, in order, every command the window sent since the last call, except the browse request (a
/// `POST /api/browse-directory` that is not the folder check's `membership_only` one), which is returned unanswered.
/// A second browse or a create is a bug even if its reply would be ignored. Everything else gets no body.
fn browse_request(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Option<FakeCommand> {
    cx.run_until_parked();
    let mut browse = None;
    for command in helm.commands() {
        let is_browse = command.path == "/api/browse-directory"
            && command
                .body
                .as_ref()
                .is_some_and(|body| body["membership_only"] == json!(false));
        assert_ne!(command.path, "/api/sessions", "browsing launched a session");
        if is_browse {
            assert!(browse.is_none(), "extra Browse request: {command:?}");
            assert_eq!(command.method, farhelm_helm_client::Method::Post);
            browse = Some(command);
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    // The answers can change what is drawn (a failed read's line), so a later click finds its target where it is now.
    settle(cx);
    browse
}

/// A compatible older host returns dot names first and may have cut the scan before seeing another folder.
fn tmp_listing() -> Value {
    json!({
        "cwd": "/tmp",
        "parent": "/",
        "children": ["/tmp/.a", "/tmp/.z", "/tmp/a", "/tmp/b\u{202e}"],
        "truncated": true,
    })
}

/// A real scan can both miss entries at the limit and skip names among those it did check.
fn partial_listing_with_skips() -> Value {
    let mut reply = tmp_listing();
    reply["invalid_utf8"] = json!({"count": 4, "examples": ["old�", "src\u{202e}�"]});
    reply
}

/// Check each press separately. A request for the draft path instead of the selected row would keep reopening
/// the first level, and a request without the connection guard could reach a different host.
pub(super) fn asked(helm: &mut FakeHelm, cx: &mut VisualTestContext, path: &str) -> u64 {
    let request = browse_request(helm, cx).expect("Browse asked the host");
    assert_eq!(
        request.body,
        Some(json!({
            "host": 1, "cwd": path, "expected_incarnation": 4, "membership_only": false,
        }))
    );
    request.id
}

/// Rendering a row outside the scroll viewport doesn't help the user who just asked to see it.
fn visible(cx: &mut VisualTestContext, id: &str) {
    let node = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing {id}"));
    assert!(node.bounds.size.height > px(0.));
    assert_eq!(node.visible_bounds, node.bounds, "{id} is in view");
}

/// Exercise the editor itself so a stale read can't quietly leave Folder unusable.
fn type_in_folder(cx: &mut VisualTestContext) {
    click_in_body(cx, "launcher-folder");
    assert!(focused(cx, Field::Folder));
    test_support::select_all_text(cx);
    cx.simulate_input("/edited");
    settle(cx);
}

/// Browsing must leave the editor's history intact. A single Undo after Cancel must still
/// reverse a paste even when the path on screen spells out an invisible character.
#[gpui::test]
fn cancel_keeps_the_folder_paste_undoable(cx: &mut TestAppContext) {
    use crate::components::EditCommand;

    let (mut helm, cx) = new_in_tmp(cx);
    click_in_body(cx, "launcher-folder");
    test_support::select_all_text(cx);
    let path = "/work\u{200b}";
    super::view_tests::paste(cx, path);
    assert_eq!(draft(cx).folder.value(), path);
    keys(cx, "escape");
    test_support::show_next_frame(cx);
    click_in_body(cx, "launcher-browse");
    let request = asked(&mut helm, cx, path);
    click_in_body(cx, "launcher-browse-cancel");
    assert_eq!(draft(cx).folder.value(), path);
    click_in_body(cx, "launcher-folder");
    assert!(focused(cx, Field::Folder));
    cx.update(|window, cx| window.dispatch_action(EditCommand::Undo.action(), cx));
    settle(cx);
    assert_eq!(draft(cx).folder.value(), "/tmp");
    helm.reply(request, 200, Some(tmp_listing()));
    settle(cx);
    assert!(!has_node(cx, "launcher-browse-list"));
}

/// Opening a child asks for one more level and leaves the default untouched. Only Use commits
/// the resolved folder, with the host's raw spelling even where the user sees an escape.
#[gpui::test]
fn browse_lists_one_level_and_taking_a_folder_chooses_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx);
    assert!(
        browse_request(&mut helm, cx).is_none(),
        "the premise: opening asks nothing"
    );
    let (button, folder) = (
        test_support::bounds(cx, "launcher-browse"),
        test_support::bounds(cx, "launcher-folder-row"),
    );
    assert!(button.left() >= folder.right(), "Browse follows Folder");
    test_support::click(cx, "launcher-browse");
    let request = asked(&mut helm, cx, "/tmp");
    visible(cx, "launcher-browse-pending");
    helm.reply(request, 200, Some(tmp_listing()));
    settle(cx);
    assert_eq!(
        name_of(cx, "launcher-browse-use").as_deref(),
        Some("Use /tmp")
    );
    assert_eq!(
        name_of(cx, "launcher-browse-parent").as_deref(),
        Some("Parent: /")
    );
    assert!(name_of(cx, "launcher-browse-truncated").is_some());
    let rows = test_support::frame(cx);
    let children: Vec<_> = rows
        .iter()
        .filter(|node| {
            node.role == Some(gpui::Role::Button)
                && node
                    .element_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with("launcher-browse-child-"))
        })
        .filter_map(test_support::spoken)
        .collect();
    assert_eq!(children, ["/tmp/a", "/tmp/b<U+202E>", "/tmp/.a", "/tmp/.z"]);
    test_support::show_next_frame(cx);
    click_in_body(cx, "launcher-browse-child-/tmp/b\u{202e}");
    let child = asked(&mut helm, cx, "/tmp/b\u{202e}");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse-cancel"));
    // The child was a symlink. Parent and Use both refer to the target.
    helm.reply(
        child,
        200,
        Some(json!({
            "cwd": "/work/api\u{202e}", "parent": "/work", "children": [], "truncated": false
        })),
    );
    settle(cx);
    assert_eq!(draft(cx).folder.value(), "/tmp");
    assert!(!draft(cx).folder.is_touched());
    assert_eq!(
        name_of(cx, "launcher-browse-parent").as_deref(),
        Some("Parent: /work")
    );
    assert_eq!(
        name_of(cx, "launcher-browse-use").as_deref(),
        Some("Use /work/api<U+202E>")
    );
    tab_to_chip(cx, "launcher-browse-use");
    keys(cx, "enter");
    let taken = draft(cx);
    assert_eq!(
        taken.folder.value(),
        "/work/api\u{202e}",
        "the host's own spelling is taken"
    );
    assert!(taken.folder.is_touched(), "as the user's own choice");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse"));
    assert_eq!(
        name_of(cx, "launcher-browse-use"),
        None,
        "the listing closes"
    );
    assert!(
        browse_request(&mut helm, cx).is_none(),
        "and taking it asks nothing more"
    );
}

/// Only Use can overwrite a typed folder after returning from a card. Navigation and Cancel leave it intact.
/// Even Use is safe when it would pick the same spelling, or replace an untouched default.
#[gpui::test]
fn a_card_skips_listing_entries_that_replace_a_typed_folder(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx);
    let card =
        crate::layers_tests::install_card(cx, std::rc::Rc::new(|_| Some(point(px(4.), px(4.)))));
    for typed in [false, true] {
        if typed {
            click_in_body(cx, "launcher-folder");
            keys(cx, "/ a backspace backspace");
            assert!(draft(cx).folder.is_touched(), "the premise: typed over");
        }
        assert_eq!(draft(cx).folder.value(), "/tmp");
        test_support::show_next_frame(cx);
        click_in_body(cx, "launcher-browse");
        let request = browse_request(&mut helm, cx).expect("Browse asked the host");
        helm.reply(request.id, 200, Some(tmp_listing()));
        settle(cx);
        let check_return = |cx: &mut VisualTestContext, entry: &str, replaces: bool| {
            tab_to_chip(cx, entry);
            let handle = test_support::focused_handle(cx);
            assert_eq!(
                cx.update(|window, cx| crate::focus::is_destructive(&handle, window, cx)),
                replaces,
                "{entry}, typed: {typed}"
            );
            card.take_focus(cx);
            keys(cx, "escape");
            let home = if replaces {
                "launcher-search-row"
            } else {
                entry
            };
            assert_eq!(test_support::focused_id(cx).as_deref(), Some(home));
            if replaces {
                keys(cx, "enter");
                assert_eq!(draft(cx).folder.value(), "/tmp");
            }
        };
        for entry in [
            "launcher-browse-use",
            "launcher-browse-parent",
            "launcher-browse-child-/tmp/a",
            "launcher-browse-cancel",
        ] {
            check_return(cx, entry, false);
        }
        click_in_body(cx, "launcher-browse-parent");
        let request = asked(&mut helm, cx, "/");
        helm.reply(
            request,
            200,
            Some(json!({
                "cwd": "/", "parent": null, "children": [], "truncated": false
            })),
        );
        settle(cx);
        assert_eq!(name_of(cx, "launcher-browse-use").as_deref(), Some("Use /"));
        check_return(cx, "launcher-browse-use", typed);
    }
    assert_eq!(card.answers.get(), 0);
}

/// A host that cannot list the folder answers with its words, shown in place of the listing. Why: the old launcher
/// showed the helm's refusal as Browse's error line rather than disabling Browse for a host that is not connected.
#[gpui::test]
fn the_hosts_refusal_is_shown_in_place_of_the_listing(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx);
    test_support::click(cx, "launcher-browse");
    let request = browse_request(&mut helm, cx).expect("Browse asked the host");
    helm.reply(
        request.id,
        409,
        Some(json!("working directory does not exist: /tmp")),
    );
    settle(cx);
    assert!(
        name_of(cx, "launcher-browse-error").is_some_and(|words| words.contains("does not exist")),
        "the host's words"
    );
    assert_eq!(name_of(cx, "launcher-browse-use"), None);
    visible(cx, "launcher-browse-error");
    test_support::click(cx, "launcher-browse-cancel");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse"));
    assert!(!has_node(cx, "launcher-browse-error"));
}

/// A valid sibling is still a choice when Browse skips folders. A failed navigation must preserve the
/// warning beside that level, while the next successful read must replace both the warning and the refusal.
#[gpui::test]
fn skipped_folders_belong_to_the_last_readable_level(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx);
    test_support::click(cx, "launcher-browse");
    let first = asked(&mut helm, cx, "/tmp");
    helm.reply(first, 200, Some(partial_listing_with_skips()));
    settle(cx);
    let warning = "Skipped 4 folders because their names aren't valid UTF-8. \
                   Rename them on this host to use them in Farhelm. Examples: “old�”, “src<U+202E>�”.";
    assert_eq!(
        name_of(cx, "launcher-browse-invalid-utf8").as_deref(),
        Some(warning)
    );
    assert_eq!(
        name_of(cx, "launcher-browse-truncated").as_deref(),
        Some(
            "Only part of this folder was checked or shown. You can type a full UTF-8 path in Folder."
        )
    );
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse"));
    tab_to_chip(cx, "launcher-browse-child-/tmp/a");
    keys(cx, "enter");
    let child = asked(&mut helm, cx, "/tmp/a");
    helm.reply(child, 409, Some(json!("denied")));
    settle(cx);
    assert!(name_of(cx, "launcher-browse-error").is_some_and(|error| error.contains("/tmp/a")));
    assert_eq!(
        name_of(cx, "launcher-browse-invalid-utf8").as_deref(),
        Some(warning)
    );
    tab_to_chip(cx, "launcher-browse-child-/tmp/b\u{202e}");
    keys(cx, "enter");
    let other = asked(&mut helm, cx, "/tmp/b\u{202e}");
    helm.reply(
        other,
        200,
        Some(json!({
            "cwd": "/work", "parent": "/", "children": [], "truncated": false,
            "invalid_utf8": {"count": 1, "examples": ["data�"]}
        })),
    );
    settle(cx);
    assert!(!has_node(cx, "launcher-browse-error"));
    assert!(!has_node(cx, "launcher-browse-truncated"));
    assert!(!has_node(cx, "launcher-browse-empty"));
    assert_eq!(
        name_of(cx, "launcher-browse-invalid-utf8").as_deref(),
        Some(
            "Skipped 1 folder because its name isn't valid UTF-8. \
              Rename it on this host to use it in Farhelm. Example: “data�”."
        )
    );
    assert_eq!(draft(cx).folder.value(), "/tmp");
    tab_to_chip(cx, "launcher-browse-use");
    keys(cx, "enter");
    assert_eq!(draft(cx).folder.value(), "/work");
    assert!(!has_node(cx, "launcher-browse-invalid-utf8"));
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse"));
    assert!(browse_request(&mut helm, cx).is_none());
}

/// A host can exceed every advertised limit. Bound the displayed sample at a character boundary even
/// if a multibyte character straddles the byte limit. Parent still works when all children were skipped.
#[gpui::test]
fn skipped_folder_examples_are_bounded_and_never_choices(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx);
    test_support::click(cx, "launcher-browse");
    let first = asked(&mut helm, cx, "/tmp");
    let prefix = "x".repeat(95);
    helm.reply(
        first,
        200,
        Some(json!({
            "cwd": "/tmp", "parent": "/", "children": [], "truncated": true,
            "invalid_utf8": {
                "count": u32::MAX,
                "examples": ["one�", "/tmp/two�", format!("{prefix}�tail"), "extra"]
            }
        })),
    );
    settle(cx);
    let warning = name_of(cx, "launcher-browse-invalid-utf8").expect("skipped folders");
    assert!(warning.contains("1024 folders"), "{warning}");
    assert!(warning.contains("Rename them on this host to use them in Farhelm."));
    assert!(
        warning.contains(&format!("“one�”, “/tmp/two�”, “{prefix}”")),
        "{warning}"
    );
    assert!(!warning.contains("extra"));
    assert!(has_node(cx, "launcher-browse-truncated"));
    assert!(!has_node(cx, "launcher-browse-empty"));
    assert!(!test_support::frame(cx).iter().any(|node| {
        node.element_id
            .as_deref()
            .is_some_and(|id| id.starts_with("launcher-browse-child-"))
    }));
    tab_to_chip(cx, "launcher-browse-parent");
    keys(cx, "enter");
    let parent = asked(&mut helm, cx, "/");
    helm.reply(
        parent,
        200,
        Some(json!({
            "cwd": "/", "parent": null, "children": [], "truncated": false
        })),
    );
    settle(cx);
    assert!(has_node(cx, "launcher-browse-empty"));
    assert!(!has_node(cx, "launcher-browse-invalid-utf8"));
}

/// A refused child must identify the attempted path, since the listing that stays on screen names a different
/// folder. Only committing that listing may release the installation that offered the draft folder.
#[gpui::test]
fn a_refused_child_keeps_the_last_level_usable(cx: &mut TestAppContext) {
    let hosts = fixture_hosts(&[0]);
    let install = Install::of(&serde_json::from_value(hosts.entries[0].value.clone()).unwrap());
    let mut launch = LaunchDraft::new(Some(1), "~".into(), None);
    launch.take_history_folder("/tmp".into(), install.clone());
    let (mut helm, cx) = launcher_with_hosts(cx, launch, hosts);
    assert_eq!(draft(cx).folder_install.as_ref(), Some(&install));
    tab_to_chip(cx, "launcher-browse");
    keys(cx, "enter");
    let first = asked(&mut helm, cx, "/tmp");
    helm.reply(first, 200, Some(tmp_listing()));
    settle(cx);
    tab_to_chip(cx, "launcher-browse-child-/tmp/b\u{202e}");
    keys(cx, "enter");
    let next = asked(&mut helm, cx, "/tmp/b\u{202e}");
    assert_eq!(draft(cx).folder_install.as_ref(), Some(&install));
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse-cancel"));
    helm.reply(next, 409, Some(json!("denied\u{202e}")));
    settle(cx);
    let error = name_of(cx, "launcher-browse-error").expect("the refusal");
    assert!(
        error.contains("/tmp/b<U+202E>") && error.contains("denied<U+202E>"),
        "{error}"
    );
    assert_eq!(draft(cx).folder.value(), "/tmp");
    assert_eq!(draft(cx).folder_install.as_ref(), Some(&install));
    assert_eq!(
        name_of(cx, "launcher-browse-use").as_deref(),
        Some("Use /tmp")
    );
    assert!(has_node(cx, "launcher-browse-child-/tmp/a"));
    test_support::show_next_frame(cx);
    click_in_body(cx, "launcher-browse-use");
    assert_eq!(draft(cx).folder.value(), "/tmp");
    assert_eq!(draft(cx).folder_install, None);
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse"));
    assert!(!has_node(cx, "launcher-browse-error"));
}

/// A cut scan can be empty despite more folders. Even at the root, Use and Cancel remain available.
#[gpui::test]
fn an_empty_root_only_claims_to_be_empty_after_a_complete_scan(cx: &mut TestAppContext) {
    for cut in [false, true] {
        let (mut helm, cx) = new_in_tmp(cx);
        test_support::click(cx, "launcher-browse");
        let first = asked(&mut helm, cx, "/tmp");
        helm.reply(first, 200, Some(tmp_listing()));
        settle(cx);
        tab_to_chip(cx, "launcher-browse-parent");
        keys(cx, "enter");
        let parent = asked(&mut helm, cx, "/");
        helm.reply(
            parent,
            200,
            Some(json!({
                "cwd": "/", "parent": null, "children": [], "truncated": cut
            })),
        );
        settle(cx);
        assert!(!has_node(cx, "launcher-browse-parent"));
        assert_eq!(name_of(cx, "launcher-browse-use").as_deref(), Some("Use /"));
        assert_eq!(
            name_of(cx, "launcher-browse-empty").as_deref(),
            (!cut).then_some("No folders to show")
        );
        let warning =
            "Only part of this folder was checked or shown. You can type the full path in Folder.";
        assert_eq!(
            name_of(cx, "launcher-browse-truncated").as_deref(),
            cut.then_some(warning)
        );
        assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse-cancel"));
        keys(cx, "enter");
        assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse"));
        assert_eq!(draft(cx).folder.value(), "/tmp");
        assert!(!draft(cx).folder.is_touched());
    }
}

/// Once a completed listing has lost its draft, undoing an edit mustn't revive it. The host may
/// already have different contents by the time the user returns to the old path.
#[gpui::test]
fn an_edit_of_the_folder_forgets_the_listing(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx);
    test_support::click(cx, "launcher-browse");
    let request = browse_request(&mut helm, cx).expect("Browse asked the host");
    helm.reply(request.id, 200, Some(tmp_listing()));
    settle(cx);
    assert!(
        name_of(cx, "launcher-browse-use").is_some(),
        "the premise: listed"
    );
    click_in_body(cx, "launcher-folder");
    keys(cx, "x");
    assert_ne!(draft(cx).folder.value(), "/tmp");
    assert_eq!(name_of(cx, "launcher-browse-use"), None, "an edit hides it");
    keys(cx, "backspace");
    assert_eq!(draft(cx).folder.value(), "/tmp");
    assert_eq!(
        name_of(cx, "launcher-browse-use"),
        None,
        "and undoing the edit does not bring it back"
    );
}

/// The old frame still has live listeners after the user has acted. A second click reaching
/// one of those listeners must neither pick the old folder nor interrupt the new read.
#[gpui::test]
fn stale_buttons_cannot_act_after_navigation_starts(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx);
    test_support::click(cx, "launcher-browse");
    let first = asked(&mut helm, cx, "/tmp");
    helm.reply(first, 200, Some(tmp_listing()));
    test_support::show_next_frame(cx);
    visible(cx, "launcher-browse-use");
    visible(cx, "launcher-browse-parent");
    let parent = test_support::center(cx, "launcher-browse-parent");
    let pick = test_support::center(cx, "launcher-browse-use");
    cx.update(|window, cx| {
        test_support::click_before_redraw(parent, window, cx);
        test_support::click_before_redraw(parent, window, cx);
        test_support::click_before_redraw(pick, window, cx);
    });
    settle(cx);
    let next = asked(&mut helm, cx, "/");
    assert!(has_node(cx, "launcher-browse-pending"));
    assert!(!draft(cx).folder.is_touched());
    helm.reply(
        next,
        200,
        Some(json!({
            "cwd": "/", "parent": null, "children": [], "truncated": false
        })),
    );
    settle(cx);
    assert_eq!(name_of(cx, "launcher-browse-use").as_deref(), Some("Use /"));
}

/// Leave Browse outstanding under a permission warning whose Undo keeps the
/// host and folder. A destination change would drop the request on its own.
fn browse_after_reset(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, FakeCommand) {
    let mut start = LaunchDraft::new(Some(1), "/tmp".into(), None);
    start.choose_harness(LaunchHarness::Goose, None, None);
    start.choose_permissions(Some(LaunchPermission::Approve));
    let (mut helm, cx) = super::search_view_tests::launcher_with_these_templates(
        cx,
        CollectionState {
            collection: Collection::Templates,
            meta: test_support::meta(&["reset"]),
            entries: vec![KeyedEntry {
                key: "reset".into(),
                value: json!({"name": "reset", "fields": {"permissions": null}}),
            }],
        },
        start,
    );
    super::view_tests::answer_catalog(&mut helm, cx, Some(json!([])));
    cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
    assert!(super::view_tests::search_focused(cx));
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Approve));
    cx.simulate_input("tl:reset");
    settle(cx);
    keys(cx, "enter");
    assert_eq!(draft(cx).agent.permissions, None);
    assert!(super::escalation_tests::banner(cx).is_some());
    test_support::click(cx, "launcher-browse");
    let request = browse_request(&mut helm, cx).expect("Browse asked the host");
    assert_eq!(request.body.as_ref().unwrap()["cwd"], "/tmp");
    (helm, cx, request)
}

/// Undo retires a pending Browse even when the draft goes back to the same
/// path. Asking again before the first answer mustn't revive it (R-VWK8B).
/// Without a fresh read, Folder must still accept edits.
#[gpui::test]
fn undo_retires_a_pending_browse_even_for_the_same_folder(cx: &mut TestAppContext) {
    for repeat in [false, true] {
        let (mut helm, cx, first) = browse_after_reset(cx);
        test_support::click(cx, "launcher-escalation-undo");
        let restored = draft(cx);
        assert_eq!(restored.agent.permissions, Some(LaunchPermission::Approve));
        assert_eq!(restored.host, Some(1));
        assert_eq!(restored.folder.value(), "/tmp");
        assert!(!has_node(cx, "launcher-browse-pending"));
        let second = repeat.then(|| {
            test_support::click(cx, "launcher-browse");
            let second = browse_request(&mut helm, cx).expect("Browse asked again");
            assert_eq!(second.body, first.body);
            second
        });
        // Replies arrive in order. Check the frame between them, since the
        // second answer would hide a listing shown too early.
        helm.reply(first.id, 200, Some(tmp_listing()));
        settle(cx);
        assert_eq!(
            name_of(cx, "launcher-browse-use"),
            None,
            "repeat = {repeat}"
        );
        if let Some(second) = second {
            helm.reply(second.id, 200, Some(tmp_listing()));
            settle(cx);
            assert_eq!(
                name_of(cx, "launcher-browse-use").as_deref(),
                Some("Use /tmp")
            );
        } else {
            type_in_folder(cx);
            assert_eq!(draft(cx).folder.value(), "/edited");
        }
    }
}

/// A completed listing still describes the destination after undoing a
/// permission-only reset. There's no pending request to invalidate.
#[gpui::test]
fn undo_keeps_a_completed_listing_for_the_same_folder(cx: &mut TestAppContext) {
    let (mut helm, cx, request) = browse_after_reset(cx);
    helm.reply(request.id, 200, Some(tmp_listing()));
    settle(cx);
    assert_eq!(
        name_of(cx, "launcher-browse-use").as_deref(),
        Some("Use /tmp")
    );
    test_support::click(cx, "launcher-escalation-undo");
    assert_eq!(draft(cx).agent.permissions, Some(LaunchPermission::Approve));
    assert_eq!(
        name_of(cx, "launcher-browse-use").as_deref(),
        Some("Use /tmp")
    );
}

/// Change only the connection. A host change would retire Browse on its own.
fn reconnect(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let mut hosts = fixture_hosts(&[0]);
    let incarnation = hosts.entries[0].value["incarnation"]
        .as_u64()
        .expect("the premise: the fixture host has a connection");
    hosts.entries[0].value["incarnation"] = json!(incarnation + 1);
    helm.push(farhelm_proto::ui_channel::CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: Vec::new(),
    });
    settle(cx);
}

/// A listing describes one connection. A reconnect invalidates a completed level and
/// releases a pending read's hold immediately, even while the old reply is outstanding.
/// Neither case may leave a warning about names on a different connection.
#[gpui::test]
fn a_reconnect_forgets_the_listing(cx: &mut TestAppContext) {
    for pending in [false, true] {
        let (mut helm, cx) = new_in_tmp(cx);
        test_support::click(cx, "launcher-browse");
        let request = asked(&mut helm, cx, "/tmp");
        if pending {
            assert!(has_node(cx, "launcher-browse-pending"));
        } else {
            helm.reply(request, 200, Some(partial_listing_with_skips()));
            settle(cx);
            assert!(has_node(cx, "launcher-browse-use"));
            assert!(has_node(cx, "launcher-browse-invalid-utf8"));
        }
        reconnect(&mut helm, cx);
        assert!(!has_node(cx, "launcher-browse-list"));
        assert!(!has_node(cx, "launcher-browse-invalid-utf8"));
        if pending {
            helm.reply(request, 200, Some(partial_listing_with_skips()));
            settle(cx);
            assert!(!has_node(cx, "launcher-browse-list"));
            assert!(!has_node(cx, "launcher-browse-invalid-utf8"));
            type_in_folder(cx);
            assert_eq!(draft(cx).folder.value(), "/edited");
        }
    }
}

/// Moving the highlight leaves the read alone. A pick or an edit cancels it, so that even
/// returning to the original path can't bring a late answer back into the form.
#[gpui::test]
fn editing_or_picking_a_folder_retires_the_read(cx: &mut TestAppContext) {
    for pick in [false, true] {
        let (mut helm, cx) = new_in_tmp(cx);
        test_support::click(cx, "launcher-browse");
        let request = asked(&mut helm, cx, "/tmp");
        click_in_body(cx, "launcher-folder");
        assert!(cx.debug_bounds("launcher-folder-list").is_some());
        keys(cx, "down");
        assert!(has_node(cx, "launcher-browse-pending"));
        if pick {
            keys(cx, "enter");
            assert_eq!(draft(cx).folder.value(), "~");
        } else {
            test_support::select_all_text(cx);
            cx.simulate_input("/edited");
            settle(cx);
            assert_eq!(draft(cx).folder.value(), "/edited");
            test_support::select_all_text(cx);
            cx.simulate_input("/tmp");
            settle(cx);
            assert_eq!(draft(cx).folder.value(), "/tmp");
        }
        assert!(!has_node(cx, "launcher-browse-list"));
        helm.reply(request, 200, Some(tmp_listing()));
        settle(cx);
        assert!(!has_node(cx, "launcher-browse-list"));
        assert!(focused(cx, Field::Folder));
    }
}

/// Templates still apply while browsing. Reloading the same path preserves the read.
/// A different path retires it before the old answer arrives.
#[gpui::test]
fn a_template_keeps_the_read_only_for_the_same_destination(cx: &mut TestAppContext) {
    let template = |name: &str, path: &str| KeyedEntry {
        key: name.into(),
        value: json!({"name": name, "fields": {"destination": {"folder": path}}}),
    };
    let templates = CollectionState {
        collection: Collection::Templates,
        meta: test_support::meta(&["same", "other"]),
        entries: vec![template("same", "/tmp"), template("other", "/work")],
    };
    let (mut helm, cx) = super::search_view_tests::launcher_with_these_templates(
        cx,
        templates,
        LaunchDraft::new(Some(1), "/tmp".into(), None),
    );
    super::view_tests::answer_catalog(&mut helm, cx, Some(json!([])));
    test_support::click(cx, "launcher-browse");
    let request = asked(&mut helm, cx, "/tmp");
    let apply = |cx: &mut VisualTestContext, query: &str| {
        test_support::click(cx, "launcher-search-row");
        assert!(search_focused(cx));
        cx.simulate_input(query);
        settle(cx);
        keys(cx, "enter");
    };
    assert!(!draft(cx).folder.is_touched());
    apply(cx, "tl:same");
    assert!(
        draft(cx).folder.is_touched(),
        "the same-path template applied"
    );
    assert_eq!(draft(cx).folder.value(), "/tmp");
    assert!(has_node(cx, "launcher-browse-pending"));
    apply(cx, "tl:other");
    assert_eq!(draft(cx).folder.value(), "/work");
    assert!(!has_node(cx, "launcher-browse-list"));
    helm.reply(request, 200, Some(tmp_listing()));
    settle(cx);
    assert!(!has_node(cx, "launcher-browse-list"));
    type_in_folder(cx);
    assert_eq!(draft(cx).folder.value(), "/edited");
}

/// Search commits its own path before browsing. Even with Folder scrolled away the user needs
/// to see the read and its answer without focus leaving search. Cancel keeps the typed choice.
#[gpui::test]
fn browse_this_path_from_search_sets_the_folder_and_browses_it(cx: &mut TestAppContext) {
    let mut launch = LaunchDraft::new(Some(1), "/tmp".into(), None);
    launch.choose_harness(LaunchHarness::Codex, None, None);
    let (mut helm, cx) = super::view_tests::launcher_on(cx, launch);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    scroll_body(cx, -4000.);
    assert!(search_focused(cx));
    cx.simulate_input("~/src");
    settle(cx);
    assert!(
        browse_request(&mut helm, cx).is_none(),
        "the premise: typing asks nothing"
    );
    assert_eq!(
        option_name(cx, 1).as_deref(),
        Some("Browse this path: ~/src"),
        "the premise: the row after Use this path"
    );
    keys(cx, "down");
    assert!(
        test_support::bounds(cx, "launcher-address").top()
            < test_support::bounds(cx, "launcher-body").top(),
        "the address has scrolled away"
    );
    assert!(search_focused(cx));
    keys(cx, "enter");
    assert_eq!(draft(cx).folder.value(), "~/src");
    let request = asked(&mut helm, cx, "~/src");
    assert!(search_text(cx).is_empty());
    assert!(search_focused(cx));
    visible(cx, "launcher-browse-pending");
    visible(cx, "launcher-browse-cancel");
    helm.reply(
        request,
        200,
        Some(json!({
            "cwd": "/home/src", "parent": "/home", "children": [], "truncated": false
        })),
    );
    settle(cx);
    assert!(search_focused(cx));
    visible(cx, "launcher-browse-use");
    test_support::click(cx, "launcher-browse-cancel");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse"));
    assert_eq!(draft(cx).folder.value(), "~/src");
    assert!(draft(cx).folder.is_touched());
}

/// Clone uses the same inline picker. Clicking a child far down the list changes the scroll
/// range. The progress and cancellation controls must be visible without scrolling back by hand.
#[gpui::test]
fn opening_a_distant_child_reveals_the_next_read_in_clone(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(super::view_tests::codex(None, None, None));
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::clone_of(&source, Some(1)),
        fixture_hosts(&[0]),
    );
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    test_support::show_next_frame(cx);
    click_in_body(cx, "launcher-browse");
    let request = asked(&mut helm, cx, "/src/project");
    let children: Vec<_> = (0..40).map(|i| format!("/src/project/{i:02}")).collect();
    helm.reply(
        request,
        200,
        Some(json!({
            "cwd": "/src/project", "parent": "/src", "children": children, "truncated": false
        })),
    );
    settle(cx);
    let last = "launcher-browse-child-/src/project/39";
    let target = target_in_body(cx, last);
    test_support::show_next_frame(cx);
    let body = test_support::bounds(cx, "launcher-body");
    assert!(test_support::bounds(cx, "launcher-browse-cancel").bottom() < body.top());
    cx.simulate_click(target, Modifiers::none());
    settle(cx);
    let child = asked(&mut helm, cx, "/src/project/39");
    visible(cx, "launcher-browse-pending");
    visible(cx, "launcher-browse-cancel");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse-cancel"));
    // Even an unrelated move while the read is out takes precedence over recovery at reply time.
    test_support::click(cx, "launcher-search-row");
    assert!(search_focused(cx));
    helm.reply(child, 409, Some(json!("unreadable")));
    settle(cx);
    assert!(search_focused(cx));
    visible(cx, "launcher-browse-error");
    assert_eq!(draft(cx).folder.value(), "/src/project");
}

/// Picking a folder in search cancels the read just as in the dropdown. Use the same path
/// to rule out incidental cancellation by a changed draft. Only history binds the folder.
#[gpui::test]
fn a_folder_pick_in_search_retires_even_a_same_path_read(cx: &mut TestAppContext) {
    for (query, bound) in [("folder:/tmp", false), ("folder:tmp", true)] {
        let history = super::search_view_tests::saved_folder("/tmp");
        let (mut helm, cx) = super::recents_view_tests::new_in_tmp(cx, &history);
        test_support::click(cx, "launcher-browse");
        let request = asked(&mut helm, cx, "/tmp");
        test_support::click(cx, "launcher-search-row");
        cx.simulate_input(query);
        settle(cx);
        assert_eq!(option_name(cx, 0).as_deref(), Some("Use this path: /tmp"));
        assert!(has_node(cx, "launcher-browse-pending"));
        keys(cx, "enter");
        assert!(search_focused(cx) && search_text(cx).is_empty());
        assert_eq!(draft(cx).folder.value(), "/tmp");
        assert_eq!(draft(cx).folder_install.is_some(), bound);
        assert!(!has_node(cx, "launcher-browse-list"));
        helm.reply(request, 200, Some(tmp_listing()));
        settle(cx);
        assert!(!has_node(cx, "launcher-browse-list"));
        assert!(browse_request(&mut helm, cx).is_none());
    }
}

/// Keep a launchable form so that an unguarded Enter or click really would send a create.
/// Neither a host or checkout switch nor a second Browse can change the folder until cancellation.
/// Even before the busy frame, repeated Browse must send just one request. A held Escape
/// after cancelling that request mustn't also dismiss New.
#[gpui::test]
fn a_pending_read_holds_the_form_until_cancel(cx: &mut TestAppContext) {
    let (mut helm, cx) = super::view_tests::launcher_on(cx, super::launch_tests::command_draft());
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::show_next_frame(cx);
    let browse = target_in_body(cx, "launcher-browse");
    let launch = test_support::center(cx, "launcher-launch");
    cx.update(|window, cx| {
        test_support::click_before_redraw(browse, window, cx);
        test_support::click_before_redraw(browse, window, cx);
        test_support::click_before_redraw(launch, window, cx);
    });
    settle(cx);
    let first = asked(&mut helm, cx, "~");
    for button in [
        "launcher-browse",
        "launcher-launch",
        "launcher-save-template",
        "launcher-cancel",
    ] {
        test_support::click(cx, button);
        assert!(has_node(cx, "launcher-browse-pending"), "{button}");
        assert!(!test_support::drawn(cx, "save-template-panel"));
    }
    test_support::click(cx, "launcher-search-row");
    assert!(search_focused(cx) && search_text(cx).is_empty());
    keys(cx, "enter");
    assert!(has_node(cx, "launcher-browse-pending"));
    let before = draft(cx);
    click_in_body(cx, "launcher-host");
    assert!(!has_node(cx, "launcher-host-list"));
    tab_to_chip(cx, "launcher-host");
    keys(cx, "down");
    assert!(!has_node(cx, "launcher-host-list"));
    click_in_body(cx, "launcher-destination-Managed checkout");
    test_support::click(cx, "launcher-search-row");
    assert!(search_focused(cx));
    cx.simulate_input("folder:/work");
    settle(cx);
    assert_eq!(
        option_name(cx, 1).as_deref(),
        Some("Browse this path: /work")
    );
    keys(cx, "down enter");
    assert_eq!(
        name_of(cx, "launcher-search-refusal").as_deref(),
        Some("If the folder list is still loading, wait or cancel browsing. Then try again.")
    );
    assert_eq!(draft(cx), before);
    assert!(has_node(cx, "launcher-browse-pending"));
    assert!(browse_request(&mut helm, cx).is_none());
    test_support::press(cx, "escape", false);
    assert!(!has_node(cx, "launcher-browse-list"));
    test_support::press(cx, "escape", true);
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse"));

    // The old read can still answer. Same host, incarnation and folder, different request.
    keys(cx, "enter");
    let second = asked(&mut helm, cx, "~");
    helm.reply(first, 200, Some(tmp_listing()));
    settle(cx);
    assert!(has_node(cx, "launcher-browse-pending"));
    assert!(!has_node(cx, "launcher-browse-use"));
    test_support::click(cx, "launcher-browse-cancel");
    helm.reply(second, 409, Some(json!("refused")));
    settle(cx);
    assert!(!has_node(cx, "launcher-browse-list"));
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse"));
    assert_eq!(draft(cx).folder.value(), "~");
    type_in_folder(cx);
    assert_eq!(draft(cx).folder.value(), "/edited");
    test_support::click(cx, "launcher-launch");
    assert_eq!(super::launch_tests::creates(&mut helm, cx).len(), 1);
}

/// The header's Close says "Cancel browsing" while the list is open, as the button beside the progress does, so it has
/// to work during the read too (R-KJ5VF, R-KB711). It must stop there: the user asked to end the read, not to lose the
/// session setup, and the second click of a double-click lands on the same button after it has come to mean closing New
/// (R-6V6DF). A separate click still closes New.
#[gpui::test]
fn the_header_close_cancels_a_pending_read_and_keeps_the_form(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx);
    test_support::click(cx, "launcher-browse");
    let request = asked(&mut helm, cx, "/tmp");
    let before = draft(cx);
    assert_eq!(
        name_of(cx, "launcher-close").as_deref(),
        Some("Cancel browsing")
    );
    let close = test_support::center(cx, "launcher-close");
    test_support::click(cx, "launcher-close");
    settle(cx);
    assert!(!has_node(cx, "launcher-browse-list"));
    assert_eq!(
        name_of(cx, "launcher-close").as_deref(),
        Some("Close session launcher"),
        "the premise: the button under the pointer now closes New"
    );
    test_support::click_again(cx, close);
    assert!(has_node(cx, "launcher-close"), "the double-click kept New");
    assert_eq!(draft(cx), before);
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-browse"));
    helm.reply(request, 200, Some(tmp_listing()));
    settle(cx);
    assert!(!has_node(cx, "launcher-browse-list"));
    test_support::click(cx, "launcher-close");
    assert!(!has_node(cx, "launcher-close"));
}

/// A launch can be waiting on a setting before there's a create to block Browse.
/// Both the pending read and the ensuing save must exclude a competing folder read.
/// While the question waits for an answer, Browse can start and must hold its launch and save buttons.
#[gpui::test]
fn browse_waits_for_a_launch_waiting_on_hook_setup(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx);
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    test_support::click(cx, super::view_tests::GROK);
    let read = super::view_tests::grok_read(&mut helm, cx);
    test_support::show_next_frame(cx);
    let browse = target_in_body(cx, "launcher-browse");
    let launch = test_support::center(cx, "launcher-launch");
    cx.update(|window, cx| {
        test_support::click_before_redraw(launch, window, cx);
        test_support::click_before_redraw(browse, window, cx);
    });
    settle(cx);
    assert!(helm.commands().is_empty());
    super::view_tests::answer_read(&mut helm, cx, read, Some(false));
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Set up and launch")
    );
    test_support::show_next_frame(cx);
    click_in_body(cx, "launcher-browse");
    let request = asked(&mut helm, cx, "/tmp");
    for id in [
        "prompt-confirm",
        "prompt-alternative-0",
        "prompt-alternative-1",
    ] {
        visible(cx, id);
        test_support::click(cx, id);
        settle(cx);
        assert!(helm.commands().is_empty(), "{id} sent a command");
        assert!(has_node(cx, "hook-setup-consent"));
        assert!(has_node(cx, "launcher-browse-pending"));
    }
    helm.reply(request, 200, Some(tmp_listing()));
    settle(cx);
    test_support::click(cx, "prompt-confirm");
    settle(cx);
    let writes = helm.commands();
    let [write] = writes.as_slice() else {
        panic!("one setup write: {writes:?}")
    };
    assert_eq!(write.method, farhelm_helm_client::Method::Put);
    click_in_body(cx, "launcher-browse");
    assert!(helm.commands().is_empty());
    helm.reply(write.id, 204, None);
    settle(cx);
    assert_eq!(super::launch_tests::creates(&mut helm, cx).len(), 1);
}

/// Browse is not offered for a managed checkout, whose folder does not exist yet, or in Restart with, which holds its
/// destination. Why: the old launcher drew no Browse there.
#[gpui::test]
fn browse_is_not_offered_where_the_folder_cannot_change(cx: &mut TestAppContext) {
    let (_helm, cx) = new_in_tmp(cx);
    test_support::frame(cx);
    assert!(
        cx.debug_bounds("launcher-browse").is_some(),
        "the premise: offered"
    );
    cx.update(|_, cx| {
        let launcher =
            crate::layers::last_opened::<super::view::Launcher>(cx).expect("a launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher.draft.choose_destination(DestinationKind::Checkout);
            cx.notify();
        });
    });
    settle(cx);
    test_support::frame(cx);
    assert!(
        cx.debug_bounds("launcher-browse").is_none(),
        "not for a managed checkout"
    );

    let mut source = super::draft_tests::session(super::view_tests::codex(None, None, None));
    source.restart_offer = farhelm_proto::RestartOffer::Resume;
    let (_helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::restart_with("missing", &source, Some(1)).unwrap(),
        fixture_hosts(&[0]),
    );
    test_support::frame(cx);
    assert!(
        cx.debug_bounds("launcher-host-row").is_some(),
        "the premise: Restart with's launcher is drawn"
    );
    assert!(
        cx.debug_bounds("launcher-browse").is_none(),
        "nor in Restart with"
    );
}

/// Replace with holds its host and its folder (R-8885F: the destination stays the source's), so Browse,
/// which picks another folder, is not offered there, as in Restart with. Why: a Browse pick that the request then
/// ignored, or one that moved the replacement out of the source's checkout, would contradict what the form shows.
#[gpui::test]
fn browse_is_not_offered_under_replace_withs_held_folder(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(super::view_tests::codex(None, None, None));
    let (_helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::replace_with("a", &source, Some(1)),
        fixture_hosts(&[0]),
    );
    assert!(
        draft(cx).holds(super::draft::Field::Destination),
        "the premise: Replace with holds its destination"
    );
    test_support::frame(cx);
    assert!(
        cx.debug_bounds("launcher-host-row").is_some(),
        "the premise: Replace with's launcher is drawn"
    );
    assert!(cx.debug_bounds("launcher-browse").is_none());
}

/// Choosing another host forgets the listing: it named the folders of the host it was asked of. Why: taking one would
/// launch on the new host in a folder listed on the old one.
#[gpui::test]
fn a_host_change_forgets_the_listing(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "/tmp".into(), None),
        fixture_hosts(&[0, 4]),
    );
    test_support::click(cx, "launcher-browse");
    let request = browse_request(&mut helm, cx).expect("Browse asked the host");
    helm.reply(request.id, 200, Some(tmp_listing()));
    settle(cx);
    assert!(
        name_of(cx, "launcher-browse-use").is_some(),
        "the premise: listed"
    );
    let other = fixture_hosts(&[0, 4]).entries[1]
        .key
        .parse::<i64>()
        .expect("the premise: a second host");
    cx.update(|_, cx| {
        let launcher =
            crate::layers::last_opened::<super::view::Launcher>(cx).expect("a launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher.draft.choose_host(other, "/tmp".into());
            cx.notify();
        });
    });
    settle(cx);
    assert_eq!(draft(cx).host, Some(other), "the premise: the host changed");
    assert_eq!(name_of(cx, "launcher-browse-use"), None);
}

/// Keep the paths together in Destination. Use shares the header with Cancel, and the navigation rows
/// keep the old picker's full-width targets. Ordinary buttons would be shorter and only as wide as the path.
#[gpui::test]
fn the_listings_entries_are_wide_and_tall(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_in_tmp(cx);
    test_support::click(cx, "launcher-browse");
    let request = browse_request(&mut helm, cx).expect("Browse asked the host");
    helm.reply(request.id, 200, Some(tmp_listing()));
    settle(cx);
    let list = test_support::bounds(cx, "launcher-browse-list");
    let card = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-destination-section"))
        .expect("the Destination card")
        .bounds;
    assert!(list.top() >= test_support::bounds(cx, "launcher-address").bottom());
    assert!(
        list.bottom() <= card.bottom(),
        "the listing stays inside Destination"
    );
    let pick = test_support::bounds(cx, "launcher-browse-use");
    let cancel = test_support::bounds(cx, "launcher-browse-cancel");
    assert!(pick.left() >= cancel.right() && pick.size.height >= px(38.));
    assert_eq!(pick.right(), list.right());
    for entry in ["launcher-browse-parent", "launcher-browse-child-/tmp/a"] {
        let bounds = test_support::bounds(cx, entry);
        assert_eq!(
            bounds.size.width, list.size.width,
            "{entry} spans the listing"
        );
        assert!(
            bounds.size.height >= gpui::px(38.),
            "{entry} is at least 38 pixels high: {bounds:?}"
        );
    }
}
