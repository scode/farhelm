// Modified for Farhelm: changed or added by the patch layers in vendor/patches/gpui/ (vendor/README.md, "GPUI").
//! The bridge layer's driver record (`src/window/driver.rs`), read the way the automation bridge reads it: enable
//! recording, let a frame draw, and look at the nodes it recorded.

use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Role,
    StatefulInteractiveElement as _, TestAppContext, Window,
    accesskit::{Node, NodeId, TreeId, TreeUpdate},
    announce_unavailable, div,
};

/// Three list items that differ only in what they say about selection: selected, not selected, and nothing at all.
struct ListView;

impl Render for ListView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(
                div()
                    .id("selected")
                    .role(Role::ListItem)
                    .aria_selected(true),
            )
            .child(
                div()
                    .id("unselected")
                    .role(Role::ListItem)
                    .aria_selected(false),
            )
            .child(div().id("unmarked").role(Role::ListItem))
    }
}

/// Why this matters: the driver record is the only place the bridge learns an element's state from, and a list's
/// selected item (the open session's row in the sidebar) says so only through `aria_selected`, which nothing else in
/// the record carries. Without the field, a test driving the app cannot tell which row is selected except by its
/// colors.
///
/// Specified: a list item marked selected records `selected: Some(true)`; one marked not selected records
/// `Some(false)`; one that never calls `aria_selected` records `None`, so "not selected" stays distinct from
/// "selection does not apply", as AccessKit keeps them.
#[gpui::test]
fn a_list_items_selected_state_reaches_the_driver_record(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| ListView);
    cx.update(|window, _| window.set_driver_enabled(true));
    cx.run_until_parked();
    let nodes = cx.update(|window, _| window.driver_nodes().to_vec());
    let recorded = |id: &str| {
        let node = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id));
        let Some(node) = node else {
            let ids: Vec<_> = nodes.iter().map(|node| &node.element_id).collect();
            panic!("no node {id:?} in the recorded frame: {ids:?}");
        };
        // The premise: the item recorded its accessibility role, so its accessibility state was read at all.
        assert_eq!(node.role, Some(Role::ListItem), "{id}'s role");
        node.selected
    };
    assert_eq!(recorded("selected"), Some(true));
    assert_eq!(recorded("unselected"), Some(false));
    assert_eq!(recorded("unmarked"), None);
}

/// Every combination that decides whether an element is given a value: labels with a name, with a name and a value of
/// their own, and with no name, beside a named button and a named status.
struct LabelView;

impl Render for LabelView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(
                div()
                    .id("named")
                    .role(Role::Label)
                    .aria_label("Billed while it runs"),
            )
            .child(
                div()
                    .id("valued")
                    .role(Role::Label)
                    .aria_label("Size")
                    .aria_value("2 CPUs"),
            )
            .child(div().id("unnamed").role(Role::Label).child("drawn only"))
            .child(div().id("button").role(Role::Button).aria_label("Allow"))
            .child(
                div()
                    .id("status")
                    .role(Role::Status)
                    .aria_label("Connected"),
            )
    }
}

/// Why this matters: assistive technology reads a plain label's text from its value, so a label with only a name is
/// silent. Nothing on screen or in the name shows that, which is how most of the app's notes and warnings came to be
/// unreadable. The default has to hold here, where every `div` passes through, and nowhere else: a value on a button
/// or a status would say something about the control that the app never said.
///
/// Specified: a label with a name and no value records the name as its value; a label with its own value keeps it, and
/// its name; a label with no name records no value, whatever it draws; a named button and a named status record none.
#[gpui::test]
fn a_plain_label_exposes_its_name_unless_it_sets_a_value(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| LabelView);
    cx.update(|window, _| window.set_driver_enabled(true));
    cx.run_until_parked();
    let nodes = cx.update(|window, _| window.driver_nodes().to_vec());
    let recorded = |id: &str| {
        let node = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("no node {id:?} in the recorded frame"));
        (node.role, node.label.as_deref(), node.value.as_deref())
    };
    assert_eq!(
        recorded("named"),
        (
            Some(Role::Label),
            Some("Billed while it runs"),
            Some("Billed while it runs")
        )
    );
    assert_eq!(
        recorded("valued"),
        (Some(Role::Label), Some("Size"), Some("2 CPUs"))
    );
    assert_eq!(recorded("unnamed"), (Some(Role::Label), None, None));
    assert_eq!(
        recorded("button"),
        (Some(Role::Button), Some("Allow"), None)
    );
    assert_eq!(
        recorded("status"),
        (Some(Role::Status), Some("Connected"), None)
    );
}

/// Three buttons that differ only in what they say about being available: unavailable, available, and nothing at all.
struct ButtonView;

impl Render for ButtonView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(
                div()
                    .id("unavailable")
                    .role(Role::Button)
                    .aria_label("Rename")
                    .aria_disabled(true),
            )
            .child(
                div()
                    .id("available")
                    .role(Role::Button)
                    .aria_label("Rename")
                    .aria_disabled(false),
            )
            .child(div().id("unmarked").role(Role::Button).aria_label("Rename"))
    }
}

/// Why this matters: a control that is only drawn dimmed reads like any other to a screen reader, so a press does
/// nothing and no one says why. The record is where the bridge and Farhelm's own tests see the state.
///
/// Specified: an element marked disabled records it; one marked not disabled and one not marked do not. The recorded
/// name is the element's own in each case, whatever the platform is told.
#[gpui::test]
fn an_elements_disabled_state_reaches_the_driver_record(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| ButtonView);
    cx.update(|window, _| window.set_driver_enabled(true));
    cx.run_until_parked();
    let nodes = cx.update(|window, _| window.driver_nodes().to_vec());
    let recorded = |id: &str| {
        let node = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("no node {id:?} in the recorded frame"));
        (node.disabled, node.label.as_deref())
    };
    assert_eq!(recorded("unavailable"), (true, Some("Rename")));
    assert_eq!(recorded("available"), (false, Some("Rename")));
    assert_eq!(recorded("unmarked"), (false, Some("Rename")));
}

/// An unavailable button and an unavailable option that is the selected one: the two that a platform may need told in
/// the name.
struct UnavailableView;

impl Render for UnavailableView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(
                div()
                    .id("button")
                    .role(Role::Button)
                    .aria_label("Rename")
                    .aria_disabled(true),
            )
            .child(
                div()
                    .id("option")
                    .role(Role::ListBoxOption)
                    .aria_label("High")
                    .aria_selected(true)
                    .aria_disabled(true),
            )
    }
}

/// Why this matters: what a platform needs told in a control's name is added in the one place where a frame's tree
/// leaves for the platform. The driver record keeps the plain name, so it cannot show that the step was lost, in a
/// rebase over a newer GPUI for one.
///
/// Specified, on the system the test runs on: the tree the window is sent names an unavailable button and a selected
/// unavailable option, and gives their states, as [`announce_unavailable`] does there.
#[gpui::test]
fn the_platform_is_sent_what_it_needs_told_about_unavailable_controls(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| UnavailableView);
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let sent = cx.sent_accessibility_tree().expect("a tree was sent");
    let told = |role: Role| {
        let node = sent.nodes.iter().find(|(_, node)| node.role() == role);
        let node = &node.expect("the control is in the tree").1;
        (node.label().map(str::to_owned), node.is_disabled())
    };
    let (button, option) = match std::env::consts::OS {
        "linux" | "freebsd" => (("Rename, unavailable", true), ("High, unavailable", true)),
        "macos" => (("Rename", true), ("High, unavailable", false)),
        _ => (("Rename", true), ("High", true)),
    };
    assert_eq!(told(Role::Button), (Some(button.0.into()), button.1));
    assert_eq!(told(Role::ListBoxOption), (Some(option.0.into()), option.1));
}

/// Why this matters: the Linux adapter tells a screen reader that a control is unavailable only for some roles, and the
/// Mac's drops the selection of an unavailable one. Without the word in the name the first reads as available, and the
/// second no longer as the chosen one.
///
/// Specified, for the names, disabled and selected states handed to each platform: on Linux an unavailable button, a
/// selected and an unselected list option say "unavailable" in the name, also when the name already has the word, and
/// a checkbox keeps its name. On macOS only the selected option does, and it stops being disabled so that it stays
/// selected. On Windows nothing changes. An available button and an unavailable one without a name stay as they are.
#[test]
fn each_platform_is_told_that_a_control_is_unavailable() {
    let node = |role: Role, name: Option<&str>, disabled: bool, selected: Option<bool>| {
        let mut node = Node::new(role);
        if let Some(name) = name {
            node.set_label(name);
        }
        if disabled {
            node.set_disabled();
        }
        if let Some(selected) = selected {
            node.set_selected(selected);
        }
        node
    };
    let told = |os: &str| {
        let nodes = [
            node(Role::Button, Some("Rename"), true, None),
            node(Role::CheckBox, Some("Resume"), true, None),
            node(Role::ListBoxOption, Some("High"), true, Some(true)),
            node(
                Role::ListBoxOption,
                Some("unavailable-host"),
                true,
                Some(false),
            ),
            node(Role::Button, Some("Launch"), false, None),
            node(Role::Button, None, true, None),
        ];
        let mut update = TreeUpdate {
            nodes: (1..).map(NodeId).zip(nodes).collect(),
            tree: None,
            tree_id: TreeId::ROOT,
            focus: NodeId(1),
        };
        announce_unavailable(&mut update, os);
        update
            .nodes
            .into_iter()
            .map(|(_, node)| {
                (
                    node.label().map(str::to_owned),
                    node.is_disabled(),
                    node.is_selected(),
                )
            })
            .collect::<Vec<_>>()
    };
    let is = |name: &str, disabled: bool, selected: Option<bool>| {
        (Some(name.to_owned()), disabled, selected)
    };
    let unnamed = (None, true, None);
    let launch = is("Launch", false, None);
    assert_eq!(
        told("linux"),
        [
            is("Rename, unavailable", true, None),
            is("Resume", true, None),
            is("High, unavailable", true, Some(true)),
            is("unavailable-host, unavailable", true, Some(false)),
            launch.clone(),
            unnamed.clone(),
        ]
    );
    assert_eq!(
        told("macos"),
        [
            is("Rename", true, None),
            is("Resume", true, None),
            is("High, unavailable", false, Some(true)),
            is("unavailable-host", true, Some(false)),
            launch.clone(),
            unnamed.clone(),
        ]
    );
    assert_eq!(
        told("windows"),
        [
            is("Rename", true, None),
            is("Resume", true, None),
            is("High", true, Some(true)),
            is("unavailable-host", true, Some(false)),
            launch,
            unnamed,
        ]
    );
}
