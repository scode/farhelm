//! Tests of the Rename editor in the real main view over the helm client's fake: what it starts from, what it follows,
//! what Save sends and what becomes of the reply, what a listing without the session does to it, and where focus goes.
//!
//! The editor is opened the way the user opens it, with the shortcut while the open session's terminal holds focus;
//! the tests reach the open editor through [`layers::last_opened`] (test builds only). Every step ends in
//! one of the shared harness's step helpers, so the focus and layer invariants are checked after each.

use std::cell::Cell;
use std::rc::Rc;

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::DeleteGuard;
use farhelm_proto::notices::{LateAction, LateOutcome};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionState, LateRename, ListCounts,
};
use gpui::{
    ClipboardItem, DriverNode, Entity, Modifiers, Role, TestAppContext, VisualTestContext, point,
    px, size,
};
use serde_json::{Value, json};

use super::RenameEditor;
use crate::actions::RENAME_SESSION_CHORD;
use crate::focus::{self, TabReach};
use crate::hosts::identity::LOCAL_NAME;
use crate::layers;
use crate::main_view::MainView;
use crate::operations::{HelmMarker, OpKey};
use crate::session;
use crate::session_list::lifecycle_tests::late_problem;
use crate::session_list::menu_tests::label_of;
use crate::session_list::tests::{Fixture, listing, preferences, row_order, session};
use crate::test_support::started;
use crate::test_support::{self, any_open, frame, keys, settle, terminal_focused};

/// The Rename shortcut on this platform (R-JV4T2).
const RENAME: &str = RENAME_SESSION_CHORD;

/// Kit's Paste shortcut in a text field on this platform.
const PASTE: &str = if cfg!(target_os = "macos") {
    "cmd-v"
} else {
    "ctrl-v"
};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// Sessions `a` (titled `title`) and `b`, in that order, with `a` the last visited, so `a` is open at startup.
fn fleet(title: &str) -> Vec<CollectionState> {
    vec![
        listing(&["a", "b"], &[session("a").title(title), session("b")]),
        preferences(&["a"], None),
    ]
}

/// The real main view over the fake helm, connected with `snapshot`, in an active window, checked once settled.
fn open_main(
    cx: &mut TestAppContext,
    snapshot: Vec<CollectionState>,
) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, _connection) = started(cx);
    helm.connect(snapshot);
    cx.run_until_parked();
    let (_, window) = test_support::open_view(cx, MainView::new);
    (helm, window)
}

/// Push the entries in `state` and remove the named keys in that collection.
fn push(helm: &mut FakeHelm, state: CollectionState, remove: &[&str], cx: &mut VisualTestContext) {
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: remove.iter().map(|key| key.to_string()).collect(),
    });
    settle(cx);
}

/// The listing of `rows` alone (in that order), with complete counts unless the test changes them.
fn only(rows: &[Fixture]) -> CollectionState {
    let order: Vec<&str> = rows.iter().map(|row| row.key).collect();
    listing(&order, rows)
}

/// The rename commands the window sent since the last call, as (session's path, body). Every other command (the
/// selection remembered, a seen mark) is answered at once, so the fake's in-order replies stay possible; a test calls
/// this only while no rename is waiting for its answer.
fn renames(helm: &mut FakeHelm) -> Vec<FakeCommand> {
    let mut renames = Vec::new();
    for command in helm.commands() {
        if command.path.ends_with("/rename") {
            renames.push(command);
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    renames
}

/// The one rename sent since the last call: its title, and its id to answer it by.
fn one_rename(helm: &mut FakeHelm) -> (u64, Value) {
    let sent = renames(helm);
    assert_eq!(sent.len(), 1, "one rename was sent: {sent:?}");
    assert_eq!(
        (sent[0].method, sent[0].path.as_str()),
        (Method::Post, "/api/sessions/a/rename")
    );
    (
        sent[0].id,
        sent[0].body.clone().unwrap_or_default()["title"].clone(),
    )
}

/// The editor opened last, which must still be open.
fn editor(cx: &mut VisualTestContext) -> Entity<RenameEditor> {
    let editor = cx.update(|_, cx| layers::last_opened::<RenameEditor>(cx));
    editor.expect("the premise: an editor is open")
}

/// The editor's field text, without the shortcut hint drawn beside the input. The naming dialog's tests read it too.
pub(crate) fn field(cx: &mut VisualTestContext) -> String {
    let editor = editor(cx);
    cx.update(|_, cx| editor.read(cx).title.input().text(cx).to_string())
}

/// Whether the editor's field holds focus.
fn field_focused(cx: &mut VisualTestContext) -> bool {
    let editor = editor(cx);
    cx.update(|window, cx| {
        editor
            .read(cx)
            .title
            .input()
            .focus_handle(cx)
            .is_focused(window)
    })
}

/// The drawn element under `id`, from `nodes`.
fn node<'a>(nodes: &'a [DriverNode], id: &str) -> Option<&'a DriverNode> {
    nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
}

// ---- Opening -------------------------------------------------------------------------------------------------------

/// R-JV4T2: the Rename shortcut opens Rename for the open session from its terminal, and "closing that dialog returns
/// focus to the terminal". The draft must start from the helm's raw title, or a hidden character in it would be lost or
/// saved escaped. Specified: with `a` open and its terminal focused, the shortcut opens one editor over `a` whose field
/// holds the raw title, hidden character included, and has focus; the shortcut's handler run again while it is open
/// opens no second editor; Escape closes it with nothing sent and focus back on the terminal.
#[gpui::test]
fn the_shortcut_opens_rename_for_the_open_session_and_escape_returns_to_its_terminal(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = open_main(cx, fleet("fix\u{200B}build"));
    assert!(terminal_focused(cx), "the premise: a's terminal has focus");

    keys(cx, RENAME);
    assert!(any_open(cx), "the shortcut opened the editor");
    let opened = editor(cx);
    let key = cx.update(|_, cx| match &opened.read(cx).subject {
        super::Subject::Session { key, .. } => key.clone(),
        _ => panic!("expected the session editor"),
    });
    assert_eq!(key, "a");
    assert_eq!(field(cx), "fix\u{200B}build", "the raw title, unescaped");
    assert!(field_focused(cx), "focus starts in the title field");

    // From the editor's field the chord never reaches the main view's handler; run the handler as a page control
    // with a layer open would (a future popup list that leaves focus in its field, say).
    cx.update(super::open_for_selected);
    test_support::check(cx);
    assert_eq!(editor(cx), opened, "no second editor over the first");

    keys(cx, "escape");
    assert!(!any_open(cx));
    assert!(terminal_focused(cx), "focus went back to the terminal");
    assert_eq!(renames(&mut helm), [], "and nothing was sent");
}

/// R-JV4T2: closing that shortcut-opened dialog "returns focus to the terminal", also when the shortcut was pressed
/// while a control on the page held focus; returning to that control would leave the user's next keys off the terminal
/// they were working in. Specified: with focus on a's menu button (its menu opened and closed again), the shortcut
/// opens the editor, and Escape closes it with focus on the terminal.
#[gpui::test]
fn closing_a_shortcut_opened_editor_returns_focus_to_the_terminal(cx: &mut TestAppContext) {
    let (_helm, cx) = open_main(cx, fleet("old"));
    test_support::click(cx, "session-menu-a");
    keys(cx, "escape");
    assert!(
        !any_open(cx) && !terminal_focused(cx),
        "the premise: a page control, the menu's button, holds focus"
    );
    keys(cx, RENAME);
    assert!(any_open(cx), "the premise: the editor opened");
    keys(cx, "escape");
    assert!(terminal_focused(cx), "focus went to the terminal");
}

/// R-SA17S: "Close uses the same cancellation and busy-state rules as Cancel". Close goes through the layer manager's
/// dismissal, the way Escape does, so the editor's own rule decides both; the dismissal asks the editor's hook, which
/// reads the editor, so Close must call it from the click and not from inside an update of the editor (GPUI refuses
/// to read an entity it is updating, with a panic). Specified: a click on the header Close closes the editor without
/// that panic, and focus returns to the terminal, as Escape's does.
#[gpui::test]
fn the_header_close_closes_the_editor_like_escape(cx: &mut TestAppContext) {
    let (_helm, cx) = open_main(cx, fleet("old"));
    keys(cx, RENAME);
    assert!(any_open(cx), "the premise: the editor opened");
    test_support::click(cx, "rename-close");
    assert!(!any_open(cx), "Close closed the editor");
    assert!(terminal_focused(cx), "focus went to the terminal");
}

/// Even without a details body, leaving an approval card must offer somewhere to press
/// Enter without losing or saving the name. Cancel is safe until the first edit. After
/// that both exits must be skipped, but still available to a user who tabs to them.
#[gpui::test]
fn a_card_leaves_an_edited_name_neither_saved_nor_discarded(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    let reach = Rc::new(Cell::new(TabReach::EveryControl));
    test_support::follow(cx, &reach);
    keys(cx, RENAME);
    assert!(field_focused(cx));
    let at = test_support::bounds(cx, "rename-save").origin;
    let card = crate::layers_tests::install_card(cx, Rc::new(move |_| Some(at)));
    keys(cx, "tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("rename-cancel")
    );
    card.take_focus(cx);
    keys(cx, "escape");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("rename-cancel")
    );

    keys(cx, "shift-tab");
    assert!(field_focused(cx));
    keys(cx, "x");
    let typed = field(cx);
    assert_ne!(typed, "old");
    assert!(!test_support::drawn(cx, "rename-body"));
    for (key, exit) in [("tab", "rename-cancel"), ("shift-tab", "rename-close")] {
        reach.set(TabReach::EveryControl);
        keys(cx, key);
        assert_eq!(test_support::focused_id(cx).as_deref(), Some(exit));
        card.take_focus(cx);
        if exit == "rename-cancel" {
            keys(cx, "escape");
        } else {
            card.disappear(cx);
        }
        assert_eq!(
            test_support::focused_id(cx).as_deref(),
            Some("rename-field")
        );
        assert!(test_support::drawn(cx, "rename-field-ring"));
        assert!(!field_focused(cx));
        keys(cx, "enter");
        assert_eq!(field(cx), typed);
        assert_eq!(renames(&mut helm), []);
        assert_eq!(card.answers.get(), 0);

        // Restricted Tab still has exactly one stop. It can leave the return
        // target but must never take the user back to it.
        reach.set(TabReach::TextFieldsAndPopups);
        for key in ["tab", "shift-tab"] {
            keys(cx, key);
            assert!(field_focused(cx));
        }
    }
    reach.set(TabReach::EveryControl);
    keys(cx, "tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("rename-cancel")
    );
    keys(cx, "enter");
    assert!(!any_open(cx));
    assert!(terminal_focused(cx));
    assert_eq!(renames(&mut helm), []);
}

/// The old `modal-trap.spec.ts` case "Rename wraps Close through Save while a real approval remains usable", its Rename
/// half (the approval half is the layer manager's `an_approval_card_stays_usable_over_a_dialog`): Tab walks the dialog
/// in the editor's established order even though Close is drawn to the right of the field. Close coming first in that
/// order does not take the field's opening focus. On macOS, Tab skips buttons unless the system's
/// Keyboard navigation setting is on, so the test runs under both answers of that setting.
/// Specified, opened by the shortcut from a's terminal with focus in the field: where Tab reaches every control, Tab
/// moves to Cancel, Save, Close (wrapping) and back to the field, and Shift+Tab then to Close and Save; where Tab skips
/// buttons, Tab and Shift+Tab each leave focus in the field.
#[gpui::test]
fn tab_walks_close_the_field_cancel_and_save_and_wraps(cx: &mut TestAppContext) {
    let (_helm, cx) = open_main(cx, fleet("old"));
    let reach = Rc::new(Cell::new(TabReach::EveryControl));
    let source = reach.clone();
    cx.update(|_, cx| focus::follow_tab_reach(Rc::new(move || source.get()), cx));
    keys(cx, RENAME);
    assert!(field_focused(cx), "the premise: focus starts in the field");
    let field_bounds = test_support::bounds(cx, "rename-field");
    assert_eq!(
        field_bounds.size.height,
        gpui::px(48.),
        "the title uses command-field height"
    );
    assert!(
        cx.debug_bounds("rename-pencil").is_some(),
        "the pencil stays visible in the decorated field"
    );
    let close_bounds = test_support::bounds(cx, "rename-close");
    assert!(
        close_bounds.left() >= field_bounds.right(),
        "Close is drawn to the field's right"
    );

    for next in ["rename-cancel", "rename-save", "rename-close"] {
        keys(cx, "tab");
        assert_eq!(test_support::focused_id(cx).as_deref(), Some(next), "Tab");
    }
    keys(cx, "tab");
    assert!(field_focused(cx), "Tab from Close came to the field");
    for next in ["rename-close", "rename-save"] {
        keys(cx, "shift-tab");
        assert_eq!(
            test_support::focused_id(cx).as_deref(),
            Some(next),
            "Shift+Tab"
        );
    }

    keys(cx, "tab tab");
    assert!(
        field_focused(cx),
        "the premise: Tab from Save wrapped to Close and then the field"
    );
    reach.set(TabReach::TextFieldsAndPopups);
    for key in ["tab", "shift-tab"] {
        keys(cx, key);
        assert!(
            field_focused(cx),
            "{key} skipped the buttons and stayed in the field"
        );
    }
}

/// Why this matters: a helm's refusal can be far longer than the window, and nothing else in the dialog scrolls it, so
/// without a stop of its own a keyboard user could never read its end (R-SA17S, R-A06TZ).
///
/// Specified: in a 720 by 400 window, with a refusal several pages long shown and focus in the field, Tab goes to the
/// body's stop, Cancel, Save, Close and back to the field, and Shift+Tab from the field to Close. The stop is a region
/// named "Rename details", and on it Page Down scrolls the refusal up and Page Up brings it back.
#[gpui::test]
fn tab_reaches_a_shown_body_between_the_title_and_cancel_and_its_keys_scroll_it(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    cx.simulate_resize(size(px(720.), px(400.)));
    keys(cx, RENAME);
    keys(cx, "x enter");
    let (id, _) = one_rename(&mut helm);
    helm.reply(id, 400, Some(json!("refused at length ".repeat(400))));
    settle(cx);
    assert!(
        field_focused(cx),
        "the premise: the refusal left focus in the field"
    );
    let refusal_top = |cx: &mut VisualTestContext| {
        let nodes = frame(cx);
        let refusal = node(&nodes, "rename-refusal").expect("the refusal is drawn");
        refusal.bounds.top()
    };
    let start = refusal_top(cx);

    keys(cx, "tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("rename-body-stop"),
        "Tab from the title"
    );
    let nodes = frame(cx);
    let stop = node(&nodes, "rename-body-stop").expect("the stop is drawn");
    assert_eq!(
        (stop.role, stop.label.as_deref()),
        (Some(Role::Region), Some("Rename details"))
    );
    keys(cx, "pagedown");
    assert!(refusal_top(cx) < start, "Page Down scrolled the refusal up");
    keys(cx, "pageup");
    assert_eq!(refusal_top(cx), start, "Page Up scrolled it back");

    for next in ["rename-cancel", "rename-save", "rename-close"] {
        keys(cx, "tab");
        assert_eq!(test_support::focused_id(cx).as_deref(), Some(next), "Tab");
    }
    keys(cx, "tab");
    assert!(field_focused(cx), "Tab from Close came to the field");
    keys(cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("rename-close"),
        "Shift+Tab from the field"
    );
}

/// Why this matters: the body can go while the user is reading it, since its only line may be the escaped title and the
/// helm can push an ordinary one. Focus that left the dialog with the body would send the next keys to the page behind
/// it (R-KR9GC).
///
/// Specified: with a's title holding a hidden character and focus on the body's stop, a push of an ordinary title takes
/// the body away; the editor stays open, one of its own controls has focus, and Tab still walks its controls.
#[gpui::test]
fn focus_stays_in_the_dialog_when_the_body_it_was_on_goes(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("old\u{200B}"));
    keys(cx, RENAME);
    keys(cx, "tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("rename-body-stop"),
        "the premise: the body's stop has focus"
    );
    push(
        &mut helm,
        only(&[session("a").title("old"), session("b")]),
        &[],
        cx,
    );
    assert!(cx.debug_bounds("rename-body").is_none(), "the body is gone");
    assert!(any_open(cx), "the editor stays open");
    let inside = |cx: &mut VisualTestContext| {
        field_focused(cx)
            || matches!(
                test_support::focused_id(cx).as_deref(),
                Some("rename-cancel" | "rename-save" | "rename-close")
            )
    };
    assert!(inside(cx), "focus is on one of the editor's controls");
    keys(cx, "tab");
    assert!(inside(cx), "and Tab stays among them");
}

/// The shortcut acts on the open session only; with none there is nothing to rename, and it must still not reach a
/// program or open an empty editor. Specified: over an empty fleet the shortcut opens nothing.
#[gpui::test]
fn the_shortcut_with_no_session_open_does_nothing(cx: &mut TestAppContext) {
    let (_helm, cx) = open_main(cx, vec![listing(&[], &[]), preferences(&[], None)]);
    keys(cx, RENAME);
    assert!(!any_open(cx));
}

/// R-DEXZZ: an open lifecycle confirmation or a pending request refuses another lifecycle action, and the old app
/// refused to open Rename on a session with a request in flight. A Rename sent behind a Delete would race it.
/// Specified: with a Delete of `a` in flight the shortcut opens nothing; with the editor already open when a Delete of
/// `a` starts, Enter sends no rename, keeps the typed name and says it wasn't saved, since a Save that did nothing at all
/// left the user pressing it again (R-08Z5Q). Once the Delete is refused, saving again sends the name and clears that
/// line.
#[gpui::test]
fn a_rename_is_refused_while_a_delete_of_that_session_is_in_flight(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("a"));
    let start_delete = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let operations = session::current_operations(cx).expect("a UI session is live");
            let delete =
                crate::session_list::delete::command("a", DeleteGuard::Unconditional).unwrap();
            operations.update(cx, |operations, cx| {
                operations.start(&OpKey::session("a"), delete, cx, |_, _| {})
            })
        })
        .expect("the premise: the Delete started");
    };

    start_delete(cx);
    keys(cx, RENAME);
    assert!(!any_open(cx), "no editor over a session being deleted");
    // Answer the Delete (and the selection remembered at startup) so the session is free again.
    let sent = renames(&mut helm);
    assert_eq!(sent, [], "the premise: no rename was ever sent");
    settle(cx);

    keys(cx, RENAME);
    assert!(
        any_open(cx),
        "the premise: with the Delete settled, the editor opens"
    );
    keys(cx, "x");
    let typed = field(cx);
    start_delete(cx);
    keys(cx, "enter");
    let held = helm.commands();
    assert!(
        held.iter().all(|command| command.method == Method::Delete),
        "the Save behind the Delete sent nothing"
    );
    let opened = editor(cx);
    let saving = cx.update(|_, cx| opened.read(cx).title.draft().is_saving());
    assert!(!saving, "and the draft is not waiting on a save");
    assert_eq!(field(cx), typed);
    assert_eq!(
        label_of(cx, "rename-refusal").as_deref(),
        Some("Not saved: another operation was in progress. Try again.")
    );

    for command in held {
        helm.reply(command.id, 409, Some(json!("busy, nothing was deleted")));
    }
    settle(cx);
    keys(cx, "enter");
    let (_, title) = one_rename(&mut helm);
    assert_eq!(title, json!(typed));
    assert_eq!(label_of(cx, "rename-refusal"), None);
}

/// Why this matters: "Try again" is advice nobody can follow once the session is gone and Save is disabled for good.
///
/// Specified: Save finds the session busy and says so. A complete listing without the session then leaves only the line
/// that says it is no longer available.
#[gpui::test]
fn the_busy_line_goes_when_the_session_is_gone(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    keys(cx, RENAME);
    keys(cx, "x");
    cx.update(|_, cx| {
        crate::session_list::bulk::hold("a", crate::operations::Work::SessionGroup, cx)
    })
    .expect("the premise: a was free");
    keys(cx, "enter");
    assert_eq!(
        label_of(cx, "rename-refusal").as_deref(),
        Some("Not saved: another operation was in progress. Try again."),
        "the premise: Save found a busy"
    );
    push(&mut helm, only(&[session("b")]), &["a"], cx);
    assert!(cx.debug_bounds("rename-unavailable").is_some());
    assert_eq!(label_of(cx, "rename-refusal"), None);
}

// ---- The draft -----------------------------------------------------------------------------------------------------

/// R-QDXYX and R-RBT5F ("A refresh never changes what the user is typing"): until the user edits the field it follows a
/// rename pushed from elsewhere, so they save from the title as it now is; once they edit it, a push must never
/// overwrite what they typed. Specified: a pushed title replaces the untouched field's text; after a typed letter, a
/// second pushed title leaves the field as typed and still updates the name checked by an unchanged save in naming
/// mode.
#[gpui::test]
fn an_untouched_draft_follows_a_pushed_rename_and_a_touched_one_does_not(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("first"));
    keys(cx, RENAME);

    push(
        &mut helm,
        only(&[session("a").title("pushed"), session("b")]),
        &[],
        cx,
    );
    assert_eq!(field(cx), "pushed", "the untouched field followed");

    keys(cx, "x");
    let typed = field(cx);
    assert_ne!(
        typed, "pushed",
        "the premise: the typed letter reached the field"
    );
    push(
        &mut helm,
        only(&[session("a").title("pushed again"), session("b")]),
        &[],
        cx,
    );
    assert_eq!(field(cx), typed, "the touched field kept what was typed");
    let opened = editor(cx);
    let current = cx.update(|_, cx| opened.read(cx).current.raw().to_owned());
    assert_eq!(
        current, "pushed again",
        "the editor still knows the current title"
    );
}

/// R-RBT5F: "text, caret and focus stay". The store notifies the editor on every push of every collection, and putting
/// the field's text back on each one (even to what it already holds) moves Kit's caret to the start and clears its undo
/// history, so typing would jump while another session's status changes. Specified: after End and a typed letter, a
/// push that changes only another session leaves the caret where it was, so the next letter follows the first.
#[gpui::test]
fn typing_after_an_unrelated_push_continues_at_the_caret(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    keys(cx, RENAME);
    keys(cx, "end x");
    assert_eq!(field(cx), "oldx", "the premise: End then a letter appends");
    push(
        &mut helm,
        only(&[session("a").title("old"), session("b").title("other")]),
        &[],
        cx,
    );
    keys(cx, "y");
    assert_eq!(field(cx), "oldxy", "the push left the caret where it was");
}

/// R-PFCSP: the activity order moves a row when its session's work starts or ends, so the row whose
/// Rename is open can move while the user types (the old `work-start-order.spec.ts` demoted a session under its open
/// editor and checked the editor came through whole). The order is the helm's, and the window only draws it, so what
/// this window must keep is the editor: "Text, caret and focus stay as they are". Specified: with Rename open on a and
/// End and a letter typed, a push that moves a below b draws the rows as b, a; the field keeps focus and its text, the
/// next letter follows the first, and Enter sends the typed title for a.
#[gpui::test]
fn a_reorder_under_an_open_editor_keeps_its_draft_caret_and_focus(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    assert_eq!(row_order(&frame(cx)), ["a", "b"], "the premise: a leads");
    keys(cx, RENAME);
    keys(cx, "end x");
    assert_eq!(field(cx), "oldx", "the premise: End then a letter appends");

    push(
        &mut helm,
        only(&[session("b"), session("a").title("old")]),
        &[],
        cx,
    );
    assert_eq!(
        row_order(&frame(cx)),
        ["b", "a"],
        "the rows took the pushed order"
    );
    assert!(field_focused(cx), "the field kept focus");
    keys(cx, "y");
    assert_eq!(
        field(cx),
        "oldxy",
        "the reorder left the caret where it was"
    );

    keys(cx, "enter");
    let (_, title) = one_rename(&mut helm);
    assert_eq!(title, json!("oldxy"));
}

/// An untouched draft does not follow pushes while its save is in flight, since the value on screen must stay the one
/// sent. If the helm then refuses, saving again must not send back a title an agent or the command line has since given
/// the session (R-EJJ1R: a GUI write must not undo a change an agent or the command line made). Specified: an untouched
/// save, a pushed rename to "agent's" while it is in flight, then the helm's refusal: the field holds "agent's".
#[gpui::test]
fn an_untouched_draft_whose_save_is_refused_takes_up_the_current_title(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    keys(cx, RENAME);
    keys(cx, "enter");
    let (id, _) = one_rename(&mut helm);
    push(
        &mut helm,
        only(&[session("a").title("agent's"), session("b")]),
        &[],
        cx,
    );
    assert_eq!(
        field(cx),
        "old",
        "the premise: the saving draft did not follow"
    );
    helm.reply(id, 500, Some(json!("try again")));
    settle(cx);
    assert_eq!(field(cx), "agent's");
}

// ---- Saving --------------------------------------------------------------------------------------------------------

/// The draft holds the helm's own bytes, so an untouched save must send them back unchanged, hidden characters
/// included (R-3K9DF: an escaped spelling never becomes a saved value). While it is in flight the busy rules hold, and
/// a success closes the editor with focus back where it was (R-XRY0V: "A successful rename closes the editor").
/// Specified: Enter in the untouched field sends the raw title; Escape, and Cancel run by an activation that beat the
/// redraw disabling it, leave the editor open meanwhile; the helm's success closes it and the terminal has focus again.
#[gpui::test]
fn an_untouched_save_sends_the_raw_title_and_success_closes_the_editor(cx: &mut TestAppContext) {
    let raw = "invoice\u{202E}fdp.exe";
    let (mut helm, cx) = open_main(cx, fleet(raw));
    keys(cx, RENAME);
    keys(cx, "enter");
    let (id, title) = one_rename(&mut helm);
    assert_eq!(
        title,
        json!(raw),
        "the raw bytes, not their escaped spelling"
    );

    keys(cx, "escape");
    assert!(
        any_open(cx),
        "Escape does nothing while the save is in flight"
    );
    let opened = editor(cx);
    cx.update(|window, cx| opened.update(cx, |editor, cx| editor.cancel(window, cx)));
    test_support::check(cx);
    assert!(any_open(cx), "nor does Cancel");

    helm.reply(id, 200, None);
    settle(cx);
    assert!(!any_open(cx), "the success closed the editor");
    assert!(terminal_focused(cx), "focus went back to the terminal");
}

/// The supervisor owns every rule about titles, so the client sends what the user typed with no trimming or
/// emptiness check (an empty title is a legal rename). Specified: a typed title is sent as typed; in a second editor, a
/// cleared field sends the empty title.
#[gpui::test]
fn a_typed_title_is_sent_verbatim_and_an_empty_one_too(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    keys(cx, RENAME);
    crate::test_support::select_all_text(cx);
    keys(cx, "r e n a m e d enter");
    let (id, title) = one_rename(&mut helm);
    assert_eq!(title, json!("renamed"));
    helm.reply(id, 200, None);
    settle(cx);

    keys(cx, RENAME);
    crate::test_support::select_all_text(cx);
    keys(cx, "backspace enter");
    let (_, title) = one_rename(&mut helm);
    assert_eq!(
        title,
        json!(""),
        "the empty title is sent, not refused here"
    );
}

/// A click on the title field must leave focus in it. Rename's empty-space rule moves focus to the dialog itself, and
/// until the layer manager told a click into a field apart from one on empty space, every click into the field lost
/// focus that way, so the field could be typed into only from the keyboard. The layer manager's own test covers dialogs
/// in general; this pins it for the editor. From another control, clicks on the text area and on the visible well's
/// padding both move focus to the editor, where typing replaces the selected title.
#[gpui::test]
fn a_click_on_the_field_focuses_it(cx: &mut TestAppContext) {
    let (_helm, cx) = open_main(cx, fleet("old"));
    keys(cx, RENAME);
    let bounds = test_support::bounds(cx, "rename-field");
    for target in [
        bounds.center(),
        point(bounds.left() + px(3.), bounds.center().y),
    ] {
        keys(cx, "tab");
        assert!(!field_focused(cx), "the premise: focus left the field");
        cx.simulate_click(target, Modifiers::none());
        test_support::check(cx);
        assert!(field_focused(cx), "clicking {target:?} focused the field");
    }
    crate::test_support::select_all_text(cx);
    keys(cx, "z");
    assert_eq!(field(cx), "z");
}

/// The old app drew its field read-only for a save's round trip, so the text on screen stayed the text sent and a
/// refusal left the user correcting it where they were. Undoing a stray edit instead would throw the caret to the
/// start of the title in exactly that case. Specified: after End, a letter and Enter, a letter typed while the save is
/// in flight changes nothing; after the helm's refusal, the next letter lands at the end.
#[gpui::test]
fn the_field_is_read_only_while_saving_and_keeps_its_caret(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    keys(cx, RENAME);
    keys(cx, "end x enter");
    let (id, title) = one_rename(&mut helm);
    assert_eq!(title, json!("oldx"), "the premise: the save is in flight");
    keys(cx, "y");
    assert_eq!(
        field(cx),
        "oldx",
        "the letter typed during the save changed nothing"
    );
    helm.reply(id, 400, Some(json!("no")));
    settle(cx);
    keys(cx, "z");
    assert_eq!(field(cx), "oldxz", "the caret stayed at the end");
}

/// R-SA17S: "Close uses the same cancellation and busy-state rules as Cancel", and Escape is a Close. A click on the
/// dialog's empty space gives the dialog itself focus (Rename's rule, so Enter then saves), and Escape from there must
/// not close the editor mid-save either: the draft and the refusal that may follow would be lost, leaving only the
/// row's copy. Specified: during a save, a click on the card's empty margin puts focus on the dialog itself. Escape
/// leaves the editor open; after the helm's refusal the draft is still there, and Escape then closes the editor.
#[gpui::test]
fn escape_on_the_dialog_itself_does_not_close_it_while_saving(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    keys(cx, RENAME);
    keys(cx, "end x enter");
    let (id, _) = one_rename(&mut helm);
    // Beside the field, inside the card's left margin.
    let corner = test_support::bounds(cx, "rename").origin;
    cx.simulate_click(
        point(corner.x + px(4.), corner.y + px(20.)),
        Modifiers::none(),
    );
    test_support::check(cx);
    let on_dialog = cx.update(|window, cx| {
        layers::top_container(window, cx).is_some_and(|dialog| dialog.is_focused(window))
    });
    assert!(on_dialog, "the premise: the dialog itself has focus");

    keys(cx, "escape");
    assert!(any_open(cx), "Escape did not close the editor mid-save");
    helm.reply(id, 400, Some(json!("no")));
    settle(cx);
    assert_eq!(field(cx), "oldx", "the draft survived");
    keys(cx, "escape");
    assert!(!any_open(cx), "with the save settled, Escape closes it");
}

/// R-XRY0V keeps the draft and refusal visible for correction. The field keeps a pasted line feed so that
/// the supervisor, which refuses one, is the one to say so; and its words may quote the title, so they must show
/// escaped. Specified: a pasted "fix\nbug" is sent with its line feed; the helm's refusal, which quotes a
/// right-to-left override, leaves the editor open with the pasted text in its focused field and shows the refusal with
/// the override as `<U+202E>`.
#[gpui::test]
fn a_refusal_keeps_the_draft_and_shows_the_helms_words_escaped(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string("fix\nbug".into())));
    keys(cx, RENAME);
    crate::test_support::select_all_text(cx);
    keys(cx, PASTE);
    keys(cx, "enter");
    let (id, title) = one_rename(&mut helm);
    assert_eq!(title, json!("fix\nbug"), "the line feed reached the helm");

    helm.reply(
        id,
        400,
        Some(json!("title \"\u{202E}x\" holds a control character")),
    );
    settle(cx);
    assert!(any_open(cx), "the refusal kept the editor open");
    assert_eq!(field(cx), "fix\nbug");
    assert!(field_focused(cx));
    let nodes = frame(cx);
    let refusal = node(&nodes, "rename-refusal").expect("the refusal is drawn");
    let label = refusal.label.as_deref().unwrap_or_default();
    assert!(
        label.contains("<U+202E>") && !label.contains('\u{202E}'),
        "the refusal is escaped: {label:?}"
    );
}

// ---- Saves past the host reply bound -------------------------------------------------------------------------------

/// Use the same words for both kinds of timeout so only the helm marker can distinguish them.
const TIMEOUT: &str = "Waiting for the host";

/// Start with an empty notice history so a pushed problem can be distinguished from one
/// already on file when the user retries.
fn open_for_save(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let mut snapshot = fleet("old");
    snapshot.push(CollectionState {
        collection: Collection::Notices,
        meta: test_support::meta(&[]),
        entries: Vec::new(),
    });
    let (helm, cx) = open_main(cx, snapshot);
    assert!(terminal_focused(cx));
    keys(cx, RENAME);
    assert!(field_focused(cx));
    (helm, cx)
}

/// Save from the focused field and hold the reply so a test can put a push on either side of it.
fn submit(helm: &mut FakeHelm, cx: &mut VisualTestContext, expected: &str) -> u64 {
    assert!(field_focused(cx));
    keys(cx, "enter");
    let (id, title) = one_rename(helm);
    assert_eq!(title, json!(expected));
    id
}

/// After the marked reply the field should be editable again, with the wait in the body
/// and no error. A push that beat this reply can already have settled it.
fn reply_at_bound(helm: &mut FakeHelm, id: u64, cx: &mut VisualTestContext) {
    helm.reply_marked(
        id,
        504,
        vec![HelmMarker::HostReplyBound],
        Some(json!(TIMEOUT)),
    );
    settle(cx);
}

/// A successful Save and the current title travel together. Another writer can already
/// have changed that title by the time the helm pushes the list.
fn succeeded(title: &str, request: u64) -> CollectionState {
    let mut rows = only(&[session("a").title(title), session("b")]);
    rows.entries[0].value["late_successes"] = json!({"rename": 3});
    rows.meta.late_rename = Some(LateRename {
        request,
        problem: None,
    });
    rows
}

/// Keep the failure independent of which sessions the listing still contains.
fn failed(mut rows: CollectionState, request: u64, reason: &str) -> CollectionState {
    rows.meta.late_rename = Some(LateRename {
        request,
        problem: Some(reason.into()),
    });
    rows
}

/// The bell keeps only one problem for this session and action. A newer notice may
/// describe an earlier Save when the replies arrived out of order.
fn rename_notice(id: i64, outcome: LateOutcome, reason: &str) -> CollectionState {
    let entry = late_problem(id, "a", LateAction::Rename, outcome, reason);
    CollectionState {
        collection: Collection::Notices,
        meta: test_support::meta(&[&entry.key]),
        entries: vec![entry],
    }
}

/// Only the marker distinguishes a Save still running from a refusal. Closing the
/// editor leaves the former on the session, but the latter has already been shown.
#[gpui::test]
fn cancelling_a_refused_rename_leaves_no_row_error(cx: &mut TestAppContext) {
    for waiting in [false, true] {
        let (mut helm, cx) = open_for_save(cx);
        if waiting {
            waiting_save(&mut helm, cx, "old");
        } else {
            let request = submit(&mut helm, cx, "old");
            helm.reply(request, 504, Some(json!(TIMEOUT)));
            settle(cx);
            assert_eq!(label_of(cx, "rename-refusal").as_deref(), Some(TIMEOUT));
        }
        assert!(any_open(cx));
        keys(cx, "escape");
        assert!(terminal_focused(cx));
        let expected = waiting.then_some(TIMEOUT);
        for id in ["session-outcome-a", "session-header-outcome-a"] {
            assert_eq!(label_of(cx, id).as_deref(), expected, "{id}");
        }
        test_support::click(cx, "session-menu-a");
        assert!(any_open(cx));
        assert_eq!(label_of(cx, "session-menu-outcome-a").as_deref(), expected);
    }
}

/// The prior Save can still finish even though the field accepts another Save.
fn waiting_save(helm: &mut FakeHelm, cx: &mut VisualTestContext, title: &str) -> u64 {
    let request = submit(helm, cx, title);
    reply_at_bound(helm, request, cx);
    assert_eq!(label_of(cx, "rename-waiting").as_deref(), Some(TIMEOUT));
    assert_eq!(label_of(cx, "rename-refusal"), None);
    request
}

/// The listing arrives before notices. Even when the title already matches and another
/// operation succeeded, wait for this rename's result. Retrying also tests that the earlier
/// notice can't settle a new save. Both kinds of problem must leave the reason escaped.
#[gpui::test]
fn a_same_title_save_waits_for_its_own_result(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    for (notice, outcome) in [(1, LateOutcome::Failed), (2, LateOutcome::Unconfirmed)] {
        let request = waiting_save(&mut helm, cx, "old");

        let mut rows = only(&[session("a").title("old"), session("b")]);
        rows.entries[0].value["late_successes"] = json!({"stop": notice});
        push(&mut helm, rows.clone(), &[], cx);
        assert_eq!(label_of(cx, "rename-waiting").as_deref(), Some(TIMEOUT));
        let reason = "host\u{202e}reason";
        push(&mut helm, failed(rows, request, reason), &[], cx);
        let notices = rename_notice(notice, outcome, reason);
        push(
            &mut helm,
            notices,
            if notice == 1 { &[] } else { &["1"] },
            cx,
        );
        assert_eq!(field(cx), "old");
        assert_eq!(label_of(cx, "rename-waiting"), None);
        assert_eq!(
            label_of(cx, "rename-refusal").as_deref(),
            Some("host<U+202E>reason")
        );
    }

    // The same title does close the editor once the current Save succeeds.
    let request = waiting_save(&mut helm, cx, "old");
    let mut rows = succeeded("old", request);
    rows.entries[0].value["late_successes"]["stop"] = json!(2);
    push(&mut helm, rows, &[], cx);
    assert!(!any_open(cx));
    assert!(terminal_focused(cx));
}

/// Save twice without editing. The first success advances the row's number with the
/// submitted title already visible. The second Save still needs to report its own failure.
#[gpui::test]
fn a_repeated_save_ignores_an_earlier_success(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    let first = waiting_save(&mut helm, cx, "old");
    let second = waiting_save(&mut helm, cx, "old");
    assert_ne!(first, second);
    let rows = succeeded("old", first);
    push(&mut helm, rows.clone(), &[], cx);
    assert_eq!(label_of(cx, "rename-waiting").as_deref(), Some(TIMEOUT));

    let problem = failed(rows, second, "refused");
    push(&mut helm, problem, &[], cx);
    assert_eq!(field(cx), "old");
    assert_eq!(label_of(cx, "rename-refusal").as_deref(), Some("refused"));
    assert_eq!(label_of(cx, "rename-waiting"), None);
}

/// Closing Rename leaves the first Save running. Even a new failure notice for that Save
/// must leave the reopened editor waiting for its own answer.
#[gpui::test]
fn a_reopened_editor_ignores_an_earlier_failure(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    let first = waiting_save(&mut helm, cx, "old");
    keys(cx, "escape");
    assert!(terminal_focused(cx));
    keys(cx, RENAME);
    let second = waiting_save(&mut helm, cx, "old");
    assert_ne!(first, second);
    let earlier = failed(
        only(&[session("a").title("old"), session("b")]),
        first,
        "previous failure",
    );
    push(&mut helm, earlier, &[], cx);
    let problem = rename_notice(1, LateOutcome::Failed, "previous failure");
    push(&mut helm, problem, &[], cx);
    assert_eq!(label_of(cx, "rename-waiting").as_deref(), Some(TIMEOUT));
    assert_eq!(label_of(cx, "rename-refusal"), None);
    push(&mut helm, succeeded("old", second), &[], cx);
    assert!(!any_open(cx));
}

/// Both Saves finish before the next push, the older one last. Its success advances the
/// shared number. Only the tagged result identifies the failure of the more recent Save.
#[gpui::test]
fn a_newer_failure_survives_an_older_completion_in_the_same_push(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    let first = waiting_save(&mut helm, cx, "old");
    let second = submit(&mut helm, cx, "old");
    assert_ne!(first, second);
    let mut rows = only(&[session("a").title("old"), session("b")]);
    rows.entries[0].value["late_successes"] = json!({"rename": 1});
    push(
        &mut helm,
        failed(rows, second, "host\u{202e}reason"),
        &[],
        cx,
    );
    reply_at_bound(&mut helm, second, cx);
    assert_eq!(field(cx), "old");
    assert_eq!(label_of(cx, "rename-waiting"), None);
    assert_eq!(
        label_of(cx, "rename-refusal").as_deref(),
        Some("host<U+202E>reason")
    );
}

/// Both Saves fail before the next push, the first one last. Its notice replaces
/// the second's, and the row is gone. The editor still shows the second failure.
#[gpui::test]
fn a_rename_failure_can_settle_without_a_row(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    let first = waiting_save(&mut helm, cx, "old");
    assert!(field_focused(cx));
    keys(cx, "end x");
    let second = waiting_save(&mut helm, cx, "oldx");
    assert_ne!(first, second);
    push(&mut helm, only(&[session("b")]), &["a"], cx);
    assert!(cx.debug_bounds("rename-unavailable").is_some());
    assert_eq!(label_of(cx, "rename-waiting").as_deref(), Some(TIMEOUT));
    let rows = failed(only(&[session("b")]), second, "answer lost");
    push(&mut helm, rows, &[], cx);
    let problem = rename_notice(2, LateOutcome::Failed, "first failed");
    push(&mut helm, problem, &[], cx);
    assert_eq!(field(cx), "oldx");
    assert_eq!(label_of(cx, "rename-waiting"), None);
    assert_eq!(
        label_of(cx, "rename-refusal").as_deref(),
        Some("answer lost")
    );
}

/// A filter or deletion can remove the row before the answer. The Save
/// succeeded, but closing would discard the draft without checking the title.
#[gpui::test]
fn a_success_without_a_row_clears_only_the_editor_wait(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    keys(cx, "end x");
    let request = waiting_save(&mut helm, cx, "oldx");
    let mut rows = only(&[session("b")]);
    rows.meta.late_rename = succeeded("oldx", request).meta.late_rename;
    push(&mut helm, rows, &["a"], cx);
    assert_eq!(field(cx), "oldx");
    assert_eq!(label_of(cx, "rename-waiting"), None);
    assert_eq!(label_of(cx, "rename-refusal"), None);
}

/// A failed read leaves the old entries and order in place. Only metadata changes (R-YAEY1).
fn unavailable_listing() -> CollectionState {
    let mut rows = only(&[session("a").title("old"), session("b")]);
    rows.entries.clear();
    rows.meta.availability = Availability::Unavailable {
        error: "the helm could not read the list".into(),
    };
    rows
}

/// The old title happens to match. A failed read cannot confirm what
/// the session shows now. A fresh list lets the editor close.
#[gpui::test]
fn a_late_success_waits_for_an_available_listing(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    let request = waiting_save(&mut helm, cx, "old");
    let current = succeeded("old", request);
    let mut unavailable = unavailable_listing();
    unavailable.meta.late_rename = current.meta.late_rename.clone();
    push(&mut helm, unavailable, &[], cx);
    assert_eq!(label_of(cx, "rename-waiting").as_deref(), Some(TIMEOUT));
    push(&mut helm, current, &[], cx);
    assert!(!any_open(cx));
}

/// The host disconnected after answering. A stale title cannot confirm
/// the Save, but the editor knows it no longer needs to wait for an answer.
#[gpui::test]
fn success_after_a_draft_edit_clears_the_wait_even_on_a_stale_row(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    let request = waiting_save(&mut helm, cx, "old");
    keys(cx, "end x");
    let mut stale = succeeded("old", request);
    stale.entries[0].value["stale"] = json!(true);
    push(&mut helm, stale, &[], cx);
    assert_eq!(field(cx), "oldx");
    assert_eq!(label_of(cx, "rename-waiting"), None);
    assert_eq!(label_of(cx, "rename-refusal"), None);
}

/// A failed list read can outlast the editor. The Save's own failure should
/// be visible immediately, even if the helm never sends another list.
#[gpui::test]
fn an_unavailable_listing_still_reports_a_rename_failure(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    let request = waiting_save(&mut helm, cx, "old");
    let rows = failed(unavailable_listing(), request, "rename refused");
    push(&mut helm, rows, &[], cx);
    assert_eq!(field(cx), "old");
    assert_eq!(label_of(cx, "rename-waiting"), None);
    assert_eq!(
        label_of(cx, "rename-refusal").as_deref(),
        Some("rename refused")
    );
}

/// No further push is guaranteed after the reply. A successful rename already visible in
/// the store should close the unedited editor and return focus just like a timely save.
#[gpui::test]
fn a_late_success_can_arrive_before_the_waiting_reply(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    keys(cx, "end x");
    let id = submit(&mut helm, cx, "oldx");
    push(&mut helm, succeeded("oldx", id), &[], cx);
    assert!(any_open(cx));
    reply_at_bound(&mut helm, id, cx);
    assert!(!any_open(cx));
    assert!(terminal_focused(cx));
}

/// Comparing draft text would discard an edit followed by a correction back to the same
/// title. Keep the editor and its focus even when the saved bytes match again.
#[gpui::test]
fn a_late_success_keeps_a_retyped_draft(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    let request = waiting_save(&mut helm, cx, "old");
    assert!(field_focused(cx));
    keys(cx, "end x");
    assert_eq!(field(cx), "oldx");
    keys(cx, "backspace");
    assert_eq!(field(cx), "old");
    push(&mut helm, succeeded("old", request), &[], cx);
    assert_eq!(field(cx), "old");
    assert!(field_focused(cx));
    assert_eq!(label_of(cx, "rename-waiting"), None);
    assert_eq!(label_of(cx, "rename-refusal"), None);
}

/// A push already on its way when we save again can still carry the first request's
/// success. Only the second request's result clears the wait. If another writer has
/// changed the title again by then, keep the editor open.
#[gpui::test]
fn a_late_success_with_a_different_title_only_clears_the_message(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    let first = waiting_save(&mut helm, cx, "old");
    assert!(field_focused(cx));
    keys(cx, "end x");
    let second = submit(&mut helm, cx, "oldx");
    assert_ne!(first, second);
    push(&mut helm, succeeded("old", first), &[], cx);
    reply_at_bound(&mut helm, second, cx);
    assert_eq!(label_of(cx, "rename-waiting").as_deref(), Some(TIMEOUT));
    let mut rows = succeeded("elsewhere", second);
    rows.entries[0].value["late_successes"]["rename"] = json!(4);
    push(&mut helm, rows, &[], cx);
    assert_eq!(field(cx), "oldx");
    assert_eq!(label_of(cx, "rename-waiting"), None);
    assert_eq!(label_of(cx, "rename-refusal"), None);
}

/// A supervisor's own timeout ends this save, so even a later matching row cannot close it.
#[gpui::test]
fn a_supervisor_timeout_stays_a_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_for_save(cx);
    let id = submit(&mut helm, cx, "old");
    helm.reply(id, 504, Some(json!(TIMEOUT)));
    settle(cx);
    assert_eq!(label_of(cx, "rename-waiting"), None);
    assert_eq!(label_of(cx, "rename-refusal").as_deref(), Some(TIMEOUT));
    push(&mut helm, succeeded("old", id), &[], cx);
    assert_eq!(label_of(cx, "rename-refusal").as_deref(), Some(TIMEOUT));
}

// ---- The current title, escaped ------------------------------------------------------------------------------------

/// R-HT9A2 and R-NNG26: the field holds the raw title, the one Save sends, and draws a zero-width space as nothing and
/// a right-to-left override by reordering the text, so a title carrying either would look ordinary while the user
/// renames it. R-07RYQ wants such characters made visible wherever host text appears. Specified: with a's title
/// "fix", U+200B, "bug", U+202E, "x", the shortcut opens Rename with that raw title in the field, and the dialog has
/// a body whose line reads "Current title: fix<U+200B>bug<U+202E>x" to a screen reader and holds neither raw character.
#[gpui::test]
fn a_title_with_hidden_characters_is_also_shown_escaped(cx: &mut TestAppContext) {
    let (_helm, cx) = open_main(cx, fleet("fix\u{200B}bug\u{202E}x"));
    keys(cx, RENAME);
    assert_eq!(
        field(cx),
        "fix\u{200B}bug\u{202E}x",
        "the field edits the raw title"
    );
    let body = cx
        .debug_bounds("rename-body")
        .expect("the dialog has a body");
    let nodes = frame(cx);
    let line = node(&nodes, "rename-current-title").expect("the escaped title is drawn");
    assert_eq!(
        crate::test_support::spoken(line),
        Some("Current title: fix<U+200B>bug<U+202E>x")
    );
    assert!(
        line.bounds.top() >= body.top() && line.bounds.bottom() <= body.bottom(),
        "the line {:?} is in the body {body:?}",
        line.bounds
    );
}

/// R-HT9A2's line follows the current title, as the untouched draft does: a title the helm changes while Rename is open
/// (from the command line or an agent) can gain or lose a hidden character, and the line must then appear or go, or
/// it would disclose a title the session no longer has. Specified: Rename opened on a's ordinary title "old" has no
/// line; a push titling a "old" with U+200B appended draws the line "Current title: old<U+200B>"; a push back to "old"
/// removes the line and the body.
#[gpui::test]
fn the_escaped_line_follows_a_pushed_title(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    keys(cx, RENAME);
    assert!(
        node(&frame(cx), "rename-current-title").is_none(),
        "the premise: an ordinary title has no line"
    );

    push(
        &mut helm,
        only(&[session("a").title("old\u{200B}"), session("b")]),
        &[],
        cx,
    );
    assert_eq!(
        field(cx),
        "old\u{200B}",
        "the premise: the untouched draft followed"
    );
    assert_eq!(
        node(&frame(cx), "rename-current-title").and_then(crate::test_support::spoken),
        Some("Current title: old<U+200B>")
    );

    push(
        &mut helm,
        only(&[session("a").title("old"), session("b")]),
        &[],
        cx,
    );
    assert_eq!(field(cx), "old", "the premise: the draft followed back");
    assert!(node(&frame(cx), "rename-current-title").is_none());
    assert!(cx.debug_bounds("rename-body").is_none(), "no body");
}

/// R-HT9A2 and R-NNG26: the escaped line appears only when escaping changes the title, so an ordinary rename keeps
/// the bare field and footer with no body. The shortcut can also rename an old session,
/// so it must keep Rename's labels and never announce that a session just started.
#[gpui::test]
fn an_ordinary_title_gets_no_escaped_line_or_body(cx: &mut TestAppContext) {
    let (_helm, cx) = open_main(cx, fleet("old"));
    keys(cx, RENAME);
    assert_eq!(field(cx), "old", "the premise: Rename is open on a");
    for (id, label) in [
        ("rename", "Rename session"),
        ("rename-footer-note", "Rename session"),
        ("rename-close", "Close rename"),
    ] {
        assert_eq!(test_support::label(cx, id).as_deref(), Some(label), "{id}");
    }
    assert!(node(&frame(cx), "rename-naming-help").is_none());
    assert!(node(&frame(cx), "rename-current-title").is_none());
    assert!(cx.debug_bounds("rename-body").is_none(), "no body");
}

/// R-Q7T27 and R-TNNA4: the context line tells sessions with similar titles apart by where they run, so the local host
/// must have the name the session's details give it. Specified: the line of a session on the local host reads
/// "Local (this machine)" before its directory, and on a remote host that calls itself `this machine` it keeps that name.
#[gpui::test]
fn rename_names_the_local_host_as_the_rest_of_the_app_does(cx: &mut TestAppContext) {
    use crate::session_list::host_rail::tests::{hosts, local, remote, texts_within};
    for (host, path) in [(1, "Local (this machine):/work"), (3, "this machine:/work")] {
        let mut app = cx.new_app();
        let a = session("a").cwd("/work").host(host).host_name(LOCAL_NAME);
        let fleet = vec![
            listing(&["a"], &[a]),
            hosts(&[local(), remote(3, LOCAL_NAME)]),
            preferences(&["a"], None),
        ];
        let (_helm, cx) = open_main(&mut app, fleet);
        keys(cx, RENAME);
        let drawn = texts_within(&frame(cx), "rename-session-context");
        assert!(
            drawn.iter().any(|text| text.text.as_ref() == path),
            "{path}: {drawn:?}"
        );
    }
}

// ---- The session going away ----------------------------------------------------------------------------------------

/// R-SPGRC: a complete, authoritative listing that no longer contains the source disables submission without
/// discarding the draft. The open session's terminal goes with the session, and focus must stay in the field rather
/// than follow it out. Specified: after a typed letter, a complete listing without `a` moves the selection on to `b`
/// and shows the unavailable line; the field keeps its text and focus, and typing still reaches it; Enter in the
/// field, a click on Save, and Enter wherever that click leaves focus send nothing. Assistive technology hears the
/// unavailable line (R-R6TZG).
#[gpui::test]
fn a_complete_listing_without_the_session_disables_save_and_keeps_the_draft(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    keys(cx, RENAME);
    assert!(
        cx.debug_bounds("rename-session-context").is_some(),
        "the listed session has context"
    );
    keys(cx, "x");
    let typed = field(cx);
    assert_ne!(
        typed, "old",
        "the premise: the typed letter reached the field"
    );

    push(&mut helm, only(&[session("b")]), &["a"], cx);
    let selected = cx.update(|_, cx| crate::local_state::selected(cx));
    assert_eq!(
        selected.as_deref(),
        Some("b"),
        "the premise: a is proven gone"
    );
    let opened = editor(cx);
    assert!(cx.update(|_, cx| opened.read(cx).unavailable));
    assert_eq!(
        label_of(cx, "rename-unavailable").as_deref(),
        Some("This session is no longer available. You can copy your text or cancel.")
    );
    assert!(
        cx.debug_bounds("rename-session-context").is_none(),
        "the disappeared session leaves no stale context"
    );
    assert!(field_focused(cx), "focus stayed in the field");
    assert_eq!(field(cx), typed, "the draft is kept");
    keys(cx, "y");
    assert_ne!(field(cx), typed, "typing still reaches the field");

    let save = test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("rename-save"))
        .expect("Save is drawn");
    assert!(save.disabled, "Save reports that it is unavailable");
    keys(cx, "enter");
    test_support::click(cx, "rename-save");
    keys(cx, "enter");
    assert_eq!(renames(&mut helm), [], "Save sent nothing");
    assert!(any_open(cx), "and the editor stays open");
}

/// R-SPGRC: "a filtered, truncated, failed or stale listing is not proof that the session disappeared". Disabling
/// Save on such a listing would strand the user's edit behind a passing read error, and so would losing the draft or
/// the field's focus (the old `sidebar.spec.ts` case "filtered-list absence retains an enabled rename editor and its
/// draft"). Specified: after a typed letter, after each of a filtered, a truncated and an unavailable listing without
/// `a`, Save stays enabled, the field keeps the typed draft and focus, and Enter sends the typed draft (whose refusal
/// keeps the editor open for the next case).
#[gpui::test]
fn a_listing_that_proves_nothing_keeps_save_enabled(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx, fleet("old"));
    keys(cx, RENAME);
    keys(cx, "x");
    let typed = field(cx);
    assert_ne!(
        typed, "old",
        "the premise: the typed letter reached the field"
    );
    let counts = |matching, truncated| ListCounts {
        total: 2,
        matching,
        truncated,
    };
    let mut filtered = only(&[session("b")]);
    filtered.meta.counts = Some(counts(Some(1), false));
    let mut truncated = only(&[session("b")]);
    truncated.meta.counts = Some(counts(None, true));
    let mut failed = only(&[]);
    failed.meta.availability = Availability::Unavailable {
        error: "the helm could not read the list".into(),
    };
    for (what, state, remove) in [
        ("filtered", filtered, &["a"][..]),
        ("truncated", truncated, &["a"][..]),
        ("unavailable", failed, &["a", "b"][..]),
    ] {
        push(&mut helm, state, remove, cx);
        let opened = editor(cx);
        let unavailable = cx.update(|_, cx| opened.read(cx).unavailable);
        assert!(!unavailable, "{what}: Save stays enabled");
        assert_eq!(field(cx), typed, "{what}: the typed draft is kept");
        assert!(field_focused(cx), "{what}: focus stays in the field");
        keys(cx, "enter");
        let (id, title) = one_rename(&mut helm);
        assert_eq!(title, json!(typed), "{what}: Save sends the kept draft");
        helm.reply(id, 500, Some(json!("try again")));
        settle(cx);
        assert!(any_open(cx), "{what}: the editor stays open");
    }
}
