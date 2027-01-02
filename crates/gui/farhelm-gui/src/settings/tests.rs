//! Tests of the Settings dialog over the helm client's fake: how the gear opens it and where focus starts and returns,
//! which sections it lists and what switching between them keeps, what each switch sends and shows while its save is
//! in flight, after a refusal and after the dialog closed.
//!
//! The dialog is opened the way the host rail's gear opens it: a button in a root view of the test's own, whose click
//! takes a mark and calls [`super::open`] with its own focus handle. Every step ends in one of the shared harness's step
//! helpers, so the focus and layer invariants are checked after each.
//!
//! The helpers marked `pub(super)` are shared with the Credentials and Recipes sections' tests
//! (`super::credential_tests`, `super::recipe_tests`), which open the dialog the same way.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::LaunchHarness;
use farhelm_proto::custom_agents::CustomAgent;
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionState, HostView, KeyedEntry,
    PREFERENCES_KEY, Preferences,
};
use gpui::{
    AppContext as _, Context, Entity, FocusHandle, IntoElement, ParentElement as _, Render,
    Styled as _, TestAppContext, Toggled, VisualTestContext, Window, WindowAppearance, div, px,
    size,
};
use serde_json::{Value, json};

use super::choices::Choice;
use super::{Section, TrustAgent, ntfy};
use crate::components::{Button, HoverHelp, Role};
use crate::desktop::updates::fake::{Feed, Seen, fake_host};
use crate::focus::{self, Mark};
use crate::hook_setup::HookAgent;
use crate::main_view::MainView;
use crate::operations::{OpKey, Work};
use crate::test_support::{
    self, any_open, bounds, click, focused, focused_id, frame, keys, label, meta,
    nudge_held_pointer, one_command, settle, started,
};
use crate::{layers, root, session, theme};
use farhelm_input_mapping::Platform;

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// The root view the tests open Settings from: the gear the sidebar draws on its host rail, as a plain button with
/// a focus handle the test holds, after another control ("elsewhere", standing in for whatever held focus before the
/// gear was clicked, the terminal usually).
struct Rail {
    root: root::Attachment,
    gear: FocusHandle,
}

impl Render for Rail {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gear = self.gear.clone();
        let content = div()
            .size_full()
            .p(px(20.))
            .child(Button::new(
                "elsewhere",
                "Elsewhere",
                HoverHelp::tooltip("A control away from the gear"),
                Role::Button,
            ))
            .child(
                Button::new(
                    "gear",
                    "Settings",
                    HoverHelp::tooltip("Settings: choices that apply to every host on this helm"),
                    Role::Button,
                )
                .focus(&self.gear)
                .on_click(move |_, window, cx| {
                    let mark = Mark::take(cx);
                    super::open(&gear, &mark, window, cx);
                }),
            );
        root::wrap(content, &self.root, window, cx)
    }
}

/// The section button that shows `section`, also used to check which control kept focus.
pub(super) fn section_button(section: Section) -> &'static str {
    section.button_id()
}

/// Select a section through the sidebar. The agent pages can be outside the clipped part of the navigation.
pub(super) fn click_section(cx: &mut VisualTestContext, section: Section) {
    click_nav(cx, section_button(section));
}

/// Click the navigation row drawn under `selector`, scrolling the navigation to it first: a registered custom agent's
/// row (`settings-section-custom-<id>`) has an id of its own that [`section_button`] cannot name.
pub(super) fn click_nav(cx: &mut VisualTestContext, selector: &'static str) {
    let viewport = bounds(cx, "settings-navigation-region");
    let row = bounds(cx, selector);
    if row.bottom() > viewport.bottom() || row.top() < viewport.top() {
        cx.simulate_event(gpui::ScrollEvent {
            position: viewport.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(
                px(0.),
                viewport.center().y - row.center().y,
            )),
            ..Default::default()
        });
        settle(cx);
    }
    assert!(shows_whole(cx, selector, "settings-navigation-region"));
    click(cx, selector);
}

/// Keep a fake desktop updater as the app's, as the desktop app does at startup when its updater runs, with automatic
/// updates starting at `automatic`. Its automatic-updates write succeeds unless `refuse` is set when it is called, and
/// every value it is asked to write, saved or not, lands in `writes`, so a test sees each press reach the updater.
/// The feed and command count let the App tests drive progress without starting an actual update.
fn keep_updater(
    cx: &mut VisualTestContext,
    automatic: bool,
    refuse: &Rc<Cell<bool>>,
    writes: &Rc<RefCell<Vec<bool>>>,
) -> (Rc<Feed>, Rc<Seen>) {
    let (feed, seen) = (Rc::new(Feed::default()), Rc::new(Seen::default()));
    seen.automatic.set(automatic);
    let mut host = fake_host(&feed, &seen, false);
    let (refuse, writes) = (refuse.clone(), writes.clone());
    host.set_automatic_updates = Box::new(move |on| {
        writes.borrow_mut().push(on);
        if refuse.get() {
            Err("The choice could not be saved".to_string())
        } else {
            Ok(())
        }
    });
    cx.update(|_, cx| crate::desktop::updates::keep(Some(host), cx));
    settle(cx);
    (feed, seen)
}

/// The preferences collection holding `preferences`.
pub(super) fn preferences_state(preferences: &Preferences) -> CollectionState {
    CollectionState {
        collection: Collection::Preferences,
        meta: meta(&[PREFERENCES_KEY]),
        entries: vec![KeyedEntry {
            key: PREFERENCES_KEY.into(),
            value: serde_json::to_value(preferences).unwrap(),
        }],
    }
}

/// The helm pushes `preferences` as its row, as it does before replying to a save that changed it.
pub(super) fn push(helm: &mut FakeHelm, preferences: &Preferences, cx: &mut VisualTestContext) {
    let state = preferences_state(preferences);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(cx);
}

/// The app over the fake helm holding `preferences`, in an active window as tall as a laptop screen's showing the
/// gear, with the gear's focus handle. Nothing is open yet.
pub(super) fn open_rail<'a>(
    cx: &'a mut TestAppContext,
    preferences: &Preferences,
) -> (FakeHelm, &'a mut VisualTestContext, FocusHandle) {
    open_rail_with(cx, preferences, Vec::new())
}

/// [`open_rail`], with `more` collections in the helm's first snapshot beside the preference row: the store applies
/// pushed changes only to a collection its snapshot installed, so a test that needs hosts (Recipes' place names, say)
/// puts them here.
pub(super) fn open_rail_with<'a>(
    cx: &'a mut TestAppContext,
    preferences: &Preferences,
    more: Vec<CollectionState>,
) -> (FakeHelm, &'a mut VisualTestContext, FocusHandle) {
    open_rail_serving(cx, preferences, more, None)
}

/// [`open_rail_with`], with one saved custom agent, "Example Code" (`example-code`), in the helm's first snapshot.
fn open_rail_with_example_code(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, FocusHandle) {
    open_rail_with(cx, &Preferences::default(), vec![example_code_catalog()])
}

/// Refuse an editor's Save with enough text to hide the remedy. The editor has its own
/// footer. A refusal shown while closing Settings would get an explicit stop and
/// wouldn't exercise the default. Pass the footer buttons in Tab order, Save last.
/// Use real text metrics in the caller since wrapping determines what fits.
///
/// Start each traversal on Save. Plain Tab in either direction must reach the message
/// even on a Mac with Keyboard navigation off. Only the walk through the ordinary
/// buttons needs Option there. Each retry should send the original draft exactly once.
pub(super) fn read_refusal_and_retry(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    method: Method,
    path: &str,
    error: &'static str,
    buttons: &[&'static str],
) {
    use crate::focus::TabReach::{EveryControl, TextFieldsAndPopups};

    let save = *buttons.last().unwrap();
    let reason = "Could not save this change. ".repeat(70) + "Retry";
    cx.simulate_resize(size(px(900.), px(600.)));
    settle(cx);
    click(cx, save);
    let (mut request, draft) = one_command(helm, method, path);
    for (reach, forward, backward, retry) in [
        (EveryControl, "tab", "shift-tab", "enter"),
        (TextFieldsAndPopups, "alt-tab", "alt-shift-tab", "space"),
    ] {
        cx.update(|_, cx| focus::follow_tab_reach(Rc::new(move || reach), cx));
        helm.reply(request, 409, Some(json!(reason)));
        settle(cx);
        assert_eq!(label_of(cx, error).as_deref(), Some(reason.as_str()));
        assert!(!drawn(cx, "settings-close-outcome"));
        assert_eq!(focused_id(cx).as_deref(), Some(save));
        for &button in buttons.iter().rev().skip(1) {
            keys(cx, backward);
            assert_eq!(focused_id(cx).as_deref(), Some(button));
        }
        keys(cx, "shift-tab");
        assert_eq!(focused_id(cx).as_deref(), Some("settings-notices-stop"));
        keys(cx, "shift-tab");
        assert_ne!(focused_id(cx).as_deref(), Some("settings-notices-stop"));
        keys(cx, "tab");
        assert_eq!(focused_id(cx).as_deref(), Some("settings-notices-stop"));

        // The same region can remember a previous scroll position across retries.
        keys(cx, "home");
        // A wrapped host sentence can be taller than the viewport. Compare its bottom edge
        // with the clip instead of requiring the whole text run to fit at once.
        let viewport = bounds(cx, "settings-notices");
        let start = bounds(cx, error);
        assert!(
            start.bottom() > viewport.bottom(),
            "{start:?} in {viewport:?}"
        );
        keys(cx, "end");
        assert_eq!(focused_id(cx).as_deref(), Some("settings-notices-stop"));
        let end = bounds(cx, error);
        assert!(end.top() < start.top());
        assert!(
            end.bottom() <= viewport.bottom() + px(0.5) && end.bottom() > viewport.top(),
            "{end:?} in {viewport:?}"
        );
        for &button in buttons {
            keys(cx, forward);
            assert_eq!(focused_id(cx).as_deref(), Some(button));
        }
        let nodes = frame(cx);
        let button = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(save))
            .unwrap();
        assert_eq!(button.visible_bounds, button.bounds);
        keys(cx, retry);
        let (next, body) = one_command(helm, method, path);
        assert_eq!(body, draft);
        request = next;
    }
}

/// A saved agent lets tests distinguish reverting a command from dropping the entire Add form.
fn example_code_catalog() -> CollectionState {
    CollectionState {
        collection: Collection::CustomAgents,
        meta: meta(&["example-code"]),
        entries: vec![KeyedEntry {
            key: "example-code".into(),
            value: json!({
                "id": "example-code",
                "display_name": "Example Code",
                "command": "~/bin/example",
                "supports_resumption": false,
                "supports_reporting": false,
            }),
        }],
    }
}

/// [`open_rail_with`], with the UI session's file transfers sent to `served` (a fake's handle) instead of a helm client,
/// which the Export & import tests drive (`super::transfer_tests`). They must be served before the first snapshot,
/// since the UI session takes them when the snapshot makes it.
pub(super) fn open_rail_serving<'a>(
    cx: &'a mut TestAppContext,
    preferences: &Preferences,
    more: Vec<CollectionState>,
    served: Option<farhelm_helm_client::Transfers>,
) -> (FakeHelm, &'a mut VisualTestContext, FocusHandle) {
    let (mut helm, connection) = started(cx);
    if let Some(served) = served {
        cx.update(|cx| connection.update(cx, |connection, _| connection.serve_transfers(served)));
    }
    let mut snapshot = vec![preferences_state(preferences)];
    snapshot.extend(more);
    helm.connect(snapshot);
    cx.run_until_parked();
    let gear = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let held = gear.clone();
    let (_, window) = test_support::open_view(cx, move |window, cx| Rail {
        root: root::attach(window, cx),
        gear: held,
    });
    window.simulate_resize(size(px(1600.), px(1000.)));
    settle(window);
    (helm, window, gear)
}

/// Click the gear and check that Settings opened.
pub(super) fn open_settings(cx: &mut VisualTestContext) {
    click(cx, "gear");
    assert!(any_open(cx), "the premise: the gear opened Settings");
}

/// The visible part of the Settings page, between its pinned heading and footer.
pub(super) const DIALOG_BODY: &str = "settings-body";
/// All Settings forms put Save in the footer. The host settings and launcher checkout fields keep their own Save.
/// The page footer's Save and Discard, by page: their element ids name the page they belong to, so a press held across a
/// page change cannot land on the next page's button (`SettingsDialog::page_answers`).
pub(super) const CHECKOUTS_SAVE: &str = "settings-footer-save-checkouts";
pub(super) const NOTIFICATIONS_SAVE: &str = "settings-footer-save-notifications";
pub(super) const NOTIFICATIONS_DISCARD: &str = "settings-footer-discard-notifications";
pub(super) const CREDENTIALS_SAVE: &str = "settings-footer-save-credentials";
pub(super) const TENSORLAKE_SAVE: &str = "settings-footer-save-tensorlake";
pub(super) const TENSORLAKE_DISCARD: &str = "settings-footer-discard-tensorlake";

/// Whether the element drawn under `selector` lies wholly inside, top to bottom, the element drawn under `region`: a
/// control in a scrolling region shows whole only when this holds.
pub(super) fn shows_whole(
    cx: &mut VisualTestContext,
    selector: &'static str,
    region: &'static str,
) -> bool {
    let (inner, outer) = (bounds(cx, selector), bounds(cx, region));
    inner.top() >= outer.top() && inner.bottom() <= outer.bottom()
}

/// The commands the window sent since the last call.
pub(super) fn sent(helm: &mut FakeHelm) -> Vec<FakeCommand> {
    helm.commands()
}

/// The one command sent since the last call, which must be a preference save: its id and its body.
pub(super) fn one_save(helm: &mut FakeHelm) -> (u64, Value) {
    let sent = sent(helm);
    assert_eq!(sent.len(), 1, "one command was sent: {sent:?}");
    assert_eq!(
        (sent[0].method, sent[0].path.as_str()),
        (Method::Put, "/api/preferences")
    );
    (sent[0].id, sent[0].body.clone().unwrap_or_default())
}

/// Whether the switch drawn under `id` shows on; `None` when it is not drawn.
pub(super) fn switch_on(cx: &mut VisualTestContext, id: &str) -> Option<bool> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .map(|node| node.toggled == Some(Toggled::True))
}

/// Press Space on the focused switch `id` before the frame holding its newest value is on screen, and check that nothing
/// was sent. The caller changes the value with [`settle`] or [`push`], which draw it without showing it; [`keys`] would
/// show it first. No busy line is drawn either: it would mean the press reached the save and only met another one there.
pub(super) fn assert_unshown_space_is_dropped(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    id: &str,
) {
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(id),
        "the premise: the switch has focus"
    );
    assert_eq!(
        preference_work(cx),
        None,
        "the premise: no save would hold the press back"
    );
    cx.simulate_keystrokes("space");
    settle(cx);
    assert_eq!(sent(helm), [], "Space against a value not on screen yet");
    assert!(!drawn(cx, &format!("{id}-busy")), "{id} took the press");
    assert_eq!(focused_id(cx).as_deref(), Some(id), "focus stays");
}

/// Whether anything is drawn under the element id `id`.
pub(super) fn drawn(cx: &mut VisualTestContext, id: &str) -> bool {
    frame(cx)
        .into_iter()
        .any(|node| node.element_id.as_deref() == Some(id))
}

/// The work in flight on the preference row.
pub(super) fn preference_work(cx: &mut VisualTestContext) -> Option<Work> {
    cx.update(|_, cx| {
        session::current_operations(cx)
            .and_then(|operations| operations.read(cx).in_flight(&OpKey::preferences()))
    })
}

/// Every line of text the window painted, joined with single spaces, so a sentence the dialog wrapped over several lines
/// reads as one.
pub(super) fn painted(cx: &mut VisualTestContext) -> String {
    let lines: Vec<String> = frame(cx)
        .into_iter()
        .flat_map(|node| node.texts.into_iter().map(|line| line.text.to_string()))
        .collect();
    lines
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The shown section's heading.
pub(super) fn heading(cx: &mut VisualTestContext) -> Option<String> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("settings-heading"))
        .and_then(|node| node.label.map(|label| label.to_string()))
}

// ---- Opening, the sections, and focus ------------------------------------------------------------------------------

/// Exercise the same link as a restart refusal, with a catalog that can receive the new registration before Save
/// answers. A different existing agent lets us check that Add is still available after the page changes.
fn add_from_restart<'a>(
    cx: &'a mut TestAppContext,
    id: &str,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let (helm, cx, gear) = open_rail_with_example_code(cx);
    cx.update(|window, cx| {
        super::Link::AddCustomAgent(id.into())
            .open(&gear, &Mark::take(cx), window, cx)
            .expect("the link opens Settings");
    });
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Add custom agent"));
    (helm, cx)
}

/// Read the actual input values the Save action would use, including the ID before any edit.
pub(super) fn add_draft(cx: &mut VisualTestContext) -> CustomAgent {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<super::SettingsDialog>(cx).unwrap();
        let dialog = dialog.read(cx);
        assert_eq!(dialog.shown, Section::AddCustomAgent);
        dialog.custom_editor().unwrap().read(cx).edit_revision(cx).0
    })
}

/// A caption's dot has no accessible node. Look for the six-pixel marker in the strip immediately above the
/// input, bounded by the shared label height and gap. The positive case checks that a real edit paints it there.
fn id_dot(cx: &mut VisualTestContext) -> bool {
    test_support::redraw(cx);
    let field = bounds(cx, "custom-agent-id");
    let label_bottom = field.top() - px(super::choices::LABEL_GAP);
    let label_top = label_bottom - px(super::choices::LABEL_LINE_HEIGHT);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        test_support::painted_boxes(window).iter().any(|painted| {
            let rect = painted.bounds;
            rect.size == size(px(6.), px(6.)).scale(scale)
                && rect.top() >= label_top.scale(scale)
                && rect.bottom() <= label_bottom.scale(scale)
                && rect.left() >= field.left().scale(scale)
                && rect.right() <= field.right().scale(scale)
        })
    })
}

/// An untouched or empty Add page has no work for Save, Discard or the close question. Check the section mark
/// through its accessible label and the ID marker independently, since the field has its own comparison.
fn assert_clean_add(cx: &mut VisualTestContext) {
    assert_eq!(
        label(cx, section_button(Section::AddCustomAgent)).as_deref(),
        Some("+ Add custom agent")
    );
    assert!(!id_dot(cx));
    let nodes = frame(cx);
    for id in [
        "custom-agent-save-add-custom-agent",
        "custom-agent-discard-add-custom-agent",
    ] {
        assert!(
            nodes
                .iter()
                .find(|node| node.element_id.as_deref() == Some(id))
                .unwrap()
                .disabled,
            "{id}"
        );
    }
}

/// Following the link is navigation. Neither accepting the suggested ID nor clearing the form should ask to
/// save changes, and neither should opt the program into a resume flag it might not support.
#[gpui::test]
fn a_restart_id_and_an_empty_add_form_both_close_without_a_question(cx: &mut TestAppContext) {
    for clear in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = add_from_restart(&mut app, "original-id");
        assert_eq!(add_draft(cx).id, "original-id");
        assert_eq!(switch_on(cx, "custom-agent-resumption"), Some(false));
        if clear {
            fill(cx, "custom-agent-id", "");
            assert_eq!(add_draft(cx).id, "");
        }
        assert_clean_add(cx);
        keys(cx, "escape");
        assert!(!any_open(cx));
        assert!(sent(&mut helm).is_empty());
    }
}

/// An untrusted session value must neither reorder the input nor become a different ID when the input strips
/// line breaks. A word Farhelm reserved since could never be saved. Opening Add with any of them should leave
/// ordinary ID generation intact.
#[gpui::test]
fn an_unusable_restart_id_leaves_add_blank(cx: &mut TestAppContext) {
    for id in ["old\u{202e}id", "acme\n-code", "cursor"] {
        let mut app = cx.new_app();
        let (_helm, cx) = add_from_restart(&mut app, id);
        assert_eq!(add_draft(cx).id, "", "{id:?}");
        assert_clean_add(cx);
        fill(cx, "custom-agent-name", "Another Agent");
        assert_eq!(add_draft(cx).id, "another-agent");
    }
}

/// A display name could generate a perfectly valid ID that still cannot restart this session. Discard must keep
/// the suggestion independent of the name. Once saved, the next Add must suggest its own ID again.
#[gpui::test]
fn discard_keeps_the_restart_id_and_save_releases_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = add_from_restart(cx, "original-id");
    assert_eq!(add_draft(cx).id, "original-id");
    fill(cx, "custom-agent-id", "replacement");
    assert!(id_dot(cx));
    assert_card_discard(cx, "custom-agent-discard-add-custom-agent", true);
    click(cx, "custom-agent-discard-add-custom-agent");
    assert_eq!(add_draft(cx).id, "original-id");
    assert_clean_add(cx);
    fill(cx, "custom-agent-name", "Other Name");
    assert_eq!(add_draft(cx).id, "original-id");
    assert!(!id_dot(cx));
    fill(cx, "custom-agent-command", "my-agent");
    click(cx, "custom-agent-save-add-custom-agent");
    let (create, body) = one_command(&mut helm, Method::Post, "/api/custom-agents");
    assert_eq!(body["id"], "original-id");
    assert_eq!(body["supports_resumption"], false);
    helm.push(CollectionChanges {
        collection: Collection::CustomAgents,
        meta: meta(&["example-code", "original-id"]),
        upsert: vec![KeyedEntry {
            key: "original-id".into(),
            value: body.clone(),
        }],
        remove: vec![],
    });
    helm.reply(create, 201, Some(body));
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Other Name"));
    click_section(cx, Section::AddCustomAgent);
    assert_eq!(add_draft(cx).id, "");
    fill(cx, "custom-agent-name", "Another Agent");
    assert_eq!(add_draft(cx).id, "another-agent");
}

/// A clean prefill and a dirty draft with an empty ID are both occupied. Exercise the guard directly because
/// opening another link ordinarily creates a new Settings dialog.
#[gpui::test]
fn a_restart_link_never_overwrites_an_add_draft(cx: &mut TestAppContext) {
    let (_helm, cx) = add_from_restart(cx, "original-id");
    for dirty in [false, true] {
        if dirty {
            fill(cx, "custom-agent-id", "");
            fill(cx, "custom-agent-command", "my-agent");
        }
        let before = add_draft(cx);
        assert_eq!(before.id, if dirty { "" } else { "original-id" });
        assert_eq!(before.command, if dirty { "my-agent" } else { "" });
        cx.update(|window, cx| {
            let dialog = layers::last_opened::<super::SettingsDialog>(cx).unwrap();
            dialog.update(cx, |dialog, cx| {
                dialog.prefill_add_custom_agent("different-id", window, cx)
            });
        });
        settle(cx);
        assert_eq!(add_draft(cx), before);
    }
}

/// The catalog owns navigation even when it is empty. An external delete before a PUT settles takes the user
/// back to Add while retaining the draft and its receipt. A confirmed Delete retires the draft.
/// Delete asks the shared inline question, frozen on the registration's name and ID and starting on Cancel, since a
/// deleted registration is gone for good; Escape there cancels it, keeps Settings open and returns focus to Delete,
/// and an accepted Save and Close takes an unanswered Delete question away and saves the draft (the newer answer wins).
/// The previews and sidebar hover help isolate registered text so it cannot reorder the surrounding app words.
/// The retained draft also exposes the deletion and recovery instructions as a screen-reader status.
/// A busy key refuses either write with the shared reason and leaves the draft available for retry.
/// An unreadable catalog exposes the helm's reason on the first read and preserves the page on a failed refresh.
/// Settings search finds the saved agent by its name, ID and command, and opens the editor without a read.
/// Screen readers must get the YOLO warning as well as the link to the setup guide.
/// When a push matches the in-flight save before its reply, Save keeps focus and another push cannot replace the edit.
/// Escape while a Delete is out waits for it, even when the push removing the editor comes before the reply, and then
/// closes Settings without asking about the deleted draft.
#[gpui::test]
fn creating_and_deleting_a_custom_agent_follows_the_catalog(cx: &mut TestAppContext) {
    const DISPLAY_NAME: &str = "Example Code סוכן";
    const COMMAND: &str = "~/bin/כלי-42";
    let collection = Collection::CustomAgents;
    let status = |order: &[&str], availability| CollectionChanges {
        collection,
        meta: farhelm_proto::ui_channel::CollectionMeta {
            availability,
            ..meta(order)
        },
        upsert: vec![],
        remove: vec![],
    };
    let unavailable = || Availability::Unavailable {
        error: "The registration database is locked. Try again.".into(),
    };
    let (mut helm, cx, _gear) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![CollectionState {
            collection,
            meta: status(&[], unavailable()).meta,
            entries: vec![],
        }],
    );
    open_settings(cx);
    click_section(cx, Section::AddCustomAgent);
    assert_eq!(heading(cx).as_deref(), Some("Add custom agent"));
    let catalog_error = "custom-agent-catalog-error";
    assert_eq!(
        label(cx, catalog_error).as_deref(),
        Some("Could not load custom agents: The registration database is locked. Try again.")
    );
    helm.push(status(&[], Availability::Available));
    settle(cx);
    assert!(!drawn(cx, catalog_error));
    into_view(cx, "custom-agent-docs");
    assert!(
        label_of(cx, "custom-agent-contract-note")
            .is_some_and(|note| note.contains("Custom agents always run as YOLO"))
    );
    assert!(frame(cx).into_iter().any(|node| {
        node.element_id.as_deref() == Some("custom-agent-docs")
            && node.role == Some(Role::Link)
            && node.label.as_deref() == Some("Custom agents guide ↗")
    }));
    fill(cx, "custom-agent-name", DISPLAY_NAME);
    fill(cx, "custom-agent-command", COMMAND);
    into_view(cx, "custom-agent-resumption");
    click(cx, "custom-agent-resumption");
    assert_eq!(switch_on(cx, "custom-agent-resumption"), Some(true));
    for id in ["custom-agent-start-preview", "custom-agent-resume-preview"] {
        into_view(cx, id);
        let lines = crate::session_list::tests::texts_within(&frame(cx), id);
        assert!(
            lines
                .iter()
                .any(|line| { crate::host_text::tests::paints_isolated(&line.text, COMMAND) }),
            "{id} isolates the command on its own: {lines:?}"
        );
    }
    click(cx, "custom-agent-save-add-custom-agent");
    let (create, body) = one_command(&mut helm, Method::Post, "/api/custom-agents");
    assert_eq!(
        body,
        json!({
            "id": "example-code",
            "display_name": DISPLAY_NAME,
            "command": COMMAND,
            "supports_resumption": true,
            "supports_reporting": false,
        })
    );
    helm.push(CollectionChanges {
        collection,
        meta: meta(&["example-code"]),
        upsert: vec![KeyedEntry {
            key: "example-code".into(),
            value: body.clone(),
        }],
        remove: vec![],
    });
    helm.reply(create, 201, Some(body));
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some(DISPLAY_NAME));

    let nav = "settings-section-custom-example-code";
    assert!(shows_whole(cx, nav, "settings-navigation-region"));
    let at = test_support::center(cx, nav);
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    test_support::advance(cx, crate::layers::HOVER_DELAY);
    let tooltip =
        crate::session_list::tests::texts_within(&frame(cx), "custom-agent-nav-help-example-code");
    assert!(
        tooltip
            .iter()
            .any(|line| { crate::host_text::tests::paints_isolated(&line.text, DISPLAY_NAME) }),
        "the tooltip isolates the registered name: {tooltip:?}"
    );

    fill(cx, "custom-agent-command", "~/bin/example-v2");
    let key = crate::operations::OpKey::custom_agent("example-code");
    let operations = cx.update(|_, cx| crate::session::current_operations(cx).expect("connected"));
    cx.update(|_, cx| {
        operations.update(cx, |store, cx| {
            store
                .hold(&key, crate::operations::Work::Save, cx)
                .expect("hold the saved registration's key");
        })
    });
    click(cx, "custom-agent-save-custom-example-code");
    assert_eq!(
        label(cx, "custom-agent-error").as_deref(),
        Some("Not saved: another operation was in progress. Try again.")
    );
    click(cx, "custom-agent-delete-custom-example-code");
    click(cx, "prompt-confirm");
    assert_eq!(
        label(cx, "custom-agent-error").as_deref(),
        Some("Not deleted: another operation was in progress. Try again.")
    );
    assert!(!drawn(cx, "prompt"), "the answered question is gone");
    assert!(drawn(cx, "custom-agent-save-custom-example-code") && sent(&mut helm).is_empty());
    cx.update(|_, cx| operations.update(cx, |store, cx| store.release(&key, cx)));
    reach(cx, "custom-agent-save-custom-example-code");
    keys(cx, "space");
    let (update, edited) = one_command(&mut helm, Method::Put, "/api/custom-agents/example-code");
    assert_eq!(edited["command"], "~/bin/example-v2");
    let mut pushed = CollectionChanges {
        collection,
        meta: meta(&["example-code"]),
        upsert: vec![KeyedEntry {
            key: "example-code".into(),
            value: edited.clone(),
        }],
        remove: vec![],
    };
    for command in ["~/bin/example-v2", "~/bin/external-edit"] {
        pushed.upsert[0].value["command"] = json!(command);
        helm.push(pushed.clone());
        settle(cx);
        cx.update(|_, cx| {
            let store = session::current_store(cx).expect("the helm is connected");
            let catalog = store.read(cx).collections();
            let saved = catalog.get::<CustomAgent>("example-code").unwrap();
            assert_eq!(saved.command, command, "the catalog applied this push");
        });
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("custom-agent-save-custom-example-code")
        );
        assert!(painted(cx).contains("~/bin/example-v2"));
        keys(cx, "space");
        assert!(sent(&mut helm).is_empty(), "Save is still busy");
    }
    helm.push(CollectionChanges {
        collection,
        meta: meta(&[]),
        upsert: vec![],
        remove: vec!["example-code".into()],
    });
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Add custom agent"));
    helm.reply(
        update,
        404,
        Some(json!({"error": "Custom agent is no longer registered"})),
    );
    settle(cx);
    click_section(cx, Section::AddCustomAgent);
    click(cx, "settings-section-custom-example-code");
    let nodes = frame(cx);
    let notice = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some("custom-agent-deleted-notice"))
        .expect("the retained draft exposes the deletion notice");
    assert_eq!(notice.role, Some(Role::Status));
    assert_eq!(
        notice.label.as_deref(),
        Some("This custom agent was deleted. Save it again to keep your edits.")
    );
    assert_eq!(
        label(cx, "custom-agent-save-custom-example-code").as_deref(),
        Some("Save again")
    );
    click(cx, "custom-agent-save-custom-example-code");
    let (register, recovered) = one_command(&mut helm, Method::Post, "/api/custom-agents");
    assert_eq!(recovered, edited, "the refused PUT did not lose the edit");
    helm.push(CollectionChanges {
        collection,
        meta: meta(&["example-code"]),
        upsert: vec![KeyedEntry {
            key: "example-code".into(),
            value: recovered.clone(),
        }],
        remove: vec![],
    });
    helm.reply(register, 201, Some(recovered));
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some(DISPLAY_NAME));
    helm.push(status(&["example-code"], unavailable()));
    settle(cx);
    assert!(drawn(cx, catalog_error) && drawn(cx, "custom-agent-delete-custom-example-code"));
    assert_eq!(heading(cx).as_deref(), Some(DISPLAY_NAME));
    helm.push(status(&["example-code"], Availability::Available));
    settle(cx);
    assert!(!drawn(cx, catalog_error));

    click_section(cx, Section::Sessions);
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    click(cx, "settings-search-field");
    for query in ["custom agents", "example-code", "example-v2", DISPLAY_NAME] {
        crate::test_support::select_all_text(cx);
        cx.simulate_input(query);
        settle(cx);
        assert!(drawn(
            cx,
            "settings-result-custom-example-code-custom-agent-command"
        ));
        if query == "custom agents" {
            assert!(drawn(
                cx,
                "settings-result-add-custom-agent-custom-agent-command"
            ));
        }
    }
    assert_eq!(
        label(
            cx,
            "settings-result-custom-example-code-custom-agent-command"
        ),
        Some(format!("{DISPLAY_NAME}, Command"))
    );
    keys(cx, "enter");
    assert_eq!(heading(cx).as_deref(), Some(DISPLAY_NAME));
    assert!(drawn(cx, "custom-agent-command") && sent(&mut helm).is_empty());

    // Delete asks first with the shared inline question, frozen on the registration's name and ID and starting on
    // Cancel. Escape there cancels the Delete, keeps Settings open and returns focus to Delete.
    fill(cx, "custom-agent-command", "~/bin/example-v3");
    assert!(cx.update(|_, cx| super::draft_changed_for_opened(
        Section::CustomAgent("example-code".into()),
        cx
    )));
    reach(cx, "custom-agent-delete-custom-example-code");
    keys(cx, "space");
    assert!(sent(&mut helm).is_empty(), "Delete asks first");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Delete this custom agent?")
    );
    let consequence =
        label(cx, "custom-agent-delete-consequence").expect("the question names the registration");
    assert!(
        consequence.starts_with("Delete Example Code")
            && consequence
                .ends_with("(example-code)? Existing sessions keep their saved resume command."),
        "{consequence}"
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-cancel"),
        "a Delete that cannot be undone starts on Cancel"
    );
    assert!(
        !drawn(cx, "settings-footer-close"),
        "the question owns the footer"
    );
    keys(cx, "escape");
    assert!(!drawn(cx, "prompt"), "Escape cancelled the Delete");
    assert_eq!(
        heading(cx).as_deref(),
        Some(DISPLAY_NAME),
        "Settings stays open"
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("custom-agent-delete-custom-example-code"),
        "focus returns to Delete"
    );
    assert!(
        painted(cx).contains("~/bin/example-v3"),
        "the draft remains"
    );
    assert!(sent(&mut helm).is_empty(), "Cancel sends nothing");

    // With the Delete question unanswered, an accepted "Save changes before closing?" takes the question away and
    // saves the draft. Escape from a field is Settings' own close.
    keys(cx, "space");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    into_view(cx, "custom-agent-command");
    click(cx, "custom-agent-command");
    // Kit's field takes focus on its own input element, whatever the field's id.
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("input-state"),
        "the premise: Escape is pressed from the field"
    );
    assert!(
        drawn(cx, "prompt"),
        "the premise: the Delete question is still unanswered"
    );
    keys(cx, "escape");
    assert!(painted(cx).contains("Save changes before closing?"));
    // Both questions are drawn now and both confirming answers are `prompt-confirm`, so the label tells the close
    // question's Save from the Delete question's Delete, which Enter must not press.
    let focused = frame(cx)
        .into_iter()
        .find(|node| node.flags.focused && node.element_id.is_some())
        .map(|node| (node.element_id, node.label));
    assert_eq!(
        focused
            .map(|(id, label)| (
                id.map(|id| id.to_string()),
                label.map(|label| label.to_string())
            ))
            .unwrap_or_default(),
        (Some("prompt-confirm".into()), Some("Save".into())),
        "the close question starts on its Save"
    );
    keys(cx, "enter");
    let (saved, body) = one_command(&mut helm, Method::Put, "/api/custom-agents/example-code");
    assert_eq!(
        body["command"], "~/bin/example-v3",
        "Save and Close saved the draft"
    );
    assert!(
        !painted(cx).contains("Delete this custom agent?"),
        "the unanswered Delete question is gone"
    );
    helm.push(CollectionChanges {
        collection,
        meta: meta(&["example-code"]),
        upsert: vec![KeyedEntry {
            key: "example-code".into(),
            value: body.clone(),
        }],
        remove: vec![],
    });
    helm.reply(saved, 200, Some(body));
    settle(cx);
    assert!(!any_open(cx), "the saved close closed Settings");

    // A deliberate Delete abandons this edit instead of retaining it for recovery. Here the push that removes the
    // registration is settled before the Delete's reply; the tests after this one cover the reply arriving first.
    open_settings(cx);
    click_nav(cx, "settings-section-custom-example-code");
    assert_eq!(
        heading(cx).as_deref(),
        Some(DISPLAY_NAME),
        "the reopened registration"
    );
    fill(cx, "custom-agent-command", "~/bin/example-v4");
    click(cx, "custom-agent-delete-custom-example-code");
    click(cx, "prompt-confirm");
    let (delete, _) = one_command(&mut helm, Method::Delete, "/api/custom-agents/example-code");
    // A close while the Delete is out waits for it (R-NR1D5), even when the push that removes the editor
    // comes before the Delete's reply.
    keys(cx, "escape");
    assert!(any_open(cx), "Escape waits for the Delete");
    assert!(!drawn(cx, "prompt"), "and asks nothing yet");
    helm.push(CollectionChanges {
        collection,
        meta: meta(&[]),
        upsert: vec![],
        remove: vec!["example-code".into()],
    });
    settle(cx);
    assert!(
        !any_open(cx),
        "the push that removed the deleting editor let the close go on before the reply"
    );
    helm.reply(delete, 204, None);
    settle(cx);
    assert!(!any_open(cx), "the deleted draft must not ask to be saved");
    assert!(
        sent(&mut helm).is_empty(),
        "closing must not re-register it"
    );
}

/// A custom agent page supplies its own actions and refusal. The last line must be
/// readable without a mouse and Save must still apply to this registration.
#[test]
fn a_custom_agent_save_refusal_scrolls_before_retry() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, _) = open_rail_with_example_code(cx);
        open_settings(cx);
        click_nav(cx, "settings-section-custom-example-code");
        fill(cx, "custom-agent-command", EDITED_COMMAND);
        read_refusal_and_retry(
            &mut helm,
            cx,
            Method::Put,
            "/api/custom-agents/example-code",
            "custom-agent-error",
            &[
                "custom-agent-delete-custom-example-code",
                "custom-agent-discard-custom-example-code",
                "custom-agent-save-custom-example-code",
            ],
        );
    });
}

/// The registration the custom agent Delete tests below delete: Example Code, `example-code`.
const DELETED_AGENT: &str = "example-code";

/// The unsaved command [`deleting_a_registered_custom_agent`] types before its Delete.
const EDITED_COMMAND: &str = "~/bin/example-edited";

/// Discard applies only to the changes listed in the close question. The saved registration still exists, and
/// its unanswered Delete must stay with the same editor when Settings stops at an unseen checkout refusal.
#[gpui::test]
fn discard_restores_a_saved_agent_and_keeps_its_delete_question(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail_with_example_code(cx);
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    let reload = refuse_folder_away_from_checkouts(&mut helm, cx);
    let nav = "settings-section-custom-example-code";
    click_nav(cx, nav);
    let editor = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let dialog = layers::last_opened::<super::SettingsDialog>(cx).unwrap();
            let editor = dialog
                .read(cx)
                .custom_editor()
                .expect("Example Code is open");
            (editor.entity_id(), editor.read(cx).edit_revision(cx).0)
        })
    };
    let before = editor(cx);
    assert_eq!(before.1.command, "~/bin/example");
    fill(cx, "custom-agent-command", EDITED_COMMAND);
    assert_eq!(editor(cx).1.command, EDITED_COMMAND);
    click(cx, "custom-agent-delete-custom-example-code");
    let delete = "Delete this custom agent?";
    assert_eq!(label_of(cx, "prompt").as_deref(), Some(delete));
    click(cx, "settings-close");
    let listed = label_of(cx, "settings-close-unsaved").expect("the listed drafts");
    assert!(listed.contains("Example Code"), "{listed}");
    discard_after_matching_reload(&mut helm, cx, reload);
    click_nav(cx, nav);
    assert_eq!(editor(cx), before);
    assert_eq!(label_of(cx, "prompt").as_deref(), Some(delete));
    assert_eq!(sent(&mut helm), [], "nothing saved or deleted");
    click(cx, "settings-close");
    assert!(!any_open(cx), "the restored command leaves no unsaved edit");
}

/// The catalog removal of [`DELETED_AGENT`], as the helm pushes it once a Delete went through.
fn deleted_agent_removal() -> CollectionChanges {
    CollectionChanges {
        collection: Collection::CustomAgents,
        meta: meta(&[]),
        upsert: vec![],
        remove: vec![DELETED_AGENT.into()],
    }
}

/// Settings open on the page of the registered custom agent [`DELETED_AGENT`], with an unsaved edit of its command
/// ([`EDITED_COMMAND`]) and its confirmed Delete out: the start the custom agent Delete tests below share. Returns the
/// Delete's command id, unanswered. The edit is there so that a close which wrongly treated the deleted registration's
/// draft as unsaved work would ask about it, which each test's "asks nothing" check would then catch.
///
/// The registration arrives as a catalog push after Settings opened, the way the helm delivers one, rather than by
/// replaying [`creating_and_deleting_a_custom_agent_follows_the_catalog`]'s registration flow, which these tests do not
/// exercise.
fn deleting_a_registered_custom_agent(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, u64) {
    let collection = Collection::CustomAgents;
    let (mut helm, cx, _gear) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![CollectionState {
            collection,
            meta: meta(&[]),
            entries: vec![],
        }],
    );
    open_settings(cx);
    helm.push(CollectionChanges {
        collection,
        meta: meta(&[DELETED_AGENT]),
        upsert: vec![KeyedEntry {
            key: DELETED_AGENT.into(),
            value: json!({
                "id": DELETED_AGENT,
                "display_name": "Example Code",
                "command": "~/bin/example",
                "supports_resumption": false,
                "supports_reporting": false,
            }),
        }],
        remove: vec![],
    });
    settle(cx);
    click_nav(cx, "settings-section-custom-example-code");
    assert_eq!(heading(cx).as_deref(), Some("Example Code"), "the premise");
    fill(cx, "custom-agent-command", EDITED_COMMAND);
    assert!(cx.update(|_, cx| super::draft_changed_for_opened(
        Section::CustomAgent(DELETED_AGENT.into()),
        cx
    )));
    click(cx, "custom-agent-delete-custom-example-code");
    click(cx, "prompt-confirm");
    let (delete, _) = one_command(&mut helm, Method::Delete, "/api/custom-agents/example-code");
    (helm, cx, delete)
}

/// The Delete's own reply, not only the catalog push, has to let a waiting close go on (R-NR1D5). The helm sends the
/// catalog change before the reply (R-6XCCZ), but Settings applies a change only when it next draws, so when both land
/// in the same frame the Delete's completion runs first. Specified: Escape while the Delete of an edited registration
/// is out keeps Settings open and asks nothing; the Delete's done reply, with no push yet, closes Settings without
/// asking about the deleted draft, and the push that follows sends nothing.
///
/// Two routes let the close go on at the reply: the completion settles the close's receipt, and retiring the editor
/// drops the receipt anyway. This test holds either way, since it pins what the user sees; the refused Delete test below
/// is the one that fails without the completion's own settle.
#[gpui::test]
fn a_close_waiting_on_a_custom_agent_delete_goes_on_at_its_reply(cx: &mut TestAppContext) {
    let (mut helm, cx, delete) = deleting_a_registered_custom_agent(cx);
    keys(cx, "escape");
    assert!(any_open(cx), "Escape waits for the Delete");
    assert!(!drawn(cx, "prompt"), "and asks nothing yet");
    helm.reply(delete, 204, None);
    settle(cx);
    assert!(!any_open(cx), "the done reply let the close go on");
    helm.push(deleted_agent_removal());
    settle(cx);
    assert!(!any_open(cx), "the late push opens nothing");
    assert!(sent(&mut helm).is_empty(), "the late push sends nothing");
}

/// A close waits on a Delete so that a refusal is not closed over unseen (R-NR1D5). Specified: with the Delete of an
/// edited registration out and Sessions shown, Escape keeps Settings open and asks nothing; the helm's refusal then
/// stops the close and brings the agent's page back with the helm's reason and the unsaved edit, still asking nothing.
#[gpui::test]
fn a_refused_custom_agent_delete_stops_the_close_that_waited_for_it(cx: &mut TestAppContext) {
    const REFUSAL: &str = "The registration database is locked. Try again.";
    let (mut helm, cx, delete) = deleting_a_registered_custom_agent(cx);
    // Away from the agent's page, so the refusal has to bring the page back rather than find it already shown.
    click_section(cx, Section::Sessions);
    assert_eq!(
        heading(cx).as_deref(),
        Some("Sessions"),
        "the premise: the agent's page is out of view"
    );
    keys(cx, "escape");
    assert!(any_open(cx), "Escape waits for the Delete");
    assert!(!drawn(cx, "prompt"), "the wait asks nothing");
    helm.reply(delete, 409, Some(json!(REFUSAL)));
    settle(cx);
    assert!(any_open(cx), "the refusal stopped the close");
    assert!(!drawn(cx, "prompt"), "and asked nothing");
    assert_eq!(heading(cx).as_deref(), Some("Example Code"));
    assert_eq!(label(cx, "custom-agent-error").as_deref(), Some(REFUSAL));
    assert!(
        painted(cx).contains(EDITED_COMMAND),
        "the refused Delete kept the edit"
    );
}

/// After a Delete, Settings must not keep showing the page of a registration that is gone, nor offer it in the
/// navigation. Specified: with Settings left open, the Delete's done reply shows Add custom agent, and the catalog push
/// that follows takes the agent's navigation entry away, all without a question.
#[gpui::test]
fn a_deleted_custom_agent_leaves_settings_on_add_custom_agent(cx: &mut TestAppContext) {
    const NAV: &str = "settings-section-custom-example-code";
    let (mut helm, cx, delete) = deleting_a_registered_custom_agent(cx);
    helm.reply(delete, 204, None);
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Add custom agent"));
    // The navigation follows the catalog, which has not heard of the Delete yet.
    assert!(drawn(cx, NAV), "the premise: the entry waits for the push");
    helm.push(deleted_agent_removal());
    settle(cx);
    assert!(any_open(cx), "Settings stays open");
    assert!(
        !drawn(cx, "prompt"),
        "and asks nothing about the deleted draft"
    );
    assert_eq!(heading(cx).as_deref(), Some("Add custom agent"));
    assert!(!drawn(cx, NAV), "the push took the entry away");
}

/// GPUI can install a footer's handlers before the window presents it, and a press then must not act on what the
/// person has not seen. Specified: with drafts on Checkouts and Notifications and Checkouts' footer shown, Notifications
/// is shown and drawn but not presented, and a click on the spot of its Save sends nothing; once presented, a click
/// there sends the Notifications draft.
#[gpui::test]
fn a_footer_drawn_but_not_yet_shown_takes_no_press(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    fill(cx, Field::Folder.selector(), "~/held");
    click(cx, section_button(Section::Notifications));
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1, "the premise: the ntfy read");
    helm.reply(
        reads[0].0,
        200,
        Some(ntfy("https://ntfy.sh", "saved", "default", false)),
    );
    settle(cx);
    fill(cx, "ntfy-topic", "edited");
    let at = test_support::center(cx, NOTIFICATIONS_SAVE);
    click(cx, section_button(Section::Checkouts));
    test_support::show_next_frame(cx);
    assert!(
        drawn(cx, CHECKOUTS_SAVE),
        "the premise: Checkouts' footer is shown"
    );

    cx.update(|window, cx| {
        let dialog = layers::last_opened::<super::SettingsDialog>(cx).expect("Settings is open");
        dialog.update(cx, |dialog, cx| {
            dialog.show(Section::Notifications, window, cx)
        });
        window.draw(cx).clear(cx);
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    assert_eq!(sent(&mut helm), [], "the unpresented Save took no press");
    test_support::show_next_frame(cx);
    assert_eq!(
        test_support::center(cx, NOTIFICATIONS_SAVE),
        at,
        "the premise: the click spot is Notifications' Save"
    );

    click(cx, NOTIFICATIONS_SAVE);
    let saved = sent(&mut helm);
    assert_eq!(saved.len(), 1, "{saved:?}");
    assert_eq!(saved[0].path, "/api/ntfy-alerts");
}

/// A press can reach the presented page's Save handler after a keyboard page switch, before the next frame is drawn,
/// and must not save the page the person just left. Specified: with drafts on Checkouts and Notifications and
/// Checkouts' footer shown, Notifications is shown without a draw, and a click on the spot of the footer's Save sends
/// nothing.
#[gpui::test]
fn a_press_before_the_next_page_is_drawn_saves_neither_page(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    fill(cx, Field::Folder.selector(), "~/held");
    click(cx, section_button(Section::Notifications));
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1, "the premise: the ntfy read");
    helm.reply(
        reads[0].0,
        200,
        Some(ntfy("https://ntfy.sh", "saved", "default", false)),
    );
    settle(cx);
    fill(cx, "ntfy-topic", "edited");
    click(cx, section_button(Section::Checkouts));
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, CHECKOUTS_SAVE);

    cx.update(|window, cx| {
        let dialog = layers::last_opened::<super::SettingsDialog>(cx).expect("Settings is open");
        dialog.update(cx, |dialog, cx| {
            dialog.show(Section::Notifications, window, cx)
        });
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Notifications"), "the premise");
    assert_eq!(
        sent(&mut helm),
        [],
        "Checkouts' Save did not act once another page was shown"
    );
}

/// Two custom agent drafts are two forms on two pages, and the close question used to say "Custom agent" once and jump
/// to one of the pages, so the person could not tell what the question's Save or Discard would cover. Specified: with a
/// draft on Add custom agent and an edit of the registered Example Code, which the helm then deletes elsewhere, Close
/// from Sessions names "Add custom agent" and Example Code by the display name it last had in one line, and Sessions
/// stays shown behind the question.
#[gpui::test]
fn the_close_question_names_each_custom_agent_draft_and_stays_put(cx: &mut TestAppContext) {
    let collection = Collection::CustomAgents;
    let (mut helm, cx, _gear) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![CollectionState {
            collection,
            meta: meta(&[]),
            entries: vec![],
        }],
    );
    open_settings(cx);
    helm.push(CollectionChanges {
        collection,
        meta: meta(&["example-code"]),
        upsert: vec![KeyedEntry {
            key: "example-code".into(),
            value: json!({
                "id": "example-code",
                "display_name": "Example Code",
                "command": "~/bin/example",
                "supports_resumption": false,
                "supports_reporting": false,
            }),
        }],
        remove: vec![],
    });
    settle(cx);
    click_nav(cx, "settings-section-custom-example-code");
    assert_eq!(heading(cx).as_deref(), Some("Example Code"), "the premise");
    fill(cx, "custom-agent-command", "~/bin/example-v2");
    click_section(cx, Section::AddCustomAgent);
    fill(cx, "custom-agent-name", "Fixture Agent");
    click_section(cx, Section::Sessions);
    // Deleted elsewhere: the edited draft stays, and the question still knows the name it last loaded.
    helm.push(CollectionChanges {
        collection,
        meta: meta(&[]),
        upsert: vec![],
        remove: vec!["example-code".into()],
    });
    settle(cx);
    assert!(
        cx.update(|_, cx| {
            session::current_store(cx)
                .expect("a UI session")
                .read(cx)
                .collections()
                .get::<CustomAgent>("example-code")
                .is_none()
        }),
        "the premise: the helm no longer lists the registration"
    );

    click(cx, "settings-close");
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Save changes before closing?")
    );
    let line = label_of(cx, "settings-close-unsaved").expect("the question's Unsaved line");
    assert!(
        line.starts_with("Unsaved: Add custom agent, ") && line.contains("Example Code"),
        "each draft named, the deleted registration by the name it last had: {line}"
    );
    assert!(!line.contains("Custom agent"), "{line}");
    click(cx, "prompt-cancel");
    assert_eq!(
        heading(cx).as_deref(),
        Some("Sessions"),
        "two pages are affected, so neither is shown"
    );
    assert_eq!(sent(&mut helm), []);
}

/// Why: the close question's Discard covers only the drafts it was asked about (R-7HPJ6), so a draft that changes
/// while the question is open keeps Settings open. Discard used to keep it open silently: the question went away and
/// Settings stayed on whatever page was behind it, so pressing Discard looked like it did nothing. Save already
/// shows the page of a draft it skips, and Discard now does the same.
///
/// Specified: with drafts on Add custom agent and on Example Code, Close from Sessions asks with Sessions still shown.
/// If the helm deletes Example Code elsewhere while the question is open, Discard leaves Settings open on that
/// registration's page (headed by its ID, as a deleted registration is) with no question and nothing sent. Both drafts
/// survive, so a second Close asks again and names them both.
#[gpui::test]
fn a_discard_after_a_draft_changed_under_the_close_question_shows_that_draft(
    cx: &mut TestAppContext,
) {
    let collection = Collection::CustomAgents;
    let (mut helm, cx, _gear) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![CollectionState {
            collection,
            meta: meta(&[]),
            entries: vec![],
        }],
    );
    open_settings(cx);
    helm.push(CollectionChanges {
        collection,
        meta: meta(&["example-code"]),
        upsert: vec![KeyedEntry {
            key: "example-code".into(),
            value: json!({
                "id": "example-code",
                "display_name": "Example Code",
                "command": "~/bin/example",
                "supports_resumption": false,
                "supports_reporting": false,
            }),
        }],
        remove: vec![],
    });
    settle(cx);
    click_nav(cx, "settings-section-custom-example-code");
    assert_eq!(heading(cx).as_deref(), Some("Example Code"), "the premise");
    fill(cx, "custom-agent-command", "~/bin/example-v2");
    click_section(cx, Section::AddCustomAgent);
    fill(cx, "custom-agent-name", "Fixture Agent");
    click_section(cx, Section::Sessions);
    click(cx, "settings-close");
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Save changes before closing?"),
        "the premise: the question is open"
    );
    assert_eq!(
        heading(cx).as_deref(),
        Some("Sessions"),
        "the premise: with two pages affected, the question leaves Sessions shown"
    );

    // Deleted elsewhere while the question is open, which changes the Example Code draft it asked about.
    helm.push(CollectionChanges {
        collection,
        meta: meta(&[]),
        upsert: vec![],
        remove: vec!["example-code".into()],
    });
    settle(cx);
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Save changes before closing?"),
        "the premise: the push left the question open"
    );
    assert!(
        cx.update(|_, cx| {
            session::current_store(cx)
                .expect("a UI session")
                .read(cx)
                .collections()
                .get::<CustomAgent>("example-code")
                .is_none()
        }),
        "the premise: the helm no longer lists the registration"
    );

    click(cx, "prompt-alternative-0");
    assert!(!drawn(cx, "prompt"), "Discard answered the question");
    assert_eq!(
        heading(cx).as_deref(),
        Some("example-code"),
        "Settings stays open on the page of the draft that changed, headed by its ID now that the helm no longer \
         lists it"
    );
    assert_eq!(sent(&mut helm), [], "Discard saved and deleted nothing");
    click(cx, "settings-close");
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Save changes before closing?"),
        "the drafts are still there, so the next Close asks again"
    );
    let line = label_of(cx, "settings-close-unsaved").expect("the question's Unsaved line");
    assert!(
        line.contains("Add custom agent") && line.contains("Example Code"),
        "both drafts survived Discard, the changed one included: {line}"
    );
}

/// Why: `antigravity-acp` was a valid custom agent ID until it became a built-in agent type's word, and later built-in
/// types reserve theirs the same way. The editor once checked every Save against the reservation, so such a
/// registration could not be edited at all, while the helm accepts the edit (R-7K330).
///
/// Specified: an edit of a registration stored under a now-reserved ID sends its PUT; once the helm has deleted that
/// registration, Save again (a create) is refused in the editor with the helm's reservation reason and sends
/// nothing.
#[gpui::test]
fn a_registration_whose_id_became_a_built_in_word_saves_edits_but_is_not_registered_again(
    cx: &mut TestAppContext,
) {
    check_reserved_registration(
        cx,
        "antigravity-acp",
        "settings-section-custom-antigravity-acp",
        "custom-agent-save-custom-antigravity-acp",
    );
}

/// A saved `grok-build` registration has a Settings page of its own. Editing it must still address the custom
/// agent even though a new registration under the same ID would collide with the built-in agent.
#[gpui::test]
fn grok_build_registration_remains_editable_but_cannot_be_recreated(cx: &mut TestAppContext) {
    check_reserved_registration(
        cx,
        "grok-build",
        "settings-section-custom-grok-build",
        "custom-agent-save-custom-grok-build",
    );
}

/// Have the helm delete the registration while an edit is out, so we exercise both uses of the same Save button.
/// `nav` is the registration's navigation button and `save` its footer Save, whose id names the page (R-2JC9M).
fn check_reserved_registration(
    cx: &mut TestAppContext,
    id: &str,
    nav: &'static str,
    save: &'static str,
) {
    let collection = Collection::CustomAgents;
    let (mut helm, cx, _gear) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![CollectionState {
            collection,
            meta: meta(&[]),
            entries: vec![],
        }],
    );
    open_settings(cx);
    helm.push(CollectionChanges {
        collection,
        meta: meta(&[id]),
        upsert: vec![KeyedEntry {
            key: id.into(),
            value: json!({
                "id": id,
                "display_name": "My wrapper",
                "command": "~/bin/wrapper",
                "supports_resumption": false,
                "supports_reporting": false,
            }),
        }],
        remove: vec![],
    });
    settle(cx);
    click_nav(cx, nav);
    assert_eq!(heading(cx).as_deref(), Some("My wrapper"), "the premise");
    fill(cx, "custom-agent-command", "~/bin/wrapper-v2");
    click(cx, save);
    let (update, edited) = one_command(&mut helm, Method::Put, &format!("/api/custom-agents/{id}"));
    assert_eq!(edited["command"], "~/bin/wrapper-v2");

    // Deleted elsewhere before the reply: the draft stays, and its Save now registers the ID again.
    helm.push(CollectionChanges {
        collection,
        meta: meta(&[]),
        upsert: vec![],
        remove: vec![id.into()],
    });
    settle(cx);
    helm.reply(
        update,
        404,
        Some(json!({"error": "Custom agent is no longer registered"})),
    );
    settle(cx);
    click_section(cx, Section::AddCustomAgent);
    click_nav(cx, nav);
    assert_eq!(
        label(cx, save).as_deref(),
        Some("Save again"),
        "the premise: the next Save is a create"
    );
    click(cx, save);
    assert_eq!(
        label(cx, "custom-agent-error").as_deref(),
        Some("this ID is reserved by Farhelm")
    );
    assert_eq!(sent(&mut helm), []);
}

/// R-G9KB0 and R-2JC9M: a control acts only on what it showed. The footer's Save sits in the same place on
/// every page, so a pointer press started on one page's Save and released after the page changed would otherwise land
/// on the next page's Save and send drafts the person never chose to save. Specified: with drafts on Checkouts and
/// Notifications, a press held on Checkouts' Save while the keyboard shows Notifications, then nudged a pixel and
/// released over Notifications' Save, sends nothing; an ordinary click on that Save then sends the Notifications draft.
#[gpui::test]
fn a_press_held_across_a_page_change_saves_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    fill(cx, Field::Folder.selector(), "~/held");
    click(cx, section_button(Section::Notifications));
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1, "the premise: the ntfy read");
    helm.reply(
        reads[0].0,
        200,
        Some(ntfy("https://ntfy.sh", "saved", "default", false)),
    );
    settle(cx);
    fill(cx, "ntfy-topic", "edited");
    click(cx, section_button(Section::Checkouts));

    let at = test_support::center(cx, CHECKOUTS_SAVE);
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    reach(cx, section_button(Section::Notifications));
    keys(cx, "space");
    assert_eq!(heading(cx).as_deref(), Some("Notifications"));
    // Let the next page present so an unshown Save cannot explain the ignored release.
    test_support::show_next_frame(cx);
    assert_eq!(
        test_support::center(cx, NOTIFICATIONS_SAVE),
        at,
        "the premise: the next page's Save is under the held pointer"
    );
    let at = nudge_held_pointer(cx, at);
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    assert_eq!(sent(&mut helm), [], "the held press saved nothing");

    click(cx, NOTIFICATIONS_SAVE);
    let saved = sent(&mut helm);
    assert_eq!(saved.len(), 1, "{saved:?}");
    assert_eq!(saved[0].path, "/api/ntfy-alerts");
}

/// R-G9KB0 and R-2JC9M, for the custom agent editor's own footer, which every custom agent page draws in the same
/// pinned spot instead of the page footer. Before its buttons' ids named the page, a press held on one agent's Save,
/// Discard or Delete while the keyboard switched to another agent's page finished on that page's button, saving,
/// throwing away or offering to delete a registration the person never chose. Specified: with drafts on two registered
/// agents, Alpha and Beta, a press held on Alpha's Save, Discard or Delete and released over Beta's same button after a
/// keyboard switch sends nothing, leaves Beta's draft in place and opens no Delete question; an ordinary click on
/// Beta's Save then sends Beta's draft.
#[gpui::test]
fn a_press_held_across_custom_agent_pages_saves_and_discards_nothing(cx: &mut TestAppContext) {
    const ALPHA_NAV: &str = "settings-section-custom-alpha-code";
    const BETA_NAV: &str = "settings-section-custom-beta-code";
    let collection = Collection::CustomAgents;
    let agent = |id: &str, name: &str| KeyedEntry {
        key: id.into(),
        value: json!({
            "id": id,
            "display_name": name,
            "command": format!("~/bin/{id}"),
            "supports_resumption": false,
            "supports_reporting": false,
        }),
    };
    let (mut helm, cx, _gear) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![CollectionState {
            collection,
            meta: meta(&[]),
            entries: vec![],
        }],
    );
    open_settings(cx);
    helm.push(CollectionChanges {
        collection,
        meta: meta(&["alpha-code", "beta-code"]),
        upsert: vec![
            agent("alpha-code", "Alpha Code"),
            agent("beta-code", "Beta Code"),
        ],
        remove: vec![],
    });
    settle(cx);
    click_nav(cx, BETA_NAV);
    fill(cx, "custom-agent-command", "~/bin/beta-v2");
    click_nav(cx, ALPHA_NAV);
    fill(cx, "custom-agent-command", "~/bin/alpha-v2");
    let changed = |cx: &mut VisualTestContext, id: &str| {
        cx.update(|_, cx| super::draft_changed_for_opened(Section::CustomAgent(id.into()), cx))
    };
    let beta_changed = |cx: &mut VisualTestContext| changed(cx, "beta-code");
    // Alpha's draft is what makes the pressed Save and Discard enabled; Beta's is what a misrouted press would hit.
    assert!(
        changed(cx, "alpha-code"),
        "the premise: Alpha holds a draft"
    );
    assert!(beta_changed(cx), "the premise: Beta holds a draft");

    for (alpha, beta, what) in [
        (
            "custom-agent-save-custom-alpha-code",
            "custom-agent-save-custom-beta-code",
            "Save",
        ),
        (
            "custom-agent-discard-custom-alpha-code",
            "custom-agent-discard-custom-beta-code",
            "Discard",
        ),
        (
            "custom-agent-delete-custom-alpha-code",
            "custom-agent-delete-custom-beta-code",
            "Delete",
        ),
    ] {
        click_nav(cx, ALPHA_NAV);
        assert_eq!(heading(cx).as_deref(), Some("Alpha Code"), "the premise");
        let at = test_support::center(cx, alpha);
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        reach(cx, BETA_NAV);
        keys(cx, "space");
        assert_eq!(heading(cx).as_deref(), Some("Beta Code"));
        // Let Beta's footer present so an unshown action cannot explain the ignored release.
        test_support::show_next_frame(cx);
        assert_eq!(
            test_support::center(cx, beta),
            at,
            "the premise: Beta's {what} is under the held pointer"
        );
        let at = nudge_held_pointer(cx, at);
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        settle(cx);
        assert_eq!(sent(&mut helm), [], "the held {what} sent nothing");
        assert!(beta_changed(cx), "the held {what} left Beta's draft");
        assert!(!drawn(cx, "prompt"), "the held {what} asked nothing");
    }

    click(cx, "custom-agent-save-custom-beta-code");
    let (_, body) = one_command(&mut helm, Method::Put, "/api/custom-agents/beta-code");
    assert_eq!(body["command"], "~/bin/beta-v2");
}

/// Save again offers to recreate a deleted registration. If its ID is taken again while the button is held,
/// only a fresh click on Save may overwrite the new registration with the retained draft (R-2JC9M).
#[gpui::test]
fn a_held_save_again_cannot_overwrite_a_new_registration(cx: &mut TestAppContext) {
    hold_across_registration(cx, "custom-agent-save-custom-example-code");
}

/// Discard keeps its label when the registration returns. A held click must not
/// replace the user's edits with the new registration's command.
#[gpui::test]
fn a_held_discard_cannot_load_a_new_registration(cx: &mut TestAppContext) {
    hold_across_registration(cx, "custom-agent-discard-custom-example-code");
}

/// Both held actions must leave the same draft available for an explicit overwrite.
fn hold_across_registration(cx: &mut TestAppContext, pressed: &'static str) {
    const NAV: &str = "settings-section-custom-example-code";
    const SAVE: &str = "custom-agent-save-custom-example-code";
    let (mut helm, cx, _gear) = open_rail_with_example_code(cx);
    open_settings(cx);
    click_nav(cx, NAV);
    fill(cx, "custom-agent-command", EDITED_COMMAND);
    helm.push(deleted_agent_removal());
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Add custom agent"));
    click_nav(cx, NAV);
    test_support::show_next_frame(cx);
    assert_eq!(label(cx, SAVE).as_deref(), Some("Save again"));

    // Save is narrower than Save again, shifting Discard right. Aim near the right edge of either.
    let button = bounds(cx, pressed);
    let at = gpui::point(button.right() - px(12.), button.center().y);
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some(pressed));
    let mut catalog = example_code_catalog();
    catalog.entries[0].value["command"] = json!("~/bin/replacement");
    helm.push(CollectionChanges {
        collection: catalog.collection,
        meta: catalog.meta,
        upsert: catalog.entries,
        remove: vec![],
    });
    test_support::show_next_frame(cx);
    assert_eq!(label(cx, SAVE).as_deref(), Some("Save"));
    let at = nudge_held_pointer(cx, at);
    assert!(bounds(cx, pressed).contains(&at), "release over {pressed}");
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    assert_eq!(sent(&mut helm), [], "the held press saved nothing");
    assert!(
        painted(cx).contains(EDITED_COMMAND),
        "the edit is still visible"
    );

    click(cx, SAVE);
    let (_, body) = one_command(&mut helm, Method::Put, "/api/custom-agents/example-code");
    assert_eq!(body["command"], EDITED_COMMAND);
}

/// R-2JC9M, for the custom agent editor's own footer: a press acts only on a footer the window has presented. The
/// snapshot lives on the dialog rather than in the editor, so a page the person left and came back to must not reuse
/// the one presented before they left; otherwise a press dispatched before the return is drawn would save a draft the
/// person cannot see yet. Specified: with a draft on Alpha and its footer shown, the Sessions page is shown and
/// presented; Alpha is then shown and drawn but not presented, and a click on the spot of its Save sends nothing; once
/// presented, a click there sends Alpha's draft.
#[gpui::test]
fn a_custom_agent_footer_drawn_but_not_yet_shown_takes_no_press(cx: &mut TestAppContext) {
    const ALPHA_SAVE: &str = "custom-agent-save-custom-alpha-code";
    let collection = Collection::CustomAgents;
    let (mut helm, cx, _gear) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![CollectionState {
            collection,
            meta: meta(&[]),
            entries: vec![],
        }],
    );
    open_settings(cx);
    helm.push(CollectionChanges {
        collection,
        meta: meta(&["alpha-code"]),
        upsert: vec![KeyedEntry {
            key: "alpha-code".into(),
            value: json!({
                "id": "alpha-code",
                "display_name": "Alpha Code",
                "command": "~/bin/alpha-code",
                "supports_resumption": false,
                "supports_reporting": false,
            }),
        }],
        remove: vec![],
    });
    settle(cx);
    click_nav(cx, "settings-section-custom-alpha-code");
    fill(cx, "custom-agent-command", "~/bin/alpha-v2");
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, ALPHA_SAVE);
    // Leave for a page with no custom agent footer, so only the dialog's clearing of the snapshot keeps the
    // return from reusing the presented one: Alpha's draft and footer state are the same on both visits.
    click_section(cx, Section::Sessions);
    test_support::show_next_frame(cx);
    assert!(
        !drawn(cx, ALPHA_SAVE),
        "the premise: Alpha's footer is gone"
    );

    cx.update(|window, cx| {
        let dialog = layers::last_opened::<super::SettingsDialog>(cx).expect("Settings is open");
        dialog.update(cx, |dialog, cx| {
            dialog.show(Section::CustomAgent("alpha-code".into()), window, cx)
        });
        window.draw(cx).clear(cx);
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    assert_eq!(sent(&mut helm), [], "the unpresented Save took no press");
    test_support::show_next_frame(cx);
    assert_eq!(
        test_support::center(cx, ALPHA_SAVE),
        at,
        "the premise: the click spot is Alpha's Save"
    );

    click(cx, ALPHA_SAVE);
    let (_, body) = one_command(&mut helm, Method::Put, "/api/custom-agents/alpha-code");
    assert_eq!(body["command"], "~/bin/alpha-v2");
}

/// Discard is offered until the frame after a custom agent's save starts, and a press in that gap used to put the old
/// values back while the new ones were being saved: a done save then left the old values as an unsaved draft, and a
/// refused one lost what was typed. Specified: with an edited command, Save and Discard pressed before a redraw send
/// the edited command and keep it in the form; once the helm has pushed the saved registration and answered, as it does
/// for a real save, the form still holds the edited command and the page has no unsaved changes.
#[gpui::test]
fn a_custom_agent_discard_in_the_same_frame_as_its_save_does_nothing(cx: &mut TestAppContext) {
    const NAV: &str = "settings-section-custom-example-code";
    let (mut helm, cx, _gear) = open_rail_with_example_code(cx);
    open_settings(cx);
    click_nav(cx, NAV);
    fill(cx, "custom-agent-command", "~/bin/example-v2");
    test_support::show_next_frame(cx);
    assert_eq!(
        label_of(cx, NAV).as_deref(),
        Some("Example Code (unsaved changes)"),
        "the premise"
    );
    let save = test_support::center(cx, "custom-agent-save-custom-example-code");
    let discard = test_support::center(cx, "custom-agent-discard-custom-example-code");
    cx.update(|window, cx| {
        test_support::click_before_redraw(save, window, cx);
        test_support::click_before_redraw(discard, window, cx);
    });
    settle(cx);
    let (id, body) = one_command(&mut helm, Method::Put, "/api/custom-agents/example-code");
    assert_eq!(body["command"], "~/bin/example-v2");
    assert!(
        painted(cx).contains("~/bin/example-v2"),
        "the typed command stays"
    );
    helm.push(CollectionChanges {
        collection: Collection::CustomAgents,
        meta: meta(&["example-code"]),
        upsert: vec![KeyedEntry {
            key: "example-code".into(),
            value: body.clone(),
        }],
        remove: Vec::new(),
    });
    helm.reply(id, 200, Some(body));
    settle(cx);
    assert_eq!(label_of(cx, NAV).as_deref(), Some("Example Code"));
    assert!(painted(cx).contains("~/bin/example-v2"));
}

/// R-7GS15: "The gear always opens the Sessions section and focuses its first switch". A Settings that opened on
/// another section, or with focus outside it, would leave a keyboard user hunting for where they are. Specified: the
/// gear's click opens one dialog showing the Sessions heading, with Skip session confirmations holding focus.
#[gpui::test]
fn the_gear_opens_settings_at_sessions_with_focus_on_its_first_switch(cx: &mut TestAppContext) {
    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(Choice::SkipSessionConfirmations.id()),
        "focus starts on the first switch"
    );
}

/// Settings groups the sections in R-AP3N5's order and omits App when the updater is unavailable. The driver should
/// find the group labels and every section button in that order, with Sessions the only pressed button.
#[gpui::test]
fn the_dialog_lists_only_the_sections_this_build_has(cx: &mut TestAppContext) {
    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let listed: Vec<(String, Option<Toggled>)> = frame(cx)
        .into_iter()
        .filter(|node| {
            node.element_id.as_deref().is_some_and(|id| {
                id.starts_with("settings-section-") || id.starts_with("settings-group")
            })
        })
        .map(|node| {
            (
                node.label
                    .map(|label| label.to_string())
                    .unwrap_or_default(),
                node.toggled,
            )
        })
        .collect();
    assert_eq!(
        listed,
        [
            ("General".to_string(), None),
            ("Sessions".to_string(), Some(Toggled::True)),
            ("Appearance".to_string(), Some(Toggled::False)),
            ("Terminal".to_string(), Some(Toggled::False)),
            ("Voice".to_string(), Some(Toggled::False)),
            ("Notifications".to_string(), Some(Toggled::False)),
            ("Credentials".to_string(), Some(Toggled::False)),
            ("Export & import".to_string(), Some(Toggled::False)),
            ("Where sessions run".to_string(), None),
            ("Hosts".to_string(), Some(Toggled::False)),
            ("Checkouts".to_string(), Some(Toggled::False)),
            ("Containers".to_string(), Some(Toggled::False)),
            ("Recipes".to_string(), Some(Toggled::False)),
            ("Tensorlake".to_string(), Some(Toggled::False)),
            ("Agents".to_string(), None),
            ("Codex".to_string(), Some(Toggled::False)),
            ("Codex (Farhelm)".to_string(), Some(Toggled::False)),
            ("Claude Code".to_string(), Some(Toggled::False)),
            ("Claude (Farhelm)".to_string(), Some(Toggled::False)),
            ("Muse Code".to_string(), Some(Toggled::False)),
            ("Goose".to_string(), Some(Toggled::False)),
            ("Pi".to_string(), Some(Toggled::False)),
            ("OMP".to_string(), Some(Toggled::False)),
            ("OpenCode".to_string(), Some(Toggled::False)),
            ("Grok Build 2.x".to_string(), Some(Toggled::False)),
            ("Antigravity".to_string(), Some(Toggled::False)),
            ("Antigravity (Farhelm)".to_string(), Some(Toggled::False)),
            ("Custom agents".to_string(), None),
            ("+ Add custom agent".to_string(), Some(Toggled::False)),
        ]
    );
}

/// App belongs at the end of General when the updater is available. Without it the updater's controls have no
/// target, so the preceding test checks that App is absent. With the updater, its button opens the App section and
/// keeps focus on the button.
#[gpui::test]
fn app_is_listed_under_general_while_the_desktop_updater_runs(cx: &mut TestAppContext) {
    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    keep_updater(cx, true, &Rc::default(), &Rc::default());
    open_settings(cx);
    let listed: Vec<String> = frame(cx)
        .into_iter()
        .filter(|node| {
            node.element_id
                .as_deref()
                .is_some_and(|id| id.starts_with("settings-section-"))
        })
        .filter_map(|node| node.label.map(|label| label.to_string()))
        .collect();
    assert_eq!(
        listed.iter().map(String::as_str).collect::<Vec<_>>(),
        [
            "Sessions",
            "Appearance",
            "Terminal",
            "Voice",
            "Notifications",
            "Credentials",
            "Export & import",
            "App",
            "Hosts",
            "Checkouts",
            "Containers",
            "Recipes",
            "Tensorlake",
            "Codex",
            "Codex (Farhelm)",
            "Claude Code",
            "Claude (Farhelm)",
            "Muse Code",
            "Goose",
            "Pi",
            "OMP",
            "OpenCode",
            "Grok Build 2.x",
            "Antigravity",
            "Antigravity (Farhelm)",
            "+ Add custom agent",
        ]
    );
    click(cx, section_button(Section::App));
    assert_eq!(heading(cx).as_deref(), Some("App"));
    assert_eq!(focused_id(cx).as_deref(), Some("settings-section-app"));
}

/// A publishing updater redraws the version row in an already-open App section. The check retains focus during
/// progress, so a repeat keypress neither starts another check nor presses the automatic-updates switch. Its
/// result belongs under Version and says when it applied, since automatic checks can be off indefinitely.
#[gpui::test]
fn app_version_checks_once_and_follows_the_updaters_busy_state(cx: &mut TestAppContext) {
    use super::app::{CHECK_ID, OUTCOME_ID, VERSION_ID};
    use crate::desktop::updates::fake::readout_saying;
    use crate::update_readout::Activity;

    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let writes = Rc::default();
    let (feed, seen) = keep_updater(cx, true, &Rc::default(), &writes);
    open_settings(cx);
    click(cx, section_button(Section::App));
    assert_eq!(
        label(cx, VERSION_ID).as_deref(),
        Some(farhelm_proto::BUILD_VERSION)
    );
    assert_eq!(label(cx, CHECK_ID).as_deref(), Some("Check for updates"));
    assert_eq!(label(cx, OUTCOME_ID), None);
    click(cx, CHECK_ID);
    assert_eq!(seen.checks.get(), 1);
    reach(cx, CHECK_ID);

    // Read the last painted frame. The shared label helper would refresh it and mask a missed updater notification.
    let check_in_frame = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            window
                .driver_nodes()
                .iter()
                .find(|node| node.element_id.as_deref() == Some(CHECK_ID))
                .map(|node| (node.label.clone(), node.flags.focused, node.flags.click))
        })
    };

    for (activity, expected) in [
        (Activity::Checking, "Checking…"),
        (Activity::Installing("1.2.3".into()), "Installing…"),
    ] {
        let mut readout = readout_saying("progress");
        readout.activity = activity;
        feed.publish(Some(readout));
        settle(cx);
        assert_eq!(
            check_in_frame(cx),
            Some((Some(expected.into()), true, false))
        );
        assert_eq!(label(cx, OUTCOME_ID), None);
        keys(cx, "space");
        click(cx, CHECK_ID);
        assert_eq!(seen.checks.get(), 1, "{expected} refuses another check");
    }
    assert!(writes.borrow().is_empty());

    let mut readout = readout_saying("finished");
    readout.activity = Activity::UpToDate("1.2.3".into());
    feed.publish(Some(readout));
    settle(cx);
    assert_eq!(
        check_in_frame(cx),
        Some((Some("Check for updates".into()), true, true))
    );
    assert_eq!(
        label(cx, OUTCOME_ID).as_deref(),
        Some("Up to date at the last check (Farhelm 1.2.3).")
    );
    assert!(bounds(cx, OUTCOME_ID).top() >= bounds(cx, VERSION_ID).bottom());
    assert!(frame(cx).iter().any(|node| {
        node.element_id.as_deref() == Some(OUTCOME_ID) && node.role == Some(Role::Status)
    }));
    click(cx, CHECK_ID);
    assert_eq!(seen.checks.get(), 2);
}

/// A waiting update can outlive a failed check or restart. Keep the check failure and explain
/// how to finish the update from outside Settings. Only the sidebar describes a failed restart.
#[gpui::test]
fn app_reports_a_waiting_update_alongside_a_check_failure(cx: &mut TestAppContext) {
    use super::app::OUTCOME_ID;
    use crate::desktop::updates::fake::readout_saying;
    use crate::update_readout::Activity;

    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let (feed, _) = keep_updater(cx, false, &Rc::default(), &Rc::default());
    open_settings(cx);
    click_section(cx, Section::App);
    for activity in [
        Activity::Idle,
        Activity::UpToDate("1.2.3".into()),
        Activity::RestartFailed,
        Activity::Failed("offline.".into()),
    ] {
        let mut readout = readout_saying("Click to restart and update, or see what's new.");
        readout.update_ready = true;
        readout.activity = activity.clone();
        feed.publish(Some(readout));
        settle(cx);
        let words = label(cx, OUTCOME_ID).unwrap();
        assert!(
            words.contains("installed and waiting for a restart"),
            "{words}"
        );
        assert!(words.contains("Close Settings"), "{words}");
        assert!(words.contains("quit and reopen Farhelm"), "{words}");
        assert!(
            !words.contains("Click to restart") && !words.contains("Up to date"),
            "{words}"
        );
        assert_eq!(
            words.contains("The update check failed: offline."),
            matches!(activity, Activity::Failed(_))
        );
        assert!(!words.contains("could not restart"), "{words}");
    }
    let mut readout = readout_saying("Farhelm could not restart itself.");
    readout.activity = Activity::RestartFailed;
    feed.publish(Some(readout));
    settle(cx);
    assert_eq!(label(cx, OUTCOME_ID), None);
}

/// The warning is independent of progress and can include an advisory reason. Escaping twice
/// would obscure that reason. Reusing the hover would repeat failures and add sidebar instructions.
/// Omit the check's explanation only while the warning supplies the same cause and remedy.
#[gpui::test]
fn app_keeps_the_warning_after_the_outcome(cx: &mut TestAppContext) {
    use super::app::OUTCOME_ID;
    use crate::desktop::updates::fake::readout_saying;
    use crate::update_readout::{Activity, REINSTALL_COMMAND};

    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let (feed, _) = keep_updater(cx, true, &Rc::default(), &Rc::default());
    open_settings(cx);
    click_section(cx, Section::App);
    let mut readout = readout_saying("Click to restart and update, or see what's new.");
    readout.withdrawn = true;
    readout.warning = Some("Farhelm 1.0.0 was withdrawn: bad\u{202e}build.".into());
    let warning = "Farhelm 1.0.0 was withdrawn: bad<U+202E>build.";
    for activity in [Activity::Idle, Activity::Checking] {
        readout.activity = activity;
        feed.publish(Some(readout.clone()));
        settle(cx);
        assert_eq!(label(cx, OUTCOME_ID).as_deref(), Some(warning));
    }
    readout.activity = Activity::Idle;
    readout.update_ready = true;
    feed.publish(Some(readout.clone()));
    settle(cx);
    let words = label(cx, OUTCOME_ID).unwrap();
    assert!(
        words.contains("waiting for a restart") && words.ends_with(warning),
        "{words}"
    );
    assert!(!words.contains("Click to restart"), "{words}");

    readout.update_ready = false;
    readout.withdrawn = false;
    readout.needs_reinstall = true;
    readout.activity = Activity::Failed("bad\u{202e}signature.".into());
    readout.tooltip = "The update check failed: bad\u{202e}signature.".into();
    readout.warning = Some(format!("Reinstall with {REINSTALL_COMMAND}"));
    feed.publish(Some(readout));
    settle(cx);
    let expected = format!(
        "The update check failed: bad<U+202E>signature. Reinstall with {REINSTALL_COMMAND}"
    );
    let node = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(OUTCOME_ID))
        .unwrap();
    assert_eq!(node.role, Some(Role::Alert));
    assert_eq!(test_support::spoken(&node), Some(expected.as_str()));
    assert!(painted(cx).contains("bad<U+202E>signature"));

    for (failure, warning, ready) in [
        (
            "a previous Farhelm install didn't finish — run the installer again",
            "A previous Farhelm install didn't finish. Run the installer again.",
            true,
        ),
        (
            "the installed update (Farhelm 1.1.0) was withdrawn — reinstall manually before restarting",
            "The installed update (Farhelm 1.1.0) was withdrawn. Reinstall manually before restarting.",
            false,
        ),
    ] {
        let mut readout = readout_saying(failure);
        readout.activity = Activity::Failed(failure.into());
        readout.update_ready = ready;
        readout.needs_reinstall = ready;
        readout.withdrawn = !ready;
        readout.warning = Some(warning.into());
        readout.warning_covers_failure = true;
        feed.publish(Some(readout.clone()));
        settle(cx);
        let words = label(cx, OUTCOME_ID).unwrap();
        assert!(words.starts_with("The update check failed. "), "{words}");
        assert!(
            !words.contains(failure) && words.ends_with(warning),
            "{words}"
        );
        assert_eq!(words.contains("waiting for a restart"), ready);

        // The same warning can still be up when a different check fails.
        readout.activity = Activity::Failed("offline".into());
        readout.warning_covers_failure = false;
        feed.publish(Some(readout));
        settle(cx);
        let words = label(cx, OUTCOME_ID).unwrap();
        assert!(
            words.starts_with("The update check failed: offline. "),
            "{words}"
        );
        assert!(words.ends_with(warning), "{words}");
    }
}

/// Exercise both displays on the same feed. A check's answer should still be available
/// when the user opens Settings after the success expired or they dismissed a failure.
#[gpui::test]
fn app_keeps_results_after_sidebar_expiry_and_dismissal(cx: &mut TestAppContext) {
    use super::app::OUTCOME_ID;
    use crate::desktop::updates::{self, fake::readout_saying};
    use crate::update_readout::{Activity, view::UP_TO_DATE_FOR};

    // The small Rail fixture has no version readout. Install the updater before
    // opening MainView so the real sidebar sees the same publications as Settings.
    let (mut helm, _connection) = started(cx);
    let feed = Rc::default();
    let host = fake_host(&feed, &Rc::default(), false);
    cx.update(|cx| updates::keep(Some(host), cx));
    helm.connect(vec![
        preferences_state(&Preferences::default()),
        test_support::sessions(&[]),
    ]);
    cx.run_until_parked();
    let (_, cx) = test_support::open_view(cx, MainView::new);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    settle(cx);
    let mut readout = readout_saying("Up to date");
    readout.activity = Activity::UpToDate("1.2.3".into());
    feed.publish(Some(readout));
    settle(cx);
    assert_eq!(
        label(cx, "app-update-status").as_deref(),
        Some("Up to date")
    );
    test_support::advance(cx, UP_TO_DATE_FOR);
    assert_eq!(label(cx, "app-update-status"), None);
    click(cx, "app-settings-toggle");
    click_section(cx, Section::App);
    assert_eq!(
        label(cx, OUTCOME_ID).as_deref(),
        Some("Up to date at the last check (Farhelm 1.2.3).")
    );
    keys(cx, "escape");
    assert!(!any_open(cx));

    let mut readout = readout_saying("Check failed");
    readout.activity = Activity::Failed("offline".into());
    readout.notice_id = 1;
    feed.publish(Some(readout));
    settle(cx);
    assert!(label(cx, "app-update-failure").is_some());
    click(cx, "app-update-failure");
    assert_eq!(label(cx, "app-update-failure"), None);
    click(cx, "app-settings-toggle");
    click_section(cx, Section::App);
    assert_eq!(
        label(cx, OUTCOME_ID).as_deref(),
        Some("The update check failed: offline.")
    );
}

/// The App switch reads the helm choice and writes the running version with it. This lets re-enabling defer
/// highlights until a later upgrade, even if this build's highlights have never been downloaded. The App heading
/// includes the helm because this switch is shared alongside the installation settings.
#[gpui::test]
fn enabling_upgrade_highlights_starts_from_the_running_release(cx: &mut TestAppContext) {
    let preferences = Preferences {
        show_whats_new: Some(false),
        ..Preferences::default()
    };
    let (mut helm, cx, _gear) = open_rail(cx, &preferences);
    let host = crate::whats_new::tests::test_host(Box::new(|_, _| {
        panic!("opening Settings needs no release lookup");
    }));
    let version = host.upgrade_notes.as_ref().unwrap().running.clone();
    cx.update(|_, cx| crate::desktop::updates::keep(Some(host), cx));
    open_settings(cx);
    click(cx, section_button(Section::App));
    let id = Choice::ShowWhatsNew.id();
    assert_eq!(
        label_of(cx, "settings-page-scope").as_deref(),
        Some("This Mac and this helm")
    );
    assert_eq!(
        switch_on(cx, id),
        Some(false),
        "premise: the helm opted out"
    );
    click(cx, id);
    let (_, body) = one_command(&mut helm, Method::Put, "/api/preferences");
    assert_eq!(
        body,
        json!({"show_whats_new": true, "last_whats_new_release": version})
    );
}

/// R-0HWDW: the App switch installs updates automatically, "on by default", and R-WJQWR: it is "a setting of that
/// app installation, not a helm preference"; a refused write must not show as
/// saved, since the user would then believe updates install on their own (the old switch: "Only a saved choice is shown
/// as the choice"). Specified: over an updater whose setting is on, the section shows its Mac scope and the switch on
/// with the on help. A press writes off through the updater, sends the helm nothing and holds no preference save; the
/// switch shows off with help naming the ways to update by hand. A press the updater refuses shows the switch still
/// off, with the updater's reason under it, which a section switch keeps. The next press, saved, turns it on and takes
/// the reason away.
#[gpui::test]
fn the_app_switch_writes_the_apps_own_setting_and_shows_only_what_was_saved(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let (refuse, writes) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(Vec::new())));
    keep_updater(cx, true, &refuse, &writes);
    open_settings(cx);
    click(cx, section_button(Section::App));
    let _ = sent(&mut helm);
    assert_eq!(
        label_of(cx, "settings-page-scope").as_deref(),
        Some("This Mac")
    );
    assert_eq!(switch_on(cx, super::app::ID), Some(true));
    assert!(
        painted(cx)
            .contains("installs it in the background. Restarting Farhelm finishes the update.")
    );

    click(cx, super::app::ID);
    assert_eq!(*writes.borrow(), [false]);
    assert!(sent(&mut helm).is_empty(), "the helm was sent nothing");
    assert_eq!(
        preference_work(cx),
        None,
        "and no preference save holds its key"
    );
    assert_eq!(switch_on(cx, super::app::ID), Some(false));
    assert!(painted(cx).contains(
        "Farhelm only installs updates when you check manually or run the installer yourself."
    ));
    assert!(!drawn(cx, super::app::ERROR_ID));

    refuse.set(true);
    click(cx, super::app::ID);
    assert_eq!(
        *writes.borrow(),
        [false, true],
        "the premise: the press reached the updater"
    );
    assert_eq!(
        switch_on(cx, super::app::ID),
        Some(false),
        "a refused write shows the setting in force"
    );
    assert!(painted(cx).contains("The choice could not be saved"));
    click(cx, section_button(Section::Sessions));
    click(cx, section_button(Section::App));
    assert!(
        drawn(cx, super::app::ERROR_ID),
        "the reason survives a section switch"
    );

    refuse.set(false);
    click(cx, super::app::ID);
    assert_eq!(switch_on(cx, super::app::ID), Some(true));
    assert!(
        !drawn(cx, super::app::ERROR_ID),
        "a saved press takes the reason away"
    );
    assert!(sent(&mut helm).is_empty());
}

/// App's switch writes the app's own setting through the updater, never through the operation store, so a helm save
/// on the preference row's key must not hold it back: every other Settings control is refused while such a save is in
/// flight, and a regression that routed App through the store would refuse it too, with the busy line. Specified: with
/// Skip session confirmations' save sent and unanswered (the premise: preference work in flight), a press on App's
/// switch reaches the updater as a write of off, the switch shows off, no busy line is drawn under it, and the
/// Sessions save is still the one in flight.
#[gpui::test]
fn the_app_switch_writes_while_a_preference_save_is_unanswered(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let writes = Rc::new(RefCell::new(Vec::new()));
    keep_updater(cx, true, &Rc::default(), &writes);
    open_settings(cx);
    click(cx, Choice::SkipSessionConfirmations.id());
    let _ = one_save(&mut helm);
    assert_eq!(
        preference_work(cx),
        Some(Work::Save),
        "the premise: the Sessions save is in flight"
    );

    click(cx, section_button(Section::App));
    click(cx, super::app::ID);
    assert_eq!(*writes.borrow(), [false], "the write reached the updater");
    assert_eq!(switch_on(cx, super::app::ID), Some(false));
    assert_eq!(
        busy_line(cx, super::app::ID),
        None,
        "nothing says it was refused"
    );
    assert_eq!(
        preference_work(cx),
        Some(Work::Save),
        "the Sessions save is still out"
    );
    assert!(sent(&mut helm).is_empty());
}

/// The header's "plus this app" is true only where App is listed, since App's switch is the one setting in the
/// dialog that belongs to this app; elsewhere it would claim local settings the dialog does not have (the
/// migration's orchestrator decided on 2026-11-15 that the words follow whether App is listed). Specified: with no
/// updater the header reads "For every host on this helm" without "plus this app"; once an updater is kept and
/// Settings opens again, it reads "For every host on this helm, plus this app".
#[gpui::test]
fn the_header_says_this_device_only_where_app_is_listed(cx: &mut TestAppContext) {
    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let without = painted(cx);
    assert!(without.contains("For every host on this helm"));
    assert!(!without.contains("plus this app"));
    keys(cx, "escape");
    assert!(!any_open(cx), "the premise: Settings closed");

    keep_updater(cx, true, &Rc::default(), &Rc::default());
    open_settings(cx);
    assert!(painted(cx).contains("For every host on this helm, plus this app"));
}

/// R-JAXZF: when Settings closes, focus returns to where it was before Settings opened (R-DK175), so to the gear only
/// when the gear held focus then. The old app returned focus to the gear on every platform; the spec dropped that for
/// macOS, where a click leaves a button unfocused and focus belongs back where the user was (the terminal, say).
/// Settings still names the gear, so this pins both outcomes of the same name. Specified: under macOS's click rule,
/// with focus on the control before the gear, the gear's click leaves the gear unfocused, and Escape, the header's
/// "Close settings" and the footer's Close each close the dialog with focus back on that control. Under Linux's click
/// rule the gear's click focuses it, and each of the three closes the dialog with focus on the gear.
#[gpui::test]
fn escape_and_both_close_controls_return_focus_to_where_it_was_before_settings_opened(
    cx: &mut TestAppContext,
) {
    let (_helm, cx, gear) = open_rail(cx, &Preferences::default());
    test_support::check(cx);
    for click_focuses in [false, true] {
        cx.update(|_, cx| focus::set_click_focuses_controls(click_focuses, cx));
        for close in ["escape", "settings-close", "settings-footer-close"] {
            // Start each round with focus away from the gear, as after typing in a terminal: the control before it,
            // which Tab reaches first from nothing focused and Shift+Tab from the gear.
            let away = if focused(cx, &gear) {
                "shift-tab"
            } else if focused_id(cx).as_deref() == Some("elsewhere") {
                ""
            } else {
                "tab"
            };
            if !away.is_empty() {
                keys(cx, away);
            }
            assert_eq!(
                focused_id(cx).as_deref(),
                Some("elsewhere"),
                "{close}: the premise: focus is away from the gear"
            );
            open_settings(cx);
            if close == "escape" {
                keys(cx, "escape");
            } else {
                click(cx, close);
            }
            assert!(!any_open(cx), "{close} closed Settings");
            if click_focuses {
                assert!(
                    focused(cx, &gear),
                    "{close} returned focus to the gear, which the click focused"
                );
            } else {
                assert_eq!(
                    focused_id(cx).as_deref(),
                    Some("elsewhere"),
                    "{close} returned focus to where it was before the click, not to the gear"
                );
            }
        }
    }
}

/// Why this matters: Enter on a dialog itself presses the dialog's main action (R-JM7S7), and
/// Settings has none on purpose (`settings.rs`), since every choice in it saves on its own; a main action there would
/// toggle or save something the user never pressed. The old spec `settings.spec.ts`, "settings gap keeps focus while
/// text and container Enter keep their own behavior", pinned that container Enter changed no choice and wrote no
/// preference. Specified: with Settings open at Sessions and Skip session confirmations off, focus moved onto the
/// dialog itself, Enter leaves Settings open with the dialog itself still holding focus, the switch still off, and
/// nothing sent.
#[gpui::test]
fn enter_on_the_dialog_itself_does_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let skip = Choice::SkipSessionConfirmations.id();
    assert_eq!(switch_on(cx, skip), Some(false), "the premise: it is off");
    // Whatever opening sent is not what this test is about.
    let _ = sent(&mut helm);
    // Focus on the dialog itself, as the layer manager recovers it there when the focused control goes; a click on
    // Settings' empty space keeps focus on the control in use instead (its `keeps_focus_on_empty_click`).
    cx.update(|window, cx| {
        let dialog = layers::top_container(window, cx).expect("Settings is open");
        let mark = Mark::take(cx);
        focus::focus_in_layer(&dialog, &mark, window, cx);
    });
    settle(cx);
    assert!(
        dialog_holds_focus(cx),
        "the premise: the dialog itself has focus"
    );

    keys(cx, "enter");
    assert!(any_open(cx), "Settings stayed open");
    assert!(dialog_holds_focus(cx), "focus stayed on the dialog itself");
    assert_eq!(
        switch_on(cx, skip),
        Some(false),
        "the switch did not toggle"
    );
    let commands = sent(&mut helm);
    assert!(commands.is_empty(), "Enter sent nothing: {commands:?}");
}

/// The colors of the 2-pixel rings painted in a fresh frame over the control drawn under `id`: a focus ring is a
/// painted box with a 2-pixel border that meets the control's bounds (the switch's track has a one-pixel edge and its
/// knob none), as `components/tests/list_row.rs` finds a row's. The off switch's ring extends past the left edge
/// of its track, so the box need only intersect the control.
fn rings_at(cx: &mut VisualTestContext, id: &'static str) -> Vec<gpui::Hsla> {
    test_support::redraw(cx);
    let control = bounds(cx, id);
    let (scale, boxes) =
        cx.update(|window, _| (window.scale_factor(), test_support::painted_boxes(window)));
    let (control, width) = (control.scale(scale), px(2.).scale(scale));
    boxes
        .into_iter()
        .filter(|painted| painted.bounds.intersects(&control))
        .filter_map(|painted| painted.edges.filter(|(_, widths)| widths.top == width))
        .map(|(color, _)| color)
        .collect()
}

/// Why this matters: a keyboard user must see which switch holds focus, and on a switch that is on, an accent ring
/// would sink into the accent track; the old stylesheet drew that ring in the on-fill ink inside the track
/// (`.control-switch:checked:focus-visible`, offset -3px), and the old spec `settings.spec.ts`, "settings focus stays
/// on its painted fill and descriptions stay with their labels", checked it on a focused switch that was on. Specified:
/// with Skip session confirmations off and Name sessions on quick launch on (the helm stored no choice), Tab from the
/// first switch to the naming switch adds a 2-pixel ring over it, in the on-fill ink only; Shift+Tab back adds one over
/// the first switch, in the accent only.
#[gpui::test]
fn a_focused_switch_that_is_on_wears_its_ring_in_the_on_fill_ink(cx: &mut TestAppContext) {
    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let (skip, naming) = (
        Choice::SkipSessionConfirmations.id(),
        Choice::NameSessionsOnQuickLaunch.id(),
    );
    assert_eq!(
        (switch_on(cx, skip), switch_on(cx, naming)),
        (Some(false), Some(true)),
        "the premise: the first switch is off and the naming switch on"
    );
    let (accent, on_fill) = cx.update(|_, cx| {
        let palette = theme::palette(cx);
        (theme::color(palette.accent), theme::color(palette.on_fill))
    });
    assert_ne!(accent, on_fill, "the premise: the two inks differ");

    // Other 2-pixel borders can meet a switch's bounds whether or not it holds focus (a track's own edge, a
    // neighbour's), so each check takes what focus adds: the quads over the switch focused, less those over it
    // unfocused.
    let unfocused = rings_at(cx, naming);
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some(naming));
    let ring = added(&unfocused, rings_at(cx, naming));
    assert!(
        !ring.is_empty() && ring.iter().all(|color| *color == on_fill),
        "the naming switch's ring, in the on-fill ink: {ring:?}"
    );
    let unfocused = rings_at(cx, skip);
    keys(cx, "shift-tab");
    assert_eq!(focused_id(cx).as_deref(), Some(skip));
    let ring = added(&unfocused, rings_at(cx, skip));
    assert!(
        !ring.is_empty() && ring.iter().all(|color| *color == accent),
        "the first switch's ring, in the accent: {ring:?}"
    );
}

/// The colors in `now` beyond those in `before`, each of `before`'s matched once: what a change painted over a
/// control, apart from what was there already.
fn added(before: &[gpui::Hsla], mut now: Vec<gpui::Hsla>) -> Vec<gpui::Hsla> {
    for color in before {
        if let Some(at) = now.iter().position(|seen| seen == color) {
            now.remove(at);
        }
    }
    now
}

/// Opting out of the ordinary Delete question never authorizes either override. The switch must say when
/// the user will still see a warning, even for a session with no open tabs.
#[test]
fn skip_session_confirmations_help_names_both_delete_warnings() {
    let help = Choice::SkipSessionConfirmations.help(false);
    assert!(help.contains("still warns before deleting a stuck session"));
    assert!(help.contains("can't verify what's running or read a saved launch record"));
}

/// Skipping the Stop question can end work on the first click. The help must distinguish that
/// choice from the separate warning about freezing other work on the same host.
#[test]
fn skip_help_separates_stopping_work_from_suspending_it() {
    let help = Choice::SkipSessionConfirmations.help(false);
    assert!(
        help.contains("Stop and suspend skips warnings about busy agents, live shells, and tabs")
    );
    assert!(help.contains("still asks if work may be active or sessions will be skipped"));
}

/// Wrapped help should read as part of its own row even at the minimum window width. Check with real fonts that
/// the paragraph starts below the click target, fits horizontally and ends before the next switch.
#[test]
fn each_switchs_help_sits_under_it_nearer_than_the_next_switch() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        open_settings(cx);
        let choices = [
            (
                Choice::SkipSessionConfirmations,
                "settings-skip-session-confirmations-help",
            ),
            (
                Choice::NameSessionsOnQuickLaunch,
                "settings-name-quick-launches-help",
            ),
            (
                Choice::ColorTerminalFrames,
                "settings-color-terminal-frames-help",
            ),
        ];
        let body = bounds(cx, DIALOG_BODY);
        for (choice, paragraph) in choices {
            let control = bounds(cx, choice.id());
            let help = bounds(cx, paragraph);
            assert!(
                help.top() >= control.bottom(),
                "{choice:?} help overlaps its switch"
            );
            assert!(
                help.left() >= body.left() && help.right() <= body.right(),
                "{help:?} in {body:?}"
            );
            assert!(
                help.size.height > control.size.height,
                "{choice:?} help wraps"
            );
        }
        for ((choice, paragraph), (following, _)) in
            choices.into_iter().zip(choices.into_iter().skip(1))
        {
            let control = bounds(cx, choice.id());
            let help = bounds(cx, paragraph);
            let next = bounds(cx, following.id());
            assert!(
                help.top() - control.bottom() < next.top() - help.bottom(),
                "{choice:?} help should be nearer its switch than {following:?}"
            );
        }
    });
}

/// Copying the help is input even though it leaves focus alone. A close waiting for this save must therefore
/// leave Settings open. Exercise the switch and its painted label separately, with the blank end of the same
/// line and the explanation as negative controls.
#[test]
fn copying_switch_help_keeps_focus_and_cancels_a_waiting_close() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let choice = Choice::NameSessionsOnQuickLaunch;
        let help = "settings-name-quick-launches-help";
        let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
        open_settings(cx);
        let initial = Choice::SkipSessionConfirmations.id();
        assert_eq!(focused_id(cx).as_deref(), Some(initial));
        assert_eq!(switch_on(cx, choice.id()), Some(true));
        assert_eq!(preference_work(cx), None);
        copy_consent_help(&mut helm, cx, help, choice.help(true));
        assert_eq!(focused_id(cx).as_deref(), Some(initial));

        test_support::show_next_frame(cx);
        let control = bounds(cx, choice.id());
        let blank = gpui::point(bounds(cx, help).right() - px(8.), control.center().y);
        assert!(bounds(cx, DIALOG_BODY).contains(&blank) && blank.x > control.right());
        cx.simulate_click(blank, gpui::Modifiers::none());
        settle(cx);
        assert!(sent(&mut helm).is_empty());
        assert_eq!(focused_id(cx).as_deref(), Some(initial));

        // The inline switch starts with the 34px track. Its center as a whole would land on the label.
        let track = gpui::point(
            control.left() + crate::components::Checkbox::SWITCH_MARK_WIDTH / 2.,
            control.center().y,
        );
        assert!(control.contains(&track));
        cx.simulate_click(track, gpui::Modifiers::none());
        settle(cx);
        let (save, body) = one_save(&mut helm);
        assert_eq!(body, json!({"name_session_on_quick_launch": false}));
        assert_eq!(focused_id(cx).as_deref(), Some(choice.id()));
        keys(cx, "escape");
        assert!(any_open(cx) && !drawn(cx, "prompt"));
        assert_eq!(preference_work(cx), Some(Work::Save));
        assert_eq!(switch_on(cx, choice.id()), Some(false));
        copy_consent_help(&mut helm, cx, help, choice.help(false));
        // A real press would leave a busy alert even though the first save holds the key and prevents a write.
        assert_eq!(busy_line(cx, choice.id()), None);
        assert_eq!(focused_id(cx).as_deref(), Some(choice.id()));
        push(
            &mut helm,
            &Preferences {
                name_session_on_quick_launch: Some(false),
                ..Default::default()
            },
            cx,
        );
        helm.reply(save, 204, None);
        test_support::show_next_frame(cx);
        assert_eq!(heading(cx).as_deref(), Some("Sessions"));
        assert_eq!(preference_work(cx), None);
        let label = frame(cx)
            .into_iter()
            .flat_map(|node| node.texts)
            .find(|line| line.text.as_ref() == choice.label())
            .expect("the switch's label is painted")
            .bounds
            .center();
        assert!(bounds(cx, choice.id()).contains(&label) && label.x > control.left() + px(34.));
        cx.simulate_click(label, gpui::Modifiers::none());
        settle(cx);
        assert_eq!(
            one_save(&mut helm).1,
            json!({"name_session_on_quick_launch": true})
        );
    });
}

/// The frame must not move when the user switches sections (R-4YYYY: "The dialog keeps one height across sections,
/// capped by the window"); a section change that resized it would jump Close away from under the pointer. Specified: in
/// a window 1000 pixels tall, Settings is 760 by 780 pixels and stays exactly where it was, its header close control
/// too, when Hosts is shown; in a window 600 pixels tall it is 60 pixels shorter than the window (the frame's margins,
/// 5% of the height above and below, at least 24 pixels each).
#[gpui::test]
fn the_frame_keeps_one_size_across_sections_capped_by_the_window(cx: &mut TestAppContext) {
    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let frame_at_sessions = bounds(cx, "settings");
    let close_at_sessions = bounds(cx, "settings-close");
    assert_eq!(
        (frame_at_sessions.size.width, frame_at_sessions.size.height),
        (px(760.), px(780.))
    );
    click(cx, "settings-section-hosts");
    assert_eq!(heading(cx).as_deref(), Some("Hosts"));
    assert_eq!(
        bounds(cx, "settings"),
        frame_at_sessions,
        "the frame did not move"
    );
    assert_eq!(
        bounds(cx, "settings-close"),
        close_at_sessions,
        "nor did its close control"
    );

    cx.simulate_resize(size(px(1000.), px(600.)));
    settle(cx);
    // Capped by the window less the dialog margin above and below: 5% of the height, at least 24 pixels
    // (`max(24px, 5dvh)` in the old stylesheet), so 30 pixels each in a 600-pixel window.
    assert_eq!(bounds(cx, "settings").size.height, px(600. - 2. * 30.));
}

/// R-W4PPP: a control Tab reaches must come into view, and in a short window the
/// Sessions section is taller than the page viewport. The page itself must reveal the switch without moving the
/// heading or the section list. Specified: in a window 400 pixels tall, the last Sessions switch starts below the
/// fold. After two Tabs it has focus and lies wholly inside the viewport, with the heading and navigation unmoved.
#[gpui::test]
fn a_switch_tab_reaches_below_the_fold_scrolls_into_view(cx: &mut TestAppContext) {
    let frames = Choice::ColorTerminalFrames.id();
    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(1000.), px(400.)));
    settle(cx);
    open_settings(cx);
    let body = bounds(cx, DIALOG_BODY);
    let heading = bounds(cx, "settings-heading");
    let sessions = bounds(cx, "settings-section-sessions");
    assert!(
        bounds(cx, frames).bottom() > body.bottom(),
        "the premise: the last switch is below the fold"
    );
    keys(cx, "tab tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(frames),
        "the premise: Tab reached it"
    );
    assert!(
        shows_whole(cx, frames, DIALOG_BODY),
        "the switch {:?} is inside the body's visible part {:?}",
        bounds(cx, frames),
        bounds(cx, DIALOG_BODY)
    );
    assert_eq!(bounds(cx, "settings-heading"), heading);
    assert_eq!(bounds(cx, "settings-section-sessions"), sessions);
}

/// At the minimum window height, the sidebar needs to scroll to reach the last agent.
/// Wheel the section list and verify it exposes that row while the search field and page stay put.
#[gpui::test]
fn long_settings_navigation_scrolls_without_moving_search_or_page(cx: &mut TestAppContext) {
    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    settle(cx);
    open_settings(cx);
    let list = bounds(cx, "settings-navigation-region");
    let bottom = section_button(Section::Agent(LaunchHarness::Antigravity));
    let search = bounds(cx, "settings-search-field");
    let heading = bounds(cx, "settings-heading");
    assert!(
        bounds(cx, bottom).bottom() > list.bottom(),
        "the last row starts below the fold"
    );
    cx.simulate_event(gpui::ScrollEvent {
        position: list.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-5000.))),
        ..Default::default()
    });
    settle(cx);
    assert!(shows_whole(cx, bottom, "settings-navigation-region"));
    assert_eq!(bounds(cx, "settings-search-field"), search);
    assert_eq!(bounds(cx, "settings-heading"), heading);
}

/// Why: a navigation row cuts a name it cannot hold to an ellipsis. Two agents share the name "Antigravity" and differ
/// only in what follows it, so a column sized for shorter names would hide which of the two a row opens. Whether a name
/// fits is a matter of text layout, hence the real text system (R-VE9DD).
///
/// Spec: with every built-in agent's row scrolled into view in turn, the row paints the agent's whole name.
#[test]
fn every_built_in_agents_name_fits_the_settings_sidebar() {
    use crate::launcher::view_tests::{paints_words_whole, with_real_text_system};
    with_real_text_system(|cx| {
        let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
        open_settings(cx);
        let agents: Vec<_> = Section::all()
            .filter_map(|section| match section {
                Section::Agent(harness) => Some(harness),
                _ => None,
            })
            .collect();
        assert!(
            agents.contains(&LaunchHarness::AntigravityAcp),
            "the premise: the longest name is listed"
        );
        for harness in agents {
            let row = section_button(Section::Agent(harness));
            click_section(cx, Section::Agent(harness));
            let name = crate::harness::name(harness);
            assert!(paints_words_whole(cx, row, name), "{name:?} is cut short");
        }
    });
}

// ---- Saving the switches -------------------------------------------------------------------------------------------

/// Each switch writes one field of the shared preference row, and a sparse body naming only it keeps a stale copy of
/// another field from being written back over a change made since (an agent's, say): the helm's `put_preferences`
/// merges only the fields named. It is one request under the preference row's key, so the store shows it busy while it
/// runs. Specified: for each switch here, in its section, a click sends `PUT /api/preferences` with only its field, set
/// to the opposite of the stored value, while the preference row's key holds a save; once the helm pushes the new row and
/// answers, the switch shows the new value and the key is free. A hint's switch stores the hint's dismissal, so turning
/// it off sends `true`.
///
/// The other switches' saves are tested where they are used, so a new switch needs a row here or a test of its own:
/// - sounds: [`each_sound_switch_saves_its_own_preference_field`];
/// - Codex's trust hint and Grok's hook reminder: [`the_hint_switches_are_the_shared_dismissals_inverted`] and
///   [`grok_hook_setup_and_its_hint_are_independent_settings`];
/// - Claude's trust hint: `the_band_follows_only_the_stored_dismissal` (`session_pane/trust_band_tests.rs`);
/// - announcements: `announcement_search_reaches_the_shared_opt_out` (`settings/search/tests.rs`);
/// - upgrade highlights: [`enabling_upgrade_highlights_starts_from_the_running_release`].
#[gpui::test]
fn each_switch_saves_its_own_preference_field_under_the_preferences_key(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let mut row = Preferences::default();
    // What each switch shows before the click, then what the click sends: opposites, except for a hint.
    let table = [
        (
            Section::Sessions,
            Choice::SkipSessionConfirmations,
            "skip_session_confirmations",
            false,
            true,
        ),
        (
            Section::Sessions,
            Choice::NameSessionsOnQuickLaunch,
            "name_session_on_quick_launch",
            true,
            false,
        ),
        (
            Section::Sessions,
            Choice::ColorTerminalFrames,
            "color_terminal_frames",
            false,
            true,
        ),
        (
            Section::Hosts,
            Choice::AutoUpdateRemoteHosts,
            "auto_update_remote_hosts",
            true,
            false,
        ),
        (
            Section::Hosts,
            Choice::SkipHostSetupConfirmation,
            "skip_host_setup_confirmation",
            false,
            true,
        ),
        (
            Section::Hosts,
            Choice::SkipHostRemoveConfirmation,
            "skip_host_remove_confirmation",
            false,
            true,
        ),
        (
            Section::Agent(TrustAgent::Muse.harness()),
            Choice::ShowMuseTrustHint,
            "muse_trust_hint_dismissed",
            true,
            true,
        ),
        (
            Section::Agent(TrustAgent::Antigravity.harness()),
            Choice::ShowAntigravityTrustHint,
            "antigravity_trust_hint_dismissed",
            true,
            true,
        ),
        (
            Section::Agent(TrustAgent::Grok.harness()),
            Choice::ShowGrokTrustHint,
            "grok_trust_hint_dismissed",
            true,
            true,
        ),
        (
            Section::Agent(TrustAgent::Antigravity.harness()),
            Choice::ShowHookSetupHint(HookAgent::Antigravity),
            "antigravity_hook_hint_dismissed",
            true,
            true,
        ),
    ];
    for (section, choice, field, shown, sent_value) in table {
        click_section(cx, section);
        // An agent's page reads its own settings on its first visit, which have to be answered before the save.
        let reads = sent_reads(&mut helm);
        if !reads.is_empty() {
            answer_trust(&mut helm, &reads, false, cx);
        }
        into_view(cx, choice.id());
        assert_eq!(
            switch_on(cx, choice.id()),
            Some(shown),
            "{field}: the premise: the stored value shows"
        );
        click(cx, choice.id());
        let (id, body) = one_save(&mut helm);
        let mut only = serde_json::Map::new();
        only.insert(field.to_owned(), Value::Bool(sent_value));
        assert_eq!(body, Value::Object(only), "{field}: only its field is sent");
        assert_eq!(
            preference_work(cx),
            Some(Work::Save),
            "{field}: saved under the preferences key"
        );

        row = serde_json::from_value({
            let mut value = serde_json::to_value(&row).unwrap();
            value[field] = json!(sent_value);
            value
        })
        .unwrap();
        push(&mut helm, &row, cx);
        helm.reply(id, 204, None);
        settle(cx);
        assert_eq!(preference_work(cx), None, "{field}: the key is free again");
        assert_eq!(
            switch_on(cx, choice.id()),
            Some(!shown),
            "{field}: the switch follows the stored value"
        );
    }
}

/// A failed attempt to restore confirmations can leave destructive actions unguarded. Show the warning
/// independently of the escaped reason, even when the helm sends a direction override.
#[gpui::test]
fn restoring_confirmations_keeps_the_warning_after_the_escaped_reason(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(
        cx,
        &Preferences {
            skip_session_confirmations: Some(true),
            ..Default::default()
        },
    );
    open_settings(cx);
    let choice = Choice::SkipSessionConfirmations;
    // Each refusal restores the switch, so the next attempt exercises the same warning.
    for (reason, shown) in [
        ("disk\u{202e}full", "disk<U+202E>full."),
        ("Disk full.", "Disk full."),
        ("Try again!", "Try again!"),
        // Trailing spaces in the reply must leave a single gap before the warning.
        ("Offline?  ", "Offline?"),
    ] {
        click(cx, choice.id());
        let (id, body) = one_save(&mut helm);
        assert_eq!(body, json!({"skip_session_confirmations": false}));
        helm.reply(id, 503, Some(json!(reason)));
        settle(cx);
        assert_eq!(
            label_of(cx, &choice.error_id()),
            Some(format!(
                "Could not save: {shown} Confirmations may still be off for this helm."
            ))
        );
    }
}

/// R-GP73S: a failed save puts back the saved choice and shows an adjacent error, and R-898GY rules out an
/// optimistic copy: a switch that kept the refused value would claim a choice the helm does not hold. The old spec held
/// the reply to show the switch keeps the clicked value only while the save is pending. Specified: with naming unset
/// (on), a click sends `false` and the switch shows off while the save is in flight; the helm's refusal puts it back on,
/// with the failure line drawn below the switch; a later click that succeeds takes the line away.
#[gpui::test]
fn a_refused_save_restores_the_stored_value_and_shows_the_error_beside_the_switch(
    cx: &mut TestAppContext,
) {
    let naming = Choice::NameSessionsOnQuickLaunch.id();
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, naming);
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "name_session_on_quick_launch": false }));
    assert_eq!(
        switch_on(cx, naming),
        Some(false),
        "the pending value shows while the save is in flight"
    );

    helm.reply(id, 503, Some(json!("fixture preference save refused")));
    settle(cx);
    assert_eq!(
        switch_on(cx, naming),
        Some(true),
        "the stored value is back"
    );
    let failure = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("settings-name-quick-launches-error"))
        .map(|node| (node.role, node.label.map(|label| label.to_string())));
    assert_eq!(
        failure,
        Some((
            Some(Role::Alert),
            Some("Could not save whether to name quick-launched sessions: fixture preference save refused".to_string())
        ))
    );
    let switch = bounds(cx, "settings-name-quick-launches");
    let line = bounds(cx, "settings-name-quick-launches-error");
    assert!(
        line.top() >= switch.bottom(),
        "the failure line is below its switch"
    );

    click(cx, naming);
    let (id, _) = one_save(&mut helm);
    push(
        &mut helm,
        &Preferences {
            name_session_on_quick_launch: Some(false),
            ..Preferences::default()
        },
        cx,
    );
    helm.reply(id, 204, None);
    settle(cx);
    assert_eq!(switch_on(cx, naming), Some(false));
    assert!(
        !drawn(cx, "settings-name-quick-launches-error"),
        "the successful save took the failure line away"
    );
}

/// A choice's switch flips under the user when its save is refused or when an agent or the command line changes the
/// preference (R-A39SS), and GPUI redraws it before it delivers a Space already on its way. That Space was meant for the
/// value the user still sees, so inverting the redrawn one would turn a confirmation opt-out back on for someone turning
/// it off (R-G9KB0). Specified: Skip session confirmations shows on while its save is out; the helm refuses, and a Space
/// before the restored off is on screen sends nothing, while one after it saves `true` again. Color terminal frames,
/// stored on and changed to off elsewhere, treats Space the same way, since the guard covers every choice and not only
/// the ones that skip a confirmation.
#[gpui::test]
fn space_on_a_choice_acts_only_on_the_value_shown(cx: &mut TestAppContext) {
    let skip = Choice::SkipSessionConfirmations.id();
    let frames = Choice::ColorTerminalFrames.id();
    let row = |color_terminal_frames| Preferences {
        color_terminal_frames: Some(color_terminal_frames),
        ..Preferences::default()
    };
    let (mut helm, cx, _gear) = open_rail(cx, &row(true));
    open_settings(cx);
    reach(cx, skip);
    keys(cx, "space");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "skip_session_confirmations": true }));
    test_support::show_next_frame(cx);
    assert_eq!(switch_on(cx, skip), Some(true), "pending, on screen");
    helm.reply(id, 503, Some(json!("fixture preference save refused")));
    settle(cx);
    assert_eq!(switch_on(cx, skip), Some(false), "restored, not on screen");
    assert_unshown_space_is_dropped(&mut helm, cx, skip);
    keys(cx, "space");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "skip_session_confirmations": true }));
    helm.reply(id, 503, Some(json!("fixture preference save refused")));
    settle(cx);

    reach(cx, frames);
    test_support::show_next_frame(cx);
    assert_eq!(switch_on(cx, frames), Some(true), "the premise: stored on");
    push(&mut helm, &row(false), cx);
    assert_eq!(switch_on(cx, frames), Some(false), "changed elsewhere");
    assert_unshown_space_is_dropped(&mut helm, cx, frames);
    keys(cx, "space");
    let (_, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "color_terminal_frames": true }));
}

/// How the user presses a switch once a held click on it was ignored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FreshPress {
    Click,
    Space,
    /// A press and release with no pointer move, right after keyboard input: how GPUI delivers a screen reader's
    /// press.
    ScreenReader,
}

/// Why this matters: a click runs when the button comes up, so a switch that goes back by itself while the button is
/// down used to be flipped again by the release, saving what the user was turning off (R-2743Q). The guard must refuse
/// that one click only. A fresh press that did nothing would make the switch look broken. That includes a screen
/// reader's press, which GPUI hit tests at the control's center.
///
/// Specified, for Skip session confirmations shown on while its save is out: with the button held on it, the helm
/// refuses the save, the restored off is on screen, and letting go saves nothing. Then a click, a Space and a screen
/// reader's press each save `true`, the opposite of what is shown.
#[gpui::test]
fn a_click_held_while_a_choice_changes_saves_nothing(cx: &mut TestAppContext) {
    let skip = Choice::SkipSessionConfirmations.id();
    let refused = || Some(json!("fixture preference save refused"));
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, skip);
    let (mut id, _) = one_save(&mut helm);
    for fresh in [
        FreshPress::Click,
        FreshPress::Space,
        FreshPress::ScreenReader,
    ] {
        test_support::show_next_frame(cx);
        assert_eq!(switch_on(cx, skip), Some(true), "pending, on screen");
        let at = test_support::center(cx, skip);
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        helm.reply(id, 503, refused());
        test_support::show_next_frame(cx);
        assert_eq!(switch_on(cx, skip), Some(false), "restored, on screen");
        assert_eq!(preference_work(cx), None, "the premise: no save is out");
        assert!(
            bounds(cx, skip).contains(&at),
            "the premise: the switch is still under the pointer"
        );
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        settle(cx);
        assert_eq!(sent(&mut helm), [], "{fresh:?}: the held click saved");

        match fresh {
            FreshPress::Click => click(cx, skip),
            FreshPress::Space => {
                reach(cx, skip);
                keys(cx, "space");
            }
            FreshPress::ScreenReader => {
                keys(cx, "tab");
                cx.simulate_accessibility_activation();
                test_support::show_next_frame(cx);
                cx.simulate_accessibility_press(Choice::SkipSessionConfirmations.label());
                settle(cx);
            }
        }
        let (next, body) = one_save(&mut helm);
        assert_eq!(
            body,
            json!({ "skip_session_confirmations": true }),
            "{fresh:?}: the opposite of what is shown"
        );
        id = next;
    }
}

/// The switches must show the same defaults before and after the helm sends an empty row. Naming and automatic remote
/// updates start on and respect a saved opt-out. Confirmation skips and frame coloring require an explicit opt-in.
/// Each hint uses the inverse of its own saved dismissal and no other's, and the sound rules test the sound defaults.
#[test]
fn name_sessions_on_quick_launch_reads_as_on_when_the_helm_stored_no_choice() {
    let empty = Preferences::default();
    let naming = Choice::NameSessionsOnQuickLaunch;
    let updates = Choice::AutoUpdateRemoteHosts;
    let off = Preferences {
        name_session_on_quick_launch: Some(false),
        auto_update_remote_hosts: Some(false),
        ..Preferences::default()
    };
    for choice in [naming, updates] {
        assert!(choice.stored(None), "{choice:?} with no row");
        assert!(choice.stored(Some(&empty)), "{choice:?} with an empty row");
        assert!(
            !choice.stored(Some(&off)),
            "{choice:?} with an explicit false"
        );
    }
    let all_on: Preferences = serde_json::from_value(json!({
        "allow_claude_direct": true,
        "skip_session_confirmations": true,
        "color_terminal_frames": true,
        "skip_host_setup_confirmation": true,
        "skip_host_remove_confirmation": true,
    }))
    .unwrap();
    let hints = [
        Choice::ShowClaudeTrustHint,
        Choice::ShowCodexTrustHint,
        Choice::ShowMuseTrustHint,
        Choice::ShowAntigravityTrustHint,
        Choice::ShowGrokTrustHint,
        Choice::ShowHookSetupHint(HookAgent::Grok),
        Choice::ShowHookSetupHint(HookAgent::Antigravity),
    ];
    for &choice in Choice::ALL.iter().filter(|&&choice| {
        choice != naming
            && choice != updates
            && choice != Choice::ShowWhatsNew
            && choice != Choice::CheckAnnouncements
            && !hints.contains(&choice)
            && !SOUNDS.contains(&choice)
    }) {
        assert!(
            !choice.stored(None) && !choice.stored(Some(&empty)),
            "{choice:?} reads unset as off"
        );
        assert!(choice.stored(Some(&all_on)), "{choice:?} reads true as on");
    }
    let opted_out = Preferences {
        show_whats_new: Some(false),
        check_announcements: Some(false),
        ..Preferences::default()
    };
    assert!(Choice::ShowWhatsNew.stored(None) && Choice::ShowWhatsNew.stored(Some(&empty)));
    assert!(!Choice::ShowWhatsNew.stored(Some(&opted_out)));
    assert!(
        Choice::CheckAnnouncements.stored(None) && Choice::CheckAnnouncements.stored(Some(&empty))
    );
    assert!(!Choice::CheckAnnouncements.stored(Some(&opted_out)));
    // A hint's switch is its own dismissal inverted: "Unset and false both allow the hint". One dismissal is stored at a
    // time, since a switch reading another hint's would otherwise look right.
    let dismissals = [
        "claude_trust_hint_dismissed",
        "codex_trust_hint_dismissed",
        "muse_trust_hint_dismissed",
        "antigravity_trust_hint_dismissed",
        "grok_trust_hint_dismissed",
        "grok_hook_hint_dismissed",
        "antigravity_hook_hint_dismissed",
    ];
    // Zipping stops at the shorter list, so a hint added to one alone would go unchecked.
    assert_eq!(hints.len(), dismissals.len());
    for (hint, field) in hints.into_iter().zip(dismissals) {
        let dismissed = |value: bool| -> Preferences {
            serde_json::from_value(json!({ field: value })).unwrap()
        };
        assert!(
            hint.stored(None) && hint.stored(Some(&empty)),
            "{hint:?} shows the hint unset"
        );
        assert!(
            hint.stored(Some(&dismissed(false))),
            "{hint:?} shows the hint for an explicit false"
        );
        for shown in hints {
            assert_eq!(
                shown.stored(Some(&dismissed(true))),
                shown != hint,
                "{shown:?} with only {field}"
            );
        }
    }
}

// ---- Notifications: Sounds ----------------------------------------------------------------------------------------

/// The status sound switches, in the order the Sounds sub-heading draws them.
const SOUNDS: [Choice; 4] = [
    Choice::SoundWaiting,
    Choice::SoundApproval,
    Choice::SoundTurnFinished,
    Choice::SoundSshSignIn,
];

/// The waiting sound has a short tooltip for search. The paragraph under the switch must still explain
/// the limits of automatic detection and blocked reports even with ntfy off.
#[gpui::test]
fn the_waiting_sound_shows_detection_limits_and_blocked_reports(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(&mut helm, cx, ntfy("https://ntfy.sh", "", "default", false));
    let id = "settings-sound-waiting-help";
    into_view(cx, id);
    let help = label(cx, id).expect("the bell's description is readable");
    assert_eq!(help, ntfy::waiting_sound_help());
    assert!(help.starts_with(Choice::SoundWaiting.tooltip()));
    assert!(help.contains("In Antigravity, only folder-trust prompts."));
    assert!(help.contains("when any agent reports that it's blocked"));
    assert!(!help.contains("Agent is blocked"));
}

/// A missed Play click used to change which sounds the user heard from then on. Each button plays its own sound
/// once. Neither the space around it nor selecting the explanation should preview or save a sound.
#[gpui::test]
fn previewing_a_setting_plays_only_the_chosen_sound(cx: &mut TestAppContext) {
    use crate::sounds::{self, Sound};

    struct Played(Rc<RefCell<Vec<Sound>>>);
    impl sounds::Player for Played {
        fn play(&self, sound: Sound, _: &'static [u8]) {
            self.0.borrow_mut().push(sound);
        }
    }

    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(&mut helm, cx, ntfy("https://ntfy.sh", "", "default", false));
    let played = Rc::new(RefCell::new(Vec::new()));
    cx.update(|_, cx| sounds::install_player(Rc::new(Played(played.clone())), cx));
    let previews = [
        ("settings-sound-waiting-preview", Sound::Waiting),
        ("settings-sound-approval-preview", Sound::Approval),
        ("settings-sound-turn-finished-preview", Sound::TurnFinished),
        ("settings-sound-ssh-sign-in-preview", Sound::SshSignIn),
    ];
    for (choice, (preview, expected)) in SOUNDS.into_iter().zip(previews) {
        into_view(cx, preview);
        let before = Some(expected != Sound::TurnFinished);
        assert_eq!(switch_on(cx, choice.id()), before);
        click(cx, preview);
        assert_eq!(played.take(), [expected]);
        assert_eq!(switch_on(cx, choice.id()), before);
        assert!(sent(&mut helm).is_empty());
    }

    let choice = Choice::SoundTurnFinished;
    let toggle = choice.id();
    let preview = "settings-sound-turn-finished-preview";
    let help = "settings-sound-turn-finished-help";
    into_view(cx, help);
    test_support::show_next_frame(cx);
    let (control, play) = (bounds(cx, toggle), bounds(cx, preview));
    let body = bounds(cx, DIALOG_BODY);
    assert!(
        control.right() < play.left()
            && play.top() < control.center().y
            && control.center().y < play.bottom()
    );
    for at in [
        gpui::point(play.center().x, play.top() - px(2.)),
        gpui::point((control.right() + play.left()) / 2., play.center().y),
        gpui::point(play.right() + px(2.), play.center().y),
    ] {
        assert!(body.contains(&at) && !control.contains(&at) && !play.contains(&at));
        cx.simulate_click(at, gpui::Modifiers::none());
        settle(cx);
        assert!(sent(&mut helm).is_empty(), "missed Play at {at:?}");
    }
    copy_consent_help(&mut helm, cx, help, choice.help(false));
    assert_eq!(switch_on(cx, toggle), Some(false));
    assert!(played.take().is_empty());
}

/// The Sounds sub-heading is how the user turns each status sound on or off, and each switch must write only its own
/// field of the shared row, so a stale copy of another choice is never written back (the helm's `put_preferences`).
/// Ported from the old spec's settings half (`sounds.spec.ts`, "status sounds follow the current view"): the switches'
/// names and defaults; a choice surviving a reopen is the helm's row here, not the device's storage. The defaults come
/// from the same reading of unset fields the sounds' owner uses (`sounds::rules`'s
/// `the_preference_row_reads_unset_fields_as_the_defaults`). Specified: Notifications shows the heading "Sounds" above
/// ntfy alerts and the four switches by name, SSH sign-in, waiting and approval on and turn finished off by default. A
/// click on each sends `PUT /api/preferences` with only its field, set to the opposite of what it showed, under the
/// preference row's key. After settlement the switch follows a later stored value that differs from the saved draft.
#[gpui::test]
fn each_sound_switch_saves_its_own_preference_field(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    // The ntfy form below the switches reads its settings when the section first shows; answered here, so the switches'
    // saves are answered in the order the fake helm requires.
    show_ntfy(&mut helm, cx, ntfy("https://ntfy.sh", "", "default", false));
    let drawn_at = |cx: &mut VisualTestContext, id: &str| {
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .map(|node| node.bounds)
    };
    let heading = drawn_at(cx, "settings-sounds-heading").expect("Sounds is drawn");
    let form = drawn_at(cx, "ntfy-heading").expect("ntfy alerts is drawn");
    assert!(
        heading.bottom() <= form.top(),
        "Sounds is above ntfy alerts"
    );
    let names: Vec<Option<String>> = SOUNDS.iter().map(|choice| label(cx, choice.id())).collect();
    assert_eq!(
        names,
        [
            Some("Session waiting".to_string()),
            Some("Approval request".to_string()),
            Some("Turn finished".to_string()),
            Some("SSH sign-in".to_string())
        ]
    );

    let mut row = Preferences::default();
    let fields = [
        "sound_waiting",
        "sound_approval",
        "sound_turn_finished",
        "sound_ssh_sign_in",
    ];
    for ((choice, field), shown) in SOUNDS
        .into_iter()
        .zip(fields)
        .zip([true, true, false, true])
    {
        assert_eq!(
            switch_on(cx, choice.id()),
            Some(shown),
            "{field}: the default shows"
        );
        click(cx, choice.id());
        let (id, body) = one_save(&mut helm);
        assert_eq!(
            body,
            json!({ field: !shown }),
            "{field}: only its field is sent"
        );
        assert_eq!(
            preference_work(cx),
            Some(Work::Save),
            "{field}: saved under the preferences key"
        );
        row = serde_json::from_value({
            let mut value = serde_json::to_value(&row).unwrap();
            value[field] = json!(!shown);
            value
        })
        .unwrap();
        push(&mut helm, &row, cx);
        helm.reply(id, 204, None);
        settle(cx);
        assert_eq!(
            switch_on(cx, choice.id()),
            Some(!shown),
            "{field}: the stored value shows"
        );
        let mut stored = serde_json::to_value(&row).unwrap();
        stored[field] = json!(shown);
        row = serde_json::from_value(stored).unwrap();
        push(&mut helm, &row, cx);
        assert_eq!(
            switch_on(cx, choice.id()),
            Some(shown),
            "{field}: follows a later push"
        );
    }
}

// ---- Sections keep their state; closing does not stop a save -------------------------------------------------------

/// R-EV4ZQ: Settings "keeps unsaved fields, outcome lines and pending saves across section switches". A section rebuilt
/// on each switch would drop a pending save's value and a failure line the user has not read yet. It also pins the rule
/// this port has for a click while another preference save is in flight (the module docs): the operation store refuses
/// it, so it sends nothing and changes no switch. Specified: a naming save in flight, Sessions left for Hosts and shown
/// again still shows the pending value; a click on the on-by-default Hosts switch sends nothing and leaves it on; the
/// naming save refused while Hosts is shown, Sessions shows the stored value with the failure line.
#[gpui::test]
fn switching_sections_keeps_a_pending_save_and_a_failure_line(cx: &mut TestAppContext) {
    let naming = Choice::NameSessionsOnQuickLaunch.id();
    let updates = Choice::AutoUpdateRemoteHosts.id();
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, naming);
    let (id, _) = one_save(&mut helm);

    click(cx, "settings-section-hosts");
    assert!(
        switch_on(cx, naming).is_none(),
        "the premise: Sessions is hidden"
    );
    click(cx, "settings-section-sessions");
    assert_eq!(
        switch_on(cx, naming),
        Some(false),
        "the pending value is still shown"
    );

    click(cx, "settings-section-hosts");
    assert_eq!(
        switch_on(cx, updates),
        Some(true),
        "the premise: updates default on"
    );
    click(cx, updates);
    assert_eq!(
        sent(&mut helm),
        [],
        "a second preference save is refused while one is in flight"
    );
    assert_eq!(
        switch_on(cx, updates),
        Some(true),
        "and the switch it came from shows the stored value"
    );

    helm.reply(id, 503, Some(json!("fixture preference save refused")));
    settle(cx);
    click(cx, "settings-section-sessions");
    assert_eq!(switch_on(cx, naming), Some(true));
    assert!(
        drawn(cx, "settings-name-quick-launches-error"),
        "the failure line is still there"
    );
}

/// R-V4FJX and R-32JTB: the helm is a presumed low-latency remote, and waiting for its round trip before Settings
/// closes is accepted. A switch that saves at once has no draft for the close question to name, so without the wait a
/// close would drop the switch's refusal unseen. Specified: Escape while a switch's save is out leaves Settings open,
/// with the save still on the preference row's key; the helm's push and reply settle it, and Settings then closes on
/// its own, with nothing unsaved and no question; Settings opened again shows the saved value.
#[gpui::test]
fn escape_waits_for_a_switch_save_then_closes(cx: &mut TestAppContext) {
    let frames = Choice::ColorTerminalFrames.id();
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, frames);
    let (id, _) = one_save(&mut helm);
    keys(cx, "escape");
    assert!(any_open(cx), "Escape waits for the save");
    assert!(!drawn(cx, "prompt"), "and asks nothing");
    assert_eq!(
        preference_work(cx),
        Some(Work::Save),
        "the save is still in flight"
    );

    push(
        &mut helm,
        &Preferences {
            color_terminal_frames: Some(true),
            ..Preferences::default()
        },
        cx,
    );
    helm.reply(id, 204, None);
    settle(cx);
    assert_eq!(preference_work(cx), None, "the reply settled it");
    assert!(!any_open(cx), "and the waiting close went on");
    open_settings(cx);
    assert_eq!(switch_on(cx, frames), Some(true));
}

// ---- Following the helm ---------------------------------------------------------------------------------------------

/// R-A39SS: a change to these preferences, "by an agent or the command line included, reaches the open window as it
/// happens", and the help now promises such a change shows right away; and R-Y3802: "Each switch explains the current
/// behavior". The dialog draws the row from the store rather than a copy, and a copy would only be caught by a push that
/// comes with no save of the dialog's own, since a settling save redraws the dialog anyway. Specified: with Settings open
/// at Hosts and both host switches off, their help says Farhelm asks; the helm pushing a row that skips both
/// confirmations, with nothing sent, turns both switches on and their help to the without-asking wording. Pushing
/// them off again brings the asking wording back. For setup, check both changes in what a screen reader gets
/// and in what a user can select and copy. Either could retain the old advice even when the paint is current.
#[gpui::test]
fn an_open_dialog_follows_a_change_made_elsewhere_with_its_help(cx: &mut TestAppContext) {
    let setup = Choice::SkipHostSetupConfirmation.id();
    let remove = Choice::SkipHostRemoveConfirmation.id();
    let asks = [
        "Farhelm shows what setup will change on a new host and asks before doing it.",
        "Farhelm asks before removing a host from your list. Its sessions keep running.",
    ];
    let skips = [
        "Farhelm sets up a new host as soon as it has checked it, without asking.",
        "Farhelm removes a host from your list immediately without asking. Its sessions keep running.",
    ];
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, "settings-section-hosts");
    assert_eq!(
        (switch_on(cx, setup), switch_on(cx, remove)),
        (Some(false), Some(false)),
        "the premise: both off"
    );
    let text = painted(cx);
    assert!(
        asks.iter().all(|help| text.contains(help)),
        "the premise: the help says Farhelm asks: {text}"
    );

    let skipping = Preferences {
        skip_host_setup_confirmation: Some(true),
        skip_host_remove_confirmation: Some(true),
        ..Preferences::default()
    };
    push(&mut helm, &skipping, cx);
    assert_eq!(
        (switch_on(cx, setup), switch_on(cx, remove)),
        (Some(true), Some(true)),
        "both followed the push"
    );
    let text = painted(cx);
    assert!(
        skips.iter().all(|help| text.contains(help)),
        "the help follows the value: {text}"
    );
    let choice = Choice::SkipHostSetupConfirmation;
    let updates = Choice::AutoUpdateRemoteHosts;
    assert_eq!(
        switch_description(cx, updates.label()).unwrap(),
        format!(
            "{} Sessions keep running during updates.",
            updates.help(true)
        )
    );
    assert_eq!(
        super::switch_description(cx, choice.label()).as_deref(),
        Some(skips[0])
    );
    copy_consent_help(&mut helm, cx, "settings-skip-host-setup-help", skips[0]);
    assert!(
        !asks.iter().any(|help| text.contains(help)),
        "and no longer says Farhelm asks: {text}"
    );
    assert_eq!(sent(&mut helm), [], "the dialog sent nothing of its own");

    push(&mut helm, &Preferences::default(), cx);
    assert_eq!(
        (switch_on(cx, setup), switch_on(cx, remove)),
        (Some(false), Some(false))
    );
    let text = painted(cx);
    assert!(
        asks.iter().all(|help| text.contains(help)),
        "the asking wording is back: {text}"
    );
    assert_eq!(
        super::switch_description(cx, choice.label()).as_deref(),
        Some(asks[0])
    );
    copy_consent_help(&mut helm, cx, "settings-skip-host-setup-help", asks[0]);
}

// ---- Terminal ------------------------------------------------------------------------------------------------------

/// The terminal link option that shows as chosen, by its element id, or `None` when none does or the section is not
/// drawn.
pub(super) fn link_chosen(cx: &mut VisualTestContext) -> Option<&'static str> {
    let nodes = frame(cx);
    [INTERCEPT, BOTH, PROGRAM].into_iter().find(|&id| {
        nodes.iter().any(|node| {
            node.element_id.as_deref() == Some(id) && node.toggled == Some(Toggled::True)
        })
    })
}

/// The three link options' element ids: the group's id and each option's label (`RadioGroup::new`), spelled out
/// because the harness finds elements by `'static` ids.
const INTERCEPT: &str = "settings-terminal-links-Open in Farhelm only";
pub(super) const BOTH: &str = "settings-terminal-links-Open in Farhelm and pass click to program";
pub(super) const PROGRAM: &str = "settings-terminal-links-Pass click to program only";

/// The preference row storing `word` as its terminal link choice.
fn link_row(word: &str) -> Preferences {
    Preferences {
        terminal_link_click: Some(word.to_owned()),
        ..Preferences::default()
    }
}

/// R-VSRPH: Terminal chooses between three link behaviors, and "The two choices that pass the click on explain the risk
/// of a second browser tab and that a program without mouse reporting cannot act on a click". Assistive technology and
/// the test bridge find the choice by the group's name and role, as the old browser test did ("terminal link segments
/// keep native keys and descriptions"). Specified: Terminal shows a radio group named "Terminal web links" whose three
/// options are radio buttons in the old order, Intercept chosen when the helm stores none, and each risk sentence on
/// screen; below the group, the switch "Allow tunnels from remote sessions" (a switch, off while the helm stores no
/// consent) with its old help under it; below the switch, the file-types field (`super::file_types_tests` has its
/// own). Decided for the Mac, the one platform that draws the switch.
#[gpui::test]
fn the_terminal_section_offers_the_link_choices_with_their_risks(cx: &mut TestAppContext) {
    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    on_the_mac(cx);
    click(cx, "settings-section-terminal");
    assert_eq!(heading(cx).as_deref(), Some("Terminal"));
    let nodes = frame(cx);
    let role_and_name = |id: &str| {
        nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .map(|node| {
                (
                    node.role,
                    node.label.as_ref().map(|label| label.to_string()),
                )
            })
    };
    assert_eq!(
        role_and_name(super::terminal::ID),
        Some((
            Some(Role::RadioGroup),
            Some("Terminal web links".to_string())
        ))
    );
    for option in [INTERCEPT, BOTH, PROGRAM] {
        assert_eq!(
            role_and_name(option).and_then(|(role, _)| role),
            Some(Role::RadioButton),
            "{option} is a radio button"
        );
    }
    assert_eq!(link_chosen(cx), Some(INTERCEPT), "unset reads as Intercept");
    let (intercept, both, program) = (bounds(cx, INTERCEPT), bounds(cx, BOTH), bounds(cx, PROGRAM));
    assert!(
        intercept.bottom() <= both.top() && both.bottom() <= program.top(),
        "the choices are stacked in the old order"
    );
    let text = painted(cx);
    for risk in [
        "A program that opens links itself may open a second tab.",
        "clicking a link does nothing if the program doesn't use mouse reporting.",
    ] {
        assert!(text.contains(risk), "the risk is explained: {risk}: {text}");
    }
    assert_eq!(
        role_and_name(super::terminal::TUNNEL_ID),
        Some((
            Some(Role::Switch),
            Some("Allow tunnels from remote sessions".to_string())
        ))
    );
    assert_eq!(
        switch_on(cx, super::terminal::TUNNEL_ID),
        Some(false),
        "unset reads as off"
    );
    assert!(
        bounds(cx, super::terminal::TUNNEL_ID).top() >= program.bottom(),
        "the switch is below the link choices"
    );
    assert!(
        text.contains(
            "Open localhost links from remote sessions through this Mac. Turning this off closes all open tunnels, \
             and Farhelm will ask again next time."
        ),
        "the switch's help is on screen: {text}"
    );
    assert!(
        bounds(cx, super::file_types::ID).top() >= bounds(cx, super::terminal::TUNNEL_ID).bottom(),
        "the file-types field is below the switch"
    );
}

/// Read the closed picker's value independently of its menu. A custom duration has no corresponding preset.
pub(super) fn idle_value(cx: &mut VisualTestContext) -> String {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(super::choices::IDLE_ID))
        .and_then(|node| node.value)
        .expect("the idle picker shows a duration or Off")
        .to_string()
}

/// The picker names the affected provider. Screen readers must get both warnings without the short tooltip.
/// A running command in an extra tab can pause, and suspension still incurs storage charges.
/// Turning off the idle timer must leave other preferences intact. The pending write blocks configuration
/// replacement and holds a close until the helm acknowledges it.
#[gpui::test]
fn idle_auto_suspend_saves_only_minutes_and_blocks_import_and_close(cx: &mut TestAppContext) {
    use super::{choices::IDLE_ID, transfer};
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click_section(cx, Section::Hosts);
    into_view(cx, IDLE_ID);
    assert_eq!(idle_value(cx), "30 minutes");
    assert_eq!(
        label(cx, IDLE_ID).as_deref(),
        Some("Auto-suspend idle Tensorlake sandboxes")
    );
    let help = label(cx, "settings-idle-help").expect("the full note is accessible");
    assert!(help.contains("saves immediately"));
    assert!(help.contains("Typing in any terminal on the sandbox resets the timer"));
    assert!(help.contains("Commands in extra shell tabs don't keep the sandbox awake"));
    assert!(help.contains("Even a quiet foreground command pauses until you resume the sandbox"));
    assert!(help.contains("Snapshot storage still bills while suspended"));
    click(cx, IDLE_ID);
    let labels: Vec<_> = frame(cx)
        .into_iter()
        .filter(|node| node.role == Some(Role::MenuListOption))
        .filter_map(|node| node.label.map(|label| label.to_string()))
        .collect();
    assert_eq!(
        labels,
        [
            "Off",
            "15 minutes",
            "30 minutes",
            "1 hour",
            "2 hours",
            "4 hours"
        ]
    );
    click(cx, "settings-idle-auto-suspend-option-0");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({"idle_auto_suspend_minutes": 0}));
    assert_eq!(preference_work(cx), Some(Work::Save));
    assert_eq!(idle_value(cx), "Off");
    click_section(cx, Section::Transfer);
    into_view(cx, transfer::IMPORT_ID);
    click(cx, transfer::IMPORT_ID);
    settle(cx);
    assert!(
        label(cx, transfer::IMPORT_OUTCOME_ID)
            .unwrap()
            .contains("another action in Settings is still running")
    );
    keys(cx, "escape");
    assert!(any_open(cx));
    push(
        &mut helm,
        &Preferences {
            idle_auto_suspend_minutes: Some(0),
            ..Default::default()
        },
        cx,
    );
    helm.reply(id, 204, None);
    settle(cx);
    assert!(!any_open(cx));
}

/// A refused preset must restore the exact duration set elsewhere. When the refusal interrupts a close on
/// another page, the user needs to see both the restored value and the reason Settings stayed open.
#[gpui::test]
fn idle_auto_suspend_refusal_reveals_the_restored_custom_duration(cx: &mut TestAppContext) {
    use super::choices::IDLE_ID;
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    settle(cx);
    open_settings(cx);
    click_section(cx, Section::Hosts);
    assert!(
        !shows_whole(cx, IDLE_ID, DIALOG_BODY),
        "the picker starts below the fold"
    );
    into_view(cx, IDLE_ID);
    push(
        &mut helm,
        &Preferences {
            idle_auto_suspend_minutes: Some(47),
            ..Default::default()
        },
        cx,
    );
    assert_eq!(idle_value(cx), "47 minutes");
    click(cx, IDLE_ID);
    click(cx, "settings-idle-auto-suspend-option-120");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({"idle_auto_suspend_minutes": 120}));
    assert_eq!(idle_value(cx), "2 hours");
    click_section(cx, Section::Sessions);
    keys(cx, "escape");
    assert!(any_open(cx));
    helm.reply(id, 503, Some(json!("fixture preference save refused")));
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Hosts"));
    assert_eq!(idle_value(cx), "47 minutes");
    assert!(shows_whole(cx, IDLE_ID, DIALOG_BODY));
    assert!(shows_whole(cx, "settings-idle-error", DIALOG_BODY));
    assert_eq!(
        label(cx, "settings-idle-error").as_deref(),
        Some("Could not save the auto-suspend setting: fixture preference save refused")
    );
    assert!(sent(&mut helm).is_empty());
}

/// The link choice is one field of the shared row, so a stale copy of another field is never written back, and the
/// terminals follow only what the helm stores. Specified: a click on "Pass the click on only" sends
/// `PUT /api/preferences` with only `{"terminal_link_click": "program"}` under the preference row's key and shows that
/// choice while the save is in flight; once the helm pushes the row and answers, it shows from the store and the key is
/// free; a push of `both` from elsewhere, with nothing sent, then shows the middle choice.
#[gpui::test]
fn a_link_choice_saves_only_its_preference_field_and_follows_the_helm(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, "settings-section-terminal");
    click(cx, PROGRAM);
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "terminal_link_click": "program" }));
    assert_eq!(preference_work(cx), Some(Work::Save));
    assert_eq!(link_chosen(cx), Some(PROGRAM), "the pending value shows");

    push(&mut helm, &link_row("program"), cx);
    helm.reply(id, 204, None);
    settle(cx);
    assert_eq!(preference_work(cx), None, "the key is free again");
    assert_eq!(link_chosen(cx), Some(PROGRAM), "the stored value shows");

    push(&mut helm, &link_row("both"), cx);
    assert_eq!(link_chosen(cx), Some(BOTH), "a change made elsewhere shows");
    assert_eq!(sent(&mut helm), [], "the dialog sent nothing of its own");
}

/// R-GP73S lists link clicks among the choices that "put back the saved choice and show an adjacent error when their
/// newest save fails", and with no optimistic copy a refused choice never reached a terminal. Specified: a click on
/// "Open in Farhelm and also pass the click on" shows it while the save is in flight; the helm's refusal brings the
/// stored Intercept back with the old failure line, an alert, below the choices.
#[gpui::test]
fn a_refused_link_choice_shows_the_stored_choice_and_a_failure_line(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, "settings-section-terminal");
    click(cx, BOTH);
    let (id, _) = one_save(&mut helm);
    assert_eq!(
        link_chosen(cx),
        Some(BOTH),
        "the premise: the pending value shows"
    );

    helm.reply(id, 503, Some(json!("fixture preference save refused")));
    settle(cx);
    assert_eq!(link_chosen(cx), Some(INTERCEPT), "the stored value is back");
    let failure = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(super::terminal::ERROR_ID))
        .map(|node| (node.role, node.label.map(|label| label.to_string())));
    assert_eq!(
        failure,
        Some((
            Some(Role::Alert),
            Some(
                "Could not save the terminal link setting: fixture preference save refused"
                    .to_string()
            )
        ))
    );
    assert!(
        bounds(cx, super::terminal::ERROR_ID).top() >= bounds(cx, super::terminal::ID).bottom(),
        "the failure line is below the choices"
    );
}

/// The helm validates `intercept`, `both` and `program`; anything else must read as the default rather than as no
/// choice, as the old app's upgrade default did. Specified: no row, an unset field and an unknown word read as
/// Intercept; `both` and `program` read as themselves.
#[test]
fn an_unset_or_unknown_link_choice_reads_as_intercept() {
    use super::terminal::{LinkClick, stored};
    assert_eq!(stored(None), LinkClick::Intercept);
    assert_eq!(stored(Some(&Preferences::default())), LinkClick::Intercept);
    assert_eq!(stored(Some(&link_row("hover"))), LinkClick::Intercept);
    assert_eq!(stored(Some(&link_row("both"))), LinkClick::Both);
    assert_eq!(stored(Some(&link_row("program"))), LinkClick::Program);
}

// ---- Tunnel consent ------------------------------------------------------------------------------------------------

/// The tunnel switch's element id, short for the tests below.
const TUNNELS: &str = super::terminal::TUNNEL_ID;

/// The preference row storing `consent` as the tunnel consent.
fn consent_row(consent: bool) -> Preferences {
    Preferences {
        tunnel_consent: Some(consent),
        ..Preferences::default()
    }
}

/// Whether the tunnel warning is up: its Allow is drawn (Settings itself is an open layer too, so `any_open` cannot
/// tell).
fn warning_up(cx: &mut VisualTestContext) -> bool {
    drawn(cx, "prompt-confirm")
}

/// The tunnel switch's failure line, by its role and accessible name, if drawn.
fn tunnel_failure(cx: &mut VisualTestContext) -> Option<(Option<Role>, Option<String>)> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(super::terminal::TUNNEL_ERROR_ID))
        .map(|node| (node.role, node.label.map(|label| label.to_string())))
}

/// Decide the open Settings dialog's tunnel switch for `platform` whatever machine runs the test, through the dialog's
/// test-only setter (the production path reads the same field, set from this build's platform). Takes effect at the next
/// draw.
fn decide_tunnels_for(cx: &mut VisualTestContext, platform: Platform) {
    cx.update(|_, cx| super::decide_tunnels_for_opened(platform, cx));
}

/// [`decide_tunnels_for`] the Mac, the platform that draws the switch.
fn on_the_mac(cx: &mut VisualTestContext) {
    decide_tunnels_for(cx, Platform::Mac);
}

/// Settings at Terminal over a row storing `preferences`, decided for the Mac, with the tunnel switch drawn.
fn show_terminal<'a>(
    cx: &'a mut TestAppContext,
    preferences: &Preferences,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let (helm, cx, _gear) = open_rail(cx, preferences);
    open_settings(cx);
    on_the_mac(cx);
    click(cx, section_button(Section::Terminal));
    assert!(drawn(cx, TUNNELS), "the premise: the switch is drawn");
    (helm, cx)
}

/// Only the Mac opens tunnels (R-EAST9 makes the Cmd-click tunnel offer in the Mac app alone), and the switch, its
/// help and its warning all speak of this Mac, so elsewhere the switch would be a control for nothing with words
/// about another machine. Specified: decided for Linux, Terminal draws the link
/// choices and no tunnel switch, and no word of its help; decided for the Mac, it draws the switch.
#[gpui::test]
fn the_tunnel_switch_is_drawn_only_on_the_mac(cx: &mut TestAppContext) {
    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    decide_tunnels_for(cx, Platform::Linux);
    click(cx, section_button(Section::Terminal));
    assert!(
        drawn(cx, super::terminal::ID),
        "the premise: Terminal is shown"
    );
    assert!(!drawn(cx, TUNNELS), "no switch on Linux");
    let text = painted(cx);
    assert!(!text.contains("tunnel"), "nor its words: {text}");

    on_the_mac(cx);
    click(cx, section_button(Section::Sessions));
    click(cx, section_button(Section::Terminal));
    assert!(drawn(cx, TUNNELS), "the switch on the Mac");
}

/// R-Z0J91 keeps tunnel consent off until accepted. Clicking the switch asks first, with focus on Cancel.
/// Shift-Tab reaches the risk text so the user can scroll it even in a short window. Cancel sends nothing, leaves
/// the switch off with no failure line and returns focus to the switch. The test uses Linux's click rule here.
/// On a Mac a click leaves a checkbox unfocused, so focus goes back to what held it before.
///
/// On a second click the dialog exposes the whole warning to a screen reader before Allow. Allow sends
/// `PUT /api/preferences` with only `{"tunnel_consent": true}` under the preference row's key. The switch must
/// stay off during the save, since only the helm can confirm it stored the consent. Once it pushes the stored
/// consent and answers, the switch is on.
#[gpui::test]
fn the_tunnel_switch_turns_on_only_through_the_warning(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_terminal(cx, &Preferences::default());
    click(cx, TUNNELS);
    assert!(warning_up(cx), "the click asked the warning");
    assert_eq!(sent(&mut helm), [], "and sent nothing yet");

    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    keys(cx, "shift-tab");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-body-stop"));
    click(cx, "prompt-cancel");
    assert!(!warning_up(cx), "Cancel closed the warning");
    assert_eq!(sent(&mut helm), [], "Cancel saved nothing");
    assert_eq!(switch_on(cx, TUNNELS), Some(false));
    assert_eq!(tunnel_failure(cx), None, "a declined warning says nothing");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(TUNNELS),
        "focus is back on the switch"
    );

    click(cx, TUNNELS);
    crate::terminal::tunnels::assert_accessible_warning(cx);
    click(cx, "prompt-confirm");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "tunnel_consent": true }));
    assert_eq!(preference_work(cx), Some(Work::Save));
    assert_eq!(
        switch_on(cx, TUNNELS),
        Some(false),
        "no optimistic copy while Allow's save is in flight"
    );

    push(&mut helm, &consent_row(true), cx);
    helm.reply(id, 204, None);
    settle(cx);
    assert_eq!(
        switch_on(cx, TUNNELS),
        Some(true),
        "the stored consent shows"
    );
    assert_eq!(tunnel_failure(cx), None);
}

/// A refused consent save must not look like consent (R-ZAXXN: a failed save is reported, and the switch shows what
/// the helm stores), and the warning that asked is fallible (R-GYPW2): it stays up with the helm's own words inside it
/// and Allow armed again, rather than closing and leaving the words under the switch. Specified: Allow's save refused
/// leaves the warning up with the helm's words and focus moved to Cancel (nothing was pressed meanwhile, R-HJR7J), the
/// switch off and no failure line under it; Allow again sends a second save, and once the helm stores it the warning
/// closes and the switch is on.
#[gpui::test]
fn a_refused_allow_shows_the_helms_words_in_the_warning_and_leaves_the_switch_off(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = show_terminal(cx, &Preferences::default());
    click(cx, TUNNELS);
    click(cx, "prompt-confirm");
    let (id, _) = one_save(&mut helm);
    helm.reply(id, 503, Some(json!("fixture consent refusal")));
    settle(cx);
    assert!(warning_up(cx), "the warning stays up");
    assert_eq!(
        label_of(cx, crate::terminal::tunnels::CONSENT_REFUSAL_ID).as_deref(),
        Some("fixture consent refusal"),
        "with the helm's words inside it"
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-cancel"),
        "focus moved to Cancel, as the user did nothing meanwhile"
    );
    assert_eq!(switch_on(cx, TUNNELS), Some(false));
    assert_eq!(tunnel_failure(cx), None, "and none under the switch");

    click(cx, "prompt-confirm");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "tunnel_consent": true }), "Allow saves again");
    push(&mut helm, &consent_row(true), cx);
    helm.reply(id, 204, None);
    settle(cx);
    assert!(!warning_up(cx), "the stored save closes the warning");
    assert_eq!(switch_on(cx, TUNNELS), Some(true));
}

/// R-Z0J91: Settings "can turn it off, closing existing tunnels", with no warning; and the goal's rule for every saved
/// control, that a failed save restores the stored value with an adjacent error, so a refused withdrawal never shows
/// tunnels off while the helm still allows them. Specified: with consent stored, a click sends `PUT /api/preferences`
/// with only `{"tunnel_consent": false}` at once, with no warning, and the switch shows off while it is in flight;
/// refused, the switch shows on again with the helm's words under it; a second click whose save the helm stores shows
/// off and takes the line away.
#[gpui::test]
fn turning_tunnels_off_saves_at_once_and_a_refusal_restores_on(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_terminal(cx, &consent_row(true));
    assert_eq!(switch_on(cx, TUNNELS), Some(true), "the premise: on");
    click(cx, TUNNELS);
    assert!(!warning_up(cx), "no warning to turn tunnels off");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "tunnel_consent": false }));
    assert_eq!(
        switch_on(cx, TUNNELS),
        Some(false),
        "the pending value shows"
    );

    helm.reply(id, 503, Some(json!("fixture withdrawal refused")));
    settle(cx);
    assert_eq!(
        switch_on(cx, TUNNELS),
        Some(true),
        "the stored value is back"
    );
    assert_eq!(
        tunnel_failure(cx),
        Some((
            Some(Role::Alert),
            Some("fixture withdrawal refused".to_string())
        ))
    );

    click(cx, TUNNELS);
    let (id, _) = one_save(&mut helm);
    assert_eq!(
        tunnel_failure(cx),
        None,
        "a started save took the line away"
    );
    push(&mut helm, &consent_row(false), cx);
    helm.reply(id, 204, None);
    settle(cx);
    assert_eq!(switch_on(cx, TUNNELS), Some(false));
}

/// Turning tunnels off asks nothing and closes every open tunnel, so a Space meant to allow them must never do it. The
/// switch goes from off to on under the user when the helm refuses an off save, or when consent is stored elsewhere (a
/// terminal's own warning, say), and GPUI redraws it before it delivers a Space already on its way (R-G9KB0).
/// Specified: with consent stored, Space turns the switch off; the helm refuses, and a Space before the restored on is
/// on screen sends nothing and asks nothing, while one after it saves `false` again. Once that is stored, consent pushed
/// back on treats Space the same way.
#[gpui::test]
fn space_on_the_tunnel_switch_acts_only_on_the_value_shown(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_terminal(cx, &consent_row(true));
    reach(cx, TUNNELS);
    keys(cx, "space");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "tunnel_consent": false }));
    test_support::show_next_frame(cx);
    assert_eq!(switch_on(cx, TUNNELS), Some(false), "pending, on screen");
    helm.reply(id, 503, Some(json!("fixture withdrawal refused")));
    settle(cx);
    assert_eq!(
        switch_on(cx, TUNNELS),
        Some(true),
        "restored, not on screen"
    );
    assert_unshown_space_is_dropped(&mut helm, cx, TUNNELS);
    assert!(!warning_up(cx), "and asks nothing");

    keys(cx, "space");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "tunnel_consent": false }));
    push(&mut helm, &consent_row(false), cx);
    helm.reply(id, 204, None);
    test_support::show_next_frame(cx);
    assert_eq!(switch_on(cx, TUNNELS), Some(false), "stored, on screen");
    push(&mut helm, &consent_row(true), cx);
    assert_eq!(switch_on(cx, TUNNELS), Some(true), "allowed elsewhere");
    assert_unshown_space_is_dropped(&mut helm, cx, TUNNELS);
    assert!(!warning_up(cx), "and asks nothing");
    keys(cx, "space");
    let (_, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "tunnel_consent": false }));
}

/// Allow's save goes under the preference row's key, which every Settings save holds, so a warning asked while another
/// save is in flight could only end in a refusal after the user accepted it. Specified: with another switch's save in
/// flight, a click on the tunnel switch puts up no warning, sends nothing and draws the busy line under the switch;
/// once that save is answered, a click asks the warning and the line is gone.
#[gpui::test]
fn a_tunnel_press_during_another_save_asks_nothing_and_says_why(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_terminal(cx, &Preferences::default());
    click(cx, BOTH);
    let (id, _) = one_save(&mut helm);
    click(cx, TUNNELS);
    assert!(!warning_up(cx), "no warning while the key is held");
    assert_eq!(sent(&mut helm), []);
    assert_eq!(busy_line(cx, TUNNELS), busy_alert());

    helm.reply(id, 204, None);
    settle(cx);
    click(cx, TUNNELS);
    assert!(warning_up(cx), "the key is free: the warning is up");
    assert_eq!(busy_line(cx, TUNNELS), None, "the press went through");
}

/// Turning tunnels off saves under the same key, so a press that meets another save must say why it sent nothing, as
/// any switch's does, and leave the consent shown as stored. Specified: with consent stored and a link choice's save in
/// flight, a click on the switch sends nothing, still shows it on and draws the busy line under it.
#[gpui::test]
fn turning_tunnels_off_during_another_save_sends_nothing_and_says_why(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_terminal(cx, &consent_row(true));
    click(cx, BOTH);
    let _ = one_save(&mut helm);
    click(cx, TUNNELS);
    assert_eq!(sent(&mut helm), [], "the key held the press back");
    assert_eq!(
        switch_on(cx, TUNNELS),
        Some(true),
        "the stored consent shows"
    );
    assert_eq!(busy_line(cx, TUNNELS), busy_alert());
}

/// The press checks the key before asking, but a save can still start while the warning is up, and Allow's own save is
/// then refused before it is sent: the user accepted the warning, so it must say that nothing was saved rather than
/// nothing at all, and say it where the user pressed (R-GYPW2, R-NFHE1's save lead-in). Specified: with the warning up
/// and a save started on the preference row's key meanwhile, Allow sends nothing, the warning stays up showing the
/// busy line, the switch is still off and nothing shows under it.
#[gpui::test]
fn an_allow_whose_save_meets_another_says_so_in_the_warning(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_terminal(cx, &Preferences::default());
    click(cx, TUNNELS);
    assert!(warning_up(cx), "the premise: the warning is up");
    let started = cx.update(|_, cx| {
        let operations = session::current_operations(cx).expect("the premise: a UI session");
        let command = super::terminal::tunnels_off_command().expect("the path builds");
        operations.update(cx, |operations, cx| {
            operations.start(&OpKey::preferences(), command, cx, |_, _| {})
        })
    });
    assert!(started.is_ok(), "the premise: another save holds the key");
    let _ = one_save(&mut helm);

    click(cx, "prompt-confirm");
    assert_eq!(sent(&mut helm), [], "Allow's save could not start");
    assert!(warning_up(cx), "the warning stays up");
    assert_eq!(
        label_of(cx, crate::terminal::tunnels::CONSENT_REFUSAL_ID).as_deref(),
        Some("Not saved: another operation was in progress. Try again."),
        "saying why inside it"
    );
    assert_eq!(switch_on(cx, TUNNELS), Some(false));
    assert_eq!(tunnel_failure(cx), None, "and nothing under the switch");
}

// ---- Appearance ----------------------------------------------------------------------------------------------------

/// The Appearance option that shows as chosen (`System`, `Dark` or `Light`), or `None` when none does or the section
/// is not drawn.
pub(super) fn appearance_chosen(cx: &mut VisualTestContext) -> Option<&'static str> {
    let nodes = frame(cx);
    ["System", "Dark", "Light"].into_iter().find(|label| {
        let id = format!("{}-{label}", super::appearance::ID);
        nodes.iter().any(|node| {
            node.element_id.as_deref() == Some(id.as_str()) && node.toggled == Some(Toggled::True)
        })
    })
}

/// The preference row storing `word` as its appearance.
fn appearance_row(word: &str) -> Preferences {
    Preferences {
        appearance: Some(word.to_owned()),
        ..Preferences::default()
    }
}

/// Appearance is a helm preference now (the maintainer's decision of 2026-11-13), saved like every Settings choice:
/// one field of the shared row, so a stale copy of another field is never written back, and nothing applied before the
/// helm holds it. Specified: with no appearance stored, Appearance shows System chosen; a click on Dark sends
/// `PUT /api/preferences` with only `{"appearance": "dark"}` under the preference row's key, and Dark shows while the
/// save is in flight; once the helm pushes the row and answers, Dark shows from the store and the key is free; a click
/// on System then sends the word `system`, not a cleared field.
#[gpui::test]
fn an_appearance_choice_saves_only_its_preference_field(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, "settings-section-appearance");
    assert_eq!(heading(cx).as_deref(), Some("Appearance"));
    assert_eq!(
        appearance_chosen(cx),
        Some("System"),
        "unset reads as System"
    );

    click(cx, "settings-appearance-Dark");
    let (id, body) = one_save(&mut helm);
    assert_eq!(
        body,
        json!({ "appearance": "dark" }),
        "only its field is sent"
    );
    assert_eq!(preference_work(cx), Some(Work::Save));
    assert_eq!(
        appearance_chosen(cx),
        Some("Dark"),
        "the pending value shows while the save is in flight"
    );

    push(&mut helm, &appearance_row("dark"), cx);
    helm.reply(id, 204, None);
    settle(cx);
    assert_eq!(preference_work(cx), None, "the key is free again");
    assert_eq!(
        appearance_chosen(cx),
        Some("Dark"),
        "the stored value shows"
    );

    click(cx, "settings-appearance-System");
    let (_, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "appearance": "system" }));
}

/// R-ZAXXN: a failed save is reported and the attempted change discarded, and with no optimistic copy a
/// refused choice never took effect, so showing it chosen would claim a palette the helm does not hold. Dark is stored
/// so the stored value differs from the default and from the dialog's own seed. Specified: with Dark stored, Settings
/// opens Appearance showing Dark; a click on Light shows Light while the save is in flight; the helm's refusal brings
/// Dark back with the failure line, an alert, drawn below the group; the next save that starts takes the line away.
#[gpui::test]
fn a_refused_appearance_save_shows_the_stored_choice_and_a_failure_line(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &appearance_row("dark"));
    open_settings(cx);
    click(cx, "settings-section-appearance");
    assert_eq!(
        appearance_chosen(cx),
        Some("Dark"),
        "the premise: the stored Dark shows"
    );
    click(cx, "settings-appearance-Light");
    let (id, _) = one_save(&mut helm);
    assert_eq!(
        appearance_chosen(cx),
        Some("Light"),
        "the premise: the pending value shows"
    );

    helm.reply(id, 503, Some(json!("fixture preference save refused")));
    settle(cx);
    assert_eq!(
        appearance_chosen(cx),
        Some("Dark"),
        "the stored value is back"
    );
    let failure = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(super::appearance::ERROR_ID))
        .map(|node| (node.role, node.label.map(|label| label.to_string())));
    assert_eq!(
        failure,
        Some((
            Some(Role::Alert),
            Some("Could not save the color theme: fixture preference save refused".to_string())
        ))
    );
    assert!(
        bounds(cx, super::appearance::ERROR_ID).top() >= bounds(cx, super::appearance::ID).bottom(),
        "the failure line is below the group"
    );

    click(cx, "settings-appearance-System");
    let _ = one_save(&mut helm);
    assert!(
        !drawn(cx, super::appearance::ERROR_ID),
        "a new save took the failure line away"
    );
}

/// A choice made outside this dialog (through the helm's API, say) reaches the open window as it happens, as every
/// shared preference does, and the group reads it from the store rather than a copy taken at opening. A copy would only
/// show on a push that comes with no save of the dialog's own. Specified: with Appearance open showing System, the helm
/// pushing `light` with nothing sent shows Light, and pushing an empty row shows System again.
#[gpui::test]
fn an_open_appearance_section_follows_a_choice_made_elsewhere(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, "settings-section-appearance");
    assert_eq!(appearance_chosen(cx), Some("System"), "the premise");
    push(&mut helm, &appearance_row("light"), cx);
    assert_eq!(appearance_chosen(cx), Some("Light"));
    assert_eq!(sent(&mut helm), [], "the dialog sent nothing of its own");
    push(&mut helm, &Preferences::default(), cx);
    assert_eq!(appearance_chosen(cx), Some("System"));
}

/// R-0TGP5: System is the default, and the helm reads a word it does not know back as unset (R-XNSEJ); the window must
/// agree, or a row written by a newer build would leave this one showing no choice at all. Specified: no row, an unset
/// field and an unknown word read as System; `dark` and `light` read as Dark and Light.
#[test]
fn an_unset_or_unknown_appearance_reads_as_system() {
    use crate::theme::Preference;
    let stored = super::appearance::stored;
    assert_eq!(stored(None), Preference::System, "no row");
    assert_eq!(
        stored(Some(&Preferences::default())),
        Preference::System,
        "unset"
    );
    assert_eq!(
        stored(Some(&appearance_row("sepia"))),
        Preference::System,
        "unknown"
    );
    assert_eq!(stored(Some(&appearance_row("dark"))), Preference::Dark);
    assert_eq!(stored(Some(&appearance_row("light"))), Preference::Light);
}

// ---- The stored appearance on the window ---------------------------------------------------------------------------

/// The main window over the fake helm, before any snapshot: the window the app opens while it connects. The test
/// platform reports a light operating system.
fn open_main(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (helm, _connection) = started(cx);
    let (_, window) = test_support::open_view(cx, MainView::new);
    (helm, window)
}

/// Whether the window paints with the dark palette now.
fn dark(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| theme::palette(cx).dark)
}

/// R-4CR8M: the choice is a helm preference "and a change applies live in the open window". The main view's
/// subscription hands the stored row to the theme; a palette that followed only this window's own saves would leave the
/// first snapshot and a reconnect's new snapshot unpainted. It also records what the window shows before the first
/// snapshot, which is a deviation from the old app (the parity file): the connecting screen is in the operating
/// system's palette. Specified: on a light system, the connecting window's palette is light; the first snapshot storing
/// Dark turns it dark; a push storing Light, with nothing sent, turns it light; a push storing nothing (System) after a
/// stored Dark leaves the system's light; after a reset the inert window keeps the palette in use (Dark), and the
/// reconnect's snapshot storing Light turns it light.
#[gpui::test]
fn the_stored_appearance_paints_the_window_from_the_first_snapshot_on(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx);
    assert!(
        !dark(cx),
        "before the snapshot the palette is the system's light"
    );
    helm.connect(vec![preferences_state(&appearance_row("dark"))]);
    settle(cx);
    assert!(dark(cx), "the first snapshot's Dark applies");
    push(&mut helm, &appearance_row("light"), cx);
    assert!(!dark(cx), "a pushed Light applies");
    push(&mut helm, &appearance_row("dark"), cx);
    assert!(dark(cx), "the premise: a pushed Dark applies");
    push(&mut helm, &Preferences::default(), cx);
    assert!(!dark(cx), "unset is System, which follows the light system");
    assert_eq!(sent(&mut helm), [], "applying a choice saves nothing");

    // A reset retires the UI session and its store; the reconnect's snapshot is a new store, which the subscription
    // must pick up by itself.
    push(&mut helm, &appearance_row("dark"), cx);
    assert!(dark(cx), "the premise: Dark is in use before the reset");
    helm.break_channel();
    settle(cx);
    assert!(
        cx.update(|_, cx| session::current_store(cx).is_none()),
        "the premise: the reset left the window inert"
    );
    assert!(dark(cx), "the inert window keeps the palette in use");
    helm.connect(vec![preferences_state(&appearance_row("light"))]);
    settle(cx);
    assert!(!dark(cx), "the reconnect's snapshot applies");
}

/// R-0TGP5: "System follows each device's current appearance, including changes while Farhelm stays open; an explicit
/// choice overrides it." Specified: with System stored, the operating system turning dark turns the window dark and
/// turning light again turns it light; with Light stored, the system turning dark leaves the window light.
#[gpui::test]
fn system_follows_the_operating_system_and_an_explicit_choice_does_not(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_main(cx);
    helm.connect(vec![preferences_state(&Preferences::default())]);
    settle(cx);
    cx.update(|_, cx| theme::follow_system(WindowAppearance::Dark, cx));
    assert!(dark(cx), "System follows the system to dark");
    cx.update(|_, cx| theme::follow_system(WindowAppearance::Light, cx));
    assert!(!dark(cx), "and back to light");
    push(&mut helm, &appearance_row("light"), cx);
    cx.update(|_, cx| theme::follow_system(WindowAppearance::Dark, cx));
    assert!(!dark(cx), "an explicit Light ignores the system");
}

/// The agent build's `--appearance` start hook is a test hook for screenshot batches: a batch's dark captures must be
/// dark whatever the helm stores, so the stored choice must not replace it. Specified: with the hook forcing Dark, a
/// snapshot storing Light and a later push storing System leave the window dark.
///
/// The app is set up by hand rather than through [`open_main`]: in an agent build, [`crate::bootstrap::install`]
/// replaces the overrides with the ones read from the environment, which would drop the test's own. This installs the
/// overrides and then runs what a launch runs after reading them ([`crate::bootstrap::install_app_state`]), as the
/// start hook's own test does, so it holds whatever features the crate is built with.
#[gpui::test]
fn the_agent_builds_start_hook_wins_over_the_stored_appearance(cx: &mut TestAppContext) {
    cx.update(|cx| {
        cx.set_global(crate::agent_startup::Overrides {
            preference: Some(theme::Preference::Dark),
            ..Default::default()
        });
        crate::bootstrap::install_app_state(cx).unwrap();
    });
    let (mut helm, handle, events) = FakeHelm::new();
    let _connection = cx.update(|cx| session::start(handle, events, None, cx));
    cx.run_until_parked();
    let (_, cx) = test_support::open_view(cx, MainView::new);
    assert!(dark(cx), "the premise: the hook started the app dark");
    helm.connect(vec![preferences_state(&appearance_row("light"))]);
    settle(cx);
    assert!(dark(cx), "the snapshot's Light did not replace the hook");
    push(&mut helm, &Preferences::default(), cx);
    assert!(dark(cx));
}

/// Notifications' sound switches save at once, but the ones of Blocked agents and ntfy alerts look the same and wait
/// for Save, so the shared "Switches save right away" was untrue on that page. Specified: Sessions shows the shared note;
/// Notifications shows its own, naming the cards on each side, and not the shared one; search results over
/// Notifications show the shared one.
#[gpui::test]
fn the_notifications_footer_says_which_cards_wait_for_save(cx: &mut TestAppContext) {
    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    assert!(painted(cx).contains(super::FOOTER_NOTE));
    click(cx, section_button(Section::Notifications));
    let shown = painted(cx);
    assert!(shown.contains(super::NOTIFICATIONS_NOTE), "{shown}");
    assert!(!shown.contains(super::FOOTER_NOTE), "{shown}");
    click(cx, "settings-search-field");
    cx.simulate_input("terminal frames");
    test_support::check(cx);
    let shown = painted(cx);
    assert!(shown.contains(super::FOOTER_NOTE), "{shown}");
    assert!(!shown.contains(super::NOTIFICATIONS_NOTE), "{shown}");
}

/// The helm does not push the checkout values, so Checkouts shows them as it last read them, and help saying that a
/// change from the command line shows there right away would send someone looking for it. Specified: resting the pointer
/// on the scope label of Sessions, whose choices are pushed, shows that help; on Checkouts' it shows none.
#[gpui::test]
fn checkouts_does_not_promise_live_changes(cx: &mut TestAppContext) {
    let (_helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    assert_eq!(
        scope_help(cx).as_deref(),
        Some("Changes from the command line or an agent show here right away.")
    );
    click(cx, section_button(Section::Checkouts));
    assert_eq!(scope_help(cx), None);
}

// ---- Agent trust ---------------------------------------------------------------------------------------------------

/// The reads the window sent since the last call, as (id, path), all GETs.
pub(super) fn sent_reads(helm: &mut FakeHelm) -> Vec<(u64, String)> {
    sent(helm)
        .into_iter()
        .map(|command| {
            assert_eq!(command.method, Method::Get, "only reads: {command:?}");
            (command.id, command.path)
        })
        .collect()
}

/// The independent trust routes, indexed by the agent's stable trust slot.
const TRUST_PATHS: [&str; 6] = [
    "/api/checkout-claude-trust",
    "/api/checkout-agent-trust/codex",
    "/api/checkout-agent-trust/muse",
    "/api/checkout-agent-trust/pi",
    "/api/checkout-agent-trust/antigravity",
    "/api/checkout-agent-trust/grok-build",
];

/// A help paragraph has text that a platform adapter can read as a label.
fn accessible_help_contains(cx: &mut VisualTestContext, expected: &str) -> bool {
    frame(cx).iter().any(|node| {
        node.element_id.is_some()
            && node.role == Some(Role::Label)
            && node
                .value
                .as_deref()
                .is_some_and(|text| text.contains(expected))
    })
}

/// Answer one trust read and, on Antigravity's and Grok's pages, the separate hook setup read. Neither changes the hint preference.
fn answer_trust(
    helm: &mut FakeHelm,
    reads: &[(u64, String)],
    enabled: bool,
    cx: &mut VisualTestContext,
) {
    let hooks = match reads[0].1.as_str() {
        "/api/checkout-agent-trust/antigravity" => Some("/api/agent-hook-setup/antigravity"),
        "/api/checkout-agent-trust/grok-build" => Some("/api/agent-hook-setup/grok"),
        _ => None,
    };
    assert_eq!(reads.len(), if hooks.is_some() { 2 } else { 1 });
    helm.reply(
        reads[0].0,
        200,
        Some(json!({ "enabled": enabled, "hint_dismissed": false })),
    );
    if let Some(hooks) = hooks {
        assert_eq!(reads[1].1, hooks);
        helm.reply(reads[1].0, 200, Some(json!({ "enabled": false })));
    }
    settle(cx);
}

/// Open Claude's trust page and return its read. The Sessions default sends no commands.
fn show_agent_trust(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<(u64, String)> {
    open_settings(cx);
    assert_eq!(sent(helm), [], "the premise: Sessions reads nothing");
    click_section(cx, Section::Agent(LaunchHarness::Claude));
    assert_eq!(heading(cx).as_deref(), Some("Claude Code"));
    sent_reads(helm)
}

/// Navigation and Cancel grant nothing. Only explicit acceptance saves the
/// account choice, once, independently of folder trust. Revocation is immediate.
#[gpui::test]
fn claude_direct_requires_explicit_account_consent(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click_section(cx, Section::Agent(LaunchHarness::ClaudeDirect));
    assert!(accessible_help_contains(
        cx,
        "servers may run without asking"
    ));
    assert!(sent(&mut helm).is_empty());
    click(cx, super::CLAUDE_ALLOW_LINK);
    let reads = sent_reads(&mut helm);
    assert_eq!(reads[0].1, TRUST_PATHS[0]);
    answer_trust(&mut helm, &reads, false, cx);
    let id = Choice::AllowClaudeDirect.id();
    assert_eq!(focused_id(cx).as_deref(), Some(id));
    assert_eq!(switch_on(cx, id), Some(false));
    click(cx, id);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    click(cx, "prompt-cancel");
    assert!(sent(&mut helm).is_empty());
    assert_eq!(switch_on(cx, id), Some(false));
    click(cx, id);
    click(cx, "prompt-confirm");
    let (save, body) = one_save(&mut helm);
    assert_eq!(body, json!({"allow_claude_direct":true}));
    assert_eq!(preference_work(cx), Some(Work::Save));
    click(cx, "prompt-confirm");
    assert!(sent(&mut helm).is_empty());
    push(
        &mut helm,
        &Preferences {
            allow_claude_direct: Some(true),
            ..Default::default()
        },
        cx,
    );
    helm.reply(save, 204, None);
    settle(cx);
    assert!(!drawn(cx, "prompt-confirm"));
    assert_eq!(switch_on(cx, id), Some(true));
    assert_eq!(switch_on(cx, TrustAgent::Claude.id()), Some(false));
    click(cx, id);
    let (save, body) = one_save(&mut helm);
    assert_eq!(body, json!({"allow_claude_direct":false}));
    // Revocation already shows off, but a second press cannot start a conflicting save.
    assert_eq!(switch_on(cx, id), Some(false));
    click(cx, id);
    assert_eq!(busy_line(cx, id), busy_alert());
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(sent(&mut helm).is_empty());
    push(&mut helm, &Preferences::default(), cx);
    helm.reply(save, 204, None);
    settle(cx);
    assert_eq!(switch_on(cx, id), Some(false));
}

/// The direct page must warn even before opening the shared switch. Following the link reads the terminal page's
/// choice once, focuses it when it loads and never grants trust by navigating there.
#[gpui::test]
fn codex_direct_links_to_the_one_folder_trust_switch(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click_section(cx, Section::Agent(LaunchHarness::CodexDirect));
    assert_eq!(heading(cx).as_deref(), Some("Codex (Farhelm)"));
    assert!(accessible_help_contains(cx, "Experimental."));
    assert!(accessible_help_contains(cx, "before your first message"));
    assert!(!drawn(cx, TrustAgent::Codex.id()));
    assert!(sent(&mut helm).is_empty());
    click(cx, super::CODEX_TRUST_LINK_ID);
    assert_eq!(heading(cx).as_deref(), Some("Codex"));
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].1, TRUST_PATHS[1]);
    answer_trust(&mut helm, &reads, false, cx);
    let agent = TrustAgent::Codex;
    assert_eq!(focused_id(cx).as_deref(), Some(agent.id()));
    assert_eq!(switch_on(cx, agent.id()), Some(false));
    assert!(agent.switch_description().contains("Later Codex sessions"));
    assert!(accessible_help_contains(cx, "before your first message"));
    assert!(sent(&mut helm).is_empty());
}

/// Each agent page reads only its own choice on the first visit. A pending read keeps its switch unavailable. Claude's
/// answer stays on its page even when Codex's read and refusal arrive there. Pi reads its stored trust choice and
/// draws only that switch. An agent with no settings has a discoverable empty page.
#[gpui::test]
fn agent_trust_reads_each_agent_once_when_shown_and_waits_for_the_answer(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let reads = show_agent_trust(&mut helm, cx);
    let paths: Vec<&str> = reads.iter().map(|(_, path)| path.as_str()).collect();
    assert_eq!(paths, [TRUST_PATHS[0]]);
    click(cx, TrustAgent::Claude.id());
    assert_eq!(sent(&mut helm), [], "an unknown choice takes no toggle");

    answer_trust(&mut helm, &reads, true, cx);
    assert_eq!(switch_on(cx, TrustAgent::Claude.id()), Some(true));
    assert!(accessible_help_contains(
        cx,
        "can occasionally overwrite Farhelm's edit"
    ));
    assert!(!drawn(cx, TrustAgent::Codex.id()));

    click_section(cx, Section::Agent(LaunchHarness::Codex));
    let reads = sent_reads(&mut helm);
    assert_eq!(
        reads
            .iter()
            .map(|(_, path)| path.as_str())
            .collect::<Vec<_>>(),
        [TRUST_PATHS[1]]
    );
    click_section(cx, Section::Agent(LaunchHarness::Claude));
    answer_trust(&mut helm, &reads, false, cx);
    assert_eq!(switch_on(cx, TrustAgent::Claude.id()), Some(true));
    click_section(cx, Section::Agent(LaunchHarness::Codex));
    assert!(sent(&mut helm).is_empty(), "Codex's late read was retained");
    assert_eq!(available(cx, TrustAgent::Codex.id()), Some(true));
    assert_eq!(switch_on(cx, TrustAgent::Codex.id()), Some(false));
    assert!(!drawn(cx, TrustAgent::Claude.id()));
    click(cx, TrustAgent::Codex.id());
    let (save, _) = one_put(&mut helm, TRUST_PATHS[1]);
    click_section(cx, Section::Agent(LaunchHarness::Claude));
    helm.reply(save, 503, Some(json!("late Codex refusal")));
    settle(cx);
    assert!(trust_failure(cx, TrustAgent::Claude).is_none());
    click_section(cx, Section::Agent(LaunchHarness::Codex));
    let failure = trust_failure(cx, TrustAgent::Codex).expect("Codex's refusal");
    assert!(failure.ends_with("late Codex refusal"), "{failure}");
    assert_eq!(switch_on(cx, TrustAgent::Codex.id()), Some(false));

    click_section(cx, Section::Agent(LaunchHarness::Pi));
    let reads = sent_reads(&mut helm);
    assert_eq!(reads[0].1, "/api/checkout-agent-trust/pi");
    answer_trust(&mut helm, &reads, true, cx);
    assert_eq!(switch_on(cx, TrustAgent::Pi.id()), Some(true));
    let switches: Vec<_> = frame(cx)
        .into_iter()
        .filter(|node| node.role == Some(Role::Switch))
        .collect();
    assert_eq!(switches.len(), 1, "Pi draws only the trust switch");

    click_section(cx, Section::Agent(LaunchHarness::Goose));
    assert_eq!(heading(cx).as_deref(), Some("Goose"));
    assert!(accessible_help_contains(cx, super::NO_AGENT_SETTINGS));
    assert_eq!(sent(&mut helm), [], "an empty page reads nothing");

    click_section(cx, Section::Agent(LaunchHarness::Claude));
    assert_eq!(sent(&mut helm), [], "read once per opening");
    assert_eq!(switch_on(cx, TrustAgent::Claude.id()), Some(true));
}

/// Either agent's switch can install hooks on every host. Explain why Restart needs tracking before
/// describing the lasting change and what the hooks do outside Farhelm, even while the switch loads.
#[gpui::test]
fn conversation_tracking_consent_explains_restart_and_the_lasting_change(cx: &mut TestAppContext) {
    for agent in [HookAgent::Grok, HookAgent::Antigravity] {
        let mut app = cx.new_app();
        let (_helm, cx, gear) = open_rail(&mut app, &Preferences::default());
        cx.update(|window, cx| {
            super::open_at_hook_setup(agent, &gear, &Mark::take(cx), window, cx);
        });
        settle(cx);
        let id = format!("{}-consent", agent.id());
        let consent = test_support::label(cx, &id).expect("the setup switch explains consent");
        let benefit = format!(
            "Without conversation tracking, Restart isn't available because Farhelm doesn't know \
             which {} conversation to resume.",
            agent.name()
        );
        assert!(consent.starts_with(&benefit), "{consent}");
        assert!(
            consent.contains("on every host where you start it, and they stay installed afterward"),
            "{consent}"
        );
        assert!(consent.contains("Outside Farhelm"), "{consent}");
    }
}

/// An unknown setup switch cannot authorize a write. After reading Grok's choice, the switch writes to Grok alone,
/// and its separate hint switch can restore the launcher question and the session hint together.
/// A refusal that redraws the switch before the next Space cannot turn that press into another opt-in.
#[gpui::test]
fn grok_hook_setup_and_its_hint_are_independent_settings(cx: &mut TestAppContext) {
    let (mut helm, cx, gear) = open_rail(
        cx,
        &Preferences {
            grok_hook_hint_dismissed: Some(true),
            ..Preferences::default()
        },
    );
    let agent = crate::hook_setup::HookAgent::Grok;
    cx.update(|window, cx| {
        super::open_at_hook_setup(agent, &gear, &Mark::take(cx), window, cx);
    });
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Grok Build 2.x"));
    assert_switch_unavailable(cx, agent.id(), super::hook_settings::LABEL);
    let reads = sent_reads(&mut helm);
    let [(trust_read, trust_path), (read, path)] = reads.as_slice() else {
        panic!("Grok's trust and hook setup reads: {reads:?}")
    };
    assert_eq!(trust_path, TRUST_PATHS[TrustAgent::Grok.index()]);
    assert_eq!(path, "/api/agent-hook-setup/grok");
    // Folder trust stays unread, so a hook save that depended on it would show up below.
    helm.reply(*trust_read, 503, Some(json!("fixture trust read refused")));
    settle(cx);
    click(cx, agent.id());
    assert!(sent(&mut helm).is_empty(), "unknown consent is unavailable");
    helm.reply(*read, 200, Some(json!({ "enabled": false })));
    settle(cx);
    assert_eq!(switch_on(cx, agent.id()), Some(false));
    assert_eq!(switch_on(cx, agent.dismissal_id()), Some(false));
    assert!(accessible_help_contains(cx, agent.removal()));
    reach(cx, agent.id());
    keys(cx, "space");
    let (attempt, body) = one_put(&mut helm, "/api/agent-hook-setup/grok");
    assert_eq!(body, json!({ "enabled": true }));
    test_support::show_next_frame(cx);
    assert_eq!(switch_on(cx, agent.id()), Some(true));
    helm.reply(attempt, 403, Some(json!({ "error": "Hook setup refused" })));
    settle(cx);
    let failure =
        test_support::label(cx, agent.error_id()).expect("a refused write names the setting");
    assert!(
        failure.starts_with("Could not load or save conversation tracking setup: "),
        "{failure}"
    );
    assert_eq!(switch_on(cx, agent.id()), Some(false));
    assert_eq!(focused_id(cx).as_deref(), Some(agent.id()));
    // The refusal has redrawn the switch, but the on state is still the last one presented.
    cx.simulate_keystrokes("space");
    assert!(sent(&mut helm).is_empty());
    keys(cx, "space");
    let (save, body) = one_put(&mut helm, "/api/agent-hook-setup/grok");
    assert_eq!(body, json!({ "enabled": true }));
    helm.reply(save, 204, None);
    settle(cx);
    assert_eq!(switch_on(cx, agent.id()), Some(true));
    into_view(cx, agent.dismissal_id());
    click(cx, agent.dismissal_id());
    let (_, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "grok_hook_hint_dismissed": false }));
}

/// Open through the trust hint and answer the page's one read. Each caller begins with that agent's switch focused.
fn open_trust_at(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    gear: &FocusHandle,
    agent: TrustAgent,
) {
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        super::open_at_agent_trust(agent, gear, &mark, window, cx);
    });
    settle(cx);
    let reads = sent_reads(helm);
    assert_eq!(
        reads.first().map(|(_, path)| path.as_str()),
        Some(TRUST_PATHS[agent.index()])
    );
    answer_trust(helm, &reads, false, cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(agent.id()),
        "the premise: {agent:?}'s switch has focus"
    );
}

/// A visible paragraph alone doesn't tell a screen reader what the focused switch does. Check
/// the switch's own description in both dialogs, even if another control has the same name.
pub(crate) fn switch_description(cx: &mut VisualTestContext, label: &str) -> Option<String> {
    cx.simulate_accessibility_activation();
    test_support::redraw(cx);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let mut switches = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["role"] == "Switch" && aria["label"] == label);
    let switch = switches
        .next()
        .unwrap_or_else(|| panic!("no switch named {label}"));
    assert!(switches.next().is_none(), "duplicate switch named {label}");
    switch["description"].as_str().map(str::to_owned)
}

/// Select a help paragraph the way a user does, by dragging across its rendered text.
pub(crate) fn select_help(cx: &mut VisualTestContext, paragraph: &'static str) {
    let area = bounds(cx, paragraph);
    let start = area.origin + gpui::point(px(1.), px(6.));
    let end = area.bottom_right() - gpui::point(px(1.), px(6.));
    let modifiers = gpui::Modifiers::none();
    cx.simulate_mouse_down(start, gpui::MouseButton::Left, modifiers);
    cx.simulate_mouse_move(end, gpui::MouseButton::Left, modifiers);
    cx.simulate_mouse_up(end, gpui::MouseButton::Left, modifiers);
    settle(cx);
}

/// Press the platform's copy key and check the clipboard and that the write was counted, which is what stops a slower
/// file copy from landing over it (R-KB6F9).
pub(crate) fn copy_key_counts(cx: &mut VisualTestContext, expected: &str) {
    let before = cx.update(|_, cx| crate::components::clipboard_writes(cx));
    keys(
        cx,
        if cfg!(target_os = "macos") {
            "cmd-c"
        } else {
            "ctrl-c"
        },
    );
    let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    assert!(
        copied.as_deref().is_some_and(|s| s.contains(expected)),
        "{copied:?}"
    );
    assert_eq!(
        cx.update(|_, cx| crate::components::clipboard_writes(cx)),
        before + 1
    );
}

/// Click and drag across a paragraph the caller has scrolled into view. Neither gesture may send a command or
/// open a question. Both the shortcut and Edit menu must copy the selected words and count the write, which
/// tells a pending file copy to stand down even when the switch has yet to take focus.
pub(super) fn copy_consent_help(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    paragraph: &'static str,
    expected: &str,
) {
    assert!(
        shows_whole(cx, paragraph, DIALOG_BODY),
        "{paragraph} must be in view for the drag"
    );
    click(cx, paragraph);
    assert!(sent(helm).is_empty());
    select_help(cx, paragraph);
    copy_key_counts(cx, expected);
    copy_menu_counts(cx, expected);
    assert!(sent(helm).is_empty());
    assert!(!drawn(cx, "prompt"));
}

/// Edit menu Copy and the copy key dispatch different actions. Both must count the write
/// even if selecting the paragraph left focus on another control.
pub(crate) fn copy_menu_counts(cx: &mut VisualTestContext, expected: &str) {
    // The keyboard copy has already put the right text on the clipboard. Start the menu copy with different
    // contents so a dropped action can't look like a successful copy.
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("before menu Copy".into()));
    let before = cx.update(|_, cx| crate::components::clipboard_writes(cx));
    assert!(cx.update(|window, cx| {
        window.is_action_available(&crate::actions::CopyTerminalSelection, cx)
    }));
    cx.dispatch_action(crate::actions::CopyTerminalSelection);
    settle(cx);
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert!(
        copied.as_deref().is_some_and(|s| s.contains(expected)),
        "{copied:?}"
    );
    assert_eq!(
        cx.update(|_, cx| crate::components::clipboard_writes(cx)),
        before + 1
    );
}

/// The center of the inline control falls on its short label. It must still send exactly one choice.
fn click_consent_label(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    switch: &'static str,
    route: &str,
) {
    assert_eq!(switch_on(cx, switch), Some(false));
    click(cx, switch);
    let (save, body) = one_put(helm, route);
    assert_eq!(body, json!({ "enabled": true }));
    helm.reply(save, 204, None);
    settle(cx);
}

/// Kit listens for presses outside the app view. Bringing the window forward must
/// leave selected help text available to copy even when the press lands on the switch.
#[gpui::test]
fn activation_click_keeps_selected_help(cx: &mut TestAppContext) {
    let (mut helm, cx, gear) = open_rail(cx, &Preferences::default());
    let agent = TrustAgent::Codex;
    cx.update(|window, cx| {
        crate::focus::set_click_focuses_controls(false, cx);
        super::open_at_agent_trust(agent, &gear, &Mark::take(cx), window, cx);
    });
    settle(cx);
    let reads = sent_reads(&mut helm);
    answer_trust(&mut helm, &reads, false, cx);
    select_help(cx, "settings-codex-trust-help-0");
    let selected = |cx: &mut VisualTestContext| cx.update(gpui_base::TextSelection::selected_text);
    let before = selected(cx);
    assert!(before.contains(agent.help()[0]));
    let at = crate::test_support::center(cx, agent.id());
    crate::test_support::activation_click(cx, at, at);
    assert_eq!(selected(cx), before);
    assert!(sent(&mut helm).is_empty());
}

/// Trust saves immediately across hosts, so reading the disclosure must leave the choice alone.
#[gpui::test]
fn selecting_trust_help_does_not_grant_trust(cx: &mut TestAppContext) {
    let (mut helm, cx, gear) = open_rail(cx, &Preferences::default());
    let agent = TrustAgent::Codex;
    cx.update(|window, cx| {
        super::open_at_agent_trust(agent, &gear, &Mark::take(cx), window, cx);
    });
    settle(cx);
    let reads = sent_reads(&mut helm);
    assert!(dialog_holds_focus(cx));
    copy_consent_help(
        &mut helm,
        cx,
        "settings-codex-trust-help-0",
        agent.help()[0],
    );
    assert!(dialog_holds_focus(cx));
    answer_trust(&mut helm, &reads, false, cx);
    copy_consent_help(
        &mut helm,
        cx,
        "settings-codex-trust-help-0",
        agent.help()[0],
    );
    click_consent_label(&mut helm, cx, agent.id(), TRUST_PATHS[agent.index()]);
}

/// Copying the cleanup path must not opt back into installation on the next launch.
#[gpui::test]
fn selecting_hook_removal_help_does_not_install_hooks(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click_section(cx, Section::Agent(HookAgent::Grok.harness()));
    let reads = sent_reads(&mut helm);
    // The page reads folder trust first, and its block pushes the hook help below the fold.
    let [_, (_, route)] = reads.as_slice() else {
        panic!("{reads:?}")
    };
    for (read, _) in &reads {
        helm.reply(*read, 200, Some(json!({ "enabled": false })));
    }
    settle(cx);
    into_view(cx, "settings-grok-hook-setup-consent");
    click(cx, "settings-grok-hook-setup-consent");
    assert!(sent(&mut helm).is_empty());
    into_view(cx, "settings-grok-hook-setup-removal");
    copy_consent_help(
        &mut helm,
        cx,
        "settings-grok-hook-setup-removal",
        "~/.grok/hooks/farhelm.json",
    );
    into_view(cx, HookAgent::Grok.id());
    click_consent_label(&mut helm, cx, HookAgent::Grok.id(), route);
}

/// Selected help stays selected when a question opens over Settings, but the copy key then starts in the question's
/// layer. Why: GPUI Kit's own root copy would take it from there without counting the write, and a file copy still
/// being read would then replace the path the user had just copied (R-KB6F9). Specified: with two unsaved pages, help
/// selected on a third and "Save changes before closing?" open over it, the copy key copies the help as one counted
/// write, and the question stays unanswered.
#[gpui::test]
fn help_copied_under_a_question_still_counts(cx: &mut TestAppContext) {
    let collection = Collection::CustomAgents;
    let (mut helm, cx, _gear) = open_rail_with(
        cx,
        &Preferences::default(),
        vec![CollectionState {
            collection,
            meta: meta(&["example-code"]),
            entries: vec![KeyedEntry {
                key: "example-code".into(),
                value: json!({
                    "id": "example-code",
                    "display_name": "Example Code",
                    "command": "~/bin/example",
                    "supports_resumption": false,
                    "supports_reporting": false,
                }),
            }],
        }],
    );
    open_settings(cx);
    click_nav(cx, "settings-section-custom-example-code");
    fill(cx, "custom-agent-command", "~/bin/example-v2");
    click_section(cx, Section::AddCustomAgent);
    fill(cx, "custom-agent-name", "Fixture Agent");
    click_section(cx, Section::Agent(HookAgent::Grok.harness()));
    for (read, _) in sent_reads(&mut helm) {
        helm.reply(read, 200, Some(json!({ "enabled": false })));
    }
    settle(cx);
    into_view(cx, "settings-grok-hook-setup-removal");
    select_help(cx, "settings-grok-hook-setup-removal");
    keys(cx, "escape");
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Save changes before closing?"),
        "the premise: the question is open"
    );
    assert!(
        !dialog_holds_focus(cx),
        "the premise: focus is above Settings"
    );
    copy_key_counts(cx, "~/.grok/hooks/farhelm.json");
    assert!(drawn(cx, "prompt"), "copying answers nothing");
}

/// The failure line drawn under `agent`'s block, by its accessible name.
fn trust_failure(cx: &mut VisualTestContext, agent: TrustAgent) -> Option<String> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(agent.error_id()))
        .and_then(|node| node.label.map(|label| label.to_string()))
}

/// A trust switch saves at once through its agent's own route, and the helm's done reply makes it the choice shown;
/// a refusal restores the choice read before with the helm's reason beside it (R-ZAXXN).
/// Specified: Codex's switch sends `PUT /api/checkout-agent-trust/codex` with `{"enabled": true}` under the preference
/// row's key and shows on while it is in flight, then stays on once the helm answers. In a later opening Antigravity
/// sends `{"enabled": true}` to its route and a refusal restores off with "Could not load or save Antigravity trust settings:" and
/// the helm's words. While the user still sees on, Space must not grant trust again. Only a fresh press after the
/// switch shows off can retry the save.
/// The Antigravity help names the scope of consent before the press because an agent can choose the folder and launch
/// without showing another approval to the user.
#[gpui::test]
fn a_trust_switch_saves_through_its_route_and_a_refusal_restores_it(cx: &mut TestAppContext) {
    let (mut helm, cx, gear) = open_rail(cx, &Preferences::default());
    open_trust_at(&mut helm, cx, &gear, TrustAgent::Codex);
    keys(cx, "space");
    let saves = sent(&mut helm);
    assert_eq!(saves.len(), 1, "one save: {saves:?}");
    assert_eq!(
        (
            saves[0].method,
            saves[0].path.as_str(),
            saves[0].body.clone()
        ),
        (
            Method::Put,
            TRUST_PATHS[1],
            Some(json!({ "enabled": true }))
        )
    );
    assert_eq!(preference_work(cx), Some(Work::Save));
    assert_eq!(switch_on(cx, TrustAgent::Codex.id()), Some(true), "pending");
    helm.reply(saves[0].id, 204, None);
    settle(cx);
    assert_eq!(switch_on(cx, TrustAgent::Codex.id()), Some(true), "saved");

    keys(cx, "escape");
    open_trust_at(&mut helm, cx, &gear, TrustAgent::Antigravity);
    assert!(accessible_help_contains(
        cx,
        "An agent whose requests are approved automatically can choose any folder"
    ));
    assert!(accessible_help_contains(
        cx,
        "repository's hooks, settings, and commands run just as if you approved them yourself"
    ));
    assert!(accessible_help_contains(
        cx,
        "overrides Antigravity's saved list of trusted folders"
    ));
    keys(cx, "space");
    let (attempt, body) = one_put(&mut helm, TRUST_PATHS[4]);
    assert_eq!(body, json!({ "enabled": true }));
    test_support::show_next_frame(cx);
    let switch = TrustAgent::Antigravity.id();
    assert_eq!(switch_on(cx, switch), Some(true), "pending");
    helm.reply(attempt, 503, Some(json!("fixture trust save refused")));
    settle(cx);
    assert_eq!(switch_on(cx, switch), Some(false), "restored");
    assert_eq!(
        trust_failure(cx, TrustAgent::Antigravity).as_deref(),
        Some("Could not load or save Antigravity trust settings: fixture trust save refused")
    );
    assert_eq!(preference_work(cx), None);
    assert_eq!(focused_id(cx).as_deref(), Some(switch));

    // The refusal has redrawn the switch off. Raw Space arrives before presentation. The keys helper presents first.
    cx.simulate_keystrokes("space");
    settle(cx);
    assert_eq!(sent(&mut helm), [], "Space against the visible on state");
    assert_eq!(focused_id(cx).as_deref(), Some(switch));
    keys(cx, "space");
    let (retry, body) = one_put(&mut helm, TRUST_PATHS[4]);
    assert_eq!(body, json!({ "enabled": true }));
    helm.reply(retry, 204, None);
    settle(cx);
    assert_eq!(switch_on(cx, switch), Some(true), "saved on retry");
}

/// Every agent's trust switch says which launches it covers, both in the help on its page and in the description a
/// screen reader gives with the switch (R-ZASES).
///
/// The switch lets a repository's hooks and commands run unasked. An earlier shortening of the help said that restarting
/// always keeps a session's trust choice and that every sandbox trusts its folder, so someone could turn the switch on
/// and use Restart with on a session they meant to leave untrusted.
///
/// Specified: each agent's page states four things. The switch covers agent launches and not Command launches, on
/// local hosts, SSH hosts and sandboxes created with Add host. It names the launches it covers, agent requests
/// included, and warns that an automatically approved agent can choose any folder. A session's own sandbox or container
/// trusts its folder whatever the switch says. Plain Restart and a Replace in the app that reuses the saved command
/// keep the saved choice. Claude's page must confine those exceptions to terminal Claude.
#[gpui::test]
fn every_trust_switch_says_which_launches_it_covers(cx: &mut TestAppContext) {
    let disclosures = [
        "The switch applies to agent launches, not Command launches, on local hosts, SSH hosts, and sandboxes you created with \
         Add host.",
        "That includes New session, Clone, Restart with, Replace with, Replace as guarded instead, and sessions an \
         agent asks to start. An agent whose requests are approved automatically can choose any folder, and this switch applies there \
         without asking you.",
        "A session in its own sandbox or container trusts its folder automatically, even with this switch off.",
        "Plain Restart and a Replace in the app that reuses the saved command keep the session's saved trust choice.",
    ];
    let (mut helm, cx, gear) = open_rail(cx, &Preferences::default());
    for agent in TrustAgent::ALL {
        open_trust_at(&mut helm, cx, &gear, agent);
        let scope: &[&str] = match agent {
            TrustAgent::Claude => &[
                "These rules cover terminal Claude Code only. The switch applies to agent launches",
                "Claude (Farhelm) can't ask about folder trust, so it requires this switch on every start",
                "That includes Restart, Replace, and sessions an agent asks to start. An agent whose requests are approved automatically can choose any folder without asking you.",
                "Claude (Farhelm) runs only on local and SSH hosts, outside sandboxes and containers.",
            ],
            // The other flags answer one launch. Someone turning this on has to know Grok keeps the answer.
            TrustAgent::Grok => &[
                "Grok then trusts the folder, or the whole git repository it belongs to, and remembers that choice.",
                "Once trusted this way, a folder or git repository stays trusted in Grok after the session ends and \
                 when you run Grok outside Farhelm, even if you turn this switch off later. To remove trust, run \
                 /hooks-untrust in Grok. For a new managed checkout, Farhelm tries to remove that trust when the \
                 checkout moves to the trash.",
            ],
            TrustAgent::Codex | TrustAgent::Muse | TrustAgent::Pi | TrustAgent::Antigravity => &[],
        };
        for disclosure in disclosures.into_iter().chain(scope.iter().copied()) {
            assert!(
                accessible_help_contains(cx, disclosure),
                "{agent:?}'s page lacks: {disclosure}"
            );
            assert!(
                agent.switch_description().contains(disclosure),
                "{agent:?}'s switch description lacks: {disclosure}"
            );
        }
        keys(cx, "escape");
    }
}

/// Claude's failed read keeps its switch unavailable and explains the refusal. Codex's independent read still
/// supplies a usable switch when its page is opened.
#[gpui::test]
fn a_failed_trust_read_leaves_the_switch_unavailable_with_its_reason(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let reads = show_agent_trust(&mut helm, cx);
    helm.reply(reads[0].0, 503, Some(json!("fixture trust read refused")));
    settle(cx);
    click(cx, TrustAgent::Claude.id());
    assert_eq!(sent(&mut helm), [], "no toggle over an unknown choice");
    assert_eq!(
        trust_failure(cx, TrustAgent::Claude).as_deref(),
        Some("Could not load or save Claude trust settings: fixture trust read refused")
    );
    click_section(cx, Section::Agent(LaunchHarness::Codex));
    let reads = sent_reads(&mut helm);
    answer_trust(&mut helm, &reads, true, cx);
    assert_eq!(switch_on(cx, TrustAgent::Codex.id()), Some(true));
}

/// A read answers only the opening it was sent for: a slow reply from an earlier opening must not fill in a newer one,
/// which has its own read in flight. Each opening is a dialog of its own, so this guards against trust state shared
/// between openings. Close Settings while Claude's read is out, reopen the page, then answer in order. The closed
/// page's reply leaves the new switch unavailable until its own reply arrives.
#[gpui::test]
fn a_trust_read_reaches_only_the_opening_it_was_sent_for(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let first = show_agent_trust(&mut helm, cx);
    keys(cx, "escape");
    let second = show_agent_trust(&mut helm, cx);
    assert_eq!(second.len(), 1, "the new opening reads again");
    answer_trust(&mut helm, &first, true, cx);
    assert_eq!(
        switch_on(cx, TrustAgent::Claude.id()),
        Some(false),
        "the old answer reached nobody"
    );
    click(cx, TrustAgent::Claude.id());
    assert_eq!(sent(&mut helm), [], "and the switch is still unknown");
    answer_trust(&mut helm, &second, true, cx);
    assert_eq!(switch_on(cx, TrustAgent::Claude.id()), Some(true));
}

/// R-FX96Y: a hint's Don't show again "stores a shared dismissal, reversible beside the switch". The hint switches are
/// Each agent's hint switch uses the same pushed dismissal as its band. Codex's switch starts on and a toggle writes
/// just Codex's dismissal. Antigravity's switch on its own page follows an independent dismissal pushed later.
#[gpui::test]
fn the_hint_switches_are_the_shared_dismissals_inverted(cx: &mut TestAppContext) {
    let (mut helm, cx, gear) = open_rail(cx, &Preferences::default());
    open_trust_at(&mut helm, cx, &gear, TrustAgent::Codex);
    assert_eq!(switch_on(cx, Choice::ShowCodexTrustHint.id()), Some(true));
    assert!(!drawn(cx, Choice::ShowClaudeTrustHint.id()));
    keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(Choice::ShowCodexTrustHint.id())
    );
    keys(cx, "space");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "codex_trust_hint_dismissed": true }));
    helm.reply(id, 204, None);
    settle(cx);
    click_section(cx, Section::Agent(LaunchHarness::Antigravity));
    let reads = sent_reads(&mut helm);
    answer_trust(&mut helm, &reads, false, cx);
    assert_eq!(
        switch_on(cx, Choice::ShowAntigravityTrustHint.id()),
        Some(true)
    );
    push(
        &mut helm,
        &Preferences {
            antigravity_trust_hint_dismissed: Some(true),
            ..Preferences::default()
        },
        cx,
    );
    assert_eq!(
        switch_on(cx, Choice::ShowAntigravityTrustHint.id()),
        Some(false)
    );
}

/// The trust hint opens Antigravity's own page and waits for its switch to become available before taking focus.
/// The unread trust switch and the unreadable hook switch report no saved off value. A failed hook read must not
/// interfere with trust's focus handoff. Escape returns focus to where it was when Settings opened, not to the button
/// it names, which did not hold focus then (R-DK175).
#[gpui::test]
fn the_trust_hint_entry_point_focuses_its_agents_switch_once_known(cx: &mut TestAppContext) {
    let (mut helm, cx, gear) = open_rail(cx, &Preferences::default());
    assert!(
        !focused(cx, &gear),
        "the premise: the opening button does not hold focus"
    );
    let before = focused_id(cx);
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        super::open_at_agent_trust(TrustAgent::Antigravity, &gear, &mark, window, cx);
    });
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Antigravity"));
    assert!(
        dialog_holds_focus(cx),
        "the dialog itself holds focus while the reads are out"
    );
    assert_switch_unavailable(
        cx,
        TrustAgent::Antigravity.id(),
        TrustAgent::Antigravity.label(),
    );
    let reads = sent_reads(&mut helm);
    let [(trust, trust_path), (hook, hook_path)] = reads.as_slice() else {
        panic!("expected Antigravity's trust and hook reads: {reads:?}");
    };
    assert_eq!(trust_path, TRUST_PATHS[4]);
    assert_eq!(hook_path, "/api/agent-hook-setup/antigravity");
    helm.reply(
        *trust,
        200,
        Some(json!({ "enabled": false, "hint_dismissed": false })),
    );
    helm.reply(*hook, 503, Some(json!("fixture hook read refused")));
    settle(cx);
    assert_switch_unavailable(
        cx,
        crate::hook_setup::HookAgent::Antigravity.id(),
        super::hook_settings::LABEL,
    );
    let switch = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(TrustAgent::Antigravity.id()))
        .expect("the trust read kept the switch visible");
    assert_eq!(
        (switch.role, switch.toggled),
        (Some(Role::Switch), Some(Toggled::False))
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(TrustAgent::Antigravity.id())
    );
    assert!(
        shows_whole(cx, TrustAgent::Antigravity.id(), DIALOG_BODY),
        "the move scrolled Antigravity's switch into view: {:?} in {:?}",
        bounds(cx, TrustAgent::Antigravity.id()),
        bounds(cx, DIALOG_BODY)
    );
    keys(cx, "escape");
    assert!(!any_open(cx), "the premise: Escape closed Settings");
    assert_eq!(
        focused_id(cx),
        before,
        "closing returned focus where it was, not to the button, which nothing focused before Settings opened"
    );
}

/// Whether the control drawn under `id` (a switch, a button) is available, which an unavailable one shows by taking
/// no focus; `None` when it is not drawn.
pub(super) fn available(cx: &mut VisualTestContext, id: &str) -> Option<bool> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .map(|node| node.flags.focusable)
}

/// Adapters can infer off from the switch role alone. While the value is unknown, expose its name and unavailability
/// as text and keep it out of keyboard navigation.
fn assert_switch_unavailable(cx: &mut VisualTestContext, id: &str, label: &str) {
    let node = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("unavailable switch {id} is drawn"));
    let unavailable = format!("{label}. Unavailable.");
    assert_eq!((node.role, node.toggled), (Some(Role::Label), None), "{id}");
    assert_eq!(node.label.as_deref(), Some(unavailable.as_str()), "{id}");
    assert_eq!(node.value.as_deref(), Some(unavailable.as_str()), "{id}");
    assert!(!node.flags.focusable, "{id}");
}

/// Whether the topmost dialog itself (its container, not a control in it) holds focus.
fn dialog_holds_focus(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        layers::top_container(window, cx).is_some_and(|container| container.is_focused(window))
    })
}

/// R-V4P1S: a result that arrives after the user moved on moves no focus. The handover waits on a
/// read, and the user may tab away first; taking focus back then would yank it from where they put it. Specified:
/// opened for Codex, with the dialog itself holding focus while the reads are out, a Tab moves focus into the dialog;
/// once the reads answer, focus stays where the Tab put it and Codex's switch does not take it.
#[gpui::test]
fn a_trust_read_that_answers_after_the_user_moved_on_moves_no_focus(cx: &mut TestAppContext) {
    let (mut helm, cx, gear) = open_rail(cx, &Preferences::default());
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        super::open_at_agent_trust(TrustAgent::Codex, &gear, &mark, window, cx);
    });
    settle(cx);
    assert!(
        dialog_holds_focus(cx),
        "the premise: the dialog waits for the read"
    );
    let reads = sent_reads(&mut helm);
    keys(cx, "tab");
    let moved_to = focused_id(cx);
    assert!(
        moved_to.is_some() && !dialog_holds_focus(cx),
        "the premise: the Tab moved focus to a control: {moved_to:?}"
    );
    answer_trust(&mut helm, &reads, false, cx);
    assert_eq!(
        available(cx, TrustAgent::Codex.id()),
        Some(true),
        "the premise: the reads answered and Codex's switch is drawn available"
    );
    assert_eq!(
        focused_id(cx),
        moved_to,
        "focus stays where the user put it"
    );
    assert_ne!(focused_id(cx).as_deref(), Some(TrustAgent::Codex.id()));
}

/// R-8E0C9 counts any click inside Farhelm as moving on, also one that leaves focus where it was:
/// Settings keeps focus on the dialog when the user clicks its empty space or its words. Only the mark taken at the
/// hint's click tells that click apart from no input at all, so this pins the handover's mark check (the Tab test
/// would still pass without it, since a Tab also takes focus off the dialog). Specified: opened for Codex, a click on
/// the section's heading leaves the dialog itself holding focus; once the reads answer, the dialog still holds focus
/// and Codex's switch does not take it.
#[gpui::test]
fn a_click_that_leaves_focus_on_the_dialog_still_stops_the_trust_handover(cx: &mut TestAppContext) {
    let (mut helm, cx, gear) = open_rail(cx, &Preferences::default());
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        super::open_at_agent_trust(TrustAgent::Codex, &gear, &mark, window, cx);
    });
    settle(cx);
    let reads = sent_reads(&mut helm);
    click(cx, "settings-heading");
    assert!(
        dialog_holds_focus(cx),
        "the premise: the click left the dialog itself holding focus"
    );
    answer_trust(&mut helm, &reads, false, cx);
    assert_eq!(
        available(cx, TrustAgent::Codex.id()),
        Some(true),
        "the premise: the reads answered and Codex's switch is drawn available"
    );
    assert!(dialog_holds_focus(cx), "focus stayed on the dialog");
    assert_ne!(focused_id(cx).as_deref(), Some(TrustAgent::Codex.id()));
}

/// The dialog keeps each agent's state at the agent's number (`TrustAgent::index`), and draws the section in
/// `TrustAgent::ALL`'s order; the two are written separately, so a reordering of one would draw an agent with another's
/// state. Specified: each agent in `ALL` sits at its own number.
#[test]
fn trust_agents_are_listed_at_their_own_numbers() {
    for (place, agent) in TrustAgent::ALL.iter().enumerate() {
        assert_eq!(agent.index(), place, "{agent:?}");
    }
}

// ---- Checkouts -----------------------------------------------------------------------------------------------------

/// Which of Checkouts' two text fields.
#[derive(Clone, Copy)]
pub(super) enum Field {
    Folder,
    PostClone,
}

impl Field {
    /// The field's selector, which a click focuses it through.
    fn selector(self) -> &'static str {
        match self {
            Field::Folder => "checkout-folder",
            Field::PostClone => "checkout-post-clone",
        }
    }

    fn path(self) -> &'static str {
        match self {
            Field::Folder => "/api/checkout-root",
            Field::PostClone => "/api/checkout-post-clone",
        }
    }
}

/// The open dialog's Checkouts field `field`.
fn entity(cx: &mut VisualTestContext, field: Field) -> Entity<super::CheckoutField> {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<super::SettingsDialog>(cx);
        let dialog = dialog.expect("the premise: Settings is open");
        let fields = dialog.read(cx).checkout_fields.as_ref();
        let fields = fields.expect("the premise: Checkouts was shown");
        match field {
            Field::Folder => fields.folder.clone(),
            Field::PostClone => fields.post_clone.clone(),
        }
    })
}

/// The text in the open dialog's Checkouts field.
pub(super) fn text(cx: &mut VisualTestContext, field: Field) -> String {
    let entity = entity(cx, field);
    cx.update(|_, cx| entity.read(cx).text(cx))
}

/// The command editor and the checkout disclosure can each hold a selection. Copy follows
/// the latest selection, even when focus never leaves the editor and the draft is unsaved.
#[test]
fn copying_checkout_help_after_selecting_the_command() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
        show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
        type_into(cx, Field::PostClone, "make");
        test_support::select_all_text(cx);
        copy_key_counts(cx, "make");
        let help = "settings-checkout-spare-help";
        into_view(cx, help);
        select_help(cx, help);
        copy_menu_counts(cx, super::checkouts::SPARE_HELP);
        copy_key_counts(cx, super::checkouts::SPARE_HELP);
        let editor = entity(cx, Field::PostClone);
        assert!(cx.update(|window, cx| editor.read(cx).focused(window, cx)));
        test_support::select_all_text(cx);
        copy_key_counts(cx, "make");
        copy_menu_counts(cx, "make");
        assert_eq!(text(cx, Field::PostClone), "make");
        assert!(sent(&mut helm).is_empty());
    });
}

/// Click `field` and type `typed` into it. A footer action can scroll the field out of view, so bring
/// it back first and verify the click focused it even when the field won't accept the input.
fn type_into(cx: &mut VisualTestContext, field: Field, typed: &str) {
    into_view(cx, field.selector());
    click(cx, field.selector());
    let entity = entity(cx, field);
    let focused = cx.update(|window, cx| entity.read(cx).focused(window, cx));
    assert!(focused, "the premise: the click put focus in the field");
    cx.simulate_input(typed);
    test_support::check(cx);
}

/// Scroll to the switch first. A click below the footer would make even a broken disabled switch appear inert.
fn click_spare(cx: &mut VisualTestContext) {
    into_view(cx, super::checkouts::SPARE_ID);
    click(cx, super::checkouts::SPARE_ID);
}

/// The reads Checkouts sends when first shown, by route: the folder's, the command's and the spare switch's.
const CHECKOUT_READS: [&str; 3] = [
    "/api/checkout-root",
    "/api/checkout-post-clone",
    "/api/checkout-spare",
];

/// Open Settings, show Checkouts and answer its three reads with `root`, `command` and `spare`.
pub(super) fn show_checkouts(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    root: Value,
    command: Value,
    spare: bool,
) {
    show_checkout_replies(
        helm,
        cx,
        json!({"root": root}),
        json!({"command": command}),
        spare,
    );
}

/// Supply each GET body as a whole so the fixture can distinguish a helm advertising
/// compare-on-save from one predating it.
fn show_checkout_replies(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    folder_reply: Value,
    command_reply: Value,
    spare: bool,
) {
    open_settings(cx);
    click_section(cx, Section::Checkouts);
    let reads = sent_reads(helm);
    let paths: Vec<&str> = reads.iter().map(|(_, path)| path.as_str()).collect();
    assert_eq!(
        paths, CHECKOUT_READS,
        "the premise: Checkouts read its routes"
    );
    helm.reply(reads[0].0, 200, Some(folder_reply));
    helm.reply(reads[1].0, 200, Some(command_reply));
    helm.reply(reads[2].0, 200, Some(json!({ "enabled": spare })));
    settle(cx);
}

/// The one command sent since the last call, which must be a `PUT` of `path`: its id and body.
fn one_put(helm: &mut FakeHelm, path: &str) -> (u64, Value) {
    let sent = sent(helm);
    assert_eq!(sent.len(), 1, "one command was sent: {sent:?}");
    assert_eq!((sent[0].method, sent[0].path.as_str()), (Method::Put, path));
    (sent[0].id, sent[0].body.clone().unwrap_or_default())
}

/// From an open Settings that has not shown Checkouts yet, show Checkouts (its reads answered) and type a post-clone
/// command, leaving an unsaved draft there.
pub(super) fn type_a_checkout_draft(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    load_empty_checkouts(helm, cx);
    fill(cx, Field::PostClone.selector(), "make setup");
}

/// Show Checkouts for the first time in an already open Settings. Leave other pages' editors intact.
pub(super) fn load_empty_checkouts(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    click_section(cx, Section::Checkouts);
    let reads = sent_reads(helm);
    let paths: Vec<&str> = reads.iter().map(|(_, path)| path.as_str()).collect();
    assert_eq!(
        paths, CHECKOUT_READS,
        "the premise: Checkouts read its routes"
    );
    helm.reply(reads[0].0, 200, Some(json!({ "root": null })));
    helm.reply(reads[1].0, 200, Some(json!({ "command": null })));
    helm.reply(reads[2].0, 200, Some(json!({ "enabled": true })));
    settle(cx);
}

/// Press Close over an unsaved draft and check that it asks ("Save changes before closing?"), leaving the question
/// open.
pub(super) fn ask_to_close_over_a_draft(cx: &mut VisualTestContext) {
    click(cx, "settings-close");
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Save changes before closing?"),
        "the premise: the draft makes Close ask"
    );
}

/// Start a closing Save and leave it in flight: [`type_a_checkout_draft`], then Close and the question's Save. Returns
/// the Save's `PUT`, unanswered, so a test can act in Settings, which stays usable meanwhile, before the close finishes
/// ([`finish_a_closing_checkout_save`]).
pub(super) fn start_a_closing_checkout_save(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
) -> u64 {
    type_a_checkout_draft(helm, cx);
    ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    one_put(helm, Field::PostClone.path()).0
}

/// Press an eligible editor Save on both sides of the redraw that makes it busy. The old handler must check
/// the live loop, and the busy button must still accept focus. Leave Checkouts unanswered for the caller.
pub(super) fn press_save_during_page_save(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    id: &'static str,
) -> u64 {
    test_support::show_next_frame(cx);
    assert_eq!(available(cx, id), Some(true));
    let at = test_support::center(cx, id);
    cx.update(|window, cx| {
        let dialog = layers::last_opened::<super::SettingsDialog>(cx).unwrap();
        dialog.update(cx, |dialog, cx| dialog.start_checkout_loop(window, cx));
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    let save = one_put(helm, Field::PostClone.path()).0;
    reach(cx, id);
    keys(cx, "enter");
    click(cx, id);
    assert_eq!(sent(helm), [], "the editor must wait for Checkouts");
    save
}

/// The custom agent footer must respect the page save even though it has its own actions. Discard remains available,
/// and once the write finishes a fresh press must still send the command the user typed.
#[gpui::test]
fn custom_agent_save_waits_for_a_page_save(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail_with_example_code(cx);
    open_settings(cx);
    type_a_checkout_draft(&mut helm, cx);
    click_nav(cx, "settings-section-custom-example-code");
    fill(cx, "custom-agent-command", "~/bin/example-v2");
    let id = "custom-agent-save-custom-example-code";
    let save = press_save_during_page_save(&mut helm, cx, id);
    assert_eq!(
        available(cx, "custom-agent-discard-custom-example-code"),
        Some(true)
    );
    finish_a_closing_checkout_save(&mut helm, cx, save);
    test_support::show_next_frame(cx);
    click(cx, id);
    let (_, body) = one_command(&mut helm, Method::Put, "/api/custom-agents/example-code");
    assert_eq!(body["command"], "~/bin/example-v2");
}

/// Answer the checkout Save left out as done. Its answer sends the field's read-back,
/// which is left unanswered: the close does not wait for it.
pub(super) fn finish_a_closing_checkout_save(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    save: u64,
) {
    helm.reply(save, 204, None);
    settle(cx);
    let reads = sent_reads(helm);
    let paths: Vec<&str> = reads.iter().map(|(_, path)| path.as_str()).collect();
    assert_eq!(
        paths,
        [Field::PostClone.path()],
        "the premise: the Save was done, and only its read-back followed"
    );
}

/// The hover help of the shown page's scope label, once the pointer has rested on it for the hover delay; `None` when
/// the label has none.
fn scope_help(cx: &mut VisualTestContext) -> Option<String> {
    let scope = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("settings-page-scope"))
        .expect("every page draws its scope label");
    cx.simulate_mouse_move(scope.bounds.center(), None, gpui::Modifiers::none());
    test_support::advance(cx, layers::HOVER_DELAY);
    cx.update(|window, cx| layers::shown_tooltip(window, cx))
        .map(|shown| shown.text.to_string())
}

/// What a screen reader gets for what is drawn under `id` ([`crate::test_support::spoken`]), if anything.
pub(super) fn label_of(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .and_then(|node| crate::test_support::spoken(&node).map(str::to_owned))
}

/// These routes are helm configuration the helm does not push, so the section reads them once when it is first shown.
/// Until a read answers, the empty field must not be taken for the stored value: a Save then would clear the folder or
/// command (the old "stays locked until its initial read completes"), and the switch would claim a choice nobody read.
/// An untouched Save must write nothing, or it would put the value read at opening back over a change the command line
/// made since. Specified: Sessions reads nothing; showing Checkouts sends one GET each to the folder, command and spare
/// routes; before they answer, typing changes neither field and Save, Use default's absence aside, and the switch send
/// nothing; once answered, the fields show the stored folder and the explicitly disabled command as empty, the switch
/// shows off, an untouched Save sends nothing, and showing Hosts and Checkouts again reads nothing more.
#[gpui::test]
fn checkouts_reads_its_routes_once_and_stays_locked_until_they_answer(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    assert_eq!(sent(&mut helm), [], "the premise: Sessions reads nothing");
    click(cx, section_button(Section::Checkouts));
    assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    let reads = sent_reads(&mut helm);
    let paths: Vec<&str> = reads.iter().map(|(_, path)| path.as_str()).collect();
    assert_eq!(paths, CHECKOUT_READS);

    type_into(cx, Field::Folder, "typed early");
    type_into(cx, Field::PostClone, "typed early");
    assert_eq!(text(cx, Field::Folder), "", "read-only until read");
    assert_eq!(text(cx, Field::PostClone), "", "read-only until read");
    assert!(!drawn(cx, CHECKOUTS_SAVE));
    assert_switch_unavailable(
        cx,
        super::checkouts::SPARE_ID,
        super::checkouts::SPARE_LABEL,
    );
    click_spare(cx);
    assert_eq!(sent(&mut helm), [], "nothing saves before the reads answer");

    helm.reply(reads[0].0, 200, Some(json!({ "root": "~/stored" })));
    helm.reply(reads[1].0, 200, Some(json!({ "command": "" })));
    helm.reply(reads[2].0, 200, Some(json!({ "enabled": false })));
    settle(cx);
    assert_eq!(text(cx, Field::Folder), "~/stored");
    assert_eq!(
        text(cx, Field::PostClone),
        "",
        "a disabled command shows empty"
    );
    assert_eq!(switch_on(cx, super::checkouts::SPARE_ID), Some(false));
    assert!(!drawn(cx, CHECKOUTS_SAVE), "unchanged fields have no Save");
    click(cx, section_button(Section::Hosts));
    click(cx, section_button(Section::Checkouts));
    assert_eq!(sent(&mut helm), [], "read once per opening");
}

/// R-GG4C8: checkout Settings "save each field explicitly" and "clear on all-whitespace save"; the old field also
/// trimmed the folder it sent, and read the route again after a save so the field showed what the helm stored rather
/// than what was typed. The save is work under the preference row's key like every Settings save. Specified: typing
/// "  ~/edited  " and Save sends `PUT /api/checkout-root` with `{"root": "~/edited"}` while the preference row's key
/// holds a save, Save reads "Saving…" and the field takes no typing; the helm's done reply sends one GET of the route
/// and shows "Checkout folder saved", and its answer shows "~/edited"; typing hides the saved line, and Discard puts
/// "~/edited" back without it, since it would read as though the discarded text had been saved; emptying the field and
/// Save sends `{"root": null}`.
#[gpui::test]
fn the_folder_saves_an_edited_draft_trimmed_and_reads_it_back(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    type_into(cx, Field::Folder, "  ~/edited  ");
    click(cx, CHECKOUTS_SAVE);
    let (id, body) = one_put(&mut helm, Field::Folder.path());
    assert_eq!(body, json!({ "root": "~/edited" }));
    assert_eq!(preference_work(cx), Some(Work::Save));
    assert!(painted(cx).contains("Saving…"));
    // Typed into the field itself (Save holds focus after its click). The field is read-only, and the draft would put
    // back an edit that got in anyway, so this pins the visible rule, not which of the two guards held.
    type_into(cx, Field::Folder, "x");
    assert_eq!(
        text(cx, Field::Folder),
        "  ~/edited  ",
        "read-only while saving"
    );

    helm.reply(id, 204, None);
    settle(cx);
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1, "one read back: {reads:?}");
    assert_eq!(reads[0].1, Field::Folder.path());
    assert!(drawn(cx, "checkout-folder-saved"));
    helm.reply(reads[0].0, 200, Some(json!({ "root": "~/edited" })));
    settle(cx);
    assert_eq!(text(cx, Field::Folder), "~/edited");
    assert_eq!(
        label_of(cx, "checkout-folder-saved").as_deref(),
        Some("Checkout folder saved")
    );

    type_into(cx, Field::Folder, "/x");
    assert!(
        !drawn(cx, "checkout-folder-saved"),
        "an edit hides the line"
    );
    click(cx, "settings-footer-discard-checkouts");
    assert_eq!(text(cx, Field::Folder), "~/edited");
    assert!(
        !drawn(cx, "checkout-folder-saved"),
        "Discard does not bring it back"
    );
    type_into(cx, Field::Folder, "/x");
    let erase = vec!["backspace"; text(cx, Field::Folder).chars().count()].join(" ");
    keys(cx, &erase);
    assert_eq!(
        text(cx, Field::Folder),
        "",
        "the premise: the field is empty"
    );
    click(cx, CHECKOUTS_SAVE);
    let (_, body) = one_put(&mut helm, Field::Folder.path());
    assert_eq!(body, json!({ "root": null }), "an empty folder clears it");
}

/// Unlike the older helm in `show_checkouts`, advertise comparison on both fields so a write
/// has to carry the exact value the editor last read, including null.
fn show_guarded_checkouts(helm: &mut FakeHelm, cx: &mut VisualTestContext, command: Value) {
    show_checkout_replies(
        helm,
        cx,
        json!({"root": null, "compare_on_save": true}),
        json!({"command": command, "compare_on_save": true}),
        true,
    );
}

/// A relative path needs a correction. Keep it and the helm's reason through reload and a section
/// switch. With the folder still unset, correcting it and pressing Save suffices.
#[gpui::test]
fn a_refused_folder_keeps_its_draft_and_reason_across_sections(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    type_into(cx, Field::Folder, "relative-folder");
    click(cx, CHECKOUTS_SAVE);
    let (id, body) = one_put(&mut helm, Field::Folder.path());
    assert_eq!(body, json!({"root": "relative-folder"}));
    let reason = "fixture: not the relative path 'relative-folder'";
    helm.reply(id, 400, Some(json!(reason)));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, Field::Folder.path());
    for reloaded in [false, true] {
        if reloaded {
            helm.reply(read, 200, Some(json!({ "root": null })));
            settle(cx);
        }
        click_section(cx, Section::Sessions);
        assert_eq!(
            checkouts_row(cx).as_deref(),
            Some("Checkouts (unsaved changes)")
        );
        click_section(cx, Section::Checkouts);
        assert_eq!(text(cx, Field::Folder), "relative-folder");
        assert_eq!(
            label_of(cx, "checkout-folder-error").as_deref(),
            Some(reason)
        );
        assert!(!drawn(cx, "checkout-folder-saved"));
    }
    assert_eq!(sent(&mut helm), [], "no automatic retry");
    fill(cx, Field::Folder.selector(), "~/relative-folder");
    click(cx, CHECKOUTS_SAVE);
    let (save, body) = one_put(&mut helm, Field::Folder.path());
    assert_eq!(body, json!({"root": "~/relative-folder"}));
    helm.reply(save, 204, None);
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, Field::Folder.path());
    helm.reply(read, 200, Some(json!({"root": "~/relative-folder"})));
    settle(cx);
    assert_eq!(text(cx, Field::Folder), "~/relative-folder");
    assert!(!drawn(cx, "checkout-folder-error"));
    assert!(drawn(cx, "checkout-folder-saved"));
    assert!(!drawn(cx, CHECKOUTS_SAVE));
}

/// Keep Save in the tab order during a refusal. A real press must leave the helm idle.
fn assert_checkout_save_busy(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    assert!(
        frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some(CHECKOUTS_SAVE) && node.disabled)
    );
    click(cx, CHECKOUTS_SAVE);
    assert_eq!(sent(helm), []);
}

/// Validation can fail before the helm compares the base. Even a 400 needs a comparison if
/// the folder changed. Discarding that field must leave the queued command alone.
#[gpui::test]
fn a_refused_folder_stops_the_page_save_before_the_command(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_guarded_checkouts(&mut helm, cx, Value::Null);
    fill(cx, Field::Folder.selector(), "relative");
    fill(cx, Field::PostClone.selector(), "make setup");
    click(cx, CHECKOUTS_SAVE);
    let (save, body) = one_put(&mut helm, Field::Folder.path());
    assert_eq!(body, json!({"root": "relative", "expected": null}));
    click_section(cx, Section::Sessions);
    helm.reply(save, 400, Some(json!("absolute path required")));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, Field::Folder.path());
    helm.reply(
        read,
        200,
        Some(json!({"root": "~/current", "compare_on_save": true})),
    );
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    assert_eq!(
        checkouts_row(cx).as_deref(),
        Some("Checkouts (unsaved changes)")
    );
    assert_eq!(
        sent(&mut helm),
        [],
        "the command did not follow the refusal"
    );

    ask_to_close_over_a_draft(cx);
    assert!(painted(cx).contains("Checkout settings"));
    click(cx, "prompt-confirm");
    assert!(any_open(cx));
    assert_eq!(
        sent(&mut helm),
        [],
        "closing Save cannot approve the new base"
    );
    assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    assert_eq!(text(cx, Field::Folder), "relative");
    assert_eq!(text(cx, Field::PostClone), "make setup");
    assert!(
        label_of(cx, "checkout-folder-comparison")
            .unwrap()
            .contains("~/current")
    );
    assert_checkout_save_busy(&mut helm, cx);
    assert_card_discard(cx, "checkout-folder-discard", true);
    into_view(cx, "checkout-folder-discard");
    click(cx, "checkout-folder-discard");
    assert_eq!(text(cx, Field::Folder), "~/current");
    assert_eq!(text(cx, Field::PostClone), "make setup");
    assert_eq!(sent(&mut helm), [], "Discard never resumes the sequence");
    click(cx, CHECKOUTS_SAVE);
    let (_, body) = one_put(&mut helm, Field::PostClone.path());
    assert_eq!(body, json!({"command": "make setup", "expected": null}));
}

/// Unset and explicitly disabled both look empty. Each change between them requires a fresh
/// decision, including after Retry. The PUTs pin the distinction and the exact script bytes.
#[gpui::test]
fn a_stale_post_clone_save_waits_for_a_fresh_base_before_editing_again(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_guarded_checkouts(&mut helm, cx, json!(""));
    assert_eq!(
        text(cx, Field::PostClone),
        "",
        "explicit disable shows empty"
    );
    let draft = "  echo one\n  echo two  ";
    type_into(cx, Field::PostClone, "  echo one");
    keys(cx, "enter");
    cx.simulate_input("  echo two  ");
    assert_eq!(text(cx, Field::PostClone), draft);
    click(cx, CHECKOUTS_SAVE);
    let (id, body) = one_put(&mut helm, Field::PostClone.path());
    assert_eq!(body, json!({ "command": draft, "expected": "" }));
    let reason = "This checkout setting changed elsewhere.";
    helm.reply(id, 409, Some(json!(reason)));
    settle(cx);
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].1, Field::PostClone.path());
    type_into(cx, Field::PostClone, "typed before the reply");
    assert_eq!(text(cx, Field::PostClone), draft, "retained and read-only");
    assert_eq!(
        label_of(cx, "checkout-post-clone-error").as_deref(),
        Some(reason)
    );
    assert_checkout_save_busy(&mut helm, cx);
    assert_eq!(sent(&mut helm), []);

    helm.reply(reads[0].0, 503, Some(json!("fixture: read failed")));
    settle(cx);
    assert_eq!(
        label_of(cx, "checkout-post-clone-error").as_deref(),
        Some(reason)
    );
    assert_eq!(
        label_of(cx, "checkout-post-clone-read-error").as_deref(),
        Some("fixture: read failed")
    );
    type_into(cx, Field::PostClone, "typed after the failed read");
    assert_eq!(text(cx, Field::PostClone), draft);
    ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    assert!(any_open(cx));
    assert_eq!(
        sent(&mut helm),
        [],
        "a failed read still blocks closing Save"
    );
    assert_checkout_save_busy(&mut helm, cx);
    into_view(cx, "checkout-post-clone-retry");
    click(cx, "checkout-post-clone-retry");
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].1, Field::PostClone.path());
    helm.reply(
        reads[0].0,
        200,
        Some(json!({ "command": null, "compare_on_save": true })),
    );
    settle(cx);
    assert_eq!(text(cx, Field::PostClone), draft);
    assert_eq!(
        label_of(cx, "checkout-post-clone-error").as_deref(),
        Some(reason)
    );
    assert!(!drawn(cx, "checkout-post-clone-read-error"));
    let comparison = "checkout-post-clone-comparison";
    let keep = "checkout-post-clone-keep";
    assert_eq!(
        label_of(cx, comparison).as_deref(),
        Some(
            "Saved command: not set\nChoose Keep my edit to enable Save, or Discard to use the saved value."
        )
    );
    assert_checkout_save_busy(&mut helm, cx);
    into_view(cx, keep);
    click(cx, keep);
    assert_eq!(sent(&mut helm), [], "Keep only acknowledges this base");
    click(cx, CHECKOUTS_SAVE);
    let (save, body) = one_put(&mut helm, Field::PostClone.path());
    assert_eq!(body, json!({ "command": draft, "expected": null }));

    helm.reply(save, 409, Some(json!(reason)));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, Field::PostClone.path());
    helm.reply(
        read,
        200,
        Some(json!({"command": "", "compare_on_save": true})),
    );
    settle(cx);
    assert_eq!(
        label_of(cx, comparison).as_deref(),
        Some(
            "Saved command: disabled\nChoose Keep my edit to enable Save, or Discard to use the saved value."
        )
    );
    assert_eq!(text(cx, Field::PostClone), draft);
    assert_checkout_save_busy(&mut helm, cx);
    click(cx, "settings-footer-discard-checkouts");
    assert_eq!(text(cx, Field::PostClone), "");
    assert!(!drawn(cx, keep));
    assert!(!drawn(cx, CHECKOUTS_SAVE));
    assert_eq!(sent(&mut helm), []);
}

/// A write failure can coincide with another writer changing the script. A Keep press for the
/// previous edit cannot approve a correction, and a queued Discard cannot undo a fresh Keep.
#[gpui::test]
fn only_the_shown_comparison_can_resolve_a_refused_command(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_guarded_checkouts(&mut helm, cx, Value::Null);
    fill(cx, Field::PostClone.selector(), "make build");
    click(cx, CHECKOUTS_SAVE);
    let (save, body) = one_put(&mut helm, Field::PostClone.path());
    assert_eq!(body, json!({"command": "make build", "expected": null}));
    helm.reply(save, 503, Some(json!("write failed")));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, Field::PostClone.path());
    let stored = "make clean\n  make install";
    helm.reply(
        read,
        200,
        Some(json!({"command": stored, "compare_on_save": true})),
    );
    settle(cx);
    assert_eq!(text(cx, Field::PostClone), "make build");
    assert_eq!(
        label_of(cx, "checkout-post-clone-error").as_deref(),
        Some("write failed")
    );
    let comparison = label_of(cx, "checkout-post-clone-comparison").expect("the new script");
    assert!(
        comparison.contains("make clean")
            && comparison.contains('\n')
            && comparison.contains("  make install"),
        "{comparison:?}"
    );

    // Present the comparison, then replace the draft and deliver Keep before the new frame
    // is presented. An ordinary click would first present that frame.
    let keep = "checkout-post-clone-keep";
    let discard = "checkout-post-clone-discard";
    into_view(cx, keep);
    fill(cx, Field::PostClone.selector(), "make check");
    assert_eq!(text(cx, Field::PostClone), "make check");
    assert!(shows_whole(cx, keep, DIALOG_BODY));
    let at = test_support::center(cx, keep);
    cx.update(|window, cx| test_support::click_before_redraw(at, window, cx));
    settle(cx);
    assert!(drawn(cx, keep), "the new edit still needs a choice");
    assert_checkout_save_busy(&mut helm, cx);
    assert_eq!(sent(&mut helm), []);

    into_view(cx, discard);
    test_support::show_next_frame(cx);
    assert!(shows_whole(cx, keep, DIALOG_BODY));
    let keep_at = test_support::center(cx, keep);
    assert!(shows_whole(cx, discard, DIALOG_BODY));
    let discard_at = test_support::center(cx, discard);
    cx.update(|window, cx| {
        test_support::click_before_redraw(keep_at, window, cx);
        test_support::click_before_redraw(discard_at, window, cx);
    });
    settle(cx);
    assert!(!drawn(cx, keep));
    assert_eq!(text(cx, Field::PostClone), "make check");
    assert_eq!(sent(&mut helm), [], "neither action saves");
    click(cx, CHECKOUTS_SAVE);
    let (_, body) = one_put(&mut helm, Field::PostClone.path());
    assert_eq!(body, json!({"command": "make check", "expected": stored}));
}

/// R-GG4C8: "The command field keeps all other spacing and newlines", only "an all-whitespace field" clears it, and
/// Enter in the multi-line field types a line break rather than saving. A command is executable text, so a client that
/// trimmed it or dropped a line would change what runs in every new checkout. Specified: a command typed as two lines
/// with leading and trailing spaces (Enter between them) is sent verbatim in `PUT /api/checkout-post-clone`, and the
/// helm's done reply reads the route back and shows "Post-clone command saved"; in a later opening, a field of spaces
/// and a line break sends `{"command": null}`.
#[gpui::test]
fn the_post_clone_command_keeps_its_spacing_and_only_all_whitespace_clears_it(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    type_into(cx, Field::PostClone, "  printf 'first'");
    keys(cx, "enter");
    cx.simulate_input("printf 'second'  ");
    let chosen = "  printf 'first'\nprintf 'second'  ";
    assert_eq!(text(cx, Field::PostClone), chosen);
    click(cx, CHECKOUTS_SAVE);
    let (id, body) = one_put(&mut helm, Field::PostClone.path());
    assert_eq!(body, json!({ "command": chosen }));
    helm.reply(id, 204, None);
    settle(cx);
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1, "one read back: {reads:?}");
    helm.reply(reads[0].0, 200, Some(json!({ "command": chosen })));
    settle(cx);
    assert_eq!(
        label_of(cx, "checkout-post-clone-saved").as_deref(),
        Some("Post-clone command saved")
    );

    keys(cx, "escape");
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    type_into(cx, Field::PostClone, "  ");
    keys(cx, "enter");
    cx.simulate_input(" ");
    assert_eq!(text(cx, Field::PostClone), "  \n ", "the premise");
    click(cx, CHECKOUTS_SAVE);
    let (_, body) = one_put(&mut helm, Field::PostClone.path());
    assert_eq!(body, json!({ "command": null }));
}

/// The old field refused to save over a stored carriage return, because a browser's text area turned it into a line
/// feed before the draft saw it; GPUI Kit's multi-line field keeps it, so this port saves such a command instead (a
/// recorded deviation). This pins the premise that makes that safe: an edit keeps every carriage return the helm
/// stored. Specified: a stored `printf 'one\r\ntwo'` shows exactly, and after typing " # edited" into it, Save sends a
/// command that is the stored one with " # edited" inserted somewhere.
#[gpui::test]
fn a_stored_carriage_return_survives_an_edit(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let stored = "printf 'one\r\ntwo'";
    show_checkouts(&mut helm, cx, Value::Null, json!(stored), true);
    assert_eq!(text(cx, Field::PostClone), stored);
    type_into(cx, Field::PostClone, " # edited");
    click(cx, CHECKOUTS_SAVE);
    let (_, body) = one_put(&mut helm, Field::PostClone.path());
    let sent = body["command"].as_str().unwrap_or_default().to_owned();
    assert!(sent.contains(" # edited"), "{sent:?}");
    assert_eq!(sent.replacen(" # edited", "", 1), stored);
}

/// R-32JTB: waiting for the helm's round trip before Settings closes is accepted, so a close does not ask
/// about a save already out (which it could neither send again nor discard) and simply waits for it. Specified: Escape
/// while the folder's save is out asks nothing and keeps Settings open; the done answer sends the field's read back and
/// closes Settings.
#[gpui::test]
fn a_folder_save_in_flight_holds_settings_open_until_done(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    type_into(cx, Field::Folder, "~/survives-close");
    click(cx, CHECKOUTS_SAVE);
    let (id, _) = one_put(&mut helm, Field::Folder.path());
    keys(cx, "escape");
    assert!(!drawn(cx, "prompt"), "Escape waits for the save");
    assert!(any_open(cx));
    assert_eq!(preference_work(cx), Some(Work::Save));
    helm.reply(id, 204, None);
    settle(cx);
    assert!(!any_open(cx), "the completed save closes Settings");
    assert_eq!(preference_work(cx), None);
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].1, Field::Folder.path());
}

/// The spare switch follows Agent trust's rules: a failed read never counts as off, a flip saves at once through its
/// own route, and a refusal restores the stored choice with the helm's reason (the old "prepared checkout settings
/// preserve saved choices across reads, refusals and close"). R-A4C2C also has the help link "the full earlier-clone
/// caveats". Specified: a refused read leaves the switch taking no click and shows the switch's label with the
/// helm's words. In a new opening with the switch on, the documentation link is drawn as a link and copying the
/// disclosure leaves the switch alone. A click sends `PUT /api/checkout-spare` with `{"enabled": false}` under
/// the preference row's key and shows off while the save is in flight. The helm's refusal shows on again with the
/// reason. The next click succeeds and leaves the switch off.
#[gpui::test]
fn the_spare_switch_saves_through_its_route_and_a_refusal_restores_it(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, section_button(Section::Checkouts));
    let reads = sent_reads(&mut helm);
    let paths: Vec<&str> = reads.iter().map(|(_, path)| path.as_str()).collect();
    assert_eq!(
        paths, CHECKOUT_READS,
        "the premise: Checkouts read its routes"
    );
    helm.reply(reads[0].0, 200, Some(json!({ "root": null })));
    helm.reply(reads[1].0, 200, Some(json!({ "command": null })));
    helm.reply(reads[2].0, 503, Some(json!("fixture spare read refused")));
    settle(cx);
    assert_switch_unavailable(
        cx,
        super::checkouts::SPARE_ID,
        super::checkouts::SPARE_LABEL,
    );
    click_spare(cx);
    assert_eq!(sent(&mut helm), [], "no toggle over an unknown choice");
    assert_eq!(
        label_of(cx, super::checkouts::SPARE_ERROR_ID).as_deref(),
        Some(
            "Could not load or save “Keep a checkout ready for faster launches”: fixture spare read refused"
        )
    );

    keys(cx, "escape");
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    let link = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(super::checkouts::SPARE_DOCS_ID))
        .map(|node| (node.role, node.label.map(|label| label.to_string())));
    assert_eq!(
        link,
        Some((
            Some(Role::Link),
            Some("How cached checkouts differ from a fresh clone ↗".to_owned())
        ))
    );
    let paragraph = "settings-checkout-spare-help";
    into_view(cx, paragraph);
    copy_consent_help(&mut helm, cx, paragraph, super::checkouts::SPARE_HELP);
    click_spare(cx);
    let (id, body) = one_put(&mut helm, "/api/checkout-spare");
    assert_eq!(body, json!({ "enabled": false }));
    assert_eq!(preference_work(cx), Some(Work::Save));
    assert_eq!(
        switch_on(cx, super::checkouts::SPARE_ID),
        Some(false),
        "pending"
    );
    helm.reply(id, 503, Some(json!("fixture spare save refused")));
    settle(cx);
    assert_eq!(
        switch_on(cx, super::checkouts::SPARE_ID),
        Some(true),
        "restored"
    );
    assert_eq!(
        label_of(cx, super::checkouts::SPARE_ERROR_ID).as_deref(),
        Some(
            "Could not load or save “Keep a checkout ready for faster launches”: fixture spare save refused"
        )
    );
    click_spare(cx);
    let (id, _) = one_put(&mut helm, "/api/checkout-spare");
    helm.reply(id, 204, None);
    settle(cx);
    assert_eq!(
        switch_on(cx, super::checkouts::SPARE_ID),
        Some(false),
        "saved"
    );
}

/// The spare switch starts background clones through the user's login shell, so a Space meant for the value on screen
/// must not save the other one when a refusal flips the switch first (R-G9KB0). Specified: read on, Space turns it off;
/// the helm refuses, and a Space before the restored on is on screen sends nothing, while one after it saves `false`
/// again.
#[gpui::test]
fn space_on_the_spare_switch_acts_only_on_the_value_shown(cx: &mut TestAppContext) {
    let spare = super::checkouts::SPARE_ID;
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    reach(cx, spare);
    keys(cx, "space");
    let (id, body) = one_put(&mut helm, "/api/checkout-spare");
    assert_eq!(body, json!({ "enabled": false }));
    test_support::show_next_frame(cx);
    assert_eq!(switch_on(cx, spare), Some(false), "pending, on screen");
    helm.reply(id, 503, Some(json!("fixture spare save refused")));
    settle(cx);
    assert_eq!(switch_on(cx, spare), Some(true), "restored, not on screen");
    assert_unshown_space_is_dropped(&mut helm, cx, spare);
    keys(cx, "space");
    let (_, body) = one_put(&mut helm, "/api/checkout-spare");
    assert_eq!(body, json!({ "enabled": false }));
}

/// A root view drawing one host-scoped folder field, as the host settings dialog is to (R-MQYRV).
struct HostFolder {
    root: root::Attachment,
    field: Entity<super::CheckoutField>,
    /// How many times the field raised [`super::CheckoutUpdated`], as the launcher's refresh would see it.
    updates: usize,
    _updated: gpui::Subscription,
}

impl Render for HostFolder {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = div().size_full().p(px(20.)).child(self.field.clone());
        root::wrap(content, &self.root, window, cx)
    }
}

/// The shared folder field is also the host settings dialog's (R-MQYRV: "An empty folder uses the default
/// from Settings → Checkouts, shown as a placeholder; Use default clears a saved override"), and that dialog is built
/// later on this interface, so the host scope is pinned here. A host's folder is its own work key, so it never waits
/// on a Settings save. Specified: a field over host 2 reads `GET /api/hosts/2/checkout-root`; with an override of
/// "/srv/own" and a default of "~/def" it shows the override and offers Use default. Use default compares the last
/// loaded override, including after a conflict, and waits for the read before making another clear available. It
/// sends a null root under the host's key; the done reply reads the route back, and the answer (no
/// override) empties the field, shows "Default: ~/def" as its placeholder and takes Use default away. The field raises
/// `CheckoutUpdated` for a refresh that discovers the CLI edit and for the done save, so the launcher can refresh
/// what depends on the folder. A refusal on its own is not an update.
#[gpui::test]
fn a_host_folder_shows_the_default_as_placeholder_and_use_default_clears_it(
    cx: &mut TestAppContext,
) {
    let (mut helm, _connection) = started(cx);
    helm.connect(vec![preferences_state(&Preferences::default())]);
    cx.run_until_parked();
    let (view, cx) = test_support::open_view(cx, |window, cx| {
        let field = cx.new(|cx| {
            super::CheckoutField::folder(
                super::FolderScope::Host("2".to_owned()),
                "Fixture note",
                window,
                cx,
            )
        });
        let updated = cx.subscribe(
            &field,
            |host: &mut HostFolder, _, _: &super::CheckoutUpdated, _| {
                host.updates += 1;
            },
        );
        HostFolder {
            root: root::attach(window, cx),
            field,
            updates: 0,
            _updated: updated,
        }
    });
    let updates = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).updates);
    let path = "/api/hosts/2/checkout-root";
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1, "one read: {reads:?}");
    assert_eq!(reads[0].1, path);
    helm.reply(
        reads[0].0,
        200,
        Some(json!({ "root": "/srv/own", "default": "~/def", "compare_on_save": true })),
    );
    settle(cx);
    let shown =
        |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).field.read(cx).text(cx));
    assert_eq!(shown(cx), "/srv/own");

    click(cx, "checkout-folder-use-default");
    let (id, body) = one_put(&mut helm, path);
    assert_eq!(body, json!({ "root": null, "expected": "/srv/own" }));
    let host_work = cx.update(|_, cx| {
        session::current_operations(cx)
            .and_then(|operations| operations.read(cx).in_flight(&OpKey::host("2")))
    });
    assert_eq!(host_work, Some(Work::Save));
    assert_eq!(preference_work(cx), None, "not the preference row's key");
    assert_eq!(updates(cx), 0, "nothing saved yet");
    helm.reply(id, 409, Some(json!("fixture conflict")));
    settle(cx);
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].1, path);
    assert_eq!(updates(cx), 0, "a conflict alone does not signal an update");
    click(cx, "checkout-folder-use-default");
    assert_eq!(sent(&mut helm), [], "Use default waits for the read");
    helm.reply(
        reads[0].0,
        200,
        Some(json!({ "root": "/srv/cli", "default": "~/def", "compare_on_save": true })),
    );
    settle(cx);
    assert_eq!(shown(cx), "/srv/cli");
    assert_eq!(updates(cx), 1, "the reload found a new override");
    click(cx, "checkout-folder-use-default");
    let (id, body) = one_put(&mut helm, path);
    assert_eq!(body, json!({ "root": null, "expected": "/srv/cli" }));
    helm.reply(id, 204, None);
    settle(cx);
    assert_eq!(updates(cx), 2, "the done save raised an update");
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1, "one read back: {reads:?}");
    helm.reply(
        reads[0].0,
        200,
        Some(json!({ "root": null, "default": "~/def", "compare_on_save": true })),
    );
    settle(cx);
    assert_eq!(shown(cx), "");
    assert!(painted(cx).contains("Default: ~/def"), "{}", painted(cx));
    assert!(!drawn(cx, "checkout-folder-use-default"));

    click(cx, "checkout-folder");
    let focused = cx.update(|window, cx| view.read(cx).field.read(cx).focused(window, cx));
    assert!(focused, "the premise: the click put focus in the field");
    cx.simulate_input("relative");
    click(cx, "checkout-folder-save");
    let (id, body) = one_put(&mut helm, path);
    assert_eq!(body, json!({ "root": "relative", "expected": null }));
    helm.reply(id, 400, Some(json!("fixture refusal")));
    settle(cx);
    assert_eq!(updates(cx), 2, "a refused save raises nothing by itself");
}

/// Both old fields offered Retry when their read failed, and a failed read must never pass for an empty value: Save
/// then would clear the folder. Specified: the folder's read refused, the field shows the helm's words as an alert, has
/// Retry and no Save, and takes no typing; Retry sends exactly one GET of the route; its answer shows the stored
/// folder, takes Retry away, brings Save back and makes the field editable.
#[gpui::test]
fn a_failed_folder_read_shows_its_reason_and_retry_reads_again(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, section_button(Section::Checkouts));
    let first = sent_reads(&mut helm);
    let paths: Vec<&str> = first.iter().map(|(_, path)| path.as_str()).collect();
    assert_eq!(
        paths, CHECKOUT_READS,
        "the premise: Checkouts read its routes"
    );
    helm.reply(first[0].0, 503, Some(json!("fixture folder read refused")));
    helm.reply(first[1].0, 200, Some(json!({ "command": null })));
    helm.reply(first[2].0, 200, Some(json!({ "enabled": true })));
    settle(cx);
    assert_eq!(
        label_of(cx, "checkout-folder-error").as_deref(),
        Some("fixture folder read refused")
    );
    assert!(drawn(cx, "checkout-folder-retry"));
    assert!(!drawn(cx, CHECKOUTS_SAVE), "Retry takes Save's place");
    type_into(cx, Field::Folder, "typed");
    assert_eq!(text(cx, Field::Folder), "", "still read-only");

    click(cx, "checkout-folder-retry");
    let again = sent_reads(&mut helm);
    let paths: Vec<&str> = again.iter().map(|(_, path)| path.as_str()).collect();
    assert_eq!(paths, [Field::Folder.path()], "Retry reads the route once");
    helm.reply(again[0].0, 200, Some(json!({ "root": "~/stored" })));
    settle(cx);
    assert_eq!(text(cx, Field::Folder), "~/stored");
    assert!(!drawn(cx, "checkout-folder-retry"));
    assert!(!drawn(cx, "checkout-folder-error"));
    assert!(!drawn(cx, CHECKOUTS_SAVE));
    type_into(cx, Field::Folder, "/more");
    assert_eq!(text(cx, Field::Folder), "~/stored/more", "editable now");
    assert!(drawn(cx, CHECKOUTS_SAVE));
}

/// R-EV4ZQ: Settings "keeps unsaved fields" across section switches, and Discard in the close question drops them. A
/// draft that a section switch dropped would lose what the user typed; one that outlived a discarded close would show
/// text the helm does not hold. Specified: a command typed but neither saved nor refused is still there after showing
/// Sessions and Checkouts again, with nothing sent; after Escape, Discard and a new opening, the field shows the stored
/// command.
#[gpui::test]
fn an_unsaved_draft_survives_a_section_switch_and_goes_with_the_dialog(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, json!("stored"), true);
    type_into(cx, Field::PostClone, " typed");
    let draft = text(cx, Field::PostClone);
    assert_ne!(draft, "stored", "the premise: the field holds a draft");
    click(cx, section_button(Section::Sessions));
    click(cx, section_button(Section::Checkouts));
    assert_eq!(text(cx, Field::PostClone), draft);
    assert_eq!(sent(&mut helm), [], "nothing was saved");
    keys(cx, "escape");
    click(cx, "prompt-alternative-0");
    show_checkouts(&mut helm, cx, Value::Null, json!("stored"), true);
    assert_eq!(text(cx, Field::PostClone), "stored");
}

/// Checkouts' single footer Save must serialize the two writes on the shared key. Its first read-back is still sent as
/// before, and the second field waits for the first acknowledgment. A Close pressed meanwhile waits for the whole Save
/// (R-NR1D5) rather than asking about drafts already on their way. Specified: Save sends the folder; Close
/// asks nothing and sends nothing more; the folder's answer sends its read-back and the command; once both settle,
/// the command's read-back goes out and Settings closes with nothing unsaved.
#[gpui::test]
fn one_checkout_save_writes_both_changed_fields_in_order(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    fill(cx, Field::Folder.selector(), "~/work");
    fill(cx, Field::PostClone.selector(), "make setup");
    assert!(drawn(cx, CHECKOUTS_SAVE), "the two fields are edited");
    click(cx, CHECKOUTS_SAVE);
    let (folder, body) = one_put(&mut helm, Field::Folder.path());
    assert_eq!(body, json!({"root": "~/work"}));
    click(cx, "settings-footer-close");
    assert!(!drawn(cx, "prompt"), "Close waits for the page Save");
    assert!(any_open(cx));
    assert!(
        sent(&mut helm).is_empty(),
        "the second write is still queued"
    );
    helm.reply(folder, 204, None);
    settle(cx);
    let requests = sent(&mut helm);
    assert_eq!(requests.len(), 2, "the refetch and second write");
    assert_eq!(
        (requests[0].method, requests[0].path.as_str()),
        (Method::Get, Field::Folder.path())
    );
    assert_eq!(
        (requests[1].method, requests[1].path.as_str()),
        (Method::Put, Field::PostClone.path())
    );
    assert_eq!(requests[1].body, Some(json!({"command": "make setup"})));
    helm.reply(requests[0].id, 200, Some(json!({"root": "~/work"})));
    helm.reply(requests[1].id, 204, None);
    settle(cx);
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].1, Field::PostClone.path());
    assert!(!any_open(cx), "the waiting close went on");
}

/// Cover each button at the point where its fixture can actually reach it. A style or label
/// alone can't tell us what the focus coordinator learned from this frame.
pub(super) fn assert_card_discard(cx: &mut VisualTestContext, id: &str, discards: bool) {
    reach(cx, id);
    let handle = test_support::focused_handle(cx);
    assert_eq!(
        cx.update(|window, cx| focus::is_destructive(&handle, window, cx)),
        discards,
        "{id}"
    );
}

/// A card can take focus from either of Settings' plain Discard buttons. Even with the card
/// over Save, Enter must leave the draft intact and the save request unsent (R-EN4P4).
#[gpui::test]
fn a_card_skips_discard_in_settings(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "default", true),
    );
    reach(cx, "ntfy-clear-token");
    keys(cx, "space");
    // The opening page's switch is gone. Save would win by proximity.
    let at = bounds(cx, NOTIFICATIONS_SAVE).origin;
    let card = crate::layers_tests::install_card(cx, Rc::new(move |_| Some(at)));
    assert_card_discard(cx, NOTIFICATIONS_DISCARD, true);
    card.take_focus(cx);
    keys(cx, "escape");
    assert!(test_support::focus_in(cx, "settings-search-field"));
    keys(cx, "enter");
    assert!(test_support::focus_in(cx, "settings-search-field"));
    assert!(sent(&mut helm).is_empty());
    assert_eq!(switch_on(cx, "ntfy-clear-token"), Some(true));

    click(cx, "settings-close");
    // Save starts focused. Keep editing is the safe return only after the card goes away.
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    reach(cx, "prompt-alternative-0");
    card.take_focus(cx);
    card.disappear(cx);
    assert!(test_support::focus_in(cx, "prompt-cancel"));
    keys(cx, "enter");
    assert!(!drawn(cx, "prompt"));
    assert_eq!(switch_on(cx, "ntfy-clear-token"), Some(true));
    click(cx, NOTIFICATIONS_DISCARD);
    assert_eq!(switch_on(cx, "ntfy-clear-token"), Some(false));
    assert_eq!(card.answers.get(), 0);
    assert!(sent(&mut helm).is_empty());
}

/// Discarding Clear saved token restores the input's ability to accept a replacement. After that replacement is saved,
/// a further edit and its Discard leave no "ntfy alert settings saved": it would read as though the discarded text had
/// been saved.
#[gpui::test]
fn discarding_an_ntfy_clear_unlocks_the_token_field(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "default", true),
    );
    reach(cx, "ntfy-clear-token");
    keys(cx, "space");
    assert_eq!(switch_on(cx, "ntfy-clear-token"), Some(true));
    click(cx, NOTIFICATIONS_DISCARD);
    assert_eq!(switch_on(cx, "ntfy-clear-token"), Some(false));
    assert!(
        sent(&mut helm).is_empty(),
        "Discard does not write the token"
    );
    fill(cx, "ntfy-token", "replacement");
    let (id, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["token"], "replacement");

    helm.reply(
        id,
        200,
        Some(ntfy("https://ntfy.sh", "alerts", "default", true)),
    );
    settle(cx);
    assert!(drawn(cx, "ntfy-saved"), "the premise: the save is done");
    fill(cx, "ntfy-topic", "discarded");
    click(cx, NOTIFICATIONS_DISCARD);
    assert!(
        !drawn(cx, NOTIFICATIONS_DISCARD),
        "the premise: the edit, which alone hides the line, is gone"
    );
    assert!(!drawn(cx, "ntfy-saved"));
}

/// With a file types edit and the next draft's page showing, click Search while the first write is out.
/// Leave the query empty so the next form's focus target is actually drawn when its answer comes back.
/// Taking a fresh mark at dispatch would then let the form steal focus from Search.
pub(super) fn focus_search_before_next_save(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    let (first, body) = one_save(helm);
    assert_eq!(body, json!({"open_extensions": "md, pdf"}));
    click(cx, "settings-search-field");
    assert!(test_support::focus_in(cx, "settings-search-field"));
    assert!(!drawn(cx, "settings-search-heading"));
    push(
        helm,
        &Preferences {
            open_extensions: Some("md, pdf".into()),
            ..Preferences::default()
        },
        cx,
    );
    helm.reply(first, 200, None);
    settle(cx);
    assert!(test_support::focus_in(cx, "settings-search-field"));
}

/// Saving Add clears even its restart prefill. The user came back to Add during the save, so neither the
/// successful registration nor the next registration's refusal can change the page behind the search.
#[gpui::test]
fn saving_add_does_not_switch_pages_behind_search(cx: &mut TestAppContext) {
    let (mut helm, cx) = add_from_restart(cx, "original-id");
    fill(cx, "custom-agent-name", "Other Name");
    fill(cx, "custom-agent-command", "my-agent");
    let nav = "settings-section-custom-example-code";
    click_nav(cx, nav);
    fill(cx, "custom-agent-command", EDITED_COMMAND);
    ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    let (create, body) = one_command(&mut helm, Method::Post, "/api/custom-agents");
    assert_eq!(body["id"], "original-id");
    click_section(cx, Section::AddCustomAgent);
    assert_eq!(add_draft(cx).id, "original-id");
    search_for(cx, "terminal");
    assert!(test_support::focus_in(cx, "settings-search-field"));
    helm.push(CollectionChanges {
        collection: Collection::CustomAgents,
        meta: meta(&["example-code", "original-id"]),
        upsert: vec![KeyedEntry {
            key: "original-id".into(),
            value: body.clone(),
        }],
        remove: vec![],
    });
    helm.reply(create, 201, Some(body));
    settle(cx);
    let (update, body) = one_command(&mut helm, Method::Put, "/api/custom-agents/example-code");
    assert_eq!(body["command"], EDITED_COMMAND);
    assert!(test_support::focus_in(cx, "settings-search-field"));
    assert!(drawn(cx, "settings-search-heading"));
    let cleared = add_draft(cx);
    assert!(cleared.id.is_empty() && cleared.display_name.is_empty() && cleared.command.is_empty());

    helm.reply(update, 409, Some(json!("registration changed")));
    settle(cx);
    assert!(test_support::focus_in(cx, "settings-search-field"));
    assert!(drawn(cx, "settings-search-heading"));
    assert!(close_outcome(cx).contains("Example Code"));
    keys(cx, "escape");
    assert_eq!(heading(cx).as_deref(), Some("Add custom agent"));
    assert_clean_add(cx);
    click_nav(cx, nav);
    assert_eq!(
        label(cx, "custom-agent-error").as_deref(),
        Some("registration changed")
    );
    assert_eq!(sent(&mut helm), []);
}

// ---- Waiting for a closing Save or moving on while it runs ----------------------------------------------------------

/// A marked row can disappear from the search results. The explanation has to reach both the screen
/// and a screen reader independently of that row. A custom agent's name has direction isolates only
/// in the painted text.
pub(super) fn close_outcome(cx: &mut VisualTestContext) -> String {
    let words = label_of(cx, "settings-close-outcome").expect("accessible closing explanation");
    let shown = crate::host_text::tests::painted_words(&painted(cx));
    assert!(
        !words.is_empty() && shown.contains(&words),
        "missing from paint: {words:?} in {shown:?}"
    );
    words
}

/// An agent's name can push the end of a refusal past the notices viewport. During search
/// there are no editor buttons there, so the report itself must be reachable by keyboard.
/// Wrapping determines whether the result overflows, so use real text metrics (R-VE9DD).
#[test]
fn a_long_closing_save_result_can_be_read_with_the_keyboard() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut catalog = example_code_catalog();
        catalog.entries[0].value["display_name"] = json!("Example Code ".repeat(52) + "last");
        let (mut helm, cx, _) = open_rail_with(cx, &Preferences::default(), vec![catalog]);
        cx.simulate_resize(size(px(720.), px(560.)));
        open_settings(cx);
        click_nav(cx, "settings-section-custom-example-code");
        fill(cx, "custom-agent-command", EDITED_COMMAND);
        ask_to_close_over_a_draft(cx);
        click(cx, "prompt-confirm");
        let (save, _) = one_command(&mut helm, Method::Put, "/api/custom-agents/example-code");
        search_for(cx, "checkout folder");
        helm.reply(save, 409, Some(json!("registration changed")));
        settle(cx);
        assert!(test_support::focus_in(cx, "settings-search-field"));
        let region = bounds(cx, "settings-notices");
        assert!(bounds(cx, "settings-close-outcome").bottom() > region.bottom());
        reach(cx, "settings-notices-stop");
        assert_eq!(
            label(cx, "settings-notices-stop").as_deref(),
            Some("Settings save result")
        );
        keys(cx, "end");
        assert_eq!(
            bounds(cx, "settings-close-outcome").bottom(),
            region.bottom()
        );
        assert_eq!(sent(&mut helm), []);
    });
}

/// Leave the first of two approved writes unanswered while Sessions is showing. The only difference between
/// waiting for a refusal and moving on can then be a click that changes neither page nor focus.
fn start_closing_alerts(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    show_checkouts_with_ntfy_read(helm, cx);
    fill(cx, Field::PostClone.selector(), "make setup");
    click_section(cx, Section::Notifications);
    fill(cx, "ntfy-topic", "edited");
    click_section(cx, Section::Sessions);
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    click(cx, "settings-footer-close");
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Save changes before closing?")
    );
    assert!(painted(cx).contains("Unsaved: Blocked agents and ntfy alerts, Checkout settings"));
    click(cx, "prompt-confirm");
    let (alerts, body) = one_put(helm, "/api/ntfy-alerts");
    assert_eq!(body["topic"], "edited");
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    alerts
}

/// A refusal ends the sequence wherever the user went. In particular the helm must never see
/// the approved checkout command after refusing the earlier ntfy write.
fn refuse_closing_alerts(helm: &mut FakeHelm, cx: &mut VisualTestContext, alerts: u64) {
    helm.reply(alerts, 400, Some(json!("fixture: cannot save alerts")));
    settle(cx);
    assert_eq!(sent(helm), [], "the other page sent no write");
}

/// When the user waits, show the first refusal directly, even below the fold. The other
/// approved draft remains available for a later Save.
#[gpui::test]
fn close_save_stops_at_the_first_failure_and_shows_that_page(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    let alerts = start_closing_alerts(&mut helm, cx);
    refuse_closing_alerts(&mut helm, cx, alerts);
    assert_eq!(heading(cx).as_deref(), Some("Notifications"));
    assert_eq!(
        label_of(cx, "ntfy-error").as_deref(),
        Some("fixture: cannot save alerts")
    );
    assert!(
        shows_whole(cx, "ntfy-error", DIALOG_BODY),
        "the refusal is visible without scrolling"
    );
    click_section(cx, Section::Checkouts);
    assert_eq!(text(cx, Field::PostClone), "make setup");
}

/// Retaining the text alone would still lose the user's place. Typing after the refusal must
/// insert at the same caret in the new field, and Notifications must keep the original reason.
#[gpui::test]
fn a_refused_closing_save_leaves_typing_in_checkouts(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let alerts = start_closing_alerts(&mut helm, cx);
    click_section(cx, Section::Checkouts);
    type_into(cx, Field::Folder, "~/ab");
    keys(cx, "left");
    assert_eq!(text(cx, Field::Folder), "~/ab");
    let field = test_support::focused_handle(cx);
    refuse_closing_alerts(&mut helm, cx, alerts);
    assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    assert_eq!(close_outcome(cx), "Save failed. See Notifications.");
    assert!(focused(cx, &field));
    cx.simulate_input("x");
    settle(cx);
    assert_eq!(text(cx, Field::Folder), "~/axb");
    assert_eq!(text(cx, Field::PostClone), "make setup");
    click_section(cx, Section::Notifications);
    assert_eq!(
        label_of(cx, "ntfy-error").as_deref(),
        Some("fixture: cannot save alerts")
    );
    click(cx, NOTIFICATIONS_DISCARD);
    assert!(!drawn(cx, "settings-close-outcome"));
}

/// A focus comparison alone misses this click. Sessions should stay put even if the heading
/// is the only thing the user clicked after Save.
#[gpui::test]
fn a_click_without_a_focus_change_still_counts_during_a_closing_save(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let alerts = start_closing_alerts(&mut helm, cx);
    let before = test_support::focused_handle(cx);
    click(cx, "settings-heading");
    assert!(focused(cx, &before), "the click kept focus");
    refuse_closing_alerts(&mut helm, cx, alerts);
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    assert!(focused(cx, &before));
    assert_eq!(close_outcome(cx), "Save failed. See Notifications.");
}

/// A refusal on the page already showing can be below the fold. A redraw, even after the
/// automatic read refreshes the base, must leave the explanation visible without scrolling.
#[gpui::test]
fn a_closing_save_reports_a_refusal_below_the_current_field(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    fill(cx, Field::PostClone.selector(), "make setup");
    click_section(cx, Section::Sessions);
    ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    let (save, _) = one_put(&mut helm, Field::PostClone.path());
    assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    click(cx, Field::Folder.selector());
    assert!(test_support::focus_in(cx, Field::Folder.selector()));
    helm.reply(save, 400, Some(json!(CHECKOUT_REFUSED)));
    settle(cx);
    assert_eq!(close_outcome(cx), "Save failed. See Checkouts.");
    let (read, _) = one_command(&mut helm, Method::Get, Field::PostClone.path());
    helm.reply(read, 200, Some(json!({"command": null})));
    settle(cx);
    assert!(test_support::focus_in(cx, Field::Folder.selector()));
    assert!(!shows_whole(cx, "checkout-post-clone-error", DIALOG_BODY));
    assert_eq!(close_outcome(cx), "Save failed. See Checkouts.");
    assert_eq!(sent(&mut helm), []);
}

/// Discard can leave Settings open for a refused checkout save. The refusal of a draft the user
/// just discarded must no longer point them to a page where there is nothing to fix.
#[gpui::test]
fn discard_retires_a_closing_save_failure_before_showing_a_checkout_refusal(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let alerts = start_closing_alerts(&mut helm, cx);
    click(cx, "settings-heading");
    refuse_closing_alerts(&mut helm, cx, alerts);
    assert_eq!(close_outcome(cx), "Save failed. See Notifications.");
    click_section(cx, Section::Checkouts);
    let reload = refuse_folder_away_from_checkouts(&mut helm, cx);
    ask_to_close_over_a_draft(cx);
    assert!(drawn(cx, "settings-close-outcome"));
    discard_after_matching_reload(&mut helm, cx, reload);
    assert!(!drawn(cx, "settings-close-outcome"));
    assert_eq!(sent(&mut helm), []);
}

/// The latest explicit close counts even though the save is already out. Waiting from that
/// press should reveal the error just as waiting from the original Save would.
#[gpui::test]
fn a_second_close_renews_the_request_to_see_a_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let alerts = start_closing_alerts(&mut helm, cx);
    click_section(cx, Section::Checkouts);
    click(cx, "settings-close");
    assert!(!drawn(cx, "prompt"));
    assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    refuse_closing_alerts(&mut helm, cx, alerts);
    assert_eq!(heading(cx).as_deref(), Some("Notifications"));
    assert!(shows_whole(cx, "ntfy-error", DIALOG_BODY));
}

/// The draft's dot is no help when the search omits Notifications. Keep the matching result and
/// keyboard, explain the refusal in place, and let Escape return to the page the user left.
#[gpui::test]
fn a_closing_ntfy_refusal_is_visible_during_search(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let alerts = start_closing_alerts(&mut helm, cx);
    search_for(cx, "idle auto-suspend");
    let result = "settings-result-hosts-settings-idle-auto-suspend";
    let notifications = section_button(Section::Notifications);
    assert!(drawn(cx, result) && !drawn(cx, notifications));
    assert!(test_support::focus_in(cx, "settings-search-field"));
    refuse_closing_alerts(&mut helm, cx, alerts);
    assert_eq!(close_outcome(cx), "Save failed. See Notifications.");
    assert!(drawn(cx, result) && !drawn(cx, notifications));
    assert!(test_support::focus_in(cx, "settings-search-field"));
    cx.simulate_input("x");
    settle(cx);
    assert!(!drawn(cx, result), "the query now ends in suspendx");
    keys(cx, "backspace");
    assert!(drawn(cx, result));
    keys(cx, "escape");
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
}

/// A refreshed base changes the save approval while search hides even the unsaved dot. The failure
/// explanation must survive that refresh, and the retained command must still stop Close.
#[gpui::test]
fn search_keeps_the_closing_failure_for_a_retained_command(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let save = start_a_closing_checkout_save(&mut helm, cx);
    search_for(cx, "idle auto-suspend");
    helm.reply(save, 503, Some(json!(CHECKOUT_REFUSED)));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, Field::PostClone.path());
    helm.reply(read, 200, Some(json!({"command": null})));
    settle(cx);
    assert_eq!(close_outcome(cx), "Save failed. See Checkouts.");
    assert_eq!(checkouts_row(cx), None);
    assert!(test_support::focus_in(cx, "settings-search-field"));
    ask_to_close_over_a_draft(cx);
    assert_eq!(sent(&mut helm), []);
}

/// Another writer saved the same command, leaving no unsaved edit. The next Close must still show
/// the refusal even if search hid both the page and its row when the reply arrived.
#[gpui::test]
fn a_refused_closing_save_leaves_search_hiding_its_page(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let save = start_a_closing_checkout_save(&mut helm, cx);
    search_for(cx, "idle auto-suspend");
    assert_eq!(checkouts_row(cx), None);
    helm.reply(save, 503, Some(json!(CHECKOUT_REFUSED)));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, Field::PostClone.path());
    helm.reply(read, 200, Some(json!({"command": "make setup"})));
    settle(cx);
    assert_eq!(close_outcome(cx), "Save failed. See Checkouts.");
    assert_eq!(checkouts_row(cx), None);
    assert!(test_support::focus_in(cx, "settings-search-field"));
    click(cx, "settings-footer-close");
    assert!(!drawn(cx, "prompt"));
    assert_refusal_seen(cx, Field::PostClone);
    assert!(!drawn(cx, "settings-close-outcome"));
    click(cx, "settings-footer-close");
    assert!(!any_open(cx));
    assert_eq!(sent(&mut helm), []);
}

/// A click changes where to report a problem. It does not cancel a successful closing Save.
#[gpui::test]
fn a_successful_closing_save_can_close_after_a_click(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let save = start_a_closing_checkout_save(&mut helm, cx);
    click_section(cx, Section::Sessions);
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    finish_a_closing_checkout_save(&mut helm, cx, save);
    assert!(!any_open(cx));
}

/// R-FCTN5: the page a refused close Save keeps open is scrolled to the field that refused it, not shown from its top.
/// Checkouts is the tallest settings page and its command field sits low on it, so in a short window the refusal under
/// that field used to be out of view, and nothing on screen said why Settings stayed open. The dialog tells the
/// folder from the command by which form refused, so a mix-up there would reveal the wrong field. Specified: in a
/// 720x560 window, where Checkouts shown from its top ends above the command field, a changed command, Sessions shown,
/// then Close and Save; the command's refused save leaves Checkouts showing with the refusal wholly in view.
#[gpui::test]
fn a_refused_checkout_command_is_scrolled_into_view_when_it_stops_a_close(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    assert!(
        bounds(cx, Field::PostClone.selector()).bottom() > bounds(cx, DIALOG_BODY).bottom(),
        "the premise: from its top, Checkouts ends above the command field"
    );
    fill(cx, Field::PostClone.selector(), "make setup");
    click_section(cx, Section::Sessions);
    click(cx, "settings-footer-close");
    click(cx, "prompt-confirm");
    let (save, _) = one_put(&mut helm, Field::PostClone.path());
    helm.reply(save, 400, Some(json!("fixture: cannot save the command")));
    settle(cx);
    assert!(any_open(cx), "the refusal keeps Settings open");
    assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    assert_eq!(
        label_of(cx, "checkout-post-clone-error").as_deref(),
        Some("fixture: cannot save the command")
    );
    assert!(
        shows_whole(cx, "checkout-post-clone-error", DIALOG_BODY),
        "the refusal {:?} is inside the body's visible part {:?}",
        bounds(cx, "checkout-post-clone-error"),
        bounds(cx, DIALOG_BODY)
    );
}

/// R-7HPJ6: "The close answers apply to the drafts listed when the question opened, and a page Save to the drafts it
/// started with"; new or changed drafts "stay in Settings for a fresh action". A save must never send a value the
/// person did not approve. Specified: a Checkouts page Save sends the folder; the command edited again meanwhile is not
/// sent when the folder is answered. Then Escape lists File types and Checkout settings, and Save sends only the file
/// types; a new Notifications server and the command edited again while that save is out stay unsaved, nothing else is
/// sent, Settings stays open on the search that hid both drafts, and the footer Save of Checkouts sends the newest
/// command. Without the search a jump to the changed command would look like staying put.
#[gpui::test]
fn close_save_leaves_unlisted_forms_and_later_versions_unsaved(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    click(cx, section_button(Section::Notifications));
    let reads = sent_reads(&mut helm);
    let [(read, path)] = reads.as_slice() else {
        panic!("expected one Notifications read");
    };
    assert_eq!(path, "/api/ntfy-alerts");
    helm.reply(
        *read,
        200,
        Some(ntfy("https://ntfy.sh", "saved", "default", true)),
    );
    settle(cx);
    click(cx, section_button(Section::Checkouts));
    fill(cx, Field::Folder.selector(), "~/approved");
    fill(cx, Field::PostClone.selector(), "make approved");
    click(cx, CHECKOUTS_SAVE);
    let (folder, body) = one_put(&mut helm, Field::Folder.path());
    assert_eq!(body, json!({ "root": "~/approved" }));
    fill(cx, Field::PostClone.selector(), "make later");
    helm.reply(folder, 204, None);
    settle(cx);
    let reads = sent_reads(&mut helm);
    assert_eq!(
        reads.len(),
        1,
        "only the folder's read-back: the changed command waits for a fresh action"
    );
    helm.reply(reads[0].0, 200, Some(json!({ "root": "~/approved" })));
    settle(cx);

    click(cx, section_button(Section::Terminal));
    fill(cx, super::file_types::ID, "md, pdf");
    keys(cx, "escape");
    assert!(painted(cx).contains("Unsaved: File types, Checkout settings"));
    click(cx, "prompt-confirm");
    let (save, body) = one_put(&mut helm, "/api/preferences");
    assert_eq!(body, json!({ "open_extensions": "md, pdf" }));

    click(cx, section_button(Section::Notifications));
    fill(cx, "ntfy-server", "https://new.example");
    assert!(drawn(cx, "ntfy-token-origin-hint"));
    click(cx, section_button(Section::Checkouts));
    fill(cx, Field::PostClone.selector(), "make even later");
    assert_eq!(sent(&mut helm), []);
    search_for(cx, "idle auto-suspend");
    assert!(test_support::focus_in(cx, "settings-search-field"));

    helm.reply(save, 200, None);
    settle(cx);
    assert_eq!(sent(&mut helm), [], "the changed command was not sent");
    assert!(any_open(cx), "the drafts left unsaved keep Settings open");
    assert!(drawn(cx, "settings-search-heading"));
    assert!(test_support::focus_in(cx, "settings-search-field"));
    assert!(close_outcome(cx).contains("Checkouts"));
    keys(cx, "escape");
    click(cx, section_button(Section::Notifications));
    assert!(drawn(cx, "ntfy-token-origin-hint"));
    click(cx, section_button(Section::Checkouts));
    assert_eq!(text(cx, Field::PostClone), "make even later");
    click(cx, CHECKOUTS_SAVE);
    assert_eq!(
        one_put(&mut helm, Field::PostClone.path()).1,
        json!({ "command": "make even later" })
    );
}

/// Starting Send test while File types saves makes the next draft unavailable when its turn comes.
/// Keep the new page and the unsaved topic. Finishing the test must not restart the sequence.
#[gpui::test]
fn a_closing_save_leaves_a_test_running_in_notifications(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "saved", "default", false),
    );
    fill(cx, "ntfy-topic", "edited");
    click_section(cx, Section::Terminal);
    fill(cx, super::file_types::ID, "md, pdf");
    ask_to_close_over_a_draft(cx);
    assert!(painted(cx).contains("Unsaved: File types, Blocked agents and ntfy alerts"));
    click(cx, "prompt-confirm");
    let (save, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "open_extensions": "md, pdf" }));
    click_section(cx, Section::Notifications);
    reach(cx, "ntfy-send-test");
    keys(cx, "space");
    let (test, _) = one_command(&mut helm, Method::Post, "/api/ntfy-alerts/test");
    click_section(cx, Section::Sessions);
    let before = test_support::focused_handle(cx);
    push(
        &mut helm,
        &Preferences {
            open_extensions: Some("md, pdf".into()),
            ..Preferences::default()
        },
        cx,
    );
    helm.reply(save, 200, None);
    settle(cx);
    assert_eq!(sent(&mut helm), []);
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    assert!(focused(cx, &before));
    assert_eq!(
        close_outcome(cx),
        "Another action is running in Notifications. Try saving again when it finishes."
    );
    helm.reply(test, 204, None);
    settle(cx);
    assert_eq!(sent(&mut helm), []);
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    assert!(!drawn(cx, "settings-close-outcome"));
    click_section(cx, Section::Notifications);
    assert!(drawn(cx, "ntfy-tested"));
    let (_, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["topic"], "edited");
}

/// R-7HPJ6: a listed draft the user discards before its turn is not sent and stops nothing. The checkout field refuses
/// to save an unedited draft and gives no reason, so the closing Save used to stop there: the drafts after it stayed
/// unsaved and Settings stayed open with nothing to explain it. Specified: with drafts in the ntfy form, the post-clone
/// command and a custom agent, Close and Save send the ntfy settings; Checkouts opened and discarded meanwhile sends
/// nothing; once the ntfy save is done the custom agent's save is the next command sent, and once that is done Settings
/// closes.
#[gpui::test]
fn a_draft_discarded_during_a_closing_save_is_skipped_and_the_close_goes_on(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail_with_example_code(cx);
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    fill(cx, Field::PostClone.selector(), "make setup");
    click_nav(cx, "settings-section-custom-example-code");
    fill(cx, "custom-agent-command", "~/bin/example-v2");
    turn_to_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "stored", "default", false),
    );
    fill(cx, "ntfy-topic", "edited");
    click(cx, "settings-footer-close");
    click(cx, "prompt-confirm");
    let (alerts, _) = one_put(&mut helm, "/api/ntfy-alerts");

    click_section(cx, Section::Checkouts);
    assert_eq!(text(cx, Field::PostClone), "make setup", "the premise");
    click(cx, "settings-footer-discard-checkouts");
    assert_eq!(text(cx, Field::PostClone), "");
    assert_eq!(sent(&mut helm), [], "Discard sends nothing");

    helm.reply(
        alerts,
        200,
        Some(ntfy("https://ntfy.sh", "edited", "default", false)),
    );
    settle(cx);
    let (agent, body) = one_command(&mut helm, Method::Put, "/api/custom-agents/example-code");
    assert_eq!(body["command"], "~/bin/example-v2");
    helm.reply(agent, 200, Some(body));
    settle(cx);
    assert_eq!(sent(&mut helm), [], "the discarded command was not sent");
    assert!(!any_open(cx), "every draft is settled, so Settings closed");
}

// ---- A page Save refused after the user moved on -------------------------------------------------------------------

/// A closing retry can save the command without ever drawing Checkouts. While the second form is still
/// saving, the first form should have neither an unsaved dot nor a warning about the old failure.
#[gpui::test]
fn saving_a_retained_command_off_page_retires_the_unseen_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail_with_example_code(cx);
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    fill(cx, Field::PostClone.selector(), "make setup");
    click(cx, CHECKOUTS_SAVE);
    let (save, _) = one_put(&mut helm, Field::PostClone.path());
    click_nav(cx, "settings-section-custom-example-code");
    fill(cx, "custom-agent-command", "~/bin/example-v2");
    helm.reply(save, 503, Some(json!(CHECKOUT_REFUSED)));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, Field::PostClone.path());
    helm.reply(read, 200, Some(json!({"command": null})));
    settle(cx);
    assert_eq!(
        checkouts_row(cx).as_deref(),
        Some("Checkouts (unsaved changes)")
    );
    ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    let (save, body) = one_put(&mut helm, Field::PostClone.path());
    assert_eq!(body, json!({"command": "make setup"}));
    helm.reply(save, 204, None);
    settle(cx);
    let pending = sent(&mut helm);
    assert_eq!(pending.len(), 2, "read back and save the other form");
    assert_eq!(checkouts_row(cx).as_deref(), Some("Checkouts"));
}

/// The question starts with two drafts. When another writer has already saved the folder,
/// both answers must settle just Notifications and let the user see the folder refusal.
#[gpui::test]
fn a_matching_reload_under_the_close_question_preserves_the_unseen_failure(
    cx: &mut TestAppContext,
) {
    for save in [false, true] {
        let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
        show_checkouts_with_ntfy_read(&mut helm, cx);
        fill(cx, Field::Folder.selector(), "~/work");
        click(cx, CHECKOUTS_SAVE);
        let (put, _) = one_put(&mut helm, Field::Folder.path());
        type_a_topic(cx);
        helm.reply(put, 409, Some(json!(CHECKOUT_REFUSED)));
        settle(cx);
        let (read, _) = one_command(&mut helm, Method::Get, Field::Folder.path());
        ask_to_close_over_a_draft(cx);
        helm.reply(read, 200, Some(json!({"root": "~/work"})));
        settle(cx);
        if save {
            click(cx, "prompt-confirm");
            let (alerts, _) = one_put(&mut helm, "/api/ntfy-alerts");
            helm.reply(
                alerts,
                200,
                Some(ntfy("https://ntfy.sh", "typing", "default", false)),
            );
            settle(cx);
        } else {
            click(cx, "prompt-alternative-0");
        }
        assert_refusal_seen(cx, Field::Folder);
        click(cx, "settings-close");
        assert!(!any_open(cx));
        assert_eq!(sent(&mut helm), []);
    }
}

/// The command can fail after the folder has turned clean under the close question. Its unsaved
/// dot must not hide the folder failure, which the next Close has to reveal before asking again.
#[gpui::test]
fn a_dirty_command_refusal_cannot_hide_an_unseen_folder_failure(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_checkouts_with_ntfy_read(&mut helm, cx);
    fill(cx, Field::Folder.selector(), "~/work");
    fill(cx, Field::PostClone.selector(), "make setup");
    click(cx, CHECKOUTS_SAVE);
    let (put, _) = one_put(&mut helm, Field::Folder.path());
    type_a_topic(cx);
    helm.reply(put, 409, Some(json!(CHECKOUT_REFUSED)));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, Field::Folder.path());
    ask_to_close_over_a_draft(cx);
    helm.reply(read, 200, Some(json!({"root": "~/work"})));
    settle(cx);
    click(cx, "prompt-confirm");
    let (alerts, _) = one_put(&mut helm, "/api/ntfy-alerts");
    helm.reply(
        alerts,
        200,
        Some(ntfy("https://ntfy.sh", "typing", "default", false)),
    );
    settle(cx);
    let (save, _) = one_put(&mut helm, Field::PostClone.path());
    click_section(cx, Section::Sessions);
    helm.reply(save, 503, Some(json!("Command refused")));
    settle(cx);
    let (read, _) = one_command(&mut helm, Method::Get, Field::PostClone.path());
    helm.reply(read, 200, Some(json!({"command": null})));
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    let row = checkouts_row(cx).unwrap();
    assert!(
        row.contains("save failed") && row.contains("unsaved changes"),
        "{row}"
    );
    click(cx, "settings-close");
    assert!(!drawn(cx, "prompt"));
    assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    assert!(shows_whole(cx, "checkout-folder-error", DIALOG_BODY));
    assert_eq!(text(cx, Field::PostClone), "make setup");
    ask_to_close_over_a_draft(cx);
    assert_eq!(sent(&mut helm), []);
}

/// The Checkouts row's name while its page holds a refused save nobody has seen.
pub(super) const CHECKOUTS_FAILED: &str = "Checkouts (save failed)";

/// What the helm says when it refuses the save in these tests.
const CHECKOUT_REFUSED: &str = "fixture: checkout setting refused";

/// Refuse a folder Save after the user leaves Checkouts. Hold the reload so the folder is
/// still a draft when Close lists the edits. A dirty command on the same page stays unsent.
pub(super) fn refuse_folder_away_from_checkouts(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
) -> u64 {
    fill(cx, Field::Folder.selector(), "~/work");
    click(cx, CHECKOUTS_SAVE);
    let (put, body) = one_put(helm, Field::Folder.path());
    assert_eq!(body, json!({"root": "~/work"}));
    click_section(cx, Section::Sessions);
    helm.reply(put, 409, Some(json!(CHECKOUT_REFUSED)));
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    one_command(helm, Method::Get, Field::Folder.path()).0
}

/// Another writer saved the same value. The folder no longer needs saving, so the unseen
/// failure has to keep Settings open even if the user settles every other draft.
pub(super) fn match_folder_under_question(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    reload: u64,
) {
    let listed = label_of(cx, "settings-close-unsaved").expect("the close question");
    assert!(listed.contains("Checkout settings"), "{listed}");
    helm.reply(reload, 200, Some(json!({"root": "~/work"})));
    settle(cx);
    assert!(checkouts_row(cx).unwrap().contains("save failed"));
}

/// Keep Settings open on the refused Save so tests can inspect the editors after Discard.
pub(super) fn discard_after_matching_reload(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    reload: u64,
) {
    match_folder_under_question(helm, cx, reload);
    click(cx, "prompt-alternative-0");
    assert_refusal_seen(cx, Field::Folder);
}

/// Refuse a page Save while the user moves on, then report the same value the user tried to save.
/// This leaves no unsaved edit on that field, so only the unseen refusal can keep Settings open.
/// Some tests do this twice in the same dialog. Each Save needs a fresh change.
pub(super) fn refuse_after(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    field: Field,
    meanwhile: impl FnOnce(&mut VisualTestContext),
) {
    let (key, draft) = match field {
        Field::Folder if text(cx, field) == "~/work" => ("root", "~/other"),
        Field::Folder => ("root", "~/work"),
        Field::PostClone => ("command", "make setup"),
    };
    fill(cx, field.selector(), draft);
    // On a second visit the saved comparison from the first refusal still guards its base.
    if drawn(cx, "checkout-folder-keep") {
        into_view(cx, "checkout-folder-keep");
        click(cx, "checkout-folder-keep");
    }
    click(cx, CHECKOUTS_SAVE);
    let (save, stored) = one_put(helm, field.path());
    assert_eq!(stored[key], draft);
    meanwhile(cx);
    helm.reply(save, 503, Some(json!(CHECKOUT_REFUSED)));
    settle(cx);
    let reads = sent_reads(helm);
    let paths: Vec<&str> = reads.iter().map(|(_, path)| path.as_str()).collect();
    assert_eq!(paths, [field.path()], "the premise: a read back");
    helm.reply(reads[0].0, 200, Some(stored));
    settle(cx);
    assert_eq!(sent(helm), [], "a refused Save stops the sequence");
    assert_eq!(text(cx, field), draft);
}

/// Open Settings on Checkouts with both its settings and Notifications' read. The helm answers in the order it was
/// asked, so Notifications could not load behind a folder save that is still out.
fn show_checkouts_with_ntfy_read(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    show_checkouts(helm, cx, Value::Null, Value::Null, true);
    turn_to_ntfy(
        helm,
        cx,
        ntfy("https://ntfy.sh", "stored", "default", false),
    );
    click_section(cx, Section::Checkouts);
}

/// Go to Notifications, already read, and type "typing" as the ntfy topic, which leaves focus there and an unsaved
/// draft.
fn type_a_topic(cx: &mut VisualTestContext) {
    click_section(cx, Section::Notifications);
    fill(cx, "ntfy-topic", "typing");
    assert!(test_support::focus_in(cx, "ntfy-topic"), "the premise");
}

/// Type `query` in Settings' search.
fn search_for(cx: &mut VisualTestContext, query: &str) {
    click(cx, "settings-search-field");
    assert!(test_support::focus_in(cx, "settings-search-field"));
    crate::test_support::select_all_text(cx);
    cx.simulate_input(query);
    settle(cx);
    assert!(drawn(cx, "settings-search-heading"), "the premise");
}

/// The Checkouts row's accessible name, or nothing while a search leaves the row out.
pub(super) fn checkouts_row(cx: &mut VisualTestContext) -> Option<String> {
    label_of(cx, section_button(Section::Checkouts))
}

/// Checkouts is shown with `field`'s error wholly in view, as the helm worded it, and its row in the list is no longer
/// marked.
pub(super) fn assert_refusal_seen(cx: &mut VisualTestContext, field: Field) {
    let error = match field {
        Field::Folder => "checkout-folder-error",
        Field::PostClone => "checkout-post-clone-error",
    };
    assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    assert_eq!(label_of(cx, error).as_deref(), Some(CHECKOUT_REFUSED));
    assert!(shows_whole(cx, error, DIALOG_BODY));
    assert_eq!(checkouts_row(cx).as_deref(), Some("Checkouts"));
}

/// R-6EQWQ: a refusal used to switch the page and take focus from whatever the user had moved on to, so the next keys
/// went into the wrong field. The reloaded folder matches the draft and leaves no unsaved-changes dot, so its row says
/// that a save failed. Specified: a folder saved with the page's Save, Notifications opened and a topic typed, then the
/// save refused: the page, focus and typed text stay and typing goes on in the topic; the Checkouts row says "save
/// failed", also in its hover help; opening Checkouts shows the helm's reason and takes the mark away.
#[gpui::test]
fn a_page_save_refused_after_moving_on_leaves_the_user_there_and_marks_its_row(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts_with_ntfy_read(&mut helm, cx);
    refuse_after(&mut helm, cx, Field::Folder, type_a_topic);

    assert_eq!(heading(cx).as_deref(), Some("Notifications"));
    assert!(test_support::focus_in(cx, "ntfy-topic"));
    cx.simulate_input("-on");
    settle(cx);
    let (_, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["topic"], "typing-on", "typing went on in the topic");

    assert_eq!(checkouts_row(cx).as_deref(), Some(CHECKOUTS_FAILED));
    let row = bounds(cx, section_button(Section::Checkouts)).center();
    cx.simulate_mouse_move(row, None, gpui::Modifiers::none());
    test_support::advance(cx, layers::HOVER_DELAY);
    let help = cx.update(|window, cx| layers::shown_tooltip(window, cx));
    assert_eq!(
        help.map(|shown| shown.text.to_string()).as_deref(),
        Some("A save on the Checkouts page failed. Open it to see why.")
    );

    click_section(cx, Section::Checkouts);
    assert_refusal_seen(cx, Field::Folder);
}

/// R-6EQWQ and R-X1F3D: search results cover the page without changing which one is selected, so a refusal on the
/// selected page is just as unseen as one on another page. Specified: a folder saved, then a search that Checkouts
/// matches typed before the refusal: the search and its focus stay and the Checkouts row says "save failed". Opening a
/// result on another page keeps the mark until Checkouts is opened; clearing the search with Escape instead brings
/// Checkouts back with the reason, and the mark is gone.
#[gpui::test]
fn a_refusal_covered_by_search_results_marks_its_row_until_the_page_is_drawn(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    for open_another_page in [true, false] {
        refuse_after(&mut helm, cx, Field::Folder, |cx| search_for(cx, "clone"));
        assert!(drawn(cx, "settings-search-heading"), "the search stays");
        assert!(test_support::focus_in(cx, "settings-search-field"));
        let row = checkouts_row(cx).expect("Checkouts matches the search");
        assert!(
            row.starts_with("Checkouts (") && row.ends_with(", save failed)"),
            "{row}"
        );
        if open_another_page {
            search_for(cx, "idle auto-suspend");
            keys(cx, "enter");
            assert_eq!(heading(cx).as_deref(), Some("Hosts"), "the premise");
            assert_eq!(checkouts_row(cx).as_deref(), Some(CHECKOUTS_FAILED));
            click_section(cx, Section::Checkouts);
        } else {
            keys(cx, "escape");
        }
        assert_refusal_seen(cx, Field::Folder);
    }
}

/// R-6EQWQ: someone who pressed Save and waited is shown what went wrong, wherever the page went by itself. Specified:
/// a folder saved, another page shown without any key or click, then the save refused: Checkouts is shown with the
/// reason and no mark.
#[gpui::test]
fn a_page_save_refused_with_no_input_since_shows_its_page(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    refuse_after(&mut helm, cx, Field::Folder, |cx| {
        cx.update(|window, cx| {
            let dialog =
                layers::last_opened::<super::SettingsDialog>(cx).expect("Settings is open");
            dialog.update(cx, |dialog, cx| dialog.show(Section::Sessions, window, cx));
        });
        settle(cx);
        assert_eq!(heading(cx).as_deref(), Some("Sessions"), "the premise");
    });
    assert_refusal_seen(cx, Field::Folder);
}

/// The footer stays visible even when the reason Save failed is far below the fold. A refusal should scroll
/// to that reason without moving focus. Clicking into search while the reply is out cancels even the scroll.
#[gpui::test]
fn a_refused_ntfy_page_save_scrolls_only_if_the_user_waited(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    show_ntfy(&mut helm, cx, ntfy("https://ntfy.sh", "", "default", false));
    into_view(cx, "ntfy-enabled");
    click(cx, "ntfy-enabled");
    for moved_on in [false, true] {
        let (save, body) = save_ntfy(&mut helm, cx);
        assert_eq!(body["enabled"], true);
        assert_eq!(body["topic"], "");
        // Tab to Save passes the last fields. Wheel back up without counting as new input (R-8E0C9).
        into_view(cx, "ntfy-enabled");
        assert!(bounds(cx, "ntfy-send-test").top() > bounds(cx, DIALOG_BODY).bottom());
        if moved_on {
            click(cx, "settings-search-field");
            assert!(test_support::focus_in(cx, "settings-search-field"));
        } else {
            assert_eq!(focused_id(cx).as_deref(), Some(NOTIFICATIONS_SAVE));
        }
        let before = bounds(cx, "ntfy-enabled").top();
        let reason = "enter a topic before enabling ntfy alerts";
        helm.reply(save, 400, Some(json!(reason)));
        settle(cx);
        assert_eq!(label_of(cx, "ntfy-error").as_deref(), Some(reason));
        if moved_on {
            assert_eq!(bounds(cx, "ntfy-enabled").top(), before);
            assert!(test_support::focus_in(cx, "settings-search-field"));
        } else {
            assert!(shows_whole(cx, "ntfy-error", DIALOG_BODY));
            assert_eq!(focused_id(cx).as_deref(), Some(NOTIFICATIONS_SAVE));
        }
    }
}

/// Both paths open Checkouts, but only the sidebar mark promises the reason the command failed. A search for
/// the folder must leave that field in view even after the frame that would have revealed the refusal.
#[gpui::test]
fn a_marked_section_reveals_the_refusal_but_search_reveals_its_own_control(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    for search in [false, true] {
        show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
        assert!(
            bounds(cx, Field::PostClone.selector()).bottom() > bounds(cx, DIALOG_BODY).bottom()
        );
        refuse_after(&mut helm, cx, Field::PostClone, |cx| {
            click_section(cx, Section::Sessions);
        });
        assert_eq!(checkouts_row(cx).as_deref(), Some(CHECKOUTS_FAILED));
        if search {
            search_for(cx, "default checkout folder");
            keys(cx, "enter");
            assert!(test_support::focus_in(cx, Field::Folder.selector()));
            assert!(shows_whole(cx, Field::Folder.selector(), DIALOG_BODY));
            assert_eq!(checkouts_row(cx).as_deref(), Some("Checkouts"));
        } else {
            click_section(cx, Section::Checkouts);
            assert_refusal_seen(cx, Field::PostClone);
            assert!(
                !shows_whole(cx, Field::Folder.selector(), DIALOG_BODY),
                "the premise: revealing the refusal hides the search target"
            );
        }
        click(cx, "settings-footer-close");
        assert!(!any_open(cx));
    }
}

/// R-6EQWQ and R-FCTN5: moving on spares the user a jump, but a close they asked for afterwards still has to say why it
/// did not happen. Specified: a folder saved, Sessions opened and Close pressed while the save is out, then the save
/// refused: Settings stays open on Checkouts with the reason, unmarked, and the next Close closes it.
#[gpui::test]
fn a_close_waiting_on_a_refused_page_save_still_shows_it(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    refuse_after(&mut helm, cx, Field::Folder, |cx| {
        click_section(cx, Section::Sessions);
        click(cx, "settings-footer-close");
        assert!(any_open(cx), "the premise: the close waits for the save");
    });
    assert_refusal_seen(cx, Field::Folder);
    click(cx, "settings-footer-close");
    assert!(!any_open(cx));
}

/// R-6EQWQ: the mark and the unsaved-changes dot say different things and can both hold for one page. Specified: a
/// folder and a post-clone command edited, the page's Save sends the folder first, and its refusal, after Sessions was
/// opened, leaves the command unsaved: the row names both.
#[gpui::test]
fn a_page_with_an_unsaved_edit_and_an_unseen_refusal_says_both(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    fill(cx, Field::PostClone.selector(), "make setup");
    refuse_after(&mut helm, cx, Field::Folder, |cx| {
        click_section(cx, Section::Sessions)
    });
    assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    assert_eq!(
        checkouts_row(cx).as_deref(),
        Some("Checkouts (unsaved changes, save failed)")
    );
}

/// R-6EQWQ and R-0GZCQ: a search that does not match Checkouts takes its marked row away, so a close there would end
/// Settings with nobody told that the command was not saved, and the command's error is below the fold in a small
/// window. Specified: at 720x560, with Sessions or a typed topic left for such a search before the command is refused,
/// Close pressed twice before a frame is drawn clears the search and shows Checkouts scrolled to the reason; the next
/// Close closes Settings, or asks as usual when another page holds an unsaved edit.
#[gpui::test]
fn a_close_shows_an_unseen_refusal_before_it_closes_or_asks(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    for unsaved_elsewhere in [false, true] {
        show_checkouts_with_ntfy_read(&mut helm, cx);
        assert!(
            bounds(cx, Field::PostClone.selector()).bottom() > bounds(cx, DIALOG_BODY).bottom(),
            "the premise: from its top, Checkouts ends above the command field"
        );
        refuse_after(&mut helm, cx, Field::PostClone, |cx| {
            if unsaved_elsewhere {
                type_a_topic(cx);
            } else {
                click_section(cx, Section::Sessions);
            }
            search_for(cx, "idle auto-suspend");
        });
        assert_eq!(checkouts_row(cx), None, "the premise: the row is hidden");

        let close = bounds(cx, "settings-footer-close").center();
        cx.update(|window, cx| {
            test_support::click_before_redraw(close, window, cx);
            test_support::click_before_redraw(close, window, cx);
        });
        settle(cx);
        assert!(any_open(cx), "this close shows the refusal instead");
        assert!(!drawn(cx, "prompt"), "and asks nothing yet");
        assert!(!drawn(cx, "settings-search-heading"));
        assert_refusal_seen(cx, Field::PostClone);

        click(cx, "settings-footer-close");
        assert_eq!(drawn(cx, "prompt"), unsaved_elsewhere);
        assert_eq!(any_open(cx), unsaved_elsewhere);
    }
}

// ---- Closing while work is out -------------------------------------------------------------------------------------

/// R-NR1D5: a close waits for the helm's answer, and a switch that saves at once has no draft for the close
/// question to name, so a close that went on over its refusal would leave the switch snapped back with nobody told
/// why. Specified: a frames-switch save out on Sessions, then Hosts shown and Escape: Settings stays open and asks
/// nothing; the helm's refusal keeps it open, shows Sessions again with the switch's failure line, and still asks
/// nothing.
#[gpui::test]
fn a_refused_switch_save_keeps_a_waiting_close_open_on_its_page(cx: &mut TestAppContext) {
    let frames = Choice::ColorTerminalFrames;
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, frames.id());
    let (id, _) = one_save(&mut helm);
    click(cx, section_button(Section::Hosts));
    keys(cx, "escape");
    assert!(any_open(cx), "Escape waits for the save");
    helm.reply(id, 503, Some(json!("fixture preference save refused")));
    settle(cx);
    assert!(any_open(cx), "the refusal keeps Settings open");
    assert!(!drawn(cx, "prompt"), "and asks nothing");
    assert_eq!(
        heading(cx).as_deref(),
        Some("Sessions"),
        "on the switch's page"
    );
    assert!(drawn(cx, &frames.error_id()), "with its failure line");
}

/// R-NR1D5 and R-FCTN5: a refusal that stops a close keeps Settings open on its page, which tells the person why only
/// if the refusal is on screen. A switch's failure line sits under the switch inside the scrolling page, and Checkouts'
/// spare switch sits below both fields, so showing that page from its top, as a page change does, leaves
/// the line below the fold and Escape looks ignored. Specified: in a window 560 pixels tall, where Checkouts shown from
/// its top ends above the spare switch, the switch turned on from the keyboard, Sessions shown and Escape pressed; the
/// helm's refusal shows Checkouts with the spare switch's failure line wholly inside the body's visible part.
///
/// The switch, its help and the failure line together fill most of the page at this height, the smallest the window
/// allows. Whether they fit depends on how the help wraps, so the test uses the real text system (R-VE9DD); the
/// simulated one's wider letters give the help more lines than any user gets.
#[test]
fn a_refused_switch_stays_visible_after_focus_leaves_the_departing_page() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
        cx.simulate_resize(size(px(720.), px(560.)));
        settle(cx);
        show_checkouts(&mut helm, cx, Value::Null, Value::Null, false);
        assert!(
            bounds(cx, super::checkouts::SPARE_ID).top() > bounds(cx, DIALOG_BODY).bottom(),
            "the premise: from its top, the page ends above the switch"
        );
        reach(cx, super::checkouts::SPARE_ID);
        keys(cx, "space");
        let (save, body) = one_put(&mut helm, "/api/checkout-spare");
        assert_eq!(body, json!({ "enabled": true }), "the premise");
        click_section(cx, Section::Sessions);
        // The sidebar survives the switch. Focus must leave with the page to exercise recovery.
        reach(cx, Choice::NameSessionsOnQuickLaunch.id());
        keys(cx, "escape");
        assert!(any_open(cx), "the premise: Escape waits for the save");
        helm.reply(save, 503, Some(json!("fixture spare save refused")));
        settle(cx);
        assert!(any_open(cx), "the refusal keeps Settings open");
        assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
        assert!(
            shows_whole(cx, super::checkouts::SPARE_ERROR_ID, DIALOG_BODY),
            "the failure line {:?} is inside the body's visible part {:?}",
            bounds(cx, super::checkouts::SPARE_ERROR_ID),
            bounds(cx, DIALOG_BODY)
        );
    });
}

/// R-NR1D5 and R-FCTN5: the refusal brought into view is the one that stopped the close. Notifications keeps a failed
/// Send test's line at its very bottom, and scrolling there for every refusal on the page would carry a refused Sounds
/// switch near the top, and its own failure line, out of view. Specified: in a window 560 pixels tall, where
/// Notifications scrolled to its end does not show the SSH sign-in sound switch, with a failed Send test still shown,
/// that switch turned on from the keyboard, Sessions shown and Escape pressed; the helm's refusal of the switch shows
/// Notifications again with the switch's failure line wholly inside the body's visible part.
#[gpui::test]
fn a_waiting_close_shows_the_refused_sounds_switch_not_an_older_ntfy_error(
    cx: &mut TestAppContext,
) {
    let sound = Choice::SoundSshSignIn;
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    settle(cx);
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "default", false),
    );
    reach(cx, "ntfy-send-test");
    keys(cx, "space");
    let requests = sent(&mut helm);
    assert_eq!(requests.len(), 1, "the premise: {requests:?}");
    helm.reply(
        requests[0].id,
        503,
        Some(json!("fixture test send refused")),
    );
    settle(cx);
    assert!(
        painted(cx).contains("fixture test send refused"),
        "the premise: the failed test's line is shown"
    );
    wheel(cx, -5000.);
    assert!(
        !shows_whole(cx, sound.id(), DIALOG_BODY),
        "the premise: the page's end does not show the switch"
    );

    reach(cx, sound.id());
    keys(cx, "space");
    let (save, _) = one_save(&mut helm);
    // Away from Notifications, only the resumed close can bring it back, so the heading below proves the close ran.
    click_section(cx, Section::Sessions);
    keys(cx, "escape");
    assert!(any_open(cx), "the premise: Escape waits for the save");
    helm.reply(save, 503, Some(json!("fixture preference save refused")));
    settle(cx);
    assert!(any_open(cx), "the refusal keeps Settings open");
    assert_eq!(heading(cx).as_deref(), Some("Notifications"));
    // The bounds lookup takes a static selector, and the switch's error id is built from the switch's own.
    let error: &'static str = sound.error_id().leak();
    assert!(
        shows_whole(cx, error, DIALOG_BODY),
        "the switch's failure line {:?} is inside the body's visible part {:?}",
        bounds(cx, error),
        bounds(cx, DIALOG_BODY)
    );
}

/// R-NR1D5 and R-FCTN5: a refused switch in the middle of a long page is shown too, not only one near either end.
/// Notifications' Check for announcements switch sits below the fold from the page's top and above the view at its
/// end, so neither a page shown from its top nor one scrolled to its end shows its failure line. Specified: in a
/// window 560 pixels tall, where Notifications shows the switch neither from its top nor at its end, the switch turned
/// off from the keyboard, Sessions shown and Escape pressed; the helm's refusal shows Notifications with the switch's
/// failure line wholly inside the body's visible part.
#[gpui::test]
fn a_refused_switch_mid_page_is_scrolled_into_view_when_it_stops_a_close(cx: &mut TestAppContext) {
    let announcements = Choice::CheckAnnouncements;
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    settle(cx);
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "default", false),
    );
    assert!(
        bounds(cx, announcements.id()).top() > bounds(cx, DIALOG_BODY).bottom(),
        "the premise: from its top, the page ends above the switch"
    );
    wheel(cx, -5000.);
    assert!(
        bounds(cx, announcements.id()).bottom() < bounds(cx, DIALOG_BODY).top(),
        "the premise: at its end, the page starts below the switch"
    );
    wheel(cx, 5000.);
    reach(cx, announcements.id());
    keys(cx, "space");
    let (save, _) = one_save(&mut helm);
    click_section(cx, Section::Sessions);
    keys(cx, "escape");
    assert!(any_open(cx), "the premise: Escape waits for the save");
    helm.reply(save, 503, Some(json!("fixture preference save refused")));
    settle(cx);
    assert!(any_open(cx), "the refusal keeps Settings open");
    assert_eq!(heading(cx).as_deref(), Some("Notifications"));
    let error: &'static str = announcements.error_id().leak();
    assert!(
        shows_whole(cx, error, DIALOG_BODY),
        "the switch's failure line {:?} is inside the body's visible part {:?}",
        bounds(cx, error),
        bounds(cx, DIALOG_BODY)
    );
}

/// R-NR1D5 and R-FCTN5: Terminal's web link choice saves like a switch, and its failure line sits under the whole
/// group, just below the fold of a short window when Terminal is shown from its top. The choice has no search target
/// (search opens a choice group at its section's top), so the close reveals it on its own, through the option Tab
/// enters the group on. Specified: in a window 560 pixels tall, where Terminal shown from its top ends inside the link
/// choice and Terminal scrolled to its end cuts off the choice's first option, "Pass the click on only" clicked,
/// Sessions shown and Escape pressed; the helm's refusal shows Terminal, back on the stored first option, with the
/// choice's failure line wholly inside the body's visible part.
///
/// The first option and the failure line together nearly fill the page at this height, the smallest the window
/// allows. Whether they fit depends on how the options' descriptions wrap, so the test uses the real text system
/// (R-VE9DD); the simulated one's wider letters add a line that no user gets.
#[test]
fn a_refused_link_choice_is_scrolled_into_view_when_it_stops_a_close() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
        cx.simulate_resize(size(px(720.), px(560.)));
        settle(cx);
        open_settings(cx);
        on_the_mac(cx);
        click_section(cx, Section::Terminal);
        assert!(
            bounds(cx, super::terminal::ID).bottom() > bounds(cx, DIALOG_BODY).bottom(),
            "the premise: from its top, the page ends inside the choice"
        );
        wheel(cx, -5000.);
        assert!(
            !shows_whole(cx, INTERCEPT, DIALOG_BODY),
            "the premise: the page's end cuts off the choice's first option, so the bottom alone does not reveal the choice"
        );
        into_view(cx, PROGRAM);
        click(cx, PROGRAM);
        let (save, body) = one_save(&mut helm);
        assert_eq!(
            body,
            json!({ "terminal_link_click": "program" }),
            "the premise"
        );
        click_section(cx, Section::Sessions);
        keys(cx, "escape");
        assert!(any_open(cx), "the premise: Escape waits for the save");
        helm.reply(save, 503, Some(json!("fixture preference save refused")));
        settle(cx);
        assert!(any_open(cx), "the refusal keeps Settings open");
        assert_eq!(heading(cx).as_deref(), Some("Terminal"));
        assert!(
            shows_whole(cx, super::terminal::ERROR_ID, DIALOG_BODY),
            "the choice's failure line {:?} is inside the body's visible part {:?}",
            bounds(cx, super::terminal::ERROR_ID),
            bounds(cx, DIALOG_BODY)
        );
        assert!(
            shows_whole(cx, INTERCEPT, DIALOG_BODY),
            "and so is the stored option the choice went back to"
        );
    });
}

/// Start a preference write without involving a Settings form. Only the operation store
/// can tell Settings when this write finishes.
fn start_independent_preference_save(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    let started = cx.update(|_, cx| {
        let operations = session::current_operations(cx).expect("the premise: a UI session");
        let command = Choice::ColorTerminalFrames
            .command(true)
            .expect("the path builds");
        operations.update(cx, |operations, cx| {
            operations.start(&OpKey::preferences(), command, cx, |_, _| {})
        })
    });
    assert!(started.is_ok(), "the premise: the outside save is out");
    one_save(helm).0
}

/// An independent preference write can start after Close lists the drafts. Discard waits
/// for the write, then asks again with the draft intact so the user can still keep it.
#[gpui::test]
fn discard_waits_for_an_independent_preference_save_and_asks_again(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click_section(cx, Section::AddCustomAgent);
    fill(cx, "custom-agent-name", "Fixture Agent");
    ask_to_close_over_a_draft(cx);
    let id = start_independent_preference_save(&mut helm, cx);
    click(cx, "prompt-alternative-0");
    assert!(any_open(cx));
    assert!(!drawn(cx, "prompt"));
    assert_eq!(add_draft(cx).display_name, "Fixture Agent");
    helm.reply(id, 204, None);
    settle(cx);
    assert_eq!(
        label_of(cx, "settings-close-unsaved").as_deref(),
        Some("Unsaved: Add custom agent")
    );
    assert_eq!(add_draft(cx).display_name, "Fixture Agent");
    click(cx, "prompt-alternative-0");
    assert!(!any_open(cx));
    assert_eq!(sent(&mut helm), []);
}

/// Without a form to resume the close, Escape would wait forever if Settings missed
/// the operation store's notification. It must close as soon as the write succeeds.
#[gpui::test]
fn a_close_waits_for_a_preference_save_no_settings_form_owns(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let id = start_independent_preference_save(&mut helm, cx);
    keys(cx, "escape");
    assert!(any_open(cx), "Escape waits for the outside save");
    assert!(!drawn(cx, "prompt"));
    helm.reply(id, 204, None);
    settle(cx);
    assert!(
        !any_open(cx),
        "the store's notification let the close go on"
    );
}

/// A waiting close belongs to the press that asked for it: input after that press means the person went on with
/// something else, and closing Settings under them when the save answers would take that away (R-NR1D5: any input
/// meanwhile cancels the close). Specified: a frames-switch save out and Escape; then Hosts shown; the save's answer
/// leaves Settings open on Hosts with nothing asked.
#[gpui::test]
fn input_after_a_waiting_close_cancels_it(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, Choice::ColorTerminalFrames.id());
    let (id, _) = one_save(&mut helm);
    keys(cx, "escape");
    assert!(any_open(cx), "the premise: Escape waits");
    click(cx, section_button(Section::Hosts));
    helm.reply(id, 204, None);
    settle(cx);
    assert!(any_open(cx), "the later input cancelled the close");
    assert!(!drawn(cx, "prompt"));
    assert_eq!(heading(cx).as_deref(), Some("Hosts"));
}

/// The tunnel switch's two saves go through their own paths (off saves at once, on through the warning's Allow), and
/// neither may be cut off by closing Settings (R-NR1D5). The off save is a switch's save, which a close waits for. Allow's
/// save keeps its warning up over Settings until it answers (R-GYPW2), and the busy warning holds Escape (R-YC8V2), so
/// Settings stays open under it (R-56SP9) and a refusal is shown in the warning, where it can be retried. Specified:
/// with consent stored, turning tunnels off and pressing Escape keeps Settings open with nothing asked; the helm's push
/// and answer close it. Then, in a new opening with no consent, Allow's save out and Escape keep both the warning and
/// Settings open; the helm's refusal keeps them open with its words in the warning and nothing under the switch; Cancel
/// closes the warning and leaves Settings open.
#[gpui::test]
fn a_close_waits_for_either_tunnel_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = show_terminal(cx, &consent_row(true));
    click(cx, TUNNELS);
    let (off, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "tunnel_consent": false }));
    keys(cx, "escape");
    assert!(any_open(cx), "Escape waits for the off save");
    assert!(!drawn(cx, "prompt"));
    push(&mut helm, &consent_row(false), cx);
    helm.reply(off, 204, None);
    settle(cx);
    assert!(!any_open(cx), "the answered off save let the close go on");

    open_settings(cx);
    on_the_mac(cx);
    click(cx, section_button(Section::Terminal));
    click(cx, TUNNELS);
    click(cx, "prompt-confirm");
    let (allow, body) = one_save(&mut helm);
    assert_eq!(body, json!({ "tunnel_consent": true }));
    keys(cx, "escape");
    assert!(warning_up(cx), "the busy warning holds Escape");
    assert!(drawn(cx, TUNNELS), "and Settings stays open under it");
    helm.reply(allow, 503, Some(json!("fixture consent refused")));
    settle(cx);
    assert!(warning_up(cx), "the refusal keeps the warning up");
    assert_eq!(
        label_of(cx, crate::terminal::tunnels::CONSENT_REFUSAL_ID).as_deref(),
        Some("fixture consent refused"),
        "with the helm's words inside it"
    );
    assert!(drawn(cx, TUNNELS), "over Settings");
    assert_eq!(tunnel_failure(cx), None, "and nothing under the switch");
    click(cx, "prompt-cancel");
    assert!(!warning_up(cx), "Cancel closed the warning");
    assert!(drawn(cx, TUNNELS), "and left Settings open");
}

/// The hook setup switch saves through its own route, not the preference row, yet under the same key, so a close must
/// wait for it as for any switch. Specified: Settings opened at Grok's hook setup with setup on; turning it off sends
/// its `PUT`; Escape keeps Settings open with nothing asked; the helm's answer closes it.
#[gpui::test]
fn a_close_waits_for_the_hook_setup_switch(cx: &mut TestAppContext) {
    let (mut helm, cx, gear) = open_rail(cx, &Preferences::default());
    let agent = crate::hook_setup::HookAgent::Grok;
    cx.update(|window, cx| {
        super::open_at_hook_setup(agent, &gear, &Mark::take(cx), window, cx);
    });
    settle(cx);
    let reads = sent_reads(&mut helm);
    let [(trust_read, _), (read, _)] = reads.as_slice() else {
        panic!("Grok's trust and hook setup reads: {reads:?}")
    };
    helm.reply(
        *trust_read,
        200,
        Some(json!({ "enabled": false, "hint_dismissed": false })),
    );
    helm.reply(*read, 200, Some(json!({ "enabled": true })));
    settle(cx);
    assert_eq!(switch_on(cx, agent.id()), Some(true), "the premise");
    reach(cx, agent.id());
    keys(cx, "space");
    let (save, body) = one_put(&mut helm, "/api/agent-hook-setup/grok");
    assert_eq!(body, json!({ "enabled": false }));
    keys(cx, "escape");
    assert!(any_open(cx), "Escape waits for the hook save");
    assert!(!drawn(cx, "prompt"));
    helm.reply(save, 204, None);
    settle(cx);
    assert!(!any_open(cx), "the answered save let the close go on");
}

/// Send test holds the ntfy form even when it has no draft, so the close question would have nothing to name and a
/// close that went on would drop the test's outcome unseen. Specified: with the saved form clean, Send test out and
/// Escape keep Settings open with nothing asked; the test's answer closes Settings.
#[gpui::test]
fn a_close_waits_for_a_test_on_a_clean_ntfy_form(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "default", false),
    );
    assert!(
        !drawn(cx, "settings-unsaved"),
        "the premise: the form is clean"
    );
    reach(cx, "ntfy-send-test");
    keys(cx, "space");
    let requests = sent(&mut helm);
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].path, "/api/ntfy-alerts/test");
    keys(cx, "escape");
    assert!(any_open(cx), "Escape waits for the test");
    assert!(!drawn(cx, "prompt"));
    helm.reply(requests[0].id, 204, None);
    settle(cx);
    assert!(!any_open(cx), "the answered test let the close go on");
}

// ---- Notifications: ntfy alerts ------------------------------------------------------------------------------------

/// The helm's ntfy settings as its route answers them, on `server` with the given topic, priority and token presence.
fn ntfy(server: &str, topic: &str, priority: &str, token_set: bool) -> Value {
    json!({ "enabled": false, "server_url": server, "topic": topic, "priority": priority, "token_set": token_set })
}

/// Open Settings and show Notifications, returning the id of the one read that sent.
fn show_notifications(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    open_settings(cx);
    assert_eq!(sent(helm), [], "the premise: Sessions reads nothing");
    turn_to_notifications(helm, cx)
}

/// From an open Settings that has not shown Notifications yet, show it, returning the id of the one read that sent.
fn turn_to_notifications(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    click_section(cx, Section::Notifications);
    let reads = sent_reads(helm);
    let paths: Vec<&str> = reads.iter().map(|(_, path)| path.as_str()).collect();
    assert_eq!(paths, ["/api/ntfy-alerts"], "one read of the settings");
    reads[0].0
}

/// Show Notifications and answer its read with `stored`.
fn show_ntfy(helm: &mut FakeHelm, cx: &mut VisualTestContext, stored: Value) {
    let read = show_notifications(helm, cx);
    helm.reply(read, 200, Some(stored));
    settle(cx);
}

/// [`turn_to_notifications`], with its read answered with `stored`: for tests that come from another page, where
/// [`show_ntfy`] would try to open Settings again.
fn turn_to_ntfy(helm: &mut FakeHelm, cx: &mut VisualTestContext, stored: Value) {
    let read = turn_to_notifications(helm, cx);
    helm.reply(read, 200, Some(stored));
    settle(cx);
}

/// Turn the wheel by `delta` pixels over the page (negative scrolls toward the end). It turns over the page's
/// padding so the page takes the event even if a field such as Checkouts' multiline command also scrolls.
pub(super) fn wheel(cx: &mut VisualTestContext, delta: f32) {
    let body = bounds(cx, DIALOG_BODY);
    cx.simulate_event(gpui::ScrollEvent {
        position: gpui::point(body.left() + px(10.), body.center().y),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(delta))),
        ..Default::default()
    });
    settle(cx);
}

/// Wheel the dialog's body until the element drawn under `selector` shows whole in it, as a user scrolls to a control
/// before clicking it. A click lands wherever the element's center is drawn, and below the body's fold that is the
/// footer or nothing: the Sounds sub-heading above the ntfy form puts the form's lower fields there.
pub(super) fn into_view(cx: &mut VisualTestContext, selector: &'static str) {
    for _ in 0..60 {
        if shows_whole(cx, selector, DIALOG_BODY) {
            return;
        }
        let below = bounds(cx, selector).top() > bounds(cx, DIALOG_BODY).top();
        wheel(cx, if below { -40. } else { 40. });
    }
    panic!("{selector} never showed whole in the dialog's body");
}

/// Replace the text of the field drawn under `selector` with `text`, as the user would, scrolling it into view first.
pub(super) fn fill(cx: &mut VisualTestContext, selector: &'static str, text: &str) {
    into_view(cx, selector);
    click(cx, selector);
    crate::test_support::select_all_text(cx);
    if text.is_empty() {
        keys(cx, "backspace");
    } else {
        cx.simulate_input(text);
        test_support::check(cx);
    }
}

/// Tab until the control with element id `id` holds focus, which scrolls it into view: the form is taller than the
/// dialog's body, so a click cannot reach its lower controls. Allow one pass through the presented focus targets,
/// including the navigation rows, so adding pages does not shorten the part of the form this helper can reach.
pub(super) fn reach(cx: &mut VisualTestContext, id: &str) {
    let presented = frame(cx);
    assert!(
        presented
            .iter()
            .any(|node| node.element_id.as_deref() == Some(id) && node.flags.focusable),
        "{id} must be focusable before stepping Tab"
    );
    let focusable = presented.iter().filter(|node| node.flags.focusable).count();
    for _ in 0..=focusable {
        if focused_id(cx).as_deref() == Some(id) {
            return;
        }
        keys(cx, "tab");
    }
    panic!("Tab never reached {id} in a frame with {focusable} focusable nodes");
}

/// What is in front of a leftover's row when an answer from the helm takes the row's Delete away, in the two leftover
/// lists' focus tests: nothing, another dialog over Settings, or an inline Delete question. The question is about that
/// row, or about another one whose Delete was clicked under macOS's rule, where a click takes no focus: closing it
/// gives focus back to the first row's Delete all the same.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum InFront {
    Nothing,
    Dialog,
    Question,
    AnothersQuestion,
}

impl InFront {
    pub(super) const ALL: [InFront; 4] = [
        InFront::Nothing,
        InFront::Dialog,
        InFront::Question,
        InFront::AnothersQuestion,
    ];

    /// Put this in front of the leftover whose Delete holds focus; `another` is the Delete of a different one.
    pub(super) fn open(self, cx: &mut VisualTestContext, another: &'static str) {
        match self {
            InFront::Nothing => return,
            InFront::Dialog => {
                let button = test_support::handle(cx);
                test_support::open_dialog(cx, vec![("over-settings", button.clone())], &button);
            }
            InFront::Question => keys(cx, "space"),
            InFront::AnothersQuestion => {
                cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
                into_view(cx, another);
                click(cx, another);
            }
        }
        assert!(
            drawn(cx, "over-settings") || drawn(cx, "prompt-confirm"),
            "the premise: {self:?} is open, and focus went into it"
        );
    }

    /// Close it again without agreeing to anything.
    pub(super) fn close(self, cx: &mut VisualTestContext) {
        if self != InFront::Nothing {
            keys(cx, "escape");
        }
        assert!(!drawn(cx, "over-settings") && !drawn(cx, "prompt-confirm"));
    }
}

/// Press Save, and return the one command it sent, which must be the settings' `PUT`: its id and body.
fn save_ntfy(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> (u64, Value) {
    reach(cx, NOTIFICATIONS_SAVE);
    keys(cx, "space");
    let sent = sent(helm);
    assert_eq!(sent.len(), 1, "one command was sent: {sent:?}");
    assert_eq!(
        (sent[0].method, sent[0].path.as_str()),
        (Method::Put, "/api/ntfy-alerts")
    );
    (sent[0].id, sent[0].body.clone().unwrap_or_default())
}

/// The settings live behind a route the helm does not push, so the form reads them when the section first shows, and
/// until that answers the form's defaults are not the stored settings: a Save then would overwrite them (the old
/// "load refusal does not seed an editable default"). Specified: showing Notifications sends one GET; until it
/// answers, the switch takes no click and Save is unavailable; once answered, Save sends the stored server, topic and
/// priority with no token (keep the saved one), and the topic field holds the stored topic, so typing after it extends
/// it; showing Sessions and Notifications again reads nothing more.
#[gpui::test]
fn notifications_reads_its_settings_once_and_stays_locked_until_they_answer(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let read = show_notifications(&mut helm, cx);
    into_view(cx, "ntfy-enabled");
    click(cx, "ntfy-enabled");
    assert_eq!(sent(&mut helm), [], "a form not read yet takes no edit");
    assert_eq!(available(cx, "ntfy-enabled"), Some(false));
    assert!(!drawn(cx, NOTIFICATIONS_SAVE));

    helm.reply(
        read,
        200,
        Some(ntfy("https://ntfy.example", "saved", "high", true)),
    );
    settle(cx);
    assert_eq!(switch_on(cx, "ntfy-enabled"), Some(false));
    assert!(
        !drawn(cx, NOTIFICATIONS_SAVE),
        "the stored values are unchanged"
    );
    fill(cx, "ntfy-topic", "saved-more");
    let (id, body) = save_ntfy(&mut helm, cx);
    let expected = json!({ "enabled": false, "server_url": "https://ntfy.example", "topic": "saved-more",
                               "priority": "high", "token": null, "notify_waiting": true,
                               "notify_blocked": false,
                           "custom_blocked_criteria": "", "ask_agents_when_blocked": false,
                           "grace_period_secs": 10,
                           "quiet_hours": { "enabled": false, "start_hour": 22, "end_hour": 7,
                                            "priority": "low" } });
    assert_eq!(body, expected);
    assert_eq!(
        preference_work(cx),
        Some(Work::Save),
        "under the preferences key"
    );
    let stored = ntfy("https://ntfy.example", "saved-more", "high", true);
    helm.reply(id, 200, Some(stored));
    settle(cx);
    click(cx, section_button(Section::Sessions));
    click(cx, section_button(Section::Notifications));
    assert_eq!(sent(&mut helm), [], "read once per opening");
}

/// A maintainer's Send test arrived while no real alert ever did: a test proves the server and topic, not that alerts
/// are on. So the form says what the saved settings do beside Send test, and the waiting alert has its own switch.
/// Specified: with alerts saved off, the line beside Send test reads [`ntfy::OFF_LINE`] and the waiting switch is on;
/// turning the master switch on changes the line to [`ntfy::UNSAVED_LINE`]; turning the waiting switch off and saving
/// sends `"enabled": true` and `"notify_waiting": false`; once the helm answers with those (blocked alerts off too),
/// the line reads [`ntfy::EVENTS_OFF_LINE`]. Enabling blocked alerts alone leaves the instruction off and warns
/// about that, even with waiting alerts on. Saving the instruction on clears the warning.
#[gpui::test]
fn the_line_beside_send_test_says_what_the_saved_settings_send(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "default", false),
    );
    assert_eq!(
        label_of(cx, "ntfy-saved-state").as_deref(),
        Some(ntfy::OFF_LINE)
    );
    assert_eq!(switch_on(cx, "ntfy-waiting"), Some(true));

    into_view(cx, "ntfy-enabled");
    click(cx, "ntfy-enabled");
    assert_eq!(
        label_of(cx, "ntfy-saved-state").as_deref(),
        Some(ntfy::UNSAVED_LINE)
    );
    reach(cx, "ntfy-waiting");
    keys(cx, "space");
    assert_eq!(switch_on(cx, "ntfy-waiting"), Some(false));
    let (id, body) = save_ntfy(&mut helm, cx);
    assert_eq!(
        (body["enabled"].clone(), body["notify_waiting"].clone()),
        (json!(true), json!(false))
    );
    let mut stored = ntfy("https://ntfy.sh", "alerts", "default", false);
    stored["enabled"] = json!(true);
    stored["notify_waiting"] = json!(false);
    helm.reply(id, 200, Some(stored.clone()));
    settle(cx);
    assert_eq!(
        label_of(cx, "ntfy-saved-state").as_deref(),
        Some(ntfy::EVENTS_OFF_LINE)
    );
    reach(cx, "ntfy-blocked");
    keys(cx, "space");
    let (id, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["notify_blocked"], json!(true));
    assert_eq!(body["ask_agents_when_blocked"], json!(false));
    stored["notify_blocked"] = json!(true);
    stored["ask_agents_when_blocked"] = json!(false);
    helm.reply(id, 200, Some(stored.clone()));
    settle(cx);
    assert!(drawn(cx, "ntfy-saved"), "the premise: the save is done");
    assert_eq!(
        label_of(cx, "ntfy-saved-state").as_deref(),
        Some(ntfy::ASK_OFF_LINE)
    );

    reach(cx, "ntfy-waiting");
    keys(cx, "space");
    let (id, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["notify_waiting"], json!(true));
    stored["notify_waiting"] = json!(true);
    helm.reply(id, 200, Some(stored.clone()));
    settle(cx);
    assert_eq!(
        label_of(cx, "ntfy-saved-state").as_deref(),
        Some(ntfy::ASK_OFF_LINE)
    );
    reach(cx, "blocked-ask-agents");
    keys(cx, "space");
    assert_eq!(
        label_of(cx, "ntfy-saved-state").as_deref(),
        Some(ntfy::UNSAVED_LINE)
    );
    let (id, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["ask_agents_when_blocked"], json!(true));
    assert_eq!(body["notify_blocked"], json!(true));
    stored["ask_agents_when_blocked"] = json!(true);
    helm.reply(id, 200, Some(stored));
    settle(cx);
    assert!(drawn(cx, "ntfy-saved"), "the premise: the save is done");
    assert!(!drawn(cx, "ntfy-saved-state"));
}

/// A pasted subscription URL often includes the topic. Warn for an exact last segment only,
/// and let Save submit both fields unchanged since a reverse proxy can use that path.
#[gpui::test]
fn a_topic_in_the_server_url_warns_without_blocking_save(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(&mut helm, cx, ntfy("https://ntfy.sh", "", "default", false));
    let hint = "ntfy-topic-in-server";
    let server = " https://example.test/prefix/alerts// ";
    fill(cx, "ntfy-server", server);
    assert!(!drawn(cx, hint), "an empty topic is no match");
    fill(cx, "ntfy-topic", "prefix");
    assert!(!drawn(cx, hint), "only the last non-empty segment counts");
    fill(cx, "ntfy-topic", " alerts ");
    let warning = label_of(cx, hint).expect("the warning is readable");
    assert!(warning.contains("server URL") && warning.contains("Topic"));
    let (id, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["server_url"], server);
    assert_eq!(body["topic"], " alerts ");
    helm.reply(
        id,
        200,
        Some(ntfy(
            "https://example.test/prefix/alerts",
            "alerts",
            "default",
            false,
        )),
    );
    settle(cx);
    assert!(drawn(cx, "ntfy-saved"));
    assert!(!drawn(cx, NOTIFICATIONS_SAVE));
    assert_eq!(label_of(cx, hint), Some(warning));
}

/// Both a server reply and a transport cause come from the helm as unescaped text.
/// Settings must expose the control characters once, even at the end of the
/// accessible name where trimming whitespace would swallow a line separator.
#[gpui::test]
fn send_test_escapes_http_and_transport_refusals_once(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "default", false),
    );
    for prefix in [
        "The ntfy server refused the alert (HTTP 500)",
        "The ntfy server could not be reached",
    ] {
        reach(cx, "ntfy-send-test");
        keys(cx, "space");
        let (test, _) = one_command(&mut helm, Method::Post, "/api/ntfy-alerts/test");
        helm.reply(
            test,
            502,
            Some(json!(format!("{prefix}: denied\n\u{202e}\u{2028}"))),
        );
        settle(cx);
        assert_eq!(
            label_of(cx, "ntfy-tested"),
            Some(format!("{prefix}: denied<U+000A><U+202E><U+2028>"))
        );
    }
}

/// The user can say what counts as blocked, and must see Farhelm's own wording while they have not, without the box
/// being filled with a copy of it that would stop following later changes. Specified: with no custom criteria stored,
/// the criteria field is empty and Farhelm's default is shown under it; typing criteria hides the default and offers
/// Reset to default; Save sends the typed text; once stored, Reset to default empties the field, shows the default
/// again, and Save sends an empty string, which the helm reads as the default.
#[gpui::test]
fn the_blocked_criteria_field_shows_the_default_and_resets_to_it(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "default", false),
    );
    let shown_default = |cx: &mut VisualTestContext| {
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("ntfy-default-criteria"))
            .and_then(|node| node.value.map(|value| value.to_string()))
    };
    assert_eq!(
        shown_default(cx),
        Some(format!(
            "Farhelm's default: {}",
            farhelm_proto::ntfy::DEFAULT_BLOCKED_CRITERIA
        ))
    );
    assert!(!drawn(cx, "ntfy-criteria-reset"));
    fill(cx, "ntfy-blocked-criteria", "the build is red");
    assert!(!drawn(cx, "ntfy-default-criteria"));
    assert!(drawn(cx, "ntfy-criteria-reset"));
    assert_card_discard(cx, "ntfy-criteria-reset", true);
    let (id, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["custom_blocked_criteria"], json!("the build is red"));
    let mut stored = ntfy("https://ntfy.sh", "alerts", "default", false);
    stored["custom_blocked_criteria"] = json!("the build is red");
    helm.reply(id, 200, Some(stored));
    settle(cx);
    assert!(
        drawn(cx, "ntfy-criteria-reset") && shown_default(cx).is_none(),
        "the premise: the stored criteria fill the field"
    );
    assert_card_discard(cx, "ntfy-criteria-reset", false);
    into_view(cx, "ntfy-criteria-reset");
    click(cx, "ntfy-criteria-reset");
    assert!(shown_default(cx).is_some());
    let (_, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["custom_blocked_criteria"], json!(""));
}

/// "Ask agents to notify when blocked" must work with or without ntfy, and an upgraded configuration that never stored
/// the choice must show what it did before: asking exactly while ntfy alerts and their blocked switch were both on.
/// Specified: with ntfy and blocked alerts stored on and no choice stored, the Ask agents switch, in the Blocked agents
/// card, shows on and nothing is unsaved; turning the ntfy master switch off and saving sends
/// `"ask_agents_when_blocked": true` with `"enabled": false`; once the helm answers with that, the switch still shows
/// on.
#[gpui::test]
fn asking_agents_when_blocked_upgrades_and_saves_independently_of_ntfy(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let mut stored = ntfy("https://ntfy.sh", "alerts", "default", false);
    stored["enabled"] = json!(true);
    stored["notify_blocked"] = json!(true);
    show_ntfy(&mut helm, cx, stored);
    assert!(
        drawn(cx, "blocked-agents") && drawn(cx, "ntfy-alerts"),
        "two cards"
    );
    assert!(
        bounds(cx, "blocked-ask-agents").bottom() < bounds(cx, "ntfy-enabled").top(),
        "the Blocked agents card, with its switch, comes before the ntfy alerts card"
    );
    assert_eq!(switch_on(cx, "blocked-ask-agents"), Some(true));
    assert!(!drawn(cx, "ntfy-saved-state"), "nothing unsaved or off");

    into_view(cx, "ntfy-enabled");
    click(cx, "ntfy-enabled");
    let (id, body) = save_ntfy(&mut helm, cx);
    assert_eq!(
        (
            body["enabled"].clone(),
            body["ask_agents_when_blocked"].clone()
        ),
        (json!(false), json!(true))
    );
    let mut saved = ntfy("https://ntfy.sh", "alerts", "default", false);
    saved["notify_blocked"] = json!(true);
    saved["ask_agents_when_blocked"] = json!(true);
    helm.reply(id, 200, Some(saved));
    settle(cx);
    assert_eq!(
        switch_on(cx, "blocked-ask-agents"),
        Some(true),
        "the stored choice outlives the ntfy switch"
    );
}

/// The Ask agents switch alone, on a configuration that never asked, must save the choice without turning ntfy on.
/// Specified: over settings stored off with no choice, the switch shows off; turning it on and saving sends
/// `"ask_agents_when_blocked": true` with `"enabled": false` and `"notify_blocked": false`.
#[gpui::test]
fn asking_agents_when_blocked_turns_on_without_ntfy(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "default", false),
    );
    assert_eq!(switch_on(cx, "blocked-ask-agents"), Some(false));
    into_view(cx, "blocked-ask-agents");
    click(cx, "blocked-ask-agents");
    let (_, body) = save_ntfy(&mut helm, cx);
    assert_eq!(
        (
            body["ask_agents_when_blocked"].clone(),
            body["enabled"].clone(),
            body["notify_blocked"].clone()
        ),
        (json!(true), json!(false), json!(false))
    );
}

/// The blocked switch decides whether an agent's `farhelm agent notify` reaches the user's phone, so the form must show
/// what the helm stores and send what the user chose. Specified: with the helm storing blocked alerts on, the Agent is
/// blocked switch shows on and the form has no unsaved changes; turning it off shows the unsaved line, and Save sends
/// `"notify_blocked": false`.
#[gpui::test]
fn the_blocked_switch_shows_and_saves_the_stored_choice(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let mut stored = ntfy("https://ntfy.sh", "alerts", "default", false);
    stored["enabled"] = json!(true);
    stored["notify_blocked"] = json!(true);
    show_ntfy(&mut helm, cx, stored);
    assert_eq!(switch_on(cx, "ntfy-blocked"), Some(true));
    assert!(!drawn(cx, "ntfy-saved-state"), "nothing unsaved or off");
    reach(cx, "ntfy-blocked");
    keys(cx, "space");
    assert_eq!(switch_on(cx, "ntfy-blocked"), Some(false));
    assert_eq!(
        label_of(cx, "ntfy-saved-state").as_deref(),
        Some(ntfy::UNSAVED_LINE)
    );
    let (_, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["notify_blocked"], json!(false));
}

/// The grace period decides how long an alert is held for the user to see the session first, so the card must show
/// what the helm stores and send what the user picks. Specified: over
/// stored settings with no grace period (an older helm's answer), the ntfy alerts card shows 10 s chosen, between the
/// blocked switch and the server field, with nothing unsaved; pressing Off shows the unsaved line and Save sends
/// `"grace_period_secs": 0`.
#[gpui::test]
fn the_grace_period_shows_and_saves_the_stored_choice(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "default", false),
    );
    into_view(cx, "ntfy-grace-10 s");
    assert_eq!(switch_on(cx, "ntfy-grace-10 s"), Some(true));
    assert_eq!(switch_on(cx, "ntfy-grace-Off"), Some(false));
    assert!(
        bounds(cx, "ntfy-blocked").bottom() < bounds(cx, "ntfy-grace-10 s").top()
            && bounds(cx, "ntfy-grace-10 s").bottom() < bounds(cx, "ntfy-server").top(),
        "the grace period sits under the event switches and above the connection fields"
    );
    assert!(!drawn(cx, NOTIFICATIONS_SAVE), "nothing unsaved");
    reach(cx, "ntfy-grace-Off");
    keys(cx, "space");
    assert_eq!(switch_on(cx, "ntfy-grace-Off"), Some(true));
    assert_eq!(
        label_of(cx, "ntfy-saved-state").as_deref(),
        Some(ntfy::UNSAVED_LINE)
    );
    let (_, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["grace_period_secs"], json!(0));
}

/// A grace period saved by another client is still shown, not left with nothing chosen. Specified: over stored
/// settings holding 45 seconds, a 45 s segment is drawn and chosen, and nothing is unsaved.
#[gpui::test]
fn a_stored_grace_period_outside_the_presets_is_offered(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let mut stored = ntfy("https://ntfy.sh", "alerts", "default", false);
    stored["grace_period_secs"] = json!(45);
    show_ntfy(&mut helm, cx, stored);
    into_view(cx, "ntfy-grace-45 s");
    assert_eq!(switch_on(cx, "ntfy-grace-45 s"), Some(true));
    assert!(!drawn(cx, NOTIFICATIONS_SAVE), "nothing unsaved");
}

/// R-FN3SH: the settings "are explicitly saved helm configuration", and "The stored token is never returned": the form
/// must send what was typed, show the helm's answer, and then hold no token, or the next Save would send it again,
/// possibly to another server. Specified: a server, topic and token typed, the switch turned on and High pressed in the
/// priority segments, Save sends all five in one `PUT` and shows "Working…" while it is out; the helm's answer shows
/// "ntfy alert settings saved"; a later edit sends the new topic with no token.
#[gpui::test]
fn a_save_sends_the_whole_form_and_holds_no_token_after(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(&mut helm, cx, ntfy("https://ntfy.sh", "", "default", false));
    into_view(cx, "ntfy-enabled");
    click(cx, "ntfy-enabled");
    fill(cx, "ntfy-server", "http://127.0.0.1:9");
    fill(cx, "ntfy-topic", "browser-alerts");
    fill(cx, "ntfy-token", "browser-token");
    reach(cx, "ntfy-priority-High");
    keys(cx, "space");
    assert_eq!(
        switch_on(cx, "ntfy-priority-High"),
        Some(true),
        "High shows pressed"
    );
    assert_eq!(sent(&mut helm), [], "nothing saves before Save");

    let (id, body) = save_ntfy(&mut helm, cx);
    let mut form = json!({ "enabled": true, "server_url": "http://127.0.0.1:9", "topic": "browser-alerts",
                           "priority": "high", "token": "browser-token", "notify_waiting": true,
                           "notify_blocked": false,
                           "custom_blocked_criteria": "", "ask_agents_when_blocked": false,
                           "grace_period_secs": 10,
                           "quiet_hours": { "enabled": false, "start_hour": 22, "end_hour": 7,
                                            "priority": "low" } });
    assert_eq!(body, form);
    assert_eq!(label_of(cx, "ntfy-working").as_deref(), Some("Working…"));
    let stored = json!({ "enabled": true, "server_url": "http://127.0.0.1:9", "topic": "browser-alerts",
                         "priority": "high", "token_set": true });
    helm.reply(id, 200, Some(stored));
    settle(cx);
    assert_eq!(
        label_of(cx, "ntfy-saved").as_deref(),
        Some("ntfy alert settings saved")
    );
    assert!(!drawn(cx, "ntfy-working"));

    assert!(
        !drawn(cx, NOTIFICATIONS_SAVE),
        "acknowledgment leaves no draft"
    );
    fill(cx, "ntfy-topic", "next-topic");
    let (_, body) = save_ntfy(&mut helm, cx);
    form["topic"] = json!("next-topic");
    form["token"] = Value::Null;
    assert_eq!(body, form, "the token field was emptied");
}

/// R-FN3SH: "Save refusals appear inline", and R-EV4ZQ: Settings "keeps unsaved fields, outcome lines and pending saves
/// across section switches". The helm refuses a bad topic with its own fixed words, and the user must be able to
/// correct the form rather than retype it. Specified: a topic with a slash, saved and refused, shows the helm's words
/// as an alert; after showing Sessions and Notifications again the words are still there and Save sends the same topic;
/// once Settings is closed with Discard in the close question and opened again, the form reads the settings again and
/// Save sends the stored topic.
#[gpui::test]
fn a_refused_save_keeps_the_form_with_the_helms_words_until_closed(cx: &mut TestAppContext) {
    let refusal = "topic must contain at most 64 letters, numbers, underscores or dashes";
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "kept", "default", false),
    );
    fill(cx, "ntfy-topic", "bad/topic");
    let (id, _) = save_ntfy(&mut helm, cx);
    helm.reply(id, 400, Some(json!(refusal)));
    settle(cx);
    assert_eq!(label_of(cx, "ntfy-error").as_deref(), Some(refusal));
    assert!(!drawn(cx, "ntfy-saved"));

    click(cx, section_button(Section::Sessions));
    click(cx, section_button(Section::Notifications));
    assert_eq!(label_of(cx, "ntfy-error").as_deref(), Some(refusal));
    let (id, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["topic"], json!("bad/topic"), "the draft was kept");
    helm.reply(id, 400, Some(json!(refusal)));
    settle(cx);

    keys(cx, "escape");
    click(cx, "prompt-alternative-0");
    assert!(!any_open(cx), "the premise: Settings closed");
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "kept", "default", false),
    );
    assert!(!drawn(cx, "ntfy-error"), "closing discarded the outcome");
    assert!(
        !drawn(cx, NOTIFICATIONS_SAVE),
        "closing discarded the draft"
    );
    reach(cx, "ntfy-enabled");
    keys(cx, "space");
    let (_, body) = save_ntfy(&mut helm, cx);
    assert_eq!(
        body["topic"],
        json!("kept"),
        "the new edit uses the stored topic"
    );
}

/// R-FN3SH: "Changing to another server clears a saved token unless a new one is entered; while the entered server
/// would do that, the form says so before saving", and the token can be cleared on purpose. The hint must follow the
/// helm's same-server rule, or it would promise a removal that does not happen, or stay silent about one that does.
/// Specified: with a token saved, another server shows the hint, also to a screen reader (R-R6TZG); the saved server
/// with a path added hides it; another server with a token typed hides it, and emptying the token brings it back; Save
/// then sends no token. The token field's placeholder, the form's only sign of whether a token is saved, reads "Token
/// saved; leave blank to keep it" on the saved server, "Saved token will be cleared" on another, and "No token saved"
/// once the helm answers that none is. Clear saved token holds the token field read-only, as the old field was: text
/// typed into it then never reaches the form, so with Clear turned off again Save sends no token; with Clear on, Save
/// sends an empty one.
#[gpui::test]
fn another_server_says_a_saved_token_will_be_cleared_before_saving(cx: &mut TestAppContext) {
    let hint = "ntfy-token-origin-hint";
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.example", "alerts", "default", true),
    );
    assert!(!drawn(cx, hint), "the premise: same server, no hint");
    assert!(painted(cx).contains("Token saved; leave blank to keep it"));
    fill(cx, "ntfy-server", "http://localhost:1");
    assert_eq!(
        label_of(cx, hint).as_deref(),
        Some("Changing the server clears the saved token when you save"),
        "another server shows the hint, to a screen reader too"
    );
    assert!(painted(cx).contains("Changing the server clears the saved token when you save"));
    assert!(painted(cx).contains("Saved token will be cleared"));
    fill(cx, "ntfy-server", "https://ntfy.example/prefix");
    assert!(!drawn(cx, hint), "a path stays on the same server");
    fill(cx, "ntfy-server", "http://localhost:1");
    fill(cx, "ntfy-token", "replacement-token");
    assert!(!drawn(cx, hint), "a new token goes with the new server");
    fill(cx, "ntfy-token", "");
    assert!(drawn(cx, hint));

    let (id, body) = save_ntfy(&mut helm, cx);
    assert_eq!(
        (&body["server_url"], &body["token"]),
        (&json!("http://localhost:1"), &Value::Null)
    );
    helm.reply(
        id,
        200,
        Some(ntfy("http://localhost:1", "alerts", "default", false)),
    );
    settle(cx);
    assert!(!drawn(cx, hint), "no token is saved any more");
    assert!(painted(cx).contains("No token saved"));

    reach(cx, "ntfy-clear-token");
    keys(cx, "space");
    fill(cx, "ntfy-token", "typed-while-clearing");
    reach(cx, "ntfy-clear-token");
    keys(cx, "space");
    assert_eq!(
        switch_on(cx, "ntfy-clear-token"),
        Some(false),
        "the premise: Clear is off again"
    );
    assert!(
        !drawn(cx, NOTIFICATIONS_SAVE),
        "the read-only field took no edit"
    );
    assert!(sent(&mut helm).is_empty());
    reach(cx, "ntfy-clear-token");
    keys(cx, "space");
    let (_, body) = save_ntfy(&mut helm, cx);
    assert_eq!(body["token"], json!(""), "an explicit clear");
}

/// The old spec's rule: "Load refusal does not seed an editable default that could overwrite saved settings. Retry
/// obtains an authoritative snapshot before enabling writes." A form whose read failed must not let the defaults it
/// shows be saved over the stored settings, and must say why and let the user read again. Specified: the read refused,
/// its words show as an alert, the switch and Save are unavailable; Retry loading sends the read again, and once it
/// answers the alert is gone and the switch and Save are available.
#[gpui::test]
fn a_failed_read_shows_its_reason_and_retry_reads_again(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let read = show_notifications(&mut helm, cx);
    helm.reply(read, 500, Some(json!("could not read ntfy alert settings")));
    settle(cx);
    assert_eq!(
        label_of(cx, "ntfy-load-error").as_deref(),
        Some("could not read ntfy alert settings")
    );
    assert_eq!(available(cx, "ntfy-enabled"), Some(false));
    assert!(!drawn(cx, NOTIFICATIONS_SAVE));

    reach(cx, "ntfy-retry");
    keys(cx, "space");
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 1, "read again: {reads:?}");
    assert_eq!(reads[0].1, "/api/ntfy-alerts");
    helm.reply(
        reads[0].0,
        200,
        Some(ntfy("https://ntfy.sh", "", "default", false)),
    );
    settle(cx);
    assert!(!drawn(cx, "ntfy-load-error"));
    assert_eq!(available(cx, "ntfy-enabled"), Some(true));
    assert!(!drawn(cx, NOTIFICATIONS_SAVE));
}

/// The topic field of the ntfy form drawn last.
fn topic_input(cx: &mut VisualTestContext) -> crate::components::TextInputState {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<super::SettingsDialog>(cx);
        let dialog = dialog.expect("the premise: Settings is open");
        let form = dialog.read(cx).ntfy.clone();
        form.expect("the premise: Notifications was shown")
            .read(cx)
            .topic_input()
    })
}

/// Linux Ctrl+F belongs to the focused field even when the caret cannot move. Bubbling at that boundary would
/// focus Settings search and send the next typed character there.
#[cfg(target_os = "linux")]
#[gpui::test]
fn ctrl_f_keeps_focus_in_a_settings_field_at_its_end(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_ntfy(&mut helm, cx, ntfy("https://ntfy.sh", "", "default", false));
    fill(cx, "ntfy-topic", "ab");
    let topic = topic_input(cx);
    assert!(cx.update(|window, cx| topic.focus_handle(cx).is_focused(window)));

    keys(cx, "ctrl-a ctrl-f");
    cx.simulate_input("x");
    settle(cx);
    assert_eq!(cx.update(|_, cx| topic.text(cx)).as_ref(), "axb");

    keys(cx, "ctrl-e ctrl-f");
    assert!(cx.update(|window, cx| topic.focus_handle(cx).is_focused(window)));
    cx.simulate_input("y");
    settle(cx);
    assert_eq!(cx.update(|_, cx| topic.text(cx)).as_ref(), "axby");
}

/// R-QDXYX: while a save is in flight the value on screen is the one sent, and the bound field's tests
/// include "a keystroke while saving". This form binds its fields to its draft itself (the drafts module's
/// `DraftInput` saves one field per request), so the same legs are tested here: an edit taken while saving would be
/// marked saved by the reply although it was never sent. Specified: while the `PUT` is unanswered, typing into the
/// topic leaves the field as sent, the switch and the priority segments take no click, and Save sends nothing more; a
/// keystroke that still reaches the form while saving (here by lifting the field's read-only hold, as an event queued
/// before it took effect would) is refused, and the field shows the topic sent again; after the helm refuses, Save
/// sends the first body again. Which of the read-only hold and the put-back stopped the first keystroke is not told
/// apart here: either leaves the field as sent.
#[gpui::test]
fn nothing_edits_the_form_while_its_save_is_in_flight(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(&mut helm, cx, ntfy("https://ntfy.sh", "", "default", false));
    fill(cx, "ntfy-topic", "sent-topic");
    let (id, first) = save_ntfy(&mut helm, cx);
    assert_eq!(preference_work(cx), Some(Work::Save), "the premise: saving");

    // A click on a control scrolled out of the page would miss it, and the form would look locked whether it is or not.
    into_view(cx, "ntfy-topic");
    click(cx, "ntfy-topic");
    cx.simulate_input("typed");
    test_support::check(cx);
    into_view(cx, "ntfy-enabled");
    click(cx, "ntfy-enabled");
    into_view(cx, "ntfy-priority-Urgent");
    click(cx, "ntfy-priority-Urgent");
    assert_eq!(switch_on(cx, "ntfy-enabled"), Some(false));
    assert_eq!(
        switch_on(cx, "ntfy-priority-Urgent"),
        Some(false),
        "the segment took no click"
    );
    assert_eq!(switch_on(cx, "ntfy-priority-Default"), Some(true));
    reach(cx, NOTIFICATIONS_SAVE);
    keys(cx, "space");
    assert_eq!(sent(&mut helm), [], "nothing more was sent");
    let topic = topic_input(cx);
    let text = |cx: &mut VisualTestContext| cx.update(|_, cx| topic.text(cx).to_string());
    assert_eq!(
        text(cx),
        "sent-topic",
        "typing while saving left the field as sent"
    );

    cx.update(|_, cx| topic.set_read_only(false, cx));
    into_view(cx, "ntfy-topic");
    click(cx, "ntfy-topic");
    cx.simulate_input("queued");
    settle(cx);
    assert_eq!(
        text(cx),
        "sent-topic",
        "the queued edit was refused and put back"
    );

    helm.reply(id, 503, Some(json!("fixture ntfy save refused")));
    settle(cx);
    let (_, again) = save_ntfy(&mut helm, cx);
    assert_eq!(again, first, "the form is still the one sent");
}

// ---- A press refused while another save holds the key -----------------------------------------------------------------

/// The role and accessible name of the line saying why a press on `control` sent nothing (`<control>-busy`), if drawn.
fn busy_line(cx: &mut VisualTestContext, control: &str) -> Option<(Option<Role>, Option<String>)> {
    let id = format!("{control}-busy");
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id.as_str()))
        .map(|node| (node.role, node.label.map(|label| label.to_string())))
}

/// The line as an alert with the shared words, as `busy_line` reads it.
fn busy_alert() -> Option<(Option<Role>, Option<String>)> {
    Some((Some(Role::Alert), Some(super::Refused::WORDS.to_owned())))
}

/// Why this matters: every Settings save holds the preference row's key and the operation store queues nothing, so a
/// press that meets another save sends nothing; the old app queued such a press, and one that silently does nothing
/// reads as a broken control. Specified: with one switch's save in flight, a click on another switch sends nothing,
/// leaves it showing the stored value and draws the busy line ([`super::Refused::WORDS`], "Not saved: another
/// operation was in progress. Try again.") as an alert under it; a click on Appearance's Dark moves the line under the
/// group, and a click on Terminal's second link choice under that group; back in Sessions, with the other switch
/// drawn, its line is gone; a second click on the saving switch moves the line there; once the save is answered, a
/// click on the other switch sends its save and no line is left.
#[gpui::test]
fn a_press_during_another_settings_save_says_why_it_sent_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    let saving = Choice::SkipSessionConfirmations.id();
    let other = Choice::ColorTerminalFrames.id();
    click(cx, saving);
    let (id, _) = one_save(&mut helm);
    assert_eq!(
        preference_work(cx),
        Some(Work::Save),
        "the premise: in flight"
    );

    click(cx, other);
    assert_eq!(sent(&mut helm), [], "the key held the press back");
    assert_eq!(switch_on(cx, other), Some(false), "the stored value shows");
    assert_eq!(busy_line(cx, other), busy_alert());
    let line = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(format!("{other}-busy").as_str()))
        .map(|node| node.bounds);
    assert!(
        line.is_some_and(|line| line.top() >= bounds(cx, other).bottom()),
        "the line {line:?} is below its switch"
    );

    click(cx, section_button(Section::Appearance));
    click(cx, "settings-appearance-Dark");
    assert_eq!(sent(&mut helm), []);
    assert_eq!(appearance_chosen(cx), Some("System"));
    assert_eq!(busy_line(cx, super::appearance::ID), busy_alert());
    click(cx, section_button(Section::Terminal));
    click(cx, BOTH);
    assert_eq!(sent(&mut helm), []);
    assert_eq!(link_chosen(cx), Some(INTERCEPT), "the stored choice shows");
    assert_eq!(busy_line(cx, super::terminal::ID), busy_alert());
    click(cx, section_button(Section::Sessions));
    assert_eq!(
        switch_on(cx, other),
        Some(false),
        "the premise: the switch is drawn"
    );
    assert_eq!(busy_line(cx, other), None, "only the latest press says it");

    click(cx, saving);
    assert_eq!(sent(&mut helm), [], "its own save is still in flight");
    assert_eq!(busy_line(cx, saving), busy_alert());

    helm.reply(id, 204, None);
    settle(cx);
    click(cx, other);
    let _ = one_save(&mut helm);
    assert_eq!(
        busy_line(cx, saving),
        None,
        "a started save took the line away"
    );
    assert_eq!(busy_line(cx, other), None);
}

/// Why this matters: Checkouts' fields, its spare switch and the ntfy form save under the same preference row's key as
/// every Settings choice, from views of their own, so each must say why its press sent nothing too. Specified: with
/// Notifications and Checkouts read, the spare switch's save in flight, a typed post-clone command's Save and the ntfy
/// form's Save send nothing and each draws the alert under its own control; a second click on the spare switch draws it
/// under the switch; Escape meanwhile waits for the spare's save and asks nothing, and once that save is answered the
/// close question opens (Keep editing stays); the ntfy Save then sends its `PUT` and its line goes, while the
/// post-clone field's line stays until that field's own save starts.
#[gpui::test]
fn the_fields_the_spare_switch_and_ntfy_say_why_a_press_sent_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(&mut helm, cx, ntfy("https://ntfy.sh", "", "default", false));
    click_section(cx, Section::Checkouts);
    let reads = sent_reads(&mut helm);
    assert_eq!(reads.len(), 3, "the premise: Checkouts read its routes");
    helm.reply(reads[0].0, 200, Some(json!({ "root": null })));
    helm.reply(reads[1].0, 200, Some(json!({ "command": null })));
    helm.reply(reads[2].0, 200, Some(json!({ "enabled": false })));
    settle(cx);

    click_spare(cx);
    let (id, _) = one_put(&mut helm, "/api/checkout-spare");
    assert_eq!(
        preference_work(cx),
        Some(Work::Save),
        "the premise: in flight"
    );
    type_into(cx, Field::PostClone, "make setup");
    click(cx, CHECKOUTS_SAVE);
    assert_eq!(sent(&mut helm), [], "the key held the field back");
    assert_eq!(busy_line(cx, "checkout-post-clone"), busy_alert());
    click_spare(cx);
    assert_eq!(sent(&mut helm), []);
    assert_eq!(busy_line(cx, super::checkouts::SPARE_ID), busy_alert());

    click_section(cx, Section::Notifications);
    fill(cx, "ntfy-topic", "draft");
    reach(cx, NOTIFICATIONS_SAVE);
    keys(cx, "space");
    assert_eq!(sent(&mut helm), [], "the key held the form back");
    assert_eq!(busy_line(cx, "ntfy"), busy_alert());

    click_section(cx, Section::Sessions);
    keys(cx, "escape");
    assert!(!drawn(cx, "prompt"), "Escape waits for the spare's save");
    assert_eq!(sent(&mut helm), []);

    helm.reply(id, 204, None);
    settle(cx);
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Save changes before closing?"),
        "the answered save lets the close ask"
    );
    click(cx, "prompt-cancel");
    click_section(cx, Section::Notifications);
    let (id, _) = save_ntfy(&mut helm, cx);
    assert_eq!(busy_line(cx, "ntfy"), None, "its save started");
    helm.reply(id, 200, Some(ntfy("https://ntfy.sh", "", "default", false)));
    settle(cx);
    click_section(cx, Section::Checkouts);
    assert!(
        drawn(cx, CHECKOUTS_SAVE),
        "the edited Checkouts page is visible"
    );
    assert_eq!(
        busy_line(cx, "checkout-post-clone"),
        busy_alert(),
        "another view's save leaves the field's line"
    );
}

// ---- The body's foot ------------------------------------------------------------------------------------------------

/// The frame scrolls a long section inside the body, above the pinned footer, so the section's last line must clear
/// the footer once the body is scrolled to its end, or it can never be read whole. Checkouts is the tallest section,
/// taller than a capped dialog's body, and ends with the spare switch's documentation link. Specified: in
/// a window 560 pixels tall, Checkouts shown and its body wheeled far past its end, the link lies wholly inside the
/// body's visible part, whose lower edge is the footer's upper one (the frame's body and footer are sibling rows).
#[gpui::test]
fn the_tallest_sections_last_line_clears_the_footer_scrolled_to_the_end(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    cx.simulate_resize(size(px(720.), px(560.)));
    settle(cx);
    show_checkouts(&mut helm, cx, Value::Null, Value::Null, true);
    let body = bounds(cx, DIALOG_BODY);
    assert!(
        bounds(cx, super::checkouts::SPARE_DOCS_ID).bottom() > body.bottom(),
        "the premise: the link starts below the body's visible part"
    );
    cx.simulate_event(gpui::ScrollEvent {
        position: body.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-5000.))),
        ..Default::default()
    });
    settle(cx);
    assert!(
        shows_whole(cx, super::checkouts::SPARE_DOCS_ID, DIALOG_BODY),
        "the link {:?} is inside the body's visible part {:?}",
        bounds(cx, super::checkouts::SPARE_DOCS_ID),
        bounds(cx, DIALOG_BODY)
    );
}

/// A saved topic alone does not subscribe a phone. Show setup instructions without a hover,
/// and open the app site only when the user follows its link.
#[gpui::test]
fn ntfy_explains_subscriptions_beside_the_topic(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "default", false),
    );
    into_view(cx, "ntfy-subscribe");
    assert_eq!(
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("ntfy-subscribe"))
            .and_then(|node| node.value)
            .as_deref(),
        Some("Install the ntfy app on your phone and subscribe to this topic.")
    );
    let visible = painted(cx);
    assert!(visible.contains("Install the ntfy app on your phone and subscribe to this topic."));
    assert!(visible.contains("ntfy.sh ↗"));
    assert_eq!(
        label_of(cx, "ntfy-app-link").as_deref(),
        Some("ntfy.sh (opens in your browser)")
    );
    assert!(
        frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some("ntfy-app-link")
                && node.role == Some(Role::Link))
    );
    assert_eq!(cx.opened_url(), None);
    click(cx, "ntfy-app-link");
    assert_eq!(cx.opened_url().as_deref(), Some("https://ntfy.sh/"));
    assert!(sent(&mut helm).is_empty());
}

/// R-YAFDH: "**Send test** uses the saved configuration even while disabled" and "reports success or failure inline",
/// and the old spec's rule: "A test send is a separate request with no form payload. Drafts and both outcomes survive
/// navigation; closing discards drafts". The old form also locked itself while the test was out, so a Save could not
/// overtake it, and showed one outcome at a time. Specified: right after a done save, Send test sends one `POST
/// /api/ntfy-alerts/test` with no body, shows "Working…" and takes the saved line away; meanwhile Save and the switch
/// send and change nothing; the helm's refusal shows in its own words with the alert role; an edit takes that line
/// away; with an unsaved topic typed, Escape during the pending test asks nothing, and the test's refusal then keeps
/// Settings open on its line instead of asking. A test refusal stays after showing Sessions and Notifications again,
/// beside the unsaved topic; a test answered with no body reports server acceptance with a subscription reminder that also
/// stays across that switch; closing Settings with it showing (Discard in the close question) and opening it again
/// shows no line, and Save sends the stored topic, not the unsaved one.
#[gpui::test]
fn send_test_sends_nothing_of_the_form_and_reports_how_it_went(cx: &mut TestAppContext) {
    let refusal = "the ntfy server could not be reached";
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "saved-topic", "default", false),
    );
    let send_test = |helm: &mut FakeHelm, cx: &mut VisualTestContext| -> u64 {
        reach(cx, "ntfy-send-test");
        keys(cx, "space");
        let sent = sent(helm);
        assert_eq!(sent.len(), 1, "one command was sent: {sent:?}");
        assert_eq!(
            (sent[0].method, sent[0].path.as_str(), sent[0].body.clone()),
            (Method::Post, "/api/ntfy-alerts/test", None),
            "a test sends nothing of the form"
        );
        sent[0].id
    };
    let role_of = |cx: &mut VisualTestContext, id: &str| {
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .and_then(|node| node.role)
    };
    let switch_sections = |cx: &mut VisualTestContext| {
        click(cx, section_button(Section::Sessions));
        click(cx, section_button(Section::Notifications));
    };

    fill(cx, "ntfy-topic", "saved-again");
    let (id, _) = save_ntfy(&mut helm, cx);
    helm.reply(
        id,
        200,
        Some(ntfy("https://ntfy.sh", "saved-again", "default", false)),
    );
    settle(cx);
    assert!(drawn(cx, "ntfy-saved"), "the premise: the saved line shows");

    let id = send_test(&mut helm, cx);
    assert_eq!(label_of(cx, "ntfy-working").as_deref(), Some("Working…"));
    assert!(!drawn(cx, "ntfy-saved"), "a test took the saved line away");
    assert!(!drawn(cx, NOTIFICATIONS_SAVE), "the saved form has no Save");
    // Send test is at the page's end, which can leave the switch out of view for the click.
    into_view(cx, "ntfy-enabled");
    click(cx, "ntfy-enabled");
    assert_eq!(
        sent(&mut helm),
        [],
        "nothing else is sent while the test is out"
    );
    assert_eq!(switch_on(cx, "ntfy-enabled"), Some(false));
    helm.reply(id, 502, Some(json!(refusal)));
    settle(cx);
    assert_eq!(label_of(cx, "ntfy-tested").as_deref(), Some(refusal));
    assert_eq!(role_of(cx, "ntfy-tested"), Some(Role::Alert));
    assert!(!drawn(cx, "ntfy-working"));
    fill(cx, "ntfy-topic", "unsaved-topic");
    assert!(!drawn(cx, "ntfy-tested"), "an edit took the line away");

    let id = send_test(&mut helm, cx);
    // Send test owns this dirty form, so its Save is busy, and Escape waits for the test before it asks anything.
    assert!(drawn(cx, "ntfy-working"));
    assert!(drawn(cx, "settings-unsaved"));
    assert_eq!(
        super::recipe_tests::pressable(cx, NOTIFICATIONS_SAVE),
        Some(false)
    );
    click(cx, NOTIFICATIONS_SAVE);
    assert!(
        sent(&mut helm).is_empty(),
        "the busy Save cannot send the draft"
    );
    cx.simulate_resize(size(px(720.), px(560.)));
    click(cx, section_button(Section::Sessions));
    // Recovery from a disappearing switch can move the viewport even with no reveal target.
    reach(cx, Choice::NameSessionsOnQuickLaunch.id());
    keys(cx, "escape");
    assert!(!drawn(cx, "prompt"), "Escape waits for the test");
    assert!(sent(&mut helm).is_empty(), "the test is the only request");
    helm.reply(id, 502, Some(json!(refusal)));
    settle(cx);
    assert!(
        !drawn(cx, "prompt") && drawn(cx, "ntfy-tested"),
        "the failed test keeps Settings open on its line instead of asking"
    );
    assert!(
        shows_whole(cx, "ntfy-tested", DIALOG_BODY),
        "Notifications shown again and scrolled to the failed test's line"
    );
    cx.simulate_resize(size(px(1600.), px(1000.)));
    switch_sections(cx);
    assert_eq!(label_of(cx, "ntfy-tested").as_deref(), Some(refusal));
    let topic = topic_input(cx);
    let text = cx.update(|_, cx| topic.text(cx).to_string());
    assert_eq!(text, "unsaved-topic", "the unsaved topic stayed");
    assert_eq!(
        super::recipe_tests::pressable(cx, NOTIFICATIONS_SAVE),
        Some(true)
    );

    let id = send_test(&mut helm, cx);
    helm.reply(id, 204, None);
    settle(cx);
    assert_eq!(
        label_of(cx, "ntfy-tested").as_deref(),
        Some(
            "The ntfy server accepted the test alert. If nothing arrived, check that your ntfy app is subscribed to the saved topic."
        )
    );
    assert_eq!(role_of(cx, "ntfy-tested"), Some(Role::Status));
    switch_sections(cx);
    assert_eq!(
        label_of(cx, "ntfy-tested").as_deref(),
        Some(
            "The ntfy server accepted the test alert. If nothing arrived, check that your ntfy app is subscribed to the saved topic."
        ),
        "the success stayed across sections"
    );

    reach(cx, "ntfy-send-test");
    keys(cx, "escape");
    click(cx, "prompt-alternative-0");
    assert!(!any_open(cx), "the premise: Settings closed");
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "saved-again", "default", false),
    );
    assert!(!drawn(cx, "ntfy-tested"), "closing discarded the line");
    let topic = topic_input(cx);
    assert_eq!(
        cx.update(|_, cx| topic.text(cx).to_string()),
        "saved-again",
        "closing discarded the draft"
    );
}

// ---- Hosts in the store ---------------------------------------------------------------------------------------------

/// The app with the hosts collection holding `listed`, as [`open_rail`] opens it otherwise.
pub(super) fn open_rail_with_hosts<'a>(
    cx: &'a mut TestAppContext,
    listed: &[HostView],
) -> (FakeHelm, &'a mut VisualTestContext, FocusHandle) {
    open_rail_with(
        cx,
        &Preferences::default(),
        vec![crate::hosts::tests::hosts(listed)],
    )
}

/// The helm pushes the hosts collection as holding `listed`, as it does when a host or its Podman check changes.
pub(super) fn push_hosts(helm: &mut FakeHelm, listed: &[HostView], cx: &mut VisualTestContext) {
    let state = crate::hosts::tests::hosts(listed);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(cx);
}

// ---- Notifications: ntfy quiet hours -------------------------------------------------------------------------------

/// Quiet hours are the point of the plan `ntfy-quiet-hours-urgency`: they must reach the helm with the rest of the
/// form, Off as Off, and Send test must say what quiet hours did to it, since a test that arrived quietly, or at the
/// normal priority while real alerts are silenced, would otherwise mislead. Specified: the stored settings without
/// quiet hours show them off, from 22:00 to 07:00 at Low; turning them on, choosing 21:00 from the start select's list
/// and Off from the priority segments marks the form unsaved, and Save sends `quiet_hours` as on, 21 to 7 with a null
/// priority; once the helm answers with those, the form shows them saved; a Send test answered with `high` and
/// `silenced` shows the line that real alerts are silenced, with the status role; one answered with `low` and `active`
/// names quiet hours and Low, and an inactive one names Urgent. Each success reminds the user to check the subscription.
#[gpui::test]
fn quiet_hours_save_with_the_form_and_send_test_says_what_they_did(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "high", false),
    );
    into_view(cx, "ntfy-quiet-hours");
    assert_eq!(switch_on(cx, "ntfy-quiet-hours"), Some(false));
    assert_eq!(switch_on(cx, "ntfy-quiet-priority-Low"), Some(true));
    let value_of = |cx: &mut VisualTestContext, id: &str| {
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .and_then(|node| node.value)
    };
    assert_eq!(value_of(cx, ntfy::QUIET_START_ID).as_deref(), Some("22:00"));
    assert_eq!(value_of(cx, ntfy::QUIET_END_ID).as_deref(), Some("07:00"));

    click(cx, "ntfy-quiet-hours");
    into_view(cx, ntfy::QUIET_START_ID);
    click(cx, ntfy::QUIET_START_ID);
    click(cx, "ntfy-quiet-start-option-21");
    assert_eq!(value_of(cx, ntfy::QUIET_START_ID).as_deref(), Some("21:00"));
    into_view(cx, "ntfy-quiet-priority-Off");
    click(cx, "ntfy-quiet-priority-Off");
    assert_eq!(switch_on(cx, "ntfy-quiet-priority-Off"), Some(true));
    assert_eq!(
        label_of(cx, "ntfy-saved-state").as_deref(),
        Some(ntfy::UNSAVED_LINE)
    );
    let (id, body) = save_ntfy(&mut helm, cx);
    let quiet = json!({ "enabled": true, "start_hour": 21, "end_hour": 7, "priority": null });
    assert_eq!(body["quiet_hours"], quiet);
    let mut stored = ntfy("https://ntfy.sh", "alerts", "high", false);
    stored["quiet_hours"] = quiet;
    helm.reply(id, 200, Some(stored));
    settle(cx);
    assert!(!drawn(cx, NOTIFICATIONS_SAVE), "the saved form has no Save");
    assert_eq!(switch_on(cx, "ntfy-quiet-hours"), Some(true));

    for (outcome, line) in [
        (
            json!({ "priority": "high", "quiet_hours": "silenced" }),
            "The ntfy server accepted the test alert (High \u{2014} quiet hours are active and set to Off, so real alerts are silenced). If nothing arrived, check that your ntfy app is subscribed to the saved topic.",
        ),
        (
            json!({ "priority": "low", "quiet_hours": "active" }),
            "The ntfy server accepted the test alert (Low \u{2014} quiet hours). If nothing arrived, check that your ntfy app is subscribed to the saved topic.",
        ),
        (
            json!({ "priority": "urgent", "quiet_hours": "inactive" }),
            "The ntfy server accepted the test alert (Urgent). If nothing arrived, check that your ntfy app is subscribed to the saved topic.",
        ),
    ] {
        reach(cx, "ntfy-send-test");
        keys(cx, "space");
        let sent = sent(&mut helm);
        assert_eq!(sent.len(), 1, "one test was sent: {sent:?}");
        helm.reply(sent[0].id, 200, Some(outcome));
        settle(cx);
        assert_eq!(label_of(cx, "ntfy-tested").as_deref(), Some(line));
        let role = frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("ntfy-tested"))
            .and_then(|node| node.role);
        assert_eq!(role, Some(Role::Status));
    }
}

/// The form deliberately leaves a start equal to the end to the helm's Save refusal, so that swapping 22:00–07:00 to
/// 07:00–22:00 one select at a time never passes through a state the form refuses; a client-side block added later
/// would pass every other test while breaking that. Specified: with quiet hours on, choosing 07:00 as the start (the
/// end is 07:00) still offers Save, which sends both hours as 7; the helm's refusal then shows inline in its words.
#[gpui::test]
fn the_form_leaves_equal_quiet_hours_to_the_helms_refusal(cx: &mut TestAppContext) {
    let refusal = "quiet hours must start and end at different hours";
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_ntfy(
        &mut helm,
        cx,
        ntfy("https://ntfy.sh", "alerts", "default", false),
    );
    into_view(cx, "ntfy-quiet-hours");
    click(cx, "ntfy-quiet-hours");
    into_view(cx, ntfy::QUIET_START_ID);
    click(cx, ntfy::QUIET_START_ID);
    click(cx, "ntfy-quiet-start-option-7");
    assert!(drawn(cx, NOTIFICATIONS_SAVE), "Save is still offered");
    let (id, body) = save_ntfy(&mut helm, cx);
    assert_eq!(
        (
            &body["quiet_hours"]["start_hour"],
            &body["quiet_hours"]["end_hour"]
        ),
        (&json!(7), &json!(7))
    );
    helm.reply(id, 400, Some(json!(refusal)));
    settle(cx);
    assert_eq!(label_of(cx, "ntfy-error").as_deref(), Some(refusal));
}

/// Automatic updates save synchronously in the app. Space can still turn them off during a mouse press on the
/// same switch. Releasing the button must leave them off, and only a fresh click may turn them back on. Both
/// explanations must copy without reaching either the updater or the helm.
#[test]
fn a_held_click_cannot_undo_space_on_the_app_switch() {
    use super::app::{HELP_OFF, HELP_ON, ID};
    const HELP: &str = "settings-app-automatic-updates-help";

    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
        let writes = Rc::default();
        keep_updater(cx, true, &Rc::default(), &writes);
        open_settings(cx);
        click_section(cx, Section::App);
        assert_eq!(switch_on(cx, ID), Some(true));
        copy_consent_help(&mut helm, cx, HELP, HELP_ON);
        assert!(writes.borrow().is_empty());
        assert!(!drawn(cx, "prompt-confirm"));

        reach(cx, ID);
        test_support::show_next_frame(cx);
        let at = test_support::center(cx, ID);
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        assert_eq!(focused_id(cx).as_deref(), Some(ID));
        keys(cx, "space");
        assert_eq!(*writes.borrow(), [false]);
        let at = nudge_held_pointer(cx, at);
        assert_eq!(switch_on(cx, ID), Some(false));
        assert!(bounds(cx, ID).contains(&at), "release over the same switch");
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        settle(cx);
        assert_eq!(*writes.borrow(), [false], "the held click saved nothing");
        copy_consent_help(&mut helm, cx, HELP, HELP_OFF);
        let description = switch_description(cx, super::app::LABEL).unwrap();
        assert_eq!(
            description,
            format!("{HELP_OFF} When this switch is on, {HELP_ON}")
        );
        assert_eq!(*writes.borrow(), [false]);
        assert!(!drawn(cx, "prompt-confirm"));

        click(cx, ID);
        assert_eq!(*writes.borrow(), [false, true]);
        assert_eq!(switch_on(cx, ID), Some(true));
        assert!(sent(&mut helm).is_empty());
    });
}

/// The two directions have different risks. Reading the Mac tunnel explanation must neither open the warning
/// when consent is off nor revoke consent and close open tunnels when it is on. A label click still asks first.
#[test]
fn copying_tunnel_help_neither_asks_nor_revokes_consent() {
    const HELP: &str = "settings-tunnels-help";
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx) = show_terminal(cx, &Preferences::default());
        assert_eq!(switch_on(cx, TUNNELS), Some(false));
        into_view(cx, HELP);
        copy_consent_help(&mut helm, cx, HELP, super::terminal::TUNNEL_HELP);
        assert!(!warning_up(cx));
        assert_eq!(switch_on(cx, TUNNELS), Some(false));

        click(cx, TUNNELS);
        assert!(warning_up(cx));
        assert!(sent(&mut helm).is_empty());
        click(cx, "prompt-confirm");
        let (save, body) = one_save(&mut helm);
        assert_eq!(body, json!({ "tunnel_consent": true }));
        push(&mut helm, &consent_row(true), cx);
        helm.reply(save, 204, None);
        settle(cx);
        assert_eq!(switch_on(cx, TUNNELS), Some(true));
        into_view(cx, HELP);
        copy_consent_help(&mut helm, cx, HELP, super::terminal::TUNNEL_HELP);
        assert!(!warning_up(cx));
        assert_eq!(switch_on(cx, TUNNELS), Some(true));
    });
}
