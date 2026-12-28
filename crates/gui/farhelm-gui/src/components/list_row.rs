//! A list row's open control: the old stylesheet's `.session-row-open`, a button that fills its row edge to edge and
//! holds the row's lines instead of a text label.
//!
//! The old app drew each session row's body as one native button (real Enter and Space activation, focus, and one
//! accessible name for the row), with the row's lines as its content. This is that button. Its constructor takes the
//! label, hover help and role every control takes; the label is the accessible name, not drawn text, because the row
//! draws its own lines (a host's title among them, which only host text may draw). Its content is laid out as a column
//! of lines with the old 2-pixel gap and padding (6 pixels top and bottom, 12 on the left, none on the right).
//!
//! What it paints itself is only the interaction feedback: the old hover and focus fill (`--bg-2`, or one step up the
//! accent family, `--accent-fill-hover`, on the selected row, so hovering the selected row does not swallow its
//! selection), and the keyboard focus ring, which is drawn inside the edge (the old `outline-offset: -2px`) because the
//! button fills the sidebar's width and an outer ring would be clipped. The ring is the accent, except on the selected
//! row, where it takes the on-fill ink, as the old `.session-row.selected :focus-visible` did: an accent ring would
//! barely show on the selection's accent fill. The selected row's own solid fill belongs to the row around this
//! control, which also holds the row's other controls once they exist.
//!
//! Focus and activation follow [`super::Button`]: a tab stop tracked through the focus coordinator's click rule, and
//! activation on click or through the controls' shared key rule ([`super::activate_on_enter_or_space`]). Which row is
//! selected is the list's to tell assistive technology (on the list item around this control), not this control's.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement, IntoElement,
    MouseButton, MouseDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use super::{Handler, HoverHelp};
use crate::focus;
use crate::theme::{self, metrics};

type PressHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

/// The open control of one list row. See the module docs.
#[derive(IntoElement)]
pub struct ListRow {
    id: SharedString,
    label: SharedString,
    help: HoverHelp,
    role: Role,
    selected: bool,
    focus: Option<FocusHandle>,
    content_indent: Pixels,
    paint_hover_fill: bool,
    lines: Vec<AnyElement>,
    on_click: Option<Handler>,
    on_primary_press: Option<PressHandler>,
}

impl ListRow {
    /// A row control. `id` must be stable for the thing the row shows (a session's key, not its position), so its focus
    /// and tooltip follow the row when the list reorders; `label` is its accessible name; `role` is what assistive
    /// technology and the test bridge see.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        help: HoverHelp,
        role: Role,
    ) -> Self {
        ListRow {
            id: id.into(),
            label: label.into(),
            help,
            role,
            selected: false,
            focus: None,
            content_indent: px(0.),
            paint_hover_fill: true,
            lines: Vec::new(),
            on_click: None,
            on_primary_press: None,
        }
    }

    /// Whether this row is the selected one, which it hovers in the accent family rather than with the neutral fill and
    /// rings under keyboard focus in the on-fill ink rather than the accent (the module docs say why).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Use a tab stop owned by the list so it can focus this button even before the row is drawn.
    pub(crate) fn focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    /// Inset the lines while keeping the open control's hit area and focus ring on the whole row.
    pub fn content_indent(mut self, indent: Pixels) -> Self {
        self.content_indent = indent;
        self
    }

    /// Let the surrounding item's fill show through hover and keyboard focus while keeping the focus ring.
    pub fn paint_hover_fill(mut self, paint: bool) -> Self {
        self.paint_hover_fill = paint;
        self
    }

    /// Add one line of the row's content, below the lines before it.
    pub fn line(mut self, line: impl IntoElement) -> Self {
        self.lines.push(line.into_any_element());
        self
    }

    /// What activating the row does.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Observe a press on the row's own control, after its nested controls have had their turn. The row still
    /// tracks the native click, so the caller can let an ordinary press and release activate it normally.
    pub(crate) fn on_primary_press(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_primary_press = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for ListRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = theme::palette(cx);
        let focus = self.focus.unwrap_or_else(|| {
            focus::control_handle(
                ElementId::Name(format!("{}-focus", self.id).into()),
                window,
                cx,
            )
        });
        let ring = focus::shows_ring(&focus, window, cx);
        let (hover_fill, ring_color) = if self.selected {
            (palette.accent_fill_hover, palette.on_fill)
        } else {
            (palette.bg_2, palette.accent)
        };
        let (pad_y, pad_left) = metrics::ROW_PAD;
        let handler = self.on_click.clone();
        let key_handler = handler.clone();

        let mut row = div()
            .id(ElementId::Name(self.id.clone()))
            .relative()
            // Tests find a control by its id; this records nothing outside test builds.
            .debug_selector(|| self.id.to_string())
            .role(self.role)
            .aria_label(self.label.clone())
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.))
            .pt(pad_y)
            .pb(pad_y)
            .pl(pad_left + self.content_indent)
            .cursor_pointer()
            .when(self.paint_hover_fill, |row| {
                row.hover(move |style| style.bg(theme::color(hover_fill)))
            })
            .children(self.lines);
        if ring {
            row = row
                .when(self.paint_hover_fill, |row| {
                    row.bg(theme::color(hover_fill))
                })
                .child(super::focus_ring(px(0.).into(), ring_color));
        }
        let row = super::with_hover_help(row, &self.id, &self.help, true, Some(&focus), window, cx);
        let row = focus::track(row, &focus, focus::OnPress::Control);
        let row = match self.on_primary_press {
            Some(press) => row.on_mouse_down(MouseButton::Left, press),
            None => row,
        };
        super::activate_on_click(super::activate_on_enter_or_space(row, key_handler), handler)
    }
}
