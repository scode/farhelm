//! Tests of the menu item: a menu's radio item reports whether it is the choice in force and ticks its label, keeping
//! its icon and description, and an unavailable item shows where the keyboard is without looking chosen and reports its
//! state.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{
    AnyElement, AppContext as _, Background, Context, FocusHandle, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Styled as _, TestAppContext, Toggled, Window, div, px,
};

use crate::assets::Icon;
use crate::components::{HoverHelp, MenuItem, Role};
use crate::focus::Mark;
use crate::layers::{self, Anchor, Popover};
use crate::test_support::{
    anchor_element, bounds, click, drawn, focused, frame, handle, keys, open, painted_boxes, settle,
};
use crate::theme;

use super::{painted_under, reports_unavailable};

/// A menu's radio items must say which one is in force, to assistive technology as checked and on screen as the old
/// " ✓" after the label, while keeping their icon and description, unlike a select's choice, which trades its icon for
/// a tick and reports itself selected. Specified: of three items, one checked, one not and one plain command, the
/// checked one reports `Toggled::True` and paints its label with " ✓", the unchecked one reports `Toggled::False` and
/// paints its label alone, the plain one reports no checked state; all three keep their label as their name and paint
/// their icon and their description.
#[gpui::test]
fn a_checked_menu_item_reports_its_state_and_ticks_its_label(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        let item = |id: &'static str, label: &'static str| {
            MenuItem::new(
                id,
                Icon::Adjust,
                label,
                HoverHelp::tooltip("An order"),
                Role::MenuItemRadio,
            )
            .description("What it does")
        };
        div()
            .flex()
            .flex_col()
            .w(px(240.))
            .child(item("on", "First").checked(true))
            .child(item("off", "Second").checked(false))
            .child(item("plain", "Third"))
            .into_any_element()
    });
    let nodes = frame(cx);
    for (id, label, toggled, painted) in [
        ("on", "First", Some(Toggled::True), "First ✓"),
        ("off", "Second", Some(Toggled::False), "Second"),
        ("plain", "Third", None, "Third"),
    ] {
        let node = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{id} was not drawn"));
        assert_eq!(node.label.as_deref(), Some(label), "{id}");
        assert_eq!(node.toggled, toggled, "{id}");
        let (texts, glyphs) = painted_under(&nodes, id);
        assert!(texts.iter().any(|text| text == painted), "{id}: {texts:?}");
        assert!(
            texts.iter().any(|text| text == "What it does"),
            "{id}: {texts:?}"
        );
        assert_eq!(glyphs, 1, "{id} keeps its icon");
    }
}

/// A menu of an available command, "on", and an unavailable one, "off", each counting its activations in `runs`, with
/// a line of text below them for a press that lands on no item.
struct TwoItems {
    on: FocusHandle,
    off: FocusHandle,
    runs: Rc<Cell<u32>>,
}

impl Render for TwoItems {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let item = |id: &'static str, focus: &FocusHandle, disabled: bool| -> AnyElement {
            let runs = self.runs.clone();
            let help = HoverHelp::tooltip("A command");
            MenuItem::new(id, Icon::Adjust, id, help, Role::MenuItem)
                .disabled(disabled)
                .focus(focus)
                .on_click(move |_, _, _| runs.set(runs.get() + 1))
                .into_any_element()
        };
        layers::panel(cx)
            .w(px(200.))
            .child(item("on", &self.on, false))
            .child(item("off", &self.off, true))
            .child(div().debug_selector(|| "note".into()).child("A note"))
    }
}

/// Why this matters: a menu's unavailable commands keep their place in arrow order, so with several of them a keyboard
/// user who saw no ring there could not tell where they were, or that they had left the last command (R-QA2VK). A fill
/// would say that Enter runs it (R-9GM3R).
///
/// Specified: Down onto an unavailable command draws the ring around it in the accent color at full strength, no wider
/// than the command, and gives the command no fill of any color; Enter runs nothing. A press beside the commands, which
/// leaves focus there, takes the ring away. On the available command the ring is drawn as before, in the color for the
/// fill, on the fill.
#[gpui::test]
fn an_unavailable_item_under_the_keyboard_shows_a_ring_and_no_fill(cx: &mut TestAppContext) {
    let anchor: Rc<RefCell<Option<Anchor>>> = Rc::default();
    let out = anchor.clone();
    let cx = open(cx, move |window, cx| {
        anchor_element("opener", &out, window, cx).into_any_element()
    });
    let anchor = anchor.borrow().clone().expect("the anchor was drawn");
    let (on, off, runs) = (handle(cx), handle(cx), Rc::new(Cell::new(0)));
    cx.update(|window, cx| {
        let view = cx.new(|_| TwoItems {
            on: on.clone(),
            off: off.clone(),
            runs: runs.clone(),
        });
        let menu = Popover::menu(view, cx.focus_handle(), anchor, on.clone());
        layers::open_popover(menu, &Mark::take(cx), window, cx)
    })
    .expect("the menu opened");
    settle(cx);
    // The fill and the edge color painted in exactly the box of the element `id`. Not a search for the accent fill: an
    // unavailable command is at half opacity, so a wrong fill there would not be recorded as that color.
    let look = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let drawn = bounds(cx, id);
        let (scale, boxes) = cx.update(|window, _| (window.scale_factor(), painted_boxes(window)));
        let own = boxes.iter().filter(|b| b.bounds == drawn.scale(scale));
        let fill = own.clone().find_map(|b| b.fill);
        (
            fill,
            own.clone().find_map(|b| b.edges).map(|(edge, _)| edge),
        )
    };
    let palette = cx.update(|_, cx| theme::palette(cx));

    keys(cx, "down");
    assert!(
        focused(cx, &off),
        "the premise: Down reached the unavailable item"
    );
    let (ring, item) = (bounds(cx, "off-ring"), bounds(cx, "off"));
    assert!(
        ring.is_contained_within(&item),
        "{ring:?} stays on {item:?}"
    );
    assert_eq!(look(cx, "off").0, None, "it does not look chosen");
    assert_eq!(look(cx, "off-ring").1, Some(theme::color(palette.accent)));
    keys(cx, "enter");
    assert_eq!(runs.get(), 0);

    click(cx, "note");
    assert!(focused(cx, &off), "the premise: the press left focus alone");
    assert!(!drawn(cx, "off-ring"), "a press puts the ring away");

    keys(cx, "up");
    assert!(focused(cx, &on));
    let fill = Background::from(theme::color(palette.accent_fill));
    assert_eq!(look(cx, "on").0, Some(fill));
    assert_eq!(look(cx, "on-ring").1, Some(theme::color(palette.on_fill)));
}

/// A dimmed command is read like any other unless it reports its state, so a screen reader's user chooses it and
/// nothing happens. Specified: an unavailable item reports that it is, a checked one included, and an available item
/// does not.
#[gpui::test]
fn an_unavailable_item_says_so(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        let item = |id: &'static str, role| {
            MenuItem::new(
                id,
                Icon::Adjust,
                "Rename",
                HoverHelp::tooltip("Rename it"),
                role,
            )
        };
        div()
            .w(px(240.))
            .child(item("available", Role::MenuItem))
            .child(item("unavailable", Role::MenuItem).disabled(true))
            .child(
                item("checked", Role::MenuItemRadio)
                    .checked(true)
                    .disabled(true),
            )
            .into_any_element()
    });
    assert!(!reports_unavailable(cx, "available"));
    assert!(reports_unavailable(cx, "unavailable"));
    assert!(reports_unavailable(cx, "checked"));
}
