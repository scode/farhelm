//! The setting under the pointer and the setting with keyboard focus are independent.
//! A preview reads the same catalog as the slash menu, but never moves focus or
//! borrows the draft to ask for choices. Promotion replaces the whole layer so a
//! preview's pending press cannot reach a keyboard menu.

use super::*;
use crate::layers::{self, Anchor, LayerId, Popover};
use gpui::{AppContext as _, ClickEvent, WeakEntity};
use slash::Builtin;

const DWELL: Duration = Duration::from_millis(300);

/// A single position in the Tab order. Only the setting at that position
/// tracks the handle. Left and Right transfer it with the next paint.
pub(super) struct Controls {
    focus: FocusHandle,
    fields: Vec<Builtin>,
    selected: Option<Builtin>,
    area: Option<Anchor>,
    anchors: [Option<Anchor>; 3],
    /// A single move can enter the panel before the strip reports its leave.
    hovered: Option<(Builtin, bool)>,
    dismissed: Rc<Cell<Option<Builtin>>>,
    /// Editor selection uses raw mouse moves, outside GPUI's drag state.
    dragging: Rc<Cell<bool>>,
    deadline: Option<ticker::Deadline>,
    opening: Option<Opening>,
}

/// One attachment and one stable set of actions. Marks can change without
/// invalidating the keyboard position or resorting rows under the pointer.
struct Opening {
    layer: LayerId,
    anchor: Anchor,
    command: Builtin,
    connection: u64,
    showing: u64,
    focused: bool,
    panel: Entity<Panel>,
    _closed: Option<Subscription>,
}

/// The settings and their choices answer to Tab even when macOS limits it to fields and popups. Picking one
/// throws nothing away.
fn keyboard_choice() -> focus::ButtonFocus {
    focus::ButtonFocus {
        always_tab: true,
        ..Default::default()
    }
}

fn slot(command: Builtin) -> usize {
    match command {
        Builtin::Model => 0,
        Builtin::Effort => 1,
        Builtin::Permission => 2,
        Builtin::Clear | Builtin::Compact => unreachable!(),
    }
}

impl Controls {
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(true),
            fields: Vec::new(),
            selected: None,
            area: None,
            anchors: [None, None, None],
            hovered: None,
            dismissed: Rc::default(),
            dragging: Rc::default(),
            deadline: None,
            opening: None,
        }
    }

    /// The actual pair paints later than the transcript. Give the handle its
    /// Tab position beside the transcript's own stop in the meantime.
    pub(super) fn tab_position(&self) -> Option<impl IntoElement + use<>> {
        self.selected
            .filter(|c| self.fields.contains(c))
            .map(|_| focus::tab_position(&self.focus))
    }

    /// Follow the upper edge of the entire prompt area. A new activity
    /// line or an incoming question can move that edge during prepaint.
    pub(super) fn track(&mut self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let area = Anchor::for_element("setting-area", window, cx).capped_to_room_above(px(64.));
        let track = area.track();
        let dragging = self.dragging.clone();
        self.area = Some(area);
        // Capture before hover listeners run. A single move may cross
        // straight into a second setting, bypassing the dwell timer.
        div().absolute().size_full().child(track).child(canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, _| {
                    if phase == gpui::DispatchPhase::Capture {
                        dragging.set(event.pressed_button.is_some());
                    }
                });
            },
        ))
    }

    pub(super) fn targets(&self, cx: &Context<DirectAgentView>) -> Targets {
        Targets {
            owner: cx.weak_entity(),
            focus: self.focus.clone(),
            selected: self.selected,
            fields: self.fields.clone(),
            active: self.opening.as_ref().map(|m| m.command),
            expanded: self
                .opening
                .as_ref()
                .filter(|m| m.focused)
                .map(|m| m.command),
            anchors: self.anchors.clone(),
        }
    }
}

/// Only the strip's rendering needs these handles. Retaining the whole
/// view here would keep a departed session alive through its handlers.
pub(super) struct Targets {
    owner: WeakEntity<DirectAgentView>,
    focus: FocusHandle,
    selected: Option<Builtin>,
    fields: Vec<Builtin>,
    active: Option<Builtin>,
    expanded: Option<Builtin>,
    anchors: [Option<Anchor>; 3],
}

impl Targets {
    /// The ribbon paints the highlight behind the words and their chevrons.
    /// A focused segment gets a thicker edge even with no preview open.
    pub(super) fn highlight(&self, command: Option<Builtin>, window: &Window) -> Option<Pixels> {
        let command = command.filter(|field| self.fields.contains(field))?;
        if self.selected == Some(command) && self.focus.is_focused(window) {
            Some(px(3.))
        } else {
            (self.active == Some(command)).then_some(px(2.))
        }
    }

    /// Keep the label, clipped value and timing cue in one hit box. A click
    /// leaves the editor focused until a focus-taking menu actually opens.
    pub(super) fn bind(
        &self,
        pair: gpui::Stateful<gpui::Div>,
        command: Option<Builtin>,
    ) -> AnyElement {
        let Some(command) = command else {
            return pair.into_any_element();
        };
        if !self.fields.contains(&command) {
            return pair.into_any_element();
        }
        let hover = self.owner.clone();
        let press = self.owner.clone();
        let key = self.owner.clone();
        let selected = self.selected == Some(command);
        let pair = pair
            .role(Role::Button)
            .aria_expanded(self.expanded == Some(command))
            .cursor_pointer()
            .when_some(self.anchors[slot(command)].as_ref(), |el, a| {
                el.child(a.track())
            })
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |inside, window, cx| {
                let _ = hover.update(cx, |v, cx| {
                    v.setting_hover(command, *inside, false, window, cx)
                });
            })
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default());
        let pair = crate::components::activate_on_click(
            pair,
            Some(Rc::new(move |event, window, cx| {
                if matches!(event,ClickEvent::Mouse(m) if m.down.click_count==1) {
                    let _ = press.update(cx, |v, cx| v.show_setting(command, true, window, cx));
                }
            })),
        );
        if !selected {
            return pair.into_any_element();
        }
        // GPUI updates both this copy and the shared entry. Track the
        // painted button without adding a second stop, then restore the
        // entry used by tab_position before the transcript.
        let handle = self.focus.clone().tab_stop(false);
        let pair = focus::track_button(pair, &handle, OnPress::KeepControl, keyboard_choice());
        self.focus.clone().tab_stop(true);
        pair.on_key_down(move |event, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            let k = event.keystroke.key.as_str();
            if !matches!(k, "left" | "right") && !crate::components::activates_a_button(event) {
                return;
            }
            cx.stop_propagation();
            let _ = key.update(cx, |v, cx| {
                let controls = &mut v.settings_menu;
                if !controls.fields.contains(&command) {
                    return;
                }
                if matches!(k, "left" | "right") {
                    let count = controls.fields.len();
                    let step = if k == "left" { count - 1 } else { 1 };
                    if let Some(i) = controls.fields.iter().position(|field| *field == command) {
                        controls.selected = Some(controls.fields[(i + step) % count]);
                    }
                    v.close_settings(false, window, cx);
                    cx.notify();
                } else {
                    v.show_setting(command, true, window, cx)
                }
            });
        })
        .into_any_element()
    }
}

impl DirectAgentView {
    /// A request owns the space over the editor from its first frame.
    /// A reconnect with identical labels still retires the old actions.
    fn settings_available(&self, window: &Window, cx: &App) -> bool {
        self.conversation_uncovered()
            && !self.compacting()
            && self.ready()
            && self.closed().is_none()
            && !self.dock_open()
            && !self.blocking_question()
            && self.transcript.ask().is_none()
            && !approval_card_open(cx)
            && !self.slash.is_open(window, cx)
            && !self.hidden
    }

    pub(super) fn sync_settings_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut fields = vec![];
        if self.settings_available(window, cx) {
            let meta = self.transcript.meta();
            let selection = slash::Selection::from_meta(meta, self.transcript.turn().is_none());
            for field in [Builtin::Model, Builtin::Effort, Builtin::Permission] {
                let present = match (field, selection) {
                    (Builtin::Permission, _) => meta.permissions.is_some(),
                    (Builtin::Effort, Some(pick)) => pick.effort.is_some(),
                    (Builtin::Model, Some(pick)) if pick.model.is_some() => true,
                    _ => slash::option_for(field, meta).is_some(),
                };
                if present {
                    self.settings_menu.anchors[slot(field)] = Some(Anchor::for_element(
                        format!("prompt-{}", field.name()),
                        window,
                        cx,
                    ));
                    fields.push(field);
                }
            }
        }
        let controls = &mut self.settings_menu;
        controls.fields = fields;
        if !controls.fields.is_empty()
            && !controls
                .selected
                .is_some_and(|field| controls.fields.contains(&field))
        {
            controls.selected = controls.fields.first().copied();
        }
        let Some(menu) = &controls.opening else {
            return;
        };
        if !controls.fields.contains(&menu.command)
            || self.connection != menu.connection
            || self.showing != menu.showing
            || menu.anchor.lacks_room_above(window)
            || !layers::is_open(menu.layer, window, cx)
        {
            self.close_settings(true, window, cx);
        } else {
            let panel = menu.panel.clone();
            let rows = slash::setting_rows(
                menu.command,
                self.transcript.meta(),
                self.transcript.turn().is_none(),
            );
            if panel.read(cx).rows != rows {
                if panel.read(cx).same_offers(&rows) {
                    panel.update(cx, |p, cx| {
                        p.rows = rows;
                        cx.notify()
                    });
                } else {
                    // The next draw retires the old handlers. Report a
                    // withdrawn press here since its release may never arrive.
                    let old = panel.read(cx);
                    if let Some((index, _)) = old.pressed
                        && !old.rows[index].offered(self.transcript.meta())
                    {
                        self.refusal = Some(ViewRefusal::Static(PICK_WITHDRAWN_TEXT));
                    }
                    self.close_settings(true, window, cx);
                }
            }
        }
    }

    fn close_settings(&mut self, automatic: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.settings_menu.deadline = None;
        if let Some(menu) = self.settings_menu.opening.take() {
            if automatic && menu.focused {
                layers::close_auto(menu.layer, window, cx)
            } else {
                layers::close(menu.layer, window, cx)
            }
            cx.notify();
        }
    }

    /// The leave deadline bridges the gap to the panel. Crossing directly
    /// to another setting skips the initial dwell. A late leave from the
    /// first target cannot cancel the second one's preview.
    fn setting_hover(
        &mut self,
        command: Builtin,
        inside: bool,
        panel: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .settings_menu
            .opening
            .as_ref()
            .is_some_and(|o| o.focused)
        {
            return;
        }
        if !panel && self.settings_menu.dismissed.get() == Some(command) {
            if inside {
                return;
            }
            if self.settings_menu.anchors[slot(command)]
                .as_ref()
                .and_then(Anchor::drawn_bounds)
                .is_none_or(|bounds| !bounds.contains(&window.mouse_position()))
            {
                self.settings_menu.dismissed.set(None);
            }
        }
        if !inside && self.settings_menu.hovered != Some((command, panel)) {
            return;
        }
        self.settings_menu.hovered = inside.then_some((command, panel));
        self.settings_menu.deadline = None;
        if inside && (panel || self.settings_menu.opening.is_some()) {
            if !panel {
                self.show_setting(command, false, window, cx)
            }
            return;
        }
        let owner = cx.weak_entity();
        let handle = window.window_handle();
        self.settings_menu.deadline = Some(ticker::after(DWELL, cx, move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = owner.update(cx, |view, cx| {
                    if inside {
                        view.show_setting(command, false, window, cx)
                    } else {
                        view.close_settings(false, window, cx)
                    }
                });
            });
        }));
    }

    fn show_setting(
        &mut self,
        command: Builtin,
        focused: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings_menu.deadline = None;
        if !self.settings_available(window, cx)
            || (!focused && (self.settings_menu.dragging.get() || !ticker::is_active(window, cx)))
            || !self.conversation_shown()
            || self.holds_on()
            || cx.has_active_drag()
            || !self.settings_menu.fields.contains(&command)
        {
            return;
        }
        if let Some(old) = &self.settings_menu.opening {
            if old.command == command && (!focused || old.focused) {
                if focused {
                    self.settings_menu.dismissed.set(Some(command));
                    self.close_settings(false, window, cx)
                }
                return;
            }
            self.close_settings(false, window, cx);
        }
        if layers::any_open(window, cx) {
            return;
        }
        let Some(area) = self.settings_menu.area.clone() else {
            return;
        };
        let Some(pair) = self.settings_menu.anchors[slot(command)].clone() else {
            return;
        };
        let Some(bounds) = pair.drawn_bounds() else {
            return;
        };
        if area.drawn_bounds().is_none() {
            return;
        };
        if !focused && !bounds.contains(&window.mouse_position()) {
            return;
        }
        let rows = slash::setting_rows(
            command,
            self.transcript.meta(),
            self.transcript.turn().is_none(),
        );
        let width = px(match command {
            Builtin::Model => 298.,
            Builtin::Effort => 252.,
            Builtin::Permission => 390.,
            Builtin::Clear | Builtin::Compact => unreachable!(),
        });
        let anchor = area.aligned_over(pair.clone(), self.scroll.clone(), width);
        if anchor.lacks_room_above(window) {
            return;
        }
        self.settings_menu.dismissed.set(None);
        let dismissed = self.settings_menu.dismissed.clone();
        let owner = cx.weak_entity();
        let panel = cx.new(|cx| Panel::new(owner.clone(), command, rows, focused, cx));
        let popover = if focused {
            self.settings_menu.selected = Some(command);
            Popover::menu(
                panel.clone(),
                cx.focus_handle(),
                anchor.clone(),
                panel.read(cx).start(),
            )
            .guards_auto_close()
        } else {
            Popover::floating(panel.clone(), cx.focus_handle(), anchor.clone())
        }
        .on_dismiss(Rc::new(move |window, _| {
            // Only latch an Escape over the target itself. When the
            // pointer is already elsewhere its next entry is a fresh visit.
            if pair
                .drawn_bounds()
                .is_some_and(|b| b.contains(&window.mouse_position()))
            {
                dismissed.set(Some(command));
            }
            layers::Dismissal::Close
        }));
        let Some(layer) = layers::open_popover(popover, &focus::Mark::take(cx), window, cx) else {
            return;
        };
        let closed = layers::when_closed(layer, window, cx, move |_, cx| {
            let _ = owner.update(cx, |v, cx| {
                if v.settings_menu
                    .opening
                    .as_ref()
                    .is_some_and(|o| o.layer == layer)
                {
                    v.settings_menu.opening = None;
                    v.settings_menu.deadline = None;
                    cx.notify();
                }
            });
        });
        self.settings_menu.opening = Some(Opening {
            layer,
            anchor,
            connection: self.connection,
            showing: self.showing,
            command,
            focused,
            panel,
            _closed: closed,
        });
        cx.notify();
    }
}

/// The geometry a press must see unchanged until release.
#[derive(PartialEq)]
struct Placement {
    viewport: Bounds<Pixels>,
    offset: Point<Pixels>,
    rows: Vec<Option<Bounds<Pixels>>>,
}

impl Placement {
    /// A wrapped name can move its neighbors without resizing the panel.
    /// Recording each row also rules out a scroll away and back during a
    /// press, since ActionFrame retires the previous presentation on change.
    fn read(scroll: &ScrollHandle, count: usize) -> Self {
        Self {
            viewport: scroll.bounds(),
            offset: scroll.offset(),
            rows: (1..=count).map(|i| scroll.bounds_for_item(i)).collect(),
        }
    }
}

/// A panel's actions belong to one opening, including its pointer and
/// keyboard handlers that may outlive the last frame of that opening.
struct Panel {
    owner: WeakEntity<DirectAgentView>,
    command: Builtin,
    rows: Vec<Entry>,
    stops: Vec<FocusHandle>,
    scroll: ScrollHandle,
    frame: Rc<RefCell<ActionFrame<Placement>>>,
    /// An arrow can move focus without changing the layout. Geometry
    /// alone cannot tell whether the user saw this highlight.
    shown_focus: Rc<Cell<Option<usize>>>,
    pressed: Option<(usize, Point<Pixels>)>,
    last_bottom: Rc<Cell<Option<Pixels>>>,
    moved: Rc<Cell<Option<Instant>>>,
}

impl Panel {
    fn new(
        owner: WeakEntity<DirectAgentView>,
        command: Builtin,
        rows: Vec<Entry>,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let stops = if focused {
            (0..rows.len().max(1))
                .map(|_| cx.focus_handle().tab_stop(true))
                .collect()
        } else {
            vec![]
        };
        let panel = Self {
            owner,
            command,
            rows,
            stops,
            scroll: ScrollHandle::new(),
            frame: Rc::default(),
            shown_focus: Rc::default(),
            pressed: None,
            last_bottom: Rc::default(),
            moved: Rc::default(),
        };
        if !panel.rows.is_empty() {
            panel.scroll.scroll_to_item(panel.initial() + 1);
        }
        panel
    }

    /// Never move a row under a press merely to put the new pick first.
    fn same_offers(&self, rows: &[Entry]) -> bool {
        rows.len() == self.rows.len()
            && rows
                .iter()
                .zip(&self.rows)
                .all(|(a, b)| a.same_action(b) || a.same_disabled(b))
    }

    fn initial(&self) -> usize {
        self.rows
            .iter()
            .position(|r| {
                matches!(
                    r,
                    Entry::Choice {
                        selection: Some(_),
                        ..
                    }
                )
            })
            .or_else(|| {
                self.rows
                    .iter()
                    .position(|r| matches!(r, Entry::Choice { active: true, .. }))
            })
            .unwrap_or(0)
    }

    fn start(&self) -> FocusHandle {
        self.stops[self.initial()].clone()
    }

    /// A held press cannot follow a scroll or a moving activity line. Like
    /// slash rows, an ordinary setting can be picked at its top. For
    /// permissions the entire warning must fit before activation.
    fn visible(&self, index: usize, cx: &App) -> bool {
        let scroll = &self.scroll;
        let viewport = scroll.bounds();
        let offset = scroll.offset();
        let Some(row) = scroll.bounds_for_item(index + 1) else {
            return false;
        };
        let top = row.top() + offset.y;
        self.frame.borrow().current().is_some_and(|f| {
            f.shown_before_press(cx) == Some(&Placement::read(scroll, self.rows.len()))
        }) && self.moved.get().is_none_or(|at| {
            cx.background_executor().now().saturating_duration_since(at) >= ASK_GUARD
        }) && top >= viewport.top() - px(0.5)
            && (row.bottom() + offset.y <= viewport.bottom() + px(0.5)
                || (self.command != Builtin::Permission
                    && row.size.height > viewport.size.height
                    && top < viewport.bottom()))
    }

    /// Check the opening, attachment and live choice again, even for a
    /// keyboard activation. The last paint can be older than a reconnect.
    fn pick(&mut self, index: usize, pointer: bool, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity();
        let row = self.rows[index].clone();
        if self.command == Builtin::Permission
            && (!self.visible(index, cx) || (!pointer && self.shown_focus.get() != Some(index)))
        {
            self.scroll.scroll_to_item(index + 1);
            cx.notify();
            return;
        }
        let _ = self.owner.update(cx, |v, cx| {
            let Some(menu) = &v.settings_menu.opening else {
                return;
            };
            if menu.panel != this
                || layers::top_layer(window, cx) != Some(menu.layer)
                || menu.connection != v.connection
                || menu.showing != v.showing
                || !v.settings_available(window, cx)
                || !v.conversation_shown()
            {
                return;
            }
            // Once the panel disappears a second click lands on the
            // transcript. Its existing guard owns the rest of this sequence.
            if pointer {
                v.links.message_presses().dismissed_by_pointer(cx);
            }
            if !row.offered(v.transcript.meta()) {
                // Slash cleanup retires its own note when the draft has no
                // command. A strip pick has no draft to keep that note alive.
                v.refusal = Some(ViewRefusal::Static(PICK_WITHDRAWN_TEXT));
                v.close_settings(true, window, cx);
                return;
            }
            let run = row.run(v.transcript.meta());
            let mark = focus::Mark::take(cx);
            v.close_settings(false, window, cx);
            let sent = match run {
                Run::Permission { binding, id } => {
                    v.change_permission(binding, Some(id), false, window, cx)
                }
                Run::Refuse(reason @ slash::Refusal::PermissionUnavailable(_)) => {
                    v.refusal = Some(ViewRefusal::Slash(reason));
                    cx.notify();
                    false
                }
                Run::SetConfig { option_id, value } => v.dispatch_command(
                    Some(DirectAgentInput::SetConfigOption { option_id, value }),
                    cx,
                ),
                _ => {
                    v.refusal = Some(ViewRefusal::Static(PICK_WITHDRAWN_TEXT));
                    cx.notify();
                    false
                }
            };
            if sent && let Some(editor) = v.composer_focus(cx) {
                focus::focus_control(&editor, &mark, window, cx)
            }
        });
    }

    /// Keep host strings in escaped runs. A duplicate display name needs
    /// its ID in the row, even if the two look identical after clipping.
    fn row(
        &self,
        index: usize,
        entry: &Entry,
        steers: bool,
        separate_current: bool,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let Entry::Choice {
            id,
            name,
            active,
            selection,
            ..
        } = entry
        else {
            unreachable!()
        };
        let palette = theme::palette(cx);
        let selected = self.stops.get(index);
        let lit = selected.is_some_and(|s| s.is_focused(window));
        let disabled = entry.permission_disabled();
        let key = format!("strip-{}", slash::row_id(entry));
        let label = HostSentence::new(format!("setting-label-{key}"));
        let duplicate = self
            .rows
            .iter()
            .enumerate()
            .any(|(i, row)| i != index && matches!(row,Entry::Choice{name:n,..} if n==name));
        let label = if let Some(words) = entry.permission_words(label.clone()) {
            words
        } else if duplicate || name.raw().trim().is_empty() {
            slash::choice_words(label, id, name)
        } else {
            label.host(name)
        };
        let (symbol, status, ink) = if *active && !separate_current {
            ("✓", if steers { "Current" } else { "Selected" }, palette.ok)
        } else if let Some(mark) = selection {
            (
                "→",
                match *mark {
                    "next turn" => "Next turn",
                    "checking" => "Checking",
                    "unconfirmed" => "Unconfirmed",
                    "pending" => "Pending",
                    other => other,
                },
                palette.warn,
            )
        } else {
            ("", "", palette.fg_0)
        };
        let row = div()
            .id(ElementId::Name(key.into()))
            .debug_selector(move || format!("prompt-setting-choice-{index}"))
            .role(Role::MenuItem)
            .aria_label(if status.is_empty() {
                label.clone().accessible_name()
            } else {
                label.clone().text(" · ").text(status).accessible_name()
            })
            .flex()
            .flex_row()
            .flex_none()
            .items_center()
            .gap(px(7.))
            .px(px(7.))
            .py(px(6.))
            .text_size(px(12.))
            .line_height(px(17.))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .rounded(px(5.))
            .aria_disabled(disabled)
            .when(disabled, |r| r.opacity(0.65))
            .when(!disabled, |r| {
                r.cursor_pointer()
                    .when(lit, |r| r.bg(theme::color(palette.control_hover)))
                    .hover(|r| r.bg(theme::color(palette.control_hover)))
            })
            .map(|row| {
                if let Some(content) = entry.permission_content(palette, false) {
                    return row.child(content);
                }
                row.child(
                    div()
                        .flex_none()
                        .w(px(14.))
                        .text_color(theme::color(ink))
                        .child(symbol),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .font_family(TERMINAL_FONT)
                        .child(label.named_by_parent()),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(11.))
                        .text_color(theme::color(ink))
                        .child(status),
                )
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |panel, event: &MouseDownEvent, window, cx| {
                    window.prevent_default();
                    panel.pressed = (event.click_count == 1 && panel.visible(index, cx))
                        .then_some((index, event.position));
                }),
            );
        // Keep the focus stop for Escape and keyboard scrolling while the
        // choices explain a temporary refusal. A press cannot activate them.
        if disabled {
            return row
                .when_some(selected, |r, stop| {
                    focus::track_button(r, stop, OnPress::KeepControl, keyboard_choice())
                })
                .into_any_element();
        }
        let row = crate::components::activate_on_click(
            row,
            Some(Rc::new(cx.listener(
                move |panel, event: &ClickEvent, window, cx| {
                    if let ClickEvent::Mouse(m) = event
                        && panel.pressed.take() == Some((index, m.down.position))
                        && panel.visible(index, cx)
                    {
                        panel.pick(index, true, window, cx)
                    }
                },
            ))),
        );
        let Some(stop) = selected else {
            return row.into_any_element();
        };
        let highlight = stop.clone();
        focus::track_button(row, stop, OnPress::KeepControl, keyboard_choice())
            .on_mouse_move(move |e, window, cx| {
                if e.pressed_button.is_none()
                    && !cx.has_active_drag()
                    && layers::prepare_menu_hover(&highlight, window, cx)
                {
                    focus::highlight(&highlight, window, cx)
                }
            })
            .on_key_down(cx.listener(move |panel, event: &KeyDownEvent, window, cx| {
                if crate::components::activates_a_button(event) {
                    cx.stop_propagation();
                    if focus::menu_highlight_shown(window, cx) {
                        panel.pick(index, false, window, cx);
                    }
                }
            }))
            .into_any_element()
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(owner) = self.owner.upgrade() else {
            return div().into_any_element();
        };
        let v = owner.read(cx);
        let meta = v.transcript.meta();
        let steers = v.steers();
        let header = match self.command {
            Builtin::Permission => {
                HostSentence::new("prompt-setting-title").text(slash::permission_title(v.agent))
            }
            Builtin::Model => HostSentence::new("prompt-setting-title")
                .text("Model · ")
                .text(v.agent.short_name().unwrap_or("Agent")),
            Builtin::Effort => {
                let option = slash::option_for(Builtin::Model, meta);
                // The current model may be a turn-only reroute. During
                // work only an explicit pending model identifies the list
                // for the next turn. An unverified attempt proves neither.
                let id = option.and_then(|model| {
                    if steers && (v.transcript.turn().is_some() || meta.unverified.is_some()) {
                        model.pending.as_deref()
                    } else {
                        Some(model.pending.as_deref().unwrap_or(&model.current))
                    }
                });
                let title = HostSentence::new("prompt-setting-title").text("Effort");
                if let Some(id) = id {
                    title
                        .text(" · ")
                        .host(&prompt_strip::choice_label(option, id))
                } else {
                    title
                }
            }
            _ => unreachable!(),
        };
        // Equal effort IDs on two different models are not a confirmed
        // choice on the new model. Name the current pair outside the rows
        // so the arrow still identifies a pending effort with that same ID.
        let separate_current = self.command == Builtin::Effort
            && meta.unverified.is_none()
            && slash::option_for(Builtin::Model, meta).is_some_and(|model| {
                model
                    .pending
                    .as_ref()
                    .is_some_and(|next| next != &model.current)
            });
        let mut hint = if self.rows.is_empty() && v.agent.restart_for_settings() {
            String::from(super::RESTART_FOR_SETTINGS)
        } else if self.rows.is_empty() {
            String::from("No choices are available for this setting.")
        } else {
            format!(
                "In an empty prompt, type /{} and press Enter.",
                self.command.name()
            )
        };
        if steers && !self.rows.is_empty() {
            hint.push_str(" Steering keeps the current settings. Your pick applies to the next new turn, including a queued prompt. Restart or a successful /clear discards an unsent pick.")
        }
        let mut note = match (self.command, meta.permissions.as_deref()) {
            (Builtin::Permission, Some(offer)) => slash::permission_note(offer),
            _ => HostSentence::new("prompt-setting-help").text(hint),
        };
        if !separate_current
            && meta.unverified.is_none()
            && let Some(option) = slash::option_for(self.command, meta)
            && !option.choices.iter().any(|c| c.id == option.current)
        {
            note = note
                .text(" Current: ")
                .host(&HostText::from_host(option.current.as_str()))
                .text(".");
        }
        let palette = theme::palette(cx);
        let field = self.command;
        let hover = self.owner.clone();
        let scroll = self.scroll.clone();
        let frame = self.frame.clone();
        let bottom = self.last_bottom.clone();
        let moved = self.moved.clone();
        let count = self.rows.len();
        if field == Builtin::Permission {
            let focus = self.stops.iter().position(|stop| stop.is_focused(window));
            let shown = self.shown_focus.clone();
            crate::prompt::when_shown(window, move |_, _| shown.set(focus));
        }
        let list = layers::surface(cx)
            .on_children_prepainted(move |_, window, _| {
                let placement = Placement::read(&scroll, count);
                let edge = placement.viewport.bottom();
                frame.borrow_mut().capture(placement, (), window);
                let bottom = bottom.clone();
                let moved = moved.clone();
                crate::prompt::when_shown(window, move |_, cx| {
                    if let Some(old) = bottom.replace(Some(edge))
                        && (old - edge).abs() > px(0.5)
                    {
                        moved.set(Some(cx.background_executor().now()))
                    }
                });
            })
            .id("prompt-setting-menu")
            .debug_selector(|| "prompt-setting-menu".into())
            .role(Role::Menu)
            .aria_label(header.accessible_name())
            .key_context(actions::MENU_CONTEXT)
            .flex()
            .flex_col()
            .min_h(px(0.))
            .flex_shrink(1.)
            .w_full()
            .max_h(px(460.))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .p(px(12.))
            .when(palette.dark, |el| el.bg(theme::color(palette.bg_1)))
            .rounded(px(8.))
            .text_size(px(13.))
            .line_height(px(18.))
            .text_color(theme::color(palette.fg_0))
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |inside, window, cx| {
                let _ = hover.update(cx, |v, cx| {
                    v.setting_hover(field, *inside, true, window, cx)
                });
            })
            .child(
                div()
                    .flex_none()
                    .pb(px(6.))
                    .px(px(7.))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(theme::color(palette.fg_0))
                    .child(header)
                    .when(
                        field == Builtin::Permission
                            && meta
                                .permissions
                                .as_ref()
                                .is_some_and(|offer| offer.summary.launch_bypass),
                        |title| title.child(slash::bypass_warning(palette)),
                    )
                    .when(separate_current, |title| {
                        title.child(
                            div()
                                .mt(px(5.))
                                .text_size(px(12.))
                                .font_weight(gpui::FontWeight::NORMAL)
                                .text_color(theme::color(palette.fg_dim))
                                .child(slash::with_current(
                                    HostSentence::new("setting-current"),
                                    meta,
                                )),
                        )
                    }),
            )
            .children(
                self.rows
                    .iter()
                    .enumerate()
                    .map(|(i, row)| self.row(i, row, steers, separate_current, window, cx)),
            )
            .child(
                div()
                    .flex_none()
                    .id("setting-menu-note")
                    .when(field == Builtin::Permission, |d| {
                        d.text_size(theme::metrics::TEXT_SM)
                    })
                    .mt(px(8.))
                    .px(px(7.))
                    .pt(px(9.))
                    .border_t_1()
                    .border_color(theme::color(palette.border))
                    .text_color(theme::color(
                        if field == Builtin::Permission
                            && meta
                                .permissions
                                .as_deref()
                                .is_some_and(slash::warn_about_permissions)
                        {
                            palette.warn
                        } else {
                            palette.fg_dim
                        },
                    ))
                    .child(note)
                    .when(
                        field == Builtin::Permission
                            && meta.permissions.as_ref().is_some_and(|offer| {
                                slash::permission_available(offer) && !offer.choices.is_empty()
                            }),
                        |d| {
                            d.child(slash::permission_keys(
                                palette,
                                None,
                                !self.stops.is_empty(),
                            ))
                        },
                    ),
            );
        if self.rows.is_empty()
            && let Some(stop) = self.stops.first()
        {
            return crate::components::setting_entrance(scroll_stop_on(
                list,
                &"prompt-settings-explanation".into(),
                stop,
                &self.scroll,
                Role::Region,
                "Setting unavailable".into(),
                Ring::default(),
                window,
                cx,
            ));
        }
        if self.stops.is_empty() {
            return crate::components::setting_entrance(list);
        }
        // Page keys scroll the note independently. The focus coordinator
        // needs the same region to reveal a row reached with the arrows.
        let list = crate::components::scroll_from_controls(list, &self.scroll);
        let region = focus::scroll_region(list, &self.scroll);
        crate::components::setting_entrance(
            div().flex().flex_col().min_h(px(0.)).w_full().child(region),
        )
    }
}
