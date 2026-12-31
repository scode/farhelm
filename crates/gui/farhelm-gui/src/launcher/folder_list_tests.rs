//! Tests of the folder field's dropdown and the launch-history read behind it: the rules for which recent folders show
//! and how a long one is labelled, without a window, then the real launcher over the helm client's fake: the read the
//! launcher sends, the rows it draws from the answer, the keys and clicks that take a row, and an answer that arrives
//! for a host the launcher has left.
//!
//! The old app's folder-picker tests at reference commit `24bc0580` (`folder_dropdown_*` in `list/create_form.rs`) are
//! the oracle for the pure rules; the view cases port the composer cases of `sidebar.spec.ts` that need no Browse.

use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::session_requests::LaunchHistoryReply;
use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};
use gpui::{
    Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext, VisualTestContext,
};
use serde_json::json;

use super::draft::LaunchDraft;
use super::recents_view_tests::answer_history;
use super::view::{recent_folders_for_tests as recent_folders, tail_label_for_tests as tail_label};
use super::view_tests::{
    click_in_body, codex, draft, fixture_hosts, has_node, launcher_with_hosts, name_of, read,
    shown_refusal,
};
use crate::layers;
use crate::test_support::{self, keys, press, settle};

// ---- The rules -----------------------------------------------------------------------------------------------------

/// A seeded folder (the open session's, `~`, a Clone's) shows every recent folder, while one the user typed in filters
/// them by what is typed, ignoring case; either way at most eight, newest first as the helm sent them. Why: a seed is
/// not a search, and filtering on it would hide the recents the user opened the list to see (old
/// `folder_dropdown_filters_only_typed_text_and_caps_matches`).
#[test]
fn recent_folders_filter_only_typed_text_and_keep_eight() {
    let paths: Vec<String> = (0..10).map(|n| format!("/src/app{n}")).collect();
    let reply: LaunchHistoryReply = serde_json::from_value(history(
        &paths.iter().map(String::as_str).collect::<Vec<_>>(),
    ))
    .unwrap();
    let all = recent_folders(&reply.folders, "~", false);
    assert_eq!(all.len(), 8, "a seed filters nothing but the count");
    assert_eq!(all[0].display_cwd, "/src/app0", "newest first, as sent");
    let typed = recent_folders(&reply.folders, "APP1", true);
    assert_eq!(typed, [&reply.folders[1]]);
    assert!(recent_folders(&reply.folders, "nope", true).is_empty());
}

/// A label keeps a long path's end behind an ellipsis, at most 36 characters, and never keeps part of an escaped
/// character: an escape the cut would split goes with the cut-off start. Why: the end of a path is what tells two
/// recent folders apart, and half of a `<U+202E>` could pass for path text (old `folder_dropdown_labels_*`).
#[test]
fn labels_keep_the_end_without_splitting_an_escape() {
    assert_eq!(tail_label("~/src"), "~/src");
    let long = format!("/{}/end", "a".repeat(40));
    let label = tail_label(&long);
    assert_eq!(label.chars().count(), 36);
    assert!(label.starts_with('…') && label.ends_with("/end"), "{label}");
    // The escape `<U+202E>` sits where the cut falls: it is dropped whole, never shown in part.
    let path = format!("/{}\u{202e}{}", "b".repeat(30), "c".repeat(30));
    let label = tail_label(&path);
    assert!(!label.contains("U+202E") && !label.contains('>'), "{label}");
    assert!(label.ends_with(&"c".repeat(30)), "{label}");
    // A shorter path keeps its escape whole and escaped.
    assert_eq!(tail_label("/x\u{202e}y"), "/x<U+202E>y");
    // A literal `<U+` typed in a path is escaped too (its `<` as `<U+003C>`), so a cut there drops that escape whole.
    let literal = format!("/{}<U+{}", "d".repeat(28), "e".repeat(30));
    let label = tail_label(&literal);
    assert!(!label.contains("003C") && !label.contains('>'), "{label}");
    assert!(label.ends_with(&"e".repeat(30)), "{label}");
    // The cut crosses a five-digit escape. Keep the Unicode tail by scalar count, even though it uses more bytes.
    let ending = "é".repeat(33);
    let multibyte = format!("/{}\u{1d173}{ending}", "f".repeat(30));
    assert_eq!(tail_label(&multibyte), format!("…{ending}"));
}

// ---- The launcher --------------------------------------------------------------------------------------------------

/// The launch-history reads the window sent since the last call, as (command id, path); every other command is answered
/// at once with an empty body.
fn history_reads(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<(u64, String)> {
    cx.run_until_parked();
    let mut reads = Vec::new();
    for command in helm.commands() {
        if command.path.starts_with("/api/launch-history") {
            reads.push((command.id, command.path));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    reads
}

/// The helm's history answer with `folders`, newest first.
fn history(folders: &[&str]) -> serde_json::Value {
    json!({
        "launches": [],
        "folders": folders.iter().map(|folder| json!({
            "host": 1,
            "canonical_cwd": folder,
            "canonical_proven": true,
            "display_cwd": folder,
            "created_at": 1,
            "creation_seq": null,
        })).collect::<Vec<_>>(),
        "checkout_config_revision": 1,
    })
}

/// New on host1 (connected, local) at `~`, with host2 (connecting) beside it, the history read answered with `folders`.
fn launcher_with_history<'a>(
    cx: &'a mut TestAppContext,
    folders: &[&str],
) -> (FakeHelm, &'a mut VisualTestContext) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        fixture_hosts(&[0, 1]),
    );
    let reads = history_reads(&mut helm, cx);
    let [(id, path)] = &reads[..] else {
        panic!("one history read, not {reads:?}");
    };
    assert!(path.ends_with("launch-history?host=1"), "{path}");
    helm.reply(*id, 200, Some(history(folders)));
    settle(cx);
    (helm, cx)
}

/// Look up a choice by the order the user sees. Its position can change while its element id stays the same.
pub(super) fn folder_name(cx: &mut VisualTestContext, index: usize) -> Option<String> {
    test_support::folder_row(&test_support::frame(cx), index)
        .and_then(test_support::spoken)
        .map(str::to_owned)
}

/// The selected state a screen reader gets for the first choice. Hover alone must leave it unset.
fn first_selected(cx: &mut VisualTestContext) -> Option<bool> {
    test_support::folder_row(&test_support::frame(cx), 0).and_then(|row| row.selected)
}

/// Like `view_tests::recent_row`, give the debug-bounds helpers a static selector for the row just drawn.
fn folder_id(cx: &mut VisualTestContext, index: usize) -> &'static str {
    test_support::folder_row(&test_support::frame(cx), index)
        .and_then(|row| row.element_id.as_deref())
        .expect("folder option drawn")
        .to_owned()
        .leak()
}

/// Click the first choice by the id from this frame, independent of its spelling or installation.
pub(super) fn click_first_folder(cx: &mut VisualTestContext) {
    let id = folder_id(cx, 0);
    test_support::click(cx, id);
}

/// Whether the folder list was drawn in the last frame.
fn list_shown(cx: &mut VisualTestContext) -> bool {
    test_support::frame(cx);
    cx.debug_bounds("launcher-folder-list").is_some()
}

/// Focus the folder field, which opens its list.
fn focus_folder(cx: &mut VisualTestContext) {
    click_in_body(cx, "launcher-folder");
    assert!(
        read(cx, |launcher, window, cx| launcher
            .folder
            .focus_handle(cx)
            .is_focused(window)),
        "the premise: the click focused the folder field"
    );
}

/// Keep the old options on screen until the new history arrives. The launcher's normal reconnect path
/// would clear the list and lose the press before the replacement could inherit it.
fn refresh_history(helm: &mut FakeHelm, cx: &mut VisualTestContext, reply: &serde_json::Value) {
    cx.update(|window, cx| {
        super::entry::open_launcher(window, cx)
            .expect("launcher open")
            .update(cx, |launcher, cx| {
                launcher.refresh_folder_history_for_tests(cx)
            });
    });
    settle(cx);
    answer_history(helm, cx, reply);
}

/// Press a visible option, present its replacement and release over that replacement. Compare the draft
/// immediately before and after release since the refresh itself may legitimately decide a pending default.
/// A fresh click at the same point proves the replacement was reachable and must take it.
fn replace_pressed_row(
    cx: &mut VisualTestContext,
    index: usize,
    before: &str,
    after: &str,
    refresh: impl FnOnce(&mut VisualTestContext),
) {
    let pressed = folder_id(cx, index);
    assert_eq!(name_of(cx, pressed).as_deref(), Some(before));
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, pressed);
    cx.simulate_mouse_move(at, None, Modifiers::none());
    assert!(super::view_tests::focused(
        cx,
        super::view_tests::Field::Folder
    ));
    let [down, up] = test_support::click_at(at);
    cx.update(|window, cx| {
        window.dispatch_event(down, cx);
    });
    settle(cx);
    assert!(list_shown(cx));
    refresh(cx);
    let replacement = folder_id(cx, index);
    assert_eq!(name_of(cx, replacement).as_deref(), Some(after));
    test_support::show_next_frame(cx);
    assert!(test_support::bounds(cx, replacement).contains(&at));
    let refreshed = draft(cx);
    cx.update(|window, cx| {
        window.dispatch_event(up, cx);
    });
    settle(cx);
    assert_eq!(draft(cx), refreshed, "release must choose neither row");
    assert!(list_shown(cx));
    assert_ne!(
        pressed, replacement,
        "a replacement needs its own hover and press state"
    );
    assert!(super::view_tests::focused(
        cx,
        super::view_tests::Field::Folder
    ));
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
    assert!(!list_shown(cx));
    assert!(draft(cx).folder.is_touched());
}

/// Both resets put the same text in Folder. In a remote Clone only Local home switches machines, so
/// neither the old row nor Home moving under the pointer can take the release.
#[gpui::test]
fn local_home_replaced_by_home_ignores_the_release(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(codex(None, None, None));
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::clone_of(&source, Some(2)),
        two_connected_hosts(),
    );
    let mut first = history(&["/one"]);
    first["folders"][0]["host"] = json!(2);
    let mut next = history(&["/two", "/one"]);
    for row in next["folders"].as_array_mut().unwrap() {
        row["host"] = json!(2);
    }
    answer_history(&mut helm, cx, &first);
    focus_folder(cx);
    assert_eq!(draft(cx).host, Some(2));
    replace_pressed_row(
        cx,
        2,
        "Reset destination to local home",
        "Reset folder to home",
        |cx| {
            refresh_history(&mut helm, cx, &next);
        },
    );
    assert_eq!(draft(cx).host, Some(2));
    assert_eq!(draft(cx).folder.value(), "~");
}

/// A newer launch of the same folder doesn't change the choice. Replacing every id on refresh
/// would discard this press along with the ones that really did lose their targets.
#[gpui::test]
fn a_press_survives_a_refresh_of_the_same_folder(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_history(cx, &["/src"]);
    focus_folder(cx);
    let id = folder_id(cx, 0);
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, id);
    let [down, up] = test_support::click_at(at);
    cx.update(|window, cx| window.dispatch_event(down, cx));
    settle(cx);
    let mut next = history(&["/src"]);
    next["folders"][0]["created_at"] = json!(2);
    refresh_history(&mut helm, cx, &next);
    test_support::show_next_frame(cx);
    assert_eq!(folder_id(cx, 0), id);
    assert!(test_support::bounds(cx, id).contains(&at));
    assert!(!draft(cx).folder.is_touched());
    cx.update(|window, cx| window.dispatch_event(up, cx));
    settle(cx);
    assert!(draft(cx).folder.is_touched());
    assert_eq!(draft(cx).folder.value(), "/src");
    assert!(!list_shown(cx));
}

/// A new spelling of the same canonical folder changes the text a pick would insert. It must lose the
/// old spelling's press even when the paths differ only by the suffix the hover owner uses.
#[gpui::test]
fn a_replaced_recent_folder_ignores_the_release(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_history(cx, &["/src"]);
    focus_folder(cx);
    let mut next = history(&["/src"]);
    next["folders"][0]["display_cwd"] = json!("/src-tooltip-owner");
    replace_pressed_row(cx, 0, "/src", "/src-tooltip-owner", |cx| {
        refresh_history(&mut helm, cx, &next);
    });
    assert_eq!(draft(cx).folder.value(), "/src-tooltip-owner");
}

/// A stationary pointer must not leave the previous path's help over a different folder. Hovering
/// must also leave Enter unbound to any row.
#[gpui::test]
fn a_replaced_folder_loses_its_hover_help(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_history(cx, &["/old"]);
    focus_folder(cx);
    let old = folder_id(cx, 0);
    let at = test_support::center(cx, old);
    let help = crate::session_list::host_rail::tests::hover_help(cx, old);
    assert_eq!(help.as_deref(), Some("/old"));
    assert_eq!(first_selected(cx), Some(false));
    refresh_history(&mut helm, cx, &history(&["/new"]));
    test_support::show_next_frame(cx);
    let new = folder_id(cx, 0);
    assert_eq!(folder_name(cx, 0).as_deref(), Some("/new"));
    assert!(test_support::bounds(cx, new).contains(&at));
    let shown = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|tip| tip.text.to_string())
    };
    assert_ne!(shown(cx).as_deref(), Some("/old"));
    test_support::advance(cx, layers::HOVER_DELAY);
    assert_eq!(shown(cx).as_deref(), Some("/new"));
}

/// Launches through a repointed symlink can have identical display paths on the same installation.
/// The history can offer both at once, even when one target ends in the suffix used by the other's
/// tooltip owner. Only a fresh click picks the original spelling after a reorder.
#[gpui::test]
fn a_repointed_folder_keeps_the_two_history_rows_distinct(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        fixture_hosts(&[0]),
    );
    let mut reply = history(&["~/link", "~/link"]);
    reply["folders"][0]["canonical_cwd"] = json!("/first");
    reply["folders"][1]["canonical_cwd"] = json!("/first-tooltip-owner");
    answer_history(&mut helm, cx, &reply);
    focus_folder(cx);
    let second = folder_id(cx, 1);
    assert_ne!(folder_id(cx, 0), second);
    assert_ne!(format!("{}-tooltip-owner", folder_id(cx, 0)), second);
    reply["folders"].as_array_mut().unwrap().reverse();
    replace_pressed_row(cx, 0, "~/link", "~/link", |cx| {
        refresh_history(&mut helm, cx, &reply);
        assert_eq!(
            folder_id(cx, 0),
            second,
            "the id follows the canonical path"
        );
    });
    assert_eq!(draft(cx).folder.value(), "~/link");
}

/// A reconnect can draw an intermediate empty list. Also check the ids directly so that intervening
/// frame cannot mask a row keyed by the host number alone.
#[gpui::test]
fn the_same_folder_on_another_installation_ignores_the_release(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_history(cx, &["/work"]);
    focus_folder(cx);
    replace_pressed_row(cx, 0, "/work", "/work", |cx| {
        super::view_tests::retarget_history_host(&mut helm, cx);
        answer_history(&mut helm, cx, &history(&["/work"]));
    });
    let taken = draft(cx);
    assert_eq!(taken.folder.value(), "/work");
    assert_eq!(
        taken.folder_install.unwrap().identity.as_deref(),
        Some("replacement-installation")
    );
}

/// A late history reply can clear New's highlighted folder. Enter still belongs to that pick until redraw.
#[gpui::test]
fn a_history_reply_cannot_turn_new_folder_enter_into_a_launch(cx: &mut TestAppContext) {
    let mut draft = LaunchDraft::new(Some(1), "~".into(), None);
    draft.choose_harness(farhelm_proto::LaunchHarness::Codex, None, None);
    let (helm, cx) = launcher_with_hosts(cx, draft, fixture_hosts(&[0]));
    assert_history_reply_drops_enter(helm, cx, "host=1", "/api/sessions");
}

/// A prefilled Clone can already launch, so a lost folder pick must also consume its queued Enter.
#[gpui::test]
fn a_history_reply_cannot_turn_clone_folder_enter_into_a_launch(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(codex(None, None, None));
    let (helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::clone_of(&source, Some(1)),
        fixture_hosts(&[0]),
    );
    assert_history_reply_drops_enter(helm, cx, "host=1", "/api/sessions");
}

/// Offer Home before history returns, then dispatch Enter with changed rows that have been drawn but never shown.
fn assert_history_reply_drops_enter(
    mut helm: FakeHelm,
    cx: &mut VisualTestContext,
    host: &str,
    route: &str,
) {
    let reads = history_reads(&mut helm, cx);
    let [(read, path)] = reads.as_slice() else {
        panic!("one history read, got {reads:?}")
    };
    assert!(path.ends_with(host), "{path}");
    focus_folder(cx);
    keys(cx, "down");
    test_support::show_next_frame(cx);
    assert_eq!(folder_name(cx, 0).as_deref(), Some("Reset folder to home"));
    assert_eq!(first_selected(cx), Some(true));

    helm.reply(*read, 200, Some(history(&["/src/recent"])));
    settle(cx);
    assert_eq!(folder_name(cx, 0).as_deref(), Some("/src/recent"));
    assert_eq!(first_selected(cx), Some(false));
    let after_reply = draft(cx);
    // Raw input sees the drawn frame without presenting it, as with a queued key behind the reply.
    cx.simulate_keystrokes("enter");
    assert!(super::launch_tests::sent_to(&mut helm, cx, route).is_empty());
    assert_eq!(draft(cx), after_reply, "the queued Enter picks nothing");
    keys(cx, "enter");
    assert_eq!(super::launch_tests::sent_to(&mut helm, cx, route).len(), 1);
}

/// A template batch can change the filter while the folder field still holds focus. Enter cannot pick the row that
/// inherited the selected index, or launch a prefilled Clone, before the new choice is visible. (Replace with used to
/// carry this case; it now holds the source's folder and has no folder list.)
#[gpui::test]
fn a_template_batch_cannot_turn_folder_enter_into_a_different_action(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(codex(None, None, None));
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::clone_of(&source, Some(1)),
        fixture_hosts(&[0]),
    );
    let [(read, path)] = &history_reads(&mut helm, cx)[..] else {
        panic!("expected one history read");
    };
    assert!(path.ends_with("host=1"), "{path}");
    helm.reply(*read, 200, Some(history(&["/src/recent"])));
    settle(cx);
    focus_folder(cx);
    test_support::select_all_text(cx);
    cx.simulate_input("recent");
    keys(cx, "down");
    test_support::show_next_frame(cx);
    assert_eq!(folder_name(cx, 0).as_deref(), Some("/src/recent"));
    assert_eq!(first_selected(cx), Some(true));

    cx.update(|window, cx| {
        let launcher = super::entry::open_launcher(window, cx).expect("Clone stays open");
        launcher.update(cx, |launcher, cx| {
            launcher.apply_batch(
                |draft, _, _| {
                    draft.edit_folder("/opt/elsewhere".into());
                    Ok(super::view::BatchApplied {
                        notice: None,
                        note: None,
                        template: None,
                        switched_agent: false,
                        escalation: None,
                        folder_set: true,
                        model_set: false,
                    })
                },
                window,
                cx,
            );
        });
    });
    assert_eq!(draft(cx).folder.value(), "/opt/elsewhere");
    cx.simulate_keystrokes("enter");
    assert!(super::launch_tests::sent_to(&mut helm, cx, "/api/sessions").is_empty());
    assert_eq!(draft(cx).folder.value(), "/opt/elsewhere");
}

/// The launcher reads the chosen host's history when it opens, and focusing the folder field lists its recent folders
/// under the Recent heading, then Home and Local home under Reset, each named for assistive technology. Why: R-ZW3TV:
/// the folder field's dropdown "lists up to eight recent folders and Home/Local home under Reset".
#[gpui::test]
fn focusing_the_folder_lists_recent_folders_and_resets(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_with_history(cx, &["/src/new", "/src/old"]);
    focus_folder(cx);
    assert!(list_shown(cx), "focusing the field opens the list");
    assert_eq!(folder_name(cx, 0).as_deref(), Some("/src/new"));
    assert_eq!(folder_name(cx, 1).as_deref(), Some("/src/old"));
    assert_eq!(folder_name(cx, 2).as_deref(), Some("Reset folder to home"));
    assert_eq!(
        folder_name(cx, 3).as_deref(),
        Some("Reset destination to local home")
    );
}

/// A recent folder with a hidden character is picked as it is and shown spelled out in the field, as its row was. Why:
/// the row and the field must name the same folder, the one the launch will use (R-07RYQ, R-YQCPT).
#[gpui::test]
fn a_picked_folder_with_a_hidden_character_is_spelled_out(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_with_history(cx, &["/src/\u{202e}new"]);
    focus_folder(cx);
    assert_eq!(folder_name(cx, 0).as_deref(), Some("/src/<U+202E>new"));
    click_first_folder(cx);
    assert_eq!(draft(cx).folder.value(), "/src/\u{202e}new");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.folder.text(cx).to_string()),
        "/src/<U+202E>new"
    );
}

/// Group headings do no picking. Clicking one leaves the folder field and its list alone, and a cut row still
/// offers the full path on hover.
#[gpui::test]
fn a_folder_heading_keeps_focus_and_a_cut_row_shows_its_full_path(cx: &mut TestAppContext) {
    let long = "/src/a-long-parent-directory-that-will-be-cut/saved-project";
    let (_helm, cx) = launcher_with_history(cx, &[long]);
    focus_folder(cx);
    assert!(list_shown(cx));
    let nodes = test_support::frame(cx);
    let heading = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-folder-recent"))
        .expect("the Recent heading is drawn");
    cx.simulate_click(heading.bounds.center(), gpui::Modifiers::none());
    settle(cx);
    assert!(list_shown(cx), "the heading keeps the list open");
    assert!(
        super::view_tests::focused(cx, super::view_tests::Field::Folder),
        "the keyboard stays in the field"
    );
    assert!(
        crate::session_list::tests::painted(&test_support::frame(cx))
            .iter()
            .any(|text| text.starts_with('…') && text.ends_with("/saved-project"))
    );
    let id = folder_id(cx, 0);
    let full = crate::session_list::host_rail::tests::hover_help(cx, id);
    assert_eq!(full.as_deref(), Some(long));
}

/// Launch is a separate pointer action even while the folder popup is open. Closing it at the press cannot
/// move the action away from the release, and its highlighted history does not replace the typed folder.
#[gpui::test]
fn a_press_on_launch_uses_the_typed_folder_with_its_list_open(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_history(cx, &["/src/recent"]);
    super::folder_default_tests::edit_draft(cx, |draft| {
        draft.choose_tab(super::draft::Tab::Command);
        draft.edit_command("true".into());
        draft.choose_command_yolo(false);
    });
    focus_folder(cx);
    crate::test_support::select_all_text(cx);
    cx.simulate_input("/src");
    settle(cx);
    keys(cx, "down");
    assert_eq!(first_selected(cx), Some(true));
    assert_eq!(
        draft(cx).folder.value(),
        "/src",
        "the selected row is still only offered"
    );
    assert!(list_shown(cx), "the list is open at mouse-down");
    assert!(super::launch_tests::creates(&mut helm, cx).is_empty());
    let at = test_support::center(cx, "launcher-launch");
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    });
    settle(cx);
    assert!(!list_shown(cx), "mouse-down closed the list");
    assert!(test_support::bounds(cx, "launcher-launch").contains(&at));
    cx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::none(),
        click_count: 1,
    });
    let sent = super::launch_tests::creates(&mut helm, cx);
    let [create] = sent.as_slice() else {
        panic!("one launch at the same pointer position: {sent:?}");
    };
    assert_eq!(create.body.as_ref().unwrap()["cwd"], "/src");
}

/// An arrow highlights a row and Enter takes it without launching; with the list open and nothing highlighted, Enter
/// launches as from any field (here an incomplete draft says why) and closes the list, so the refused launch's controls
/// below the field are not left under it. Why: R-9XP79: "In the editable folder field, Enter picks an arrow-highlighted
/// dropdown entry without launching; with none highlighted it launches", and R-NE0C2: "an Enter that submits a launch
/// also closes the list, whether the launch is accepted or refused".
#[gpui::test]
fn enter_takes_a_highlighted_row_and_otherwise_launches(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_with_history(cx, &["/src/new", "/src/old"]);
    focus_folder(cx);
    keys(cx, "down down enter");
    let taken = draft(cx);
    assert_eq!(taken.folder.value(), "/src/old");
    assert!(
        taken.folder.is_touched(),
        "a taken row is the user's own choice"
    );
    assert_eq!(shown_refusal(cx), None, "taking a row launched nothing");
    assert!(!list_shown(cx), "and closed the list");
    keys(cx, "x");
    assert!(
        list_shown(cx),
        "the premise: typing opened the list, with nothing highlighted"
    );
    keys(cx, "enter");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Choose an agent or shell before launching"),
        "with nothing highlighted, Enter presses Launch"
    );
    assert!(!list_shown(cx), "and closes the list, refused or not");
}

/// Clone filters using the underlying folder after an edit. The visible spelling can also be a different path on disk.
#[gpui::test]
fn a_clone_folder_edit_filters_by_the_underlying_path(cx: &mut TestAppContext) {
    let raw = "/src/work\u{200b}box";
    let literal = "/src/work<U+200B>box";
    let mut source = super::draft_tests::session(super::view_tests::codex(None, None, None));
    source.cwd = raw.into();
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::clone_of(&source, Some(1)),
        fixture_hosts(&[0]),
    );
    let reads = history_reads(&mut helm, cx);
    let [(id, path)] = &reads[..] else {
        panic!("one history read, not {reads:?}");
    };
    assert!(path.ends_with("launch-history?host=1"), "{path}");
    helm.reply(*id, 200, Some(history(&[literal, raw])));
    settle(cx);
    focus_folder(cx);
    assert_eq!(folder_name(cx, 0), Some(tail_label(literal)));
    assert_eq!(folder_name(cx, 1), Some(tail_label(raw)));
    keys(cx, "end x backspace");
    assert!(draft(cx).folder.is_touched());
    assert_eq!(folder_name(cx, 0), Some(tail_label(raw)));
    assert_eq!(folder_name(cx, 1).as_deref(), Some("Reset folder to home"));
}

/// Typing filters the recents by what is typed (ignoring case), drops the highlight so Enter launches rather than
/// taking a row, and reopens a list Escape closed; a click takes a row. Why: once the user types, the list is a search
/// of their history (old `folder_suggestions`), and typing also opens a closed list (R-NE0C2).
#[gpui::test]
fn typing_filters_reopens_and_drops_the_highlight(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_with_history(cx, &["/src/new", "/src/old"]);
    focus_folder(cx);
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.folder.text(cx).to_string()),
        "~",
        "the premise: the field holds the one-character seed, so one Backspace empties it"
    );
    keys(cx, "escape");
    assert!(!list_shown(cx), "the premise: Escape closed the list");
    keys(cx, "backspace");
    assert!(list_shown(cx), "typing reopens it");
    keys(cx, "down");
    cx.simulate_input("OLD");
    settle(cx);
    assert_eq!(folder_name(cx, 0).as_deref(), Some("/src/old"));
    assert_eq!(
        folder_name(cx, 1).as_deref(),
        Some("Reset folder to home"),
        "only the matching recent folder is left"
    );
    keys(cx, "enter");
    assert!(
        shown_refusal(cx).is_some(),
        "typing dropped the highlight, so Enter pressed Launch instead of taking a row"
    );
    assert_eq!(draft(cx).folder.value(), "OLD");
    // Enter closed the list; leaving the field and coming back opens it again, still filtered by what was typed.
    test_support::click(cx, "launcher-search-row");
    focus_folder(cx);
    click_first_folder(cx);
    assert_eq!(draft(cx).folder.value(), "/src/old");
}

/// A picked folder is not a search: after taking Home, the next list shows every recent folder again. Why: R-ZW3TV: "an
/// untouched prefilled field shows the newest eight; typing filters", and the old case "composer folder dropdown
/// preserves keyboard launch and grouped history" expected all eight after Reset folder to home.
#[gpui::test]
fn a_picked_folder_does_not_filter_the_next_list(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_with_history(cx, &["/src/new", "/src/old"]);
    focus_folder(cx);
    keys(cx, "down down down enter");
    let taken = draft(cx);
    assert!(
        taken.folder.value() == "~" && taken.folder.is_touched(),
        "the premise: Home was taken (the seed was untouched)"
    );
    assert_eq!(shown_refusal(cx), None, "and nothing launched");
    test_support::click(cx, "launcher-search-row");
    focus_folder(cx);
    assert_eq!(folder_name(cx, 0).as_deref(), Some("/src/new"));
    assert_eq!(folder_name(cx, 1).as_deref(), Some("/src/old"));
}

/// Local home makes the local host the target with `~` as its folder, as the old Reset row did; Home keeps the host.
/// Why: Local home is a deliberate choice of this machine, not just a folder. A Clone's inherited host starts
/// unchecked for Save as template. Local home counts as a hand pick so the user can carry the local host in a template.
#[gpui::test]
fn local_home_moves_and_marks_the_host_chosen(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::clone_of(
            &super::draft_tests::session(super::view_tests::codex(None, None, None)),
            Some(2),
        ),
        fixture_hosts(&[0, 1]),
    );
    assert!(
        history_reads(&mut helm, cx).is_empty(),
        "the premise: host2 is not connected, so its history is not read"
    );
    assert_eq!(draft(cx).host, Some(2));
    assert!(
        !draft(cx).host_chosen,
        "the premise: the remote host was inherited"
    );
    focus_folder(cx);
    assert!(list_shown(cx));
    assert_eq!(
        name_of(cx, "launcher-folder-empty").as_deref(),
        Some("No recent folders")
    );
    // Rows: Home (0), Local home (1).
    keys(cx, "down down enter");
    let moved = draft(cx);
    assert_eq!(moved.host, Some(1));
    assert_eq!(moved.folder.value(), "~");
    assert!(moved.host_chosen, "Local home counts as choosing the host");
}

/// Local home explicitly picks the host even when the local host was already shown. Save as template is where
/// that otherwise invisible change matters: its Host checkbox becomes checked.
#[gpui::test]
fn local_home_checks_the_template_host_even_when_already_local(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_with_history(cx, &[]);
    test_support::click(cx, "launcher-harness-Codex");
    assert_eq!(draft(cx).host, Some(1));
    let host_checkbox = |cx: &mut VisualTestContext| {
        test_support::frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("save-template-field-host"))
            .and_then(|node| node.toggled)
    };

    test_support::click(cx, "launcher-save-template");
    assert_eq!(host_checkbox(cx), Some(gpui::Toggled::False));
    keys(cx, "escape");
    assert!(host_checkbox(cx).is_none(), "Escape closed the panel");

    focus_folder(cx);
    assert_eq!(
        folder_name(cx, 1).as_deref(),
        Some("Reset destination to local home")
    );
    keys(cx, "down down enter");
    assert_eq!(draft(cx).host, Some(1), "the visible host is unchanged");
    test_support::click(cx, "launcher-save-template");
    assert_eq!(host_checkbox(cx), Some(gpui::Toggled::True));
}

/// host1 and host2 from the helm's fixture, both connected (the fixture's host2 is connecting).
fn two_connected_hosts() -> farhelm_proto::ui_channel::CollectionState {
    let mut hosts = fixture_hosts(&[0, 1]);
    let mut connected = hosts.entries[0].value["state"].clone();
    // host2 is its own installation, not a second claim on host1's.
    connected["identity"] = serde_json::json!("identity2");
    hosts.entries[1].value["state"] = connected;
    hosts
}

/// Each host gets its own read at once, and an answer that arrives after the launcher moved to another host is not
/// shown for it: the list only ever shows the chosen host's folders, then that host's own answer. Why: R-5QZ93: history
/// is per host installation, and a late answer must not show another host's folders.
#[gpui::test]
fn a_late_answer_for_another_host_is_dropped(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "~".into(), None),
        two_connected_hosts(),
    );
    let reads = history_reads(&mut helm, cx);
    let [(first, path)] = &reads[..] else {
        panic!("one history read, not {reads:?}");
    };
    assert!(path.ends_with("host=1"), "{path}");
    assert!(
        read(cx, |launcher, window, cx| launcher
            .search
            .focus_handle(cx)
            .is_focused(window)),
        "the premise: focus starts in the search box"
    );
    cx.simulate_input("host:host2");
    settle(cx);
    keys(cx, "enter");
    assert_eq!(draft(cx).host, Some(2), "the premise: host2 is chosen");
    let reads = history_reads(&mut helm, cx);
    let [(second, path)] = &reads[..] else {
        panic!("one read for host2, not {reads:?}");
    };
    assert!(path.ends_with("host=2"), "{path}");
    // The fake answers in order, so host1's read is answered first; it must not show for host2.
    helm.reply(*first, 200, Some(history(&["/src/host1-only"])));
    settle(cx);
    focus_folder(cx);
    assert_eq!(
        name_of(cx, "launcher-folder-empty").as_deref(),
        Some("No recent folders"),
        "host1's late answer is not shown for host2"
    );
    helm.reply(*second, 200, Some(history(&["/src/host2"])));
    settle(cx);
    assert_eq!(
        folder_name(cx, 0).as_deref(),
        Some("/src/host2"),
        "host2's own answer shows"
    );
}

/// Replace with keeps its host and folder (R-8885F), so it offers no folder field and no folder list:
/// neither recent folders, Home, nor Local home, any of which would move the replacement away from the source's
/// folder. Specified: the folder is drawn read-only and clicking it lists nothing.
#[gpui::test]
fn replace_with_offers_no_folder_list(cx: &mut TestAppContext) {
    let source = super::draft_tests::session(super::view_tests::codex(None, None, None));
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::replace_with("a", &source, Some(1)),
        fixture_hosts(&[0, 1]),
    );
    history_reads(&mut helm, cx);
    test_support::frame(cx);
    assert!(
        cx.debug_bounds("launcher-folder").is_none(),
        "no editable folder"
    );
    click_in_body(cx, "launcher-folder-held");
    assert!(!list_shown(cx), "and no list to pick another from");
    assert_eq!(folder_name(cx, 0), None);
}

/// Escape closes the list before the launcher, so a second Escape closes the launcher; Tab closes the list and moves
/// focus on. Why: the list is the field's, and the keys that leave it must not also act on the dialog (the old case
/// "composer folder dropdown preserves keyboard launch and grouped history").
#[gpui::test]
fn escape_and_tab_close_the_list_first(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_with_history(cx, &["/src/new"]);
    focus_folder(cx);
    keys(cx, "tab");
    assert!(!list_shown(cx), "Tab closes the list");
    assert!(
        !read(cx, |launcher, window, cx| launcher
            .folder
            .focus_handle(cx)
            .is_focused(window)),
        "and moves focus on"
    );
    focus_folder(cx);
    assert!(list_shown(cx), "the premise: the list is open again");
    keys(cx, "escape");
    assert!(!list_shown(cx), "Escape closes the list");
    assert!(
        cx.update(|_, cx| layers::last_opened::<super::view::Launcher>(cx).is_some()),
        "and leaves the launcher open"
    );
    keys(cx, "escape");
    assert!(
        cx.update(|_, cx| layers::last_opened::<super::view::Launcher>(cx).is_none()),
        "a second Escape closes the launcher"
    );
}

/// Escape held a moment too long used to close the list and then the launcher, with everything typed in it (R-X7RG1).
/// Specified for the folder list and the host picker: a fresh Escape closes the list, its held repeat nothing more, and
/// a fresh one after that closes the launcher, however soon (R-RPNXY).
#[gpui::test]
fn a_held_escape_closes_one_list_and_keeps_the_launcher(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_with_history(cx, &["/src/new"]);
    click_in_body(cx, "launcher-name");
    cx.simulate_input("typed");
    settle(cx);
    for (field, list) in [
        ("launcher-folder", "launcher-folder-list"),
        ("launcher-host", "launcher-host-list"),
    ] {
        click_in_body(cx, field);
        assert!(has_node(cx, list), "the premise: {list} is open");
        press(cx, "escape", false);
        assert!(!has_node(cx, list), "Escape closes {list}");
        press(cx, "escape", true);
        assert!(test_support::any_open(cx), "the launcher stays: {list}");
        assert_eq!(draft(cx).name.value(), "typed");
    }
    press(cx, "escape", false);
    assert!(!test_support::any_open(cx), "a fresh Escape closes it");
}

/// A folder taken from the composer search's "Use this path" is a pick too: after typing in the folder and then taking
/// a path from search, the next list shows every recent folder again. Why: the old launcher cleared its typed flag on
/// every folder write that was not typing, so only typing ever filters.
#[gpui::test]
fn a_path_from_search_does_not_filter_the_next_list(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_with_history(cx, &["/src/new", "/src/old"]);
    focus_folder(cx);
    keys(cx, "backspace");
    cx.simulate_input("new");
    settle(cx);
    assert_eq!(
        folder_name(cx, 1).as_deref(),
        Some("Reset folder to home"),
        "the premise: typing filtered the list to one recent folder"
    );
    test_support::click(cx, "launcher-search-row");
    cx.simulate_input("folder:/srv/app");
    settle(cx);
    keys(cx, "enter");
    assert_eq!(
        draft(cx).folder.value(),
        "/srv/app",
        "the premise: search took the path"
    );
    focus_folder(cx);
    assert_eq!(folder_name(cx, 0).as_deref(), Some("/src/new"));
    assert_eq!(folder_name(cx, 1).as_deref(), Some("/src/old"));
}

/// A folder nobody typed filters nothing: after a permission Undo puts the folder back, or a template sets one, even the
/// very path the user had typed, the next list shows every recent folder. That includes an Undo pressed with a new
/// container chosen, which shows `~` before and after. A template that sets no folder leaves a typed filter alone. Why:
/// R-ZW3TV filters by typing only, and a list filtered by a path nobody typed looks empty.
#[gpui::test]
fn a_folder_nobody_typed_does_not_filter_the_next_list(cx: &mut TestAppContext) {
    let template = |name: &str, fields| KeyedEntry {
        key: name.into(),
        value: json!({"name": name, "fields": fields}),
    };
    let templates = CollectionState {
        collection: Collection::Templates,
        meta: test_support::meta(&["app", "named"]),
        entries: vec![
            template("app", json!({"destination": {"folder": "/srv/app"}})),
            template("named", json!({"name": "review"})),
        ],
    };
    let preferences = crate::session_list::tests::preferences(&[], None);
    let start = LaunchDraft::new(Some(1), "~".into(), None);
    let state = vec![fixture_hosts(&[0, 1]), preferences, templates];
    let (mut helm, cx) = super::view_tests::launcher_over(cx, start, state);
    let recents = history(&["/src/new", "/src/old"]);
    super::recents_view_tests::answer_history(&mut helm, cx, &recents);
    let filtered = |cx: &mut VisualTestContext| {
        focus_folder(cx);
        assert!(list_shown(cx));
        folder_name(cx, 1).as_deref() != Some("/src/old")
    };
    let search = |cx: &mut VisualTestContext, word: &str| {
        test_support::click(cx, "launcher-search-row");
        cx.simulate_input(word);
        settle(cx);
        keys(cx, "enter");
    };
    let contain = |cx: &mut VisualTestContext, contained: bool| {
        let target = contained.then(|| super::environment_tests::container("web", 1));
        let open = cx.update(|_, cx| layers::last_opened::<super::view::Launcher>(cx).unwrap());
        open.update(cx, |launcher, _| launcher.draft.choose_placement(target));
    };
    search(cx, "perms:guarded");
    for (contained, typed, edit, folder, still_filtered) in [
        (false, "new", "undo", "~", false),
        (true, "new", "undo", "~", false),
        (false, "new", "tl:app", "/srv/app", false),
        (false, "/srv/app", "tl:app", "/srv/app", false),
        (false, "new", "tl:named", "new", true),
    ] {
        contain(cx, contained);
        search(cx, "opencode");
        contain(cx, false);
        focus_folder(cx);
        test_support::select_all_text(cx);
        cx.simulate_input(typed);
        settle(cx);
        assert!(filtered(cx), "the premise: typing {typed} filters");
        contain(cx, contained);
        match edit {
            "undo" => test_support::click(cx, "launcher-escalation-undo"),
            template => search(cx, template),
        }
        contain(cx, false);
        assert_eq!(draft(cx).folder.value(), folder, "{edit}");
        assert_eq!(filtered(cx), still_filtered, "{edit} over {typed}");
    }
    assert_eq!(draft(cx).name.value(), "review", "the last one applied");
}

/// A click after Escape reopens the filtered list without taking a row.
/// A switch to another app must preserve both the closed list and, once
/// reopened, the arrow choice until focus actually moves away.
#[test]
fn reopening_folder_and_switching_apps_keep_the_filter() {
    super::view_tests::with_real_text_system(|cx| {
        let (_helm, cx) = launcher_with_history(cx, &["/src/new", "/src/old"]);
        focus_folder(cx);
        test_support::select_all_text(cx);
        cx.simulate_input("old");
        settle(cx);
        assert_eq!(folder_name(cx, 0).as_deref(), Some("/src/old"));
        keys(cx, "escape");
        assert!(!list_shown(cx));
        super::view_tests::switch_apps(cx, false);
        assert!(!list_shown(cx));
        assert!(read(cx, |launcher, window, cx| launcher
            .folder
            .focus_handle(cx)
            .is_focused(window)));
        focus_folder(cx);
        assert_eq!(folder_name(cx, 0).as_deref(), Some("/src/old"));
        assert_eq!(first_selected(cx), Some(false));
        assert_eq!(draft(cx).folder.value(), "old");
        keys(cx, "down");
        assert_eq!(first_selected(cx), Some(true));
        super::view_tests::switch_apps(cx, false);
        assert_eq!(first_selected(cx), Some(true));
        super::view_tests::switch_apps(cx, true);
        assert!(!list_shown(cx));
        assert_eq!(draft(cx).folder.value(), "old");

        focus_folder(cx);
        super::view_tests::reopen_at_start(cx, "launcher-folder", "launcher-folder-list");
        assert!(list_shown(cx));
        keys(cx, "x");
        assert_eq!(draft(cx).folder.value(), "xold");
    });
}

/// Switching apps leaves the list open, but a history answer while away
/// must still revoke a stale highlight before Enter can use its index.
#[gpui::test]
fn new_history_while_away_drops_only_the_folder_highlight(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "/srv".into(), None),
        fixture_hosts(&[0, 1]),
    );
    let reads = history_reads(&mut helm, cx);
    let [(id, _)] = &reads[..] else {
        panic!("one history read, not {reads:?}");
    };
    focus_folder(cx);
    keys(cx, "down");
    assert_eq!(first_selected(cx), Some(true));
    cx.deactivate_window();
    settle(cx);
    assert!(cx.update(|window, _| !window.is_window_active()));
    assert_eq!(first_selected(cx), Some(true));
    helm.reply(*id, 200, Some(history(&["/src/new"])));
    settle(cx);
    assert_eq!(folder_name(cx, 0).as_deref(), Some("/src/new"));
    assert_eq!(first_selected(cx), Some(false));
    cx.update(|window, _| window.activate_window());
    settle(cx);
    assert_eq!(first_selected(cx), Some(false));
    keys(cx, "enter");
    assert!(shown_refusal(cx).is_some());
    assert_eq!(draft(cx).folder.value(), "/srv");
}

/// A history answer that arrives while a row is highlighted drops the highlight, so Enter launches instead of taking
/// whatever row the new recents pushed under it. Why: the rows are recomputed from the history, and an index into the
/// old rows would point at a row the arrow never reached.
#[gpui::test]
fn a_history_answer_drops_the_highlight(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "/srv".into(), None),
        fixture_hosts(&[0, 1]),
    );
    let reads = history_reads(&mut helm, cx);
    let [(id, _)] = &reads[..] else {
        panic!("one history read, not {reads:?}");
    };
    focus_folder(cx);
    keys(cx, "down");
    assert_eq!(
        folder_name(cx, 0).as_deref(),
        Some("Reset folder to home"),
        "the premise: Home is the highlighted first row while no history is in"
    );
    helm.reply(*id, 200, Some(history(&["/src/new"])));
    settle(cx);
    keys(cx, "enter");
    assert!(
        shown_refusal(cx).is_some(),
        "Enter pressed Launch rather than taking the row now at the old index"
    );
    assert_eq!(draft(cx).folder.value(), "/srv", "and took no folder");
}
