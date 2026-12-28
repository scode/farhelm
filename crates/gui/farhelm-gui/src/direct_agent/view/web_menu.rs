//! A Markdown web label's menu supplies its own disclosure. The menu and the commands under
//! it stay the same for its lifetime, including when the session's locality becomes known.
//! The shared menu handles focus and key order. Only activation can have to wait, since GPUI
//! draws a menu to dispatch an early key before the window has shown the destination.

use std::rc::Rc;

use farhelm_grid_model::LinkDisclosure;
use gpui::{
    AnyElement, App, AppContext as _, AvailableSpace, ClickEvent, Context, FocusHandle,
    InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent, ParentElement as _, Pixels,
    Point, Render, StatefulInteractiveElement as _, Styled as _, Task, Window, div, px, size,
};

use crate::assets::Icon;
use crate::components::{HelpClearance, HoverHelp, MenuItem, Role, menu_separator};
use crate::desktop::linux_title_bar::content_area;
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText};
use crate::layers::{self, Anchor, LayerId, Popover};
use crate::terminal::disclosure::{self, DisclosureView, Drawn, Hidden};
use crate::terminal::tunnels::Destination;
use crate::{prompt, theme, ticker};

/// The panel's border and a bit of its padding, which hold no words or commands. The help
/// beside a command points at it with a notch that ends on the border. Without this
/// allowance the help would count as cover, and a click after a short rest would do nothing.
const EDGE: Pixels = px(2.);

/// The explicit route survives any change to the modifiers after the menu opened.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Copy,
    Local,
    Tunnel,
}

impl Choice {
    /// A remote loopback URL names a service on two different machines. Name the local one
    /// on the command itself even if there is no tunnel to offer.
    ///
    /// A long address can make the menu as wide as the window. Help then has nowhere to go
    /// but over the menu, which would stop every command (R-PKRA3). `clearance` is the whole
    /// menu, so that help stays away. Its words are on the command already.
    fn item(self, remote: bool, clearance: &Rc<HelpClearance>) -> MenuItem {
        let (id, icon, label, help) = match self {
            Self::Copy => (
                "web-menu-copy",
                Icon::Clipboard,
                "Copy link",
                "Copy the full web address",
            ),
            Self::Local => (
                "web-menu-local",
                Icon::External,
                if remote {
                    "Open in browser on this Mac"
                } else {
                    "Open in browser"
                },
                if remote {
                    "Open on this Mac without a tunnel"
                } else {
                    "Open the address in your default browser"
                },
            ),
            Self::Tunnel => (
                "web-menu-tunnel",
                Icon::Tunnel,
                "Tunnel and open",
                "Open this remote port in your browser through a tunnel",
            ),
        };
        let hover = HoverHelp::tooltip(help).avoiding(Some(clearance.clone()));
        MenuItem::new(id, icon, label, hover, Role::MenuItem).description(help)
    }
}

type Activate = Box<dyn Fn(LayerId, Choice, &mut Window, &mut App)>;

/// Open at the press using the caller's live anchor. The callback gets a choice only after
/// presentation. It still has to check the session, occurrence and route, and close the layer
/// before asking for tunnel consent.
pub(super) fn open(
    anchor: Anchor,
    disclosure: &LinkDisclosure,
    destination: &Destination,
    mark: Mark,
    activate: impl Fn(LayerId, Choice, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    let start = cx.focus_handle().tab_stop(true);
    let mut commands = vec![(Choice::Copy, start.clone())];
    if !matches!(destination, Destination::Unknown) {
        commands.push((Choice::Local, cx.focus_handle().tab_stop(true)));
    }
    if matches!(
        destination,
        Destination::Remote {
            tunnelable: true,
            ..
        }
    ) {
        commands.push((Choice::Tunnel, cx.focus_handle().tab_stop(true)));
    }
    let drawn = Drawn::default();
    let menu = cx.new(|_| WebMenu {
        layer: None,
        commands,
        remote: matches!(destination, Destination::Remote { .. }),
        // The menu needs the full hover warning. Make clear that its
        // click instructions refer to the label, not the commands below.
        disclosure: DisclosureView::new(
            disclosure,
            destination
                .clone()
                .hint()
                .map(|hint| hint.prepend_text("Clicking the link in chat\n")),
            drawn.clone(),
        ),
        address: HostSentence::new("web-menu-address")
            .host(&HostText::from_host(disclosure.target.as_str()))
            .accessible_name(),
        drawn,
        clearance: Rc::new(HelpClearance::always()),
        layout: None,
        pressed: None,
        first_frame: true,
        pending: None,
        dispatch: None,
        activate: Box::new(activate),
    });
    let layer = layers::open_popover(
        Popover::menu(menu.clone(), cx.focus_handle(), anchor, start).guards_auto_close(),
        &mark,
        window,
        cx,
    )?;
    menu.update(cx, |menu, _| menu.layer = Some(layer));
    Some(layer)
}

/// A wide address can need the whole window. Only when even that fails do we replace
/// the disclosure with a warning and remove the navigation commands.
#[derive(Clone, Copy)]
struct Layout {
    width: Pixels,
    warned_copy: bool,
}

/// Each layer owns its own witness and any key waiting for that witness. No command or
/// address is kept in GPUI element state, where reopening a menu could recover it.
struct WebMenu {
    layer: Option<LayerId>,
    commands: Vec<(Choice, FocusHandle)>,
    remote: bool,
    disclosure: DisclosureView,
    address: gpui::SharedString,
    drawn: Drawn,
    clearance: Rc<HelpClearance>,
    layout: Option<Layout>,
    pressed: Option<(Choice, Point<Pixels>)>,
    first_frame: bool,
    pending: Option<Choice>,
    dispatch: Option<Task<()>>,
    activate: Activate,
}

impl WebMenu {
    /// The menu's handlers can outlive dismissal until the next paint. A new menu with
    /// identical controls never inherits a press or a pending Enter.
    fn current(&self, window: &Window, cx: &App) -> Option<LayerId> {
        self.layer.filter(|&id| {
            layers::top_layer(window, cx) == Some(id) && ticker::is_active(window, cx)
        })
    }

    /// The key handler runs on the selected item, so remember the choice then. A later
    /// arrow or pointer move cannot redirect it. A mouse release needs its own witnessed
    /// press on this item, even if the menu has since reached the screen.
    fn choose(&mut self, choice: Choice, event: &ClickEvent, window: &mut Window, cx: &mut App) {
        let Some(id) = self.current(window, cx) else {
            return;
        };
        if self.pending.is_some() {
            return;
        }
        let visible = disclosure::visibility(&self.drawn, window, cx);
        match event {
            ClickEvent::Keyboard(_) if self.first_frame && visible == Err(Hidden::Unpresented) => {
                self.pending = Some(choice);
                return;
            }
            ClickEvent::Keyboard(_) => {}
            ClickEvent::Mouse(click)
                if self.pressed.take() == Some((choice, click.down.position))
                    && click.down.button == MouseButton::Left
                    && click.up.button == MouseButton::Left => {}
            ClickEvent::Mouse(_) | ClickEvent::Touch(_) => return,
        }
        if visible.is_ok() {
            (self.activate)(id, choice, window, cx);
        }
    }

    /// A next-frame callback runs *before* GPUI may redraw and present a replacement
    /// frame in the same request. Closing the menu in the callback (even via defer)
    /// could prevent its first appearance altogether. On the next foreground turn the
    /// whole frame, including any covering card, is available to the visibility check.
    fn presented(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.first_frame = false;
        if self.pending.is_none() {
            return;
        }
        self.dispatch = Some(cx.spawn_in(window, async move |menu, cx| {
            let _ = menu.update_in(cx, |menu, window, cx| {
                if let Some(choice) = menu.pending.take()
                    && let Some(id) = menu.current(window, cx)
                    && disclosure::visibility(&menu.drawn, window, cx).is_ok()
                {
                    (menu.activate)(id, choice, window, cx);
                }
            });
        }));
    }

    /// Measure the real controls, descriptions and all. The extra id keeps the trial
    /// layout's element state separate. Only the chosen layout gets painted.
    fn fit(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<Layout> {
        let area = content_area(window).size;
        let wide = area.width - px(8.);
        if wide <= px(0.) {
            return None;
        }
        let normal = wide.min(px(360.));
        let candidates = [
            Layout {
                width: normal,
                warned_copy: false,
            },
            Layout {
                width: wide,
                warned_copy: false,
            },
            Layout {
                width: normal,
                warned_copy: true,
            },
        ];
        candidates.into_iter().find(|&layout| {
            let mut panel = self.panel(layout, window, cx);
            let measured = window.with_id("web-menu-measure", |window| {
                panel.layout_as_root(
                    size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
                    window,
                    cx,
                )
            });
            measured.width <= area.width && measured.height <= area.height
        })
    }

    /// Both the full destination and the copy-only warning are part of the witnessed
    /// panel. A screen reader gets the whole address in either case.
    fn panel(&self, layout: Layout, window: &Window, cx: &Context<Self>) -> AnyElement {
        const WARNING: &str =
            "The full address won’t fit here. Copy link copies the entire address.";
        let header = if layout.warned_copy {
            div()
                .id("web-menu-warning")
                .debug_selector(|| "web-menu-warning".into())
                .role(Role::Label)
                .aria_label(WARNING)
                .aria_description(self.address.clone())
                .p(px(8.))
                .text_size(theme::metrics::TEXT_SM)
                .bg(theme::color(theme::palette(cx).danger_bg))
                .text_color(theme::color(theme::palette(cx).on_fill))
                .child(WARNING)
                .into_any_element()
        } else {
            self.disclosure.content(window, cx)
        };
        let commands = self
            .commands
            .iter()
            .filter(|(choice, _)| !layout.warned_copy || *choice == Choice::Copy)
            .map(|(choice, focus)| {
                let choice = *choice;
                let item = choice
                    .item(self.remote, &self.clearance)
                    .focus(focus)
                    .on_click(cx.listener(move |menu, event, window, cx| {
                        menu.choose(choice, event, window, cx)
                    }));
                div()
                    .capture_any_mouse_down(cx.listener(
                        move |menu, event: &MouseDownEvent, window, cx| {
                            menu.pressed = (event.button == MouseButton::Left
                                && event.click_count <= 1
                                && menu.current(window, cx).is_some()
                                && disclosure::visibility(&menu.drawn, window, cx).is_ok())
                            .then_some((choice, event.position));
                        },
                    ))
                    .child(item)
            });
        layers::panel(cx)
            .id("web-menu")
            .debug_selector(|| "web-menu".into())
            .w(layout.width)
            // Before the commands, whose help reads these bounds in the same frame.
            .children(self.clearance.track())
            .child(header)
            .child(menu_separator(cx))
            .child(
                div()
                    .id("web-menu-items")
                    .role(Role::Menu)
                    .aria_label("Link actions")
                    .children(commands),
            )
            .into_any_element()
    }
}

impl Render for WebMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Decide once, before the menu can receive any keys. A later resize must
        // never exchange an Open for a Copy under the user's pointer. If it clips
        // this layout, the witness refuses every choice until it fits again.
        let layout = if let Some(layout) = self.layout {
            layout
        } else {
            let Some(layout) = self.fit(window, cx) else {
                // Even the short warning would be hidden. Close as for a lost
                // subject so an early Enter cannot drop into the draft.
                if let Some(id) = self.layer {
                    window.defer(cx, move |window, cx| layers::close_auto(id, window, cx));
                }
                return div().into_any_element();
            };
            self.layout = Some(layout);
            let menu = cx.weak_entity();
            prompt::when_shown(window, move |window, cx| {
                let _ = menu.update(cx, |menu, cx| menu.presented(window, cx));
            });
            layout
        };
        // A cover in the last finished frame breaks a held press, even if this
        // repaint removes it and the next presentation restores visibility.
        if disclosure::visibility(&self.drawn, window, cx).is_err() {
            self.pressed = None;
        }
        disclosure::witnessed_inside(self.panel(layout, window, cx), EDGE, self.drawn.clone())
            .into_any_element()
    }
}
