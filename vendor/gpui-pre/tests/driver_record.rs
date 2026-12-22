// Modified for Farhelm: changed or added by the patch layers in vendor/patches/gpui/ (vendor/README.md, "GPUI").
//! The bridge layer's driver record (`src/window/driver.rs`), read the way the automation bridge reads it: enable
//! recording, let a frame draw, and look at the nodes it recorded.

use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Role,
    StatefulInteractiveElement as _, TestAppContext, Window, div,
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
