//! Tests of the host settings dialog over the helm client's fake: where focus starts and returns, what each permission
//! switch, the destination and alias editors, the appearance picker, the checkout folder and an SSH host's Credentials
//! and Tunnels sections send, what a refusal leaves on screen, the destination's wait for a session launch, where the keyboard can
//! go while a save is out, and when a close is held or asks first (a save out, an open field, unsaved credential
//! choices or tunnels). [`new_address`] tests the SSH sign-in a container host's new address can need.
//!
//! The dialog is opened the way the user opens it: a click on a Hosts panel row's toggle, then on the menu's Settings.
//! The hosts are the reference screens' three (the local host as 1, `build-box` at `dev@build-box` as 2, `gpu-1` as
//! 3). The tests reach the open dialog through [`layers::last_opened`] (test builds only). Every step ends
//! in one of the shared harness's step helpers, so the focus and layer invariants are checked after each.
//!
//! Every opening reads the host's checkout folder, and an ordinary SSH host's also reads the credential catalog for its
//! Credentials section; the fake answers commands only in the order they were sent, so [`open_from_menu`] answers those
//! reads (an empty catalog) before a test sends anything else; the Checkouts tests answer them themselves
//! ([`open_with_folder`]) when the folder matters to them, and the Credentials tests ([`open_with_catalog`]) when the
//! catalog does.

mod new_address;

use std::cell::Cell;
use std::rc::Rc;

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::host_appearance::{HostColor, HostIcon};
use farhelm_proto::recipes::{EndpointView, Tunnel, TunnelField};
use farhelm_proto::ui_channel::{
    CollectionChanges, HostCredentialDelivery, HostCredentialsView, HostStateView, HostView,
};
use gpui::{DriverNode, Entity, TestAppContext, Toggled, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::{FOLDER_NOTE, Field, HostSettingsDialog, Page, Unsaved};
use crate::focus;
use crate::hosts::offers::HostKind;
use crate::hosts::tests::{
    details, hosts, nothing_in_flight, open_panel, reference_hosts, start_work,
};
use crate::layers;
use crate::operations::{OpKey, Work};
use crate::session;
use crate::settings::{
    Refused, copy_key_counts, copy_menu_counts, select_help, switch_description,
};
use crate::test_support::{
    any_open, bounds, center, click, focused_id, frame, keys, nudge_held_pointer, press,
    select_all_text, settle, show_next_frame,
};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// A window tall enough for the whole dialog, every section drawn without scrolling, so every control can be clicked
/// where it is drawn: a control the body scrolled out of view would be clicked at a point that is not on it.
const TALL: (f32, f32) = (1600., 2400.);

/// The checkout folder read's answer for a host with no folder of its own and no default, as the reference stack had.
fn no_folder() -> Value {
    json!({ "root": null, "default": null })
}

/// The Hosts panel over the reference hosts in a [`TALL`] window, and `build-box`'s settings opened from its menu, its
/// checkout folder's read answered with [`no_folder`].
fn open_build_box(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    open_build_box_with_folder(cx, no_folder())
}

/// Open the settings of the host whose toggle is `toggle`, from its menu, check that they opened, and answer the
/// checkout folder's read with [`no_folder`].
fn open_from_menu(helm: &mut FakeHelm, cx: &mut VisualTestContext, toggle: &'static str) {
    open_with_folder(helm, cx, toggle, no_folder());
}

/// [`open_from_menu`] with `folder` as the answer to the checkout folder's read, the first command the opening sent, a
/// `GET` of the host's own route; and, where the host offers Credentials, an empty catalog as the answer to the second,
/// the catalog's read.
fn open_with_folder(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    toggle: &'static str,
    folder: Value,
) {
    open_with_catalog(helm, cx, toggle, folder, json!([]));
}

/// [`open_with_folder`] with `catalog` as the credential catalog's answer where the host offers Credentials. The
/// opening sends exactly the folder's read, then the catalog's read exactly when the host's kind offers Credentials
/// ([`HostKind::offers_credentials`]). The expectation comes from the host as the store lists it, not from the dialog
/// under test, so a dialog that read the catalog for the wrong kind of host fails here.
fn open_with_catalog(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    toggle: &'static str,
    folder: Value,
    catalog: Value,
) {
    click(cx, toggle);
    click(cx, "host-menu-settings");
    assert!(
        node(&frame(cx), "host-settings").is_some(),
        "the premise: the settings opened"
    );
    let host = toggle.trim_start_matches("host-menu-toggle-");
    let offers_credentials = cx
        .update(|_, cx| {
            let store = session::current_store(cx)?;
            let store = store.read(cx);
            let view = store.collections().get::<HostView>(host)?;
            Some(HostKind::of(view).offers_credentials())
        })
        .expect("the premise: the store lists the host");
    let sent = helm.commands();
    let mut expected = vec![(Method::Get, format!("/api/hosts/{host}/checkout-root"))];
    if offers_credentials {
        expected.push((Method::Get, "/api/credentials".to_owned()));
    }
    assert_eq!(
        sent.iter()
            .map(|command| (command.method, command.path.clone()))
            .collect::<Vec<_>>(),
        expected,
        "the opening's reads"
    );
    helm.reply(sent[0].id, 200, Some(folder));
    if let Some(read) = sent.get(1) {
        helm.reply(read.id, 200, Some(catalog));
    }
    settle(cx);
}

/// The sidebar button that shows `page`.
fn page_button(page: Page) -> &'static str {
    match page {
        Page::Connection => "host-settings-section-connection",
        Page::Appearance => "host-settings-section-appearance",
        Page::Checkouts => "host-settings-section-checkouts",
        Page::Permissions => "host-settings-section-permissions",
        Page::Credentials => "host-settings-section-credentials",
        Page::Tunnels => "host-settings-section-tunnels",
    }
}

/// Show `page` the way the user does, with a click on its sidebar button, and check that the dialog now shows it. Every
/// test that reaches a control off Connection goes through here first, since only the shown page's controls are drawn.
fn show(cx: &mut VisualTestContext, page: Page) {
    click(cx, page_button(page));
    assert_eq!(shown_page(cx), page, "the premise: {page:?} is shown");
}

/// Scroll the shown page's body so the control drawn under `id` lies whole inside it, as a user scrolls to reach it,
/// and settle. The dialog is 600 pixels tall whatever the window, so a long page (Permissions, Credentials) scrolls,
/// and a click at a control below the fold would land on whatever is drawn there instead.
fn reveal(cx: &mut VisualTestContext, id: &'static str) {
    crate::test_support::show_next_frame(cx);
    let (body, at) = (bounds(cx, "host-settings-body"), bounds(cx, id));
    let shift = if at.bottom() > body.bottom() {
        body.bottom() - at.bottom()
    } else if at.top() < body.top() {
        body.top() - at.top()
    } else {
        return;
    };
    let dialog = dialog(cx);
    cx.update(|_, cx| {
        dialog.update(cx, |dialog, cx| {
            let offset = dialog.page_scroll.offset();
            dialog
                .page_scroll
                .set_offset(gpui::point(offset.x, offset.y + shift));
            cx.notify();
        })
    });
    settle(cx);
    let (body, at) = (bounds(cx, "host-settings-body"), bounds(cx, id));
    assert!(
        at.top() >= body.top() && at.bottom() <= body.bottom(),
        "the premise: {id} is in view: {at:?} in {body:?}"
    );
}

/// [`reveal`] the control under `id`, then click it.
fn click_shown(cx: &mut VisualTestContext, id: &'static str) {
    reveal(cx, id);
    click(cx, id);
}

/// The page the dialog opened last shows.
fn shown_page(cx: &mut VisualTestContext) -> Page {
    let dialog = dialog(cx);
    cx.update(|_, cx| dialog.read(cx).page)
}

/// The dialog opened last, which must still be open.
fn dialog(cx: &mut VisualTestContext) -> Entity<HostSettingsDialog> {
    let dialog = cx.update(|_, cx| layers::last_opened::<HostSettingsDialog>(cx));
    dialog.expect("the dialog is open")
}

/// The node drawn under `id`, if any.
fn node(nodes: &[DriverNode], id: &str) -> Option<DriverNode> {
    nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .cloned()
}

/// What a screen reader gets for what was drawn under `id` ([`crate::test_support::spoken`]), if anything.
fn label(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    node(&frame(cx), id).and_then(|node| crate::test_support::spoken(&node).map(str::to_owned))
}

/// The field the dialog opened last has open, if any.
fn editing(cx: &mut VisualTestContext) -> Option<Field> {
    let dialog = dialog(cx);
    cx.update(|_, cx| dialog.read(cx).editing)
}

/// Whether `field`'s text field holds focus in the dialog opened last.
fn field_focused(cx: &mut VisualTestContext, field: Field) -> bool {
    let dialog = dialog(cx);
    cx.update(|window, cx| {
        dialog
            .read(cx)
            .input(field)
            .input()
            .focus_handle(cx)
            .is_focused(window)
    })
}

/// Whether anything was drawn under `id`.
fn drawn(cx: &mut VisualTestContext, id: &str) -> bool {
    node(&frame(cx), id).is_some()
}

const WAITING: &str = "host-settings-waiting";

/// Check before replying to the save. The footer explains a held close to the user
/// even when the control doing the saving isn't on the current page.
fn assert_waiting(cx: &mut VisualTestContext) {
    const WORDS: &str = "Waiting for the save to finish…";
    assert_eq!(host_work(cx), Some(Work::Save));
    assert_eq!(
        node(&frame(cx), WAITING).expect("footer status").role,
        Some(gpui::Role::Status)
    );
    assert!(painted(cx).contains(WORDS));
    assert_eq!(
        crate::test_support::announced(cx, WAITING),
        Some((WORDS.into(), gpui::accesskit::Live::Polite))
    );
}

/// The field's button tells a sighted user the save is out while retaining the name
/// that identifies it to a screen reader.
fn assert_field_saving(cx: &mut VisualTestContext, id: &str) {
    assert_eq!(host_work(cx), Some(Work::Save));
    assert!(node(&frame(cx), id).expect("the field's Save").disabled);
    assert_eq!(label(cx, id).as_deref(), Some("Save"));
    assert!(painted(cx).contains("Saving…"));
}

/// Whether the switch or choice drawn under `id` shows on (pressed); `None` when it is not drawn.
fn on(cx: &mut VisualTestContext, id: &str) -> Option<bool> {
    node(&frame(cx), id).map(|node| node.toggled == Some(Toggled::True))
}

/// The one command sent since the last call: its id, path and body.
fn one_command(helm: &mut FakeHelm) -> (u64, String, Value) {
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "one command was sent: {sent:?}");
    assert_eq!(sent[0].method, Method::Post);
    (
        sent[0].id,
        sent[0].path.clone(),
        sent[0].body.clone().unwrap_or_default(),
    )
}

/// The work in flight on `build-box`'s key.
fn host_work(cx: &mut VisualTestContext) -> Option<Work> {
    cx.update(|_, cx| {
        session::current_operations(cx)
            .and_then(|operations| operations.read(cx).in_flight(&OpKey::host("2")))
    })
}

/// The helm pushes `build-box` changed by `change`, as it does before replying to a save that changed it.
fn push_build_box(
    helm: &mut FakeHelm,
    change: impl FnOnce(&mut HostView),
    cx: &mut VisualTestContext,
) {
    push_reference_host(helm, 1, change, cx);
}

/// Push the reference hosts with the one at `index` (0 is the local host) changed by `change`, as the helm pushes a
/// host after a save, and settle.
fn push_reference_host(
    helm: &mut FakeHelm,
    index: usize,
    change: impl FnOnce(&mut HostView),
    cx: &mut VisualTestContext,
) {
    let mut listed = reference_hosts();
    change(&mut listed[index]);
    let state = hosts(&listed);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(cx);
}

/// How a test changes the pushed host to what the helm stores after a save.
type Stores = fn(&mut HostView);

// ---- Opening, closing and focus ------------------------------------------------------------------------------------

/// Why this matters: the old dialog put focus on its first editable setting, the destination's Edit, or the alias's on
/// a host that has no destination to edit, so a keyboard user starts at the top. The helm's own machine has no SSH
/// destination, so its dialog must not offer one. Specified: `build-box`'s settings, opened from its menu, hold focus
/// on "Edit destination" and are named "Host settings · build-box"; the local host's draw no destination row and start
/// on "Edit alias".
#[gpui::test]
fn focus_starts_on_the_first_edit(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-settings-edit-destination")
    );
    assert_eq!(
        label(cx, "host-settings-edit-destination").as_deref(),
        Some("Edit destination")
    );
    assert_eq!(
        label(cx, "host-settings").as_deref(),
        Some("Host settings · build-box")
    );
    keys(cx, "escape");

    open_from_menu(&mut helm, cx, "host-menu-toggle-1");
    assert!(!drawn(cx, "host-settings-edit-destination"));
    assert_eq!(focused_id(cx).as_deref(), Some("host-settings-edit-alias"));
    assert_eq!(
        label(cx, "host-settings-edit-alias").as_deref(),
        Some("Edit alias")
    );
}

/// Why this matters: Edit opens its field and puts focus there, so an Enter held a little too long on Edit used to
/// submit the field at once. The alias flashed open and shut, and the destination was sent to the helm unchanged,
/// which refuses it on a host that owns containers (R-TJPYT).
///
/// Specified: for each of the two, Enter on Edit opens the field with focus in it. Its repeats send nothing and leave
/// the field open. A fresh Enter in the untouched field closes it, so Enter does act there.
#[gpui::test]
fn enter_held_on_edit_leaves_the_field_open(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    for (field, edit) in [
        (Field::Destination, "host-settings-edit-destination"),
        (Field::Alias, "host-settings-edit-alias"),
    ] {
        for _ in 0..20 {
            if focused_id(cx).as_deref() == Some(edit) {
                break;
            }
            keys(cx, "tab");
        }
        assert_eq!(
            focused_id(cx).as_deref(),
            Some(edit),
            "the premise: {field:?}"
        );
        press(cx, "enter", false);
        assert!(field_focused(cx, field), "the premise: Edit opened it");
        press(cx, "enter", true);
        press(cx, "enter", true);
        assert_eq!(editing(cx), Some(field), "the field stays open");
        assert!(helm.commands().is_empty(), "{field:?}: nothing was sent");
        press(cx, "enter", false);
        assert_eq!(editing(cx), None, "{field:?}: a fresh Enter closes it");
    }
}

/// Why this matters: R-DK175 has closing the dialog return focus to where it was before it opened, which is the row's
/// toggle only where the click that opened its menu focused the toggle. On macOS a click leaves a button unfocused, and
/// handing focus to the toggle anyway would put it where the user never had it. Specified: under macOS's click rule,
/// Escape, the header's "Close host settings" and the footer's Close each close the dialog and leave focus where it
/// was before the click on `build-box`'s toggle; under Linux's rule each leaves focus on the toggle. Every pass starts
/// with focus off the toggle (Shift-Tab takes it back after a Linux pass), so the toggle's focus is the click's doing.
#[gpui::test]
fn escape_and_both_close_controls_return_focus_where_it_was(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&reference_hosts())]);
    cx.simulate_resize(size(px(TALL.0), px(TALL.1)));
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    settle(cx);
    let before = focused_id(cx);
    assert_ne!(
        before.as_deref(),
        Some("host-menu-toggle-2"),
        "the premise: the toggle is unfocused before the click"
    );
    for (click_focuses, expected) in [
        (false, before),
        (true, Some("host-menu-toggle-2".to_string())),
    ] {
        cx.update(|_, cx| focus::set_click_focuses_controls(click_focuses, cx));
        for close in [
            "escape",
            "host-settings-close",
            "host-settings-footer-close",
        ] {
            // A pass that ended on the toggle would make the next one's return to it trivial, so take focus back off
            // it first and check that the pass starts elsewhere.
            if focused_id(cx).as_deref() == Some("host-menu-toggle-2") {
                keys(cx, "shift-tab");
            }
            assert_ne!(
                focused_id(cx).as_deref(),
                Some("host-menu-toggle-2"),
                "{close}: the premise: the pass starts with focus off the toggle"
            );
            open_from_menu(&mut helm, cx, "host-menu-toggle-2");
            if close == "escape" {
                keys(cx, "escape");
            } else {
                click(cx, close);
            }
            assert!(!any_open(cx), "{close} closed the dialog");
            assert_eq!(
                focused_id(cx),
                expected,
                "{close} returned focus where it was (click focuses: {click_focuses})"
            );
        }
    }
    drop(helm);
}

/// Why this matters: a dialog about a host that is gone would save into nothing, and R-2805S has a dialog go away when
/// the thing it is about is gone (the old dialog closed when its host disappeared, `provisioning.spec.ts`). A failed
/// refresh proves nothing, so it must not close it. Specified: with `build-box`'s settings open, a hosts list that
/// fails to refresh leaves it open; a list read whole without `build-box` closes it.
#[gpui::test]
fn the_dialog_closes_when_the_registry_no_longer_lists_its_host(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    let mut failed = hosts(&reference_hosts()).meta;
    failed.availability = farhelm_proto::ui_channel::Availability::Unavailable {
        error: "fixture refresh failure".into(),
    };
    helm.push(CollectionChanges {
        collection: farhelm_proto::ui_channel::Collection::Hosts,
        meta: failed,
        upsert: Vec::new(),
        remove: Vec::new(),
    });
    settle(cx);
    assert!(any_open(cx), "a failed refresh proves nothing");

    let mut listed = reference_hosts();
    listed.remove(1);
    let state = hosts(&listed);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: vec!["2".into()],
    });
    settle(cx);
    assert!(!any_open(cx), "the dialog closed with its host");
}

/// Why this matters: the old field took focus as it opened, on every platform, and on macOS a click leaves a button
/// unfocused, so the move into the field must come from Edit's action rather than from wherever focus was. With the
/// dialog fresh, focus sits on the destination's Edit, so a click on the alias's Edit must not leave it there either.
/// Run under macOS's click rule. Specified: a click on the alias's Edit, with focus on the destination's, puts focus in
/// the alias field; Escape closes the field and puts focus on the alias's Edit; a click on the destination's Edit puts
/// focus in the destination field.
#[gpui::test]
fn a_click_on_edit_focuses_its_field_under_the_macos_click_rule(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&reference_hosts())]);
    cx.simulate_resize(size(px(TALL.0), px(TALL.1)));
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    settle(cx);
    open_from_menu(&mut helm, cx, "host-menu-toggle-2");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-settings-edit-destination"),
        "the premise: focus starts on the destination's Edit"
    );

    click(cx, "host-settings-edit-alias");
    assert!(
        field_focused(cx, Field::Alias),
        "the alias field took focus"
    );
    keys(cx, "escape");
    assert_eq!(editing(cx), None);
    assert_eq!(focused_id(cx).as_deref(), Some("host-settings-edit-alias"));

    click(cx, "host-settings-edit-destination");
    assert!(
        field_focused(cx, Field::Destination),
        "the destination field took focus"
    );
}

// ---- Permissions ---------------------------------------------------------------------------------------------------

/// Why this matters: each permission is its own stored value on its own route (R-G8CKR), and
/// agents act on them, so a switch must save exactly its own value, at once, under the host's key. Specified: for each
/// switch, a click sends `POST /api/hosts/2/<route>` with its field set to `true` alone (`allowed` for the two link
/// permissions), the host's key holds a save meanwhile, and once the helm pushes the new value and answers, the switch
/// shows on and the key is free.
#[gpui::test]
fn each_permission_saves_its_own_route_and_field(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    show(cx, Page::Permissions);
    let table: [(&'static str, &str, &str, Stores); 5] = [
        (
            "host-yolo-without-asking",
            "yolo-without-asking",
            "yolo_without_asking",
            |host| host.yolo_without_asking = true,
        ),
        (
            "host-own-sessions-without-asking",
            "own-sessions-without-asking",
            "own_sessions_without_asking",
            |host| host.own_sessions_without_asking = true,
        ),
        (
            "host-commands-without-asking",
            "commands-without-asking",
            "commands_without_asking",
            |host| host.commands_without_asking = true,
        ),
        (
            "host-links-without-asking",
            "links-without-asking",
            "allowed",
            |host| host.links_without_asking = true,
        ),
        (
            "host-local-links-without-asking",
            "local-links-without-asking",
            "allowed",
            |host| host.local_links_without_asking = true,
        ),
    ];
    let mut stored: Vec<Stores> = Vec::new();
    for (switch, route, field, change) in table {
        assert_eq!(on(cx, switch), Some(false), "{route}: the premise");
        click_shown(cx, switch);
        let (id, path, body) = one_command(&mut helm);
        assert_eq!(path, format!("/api/hosts/2/{route}"));
        assert_eq!(body, json!({ field: true }), "{route}: only its field");
        assert_eq!(host_work(cx), Some(Work::Save), "{route}: under the key");
        assert_eq!(on(cx, switch), Some(true), "{route}: shown saving");

        stored.push(change);
        let all = stored.clone();
        push_build_box(
            &mut helm,
            move |host| all.iter().for_each(|change| change(host)),
            cx,
        );
        helm.reply(id, 200, None);
        settle(cx);
        assert_eq!(host_work(cx), None, "{route}: the key is free");
        assert_eq!(on(cx, switch), Some(true), "{route}: stored");
    }
}

/// Dragging across the warning leaves focus in the destination editor. An earlier selection
/// in that field must not put the address on the clipboard instead of the warning.
#[test]
fn copying_tailscale_help_after_selecting_the_destination() {
    const HELP: &str = "host-settings-tailscale-help";
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx) = open_build_box(cx);
        click(cx, "host-settings-edit-destination");
        select_all_text(cx);
        assert!(field_focused(cx, Field::Destination));
        copy_key_counts(cx, "dev@build-box");
        reveal(cx, HELP);
        let warning = label(cx, HELP).unwrap();
        select_help(cx, HELP);
        assert!(field_focused(cx, Field::Destination));
        copy_key_counts(cx, &warning);
        copy_menu_counts(cx, &warning);
        select_all_text(cx);
        copy_menu_counts(cx, "dev@build-box");
        copy_key_counts(cx, "dev@build-box");
        // Kit also selects text when the drag starts in the card's padding. No press
        // handler on the paragraph itself sees this gesture.
        let help = bounds(cx, HELP);
        let start = help.origin + gpui::point(px(-2.), px(6.));
        let end = help.bottom_right() - gpui::point(px(1.), px(6.));
        assert!(!help.contains(&start) && bounds(cx, "host-settings-body").contains(&start));
        let modifiers = gpui::Modifiers::none();
        cx.simulate_mouse_down(start, gpui::MouseButton::Left, modifiers);
        cx.simulate_mouse_move(end, gpui::MouseButton::Left, modifiers);
        cx.simulate_mouse_up(end, gpui::MouseButton::Left, modifiers);
        settle(cx);
        assert!(field_focused(cx, Field::Destination));
        assert_eq!(cx.update(gpui_base::TextSelection::selected_text), warning);
        copy_menu_counts(cx, &warning);
        copy_key_counts(cx, &warning);
        assert!(helm.commands().is_empty());
    });
}

/// Changing Tailscale reconnects the host. Reading the warning or clicking beyond its short label must leave the
/// route alone. Edit > Copy has to work even with focus still on Edit destination, and the switch must retain
/// the warning and its press action for a screen reader.
#[test]
fn copying_tailscale_help_leaves_the_route_and_focus_alone() {
    const HELP: &str = "host-settings-tailscale-help";
    const EDIT: &str = "host-settings-edit-destination";
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx) = open_build_box(cx);
        cx.simulate_resize(size(px(640.), px(640.)));
        settle(cx);
        reveal(cx, HELP);
        assert_eq!(focused_id(cx).as_deref(), Some(EDIT));
        assert_eq!(on(cx, TAILSCALE), Some(false));
        let warning = label(cx, HELP).expect("the warning is readable");
        assert!(warning.contains("Changing this setting reconnects the host."));
        assert_eq!(
            switch_description(cx, "Tailscale host").as_ref(),
            Some(&warning)
        );

        show_next_frame(cx);
        let control = bounds(cx, TAILSCALE);
        let help = bounds(cx, HELP);
        assert!(help.top() >= control.bottom() && help.size.height > px(super::HELP_LINE_HEIGHT));
        let blank = gpui::point(help.right() - px(4.), control.center().y);
        assert!(blank.x > control.right() && bounds(cx, "host-settings-body").contains(&blank));
        cx.simulate_click(blank, gpui::Modifiers::none());
        settle(cx);
        click(cx, HELP);
        select_help(cx, HELP);
        assert_eq!(focused_id(cx).as_deref(), Some(EDIT));
        copy_menu_counts(cx, &warning);
        assert!(helm.commands().is_empty());
        assert!(!drawn(cx, "prompt"));
        assert_eq!(on(cx, TAILSCALE), Some(false));

        show_next_frame(cx);
        cx.simulate_accessibility_press("Tailscale host");
        settle(cx);
        let (id, path, body) = one_command(&mut helm);
        assert_eq!(path, "/api/hosts/2/tailscale");
        assert_eq!(body, json!({ "tailscale": true }));
        helm.reply(id, 409, Some(json!("This host is busy")));
        settle(cx);
        assert_eq!(on(cx, TAILSCALE), Some(false));
        assert_eq!(
            label(cx, "host-settings-tailscale-error").as_deref(),
            Some("This host is busy")
        );
    });
}

/// A permission's explanation changes as soon as a save starts. Copy must pick up the new words and leave focus
/// on the switch. The drag itself cancels the waiting close and clears the footer, even before the user presses
/// the copy key.
#[test]
fn selecting_permission_help_cancels_a_waiting_close_without_toggling() {
    const HELP: &str = "host-yolo-without-asking-help";
    const NAME: &str = "Start YOLO sessions without asking";
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx) = open_build_box(cx);
        show(cx, Page::Permissions);
        reach(cx, YOLO);
        assert_eq!(on(cx, YOLO), Some(false));
        click(cx, HELP);
        select_help(cx, HELP);
        copy_key_counts(
            cx,
            "Farhelm asks you to confirm each YOLO launch on this host.",
        );
        assert_eq!(focused_id(cx).as_deref(), Some(YOLO));
        assert!(helm.commands().is_empty());
        assert!(!drawn(cx, "prompt"));

        show_next_frame(cx);
        let control = bounds(cx, YOLO);
        let track = gpui::point(
            control.left() + crate::components::Checkbox::SWITCH_MARK_WIDTH / 2.,
            control.center().y,
        );
        cx.simulate_click(track, gpui::Modifiers::none());
        settle(cx);
        let (id, path, body) = one_command(&mut helm);
        assert_eq!(path, "/api/hosts/2/yolo-without-asking");
        assert_eq!(body, json!({ "yolo_without_asking": true }));
        assert_eq!(host_work(cx), Some(Work::Save));
        assert_eq!(on(cx, YOLO), Some(true));
        let saving = label(cx, HELP).expect("the explanation stays visible while saving");
        assert!(saving.contains("YOLO sessions on this host start without asking."));
        assert_eq!(switch_description(cx, NAME).as_ref(), Some(&saving));
        keys(cx, "escape");
        let dialog = dialog(cx);
        // The shortcut would cancel the close too. Check the mark before sending it.
        let close = cx
            .update(|_, cx| dialog.read(cx).waiting_close)
            .expect("Escape is waiting for the save");
        assert!(!cx.update(|_, cx| focus::has_moved_on(&close, cx)));
        assert_waiting(cx);
        select_help(cx, HELP);
        assert!(cx.update(|_, cx| focus::has_moved_on(&close, cx)));
        assert_eq!(host_work(cx), Some(Work::Save));
        assert!(!drawn(cx, WAITING), "selection alone cancelled the close");
        copy_key_counts(cx, &saving);
        assert_eq!(focused_id(cx).as_deref(), Some(YOLO));
        assert!(!drawn(cx, "host-yolo-without-asking-busy"));
        assert!(helm.commands().is_empty());
        push_build_box(&mut helm, |host| host.yolo_without_asking = true, cx);
        helm.reply(id, 200, None);
        settle(cx);
        assert_eq!(host_work(cx), None);
        assert_eq!(on(cx, YOLO), Some(true));
        assert!(!drawn(cx, "prompt"));
        keys(cx, "escape");
        assert!(!any_open(cx));
    });
}

/// Why this matters: R-ZAXXN and R-68T9A have a failed save reported and its attempted change discarded, and with no
/// optimistic copy a switch that kept its refused value would claim a permission the helm does not hold. Specified: the
/// YOLO switch shows on while its save is in flight; the helm's refusal puts it back off with the helm's words,
/// escaped, in the line under it; the next save that succeeds takes the line away.
#[gpui::test]
fn a_refused_permission_shows_the_stored_value_and_the_helms_words(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    show(cx, Page::Permissions);
    let yolo = "host-yolo-without-asking";
    click(cx, yolo);
    let (id, _, _) = one_command(&mut helm);
    assert_eq!(on(cx, yolo), Some(true), "the pending value shows");
    helm.reply(id, 409, Some(json!("fixture\u{202E} refusal")));
    settle(cx);
    assert_eq!(on(cx, yolo), Some(false), "the stored value is back");
    assert_eq!(
        label(cx, "host-yolo-without-asking-error").as_deref(),
        Some("fixture<U+202E> refusal")
    );

    click(cx, yolo);
    let (id, _, _) = one_command(&mut helm);
    push_build_box(&mut helm, |host| host.yolo_without_asking = true, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert!(label(cx, "host-yolo-without-asking-error").is_none());
}

/// Why this matters: these switches save as they are pressed and decide what agents may do on the host without asking.
/// When the helm refuses a save, the switch goes back at once, and GPUI draws that before it handles the next key but
/// shows it only afterwards. A Space pressed while the user still sees on means "turn it off", and must not send the
/// request to turn it on again (R-DT3YT, R-TS3VJ).
///
/// Specified: with the YOLO switch shown on while its save is out, the helm refuses it. A Space sent before the restored
/// off value is on screen sends nothing. A fresh Space afterwards sends the opposite of the off value on screen.
#[gpui::test]
fn a_permission_switch_ignores_a_press_until_its_value_is_on_screen(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    show(cx, Page::Permissions);
    let yolo = "host-yolo-without-asking";
    reach(cx, yolo);
    keys(cx, "space");
    let (id, _, _) = one_command(&mut helm);
    show_next_frame(cx);
    assert_eq!(
        on(cx, yolo),
        Some(true),
        "the premise: on is on screen while it saves"
    );
    helm.reply(id, 409, Some(json!("refused")));
    settle(cx);
    assert_eq!(
        on(cx, yolo),
        Some(false),
        "the premise: off is drawn again, not shown yet"
    );
    assert_eq!(focused_id(cx).as_deref(), Some(yolo));

    // Raw input: `keys` shows a frame first and would close the gap under test.
    cx.simulate_keystrokes("space");
    settle(cx);
    assert!(
        helm.commands().is_empty(),
        "a press aimed at on asked for nothing"
    );

    keys(cx, "space");
    let (_, path, body) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/yolo-without-asking");
    assert_eq!(body, json!({ "yolo_without_asking": true }));
}

/// Why this matters: a permission switch that flips back while the user is pressing it must not turn the click into its
/// opposite. The user pressed on to turn agents' free rein off, sees off, and leaves, and letting go of the button used
/// to grant it again (R-2743Q). Specified: with the YOLO switch shown on while its save is out and the button held on
/// it, the helm refuses the save; letting go once off is on screen sends nothing; the next click asks for on.
#[gpui::test]
fn a_click_held_while_a_permission_changes_grants_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    show(cx, Page::Permissions);
    let yolo = "host-yolo-without-asking";
    click(cx, yolo);
    let (id, _, _) = one_command(&mut helm);
    show_next_frame(cx);
    assert_eq!(
        on(cx, yolo),
        Some(true),
        "the premise: on is on screen while it saves"
    );
    let at = center(cx, yolo);
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    helm.reply(id, 409, Some(json!("refused")));
    show_next_frame(cx);
    assert_eq!(
        on(cx, yolo),
        Some(false),
        "the premise: off is on screen again"
    );
    assert!(
        bounds(cx, yolo).contains(&at),
        "the premise: the switch is still under the pointer"
    );
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    assert!(
        helm.commands().is_empty(),
        "the click pressed on on asked for nothing"
    );

    click(cx, yolo);
    let (_, path, body) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/yolo-without-asking");
    assert_eq!(body, json!({ "yolo_without_asking": true }));
}

// ---- Connection ------------------------------------------------------------------------------------------------------

/// Why this matters: the destination is where Farhelm dials the host, and the old flow keeps a refused draft in place
/// with the helm's reason so the user can correct it, including the helm's answer that the change waits for a setup or
/// Update running on the host. Specified: Edit swaps in a field holding the stored destination, with focus; what is
/// typed goes as `POST /api/hosts/2/destination` `{"ssh": ...}`; a refusal keeps the field and the draft with the
/// helm's words under the row, a 504 likewise; a save that succeeds closes the field with focus back on Edit, and the
/// row shows the new destination.
#[gpui::test]
fn the_destination_saves_as_typed_and_a_refusal_stays_in_place(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    click(cx, "host-settings-edit-destination");
    let editor = dialog(cx);
    let (seeded, focused) = cx.update(|window, cx| {
        let field = &editor.read(cx).destination;
        (
            field.draft().value().clone(),
            field.input().focus_handle(cx).is_focused(window),
        )
    });
    assert_eq!(seeded, "dev@build-box");
    assert!(focused, "focus went into the field");

    select_all_text(cx);
    keys(cx, "n e w b o x enter");
    let (id, path, body) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/destination");
    assert_eq!(body, json!({ "ssh": "newbox" }));
    helm.reply(id, 409, Some(json!("another host is already at newbox")));
    settle(cx);
    assert_eq!(
        label(cx, "host-settings-destination-error").as_deref(),
        Some("another host is already at newbox")
    );
    assert_eq!(editing(cx), Some(Field::Destination), "still open");

    keys(cx, "enter");
    let (id, _, body) = one_command(&mut helm);
    assert_eq!(body, json!({ "ssh": "newbox" }), "the draft was kept");
    let waiting = "the host did not take the new destination within 20 seconds, most likely because a setup or \
                   update is running on it";
    helm.reply(id, 504, Some(json!(waiting)));
    settle(cx);
    assert_eq!(
        label(cx, "host-settings-destination-error").as_deref(),
        Some(waiting)
    );

    keys(cx, "enter");
    let (id, _, _) = one_command(&mut helm);
    push_build_box(
        &mut helm,
        |host| host.destination = Some("newbox".into()),
        cx,
    );
    helm.reply(id, 200, None);
    settle(cx);
    assert_eq!(editing(cx), None, "closed");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-settings-edit-destination")
    );
    let painted: Vec<String> = frame(cx)
        .into_iter()
        .flat_map(|node| node.texts.into_iter().map(|line| line.text.to_string()))
        .collect();
    assert!(painted.iter().any(|line| line == "newbox"), "{painted:?}");
}

/// Why this matters: the destination is where a launch on the host dials, so changing it while a session launch is in
/// flight is the race the old app's page-wide token kept out; the migration's orchestrator decided that it alone of the
/// dialog's saves waits for a launch, and the alias does not. Specified: with a launcher `Launch` in flight, Save of a
/// typed destination sends nothing, the row says "Destination: not started, a session launch is in progress; try again
/// when it finishes", and the field stays open with the draft as typed; once the launch settles, Save again in the same
/// open field sends the kept draft and the line goes; with another launch in flight, the alias's Save still sends.
#[gpui::test]
fn the_destination_waits_for_a_launch_and_the_alias_does_not(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    click(cx, "host-settings-edit-destination");
    select_all_text(cx);
    keys(cx, "n e w b o x enter");
    assert!(helm.commands().is_empty(), "nothing was sent");
    assert_eq!(
        label(cx, "host-settings-destination-launch"),
        Some(format!("Destination: {}", crate::hosts::LAUNCH_IN_FLIGHT))
    );
    assert_eq!(editing(cx), Some(Field::Destination), "still open");
    let editor = dialog(cx);
    let draft = cx.update(|_, cx| editor.read(cx).destination.draft().value().clone());
    assert_eq!(draft, "newbox", "the draft was kept");

    helm.reply(launch, 200, None);
    settle(cx);
    assert!(nothing_in_flight(cx), "the premise: the launch settled");
    keys(cx, "enter");
    let (saved, path, body) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/destination");
    assert_eq!(body, json!({ "ssh": "newbox" }), "the kept draft went");
    assert_eq!(
        label(cx, "host-settings-destination-launch"),
        None,
        "the line went with the press that got past the launch check"
    );
    helm.reply(saved, 200, None);
    settle(cx);

    start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    click(cx, "host-settings-edit-alias");
    select_all_text(cx);
    keys(cx, "b o x enter");
    let (_, path, _) = one_command(&mut helm);
    assert_eq!(
        path, "/api/hosts/2/alias",
        "the alias went during the launch"
    );
}

/// A mode edit must wait for a launch that uses the old route. A refused
/// edit shows the helm's reason and returns to the mode shown by Hosts.
#[gpui::test]
fn tailscale_mode_waits_for_a_launch_and_uses_the_helm_value_after_refusal(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = open_build_box(cx);
    let switch = "host-settings-tailscale";
    assert_eq!(on(cx, switch), Some(false));
    let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    click(cx, switch);
    assert!(helm.commands().is_empty());
    assert_eq!(on(cx, switch), Some(false));
    assert_eq!(
        label(cx, "host-settings-tailscale-launch").as_deref(),
        Some(crate::hosts::LAUNCH_IN_FLIGHT)
    );

    helm.reply(launch, 200, None);
    settle(cx);
    assert!(nothing_in_flight(cx));
    click(cx, switch);
    let (id, path, body) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/tailscale");
    assert_eq!(body, json!({ "tailscale": true }));
    assert_eq!(on(cx, switch), Some(true));
    helm.reply(id, 409, Some(json!("This host is busy")));
    settle(cx);
    assert_eq!(on(cx, switch), Some(false));
    assert_eq!(
        label(cx, "host-settings-tailscale-error").as_deref(),
        Some("This host is busy")
    );

    click(cx, switch);
    let (id, _, _) = one_command(&mut helm);
    push_build_box(&mut helm, |host| host.tailscale = true, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert_eq!(on(cx, switch), Some(true));
    assert_eq!(label(cx, "host-settings-tailscale-error"), None);
}

/// Why this matters: this switch decides how Farhelm checks the host's SSH key, and it draws whatever value the helm
/// pushes, whenever that arrives. A Space pressed while the user still sees off means "turn it on", and must not turn it
/// off because the new value was drawn a moment earlier (R-DT3YT, R-TS3VJ).
///
/// Specified: with the switch on screen as off, the helm pushes it on. A Space sent before that is on screen sends
/// nothing. A fresh Space afterwards sends off, the opposite of the value on screen.
#[gpui::test]
fn the_tailscale_switch_ignores_a_press_until_its_value_is_on_screen(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    let switch = "host-settings-tailscale";
    reach(cx, switch);
    show_next_frame(cx);
    assert_eq!(on(cx, switch), Some(false), "the premise: off is on screen");
    push_build_box(&mut helm, |host| host.tailscale = true, cx);
    assert_eq!(
        on(cx, switch),
        Some(true),
        "the premise: on is drawn, not shown yet"
    );
    assert_eq!(focused_id(cx).as_deref(), Some(switch));

    // Raw input: `keys` shows a frame first and would close the gap under test.
    cx.simulate_keystrokes("space");
    settle(cx);
    assert!(
        helm.commands().is_empty(),
        "a press aimed at off asked for nothing"
    );

    keys(cx, "space");
    let (_, path, body) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/tailscale");
    assert_eq!(body, json!({ "tailscale": false }));
}

/// Why this matters: the alias is the name a host is shown under, and clearing it must be possible (the helm then names
/// the host by its destination); Escape in an open field must close the field, not the whole dialog, as the old
/// dialog's did, also after a stray press on the veil beside the dialog (the old "host-settings-backdrop-escape").
/// Specified: a press on the veil over the local host's menu toggle, outside the dialog, only takes the press: no menu
/// opens, and the dialog, the field and focus in the field stay (the old backdrop took focus out of the dialog; here
/// the veil leaves it where it was, and the Escape closes the field all the same). Escape in the alias field closes it
/// with nothing sent, the dialog open and focus on Edit alias. A new alias goes as `{"alias": "box"}` with Save
/// reading Saving… while it waits. An emptied field goes as `{"alias": null}`.
#[gpui::test]
fn the_alias_saves_and_clears_and_escape_closes_only_its_field(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    click(cx, "host-settings-edit-alias");
    assert!(
        field_focused(cx, Field::Alias),
        "the premise: focus went into the field"
    );
    // A live control under the veil: without the veil, this press would open the local host's menu.
    let veil = crate::test_support::center(cx, "host-menu-toggle-1");
    let shown = node(&frame(cx), "host-settings").expect("the premise: the dialog is drawn");
    assert!(
        !shown.bounds.contains(&veil),
        "the premise: the press lands beside the dialog"
    );
    cx.simulate_click(veil, gpui::Modifiers::none());
    settle(cx);
    assert!(
        node(&frame(cx), "host-menu").is_none(),
        "the veil took the press: no menu opened"
    );
    assert_eq!(
        editing(cx),
        Some(Field::Alias),
        "the veil left the field open"
    );
    assert!(field_focused(cx, Field::Alias), "and focus in it");
    keys(cx, "x escape");
    assert!(helm.commands().is_empty(), "Escape sent nothing");
    assert!(any_open(cx), "the dialog stayed open");
    assert_eq!(editing(cx), None, "the field closed");
    assert_eq!(focused_id(cx).as_deref(), Some("host-settings-edit-alias"));

    keys(cx, "enter");
    select_all_text(cx);
    keys(cx, "b o x enter");
    let (id, path, body) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/alias");
    assert_eq!(body, json!({ "alias": "box" }));
    assert_field_saving(cx, "host-settings-alias-save");
    push_build_box(&mut helm, |host| host.alias = Some("box".into()), cx);
    helm.reply(id, 200, None);
    settle(cx);

    keys(cx, "enter");
    select_all_text(cx);
    keys(cx, "backspace enter");
    let (_, _, body) = one_command(&mut helm);
    assert_eq!(body, json!({ "alias": null }));
}

/// Saving an untouched alias closes its editor without sending the old value. An agent's rename may still be waiting
/// for the host's locks when the user presses Save, so following pushed values alone cannot protect it.
#[gpui::test]
fn saving_an_untouched_alias_closes_it_without_writing(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    push_build_box(&mut helm, |host| host.alias = Some("old alias".into()), cx);
    click(cx, "host-settings-edit-alias");
    assert_eq!(editing(cx), Some(Field::Alias));
    assert!(field_focused(cx, Field::Alias));
    let editor = dialog(cx);
    cx.update(|_, cx| {
        let draft = editor.read(cx).alias.draft();
        assert_eq!(draft.value(), "old alias");
        assert!(!draft.is_touched());
    });

    click(cx, "host-settings-alias-save");
    assert!(helm.commands().is_empty(), "no stale alias was sent");
    assert!(any_open(cx), "host settings stay open");
    assert_eq!(editing(cx), None);
    assert_eq!(focused_id(cx).as_deref(), Some("host-settings-edit-alias"));
}

/// Why this matters: a destination save the helm answered with a timeout may still be waiting for the host's locks, and
/// the store keeps the old value until it is applied. Save on a field opened with that old value would undo the change
/// the user made a moment before (R-G409B).
///
/// Specified: Save on an open, untouched destination sends nothing and closes the field, with focus back on its Edit. A
/// launch in flight does not matter, since nothing is sent: the field closes without the line that says the change
/// waits for the launch. After a refusal, Save sends the same typed value again.
#[gpui::test]
fn saving_an_untouched_destination_closes_it_without_writing(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    let editor = dialog(cx);
    let open_untouched = |cx: &mut VisualTestContext| {
        click(cx, "host-settings-edit-destination");
        assert!(field_focused(cx, Field::Destination), "the premise: open");
        cx.update(|_, cx| {
            let draft = editor.read(cx).destination.draft();
            assert_eq!(draft.value(), "dev@build-box");
            assert!(!draft.is_touched(), "the premise: untouched");
        });
    };
    let edit = Some("host-settings-edit-destination");

    open_untouched(cx);
    click(cx, "host-settings-destination-save");
    assert!(helm.commands().is_empty(), "no stale destination was sent");
    assert!(any_open(cx), "host settings stay open");
    assert_eq!(editing(cx), None);
    assert_eq!(focused_id(cx).as_deref(), edit);

    let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    open_untouched(cx);
    click(cx, "host-settings-destination-save");
    assert_eq!(editing(cx), None, "closed during a launch too");
    assert_eq!(label(cx, "host-settings-destination-launch"), None);
    helm.reply(launch, 200, None);
    settle(cx);

    click(cx, "host-settings-edit-destination");
    select_all_text(cx);
    keys(cx, "n e w b o x enter");
    let (id, _, _) = one_command(&mut helm);
    helm.reply(id, 409, Some(json!("another host is already at newbox")));
    settle(cx);
    click(cx, "host-settings-destination-save");
    let (_, path, body) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/destination");
    assert_eq!(
        body,
        json!({ "ssh": "newbox" }),
        "a refused value is sent again"
    );
}

/// Why this matters: the local host takes an alias too (R-SD8RV: "the local host may have one"), and
/// the row must then name it by that alias rather than "Local (this machine)"; it has no destination, so its details
/// show no destination line, aliased or not (`sidebar.spec.ts`, "aliasing the local host shows it in the host panel").
/// Its settings offer the alias, Edit alias first (`focus_starts_on_the_first_edit`), and the alias field's save is
/// `the_alias_saves_and_clears_and_escape_closes_only_its_field`'s, so this starts from the helm's push of the saved
/// alias. Specified: once the helm pushes the local host aliased "laptop", its row reads "laptop", and with Details on
/// none of its detail lines is a destination.
#[gpui::test]
fn a_local_host_pushed_with_an_alias_is_named_by_it(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&reference_hosts())]);
    let alias = |host: &mut HostView| {
        host.alias = Some("laptop".into());
        host.name = "laptop".into();
    };
    push_reference_host(&mut helm, 0, alias, cx);
    assert_eq!(label(cx, "host-row-1").as_deref(), Some("laptop"));
    click(cx, "host-details-toggle");
    let lines = details(&frame(cx), 1);
    assert!(!lines.is_empty(), "the premise: its details show");
    assert!(
        !lines.iter().any(|line| line.starts_with("Destination")),
        "{lines:?}"
    );
}

/// Why this matters: a save in flight must not be abandoned by Escape, or the field would close while the helm may
/// still refuse the value, and its words would have nowhere to show; the old dialog's Escape followed its field's
/// Cancel, which is unavailable mid-save. Specified: with the destination's save in flight, Escape sends nothing more,
/// leaves the dialog and the field open, and explains the wait until the helm answers. The Escape was a key press,
/// so the Save's own move back to Edit does not run (the user moved on since the Save); focus, left on the field that
/// went, is recovered to the closest remaining control. With Tailscale at the left of its row, the center
/// of Edit destination is closer to the old field than the center of the switch.
#[gpui::test]
fn escape_while_a_save_is_in_flight_keeps_the_field_open(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    click(cx, "host-settings-edit-destination");
    select_all_text(cx);
    keys(cx, "n e w b o x enter");
    let (id, _, _) = one_command(&mut helm);
    assert_eq!(host_work(cx), Some(Work::Save), "the premise: in flight");
    assert_eq!(focused_id(cx).as_deref(), Some("input-state"));

    // Recovery and the Save now name the same button. The final focus alone cannot tell us
    // whether Escape invalidated the Save's request, so check the input mark separately.
    let before_escape = cx.update(|_, cx| focus::Mark::take(cx));
    keys(cx, "escape");
    assert!(cx.update(|_, cx| focus::has_moved_on(&before_escape, cx)));
    assert_waiting(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("input-state"));
    assert!(helm.commands().is_empty(), "Escape sent nothing");
    assert!(any_open(cx), "the dialog stayed open");
    assert_eq!(
        editing(cx),
        Some(Field::Destination),
        "the field stayed open"
    );

    push_build_box(
        &mut helm,
        |host| host.destination = Some("newbox".into()),
        cx,
    );
    helm.reply(id, 200, None);
    settle(cx);
    assert_eq!(editing(cx), None, "the answer closed it");
    assert!(!drawn(cx, WAITING));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-settings-edit-destination"),
        "focus recovers to the nearest remaining control"
    );
}

/// Why this matters: the close controls reach the dialog's dismissal hook (R-KB711), which tells them from Escape only
/// by the dialog's `closing` mark. Escape over an open field closes the field (the old dialog's), while a close control
/// closes the dialog past an open field holding nothing unsaved; but neither may close it while the field's save is
/// out, or the helm's refusal would have nowhere to show (R-DBKX9, R-0GZCQ). A mark left set, or never set, would swap
/// the two behaviors: one never set lets Close stop at the open field, and one left set by a close the hook held makes
/// the next Escape close the dialog past an open field. Specified: with the destination's field open and untouched and
/// no save out, the footer's Close closes the dialog; reopened, with the field's save of a typed destination out, the
/// header's close control and the footer's Close each send nothing and leave the dialog and the field open. The button
/// shows Saving… throughout the write, but the footer explains the hold only after a press. Once the
/// helm answers, Escape in the reopened field closes only the field, and then the footer's Close closes the dialog.
#[gpui::test]
fn the_close_controls_pass_an_open_field_but_not_its_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    click(cx, "host-settings-edit-destination");
    assert_eq!(
        editing(cx),
        Some(Field::Destination),
        "the premise: the field is open"
    );
    assert_eq!(host_work(cx), None, "the premise: no save is out");
    click(cx, "host-settings-footer-close");
    assert!(!any_open(cx), "Close closed the dialog past the open field");
    assert!(helm.commands().is_empty(), "closing sent nothing");

    open_from_menu(&mut helm, cx, "host-menu-toggle-2");
    click(cx, "host-settings-edit-destination");
    select_all_text(cx);
    keys(cx, "n e w b o x enter");
    let (id, _, _) = one_command(&mut helm);
    assert_eq!(host_work(cx), Some(Work::Save), "the premise: in flight");
    assert_field_saving(cx, "host-settings-destination-save");
    assert!(!drawn(cx, WAITING), "nobody tried to close yet");
    for close in ["host-settings-close", "host-settings-footer-close"] {
        click(cx, close);
        assert_waiting(cx);
        assert!(
            any_open(cx),
            "{close} kept the dialog while the save is out"
        );
        assert_eq!(
            editing(cx),
            Some(Field::Destination),
            "{close} kept the field open"
        );
    }
    assert!(
        helm.commands().is_empty(),
        "the close controls sent nothing"
    );

    push_build_box(
        &mut helm,
        |host| host.destination = Some("newbox".into()),
        cx,
    );
    helm.reply(id, 200, None);
    settle(cx);
    assert_eq!(editing(cx), None, "the answer closed the field");
    assert!(!drawn(cx, WAITING));

    // The held closes above must leave no mark behind: an Escape that still read one as a close control's would close
    // the dialog past the field instead of closing the field.
    click(cx, "host-settings-edit-destination");
    assert_eq!(
        editing(cx),
        Some(Field::Destination),
        "the premise: the field is open again"
    );
    keys(cx, "escape");
    assert!(any_open(cx), "Escape left the dialog open");
    assert_eq!(editing(cx), None, "Escape closed the field");

    click(cx, "host-settings-footer-close");
    assert!(!any_open(cx), "Close closes once the save answered");
}

/// Why this matters: every control in the dialog saves under the host's one key and none is drawn unavailable while
/// another save runs, so each must say why its press sent nothing, in the place its own refusal would show. Specified:
/// with the YOLO switch's save in flight, a click on Rocket on the Appearance page sends nothing, keeps Cloud pressed
/// and draws Settings' busy line ([`Refused::WORDS`], "Not saved: another operation was in progress. Try again.")
/// under the picker; a second click on YOLO, whose own save is in flight, moves the line under the switch, and
/// Appearance no longer shows it; the folder field's Use default, a view of its own, draws the line under the field
/// too; the alias field's Save sends nothing and draws the line under the alias row, with the field still open; once
/// YOLO's save is answered, the alias Save sends and takes the line away.
#[gpui::test]
fn a_press_during_another_save_on_the_host_says_why_it_sent_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) =
        open_build_box_with_folder(cx, json!({ "root": "/srv/box", "default": null }));
    let yolo = "host-yolo-without-asking";
    show(cx, Page::Permissions);
    click(cx, yolo);
    let (id, _, _) = one_command(&mut helm);
    assert_eq!(host_work(cx), Some(Work::Save), "the premise: in flight");

    show(cx, Page::Appearance);
    click(cx, "host-icon-rocket");
    assert!(helm.commands().is_empty(), "the key held the picker back");
    assert_eq!(
        on(cx, "host-icon-cloud"),
        Some(true),
        "the stored icon shows"
    );
    assert_eq!(
        label(cx, "host-settings-appearance-busy").as_deref(),
        Some(Refused::WORDS)
    );

    show(cx, Page::Permissions);
    click(cx, yolo);
    assert!(
        helm.commands().is_empty(),
        "its own save is still in flight"
    );
    assert_eq!(
        label(cx, &format!("{yolo}-busy")).as_deref(),
        Some(Refused::WORDS)
    );
    show(cx, Page::Appearance);
    assert!(
        !drawn(cx, "host-settings-appearance-busy"),
        "only the latest press"
    );

    show(cx, Page::Checkouts);
    click(cx, "checkout-folder-use-default");
    assert!(helm.commands().is_empty(), "the key held Use default back");
    assert_eq!(
        label(cx, "checkout-folder-busy").as_deref(),
        Some(Refused::WORDS)
    );

    show(cx, Page::Connection);
    click(cx, "host-settings-edit-alias");
    select_all_text(cx);
    keys(cx, "b o x");
    click(cx, "host-settings-alias-save");
    assert!(helm.commands().is_empty(), "the key held the alias back");
    assert_eq!(editing(cx), Some(Field::Alias), "the field stays open");
    assert_eq!(
        label(cx, "host-settings-alias-busy").as_deref(),
        Some(Refused::WORDS)
    );

    push_build_box(&mut helm, |host| host.yolo_without_asking = true, cx);
    helm.reply(id, 200, None);
    settle(cx);
    click(cx, "host-settings-alias-save");
    let (_, path, _) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/alias");
    assert!(
        !drawn(cx, "host-settings-alias-busy"),
        "a started save took it away"
    );
}

// ---- Appearance ------------------------------------------------------------------------------------------------------

/// Why this matters: the helm stores a host's icon and color together and refuses a body without both, and a click must
/// save at once (R-2W26P, R-MQYRV). Specified: a click on Rocket sends `{"icon": "rocket", "color": "default"}` and
/// shows Rocket pressed while in flight; the helm's refusal puts Cloud back with its words under the picker; a click on
/// Teal sends `{"icon": "cloud", "color": "teal"}`.
#[gpui::test]
fn an_appearance_choice_saves_icon_and_color_together(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    show(cx, Page::Appearance);
    assert_eq!(on(cx, "host-icon-cloud"), Some(true), "the premise");
    click(cx, "host-icon-rocket");
    let (id, path, body) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/appearance");
    assert_eq!(
        body,
        json!({ "icon": HostIcon::Rocket.as_str(), "color": HostColor::Default.as_str() })
    );
    assert_eq!(on(cx, "host-icon-rocket"), Some(true));
    helm.reply(id, 409, Some(json!("fixture appearance refusal")));
    settle(cx);
    assert_eq!(
        on(cx, "host-icon-cloud"),
        Some(true),
        "the stored icon is back"
    );
    assert_eq!(
        label(cx, "host-settings-appearance-error").as_deref(),
        Some("fixture appearance refusal")
    );

    click(cx, "host-color-teal");
    let (_, _, body) = one_command(&mut helm);
    assert_eq!(body, json!({ "icon": "cloud", "color": "teal" }));
}

/// Why this matters: `CONTRACT/keyboard-focus.md`: every choice must be reachable
/// and usable without a pointer, and the old picker's choices were buttons Tab reached one by one (not a radio group
/// the arrows walk, which would save at every step). From the Appearance sidebar button, Tab passes the sidebar buttons
/// below it (Checkouts, Permissions, Credentials and Tunnels) to reach Cloud, the page's first control. One more Tab reaches
/// House. Enter there sends House with the current color; fifteen more Tabs reach the Default color and one more
/// Lavender, where Space sends Lavender with the current icon.
#[gpui::test]
fn the_picker_is_reached_and_used_by_keyboard(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    show(cx, Page::Appearance);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-settings-section-appearance"),
        "the premise: the click focused the sidebar button"
    );
    keys(cx, "tab tab tab tab tab");
    assert_eq!(focused_id(cx).as_deref(), Some("host-icon-cloud"));
    keys(cx, "tab enter");
    assert_eq!(focused_id(cx).as_deref(), Some("host-icon-house"));
    let (id, _, body) = one_command(&mut helm);
    assert_eq!(body, json!({ "icon": "house", "color": "default" }));
    helm.reply(id, 409, None);
    settle(cx);

    keys(cx, &vec!["tab"; 15].join(" "));
    assert_eq!(focused_id(cx).as_deref(), Some("host-color-default"));
    keys(cx, "tab space");
    assert_eq!(focused_id(cx).as_deref(), Some("host-color-lavender"));
    let (_, _, body) = one_command(&mut helm);
    assert_eq!(body, json!({ "icon": "cloud", "color": "lavender" }));
}

// ---- Focus while a save is out -------------------------------------------------------------------------------------

/// Why this matters: while a save ran, the old dialog disabled every control and gave its body a stop of its own, so
/// the keyboard could still scroll it (`keyboard-scroll.spec.ts`, "host settings remain keyboard-scrollable while every
/// setting is saving", and `modal-layout.spec.ts`, "host-settings scrollports stay reachable while saving", at
/// reference commit `24bc0580`). Here no control locks during a save (the module's NOTE), so the keyboard reaches the
/// body through its controls, and each must scroll into view as Tab lands on it. Specified: in a window of the app's
/// least size, a typed destination is saved with Enter and left unanswered; the Permissions page, shown meanwhile,
/// leaves the field open (its save is out) and scrolls with its last switch below the fold; Tab from the page's
/// sidebar button then walks down the page to "Open local-network links without asking", each control it lands on in
/// the body drawn whole inside it, and the save is still out at the end.
#[gpui::test]
fn tab_walks_down_the_body_while_a_destination_save_is_held(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&reference_hosts())]);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    open_from_menu(&mut helm, cx, "host-menu-toggle-2");
    click(cx, "host-settings-edit-destination");
    select_all_text(cx);
    keys(cx, "n e w b o x enter");
    let (_, path, _) = one_command(&mut helm);
    assert_eq!(
        path, "/api/hosts/2/destination",
        "the premise: the save is out"
    );
    show(cx, Page::Permissions);
    assert_eq!(
        editing(cx),
        Some(Field::Destination),
        "a field whose save is out stays open"
    );
    let (last, body) = (
        "host-local-links-without-asking",
        bounds(cx, "host-settings-body"),
    );
    let below = node(&frame(cx), last).is_some_and(|node| node.bounds.top() >= body.bottom());
    assert!(below, "the premise: the last switch is below the fold");

    let mut landed = Vec::new();
    while landed.last().map(String::as_str) != Some(last) && landed.len() < 40 {
        keys(cx, "tab");
        // The focused node itself, not a lookup by its id: GPUI Kit's text inputs all share one id (`input-state`), so
        // the first node under it can be the destination field while the checkout folder's holds focus.
        let focused = frame(cx)
            .into_iter()
            .find(|node| node.flags.focused && node.element_id.is_some());
        let focused = focused.expect("Tab landed on a control");
        let (id, at) = (
            focused
                .element_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
            focused.bounds,
        );
        let body = bounds(cx, "host-settings-body");
        // The sidebar buttons below Permissions come first; they are not in the body.
        let in_body = !id.starts_with("host-settings-section-");
        let whole = !in_body || (at.top() >= body.top() && at.bottom() <= body.bottom());
        assert!(
            whole,
            "{id} is drawn whole inside the body: {at:?} in {body:?}"
        );
        landed.push(id);
    }
    assert_eq!(landed.last().map(String::as_str), Some(last), "{landed:?}");
    assert_eq!(host_work(cx), Some(Work::Save), "the save is still out");
}

/// Why this matters: a switch saves as it is toggled, and the old dialog's lock took the switch away while it saved, so
/// it had to put focus back on that very switch afterwards (`keyboard-scroll.spec.ts`, "host settings keep usable focus
/// after a successful checkbox save" and "host settings automatic busy recovery remembers the commands checkbox", at
/// reference commit `24bc0580`). Here the switch stays live through its save, so focus must simply never leave it. Keys
/// alone drive it, so the click rule plays no part. Specified: for the YOLO switch, then the commands switch, each
/// reached by Tab, Space sends its own save and focus stays on it; once the helm pushes the new value and answers, the
/// switch shows on with focus still on it, and Tab moves to the next switch (own sessions, and links).
#[gpui::test]
fn a_space_toggled_switch_keeps_focus_through_its_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    show(cx, Page::Permissions);
    let cases: [(&str, &str, Stores); 2] = [
        (
            "yolo-without-asking",
            "host-own-sessions-without-asking",
            |host| host.yolo_without_asking = true,
        ),
        (
            "commands-without-asking",
            "host-links-without-asking",
            |host| host.commands_without_asking = true,
        ),
    ];
    let mut stored: Vec<Stores> = Vec::new();
    for (route, next, change) in cases {
        let switch = format!("host-{route}");
        for _ in 0..40 {
            if focused_id(cx) == Some(switch.clone()) {
                break;
            }
            keys(cx, "tab");
        }
        assert_eq!(
            focused_id(cx),
            Some(switch.clone()),
            "the premise: Tab reached {route}"
        );
        keys(cx, "space");
        let (id, path, _) = one_command(&mut helm);
        assert_eq!(
            path,
            format!("/api/hosts/2/{route}"),
            "the premise: its save is out"
        );
        assert_eq!(
            focused_id(cx),
            Some(switch.clone()),
            "{route}: focus stays while it saves"
        );

        stored.push(change);
        let all = stored.clone();
        push_build_box(
            &mut helm,
            move |host| all.iter().for_each(|change| change(host)),
            cx,
        );
        helm.reply(id, 200, None);
        settle(cx);
        assert_eq!(on(cx, &switch), Some(true), "{route}: stored");
        assert_eq!(
            focused_id(cx),
            Some(switch.clone()),
            "{route}: focus stayed"
        );
        keys(cx, "tab");
        assert_eq!(
            focused_id(cx).as_deref(),
            Some(next),
            "{route}: Tab goes on"
        );
    }
}

// ---- Checkouts -------------------------------------------------------------------------------------------------------

/// The route `build-box`'s checkout folder reads and saves.
const FOLDER_ROUTE: &str = "/api/hosts/2/checkout-root";

/// [`open_build_box`] with `folder` as the answer to the checkout folder's read.
fn open_build_box_with_folder(
    cx: &mut TestAppContext,
    folder: Value,
) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&reference_hosts())]);
    cx.simulate_resize(size(px(TALL.0), px(TALL.1)));
    settle(cx);
    open_with_folder(&mut helm, cx, "host-menu-toggle-2", folder);
    (helm, cx)
}

/// Every line of text the frame painted, joined with single spaces, so a sentence a wrap split still matches.
fn painted(cx: &mut VisualTestContext) -> String {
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

/// The text in the checkout folder field of the dialog opened last.
fn folder_text(cx: &mut VisualTestContext) -> String {
    let dialog = dialog(cx);
    cx.update(|_, cx| dialog.read(cx).checkout.read(cx).text(cx))
}

/// Click into the checkout folder field, check that the click put focus there, and type `text` over what it holds.
fn type_folder(cx: &mut VisualTestContext, text: &str) {
    click(cx, "checkout-folder");
    let dialog = dialog(cx);
    let focused = cx.update(|window, cx| dialog.read(cx).checkout.read(cx).focused(window, cx));
    assert!(focused, "the premise: the click put focus in the field");
    select_all_text(cx);
    cx.simulate_input(text);
    settle(cx);
}

/// The one command sent since the last call, which must be `method` on the folder's route: its id and its body.
fn one_folder_command(helm: &mut FakeHelm, method: Method) -> (u64, Value) {
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "one command was sent: {sent:?}");
    assert_eq!(
        (sent[0].method, sent[0].path.as_str()),
        (method, FOLDER_ROUTE)
    );
    (sent[0].id, sent[0].body.clone().unwrap_or_default())
}

/// Why this matters: R-G8CKR and R-MQYRV put every host's own checkout folder in its settings dialog, in a
/// Checkouts section between Appearance and Permissions "for every host kind", with the default it inherits shown as
/// the empty field's placeholder; the old dialog had it there with its own note, and the footer already says the folder
/// waits for Save. Specified: `build-box`'s dialog reads `/api/hosts/2/checkout-root` as it opens (the open helper
/// checks that it is the one command sent) and lists Checkouts in its sidebar below Appearance and above Permissions;
/// the Checkouts page draws a group named "Checkouts" whose empty field shows "Default: ~/src", the old note under it,
/// and no Use default; the local host's dialog lists and draws the section too, and with no default set says so.
#[gpui::test]
fn the_checkouts_section_sits_between_appearance_and_permissions_on_every_host(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) =
        open_build_box_with_folder(cx, json!({ "root": null, "default": "~/src" }));
    let nodes = frame(cx);
    let top = |page: Page| {
        let id = page_button(page);
        node(&nodes, id)
            .unwrap_or_else(|| panic!("{id} is drawn"))
            .bounds
            .top()
    };
    assert!(top(Page::Appearance) < top(Page::Checkouts));
    assert!(top(Page::Checkouts) < top(Page::Permissions));
    show(cx, Page::Checkouts);
    assert_eq!(
        label(cx, "host-settings-checkouts").as_deref(),
        Some("Checkouts")
    );
    assert_eq!(folder_text(cx), "");
    let shown = painted(cx);
    assert!(shown.contains("Default: ~/src"), "{shown}");
    assert!(shown.contains(FOLDER_NOTE), "the old note, whole: {shown}");
    assert!(!drawn(cx, "checkout-folder-use-default"));
    keys(cx, "escape");

    open_from_menu(&mut helm, cx, "host-menu-toggle-1");
    show(cx, Page::Checkouts);
    assert!(drawn(cx, "host-settings-checkouts"), "the local host's too");
    assert!(painted(cx).contains("No default set"), "{}", painted(cx));
}

/// Why this matters: the folder decides where every new managed checkout on the host goes, so the dialog must change
/// what the helm stores, not a local copy: `host-checkout-folder.spec.ts` saved, refused, read back and cleared it
/// through the host's own route. And the save must be work on the host's key, which the dialog's other saves share, so
/// that two writes to one host never race. The old case also checked that nothing in the field overflowed, which a helm
/// refusal longer than the field once did here. Specified: a refused folder keeps its draft and shows the helm's
/// words, wrapped inside the section however long they are; a saved one goes as `PUT /api/hosts/2/checkout-root`
/// `{"root": ...}` under the host's key, is read back, says "Checkout folder saved" and offers Use default; Use default
/// sends `{"root": null}`, and the read back empties the field, takes Use default away and shows the default as the
/// placeholder again.
#[gpui::test]
fn the_host_folder_saves_under_the_hosts_key_and_use_default_clears_it(cx: &mut TestAppContext) {
    let (mut helm, cx) =
        open_build_box_with_folder(cx, json!({ "root": null, "default": "~/def" }));
    show(cx, Page::Checkouts);
    type_folder(cx, "~another-user/work");
    click(cx, "checkout-folder-save");
    let (id, body) = one_folder_command(&mut helm, Method::Put);
    assert_eq!(body, json!({ "root": "~another-user/work" }));
    assert_eq!(host_work(cx), Some(Work::Save), "under the host's key");
    let refusal = "checkout root must be an absolute path (or ~, ~/...), not ~user (fixture refusal, long enough \
                   to need more than one line in the dialog)";
    helm.reply(id, 400, Some(json!(refusal)));
    settle(cx);
    assert_eq!(label(cx, "checkout-folder-error").as_deref(), Some(refusal));
    assert_eq!(folder_text(cx), "~another-user/work", "while reloading");
    let nodes = frame(cx);
    let right = |id: &str| {
        node(&nodes, id)
            .unwrap_or_else(|| panic!("{id} is drawn"))
            .bounds
            .right()
    };
    assert!(
        right("checkout-folder-error") <= right("host-settings-checkouts"),
        "the refusal wraps inside its section"
    );
    let (id, _) = one_folder_command(&mut helm, Method::Get);
    helm.reply(id, 200, Some(json!({ "root": null, "default": "~/def" })));
    settle(cx);
    assert_eq!(
        folder_text(cx),
        "~another-user/work",
        "ready for correction"
    );
    assert_eq!(label(cx, "checkout-folder-error").as_deref(), Some(refusal));

    type_folder(cx, "/srv/box");
    click(cx, "checkout-folder-save");
    let (id, body) = one_folder_command(&mut helm, Method::Put);
    assert_eq!(body, json!({ "root": "/srv/box" }));
    helm.reply(id, 204, None);
    settle(cx);
    let (id, _) = one_folder_command(&mut helm, Method::Get);
    helm.reply(
        id,
        200,
        Some(json!({ "root": "/srv/box", "default": "~/def" })),
    );
    settle(cx);
    assert_eq!(
        label(cx, "checkout-folder-saved").as_deref(),
        Some("Checkout folder saved")
    );
    assert_eq!(folder_text(cx), "/srv/box");
    assert!(drawn(cx, "checkout-folder-use-default"));

    click(cx, "checkout-folder-use-default");
    let (id, body) = one_folder_command(&mut helm, Method::Put);
    assert_eq!(body, json!({ "root": null }));
    helm.reply(id, 204, None);
    settle(cx);
    let (id, _) = one_folder_command(&mut helm, Method::Get);
    helm.reply(id, 200, Some(json!({ "root": null, "default": "~/def" })));
    settle(cx);
    assert_eq!(folder_text(cx), "");
    assert!(!drawn(cx, "checkout-folder-use-default"));
    assert!(painted(cx).contains("Default: ~/def"), "{}", painted(cx));
}

/// Race Use default against a change from /old to /new. Whether the field follows /new depends on whether the
/// user typed before trying to clear the override.
fn refuse_clear(cx: &mut VisualTestContext, helm: &mut FakeHelm) {
    click(cx, "checkout-folder-use-default");
    let (id, body) = one_folder_command(helm, Method::Put);
    assert_eq!(body, json!({ "root": null, "expected": "/old" }));
    helm.reply(id, 409, Some(json!("Folder changed elsewhere")));
    settle(cx);
    let (id, _) = one_folder_command(helm, Method::Get);
    helm.reply(
        id,
        200,
        Some(json!({ "root": "/new", "default": "~/def", "compare_on_save": true })),
    );
    settle(cx);
    assert_eq!(
        label(cx, "checkout-folder-error").as_deref(),
        Some("Folder changed elsewhere")
    );
    assert!(!drawn(cx, "checkout-folder-saved"));
    assert!(helm.commands().is_empty(), "no automatic retry");
}

/// Use default sends a clear even with text in the field. A refusal must leave that text for correction and
/// protect the new override from both the footer Save and another clear until the user resolves the conflict.
#[gpui::test]
fn a_refused_use_default_keeps_a_typed_override(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_folder(
        cx,
        json!({ "root": "/old", "default": "~/def", "compare_on_save": true }),
    );
    show(cx, Page::Checkouts);
    assert_eq!(folder_text(cx), "/old");
    check_discard(cx, "checkout-folder-use-default", false);
    type_folder(cx, "/my edit");
    // An accidental Enter after visiting a card must never send the clear. A deliberate
    // press below still sends it and exercises the refusal path.
    check_card_return(
        cx,
        Page::Checkouts,
        "checkout-folder-use-default",
        "checkout-folder-save",
    );
    assert!(helm.commands().is_empty());
    assert_eq!(folder_text(cx), "/my edit");
    refuse_clear(cx, &mut helm);

    show(cx, Page::Permissions);
    assert_eq!(
        label(cx, page_button(Page::Checkouts)).as_deref(),
        Some("Checkouts (unsaved changes)")
    );
    show(cx, Page::Checkouts);
    assert_eq!(folder_text(cx), "/my edit");
    assert!(drawn(cx, "checkout-folder-keep"));
    assert!(painted(cx).contains("/new"), "{}", painted(cx));
    for id in ["checkout-folder-save", "checkout-folder-use-default"] {
        assert!(
            node(&frame(cx), id).is_some_and(|button| button.disabled),
            "{id}"
        );
        click(cx, id);
        assert!(
            helm.commands().is_empty(),
            "{id} cannot replace the changed override"
        );
    }
    click(cx, "checkout-folder-discard");
    assert_eq!(folder_text(cx), "/new");
    assert!(!drawn(cx, "checkout-folder-keep"));
    assert!(!drawn(cx, "checkout-folder-save"));
    assert!(helm.commands().is_empty(), "Discard only changes the draft");
}

/// An untouched field follows the new override and closes without asking. Treating the refused clear as
/// pending typing would offer a Save that could erase the newer override.
#[gpui::test]
fn a_refused_use_default_without_typing_follows_the_saved_override(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_folder(
        cx,
        json!({ "root": "/old", "default": "~/def", "compare_on_save": true }),
    );
    show(cx, Page::Checkouts);
    assert_eq!(folder_text(cx), "/old");
    refuse_clear(cx, &mut helm);
    assert_eq!(folder_text(cx), "/new");
    assert_eq!(
        label(cx, page_button(Page::Checkouts)).as_deref(),
        Some("Checkouts")
    );
    assert!(!drawn(cx, "checkout-folder-save"));
    click(cx, "host-settings-footer-close");
    assert!(!any_open(cx), "no edit to discard");
    assert!(helm.commands().is_empty());
}

/// Why this matters: the old dialog locked the folder field while any other write to the host ran; this port keeps the
/// field live and leaves the ordering to the operation store's one request per key instead (the module docs' NOTE).
/// That is only sound if the key really does hold the folder's Save back, and the folder's save holds the other
/// controls back, or two writes to one host could cross; and since nothing is drawn unavailable, a press the key holds
/// back must say so, or it reads as a broken control. Specified: with a permission's save in flight, the field takes
/// typing, and its Save (the footer's, on the Checkouts page) sends nothing, still reads "Save" and draws Settings'
/// busy line ([`Refused::WORDS`], "Not saved: another operation was in progress. Try again.") under the field; once
/// that save is answered, Save sends the folder and the line goes; with the folder's save in flight, a permission's
/// switch sends nothing, keeps showing the stored value and draws the line under itself; once the save is done and its
/// read-back answered, the key is free and the field says "Checkout folder saved".
#[gpui::test]
fn saves_on_the_host_wait_for_each_other_without_locking_the_folder(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    let yolo = "host-yolo-without-asking";
    show(cx, Page::Permissions);
    click(cx, yolo);
    let (id, _, _) = one_command(&mut helm);
    assert_eq!(host_work(cx), Some(Work::Save), "the premise: in flight");

    show(cx, Page::Checkouts);
    type_folder(cx, "/srv/box");
    assert_eq!(folder_text(cx), "/srv/box", "the field took typing");
    click(cx, "checkout-folder-save");
    assert!(helm.commands().is_empty(), "the key held the folder back");
    assert_eq!(label(cx, "checkout-folder-save").as_deref(), Some("Save"));
    assert_eq!(
        label(cx, "checkout-folder-busy").as_deref(),
        Some(Refused::WORDS)
    );

    push_build_box(&mut helm, |host| host.yolo_without_asking = true, cx);
    helm.reply(id, 200, None);
    settle(cx);
    click(cx, "checkout-folder-save");
    let (id, body) = one_folder_command(&mut helm, Method::Put);
    assert_eq!(body, json!({ "root": "/srv/box" }));
    assert!(!drawn(cx, "checkout-folder-busy"), "its save started");

    show(cx, Page::Permissions);
    click(cx, yolo);
    assert!(helm.commands().is_empty(), "the key held the switch back");
    assert_eq!(on(cx, yolo), Some(true), "the stored value shows");
    assert_eq!(
        label(cx, "host-yolo-without-asking-busy").as_deref(),
        Some(Refused::WORDS)
    );
    helm.reply(id, 204, None);
    settle(cx);
    // The done save reads the folder back; answered, so the test leaves nothing in flight.
    let (id, _) = one_folder_command(&mut helm, Method::Get);
    helm.reply(
        id,
        200,
        Some(json!({ "root": "/srv/box", "default": null })),
    );
    settle(cx);
    assert_eq!(host_work(cx), None, "the key is free again");
    show(cx, Page::Checkouts);
    assert_eq!(
        label(cx, "checkout-folder-saved").as_deref(),
        Some("Checkout folder saved")
    );
}

// ---- Cases of the old `terminal-multihost.spec.ts` ----------------------------------------------------------------

/// Each switch shows its own saved value, but its help has to account for the other grant (R-4WE27).
/// In particular, switching off same-host access while commands are allowed won't restore approval prompts.
/// Check each explanation separately so a warning beside the other switch can't satisfy the assertion.
#[gpui::test]
fn each_permissions_help_follows_its_switch(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    show(cx, Page::Permissions);
    for (own, commands) in [(false, false), (false, true), (true, true), (true, false)] {
        for yolo in [false, true] {
            push_build_box(
                &mut helm,
                |host| {
                    host.own_sessions_without_asking = own;
                    host.commands_without_asking = commands;
                    host.yolo_without_asking = yolo;
                },
                cx,
            );
            assert_eq!(on(cx, YOLO), Some(yolo));
            assert_eq!(on(cx, "host-own-sessions-without-asking"), Some(own));
            assert_eq!(on(cx, "host-commands-without-asking"), Some(commands));

            let launch = label(cx, "host-yolo-without-asking-help").unwrap();
            assert_eq!(
                launch.contains("YOLO sessions on this host start without asking"),
                yolo
            );
            assert_eq!(
                launch.contains("asks you to confirm each YOLO launch"),
                !yolo
            );

            let local = label(cx, "host-own-sessions-without-asking-help").unwrap();
            let broad = label(cx, "host-commands-without-asking-help").unwrap();
            let shown = painted(cx);
            for (name, help) in [
                ("Manage sessions on this host without asking", &local),
                ("Run farhelm commands without asking", &broad),
            ] {
                assert_eq!(switch_description(cx, name).as_ref(), Some(help));
                assert!(shown.contains(help), "{name} didn't show its description");
                assert!(help.contains("On hosts that ask before YOLO launches, Farhelm refuses agents' YOLO and command launches"), "{help}");
                assert!(
                    help.contains("asks before using an agent-supplied wrapper prefix"),
                    "{help}"
                );
                assert!(
                    help.contains(
                        "Host changes and new sandboxes or containers always need your approval"
                    ),
                    "{help}"
                );
                assert!(
                    help.contains(
                        "resuming Codex (Farhelm) if a goal is active or Farhelm can't tell"
                    ),
                    "{help}"
                );
                assert!(help.contains("can't replace or delete their own session. Only agents inside a session's own sandbox or container can create, replace or delete sessions there"), "{help}");
                assert!(help.contains("sandbox or container can only manage sessions there and can't clone sessions or change templates"), "{help}");
            }
            for words in [
                "creating, starting, cloning, renaming, stopping, restarting, replacing and deleting sessions",
                "Both sessions must be on this host for cloning",
                "Run farhelm commands without asking",
            ] {
                assert!(local.contains(words), "{local}");
            }
            for words in [
                "Saving a template with a wrapper prefix always needs your approval",
                "Opening links has separate permissions",
            ] {
                assert!(broad.contains(words), "{broad}");
            }

            assert_eq!(
                local.contains("would cover these actions too"),
                !commands,
                "{local}"
            );
            assert_eq!(
                local.contains("still need your approval"),
                !commands,
                "{local}"
            );
            assert_eq!(
                local.contains("need your approval to manage sessions"),
                !own && !commands,
                "{local}"
            );
            if commands {
                assert!(local.contains("already lets agents on this host manage sessions on any host and change launch templates"), "{local}");
                assert!(
                    local.contains("This setting takes effect if you turn that switch off"),
                    "{local}"
                );
                assert!(
                    broad.contains("manage sessions on any host and create, edit or delete launch templates without asking"),
                    "{broad}"
                );
                assert!(
                    !broad.contains("need your approval to manage sessions"),
                    "{broad}"
                );
            } else if own {
                assert!(
                    local.contains("can manage sessions here without asking"),
                    "{local}"
                );
                assert!(
                    broad
                        .contains("“Manage sessions on this host without asking” lets agents here"),
                    "{broad}"
                );
                assert!(broad.contains("need your approval to manage sessions on other hosts or change launch templates"), "{broad}");
            } else {
                assert!(broad.contains("need your approval to manage sessions on any host or change launch templates"), "{broad}");
            }
        }
    }
}

/// Why this matters: an SSH alias has no length cap, and the dialog's header names the host, so a long name must give
/// way rather than take the height the settings scroll in, and the body must still show where the host is (the old
/// "host-settings-pinned-controls: unbounded destination"; R-E05H7: a shortened heading keeps the full destination in
/// the body). Specified: with `build-box` under an alias of about 140 characters at a long destination, in a 900
/// by 600 window, the dialog's own heading paints the name cut short with "…", the body keeps at least 200 pixels and
/// paints the destination whole, and both close controls lie wholly inside the window.
#[gpui::test]
fn a_long_name_leaves_the_settings_body_its_room(cx: &mut TestAppContext) {
    use crate::hosts::tests::aliased;
    let alias = "a build machine with a deliberately long alias ".repeat(3);
    let destination = "dev@a-very-long-host-name-that-goes-on-and-on-for-the-whole-test.invalid";
    let mut listed = reference_hosts();
    listed[1] = aliased(listed[1].clone(), alias.trim(), destination);
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&listed)]);
    cx.simulate_resize(size(px(900.), px(600.)));
    settle(cx);
    open_from_menu(&mut helm, cx, "host-menu-toggle-2");
    let dialog = node(&frame(cx), "host-settings")
        .expect("the dialog is drawn")
        .bounds;
    let body = crate::test_support::bounds(cx, "host-settings-body");
    // Only the dialog's own texts: the Hosts row under the veil paints the same name, cut short too.
    let texts: Vec<_> = frame(cx)
        .into_iter()
        .flat_map(|node| node.texts)
        .filter(|text| dialog.contains(&text.bounds.origin))
        .collect();
    let heading = texts
        .iter()
        .find(|text| text.bounds.bottom() <= body.top() && text.text.contains("a build machine"))
        .expect("the dialog's heading names the host");
    assert!(heading.text.ends_with('…'), "cut short: {:?}", heading.text);
    assert!(
        body.size.height >= px(200.),
        "the body keeps its room: {body:?}"
    );
    assert!(
        texts
            .iter()
            .any(|text| body.contains(&text.bounds.origin) && text.text.contains(destination)),
        "the body paints the destination whole"
    );
    for id in ["host-settings-close", "host-settings-footer-close"] {
        let shown = crate::test_support::bounds(cx, id);
        assert!(
            shown.top() >= px(0.) && shown.bottom() <= px(600.) && shown.right() <= px(900.),
            "{id} lies inside the window: {shown:?}"
        );
    }
}

// ---- Credentials -----------------------------------------------------------------------------------------------------

/// The route `build-box`'s credential choices save on.
const CREDENTIALS_ROUTE: &str = "/api/hosts/2/credentials";

/// A catalog entry as `GET /api/credentials` lists it: `name` of `kind`, used by nothing.
fn credential(name: &str, kind: &str) -> Value {
    json!({ "name": name, "kind": kind, "created_at": 1_794_647_100, "updated_at": 1_794_647_100,
            "revision": 1, "used_by": [] })
}

/// A catalog with a GitHub token and two endpoint tokens.
fn catalog() -> Value {
    json!([
        credential("ci-token", "github_token"),
        credential("work-endpoint", "endpoint_token"),
        credential("home-endpoint", "endpoint_token"),
    ])
}

/// The Hosts panel over the reference hosts in a [`TALL`] window, and `build-box`'s settings opened with [`catalog`] as
/// the credential catalog's answer, on the Credentials page.
fn open_build_box_with_catalog(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&reference_hosts())]);
    cx.simulate_resize(size(px(TALL.0), px(TALL.1)));
    settle(cx);
    open_with_catalog(&mut helm, cx, "host-menu-toggle-2", no_folder(), catalog());
    show(cx, Page::Credentials);
    (helm, cx)
}

/// The open dialog's Credentials section.
fn section(cx: &mut VisualTestContext) -> Entity<super::credentials::HostCredentialsSection> {
    let dialog = dialog(cx);
    cx.update(|_, cx| dialog.read(cx).credentials().cloned())
        .expect("the host offers Credentials")
}

/// The selection the section's drafts describe now.
fn drafted(cx: &mut VisualTestContext) -> HostCredentialsView {
    let section = section(cx);
    cx.update(|_, cx| section.read(cx).drafted_for_test())
}

/// `build-box`'s choices as the store holds them now, from the helm's last push; `None` when the store does not list
/// it or lists it without choices. A save's reply does not change this; only a push does.
fn stored_credentials(cx: &mut VisualTestContext) -> Option<HostCredentialsView> {
    cx.update(|_, cx| {
        let store = session::current_store(cx)?;
        let store = store.read(cx);
        store
            .collections()
            .get::<HostView>("2")?
            .credentials
            .clone()
    })
}

/// Choose the option drawn under `option` (`<picker>-option-<name>`, an empty name for None) in the credential picker
/// `id`: open its list and click the option.
fn choose(cx: &mut VisualTestContext, id: &'static str, option: &'static str) {
    click_shown(cx, id);
    click(cx, option);
}

/// Switch an agent's mode from None to API endpoint, the way a keyboard user does: click its None (`none`, the mode
/// choice's first option) and press Right.
fn choose_endpoint(cx: &mut VisualTestContext, none: &'static str) {
    click_shown(cx, none);
    keys(cx, "right");
}

/// Click into Claude Code's (`codex` false) or Codex's URL field, check that the click put focus there, and type
/// `text` over what it holds.
fn type_url(cx: &mut VisualTestContext, codex: bool, text: &str) {
    click_shown(
        cx,
        if codex {
            "host-credentials-codex-url"
        } else {
            "host-credentials-claude-url"
        },
    );
    let section = section(cx);
    let focused = cx.update(|window, cx| {
        section
            .read(cx)
            .url_input_for_test(codex)
            .focus_handle(cx)
            .is_focused(window)
    });
    assert!(focused, "the premise: the click put focus in the field");
    select_all_text(cx);
    cx.simulate_input(text);
    settle(cx);
}

/// The host snapshot in a save reply. The reconnect cases depend on the reference host still being connected.
fn build_box_with(credentials: HostCredentialsView, connected: bool) -> HostView {
    let mut view = reference_hosts().remove(1);
    view.credentials = Some(credentials);
    if connected {
        assert!(matches!(view.state, HostStateView::Connected { .. }));
    } else {
        view.state = HostStateView::Unreachable {
            cause: "transport-failure".into(),
            last_error: "socket closed".into(),
        };
    }
    view
}

/// Claude Code at `http://127.0.0.1:8080` with `work-endpoint`, and the GitHub token `ci-token`: the selection the
/// save tests make.
fn chosen() -> HostCredentialsView {
    HostCredentialsView {
        claude: Some(EndpointView {
            base_url: "http://127.0.0.1:8080".into(),
            token_credential: Some("work-endpoint".into()),
        }),
        codex: None,
        github_token_credential: Some("ci-token".into()),
    }
}

/// Make [`chosen`] in the open section: the GitHub token, then Claude Code's API endpoint with its URL and token.
fn make_chosen(cx: &mut VisualTestContext) {
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    choose_endpoint(cx, "host-credentials-claude-mode-None");
    type_url(cx, false, "http://127.0.0.1:8080");
    choose(
        cx,
        "host-credentials-claude-token",
        "host-credentials-claude-token-option-work-endpoint",
    );
    assert_eq!(drafted(cx), chosen(), "the premise: the choices are made");
}

/// Check the premise every click on the Credentials page's Save rests on: the button is the pinned footer's, below the
/// page's scrolling body, so it is in view however far the body scrolled.
fn assert_save_in_view(cx: &mut VisualTestContext) {
    let (body, save) = (
        bounds(cx, "host-settings-body"),
        bounds(cx, "host-credentials-save"),
    );
    assert!(
        save.top() >= body.bottom(),
        "the premise: Save is in the footer: {save:?} under {body:?}"
    );
}

/// Whether the Credentials page's Save takes focus and takes a press, from the frame drawn last; `None` when it is not
/// drawn, as with no change to save. An available Save does both; a busy one (R-7P3DR: the drafts match what the host
/// stores, or a save out) keeps focus and takes no press.
fn save_state(cx: &mut VisualTestContext) -> Option<(bool, bool)> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("host-credentials-save"))
        .map(|node| (node.flags.focusable, node.flags.click))
}

/// What [`save_state`] says of an available Save, and of a busy one.
const SAVE_READY: Option<(bool, bool)> = Some((true, true));
const SAVE_BUSY: Option<(bool, bool)> = Some((true, false));

/// Press the Credentials page's Save and return the one command it sent, which must be the host's credentials `PUT`:
/// its id and body.
fn save_credentials(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> (u64, Value) {
    assert_save_in_view(cx);
    click(cx, "host-credentials-save");
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "one command was sent: {sent:?}");
    assert_eq!(
        (sent[0].method, sent[0].path.as_str()),
        (Method::Put, CREDENTIALS_ROUTE)
    );
    (sent[0].id, sent[0].body.clone().unwrap_or_default())
}

/// Why this matters: R-G8CKR and R-MQYRV place an ordinary SSH host's Credentials after Permissions, so Checkouts stays
/// between Appearance and Permissions, and the footer must say that these choices, like the folder, wait for their
/// Save; the local host has no credentials of its own, so its dialog draws no such section and keeps the old note.
/// Specified: `build-box`'s sidebar lists Credentials below Permissions, its page draws a group named
/// "Credentials", and the footer notes that checkout folder, credential and tunnel changes wait for Save; the local host's
/// sidebar lists no Credentials, it reads no catalog (the open helper checks), and its note names the checkout folder
/// alone.
#[gpui::test]
fn credentials_follow_permissions_on_an_ssh_host_only(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    let nodes = frame(cx);
    let top = |page: Page| {
        let id = page_button(page);
        node(&nodes, id)
            .unwrap_or_else(|| panic!("{id} is drawn"))
            .bounds
            .top()
    };
    assert!(
        top(Page::Permissions) < top(Page::Credentials),
        "Credentials sits below Permissions"
    );
    assert_eq!(
        label(cx, "host-settings-credentials").as_deref(),
        Some("Credentials")
    );
    let text = painted(cx);
    assert!(
        text.contains(
            "Most changes save immediately. Click Save for the checkout folder, credentials and tunnels."
        ),
        "{text}"
    );
    keys(cx, "escape");

    open_from_menu(&mut helm, cx, "host-menu-toggle-1");
    assert!(!drawn(cx, page_button(Page::Credentials)));
    assert!(!drawn(cx, page_button(Page::Tunnels)));
    assert!(
        painted(cx)
            .contains("Most changes save immediately. Click Save to apply a new checkout folder."),
        "the local host keeps the non-credentials note"
    );
}

/// A successful save can still leave Claude Code using another server. Choosing an endpoint should show and read
/// out that risk before Save, including the different behavior in a terminal tab (R-8SJ0X).
#[gpui::test]
fn the_claude_endpoint_warns_about_conflicting_settings(cx: &mut TestAppContext) {
    let (_helm, cx) = open_build_box_with_catalog(cx);
    assert!(drafted(cx).claude.is_none());
    assert!(label(cx, "claude-endpoint-warning").is_none());
    choose_endpoint(cx, "host-credentials-claude-mode-None");
    assert!(drafted(cx).claude.is_some());
    let warning = label(cx, "claude-endpoint-warning").expect("spoken endpoint warning");
    assert!(warning.contains("Claude Code's own settings"));
    assert!(warning.contains("send your token to the wrong server"));
    assert!(warning.contains("In terminal tabs, shell startup files"));
    assert!(painted(cx).contains(&warning));
}

/// Why this matters: the Credentials page's Save sends the host's whole selection as one save on the host's key, like
/// every save in this dialog, and while it is out the dialog must not close as though it had finished (R-DBKX9,
/// R-KB711: the Close controls go through the same hook as Escape; R-0GZCQ). Specified: after choosing a GitHub token
/// and Claude Code's API endpoint with a URL and token, Save sends `PUT /api/hosts/2/credentials` with exactly those
/// names, Codex as `null`, and the registry's explicit `null` identity even though the connection reports an identity.
/// It runs as [`Work::Save`] on the host's key. Save stays focused and busy while it is out. Escape, the header's close
/// control and the footer's Close each leave the dialog open. Once the helm answers, Close closes it.
#[gpui::test]
fn save_credentials_sends_the_selection_and_holds_the_dialog_while_out(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    make_chosen(cx);
    let (id, body) = save_credentials(&mut helm, cx);
    assert_eq!(
        body,
        json!({
            "expected_identity": null,
            "claude": { "base_url": "http://127.0.0.1:8080", "token_credential": "work-endpoint" },
            "codex": null,
            "github_token_credential": "ci-token",
        })
    );
    assert_eq!(host_work(cx), Some(Work::Save));
    assert_eq!(focused_id(cx).as_deref(), Some("host-credentials-save"));
    assert_eq!(save_state(cx), SAVE_BUSY, "Save is busy while it is out");
    keys(cx, "escape");
    assert!(
        any_open(cx),
        "Escape keeps the dialog while the save is out"
    );
    for close in ["host-settings-close", "host-settings-footer-close"] {
        click(cx, close);
        assert!(
            any_open(cx),
            "{close} keeps the dialog while the save is out"
        );
    }

    push_build_box(&mut helm, |host| host.credentials = Some(chosen()), cx);
    helm.reply(
        id,
        200,
        Some(json!({ "host": build_box_with(chosen(), true), "delivery": "confirmed" })),
    );
    settle(cx);
    assert_eq!(host_work(cx), None);
    click(cx, "host-settings-footer-close");
    assert!(!any_open(cx), "Close closes once the save answered");
}

/// Adoption leaves the host entry in place. The user's choices survive its push, but Save must never assign them
/// to the replacement. Reopening settings lets the user make a fresh selection for that installation (R-KRECB).
#[gpui::test]
fn a_credential_draft_cannot_follow_a_host_to_a_new_installation(cx: &mut TestAppContext) {
    let mut listed = reference_hosts();
    listed[1].identity = Some("original".into());
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&listed)]);
    cx.simulate_resize(size(px(TALL.0), px(TALL.1)));
    settle(cx);
    open_with_catalog(&mut helm, cx, "host-menu-toggle-2", no_folder(), catalog());
    show(cx, Page::Credentials);
    make_chosen(cx);

    push_build_box(
        &mut helm,
        |host| host.identity = Some("replacement".into()),
        cx,
    );
    assert_eq!(drafted(cx), chosen(), "the touched choices stayed");
    assert_save_in_view(cx);
    click(cx, "host-credentials-save");
    assert_eq!(helm.commands(), [], "no choices sent for the replacement");
    assert_eq!(
        label(cx, "host-credentials-error").as_deref(),
        Some(
            "This host was replaced or reinstalled while settings were open. Reopen Host settings to configure \
             credentials for the current host."
        ),
        "the user can see what happened and how to choose for the new installation"
    );

    keys(cx, "escape");
    assert_eq!(label(cx, "prompt-confirm").as_deref(), Some("Discard"));
    click(cx, "prompt-confirm");
    open_with_catalog(&mut helm, cx, "host-menu-toggle-2", no_folder(), catalog());
    show(cx, Page::Credentials);
    assert_eq!(drafted(cx), HostCredentialsView::default());
    make_chosen(cx);
    let (_, body) = save_credentials(&mut helm, cx);
    assert_eq!(body["expected_identity"], "replacement");
}

/// The helm can learn the host identity while refusing a save for an unrelated reason. Keep both the refusal
/// and the remedy for the stale draft. Correcting the rejected choice alone would still leave Save unavailable.
/// Before and after the refusal, the alert says that the host connected for the first time. Saying that it was replaced
/// would be a false alarm about a host that merely came online, and the first contact can itself be why the helm
/// refused, in words that call it a changed identity.
#[gpui::test]
fn a_save_refusal_keeps_the_instruction_to_reopen_after_first_contact(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    make_chosen(cx);
    let (id, body) = save_credentials(&mut helm, cx);
    assert_eq!(body.get("expected_identity"), Some(&Value::Null));
    push_build_box(&mut helm, |host| host.identity = Some("first".into()), cx);
    assert_eq!(host_work(cx), Some(Work::Save));
    assert_eq!(
        label(cx, "host-credentials-error").as_deref(),
        Some(
            "This host connected for the first time while settings were open. Reopen Host settings to configure \
             its credentials."
        )
    );

    helm.reply(id, 409, Some(json!("the credential ci-token is in use")));
    settle(cx);
    assert_eq!(host_work(cx), None);
    let message = label(cx, "host-credentials-error").expect("the refusal");
    assert!(
        message.contains("the credential ci-token is in use"),
        "{message}"
    );
    assert!(
        message.ends_with(
            "This host connected for the first time while settings were open. Reopen Host settings to configure \
             its credentials."
        ),
        "{message}"
    );
    assert_eq!(drafted(cx), chosen());
    assert_save_in_view(cx);
    click(cx, "host-credentials-save");
    assert_eq!(helm.commands(), [], "the stale draft still cannot be sent");
}

/// First contact during a save leaves Save busy on both sides of a refusal, so Discard's return is all that changes in
/// the footer. A press that lands where it is about to appear, before that frame reaches the screen, was not aimed at
/// it, and acting on it would throw away the user's choices (R-2JC9M).
///
/// Specified: `build-box` reports its first ID while a credentials save is out, and the save is then refused. A click at
/// the new Discard before its frame is shown keeps every choice. The same click once it is shown puts the choices back
/// as stored.
#[gpui::test]
fn credentials_discard_waits_for_presentation_after_an_identity_refusal(cx: &mut TestAppContext) {
    use crate::test_support::{center, click_before_redraw, show_next_frame};
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    make_chosen(cx);
    let (id, _) = save_credentials(&mut helm, cx);
    push_build_box(
        &mut helm,
        |host| host.identity = Some("first-contact".into()),
        cx,
    );
    show_next_frame(cx);
    assert!(
        !drawn(cx, "host-credentials-discard"),
        "the premise: no Discard while the save is out"
    );
    assert_eq!(save_state(cx), SAVE_BUSY, "the premise: Save is busy too");
    helm.reply(id, 409, Some(json!("installation changed")));
    settle(cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        save_state(cx),
        SAVE_BUSY,
        "the premise: the refusal leaves Save busy, so only Discard changes"
    );
    let at = center(cx, "host-credentials-discard");
    cx.update(|window, cx| click_before_redraw(at, window, cx));
    settle(cx);
    assert_eq!(drafted(cx), chosen(), "the press came too early to count");
    show_next_frame(cx);
    assert_eq!(center(cx, "host-credentials-discard"), at);
    click(cx, "host-credentials-discard");
    assert_eq!(drafted(cx), HostCredentialsView::default());
    assert!(!drawn(cx, "host-credentials-discard"));
}

/// The token picker must expose both the limits of SSH forwarding and the warning that removing
/// a token leaves it available to running programs. Plain text alone can leave both out of the accessibility tree.
#[gpui::test]
fn github_help_exposes_the_forwarding_and_token_warnings(cx: &mut TestAppContext) {
    let (_helm, cx) = open_build_box_with_catalog(cx);
    let help = label(cx, "host-credentials-github-help").expect("GitHub token guidance");
    for phrase in [
        "disables SSH agent forwarding",
        "SSH key on this host",
        "GitHub token",
        "Running programs keep the old token",
    ] {
        assert!(help.contains(phrase), "{help}");
    }
}

/// The footer can't retract a promise the page still makes. Check the rendered introduction while the form is
/// editable and again after first contact or replacement freezes it.
fn assert_offline_advice(cx: &mut VisualTestContext, expected: bool) {
    let intro = label(cx, "host-credentials-intro").expect("the introduction stays on the page");
    assert_eq!(
        intro.contains("If this host is offline, Farhelm sends the saved credentials the next time it connects."),
        expected,
        "{intro}"
    );
}

/// The save committed with no identity on record. First contact then records one, and the channel flushes that
/// change before the reply. Even a stale form must report the result of this save (R-97RYH), and it must call the first
/// contact what it is, not a replacement.
fn save_report_after_first_contact(
    cx: &mut TestAppContext,
    connected: bool,
    delivery: HostCredentialDelivery,
) -> String {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    assert_offline_advice(cx, true);
    make_chosen(cx);
    let (id, body) = save_credentials(&mut helm, cx);
    assert_eq!(body.get("expected_identity"), Some(&Value::Null));
    let mut host = build_box_with(chosen(), connected);
    host.identity = Some("first".into());
    if connected {
        host.state = crate::hosts::tests::connected_with("0.0.0-unreleased", "first", 1);
    }
    push_build_box(&mut helm, |view| *view = host.clone(), cx);
    assert_eq!(host_work(cx), Some(Work::Save));
    assert_eq!(stored_credentials(cx), Some(chosen()));
    helm.reply(id, 200, Some(json!({ "host": host, "delivery": delivery })));
    settle(cx);
    assert_eq!(host_work(cx), None);
    assert_offline_advice(cx, false);
    assert_eq!(
        label(cx, "host-credentials-error").as_deref(),
        Some(
            "This host connected for the first time while settings were open. Reopen Host settings to review the \
             current credentials."
        )
    );
    let line = if matches!(delivery, HostCredentialDelivery::Failed(_)) {
        "host-credentials-undelivered"
    } else {
        "host-credentials-saved"
    };
    label(cx, line).expect("the save result alongside the instruction to reopen")
}

/// Delivery was confirmed for the save, to the only installation this host has ever had, so the confirmation must not
/// speak of a host that changed.
#[gpui::test]
fn first_contact_before_a_save_reply_keeps_the_confirmation(cx: &mut TestAppContext) {
    assert_eq!(
        save_report_after_first_contact(cx, true, HostCredentialDelivery::Confirmed),
        "Credentials saved and delivered."
    );
}

/// A replacement can reach the dialog before the result of a save for the original installation. Keep the
/// instruction to review the new installation visible alongside the result for the old one.
fn save_report_after_replacement(
    cx: &mut TestAppContext,
    delivery: HostCredentialDelivery,
) -> String {
    let mut listed = reference_hosts();
    listed[1].identity = Some("original".into());
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&listed)]);
    cx.simulate_resize(size(px(TALL.0), px(TALL.1)));
    settle(cx);
    open_with_catalog(&mut helm, cx, "host-menu-toggle-2", no_folder(), catalog());
    show(cx, Page::Credentials);
    assert_offline_advice(cx, true);
    make_chosen(cx);
    let (id, body) = save_credentials(&mut helm, cx);
    assert_eq!(body["expected_identity"], "original");
    let mut host = build_box_with(HostCredentialsView::default(), true);
    host.identity = Some("replacement".into());
    push_build_box(&mut helm, |view| *view = host.clone(), cx);
    helm.reply(id, 200, Some(json!({ "host": host, "delivery": delivery })));
    settle(cx);
    assert_offline_advice(cx, false);
    assert_eq!(
        label(cx, "host-credentials-error").as_deref(),
        Some(
            "This host was replaced or reinstalled while settings were open. Reopen Host settings to review the \
             current credentials."
        )
    );
    label(cx, "host-credentials-saved")
        .expect("the save result alongside the instruction to reopen")
}

/// The user must be able to tell which installation received the credentials when a replacement beats the reply.
#[gpui::test]
fn a_replacement_before_a_save_reply_keeps_the_confirmation_apart(cx: &mut TestAppContext) {
    assert_eq!(
        save_report_after_replacement(cx, HostCredentialDelivery::Confirmed),
        "Saved and delivered before the host changed."
    );
}

/// A replacement resets the old choices. Saying the next connection will deliver them would be misleading.
#[gpui::test]
fn a_replacement_before_an_offline_save_reply_keeps_the_confirmation_apart(
    cx: &mut TestAppContext,
) {
    assert_eq!(
        save_report_after_replacement(cx, HostCredentialDelivery::Offline),
        "Credentials saved. The host was offline, so this save sent nothing."
    );
}

/// The first connection may already have happened. Report what the offline save sent without predicting delivery.
#[gpui::test]
fn first_contact_before_an_offline_save_reply_keeps_the_confirmation(cx: &mut TestAppContext) {
    assert_eq!(
        save_report_after_first_contact(cx, false, HostCredentialDelivery::Offline),
        "Credentials saved. The host was offline, so this save sent nothing."
    );
}

/// Losing the connection after delivery started doesn't make this an offline save, even on first contact.
#[gpui::test]
fn first_contact_before_a_save_reply_keeps_unconfirmed_delivery_explicit(cx: &mut TestAppContext) {
    assert_eq!(
        save_report_after_first_contact(cx, false, HostCredentialDelivery::Unconfirmed),
        "Credentials saved, but delivery to the host couldn't be confirmed."
    );
}

/// Even after an identity change, the user needs the reason the helm couldn't confirm delivery of the saved choices.
#[gpui::test]
fn first_contact_before_a_save_reply_keeps_the_delivery_warning(cx: &mut TestAppContext) {
    assert_eq!(
        save_report_after_first_contact(
            cx,
            true,
            HostCredentialDelivery::Failed("the supervisor\u{202e} refused".into()),
        ),
        "Credentials saved, but delivery couldn't be confirmed (the supervisor<U+202E> refused)."
    );
}

/// Even without a change of installation, a push can change the full replacement Save would send. A click before
/// the new selection reaches the screen must do nothing. The same click after presentation saves both choices.
#[gpui::test]
fn save_credentials_waits_for_a_pushed_choice_to_be_shown(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose_endpoint(cx, "host-credentials-claude-mode-None");
    type_url(cx, false, "http://127.0.0.1:8080");
    crate::test_support::show_next_frame(cx);
    assert_eq!(drafted(cx).github_token_credential, None);
    assert_save_in_view(cx);
    let at = crate::test_support::center(cx, "host-credentials-save");

    // The fake helm's push settles and redraws the button, but the test has no automatic presentation loop.
    push_build_box(
        &mut helm,
        |host| {
            host.credentials = Some(HostCredentialsView {
                github_token_credential: Some("ci-token".into()),
                ..Default::default()
            });
        },
        cx,
    );
    assert_eq!(
        drafted(cx).github_token_credential.as_deref(),
        Some("ci-token")
    );
    assert_eq!(crate::test_support::center(cx, "host-credentials-save"), at);
    cx.update(|window, cx| crate::test_support::click_before_redraw(at, window, cx));
    settle(cx);
    assert_eq!(helm.commands(), [], "the unshown choice cannot be saved");

    let (_, body) = save_credentials(&mut helm, cx);
    assert_eq!(body["github_token_credential"], "ci-token");
    assert_eq!(body["claude"]["base_url"], "http://127.0.0.1:8080");
}

/// A save can time out before the host reports a different failure. Keep both
/// reasons readable, but don't repeat an identical one or advise reconnecting
/// a replacement host on the strength of the old installation's save.
#[gpui::test]
fn credential_warnings_follow_the_host_and_keep_the_save_result(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    let live = "host-credentials-warning";
    let result = "host-credentials-undelivered";
    let reason = "vault\u{202e} refused";
    let mut host = build_box_with(HostCredentialsView::default(), true);
    host.credential_warning = Some(reason.into());
    push_build_box(&mut helm, |view| *view = host.clone(), cx);
    let warning = node(&frame(cx), live).expect("standing warning before any save");
    assert_eq!(warning.role, Some(gpui::Role::Status));
    let words = label(cx, live).unwrap();
    assert!(words.starts_with("Credentials not delivered: vault<U+202E> refused"));
    assert!(words.contains("\nChoose Retry"));
    make_chosen(cx);
    let (id, _) = save_credentials(&mut helm, cx);
    host.credentials = Some(chosen());
    push_build_box(&mut helm, |view| *view = host.clone(), cx);
    assert_eq!(host_work(cx), Some(Work::Save));
    assert!(node(&frame(cx), live).is_none());
    let delivery = HostCredentialDelivery::Failed(reason.into());
    helm.reply(id, 200, Some(json!({ "host": host, "delivery": delivery })));
    settle(cx);
    assert!(label(cx, result).unwrap().contains("choose Retry"));
    assert!(node(&frame(cx), live).is_none());

    // Editing a URL hides the footer but preserves its result for Discard.
    type_url(cx, false, "http://127.0.0.1:8081");
    assert!(node(&frame(cx), result).is_none());
    assert!(label(cx, live).unwrap().contains("vault<U+202E> refused"));
    click(cx, "host-credentials-discard");
    assert!(node(&frame(cx), live).is_none());
    assert!(label(cx, result).unwrap().contains("vault<U+202E> refused"));

    host.credential_warning = Some("another failure".into());
    push_build_box(&mut helm, |view| *view = host.clone(), cx);
    assert!(label(cx, live).unwrap().contains("another failure"));
    assert!(label(cx, result).unwrap().contains("vault<U+202E> refused"));
    host.state = build_box_with(chosen(), false).state;
    push_build_box(&mut helm, |view| *view = host.clone(), cx);
    for id in [live, result] {
        assert!(!label(cx, id).unwrap().contains("Retry"));
    }
    host.state = crate::hosts::tests::connected_with("0.0.0-unreleased", "first", 1);
    host.identity = Some("first".into());
    push_build_box(&mut helm, |view| *view = host, cx);
    assert!(node(&frame(cx), live).is_none());
    assert!(!label(cx, result).unwrap().contains("Retry"));
}

/// A host may disconnect or reconnect between the delivery and the reply. Only confirmation for this save
/// warrants "sent" (R-KRECB). Only a save made offline can promise delivery on connection. A connected host
/// with or without a warning can't confirm an interrupted delivery.
/// Keep a failed attempt's escaped reason beside the successful save, and a refused save's drafts for correction.
#[gpui::test]
fn a_done_save_says_whether_the_host_received_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    for (connected, warning, delivery, line, words) in [
        (
            true,
            None,
            HostCredentialDelivery::Confirmed,
            "host-credentials-saved",
            "Credentials saved and sent to this host",
        ),
        (
            false,
            None,
            HostCredentialDelivery::Confirmed,
            "host-credentials-saved",
            "Credentials saved and sent to this host",
        ),
        (
            false,
            None,
            HostCredentialDelivery::Offline,
            "host-credentials-saved",
            "Credentials saved. Farhelm will send them when this host connects.",
        ),
        (
            true,
            Some("the reconnect failed to deliver credentials"),
            HostCredentialDelivery::Unconfirmed,
            "host-credentials-saved",
            "Credentials saved, but delivery to the host couldn't be confirmed.",
        ),
        (
            false,
            None,
            HostCredentialDelivery::Unconfirmed,
            "host-credentials-saved",
            "Credentials saved, but delivery to the host couldn't be confirmed.",
        ),
        (
            true,
            None,
            HostCredentialDelivery::Unconfirmed,
            "host-credentials-saved",
            "Credentials saved, but delivery to the host couldn't be confirmed.",
        ),
        (
            true,
            None,
            HostCredentialDelivery::Failed("the supervisor\u{202e} refused".into()),
            "host-credentials-undelivered",
            "Credentials saved, but delivery couldn't be confirmed (the supervisor<U+202E> refused).\nIf Hosts in the main window shows “Credentials not delivered”, choose Retry from this host's menu to reconnect and try sending the credentials again.",
        ),
    ] {
        // Each pass starts from nothing chosen, so its choices differ from what is stored and Save has work to do.
        push_build_box(
            &mut helm,
            |host| host.credentials = Some(HostCredentialsView::default()),
            cx,
        );
        make_chosen(cx);
        let (id, _) = save_credentials(&mut helm, cx);
        let mut host = build_box_with(chosen(), connected);
        host.credential_warning = warning.map(str::to_owned);
        push_build_box(&mut helm, |view| *view = host.clone(), cx);
        helm.reply(id, 200, Some(json!({ "host": host, "delivery": delivery })));
        settle(cx);
        assert_eq!(label(cx, line).as_deref(), Some(words), "{words}");
        assert_eq!(drafted(cx), chosen(), "the saved choices stay shown");
    }

    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-",
    );
    let (id, _) = save_credentials(&mut helm, cx);
    helm.reply(id, 409, Some(json!("the credential ci-token is in use")));
    settle(cx);
    assert_eq!(
        label(cx, "host-credentials-error").as_deref(),
        Some("the credential ci-token is in use")
    );
    assert_eq!(
        drafted(cx).github_token_credential,
        None,
        "the refused choice is kept for correction"
    );
}

/// A successful reply missing its delivery result can still carry a connected host. Recover the choices from
/// the push, but never infer delivery from either host snapshot (R-KRECB).
#[gpui::test]
fn an_unreadable_save_reply_confirms_only_the_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    make_chosen(cx);
    let (id, _) = save_credentials(&mut helm, cx);
    push_build_box(&mut helm, |host| host.credentials = Some(chosen()), cx);
    assert_eq!(stored_credentials(cx), Some(chosen()));
    let host = build_box_with(HostCredentialsView::default(), true);
    helm.reply(id, 200, Some(json!({ "host": host })));
    settle(cx);
    assert_eq!(
        label(cx, "host-credentials-saved").as_deref(),
        Some("Credentials saved, but delivery to the host couldn't be confirmed.")
    );
    assert_eq!(drafted(cx), chosen());
}

/// Why this matters: R-67WK1 and R-RBT5F: a push never overwrites what the user chose, while choices they did not touch
/// follow the helm (another client's save, an adoption that reset the host), and R-R7KJH keeps an agent's
/// endpoint draft across a switch to None and back. Specified: with the GitHub token chosen, a push setting a different
/// GitHub token and a Codex endpoint leaves the chosen token and takes the Codex endpoint; switching Codex to None and
/// back shows its URL again; an API endpoint without a base URL is refused here with "Claude Code API endpoint needs a
/// base URL" and sends nothing.
#[gpui::test]
fn untouched_choices_follow_pushes_and_touched_ones_stay(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    let codex = EndpointView {
        base_url: "http://gateway.invalid:8081".into(),
        token_credential: Some("home-endpoint".into()),
    };
    let pushed = HostCredentialsView {
        claude: None,
        codex: Some(codex.clone()),
        github_token_credential: Some("another-token".into()),
    };
    push_build_box(&mut helm, move |host| host.credentials = Some(pushed), cx);
    let shown = drafted(cx);
    assert_eq!(
        shown.github_token_credential.as_deref(),
        Some("ci-token"),
        "the touched choice stays"
    );
    assert_eq!(
        shown.codex,
        Some(codex.clone()),
        "the untouched ones follow"
    );

    click_shown(cx, "host-credentials-codex-mode-API endpoint");
    keys(cx, "left");
    assert_eq!(drafted(cx).codex, None, "None selected");
    keys(cx, "right");
    assert_eq!(
        drafted(cx).codex,
        Some(codex),
        "the endpoint draft was kept"
    );

    choose_endpoint(cx, "host-credentials-claude-mode-None");
    assert_save_in_view(cx);
    click(cx, "host-credentials-save");
    assert_eq!(helm.commands(), [], "nothing was sent");
    assert_eq!(
        label(cx, "host-credentials-error").as_deref(),
        Some("Claude Code API endpoint needs a base URL")
    );
}

/// Why this matters: R-67WK1 and R-VJ0D4 hold pushes back from the drafts only while a save is out. A refused save
/// must then let the choices the user did not touch catch up with what the helm pushed meanwhile, or they keep showing
/// the old value, and the next Save sends it back over the newer choice. The refusal's reason must survive that
/// catch-up and later pushes the user had no part in (R-0GZCQ), and go once the host holds the drafted choices, which
/// leaves nothing to save. Specified: with only the GitHub token chosen, Save sends; a push setting a Codex endpoint
/// while the save is out reaches the store and leaves the drafts as sent; once the helm refuses the save, the Codex
/// endpoint is drafted and shown in its URL field, the chosen GitHub token stays, and the refusal shows; a push that
/// moves the untouched Claude Code choice keeps the refusal; a push storing exactly the drafted choices takes it away
/// and leaves Save busy.
#[gpui::test]
fn a_refused_save_lets_untouched_choices_catch_up(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    let (id, _) = save_credentials(&mut helm, cx);
    let codex = EndpointView {
        base_url: "http://gateway.invalid:8081".into(),
        token_credential: Some("home-endpoint".into()),
    };
    let pushed = HostCredentialsView {
        codex: Some(codex.clone()),
        ..Default::default()
    };
    let stored = pushed.clone();
    push_build_box(&mut helm, move |host| host.credentials = Some(stored), cx);
    assert_eq!(
        stored_credentials(cx),
        Some(pushed),
        "the premise: the store holds the pushed Codex endpoint"
    );
    assert_eq!(
        drafted(cx).codex,
        None,
        "the premise: while the save is out the drafts stay the ones sent"
    );

    helm.reply(id, 409, Some(json!("the credential ci-token is in use")));
    settle(cx);
    let shown = drafted(cx);
    assert_eq!(
        shown.codex,
        Some(codex.clone()),
        "the untouched choice caught up"
    );
    let section = section(cx);
    assert_eq!(
        cx.update(|_, cx| section
            .read(cx)
            .url_input_for_test(true)
            .text(cx)
            .to_string()),
        "http://gateway.invalid:8081",
        "its URL field shows it"
    );
    assert_eq!(
        shown.github_token_credential.as_deref(),
        Some("ci-token"),
        "the touched choice stays for correction"
    );
    let refusal_shows = |cx: &mut VisualTestContext| {
        label(cx, "host-credentials-error")
            .is_some_and(|words| words.contains("the credential ci-token is in use"))
    };
    assert!(refusal_shows(cx), "the refusal shows");

    let claude = EndpointView {
        base_url: "http://claude.invalid:8082".into(),
        token_credential: None,
    };
    let moved = HostCredentialsView {
        claude: Some(claude.clone()),
        codex: Some(codex),
        ..Default::default()
    };
    push_build_box(&mut helm, move |host| host.credentials = Some(moved), cx);
    assert_eq!(
        drafted(cx).claude,
        Some(claude),
        "the premise: the untouched Claude Code choice followed the push"
    );
    assert!(
        refusal_shows(cx),
        "a push the user had no part in keeps the refusal"
    );

    let held = drafted(cx);
    push_build_box(&mut helm, move |host| host.credentials = Some(held), cx);
    assert_eq!(
        save_state(cx),
        None,
        "the premise: the host holds the drafted choices, so the footer offers no Save"
    );
    assert!(
        !drawn(cx, "host-credentials-error"),
        "nothing is left to save, so the refusal went"
    );
}

/// Why this matters: the footer offers the Credentials page's Save only while there is something to save, which it
/// judges from the stored choices as much as from the drafts. A push that only changes what is stored, to exactly the
/// choices the user already made (another client saved the same), moves no draft; unless the section asks to be
/// redrawn for it, Save stays drawn as ready until something else redraws the window, and a press on it then does
/// nothing. In this fixture the window redraws anyway for the dialog's other parts, so the frame alone cannot show the
/// missed redraw: the test counts the section's own notifications as well. Specified: with the choices made, Save is
/// ready; once a push stores exactly those choices, the drafts are unchanged, the section has notified its observers,
/// and the footer no longer draws Save.
#[gpui::test]
fn a_push_storing_the_drafted_choices_takes_save_away(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    make_chosen(cx);
    assert_eq!(
        save_state(cx),
        SAVE_READY,
        "the premise: the choices differ from the stored ones"
    );
    let section = section(cx);
    let notified = Rc::new(Cell::new(0));
    let counted = notified.clone();
    let _observing =
        cx.update(|_, cx| cx.observe(&section, move |_, _| counted.set(counted.get() + 1)));
    push_build_box(&mut helm, |host| host.credentials = Some(chosen()), cx);
    assert_eq!(
        drafted(cx),
        chosen(),
        "the premise: the touched drafts stay"
    );
    assert!(notified.get() > 0, "the section asked to be redrawn");
    assert_eq!(save_state(cx), None);
}

/// Why this matters: only the token pickers need the credential catalog. Switching an agent to None or editing its base
/// URL needs none, and the helm checks every name a saved selection keeps (R-3W8WF), as it does for the recipe editor,
/// whose Save does not wait for the catalog either. Save used to wait for it, so after a failed catalog read the user
/// could change these choices but never save them, and a close asked to discard them. Specified: with Claude Code's API
/// endpoint and the GitHub token stored and the catalog read failed, choosing None for Claude Code and pressing Save
/// sends the selection with Claude Code `null` and the GitHub token kept.
#[gpui::test]
fn save_credentials_does_not_wait_for_the_catalog(cx: &mut TestAppContext) {
    let mut listed = reference_hosts();
    listed[1].credentials = Some(chosen());
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&listed)]);
    cx.simulate_resize(size(px(TALL.0), px(TALL.1)));
    settle(cx);
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-settings");
    let sent = helm.commands();
    assert_eq!(
        sent.iter()
            .map(|command| (command.method, command.path.as_str()))
            .collect::<Vec<_>>(),
        [
            (Method::Get, "/api/hosts/2/checkout-root"),
            (Method::Get, "/api/credentials"),
        ],
        "the opening's reads"
    );
    helm.reply(sent[0].id, 200, Some(no_folder()));
    helm.reply(sent[1].id, 500, Some(json!("the catalog is unavailable")));
    settle(cx);
    show(cx, Page::Credentials);
    assert!(
        drawn(cx, "host-credentials-load-error"),
        "the premise: the catalog read failed"
    );
    assert_eq!(
        drafted(cx),
        chosen(),
        "the premise: the stored choices show"
    );

    click_shown(cx, "host-credentials-claude-mode-API endpoint");
    keys(cx, "left");
    assert_eq!(drafted(cx).claude, None, "the premise: None is chosen");
    let (_, body) = save_credentials(&mut helm, cx);
    assert_eq!(body["claude"], Value::Null);
    assert_eq!(body["github_token_credential"], "ci-token");
}

/// Why this matters: R-0GZCQ puts a refused save's reason under the button, but a reason left standing after the user
/// changed what it was about says something false; with the choices put back as stored it stood beside a busy Save for
/// good. A press has one outcome, so the form's own refusal and a busy key's line must not both stand. Specified: after
/// the helm refuses a save, a press while another save holds the host's key sends nothing and shows only the busy line;
/// an API endpoint without a base URL is then refused here with only "Claude Code API endpoint needs a base URL"; and
/// switching Claude Code back to None takes that reason away.
#[gpui::test]
fn a_reason_for_not_saving_lasts_only_while_it_applies(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    let (id, _) = save_credentials(&mut helm, cx);
    helm.reply(id, 409, Some(json!("the credential ci-token is in use")));
    settle(cx);
    assert!(
        label(cx, "host-credentials-error")
            .is_some_and(|words| words.contains("the credential ci-token is in use")),
        "the premise: the refusal shows"
    );

    show(cx, Page::Permissions);
    click(cx, "host-yolo-without-asking");
    let (yolo, _, _) = one_command(&mut helm);
    assert_eq!(host_work(cx), Some(Work::Save), "the premise: in flight");
    show(cx, Page::Credentials);
    assert_save_in_view(cx);
    click(cx, "host-credentials-save");
    assert!(helm.commands().is_empty(), "the key held the save back");
    assert_eq!(
        label(cx, "host-credentials-save-busy").as_deref(),
        Some(Refused::WORDS)
    );
    assert!(
        !drawn(cx, "host-credentials-error"),
        "the busy line is the press's only outcome"
    );

    choose_endpoint(cx, "host-credentials-claude-mode-None");
    assert_save_in_view(cx);
    click(cx, "host-credentials-save");
    assert!(helm.commands().is_empty(), "the form refused it");
    assert_eq!(
        label(cx, "host-credentials-error").as_deref(),
        Some("Claude Code API endpoint needs a base URL")
    );
    assert!(
        !drawn(cx, "host-credentials-save-busy"),
        "the form's refusal is the press's only outcome"
    );

    click_shown(cx, "host-credentials-claude-mode-API endpoint");
    keys(cx, "left");
    assert_eq!(drafted(cx).claude, None, "the premise: None is chosen");
    assert!(
        !drawn(cx, "host-credentials-error"),
        "the reason went with the choice it was about"
    );

    push_build_box(&mut helm, |host| host.yolo_without_asking = true, cx);
    helm.reply(yolo, 200, None);
    settle(cx);
}

/// Why this matters: R-DBKX9 has an editor leaving an unsaved draft stay and ask first, and R-KB711 sends both close
/// controls through the same hook as Escape. Credential choices wait for their own Save, so a close that dropped them
/// silently would lose what the user chose while the footer told them it still needed saving. The question must only
/// come up for real unsaved changes, or every close would nag. Specified: with the GitHub token changed and not saved,
/// Escape, the header's close control and the footer's Close each leave the dialog open under the question "Discard
/// unsaved changes in Credentials?", focus on Keep editing, sending nothing; Keep editing closes the question and keeps
/// the dialog and the changed choice; Discard closes the dialog, sending nothing. Reopened, untouched choices close on
/// Escape at once; a choice changed and put back as stored closes without asking; a saved choice closes without asking
/// as soon as the save's reply is in, before the helm's push brings the saved choices to the store.
#[gpui::test]
fn unsaved_credential_choices_ask_before_a_close_discards_them(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    assert_eq!(
        drafted(cx).github_token_credential.as_deref(),
        Some("ci-token"),
        "the premise: the choice differs from the stored None"
    );
    for close in [
        "escape",
        "host-settings-close",
        "host-settings-footer-close",
    ] {
        if close == "escape" {
            keys(cx, "escape");
        } else {
            click(cx, close);
        }
        assert_eq!(
            label(cx, "prompt").as_deref(),
            Some("Discard unsaved changes in Credentials?"),
            "{close} asked"
        );
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("prompt-cancel"),
            "{close}: focus starts on Keep editing"
        );
        assert_eq!(label(cx, "prompt-cancel").as_deref(), Some("Keep editing"));
        click(cx, "prompt-cancel");
        assert!(
            !drawn(cx, "prompt"),
            "{close}: Keep editing closed the question"
        );
        assert!(drawn(cx, "host-settings"), "{close}: the dialog stayed");
        assert_eq!(
            drafted(cx).github_token_credential.as_deref(),
            Some("ci-token"),
            "{close}: the changed choice stayed"
        );
    }
    assert!(helm.commands().is_empty(), "asking sent nothing");

    click(cx, "host-settings-footer-close");
    assert_eq!(label(cx, "prompt-confirm").as_deref(), Some("Discard"));
    click(cx, "prompt-confirm");
    assert!(!any_open(cx), "Discard closed the dialog");
    assert!(helm.commands().is_empty(), "Discard sent nothing");

    open_with_catalog(&mut helm, cx, "host-menu-toggle-2", no_folder(), catalog());
    show(cx, Page::Credentials);
    assert_eq!(
        drafted(cx).github_token_credential,
        None,
        "the premise: the discarded choice is gone"
    );
    keys(cx, "escape");
    assert!(!any_open(cx), "untouched choices close at once");

    open_with_catalog(&mut helm, cx, "host-menu-toggle-2", no_folder(), catalog());
    show(cx, Page::Credentials);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-",
    );
    assert_eq!(
        drafted(cx).github_token_credential,
        None,
        "the premise: the touched choice is back at the stored None"
    );
    keys(cx, "escape");
    assert!(!any_open(cx), "a choice put back as stored closes at once");

    // The save's reply comes before the helm's push of the saved host, so the store still holds the old choices when
    // Close is pressed: only the reply's reload marking every draft untouched lets the dialog close without asking.
    open_with_catalog(&mut helm, cx, "host-menu-toggle-2", no_folder(), catalog());
    show(cx, Page::Credentials);
    make_chosen(cx);
    let (id, _) = save_credentials(&mut helm, cx);
    helm.reply(
        id,
        200,
        Some(json!({ "host": build_box_with(chosen(), true), "delivery": "confirmed" })),
    );
    settle(cx);
    assert_eq!(drafted(cx), chosen(), "the premise: the choices are saved");
    assert_eq!(
        stored_credentials(cx),
        Some(HostCredentialsView::default()),
        "the premise: no push has brought the saved choices to the store yet"
    );
    click(cx, "host-settings-footer-close");
    assert!(!any_open(cx), "saved choices close at once");
}

/// Why this matters: the dismissal hook's order (R-DBKX9) puts an open field's Escape before the question about unsaved
/// credential choices, so Escape in a field stays the field's Cancel, as it was before Credentials existed, while a
/// close control, which has always passed an open field, must still stop at the unsaved choices. The question is the
/// topmost layer, so Escape closes it (R-X7RG1) as its Cancel, which here is Keep editing: an Escape aimed at the
/// question must not discard what the user chose. Specified: with the GitHub token changed and not saved and the
/// destination's field open on Connection, Escape closes the field without asking, leaving the dialog and the changed
/// choice; with the field open again, the header's close control and the footer's Close each ask "Discard unsaved
/// changes in Credentials?" (the untouched field holds nothing to name) and leave the field open; Escape on the
/// question closes it and keeps the dialog, the open field and the changed choice; nothing is sent.
#[gpui::test]
fn an_open_field_takes_escape_before_unsaved_choices_ask(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    assert_eq!(
        drafted(cx).github_token_credential.as_deref(),
        Some("ci-token"),
        "the premise: the choice differs from the stored None"
    );
    show(cx, Page::Connection);
    click(cx, "host-settings-edit-destination");
    assert_eq!(
        editing(cx),
        Some(Field::Destination),
        "the premise: the field is open"
    );

    keys(cx, "escape");
    assert!(!drawn(cx, "prompt"), "Escape in the field did not ask");
    assert!(any_open(cx), "Escape left the dialog open");
    assert_eq!(editing(cx), None, "Escape closed the field");
    assert_eq!(
        drafted(cx).github_token_credential.as_deref(),
        Some("ci-token"),
        "the changed choice stayed"
    );

    for close in ["host-settings-close", "host-settings-footer-close"] {
        click(cx, "host-settings-edit-destination");
        assert_eq!(
            editing(cx),
            Some(Field::Destination),
            "{close}: the premise: the field is open"
        );
        click(cx, close);
        assert_eq!(
            label(cx, "prompt").as_deref(),
            Some("Discard unsaved changes in Credentials?"),
            "{close} asked past the open field"
        );
        assert_eq!(
            editing(cx),
            Some(Field::Destination),
            "{close}: asking left the field open"
        );
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("prompt-cancel"),
            "{close}: the premise: focus is in the question"
        );

        keys(cx, "escape");
        assert!(!drawn(cx, "prompt"), "{close}: Escape closed the question");
        assert!(drawn(cx, "host-settings"), "{close}: the dialog stayed");
        assert_eq!(
            editing(cx),
            Some(Field::Destination),
            "{close}: the field stayed open"
        );
        assert_eq!(
            drafted(cx).github_token_credential.as_deref(),
            Some("ci-token"),
            "{close}: the changed choice stayed"
        );
        // Close the field the way the user would, so the next pass opens it afresh.
        keys(cx, "escape");
        assert_eq!(
            editing(cx),
            None,
            "{close}: the next Escape closed the field"
        );
    }
    assert!(helm.commands().is_empty(), "nothing was sent");
}

// ---- Pages, the pinned footer and the close question ---------------------------------------------------------------

/// Every page, in the sidebar's order.
const PAGES: [Page; 6] = [
    Page::Connection,
    Page::Appearance,
    Page::Checkouts,
    Page::Permissions,
    Page::Credentials,
    Page::Tunnels,
];

/// Move focus to the control drawn under `id` with Tab alone, as a keyboard user does while the pointer is held
/// elsewhere. Panics when Tab never gets there.
fn reach(cx: &mut VisualTestContext, id: &str) {
    for _ in 0..60 {
        if focused_id(cx).as_deref() == Some(id) {
            return;
        }
        keys(cx, "tab");
    }
    panic!("Tab never reached {id}");
}

/// Check the drawn button's registration, including buttons that own their focus
/// handle privately. A dangerous return target must still be usable by Tab.
fn check_discard(cx: &mut VisualTestContext, id: &str, expected: bool) {
    reach(cx, id);
    let handle = crate::test_support::focused_handle(cx);
    let discards = cx.update(|window, cx| focus::is_destructive(&handle, window, cx));
    assert_eq!(discards, expected, "{id}");
}

/// A card beside Save or Close makes distance a poor way to choose a return target. On
/// both paths back, a fresh Enter should leave the user on the selected page.
fn check_card_return(cx: &mut VisualTestContext, page: Page, id: &str, near: &'static str) {
    let at = bounds(cx, near).origin;
    let card = crate::layers_tests::install_card(cx, Rc::new(move |_| Some(at)));
    for escape in [true, false] {
        check_discard(cx, id, true);
        card.take_focus(cx);
        if escape {
            keys(cx, "escape");
        } else {
            card.disappear(cx);
        }
        assert_eq!(focused_id(cx).as_deref(), Some(page_button(page)), "{id}");
        keys(cx, "enter");
        assert_eq!(shown_page(cx), page);
        assert_eq!(card.answers.get(), 0);
    }
}

/// The open field saves on Enter. Both Cancel and switching away would drop
/// the text, while Close asks first. A deliberate Cancel must still drop it.
#[gpui::test]
fn a_card_skips_connection_cancel_and_section_switches(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    let editor = dialog(cx);
    for field in [Field::Destination, Field::Alias] {
        let (edit, save) = match field {
            Field::Destination => (
                "host-settings-edit-destination",
                "host-settings-destination-save",
            ),
            Field::Alias => ("host-settings-edit-alias", "host-settings-alias-save"),
        };
        click(cx, edit);
        assert!(field_focused(cx, field));
        let cancel = format!("{}-cancel", field.control());
        check_discard(cx, &cancel, false);
        check_discard(cx, page_button(Page::Permissions), false);
        keys(cx, "escape");
        assert_eq!(editing(cx), None);
        assert_eq!(focused_id(cx).as_deref(), Some(edit));
        keys(cx, "enter");
        assert!(field_focused(cx, field));
        select_all_text(cx);
        keys(cx, "t y p e d");
        let typed = |cx: &mut VisualTestContext| {
            cx.update(|_, cx| editor.read(cx).input(field).draft().value().clone())
        };
        assert_eq!(typed(cx), "typed");
        check_discard(cx, "host-settings-close", false);
        check_discard(cx, "host-settings-footer-close", false);
        for id in [cancel.as_str(), page_button(Page::Permissions)] {
            check_card_return(cx, Page::Connection, id, save);
            assert_eq!(editing(cx), Some(field));
            assert_eq!(typed(cx), "typed");
            assert!(helm.commands().is_empty());
        }
        reach(cx, &cancel);
        keys(cx, "enter");
        assert_eq!(editing(cx), None);
    }
}

/// None hides an endpoint draft but keeps it for the next switch. If there
/// is no other edit, both Close controls drop that writing without asking.
#[gpui::test]
fn a_card_skips_close_with_a_hidden_endpoint(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose_endpoint(cx, "host-credentials-claude-mode-None");
    type_url(cx, false, "https://endpoint.invalid");
    click_shown(cx, "host-credentials-claude-mode-API endpoint");
    keys(cx, "left");
    assert_eq!(drafted(cx), HostCredentialsView::default());
    assert!(!drawn(cx, "host-credentials-discard"));
    check_discard(cx, "host-settings-close", true);
    check_card_return(
        cx,
        Page::Credentials,
        "host-settings-footer-close",
        "host-settings-footer-close",
    );
    choose_endpoint(cx, "host-credentials-claude-mode-None");
    assert_eq!(
        drafted(cx).claude.unwrap().base_url,
        "https://endpoint.invalid"
    );
    assert!(helm.commands().is_empty());
}

/// Why this matters: the redesign shows one section at a time beside a sidebar, Settings' way, and keeps the old
/// section order (R-MQYRV, R-G8CKR); a sidebar that drew sections out of order, or a page that drew another page's
/// controls, would move settings away from where users know them. Specified: `build-box`'s dialog opens on Connection,
/// its sidebar lists Connection, Appearance, Checkouts, Permissions, Credentials and Tunnels top to bottom, each button named
/// after its section; a click on each button shows that page alone: its button pressed, the pinned heading naming it,
/// its section group drawn and every other page's group not drawn.
#[gpui::test]
fn the_sidebar_lists_the_sections_in_order_and_shows_one_page_at_a_time(cx: &mut TestAppContext) {
    let (_helm, cx) = open_build_box(cx);
    assert_eq!(shown_page(cx), Page::Connection, "it opens on Connection");
    let nodes = frame(cx);
    let tops: Vec<_> = PAGES
        .iter()
        .map(|&page| {
            node(&nodes, page_button(page))
                .unwrap_or_else(|| panic!("{page:?} is listed"))
                .bounds
                .top()
        })
        .collect();
    assert!(
        tops.windows(2).all(|pair| pair[0] < pair[1]),
        "the sidebar keeps the section order: {tops:?}"
    );
    for page in PAGES {
        show(cx, page);
        assert_eq!(
            label(cx, page_button(page)).as_deref(),
            Some(page.label()),
            "{page:?}: its button is named after it"
        );
        assert_eq!(on(cx, page_button(page)), Some(true), "{page:?}: pressed");
        assert_eq!(
            label(cx, "host-settings-heading").as_deref(),
            Some(page.label()),
            "{page:?}: the heading names it"
        );
        for other in PAGES {
            let group = format!("host-settings-{}", other.key());
            assert_eq!(
                drawn(cx, &group),
                other == page,
                "{page:?} shown: whether {other:?}'s group is drawn"
            );
        }
    }
}

/// Why this matters: the folder field and the Credentials section are views made once with the dialog, so what a user
/// typed or chose on one page must still be there after a look at another; and a page left with unsaved changes has
/// to say so from the sidebar, or the user forgets it until the close question. Specified: with a GitHub token chosen
/// on Credentials and a folder typed on Checkouts, both sidebar buttons are named "<page> (unsaved changes)" while
/// Connection's is not; after Permissions is shown, Checkouts shows the typed folder and Credentials the chosen token;
/// the footer leads with "Credentials has unsaved changes" on Credentials and shows its note on Permissions.
///
/// Connection follows its open field, by the same state the close question uses: opening Destination does not mark it,
/// typing does, and typing the stored value back takes the mark away, while the footer keeps its note throughout, since
/// the field has its own Save. A save that is out marks it, seen from another page too, and so does the refused one.
#[gpui::test]
fn switching_pages_keeps_drafts_and_marks_unsaved_pages(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    show(cx, Page::Checkouts);
    type_folder(cx, "~/kept");
    for page in [Page::Checkouts, Page::Credentials] {
        assert_eq!(
            label(cx, page_button(page)),
            Some(format!("{} (unsaved changes)", page.label())),
            "{page:?} is marked"
        );
    }
    assert_eq!(
        label(cx, page_button(Page::Connection)).as_deref(),
        Some("Connection")
    );

    show(cx, Page::Permissions);
    assert!(
        !drawn(cx, "host-settings-unsaved"),
        "no lead on Permissions"
    );
    assert!(
        painted(cx).contains(
            "Most changes save immediately. Click Save for the checkout folder, credentials and tunnels."
        ),
        "the note is back"
    );
    show(cx, Page::Checkouts);
    assert_eq!(folder_text(cx), "~/kept", "the typed folder stayed");
    show(cx, Page::Credentials);
    assert_eq!(
        drafted(cx).github_token_credential.as_deref(),
        Some("ci-token"),
        "the chosen token stayed"
    );
    assert_eq!(
        label(cx, "host-settings-unsaved").as_deref(),
        Some("Credentials has unsaved changes")
    );

    let connection = |cx: &mut VisualTestContext| {
        label(cx, page_button(Page::Connection)).expect("Connection is listed")
    };
    let marked = "Connection (unsaved changes)";
    show(cx, Page::Connection);
    click(cx, "host-settings-edit-destination");
    assert!(field_focused(cx, Field::Destination), "the premise: open");
    assert_eq!(
        connection(cx),
        "Connection",
        "an open field is not a change"
    );
    keys(cx, "end x");
    assert_eq!(connection(cx), marked, "typing marks it");
    assert!(
        !drawn(cx, "host-settings-unsaved"),
        "the footer offers nothing for a field with its own Save"
    );
    keys(cx, "backspace");
    assert_eq!(connection(cx), "Connection", "the stored value typed back");
    select_all_text(cx);
    keys(cx, "n e w b o x enter");
    let (id, path, _) = one_command(&mut helm);
    assert_eq!(
        path, "/api/hosts/2/destination",
        "the premise: a save is out"
    );
    assert_eq!(connection(cx), marked, "while it is being saved");
    show(cx, Page::Permissions);
    assert_eq!(connection(cx), marked, "seen from another page");
    helm.reply(id, 409, Some(json!("another host is already at newbox")));
    settle(cx);
    assert_eq!(host_work(cx), None, "the premise: the save settled");
    assert_eq!(connection(cx), marked, "the refused value is still unsaved");
}

/// Why this matters: Checkouts and Credentials wait for Save, so like Settings' pages they need a way back to what the
/// host has stored without closing the dialog; and the pinned field drawing its own Save as well as the footer's would
/// offer two Saves for one draft. Specified: with nothing changed the footer offers neither page's Discard or Save;
/// after a GitHub token is chosen, the footer's Discard puts the choice back as stored; after a folder is typed, the
/// footer's Discard empties the field again and the page is no longer marked unsaved; neither Discard sends anything.
/// Both buttons must be skipped on return from an approval card.
#[gpui::test]
fn the_footers_discard_puts_back_what_the_host_stores(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    assert!(!drawn(cx, "host-credentials-discard"), "nothing to discard");
    assert!(!drawn(cx, "host-credentials-save"), "nothing to save");
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    check_discard(cx, "host-credentials-discard", true);
    click(cx, "host-credentials-discard");
    assert_eq!(drafted(cx), HostCredentialsView::default(), "as stored");
    assert!(!drawn(cx, "host-settings-unsaved"), "nothing left unsaved");

    show(cx, Page::Checkouts);
    assert!(!drawn(cx, "checkout-folder-discard"), "nothing to discard");
    assert!(!drawn(cx, "checkout-folder-save"), "nothing to save");
    type_folder(cx, "/srv/typed");
    assert_eq!(
        label(cx, "host-settings-unsaved").as_deref(),
        Some("Checkouts has unsaved changes")
    );
    check_discard(cx, "checkout-folder-discard", true);
    click(cx, "checkout-folder-discard");
    assert_eq!(folder_text(cx), "", "the typed folder went");
    assert_eq!(
        label(cx, page_button(Page::Checkouts)).as_deref(),
        Some("Checkouts"),
        "no longer marked"
    );
    assert!(helm.commands().is_empty(), "discarding sent nothing");
}

/// Why this matters: R-G9KB0 and R-2JC9M, as in Settings: the footer's Discard and Save sit in the same place on
/// Checkouts and Credentials, so a pointer press started on one page's button and released after a switch to the other
/// would land on the other page's button and save or throw away drafts the user never chose to. Specified: with a
/// folder typed on Checkouts and a GitHub token chosen on Credentials, a press held on Checkouts' Save, and then on its
/// Discard, while the keyboard shows Credentials, then nudged and released over Credentials' same button, sends nothing
/// and leaves the chosen token; an ordinary click on Credentials' Save then sends the choice.
#[gpui::test]
fn a_press_held_across_a_page_switch_saves_and_discards_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    show(cx, Page::Checkouts);
    type_folder(cx, "/srv/held");
    for (checkouts, credentials) in [
        ("checkout-folder-save", "host-credentials-save"),
        ("checkout-folder-discard", "host-credentials-discard"),
    ] {
        show(cx, Page::Checkouts);
        let at = crate::test_support::center(cx, checkouts);
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        reach(cx, page_button(Page::Credentials));
        keys(cx, "space");
        assert_eq!(shown_page(cx), Page::Credentials, "the premise: switched");
        // Presented, as a real held press spans frames, so only the page-named id stands between the press and the
        // other page's button.
        crate::test_support::show_next_frame(cx);
        assert_eq!(
            crate::test_support::center(cx, credentials),
            at,
            "the premise: Credentials' button is under the held pointer"
        );
        let at = nudge_held_pointer(cx, at);
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        settle(cx);
        assert!(
            helm.commands().is_empty(),
            "the held {checkouts} sent nothing"
        );
        assert_eq!(
            drafted(cx).github_token_credential.as_deref(),
            Some("ci-token"),
            "the held {checkouts} left the chosen token"
        );
    }
    let (_, body) = save_credentials(&mut helm, cx);
    assert_eq!(body["github_token_credential"], "ci-token");
}

/// Why this matters: with the folder's Save pinned in the footer, Use default has to stay in view on the page, or a
/// host with a folder of its own could not go back to the default without typing nothing and saving. Specified: on a
/// host with its own folder, the Checkouts page draws Use default above the field, inside the page's group, and the
/// field draws no Save of its own while nothing is typed.
#[gpui::test]
fn use_default_sits_on_the_checkouts_card_heading(cx: &mut TestAppContext) {
    let (_helm, cx) =
        open_build_box_with_folder(cx, json!({ "root": "/srv/box", "default": "~/def" }));
    show(cx, Page::Checkouts);
    let nodes = frame(cx);
    let at = |id: &str| {
        node(&nodes, id)
            .unwrap_or_else(|| panic!("{id} is drawn"))
            .bounds
    };
    let (use_default, field, group) = (
        at("checkout-folder-use-default"),
        at("checkout-folder"),
        at("host-settings-checkouts"),
    );
    assert!(use_default.bottom() <= field.top(), "above the field");
    assert!(
        group.contains(&use_default.origin),
        "inside the Checkouts group"
    );
    assert!(!drawn(cx, "checkout-folder-save"), "no Save of its own");
}

/// Why this matters: R-DBKX9 has a close over an unsaved draft ask first, and the checkout folder now waits on the
/// footer's Save as the credential choices do, so a close that dropped a typed folder silently would lose it; the
/// question must name what a Discard drops (R-CYFE7). Specified: with a folder typed, Escape asks "Discard unsaved
/// changes in Checkouts?" with focus on Keep editing; a click on the question's text leaves focus there (R-K8WN2), so
/// the Enter after it keeps the dialog and the typed folder; with a GitHub token
/// chosen too, the footer's Close asks "Discard unsaved changes in Checkouts and Credentials?", and Discard closes the
/// dialog, sending nothing. The question's Discard must never receive focus back from a card.
#[gpui::test]
fn an_unsaved_folder_asks_before_a_close_discards_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    show(cx, Page::Checkouts);
    type_folder(cx, "/srv/unsaved");
    keys(cx, "escape");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Discard unsaved changes in Checkouts?")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    click(cx, "prompt-body");
    keys(cx, "enter");
    assert!(!drawn(cx, "prompt"), "Enter answered the question");
    assert!(drawn(cx, "host-settings"), "Keep editing kept the dialog");
    assert_eq!(folder_text(cx), "/srv/unsaved", "and the typed folder");

    show(cx, Page::Credentials);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    click(cx, "host-settings-footer-close");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Discard unsaved changes in Checkouts and Credentials?")
    );
    check_discard(cx, "prompt-confirm", true);
    click(cx, "prompt-confirm");
    assert!(!any_open(cx), "Discard closed the dialog");
    assert!(helm.commands().is_empty(), "nothing was sent");
}

/// Why this matters: an open Connection field takes Escape as its Cancel, and a field left open on a page nobody can
/// see would make Escape on another page cancel something invisible instead of closing the dialog. Specified: with the
/// alias field open and "typed" in its draft, a switch to Permissions closes the field, leaving focus on the
/// Permissions button; back on Connection in the same dialog, Edit offers the stored alias rather than the dropped
/// typing; after another switch away, Escape closes the dialog, and nothing is sent.
#[gpui::test]
fn switching_away_cancels_an_idle_connection_field(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    let dialog = dialog(cx);
    let alias = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| dialog.read(cx).alias.draft().value().clone())
    };
    click(cx, "host-settings-edit-alias");
    assert!(
        field_focused(cx, Field::Alias),
        "the premise: Edit focused the field"
    );
    let stored = alias(cx);
    select_all_text(cx);
    keys(cx, "t y p e d");
    assert_eq!(editing(cx), Some(Field::Alias), "the premise: open");
    assert_eq!(
        alias(cx),
        "typed",
        "the premise: the typing reached the draft"
    );

    show(cx, Page::Permissions);
    assert_eq!(editing(cx), None, "the switch closed the field");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(page_button(Page::Permissions)),
        "focus stayed on the pressed button"
    );
    show(cx, Page::Connection);
    click(cx, "host-settings-edit-alias");
    assert!(
        field_focused(cx, Field::Alias),
        "the premise: the second Edit focused the field"
    );
    assert_eq!(
        alias(cx),
        stored,
        "Edit offers the stored alias, not the dropped typing"
    );

    show(cx, Page::Permissions);
    keys(cx, "escape");
    assert!(!any_open(cx), "Escape closed the dialog");
    assert!(helm.commands().is_empty(), "nothing was sent");
}

/// Why this matters: only leaving Connection cancels an idle field, and a field whose save the helm refused while
/// another page was shown is there for the user to correct; a later switch between two other pages must not throw the
/// typed value away as if the user had walked off an idle field. Specified: with a typed destination's save out, a
/// switch to Permissions keeps the field open; the helm refuses it; a switch to Checkouts still keeps the field; back
/// on Connection the field holds the typed destination with the helm's words under the row.
#[gpui::test]
fn a_refused_field_survives_switches_between_other_pages(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    click(cx, "host-settings-edit-destination");
    assert!(
        field_focused(cx, Field::Destination),
        "the premise: Edit focused the field"
    );
    select_all_text(cx);
    keys(cx, "n e w b o x enter");
    let (id, path, _) = one_command(&mut helm);
    assert_eq!(
        path, "/api/hosts/2/destination",
        "the premise: the save is out"
    );
    show(cx, Page::Permissions);
    assert_eq!(
        editing(cx),
        Some(Field::Destination),
        "a field whose save is out stays open"
    );
    helm.reply(id, 409, Some(json!("another host is already at newbox")));
    settle(cx);

    show(cx, Page::Checkouts);
    assert_eq!(
        editing(cx),
        Some(Field::Destination),
        "a switch between two other pages keeps the refused field"
    );
    show(cx, Page::Connection);
    let dialog = dialog(cx);
    let typed = cx.update(|_, cx| dialog.read(cx).destination.draft().value().clone());
    assert_eq!(typed, "newbox", "the typed destination is there to correct");
    assert_eq!(
        label(cx, "host-settings-destination-error").as_deref(),
        Some("another host is already at newbox")
    );
}

/// Why this matters: a Connection field whose save the helm refused after the user switched away stays open, hidden,
/// with what was typed (R-48RSY); Escape on the page the user is looking at must not cancel that hidden field, and must
/// not close the dialog past it either, or the typing is lost without a word (R-DBKX9, R-VJ0D4). Specified: with a
/// typed destination's save refused while Permissions is shown, Escape there asks "Discard unsaved changes in
/// Connection?" and sends nothing; Keep editing leaves the dialog on Permissions with the hidden field still open and
/// holding the typed destination; a second Escape asks again, and Discard closes the dialog, sending nothing.
#[gpui::test]
fn escape_on_another_page_asks_about_a_refused_field(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    click(cx, "host-settings-edit-destination");
    assert!(
        field_focused(cx, Field::Destination),
        "the premise: Edit focused the field"
    );
    select_all_text(cx);
    keys(cx, "n e w b o x enter");
    let (id, _, _) = one_command(&mut helm);
    show(cx, Page::Permissions);
    helm.reply(id, 409, Some(json!("another host is already at newbox")));
    settle(cx);
    assert_eq!(
        editing(cx),
        Some(Field::Destination),
        "the premise: the refused field is open"
    );

    keys(cx, "escape");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Discard unsaved changes in Connection?"),
        "Escape asked about the hidden field"
    );
    click(cx, "prompt-cancel");
    assert_eq!(shown_page(cx), Page::Permissions, "Keep editing stayed put");
    assert_eq!(editing(cx), Some(Field::Destination), "the field is open");
    let dialog = dialog(cx);
    let typed = cx.update(|_, cx| dialog.read(cx).destination.draft().value().clone());
    assert_eq!(typed, "newbox", "and holds the typed destination");

    keys(cx, "escape");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Discard unsaved changes in Connection?"),
        "a second Escape asked again"
    );
    click(cx, "prompt-confirm");
    assert!(!any_open(cx), "Discard closed the dialog");
    assert!(helm.commands().is_empty(), "nothing more was sent");
}

/// Why this matters: before this round a close control passed an open Destination or Alias field and dropped what was
/// typed there without asking, the one draft in the dialog R-DBKX9's question did not cover. Asking about an open field
/// that holds nothing to lose would nag instead: a field opened and left alone, or typed back to what the host stores,
/// closes as before. Escape on Connection stays the field's Cancel. Specified: with the alias field open, "typed" in
/// it, the header's close control asks "Discard unsaved changes in Connection?", focus on Keep editing; Keep editing
/// keeps Connection shown and the field open with "typed"; Escape in the field closes only the field. Opened again and
/// typed back to the stored alias, the footer's Close closes the dialog at once. Reopened and typed again, the footer's
/// Close asks, and Discard closes the dialog. Nothing is sent throughout.
#[gpui::test]
fn a_close_control_asks_before_dropping_a_typed_connection_field(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    let dialog = dialog(cx);
    let alias = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| dialog.read(cx).alias.draft().value().clone())
    };
    click(cx, "host-settings-edit-alias");
    assert!(
        field_focused(cx, Field::Alias),
        "the premise: Edit focused the field"
    );
    let stored = alias(cx);
    select_all_text(cx);
    keys(cx, "t y p e d");
    assert_eq!(
        alias(cx),
        "typed",
        "the premise: the typing reached the draft"
    );

    click(cx, "host-settings-close");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Discard unsaved changes in Connection?")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    click(cx, "prompt-cancel");
    assert_eq!(shown_page(cx), Page::Connection, "Keep editing stayed put");
    assert_eq!(editing(cx), Some(Field::Alias), "the field stayed open");
    assert_eq!(alias(cx), "typed", "with the typing");
    // Clicking the close control took focus out of the field, so Tab back into it the way a keyboard user would.
    for _ in 0..60 {
        if field_focused(cx, Field::Alias) {
            break;
        }
        keys(cx, "tab");
    }
    assert!(
        field_focused(cx, Field::Alias),
        "the premise: Tab put focus back in the field"
    );
    keys(cx, "escape");
    assert!(any_open(cx), "Escape in the field left the dialog");
    assert_eq!(editing(cx), None, "and closed the field");

    click(cx, "host-settings-edit-alias");
    assert!(
        field_focused(cx, Field::Alias),
        "the premise: Edit focused the field again"
    );
    select_all_text(cx);
    keys(cx, "x");
    assert_eq!(alias(cx), "x", "the premise: the field was changed first");
    select_all_text(cx);
    let retyped: String = stored.chars().map(|c| format!("{c} ")).collect();
    keys(cx, retyped.trim_end());
    let touched = cx.update(|_, cx| dialog.read(cx).alias.draft().is_touched());
    assert!(
        touched && alias(cx) == stored,
        "the premise: typed into, and back to the stored alias"
    );
    click(cx, "host-settings-footer-close");
    assert!(!any_open(cx), "an unchanged field closes at once");

    open_from_menu(&mut helm, cx, "host-menu-toggle-2");
    click(cx, "host-settings-edit-alias");
    assert!(
        field_focused(cx, Field::Alias),
        "the premise: Edit focused the reopened field"
    );
    select_all_text(cx);
    keys(cx, "t y p e d");
    click(cx, "host-settings-footer-close");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Discard unsaved changes in Connection?")
    );
    click(cx, "prompt-confirm");
    assert!(!any_open(cx), "Discard closed the dialog");
    assert!(helm.commands().is_empty(), "nothing was sent");
}

/// Why this matters: the close question names sections from one wording pattern instead of a sentence per combination,
/// and its Discard trusts the list it showed (R-CYFE7); a pattern that dropped a section, got its grammar wrong, or
/// promised the host keeps its old values (a timed-out save may still apply after a Discard) would mislead on exactly
/// the combinations nobody looks at. Specified, for all sixteen combinations of Connection, Checkouts, Credentials and Tunnels:
/// none asks nothing; otherwise the title is "Discard unsaved changes in <names>?" with the names in sidebar order
/// joined as English joins them, the line says "You have unsaved changes in <names>.", that Discarding closes Host
/// settings and drops them, and that it does not cancel a save already sent, and promises
/// nothing about what the host keeps; Discard's help names the same sections; and a question covers exactly the
/// combinations whose sections it named.
#[test]
fn the_close_question_names_every_combination_of_unsaved_sections() {
    let all: Vec<Unsaved> = (0..16)
        .map(|bits| Unsaved {
            connection: bits & 1 != 0,
            checkouts: bits & 2 != 0,
            credentials: bits & 4 != 0,
            tunnels: bits & 8 != 0,
        })
        .collect();
    let expected = [
        "",
        "Connection",
        "Checkouts",
        "Connection and Checkouts",
        "Credentials",
        "Connection and Credentials",
        "Checkouts and Credentials",
        "Connection, Checkouts and Credentials",
        "Tunnels",
        "Connection and Tunnels",
        "Checkouts and Tunnels",
        "Connection, Checkouts and Tunnels",
        "Credentials and Tunnels",
        "Connection, Credentials and Tunnels",
        "Checkouts, Credentials and Tunnels",
        "Connection, Checkouts, Credentials and Tunnels",
    ];
    for (unsaved, names) in all.iter().zip(expected) {
        assert_eq!(unsaved.any(), !names.is_empty(), "{unsaved:?}");
        if names.is_empty() {
            continue;
        }
        assert_eq!(
            unsaved.title(),
            format!("Discard unsaved changes in {names}?")
        );
        assert_eq!(
            unsaved.line(),
            format!(
                "You have unsaved changes in {names}. Discarding closes Host settings and drops these changes. It \
                 does not cancel a save already sent."
            )
        );
        assert!(
            !unsaved.line().contains("keep"),
            "{unsaved:?} promises nothing kept"
        );
        assert_eq!(
            unsaved.answers_help().0,
            format!("Close Host settings without saving changes in {names}")
        );
        for now in &all {
            let inside = (!now.connection || unsaved.connection)
                && (!now.checkouts || unsaved.checkouts)
                && (!now.credentials || unsaved.credentials)
                && (!now.tunnels || unsaved.tunnels);
            assert_eq!(unsaved.covers(*now), inside, "{unsaved:?} covers {now:?}");
        }
    }
}

/// Why this matters: the wording pattern is only as good as the dialog's reading of which sections are unsaved, and
/// each section answers that differently (a typed field, a typed folder, changed choices); a section missing from the
/// question, or one named that is not unsaved, would be the same bug the question exists to stop. Specified: for each
/// of the sixteen combinations, `build-box`'s dialog with exactly those sections changed (an alias typed on Connection, a
/// folder typed on Checkouts, a GitHub token chosen on Credentials, a row added on Tunnels) closes on the footer's Close at once when none are,
/// and otherwise asks "Discard unsaved changes in <names>?" naming exactly those, and its Discard closes the dialog;
/// nothing is sent.
#[gpui::test]
fn every_combination_of_unsaved_sections_asks_about_exactly_those(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    for bits in 0..16u8 {
        if bits > 0 {
            open_with_catalog(&mut helm, cx, "host-menu-toggle-2", no_folder(), catalog());
        }
        let unsaved = Unsaved {
            connection: bits & 1 != 0,
            checkouts: bits & 2 != 0,
            credentials: bits & 4 != 0,
            tunnels: bits & 8 != 0,
        };
        if unsaved.checkouts {
            show(cx, Page::Checkouts);
            type_folder(cx, "/srv/unsaved");
        }
        if unsaved.credentials {
            show(cx, Page::Credentials);
            choose(
                cx,
                "host-credentials-github",
                "host-credentials-github-option-ci-token",
            );
        }
        if unsaved.tunnels {
            show(cx, Page::Tunnels);
            click_shown(cx, "host-tunnel-add");
        }
        // Last, since leaving Connection cancels an idle open field.
        show(cx, Page::Connection);
        if unsaved.connection {
            click(cx, "host-settings-edit-alias");
            assert!(
                field_focused(cx, Field::Alias),
                "{unsaved:?}: the premise: Edit focused the field"
            );
            select_all_text(cx);
            keys(cx, "t y p e d");
        }
        click(cx, "host-settings-footer-close");
        if !unsaved.any() {
            assert!(!any_open(cx), "{unsaved:?}: nothing unsaved closes at once");
            continue;
        }
        assert_eq!(
            label(cx, "prompt").as_deref(),
            Some(unsaved.title().as_str()),
            "{unsaved:?}"
        );
        click(cx, "prompt-confirm");
        assert!(!any_open(cx), "{unsaved:?}: Discard closed the dialog");
    }
    assert!(helm.commands().is_empty(), "nothing was sent");
}

/// One observation of the destination field taken from inside an operation-store notification: which field is open,
/// whether its draft is touched or saving, whether its text differs from the stored value, and whether the dialog's
/// close check counts Connection as unsaved.
type Observed = (Option<Field>, bool, bool, bool);

/// Why this matters: a save the helm accepts clears its field's touched mark at once, while the field itself closes a
/// moment later, once the save's completion has returned (`leave_editor_later`); the push bringing the saved value may
/// come later still. A dirty check that read the open field alone, or compared its text with the stored value without
/// the touched mark, would ask to discard a change that is already saved if a close landed in between. Specified: with
/// a typed destination saved and answered 200 before any push, an observer of the operation store, which runs before
/// the deferred close of the field, sees the field still open, untouched, holding a value the store does not hold yet,
/// and Connection not unsaved; once settled the field is closed and the footer's Close closes the dialog at once.
#[gpui::test]
fn a_close_between_a_done_save_and_its_field_closing_does_not_ask(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    click(cx, "host-settings-edit-destination");
    assert!(
        field_focused(cx, Field::Destination),
        "the premise: Edit focused the field"
    );
    select_all_text(cx);
    keys(cx, "n e w b o x enter");
    let (id, _, _) = one_command(&mut helm);
    let dialog = dialog(cx);
    let seen: Rc<std::cell::RefCell<Vec<Observed>>> = Rc::default();
    let _watch = cx.update(|_, cx| {
        let operations = session::current_operations(cx).expect("a session");
        let (seen, dialog) = (seen.clone(), dialog.clone());
        cx.observe(&operations, move |_, cx| {
            let dialog = dialog.read(cx);
            let draft = dialog.destination.draft();
            let stored = dialog
                .view(cx)
                .and_then(|view| view.destination.clone())
                .unwrap_or_default();
            seen.borrow_mut().push((
                dialog.editing,
                draft.is_touched() || draft.is_saving(),
                *draft.value() != stored,
                dialog.close_state(cx).1.connection,
            ));
        })
    });

    helm.reply(id, 200, None);
    settle(cx);
    let window = seen
        .borrow()
        .iter()
        .copied()
        .find(|(editing, busy, differs, _)| {
            *editing == Some(Field::Destination) && !busy && *differs
        });
    let (_, _, _, unsaved) =
        window.expect("the premise: an observer ran in the window before the field closed");
    assert!(!unsaved, "a done save holds nothing unsaved in that window");
    assert_eq!(editing(cx), None, "the field closed");
    click(cx, "host-settings-footer-close");
    assert!(!any_open(cx), "the close did not ask");
}

/// Why this matters: a save that times out (the helm answers 504 while the host's lock is held) leaves the change
/// pending in the helm, where it can still apply after the dialog closed, so the close question must not promise the
/// host keeps its old value, and a push showing the value applied while the question is open leaves nothing to drop.
/// Specified: with a typed destination's save answered 504, the footer's Close asks "Discard unsaved changes in
/// Connection?" with a line that promises nothing kept and says Discard does not cancel a save already sent; a push
/// storing the typed destination arrives under the open question; Discard then closes the dialog, sending nothing.
#[gpui::test]
fn a_timed_out_save_applied_under_the_question_still_discards(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    let dialog = dialog(cx);
    click(cx, "host-settings-edit-destination");
    assert!(
        field_focused(cx, Field::Destination),
        "the premise: Edit focused the field"
    );
    select_all_text(cx);
    keys(cx, "n e w b o x enter");
    let (id, _, _) = one_command(&mut helm);
    helm.reply(
        id,
        504,
        Some(json!("timed out waiting for the host's lock")),
    );
    settle(cx);
    assert_eq!(
        editing(cx),
        Some(Field::Destination),
        "the premise: refused, open"
    );

    click(cx, "host-settings-footer-close");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Discard unsaved changes in Connection?")
    );
    let painted = painted(cx);
    assert!(
        painted.contains(
            "You have unsaved changes in Connection. Discarding closes Host settings and drops these changes. It \
             does not cancel a save already sent."
        ),
        "the question's line: {painted}"
    );

    push_build_box(
        &mut helm,
        |host| host.destination = Some("newbox".into()),
        cx,
    );
    assert!(
        drawn(cx, "prompt"),
        "the premise: the push left the question open"
    );
    let (stored, typed, unsaved) = cx.update(|_, cx| {
        let dialog = dialog.read(cx);
        (
            dialog.view(cx).and_then(|view| view.destination.clone()),
            dialog.destination.draft().value().clone(),
            dialog.close_state(cx).1,
        )
    });
    assert_eq!(stored.as_deref(), Some("newbox"), "the store took the push");
    assert_eq!(
        editing(cx),
        Some(Field::Destination),
        "the field is still open"
    );
    assert_eq!(typed, "newbox", "holding what was typed");
    assert_eq!(
        unsaved,
        Unsaved::default(),
        "so nothing is unsaved any more"
    );
    click(cx, "prompt-confirm");
    assert!(!any_open(cx), "Discard closed the dialog");
    assert!(helm.commands().is_empty(), "nothing more was sent");
}

/// Why this matters: the window can deliver a press on the frame it presented after a close opened the question and
/// before the question is drawn, so a press on the footer's Save there starts a save under the question. The
/// question's Discard was consent to drop drafts with nothing sent; left open, a Discard pressed once that save settled
/// would close the dialog over its outcome, a refusal included (R-CYFE7, R-DBKX9). Specified: with a folder typed on Checkouts and its footer presented, the footer's Close and
/// then a real click on the spot of the footer's Save land before the next frame; the close opened the question first,
/// the save goes out with the typed folder, and the question is gone with the dialog still on Checkouts (the harness's
/// check that focus is in the topmost layer passing throughout); the helm refuses the folder and its words stay drawn;
/// the footer's Close asks again because the refused folder is still unsaved even while its reload is pending.
#[gpui::test]
fn a_save_started_under_the_question_takes_the_question_away(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    show(cx, Page::Checkouts);
    type_folder(cx, "~another-user/work");
    crate::test_support::show_next_frame(cx);
    let at = crate::test_support::center(cx, "checkout-folder-save");
    let dialog = dialog(cx);
    let weak = dialog.downgrade();
    let asked = cx.update(|window, cx| {
        HostSettingsDialog::close(&weak, window, cx);
        let asked = dialog
            .read(cx)
            .discard_question
            .is_some_and(|question| crate::layers::is_open(question, window, cx));
        crate::test_support::click_before_redraw(at, window, cx);
        asked
    });
    assert!(
        asked,
        "the premise: the close opened the question before the click"
    );
    settle(cx);
    let (id, body) = one_folder_command(&mut helm, Method::Put);
    assert_eq!(
        body,
        json!({ "root": "~another-user/work" }),
        "the presented Save sent the folder"
    );
    assert!(!drawn(cx, "prompt"), "the save took the question away");
    assert!(drawn(cx, "host-settings"), "and left the dialog");
    assert_eq!(shown_page(cx), Page::Checkouts, "on Checkouts");

    let refusal =
        "checkout root must be an absolute path (or ~, ~/...), not ~user (fixture refusal)";
    helm.reply(id, 400, Some(json!(refusal)));
    settle(cx);
    assert_eq!(
        label(cx, "checkout-folder-error").as_deref(),
        Some(refusal),
        "the refusal stays readable"
    );
    click(cx, "host-settings-footer-close");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Discard unsaved changes in Checkouts?")
    );
    click(cx, "prompt-confirm");
    assert!(!any_open(cx), "Discard closed the dialog");
    one_folder_command(&mut helm, Method::Get);
}

// ---- A close that waits for a switch or the icon --------------------------------------------------------------------

const TAILSCALE: &str = "host-settings-tailscale";
const YOLO: &str = "host-yolo-without-asking";

/// The text in the Destination field's draft, whether or not its page is shown.
fn typed_destination(cx: &mut VisualTestContext) -> String {
    let dialog = dialog(cx);
    cx.update(|_, cx| dialog.read(cx).destination.draft().value().clone())
}

/// Why this matters: a switch or an icon choice saves as it is pressed, so a user flips it and closes at once. A close
/// that went on over the save left a refusal with nowhere to show but Hosts, and one that did nothing would look stuck
/// while a Tailscale change waits seconds for its answer (R-VJ0D4, R-0GZCQ). Specified: with a permission's, the
/// Tailscale switch's and an icon choice's save out, Escape, the header's close control and the footer's Close each
/// leave the dialog open with a status explaining the wait. The helm's push and reply then close
/// the dialog with no further input, and nothing more is sent. Pressing the same thing again while the Tailscale change
/// is out, as an impatient user does, keeps the close waiting rather than counting as having moved on.
#[gpui::test]
fn a_close_waits_for_a_switch_or_icon_save_then_goes_on(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    let cases: [(Page, &'static str, &str, Stores); 3] = [
        (Page::Permissions, YOLO, "yolo-without-asking", |host| {
            host.yolo_without_asking = true
        }),
        (Page::Connection, TAILSCALE, "tailscale", |host| {
            host.tailscale = true
        }),
        (Page::Appearance, "host-icon-rocket", "appearance", |host| {
            host.icon = HostIcon::Rocket
        }),
    ];
    let mut first = true;
    for (page, control, route, stores) in cases {
        for close in [
            "escape",
            "host-settings-close",
            "host-settings-footer-close",
        ] {
            if !std::mem::take(&mut first) {
                push_build_box(&mut helm, |_| {}, cx);
                open_from_menu(&mut helm, cx, "host-menu-toggle-2");
            }
            show(cx, page);
            click(cx, control);
            let (id, path, _) = one_command(&mut helm);
            assert_eq!(path, format!("/api/hosts/2/{route}"), "the premise");
            let presses = if page == Page::Connection { 2 } else { 1 };
            for _ in 0..presses {
                if close == "escape" {
                    keys(cx, "escape");
                } else {
                    click(cx, close);
                }
            }
            assert!(any_open(cx), "{route}, {close}: the close waits");
            assert_waiting(cx);
            assert!(!drawn(cx, "prompt"), "{route}, {close}: asking nothing");
            assert_eq!(host_work(cx), Some(Work::Save), "{route}, {close}");

            push_build_box(&mut helm, stores, cx);
            assert!(any_open(cx), "{route}, {close}: the push is no answer yet");
            helm.reply(id, 200, None);
            settle(cx);
            assert!(!any_open(cx), "{route}, {close}: the answer closed it");
            assert_eq!(host_work(cx), None, "{route}, {close}: the key is free");
            assert!(helm.commands().is_empty(), "{route}, {close}: sent nothing");
        }
    }
}

/// Why this matters: a Tailscale change is the one with an ordinary refusal (the helm waits for other work on the host
/// and then gives up), and a user who flips it and closes used to believe it took effect. The dialog has to come back
/// to the switch, or its words would sit on a page nobody is looking at (R-VJ0D4, R-0GZCQ). Specified: with the
/// Tailscale switch's save out, Permissions shown and Escape pressed, the dialog explains the wait. A refusal keeps it
/// open, asks nothing, and shows Connection with the switch back off and the helm's words under it. The next Escape
/// closes the dialog at once.
#[gpui::test]
fn a_refused_tailscale_change_keeps_a_waiting_close_open_on_connection(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    click(cx, TAILSCALE);
    let (id, path, _) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/tailscale", "the premise");
    show(cx, Page::Permissions);
    keys(cx, "escape");
    assert!(any_open(cx), "the premise: Escape waits");
    assert_waiting(cx);
    helm.reply(id, 409, Some(json!("This host is busy")));
    settle(cx);
    assert!(!drawn(cx, WAITING));
    assert!(any_open(cx), "the refusal keeps the dialog");
    assert!(!drawn(cx, "prompt"), "asking nothing");
    assert_eq!(shown_page(cx), Page::Connection, "on the switch's page");
    assert_eq!(on(cx, TAILSCALE), Some(false), "the stored value is back");
    assert_eq!(
        label(cx, "host-settings-tailscale-error").as_deref(),
        Some("This host is busy")
    );

    keys(cx, "escape");
    assert!(!any_open(cx), "the close was dropped, not left waiting");
    assert!(helm.commands().is_empty());
}

/// Why this matters: when the user leaves Connection, an open field with no save out is cancelled, but here the dialog
/// changes the page by itself, and dropping what the user typed on the way would lose it without a word (R-48RSY).
/// Specified: with a destination typed on Connection while a permission's save is out, the footer's Close waits; the
/// refusal shows Permissions with the helm's words, and the field is still open with the typed text. The next close
/// asks about Connection. The same with the Tailscale switch, which stands on the field's own page: the refusal leaves
/// Connection shown with the field as typed.
#[gpui::test]
fn a_refused_switch_keeps_the_typing_in_an_open_destination(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    show(cx, Page::Permissions);
    click(cx, YOLO);
    let (id, _, _) = one_command(&mut helm);
    show(cx, Page::Connection);
    click(cx, "host-settings-edit-destination");
    select_all_text(cx);
    keys(cx, "n e w b o x");
    click(cx, "host-settings-footer-close");
    assert!(any_open(cx), "the premise: Close waits");
    assert!(!drawn(cx, "prompt"), "and asks nothing before the answer");
    helm.reply(id, 409, Some(json!("fixture refusal")));
    settle(cx);
    assert_eq!(shown_page(cx), Page::Permissions, "the switch's page");
    assert_eq!(
        label(cx, "host-yolo-without-asking-error").as_deref(),
        Some("fixture refusal")
    );
    assert_eq!(editing(cx), Some(Field::Destination), "the field is open");
    assert_eq!(typed_destination(cx), "newbox", "with its text");
    click(cx, "host-settings-footer-close");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Discard unsaved changes in Connection?"),
        "the next close asks about it"
    );
    click(cx, "prompt-cancel");

    show(cx, Page::Connection);
    click(cx, TAILSCALE);
    let (id, _, _) = one_command(&mut helm);
    click(cx, "host-settings-footer-close");
    assert!(!drawn(cx, "prompt"), "the premise: Close waits");
    helm.reply(id, 409, Some(json!("This host is busy")));
    settle(cx);
    assert_eq!(shown_page(cx), Page::Connection);
    assert_eq!(
        label(cx, "host-settings-tailscale-error").as_deref(),
        Some("This host is busy")
    );
    assert_eq!(editing(cx), Some(Field::Destination));
    assert_eq!(typed_destination(cx), "newbox");
}

/// Why this matters: a page the dialog turns to starts at its top, and Permissions' last switch and the icon picker's
/// last line are below the fold there, so a refusal that stopped a close would be out of sight and the close would look
/// ignored (R-VJ0D4, R-0GZCQ). Specified: in a window 480 pixels tall, with the last permission's or an icon choice's
/// save out, Connection shown and Escape pressed, the helm's refusal shows the choice's page with the helm's words
/// wholly inside the body's visible part. That holds with focus on the sidebar, which stays, and with focus on
/// Connection's Edit, which goes with its page: focus recovery then scrolls to a control of the new page as well.
#[gpui::test]
fn a_refusal_below_the_fold_is_scrolled_into_view_when_it_stops_a_close(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    cx.simulate_resize(size(px(1000.), px(480.)));
    settle(cx);
    let permission = (
        Page::Permissions,
        "host-local-links-without-asking",
        "host-local-links-without-asking-error",
    );
    let icon = (
        Page::Appearance,
        "host-icon-rocket",
        "host-settings-appearance-error",
    );
    for ((page, control, error), from_edit) in [
        (permission, false),
        (icon, false),
        (permission, true),
        (icon, true),
    ] {
        show(cx, page);
        reach(cx, control);
        keys(cx, "space");
        let (id, _, _) = one_command(&mut helm);
        show(cx, Page::Connection);
        if from_edit {
            reach(cx, "host-settings-edit-destination");
        }
        keys(cx, "escape");
        assert!(any_open(cx), "the premise: {page:?}: Escape waits");
        helm.reply(id, 409, Some(json!("fixture refusal")));
        settle(cx);
        assert_eq!(shown_page(cx), page);
        assert_eq!(label(cx, error).as_deref(), Some("fixture refusal"));
        let line = node(&frame(cx), error).expect("the line is drawn").bounds;
        let body = bounds(cx, "host-settings-body");
        assert!(
            line.top() >= body.top() && line.bottom() <= body.bottom(),
            "{page:?}, from Edit {from_edit}: the words at {line:?} are inside {body:?}"
        );
        let dialog = dialog(cx);
        let offset = cx.update(|_, cx| dialog.read(cx).page_scroll.offset().y);
        assert!(
            line.bottom() - offset > body.bottom(),
            "the premise: {page:?}: from the page's top they are below the fold"
        );
    }
}

/// Why this matters: the waiting close belongs to the press that asked for it. A user who then goes on with something
/// else must not have the dialog closed under them when the save answers (R-NR1D5, R-8E0C9). Specified: with a
/// permission's save out and Escape pressed, showing Appearance clears the footer at once. The dialog stays open
/// there when the save is answered, with nothing asked. The next Escape closes it.
#[gpui::test]
fn input_after_a_waiting_close_cancels_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    show(cx, Page::Permissions);
    click(cx, YOLO);
    let (id, _, _) = one_command(&mut helm);
    keys(cx, "escape");
    assert!(any_open(cx), "the premise: Escape waits");
    assert_waiting(cx);
    show(cx, Page::Appearance);
    assert_eq!(host_work(cx), Some(Work::Save));
    assert!(
        !drawn(cx, WAITING),
        "the close was cancelled before the reply"
    );
    push_build_box(&mut helm, |host| host.yolo_without_asking = true, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert!(any_open(cx), "the later input cancelled the close");
    assert!(!drawn(cx, "prompt"));
    assert_eq!(shown_page(cx), Page::Appearance);
    keys(cx, "escape");
    assert!(!any_open(cx));
}

/// Why this matters: Escape in an open field is that field's Cancel (R-VJ0D4), and a switch's save out must neither take
/// that away nor turn it into a close the user did not ask for. Specified: with the Tailscale switch's save out and the
/// alias field open, Escape closes the field alone; the save's answer then leaves the dialog open.
#[gpui::test]
fn escape_closes_an_open_field_while_a_switch_saves(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box(cx);
    click(cx, TAILSCALE);
    let (id, _, _) = one_command(&mut helm);
    click(cx, "host-settings-edit-alias");
    assert_eq!(editing(cx), Some(Field::Alias), "the premise");
    keys(cx, "escape");
    assert!(any_open(cx), "Escape left the dialog");
    assert_eq!(editing(cx), None, "and closed the field");
    push_build_box(&mut helm, |host| host.tailscale = true, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert!(any_open(cx), "no close was waiting");
}

/// Why this matters: a close that goes on by itself is still a close, and must not drop choices that wait for their own
/// Save (R-DBKX9). Asking before the switch's save is answered would offer a Discard that could close over its refusal.
/// Specified: with a GitHub token chosen and not saved and a permission's save out, Escape asks nothing; once the save
/// is done the dialog asks "Discard unsaved changes in Credentials?", and Keep editing leaves it open with the choice.
#[gpui::test]
fn a_waiting_close_asks_about_unsaved_choices_once_the_switch_is_saved(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    show(cx, Page::Permissions);
    click(cx, YOLO);
    let (id, _, _) = one_command(&mut helm);
    keys(cx, "escape");
    assert!(!drawn(cx, "prompt"), "nothing is asked while it saves");
    push_build_box(&mut helm, |host| host.yolo_without_asking = true, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Discard unsaved changes in Credentials?")
    );
    click(cx, "prompt-cancel");
    assert!(drawn(cx, "host-settings"), "the dialog stays");
    assert_eq!(
        drafted(cx).github_token_credential.as_deref(),
        Some("ci-token")
    );
}

/// Why this matters: like a footer Save, a switch can be pressed on the frame the window presented before the close
/// question was drawn. Left open, the question's Discard would close the dialog over the switch's refusal (R-CYFE7,
/// R-VJ0D4). Specified: with a GitHub token chosen and Permissions presented, the footer's Close and then a real click
/// on the YOLO switch land before the next frame; the save goes out, the question is gone and the dialog stays; the
/// helm's refusal shows under the switch.
#[gpui::test]
fn a_switch_pressed_under_the_question_takes_the_question_away(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    show(cx, Page::Permissions);
    show_next_frame(cx);
    let at = center(cx, YOLO);
    let dialog = dialog(cx);
    let weak = dialog.downgrade();
    let asked = cx.update(|window, cx| {
        HostSettingsDialog::close(&weak, window, cx);
        let asked = dialog
            .read(cx)
            .discard_question
            .is_some_and(|question| crate::layers::is_open(question, window, cx));
        crate::test_support::click_before_redraw(at, window, cx);
        asked
    });
    assert!(asked, "the premise: the question opened before the click");
    settle(cx);
    let (id, path, _) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/yolo-without-asking");
    assert!(!drawn(cx, "prompt"), "the save took the question away");
    helm.reply(id, 409, Some(json!("fixture refusal")));
    settle(cx);
    assert!(drawn(cx, "host-settings"), "the dialog stays");
    assert_eq!(
        label(cx, "host-yolo-without-asking-error").as_deref(),
        Some("fixture refusal")
    );
}

/// Why this matters: the window can deliver input on the frame it presented after a close opened the question and
/// before the question is drawn, and typing there reaches the field that still has focus. The question's Discard was
/// consent to drop what it listed; closing past a section it did not name would drop that section silently
/// (R-CYFE7). The race is driven through the handlers real input runs (the footer Close's
/// [`HostSettingsDialog::close`] and the field's change event) in one update with no frame between. Specified: with a
/// GitHub token chosen and the alias field open on Connection, a close and then typing into the field land before the
/// next frame; the question names Credentials alone; Discard keeps the dialog open; the next close asks about
/// Connection and Credentials.
#[gpui::test]
fn discard_declines_what_the_question_did_not_cover(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    show(cx, Page::Credentials);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    show(cx, Page::Connection);
    click(cx, "host-settings-edit-alias");
    crate::test_support::show_next_frame(cx);
    let dialog = self::dialog(cx);
    let weak = dialog.downgrade();
    cx.update(|window, cx| {
        HostSettingsDialog::close(&weak, window, cx);
        let input = dialog.read(cx).alias.input().clone();
        input.edit_for_golden("typed", window, cx);
    });
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Discard unsaved changes in Credentials?"),
        "the premise: the question named Credentials alone"
    );
    let now = cx.update(|_, cx| dialog.read(cx).close_state(cx).1);
    assert!(
        now.connection,
        "the premise: the typing made Connection unsaved"
    );
    click(cx, "prompt-confirm");
    assert!(drawn(cx, "host-settings"), "Discard kept the dialog");
    click(cx, "host-settings-footer-close");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Discard unsaved changes in Connection and Credentials?"),
        "the next close asks about both"
    );
    assert!(helm.commands().is_empty(), "nothing more was sent");
}

/// Why this matters: the window can deliver a press on the footer it presented after a keyboard switch to another
/// page and before the next frame is drawn; the Credentials section lives for the whole dialog, so without a check of
/// the page its old Save would send the host's credentials, or its Discard throw away the choices, from a page the
/// user already left. Specified: with a GitHub token chosen and the Credentials footer presented, Permissions is shown
/// without a draw and a click on the spot of the footer's Save sends nothing; the same with Discard keeps the chosen
/// token.
#[gpui::test]
fn a_press_before_the_next_page_is_drawn_saves_or_discards_no_credentials(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose(
        cx,
        "host-credentials-github",
        "host-credentials-github-option-ci-token",
    );
    let dialog = dialog(cx);
    for button in ["host-credentials-save", "host-credentials-discard"] {
        crate::test_support::show_next_frame(cx);
        let at = crate::test_support::center(cx, button);
        cx.update(|window, cx| {
            dialog.update(cx, |dialog, cx| dialog.show(Page::Permissions, cx));
            crate::test_support::click_before_redraw(at, window, cx);
        });
        settle(cx);
        assert_eq!(shown_page(cx), Page::Permissions, "the premise: {button}");
        assert_eq!(helm.commands(), [], "{button} sent nothing");
        assert_eq!(
            drafted(cx).github_token_credential.as_deref(),
            Some("ci-token"),
            "{button} left the choice alone"
        );
        show(cx, Page::Credentials);
    }
}

/// Why this matters: the Credentials page can be taller than the dialog, and Save sits in the pinned footer, so a
/// refusal drawn at the end of the page could appear where nobody is looking while the footer looks unchanged; and the
/// lines hold no control, so the keyboard reaches a long one only through the region's own stop (R-W4PPP).
/// Specified: in the smallest window, with Claude Code and Codex both on API endpoint and Claude Code's URL blank, the
/// page overflows and is scrolled to its top; Save's refusal is then drawn in the footer's notices, below the page's
/// body, above Save and inside the window, and the notices are a stop of their own.
#[gpui::test]
fn a_credentials_refusal_is_pinned_above_the_footers_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_build_box_with_catalog(cx);
    choose_endpoint(cx, "host-credentials-claude-mode-None");
    choose_endpoint(cx, "host-credentials-codex-mode-None");
    type_url(cx, true, "http://127.0.0.1:8080");
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    let dialog = dialog(cx);
    cx.update(|_, cx| {
        dialog
            .read(cx)
            .page_scroll
            .set_offset(gpui::Point::default())
    });
    crate::test_support::show_next_frame(cx);
    let (overflow, offset) = cx.update(|_, cx| {
        let scroll = &dialog.read(cx).page_scroll;
        (scroll.max_offset().y, scroll.offset().y)
    });
    assert!(overflow > px(0.), "the premise: the page overflows");
    assert_eq!(offset, px(0.), "the premise: the page is at its top");

    click(cx, "host-credentials-save");
    assert_eq!(
        helm.commands(),
        [],
        "the premise: the form's own check refused"
    );
    assert!(
        label(cx, "host-credentials-error").is_some(),
        "the refusal is drawn"
    );
    let (body, notices, error, save) = (
        bounds(cx, "host-settings-body"),
        bounds(cx, "host-settings-notices"),
        bounds(cx, "host-credentials-error"),
        bounds(cx, "host-credentials-save"),
    );
    let window = crate::bootstrap::MIN_WINDOW_SIZE;
    assert!(
        error.size.height > px(0.),
        "the refusal has height: {error:?}"
    );
    assert!(
        error.top() >= body.bottom(),
        "below the body: {error:?} {body:?}"
    );
    assert!(
        error.bottom() <= save.top(),
        "above Save: {error:?} {save:?}"
    );
    assert!(
        error.top() >= notices.top() && error.bottom() <= notices.bottom(),
        "inside the notices: {error:?} {notices:?}"
    );
    assert!(
        save.bottom() <= window.height,
        "the footer is in the window: {save:?}"
    );
    let stop = node(&frame(cx), "host-settings-notices-stop").expect("the notices' stop is drawn");
    assert!(stop.flags.focusable, "the notices are a stop of their own");
}

// ---- SSH host tunnels ---------------------------------------------------------------------------------------------

/// Start with one stored mapping so tests distinguish editing the loaded port from adding a draft row.
fn open_tunnels(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = open_build_box(cx);
    store_one_tunnel(&mut helm, None, cx);
    (helm, cx)
}

/// Give `build-box`, whose settings are open, one stored mapping from port 8080, and show the Tunnels page. The push
/// carries `identity`, which must be the one the settings opened with: any other freezes the page.
fn store_one_tunnel(helm: &mut FakeHelm, identity: Option<&str>, cx: &mut VisualTestContext) {
    push_build_box(
        helm,
        |view| {
            view.identity = identity.map(str::to_owned);
            view.outbound_tunnels = Some(vec![farhelm_proto::recipes::Tunnel {
                sandbox_port: 8080,
                host: "localhost".into(),
                port: 3000,
            }])
        },
        cx,
    );
    show(cx, Page::Tunnels);
    assert_eq!(
        tunnel_port(cx),
        "8080",
        "the untouched page followed the push"
    );
}

/// Read the editor itself, so a test can tell a retained draft from a changed registry value.
fn tunnel_port(cx: &mut VisualTestContext) -> String {
    let editor = dialog(cx);
    cx.update(|_, cx| {
        editor
            .read(cx)
            .tunnels
            .as_ref()
            .expect("SSH host")
            .read(cx)
            .draft(cx)[0]
            .sandbox_port
            .clone()
    })
}

/// Kit gives every field the same id. Check the specific row and field before sending it any text.
fn check_tunnel_focus(cx: &mut VisualTestContext, index: usize, field: TunnelField) {
    let editor = dialog(cx);
    assert!(
        cx.update(|window, cx| {
            editor
                .read(cx)
                .tunnels
                .as_ref()
                .expect("SSH host")
                .read(cx)
                .input(index, field)
                .focus_handle(cx)
                .is_focused(window)
        }),
        "expected focus on tunnel {} {field:?}",
        index + 1
    );
}

/// Replace the first field through the input handler. Check focus before sending text, since the page scrolls.
fn type_remote_port(cx: &mut VisualTestContext, port: &str) {
    click_shown(cx, "host-tunnel-1-remote-port");
    check_tunnel_focus(cx, 0, TunnelField::Listener);
    select_all_text(cx);
    cx.simulate_input(port);
    settle(cx);
    assert_eq!(tunnel_port(cx), port);
}

/// Add and a registry refresh both append rows. Only Add should move focus. After
/// removing an earlier row, Save must name the new position, reveal the missing destination
/// port above the pinned failure and send the corrected list only when asked again.
#[test]
fn tunnel_add_and_save_focus_the_field_in_the_current_draft() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx) = open_build_box(cx);
        show(cx, Page::Tunnels);
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        let before = crate::test_support::focused_handle(cx);
        let mut mappings: Vec<_> = (8080..8087)
            .map(|sandbox_port| Tunnel {
                sandbox_port,
                host: "localhost".into(),
                port: 3000,
            })
            .collect();
        push_build_box(
            &mut helm,
            |view| view.outbound_tunnels = Some(mappings.clone()),
            cx,
        );
        assert!(cx.update(|window, _| before.is_focused(window)));
        assert_eq!(tunnel_port(cx), "8080");
        assert!(
            label(cx, "host-tunnels-warning")
                .unwrap()
                .contains("other users")
        );
        reveal(cx, "host-tunnel-1-remote-port-label");
        let body = bounds(cx, "host-settings-body");
        for id in [
            "host-tunnel-1-remote-port-label",
            "host-tunnel-1-host-label",
            "host-tunnel-1-port-label",
        ] {
            let caption = bounds(cx, id);
            assert!(
                caption.left() >= body.left()
                    && caption.right() <= body.right()
                    && caption.size.width > px(0.)
                    && caption.size.height > px(0.),
                "{id}: {caption:?} in {body:?}"
            );
        }

        click_shown(cx, "host-tunnel-add");
        check_tunnel_focus(cx, 7, TunnelField::Listener);
        cx.simulate_input("9000");
        settle(cx);
        keys(cx, "tab");
        check_tunnel_focus(cx, 7, TunnelField::Host);
        cx.simulate_input("localhost");
        settle(cx);
        // Removing the first row both renumbers the draft and puts the incomplete
        // row below the fold. Its input id follows its key through that change.
        click_shown(cx, "host-tunnel-1-remove");
        mappings.remove(0);
        assert_eq!(tunnel_port(cx), "8081");
        assert_eq!(label(cx, "host-tunnel-8").as_deref(), Some("Tunnel 7"));
        let port = "host-tunnel-8-port";
        assert!(bounds(cx, port).top() >= bounds(cx, "host-settings-body").bottom());
        click(cx, "host-tunnels-save");
        assert!(helm.commands().is_empty());
        assert_eq!(
            label(cx, "host-tunnels-error").as_deref(),
            Some("Tunnel 7 — enter the destination port (1–65535)")
        );
        check_tunnel_focus(cx, 6, TunnelField::Port);
        let (body, at) = (bounds(cx, "host-settings-body"), bounds(cx, port));
        assert!(
            at.top() >= body.top() && at.bottom() <= body.bottom(),
            "{at:?} in {body:?}"
        );

        cx.simulate_input("22");
        settle(cx);
        assert!(!drawn(cx, "host-tunnels-error"));
        assert!(helm.commands().is_empty());
        click(cx, "host-tunnels-save");
        mappings.push(Tunnel {
            sandbox_port: 9000,
            host: "localhost".into(),
            port: 22,
        });
        let sent = helm.commands();
        assert_eq!(sent.len(), 1);
        assert_eq!(
            (sent[0].method, sent[0].path.as_str()),
            (Method::Put, "/api/hosts/2/tunnels")
        );
        assert_eq!(
            sent[0].body,
            Some(json!({"expected_identity": null, "tunnels": mappings}))
        );
    });
}

/// Removing the stored mapping drops no typing. Once the user edits a port,
/// a card must skip Remove, including while the unfinished port is invalid.
#[gpui::test]
fn a_card_skips_removing_an_edited_tunnel(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_tunnels(cx);
    let remove = "host-tunnel-1-remove";
    check_discard(cx, remove, false);
    type_remote_port(cx, "8x");
    check_card_return(cx, Page::Tunnels, remove, "host-tunnels-save");
    assert_eq!(tunnel_port(cx), "8x");
    reach(cx, remove);
    keys(cx, "enter");
    assert!(!drawn(cx, remove));
    assert!(helm.commands().is_empty());
}

/// First contact fixes which installation the entry stands for, and the draft was made before anyone knew. Once the
/// host has reported its ID, even a push without one must not let this draft grant access. The page says that the host
/// connected for the first time, not that it has a new identity, which would be a false alarm. The warning about shared
/// hosts applies even when the list is empty. A disabled Save still leaves a destructive Discard.
///
/// [`a_replaced_host_freezes_the_tunnels_and_says_it_has_a_new_identity`] covers adoption, from one known ID to another.
#[gpui::test]
fn tunnels_follow_pushes_until_edited_and_freeze_on_identity_change(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_tunnels(cx);
    type_remote_port(cx, "8081");
    show(cx, Page::Appearance);
    assert_eq!(
        label(cx, page_button(Page::Tunnels)).as_deref(),
        Some("Tunnels (unsaved changes)")
    );
    push_build_box(
        &mut helm,
        |view| view.identity = Some("new-installation".into()),
        cx,
    );
    push_build_box(&mut helm, |_| {}, cx);
    show(cx, Page::Tunnels);
    assert_eq!(tunnel_port(cx), "8081");
    assert_eq!(
        label(cx, "host-tunnels-reopen").as_deref(),
        Some(
            "This host connected for the first time while settings were open. Reopen Host settings to configure its \
             tunnels."
        )
    );
    click(cx, "host-tunnels-save");
    check_discard(cx, "host-tunnels-discard", true);
    click(cx, "host-tunnels-discard");
    assert!(!drawn(cx, "host-tunnels-save"));
    assert!(!drawn(cx, "host-tunnel-1-remove"));
    let warning = label(cx, "host-tunnels-warning").expect("accessible warning on the empty page");
    assert!(
        warning.contains("127.0.0.1")
            && warning.contains("other users")
            && warning.contains("connected"),
        "{warning}"
    );
    assert!(helm.commands().is_empty());
}

/// Adoption can change which machine gets access, so a draft made for the old installation must not reach the new one,
/// even if the old identity comes back (R-1Z8ZE). Unlike a first contact, this is a new identity, and the page says so.
///
/// Specified: `build-box`, known under one ID when its settings opened, reports another while a tunnel edit is unsaved.
/// The page asks to reopen Host settings for the new host identity, keeps the edit, and its Save sends nothing. The same
/// holds after the first ID is pushed again.
#[gpui::test]
fn a_replaced_host_freezes_the_tunnels_and_says_it_has_a_new_identity(cx: &mut TestAppContext) {
    let mut listed = reference_hosts();
    listed[1].identity = Some("original".into());
    let (mut helm, _, cx) = open_panel(cx, vec![hosts(&listed)]);
    cx.simulate_resize(size(px(TALL.0), px(TALL.1)));
    settle(cx);
    open_from_menu(&mut helm, cx, "host-menu-toggle-2");
    store_one_tunnel(&mut helm, Some("original"), cx);
    type_remote_port(cx, "8081");
    assert_eq!(
        label(cx, "host-tunnels-reopen"),
        None,
        "the premise: the page is not frozen while the identity is the one it opened with"
    );
    for identity in ["replacement", "original"] {
        push_build_box(&mut helm, |view| view.identity = Some(identity.into()), cx);
        assert_eq!(
            label(cx, "host-tunnels-reopen").as_deref(),
            Some("Reopen Host settings to configure tunnels for the new host identity."),
            "{identity}"
        );
        click(cx, "host-tunnels-save");
        assert_eq!(helm.commands(), [], "{identity}");
        assert_eq!(tunnel_port(cx), "8081", "{identity}");
    }
}

/// Reconnecting during a launch can interrupt it. Refuse until the launch settles, then send the entire list
/// under the host key and explain the held close even on another page, until the reply arrives.
#[gpui::test]
fn saving_tunnels_holds_close_and_waits_for_a_launch(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_tunnels(cx);
    type_remote_port(cx, "8081");
    let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    click(cx, "host-tunnels-save");
    assert!(helm.commands().is_empty());
    assert_eq!(
        label(cx, "host-tunnels-error"),
        Some(format!("Tunnels: {}", crate::hosts::LAUNCH_IN_FLIGHT))
    );
    helm.reply(launch, 200, None);
    settle(cx);
    assert!(nothing_in_flight(cx));
    click(cx, "host-tunnels-save");
    let sent = helm.commands();
    assert_eq!(sent.len(), 1);
    assert_eq!(
        (sent[0].method, sent[0].path.as_str()),
        (Method::Put, "/api/hosts/2/tunnels")
    );
    assert_eq!(
        sent[0].body,
        Some(
            json!({"expected_identity":null,"tunnels":[{"sandbox_port":8081,"host":"localhost","port":3000}]})
        )
    );
    assert_eq!(host_work(cx), Some(Work::Save));
    assert_eq!(focused_id(cx).as_deref(), Some("host-tunnels-save"));
    let saved = vec![farhelm_proto::recipes::Tunnel {
        sandbox_port: 8081,
        host: "localhost".into(),
        port: 3000,
    }];
    push_build_box(
        &mut helm,
        |view| view.outbound_tunnels = Some(saved.clone()),
        cx,
    );
    assert!(!drawn(cx, "host-tunnels-discard"));
    keys(cx, "escape");
    assert!(any_open(cx));
    assert_waiting(cx);
    show(cx, Page::Connection);
    for close in ["host-settings-close", "host-settings-footer-close"] {
        click(cx, close);
        assert_waiting(cx);
        assert!(any_open(cx));
        assert!(!drawn(cx, "prompt"));
    }
    let mut host = reference_hosts().remove(1);
    host.outbound_tunnels = Some(saved);
    helm.reply(sent[0].id, 200, Some(json!(host)));
    settle(cx);
    assert!(!drawn(cx, WAITING));
    show(cx, Page::Tunnels);
    assert!(drawn(cx, "host-tunnels-saved"));
    assert!(!drawn(cx, "host-tunnels-save"));
    keys(cx, "escape");
    assert!(!any_open(cx));
}

/// An icon click can reach the dialog as soon as the tunnel save releases the host.
/// A close held by that save must leave no message on the next one, even without an idle frame.
#[gpui::test]
fn an_icon_save_does_not_inherit_a_close_held_by_tunnels(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_tunnels(cx);
    type_remote_port(cx, "8081");
    click(cx, "host-tunnels-save");
    let sent = helm.commands();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, Method::Put);
    show(cx, Page::Appearance);
    keys(cx, "escape");
    assert_waiting(cx);
    // GPUI runs observers in registration order before redrawing dirty windows. Capture
    // the first settled state after the dialog's own observer. By the time settle returns,
    // a render could already have hidden a late reset.
    let dialog = dialog(cx);
    let held = Rc::new(std::cell::Cell::new(None));
    let _watch = cx.update(|_, cx| {
        let held = held.clone();
        cx.observe(&dialog, move |dialog, cx| {
            let dialog = dialog.read(cx);
            if held.get().is_none() && !dialog.close_state(cx).0 {
                held.set(Some(dialog.close_held));
            }
        })
    });
    helm.reply(sent[0].id, 409, Some(json!("fixture refusal")));
    settle(cx);
    assert_eq!(held.get(), Some(false), "clear the hold before redraw");
    click(cx, "host-icon-rocket");
    let (_, path, _) = one_command(&mut helm);
    assert_eq!(path, "/api/hosts/2/appearance");
    assert_eq!(host_work(cx), Some(Work::Save));
    assert!(!drawn(cx, WAITING));
}

/// The reserved port belongs to the listener, so Save should return focus there.
/// Clearing the last row still needs a real save, and a refused clear
/// must leave the empty draft intact until the user discards it.
#[gpui::test]
fn a_refused_clear_keeps_the_empty_tunnel_draft(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_tunnels(cx);
    type_remote_port(cx, "22");
    click(cx, "host-tunnels-save");
    assert!(helm.commands().is_empty());
    assert_eq!(
        label(cx, "host-tunnels-error").as_deref(),
        Some("Tunnel 1 — choose a different Remote port because 22 is reserved for SSH")
    );
    check_tunnel_focus(cx, 0, TunnelField::Listener);
    click_shown(cx, "host-tunnel-1-remove");
    assert!(!drawn(cx, "host-tunnels-error"));
    click(cx, "host-tunnels-save");
    let sent = helm.commands();
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].body,
        Some(json!({"expected_identity":null,"tunnels":[]}))
    );
    helm.reply(sent[0].id, 409, Some(json!("fixture refusal")));
    settle(cx);
    assert_eq!(
        label(cx, "host-tunnels-error").as_deref(),
        Some("fixture refusal")
    );
    assert!(!drawn(cx, "host-tunnel-1-remove"));
    click(cx, "host-tunnels-discard");
    assert_eq!(tunnel_port(cx), "8080");
    assert!(!drawn(cx, "host-tunnels-save"));
    assert!(helm.commands().is_empty());
}

/// First contact during a save can leave Save disabled on both sides of a refusal.
/// Discard appears only after the refusal. A press before that frame reaches the
/// screen must keep the edits, even though the new handler already has the click.
#[gpui::test]
fn tunnel_discard_waits_for_presentation_after_an_identity_refusal(cx: &mut TestAppContext) {
    use crate::test_support::{center, click_before_redraw, show_next_frame};
    let (mut helm, cx) = open_tunnels(cx);
    type_remote_port(cx, "8081");
    click(cx, "host-tunnels-save");
    let sent = helm.commands();
    assert_eq!(sent.len(), 1);
    push_build_box(
        &mut helm,
        |view| view.identity = Some("first-contact".into()),
        cx,
    );
    show_next_frame(cx);
    assert!(!drawn(cx, "host-tunnels-discard"));
    helm.reply(sent[0].id, 409, Some(json!("installation changed")));
    settle(cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let at = center(cx, "host-tunnels-discard");
    cx.update(|window, cx| click_before_redraw(at, window, cx));
    settle(cx);
    assert_eq!(tunnel_port(cx), "8081");
    show_next_frame(cx);
    assert_eq!(center(cx, "host-tunnels-discard"), at);
    click(cx, "host-tunnels-discard");
    assert!(!drawn(cx, "host-tunnels-discard"));
    assert!(!drawn(cx, "host-tunnel-1-remove"));
}

/// A keyboard page change can beat the next draw. Neither button left on the screen may apply to the
/// now-hidden tunnel list, even though the draft still lives in the dialog.
#[gpui::test]
fn tunnel_footer_ignores_a_press_after_switching_pages(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_tunnels(cx);
    type_remote_port(cx, "8081");
    let dialog = dialog(cx);
    for button in ["host-tunnels-save", "host-tunnels-discard"] {
        crate::test_support::show_next_frame(cx);
        let at = crate::test_support::center(cx, button);
        cx.update(|window, cx| {
            dialog.update(cx, |dialog, cx| dialog.show(Page::Credentials, cx));
            crate::test_support::click_before_redraw(at, window, cx);
        });
        settle(cx);
        assert_eq!(shown_page(cx), Page::Credentials);
        assert!(helm.commands().is_empty());
        assert_eq!(tunnel_port(cx), "8081");
        show(cx, Page::Tunnels);
    }
}
