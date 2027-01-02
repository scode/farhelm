//! A session row's actions menu: the ⋯ button at the end of the row, and the menu it opens beside itself.
//!
//! Ported from the old app's `list/row.rs` (the menu toggle, `menu_label`, `menu_header_summary_parts` and the
//! commands it offers), its `menu_panel.rs` (the flyout's placement and the toggle's keys), and the stylesheet's
//! `.session-row-menu` and `.session-row-menu-panel` rules at the reference commit. The menu is a popover of the layer
//! manager, anchored to its row's button through an [`Anchor`] kept under the session's key, so a menu opened from the
//! button moves with its session when the list reorders (one opened by a right press stays where it opened, below), and
//! any of them closes when the row is no longer drawn (R-ZQ9X6 and R-2805S).
//!
//! **It closes when its items change.** The menu redraws from the store while it is open, and an agent ending under it,
//! say, takes the seen item away and moves Delete over part of where Stop was. So the first draw records the items by
//! what the user picks them by ([`MenuFace`]), and a draw that would show others closes the menu instead
//! ([`RowMenu::unchanged`]; R-2805S). An update that leaves the items as they are, and where they are, leaves the menu
//! open. A group's menu does the same, since Ungroup would take the place of a Move down that goes.
//!
//! **Where it opens.** The anchor asks for the layer manager's beside placement ([`Anchor::beside`]): the menu's left
//! edge 10 pixels past the button's right edge and its top 4 pixels above the button's, the old flyout's
//! `session_menu_placement_style`. The button ends just inside the sidebar's edge, so the menu stands out over the
//! session pane rather than over the rows below its own, and a row near the window's bottom has its menu shifted up
//! to fit. The questions the commands ask open from the same anchor ([`SessionList::ask_about_row`]), so they stand
//! beside the row too.
//!
//! **Right-click.** A right press anywhere on a row or a live group header (a macOS Ctrl+click is one by the time GPUI
//! delivers it), or Shift+F10 while any control in it holds focus, opens the same menu as its ⋯ button, except on a
//! marked row among two or more marks (below) ([`SessionList::open_context_menu`]; R-0R196, R-0SXN6). The row's list
//! item takes both, so they reach it from the open control, the marks, the bell, the pin grip and the button alike. The
//! menu is still anchored to the row's ⋯ button, so it closes with its row, but a right press places it at the press
//! ([`Anchor::at_point`]), where it stays while the list shifts under it; Shift+F10 keeps the beside placement, which
//! moves with the row (R-ZQ9X6). Any row menu or marked menu still open closes first, so one press moves the menu to
//! another row. A menu opened this way has no opener of its own, since a right press moves no focus, so closing it
//! returns focus where it was before (usually the terminal), and a command chosen from it leaves focus there too rather
//! than on the button, as R-DK175 asks. With two or more marks shown, a right press or Shift+F10 on a marked row opens
//! the marked menu instead, at the press or beside the row, with the bar's lifecycle actions, while the row's ⋯ button
//! still opens the row's own menu ([`super::marking`]; R-3VDST).
//!
//! **It never outgrows the window.** The layer manager only shifts a popover, so a menu taller than the window's
//! content area would sit at the area's top and run past its bottom, out of reach. A row's menu can grow that tall:
//! the session's last refusal shows in it uncut, under the commands, and the helm's words can run long. So the panel
//! is capped at the content area's height less 16 pixels ([`crate::notices_bell::window_cap`], as the Help menu and the
//! notices panels are) and scrolls inside that, header and all, as the old panel did; the commands stay at its top and
//! the refusal is reached by scrolling. The old flyout kept its top at least 8 pixels down and its height at most the
//! room below that top less 8 (`menu_panel.rs`'s `session_menu_placement_style` at reference commit `24bc0580`); here
//! the cap does not depend on the menu's top, which the layer manager decides from the menu's measured height, and its
//! clamp puts the menu flush against the area's edge (its `Placement::Beside` docs), so the 16 pixels lie on one side.
//! The panel is a [`focus::scroll_region`], so Up, Down, Home, End and Tab bring the command they land on into view,
//! and so does opening: the command the menu opens on is scrolled into view once the menu is first drawn, which matters
//! when Up on the closed button opens an environment session's menu on its Delete, since that menu's two extra
//! commands make its commands alone taller than the cap in the smallest window.
//!
//! The menu's header is the shared [`MenuHeader`], which the host menu draws too: it names the session and says, in one
//! line, which agent it runs and its status. Below it come the commands, in a [`Role::Menu`] of their own, so the
//! header is not read out as one of them.
//!
//! **Which actions can run.** The menu chooses which commands to show. [`SessionAvailability`] decides whether
//! each lifecycle or launcher command is available and supplies its refusal. One frame binds those offers to the
//! row the user saw. [`Actionable::allows_action`] rechecks the chosen command before it opens a question, starts
//! a request or opens the launcher. In particular an offline host disables both kinds of Stop while the provider
//! can still suspend the environment.
//!
//! **Keys and the one highlight.** A click, Enter or Space on the closed button opens the menu on its first command,
//! Rename. Down opens it there too and Up on its last, Delete ([`toggle_arrow_keys`]). The open menu uses
//! [`layers::panel`] for navigation (R-D7J94). Each [`MenuItem`] handles pointer movement, so the arrows carry on
//! from the command the pointer last entered (R-9GM3R).
//!
//! A menu its button opened names the button ([`focus::ReturnTo::Control`]), and Escape and every command chosen from
//! it return focus to where it was before the menu opened (R-DK175, R-60DWB): to the button when the button held focus
//! then (reached with Tab, or clicked on Linux), and to whatever held focus before the click on macOS, where a click
//! leaves the button unfocused. The old app returned focus to the button on every platform (`RETURN_FOCUS`); the spec
//! no longer does. A context menu returns focus where it was too, and so do the commands chosen from it ("Right-click"
//! above). "Leaves focus on the menu's button" below means the button's own menu, opened while the button held focus.
//! When the button held focus but is no longer drawn, focus goes home.
//!
//! Rename comes first, as in the old app. Choosing it closes the menu, which leaves focus on the menu's button, and
//! opens the Rename editor ([`super::rename`]), which returns focus there when it closes. Its hover help names the
//! Rename shortcut on the open session's row only, the one row the shortcut acts on (R-JV4T2). Like Delete, it is
//! unavailable while the session has a request in flight.
//!
//! Right after Rename, in the same group with no separator between them, a live row offers Mark read or Mark unread,
//! whichever its seen state calls for ([`super::seen`]); a row that offers neither omits the item, so the commands
//! after it move up. Choosing it closes the menu, which leaves focus on the menu's button, and then sends the request.
//! In the same group come Pin to top (Pin in group for a member) or Unpin, then Move up and Move down where the row has a displayed pin that way
//! ([`super::pins`]), each closing the menu the same way before its request goes out, so focus stays on the moved row's
//! button. Mute follows the pin actions and opens its own duration menu. A muted row offers Unmute there and omits
//! the seen toggle, since the helm marks its current activity seen when the mute ends.
//!
//! After a separator come the launcher's two, Clone and Replace with…, in the old menu's group of "make a new
//! session from this one" commands, ahead of Replace. Choosing one closes the menu, which leaves focus on its button,
//! then opens the launcher on the row's session ([`launcher::entry::open_clone`],
//! [`launcher::entry::open_replace_with`]), which returns focus to the button when it closes. Both are unavailable
//! while the session's commands are refused (below), and while the launcher cannot open ([`launcher_wait`]: a launch
//! pending or a host change in flight), when their help and description say why. A press drawn a frame early opens
//! nothing: the entry points refuse while the launcher cannot open, and the click checks the refusal itself. The old
//! menu offered no Restart with, which the open session's header offers in its Restart menu
//! (`session_pane/header.rs`).
//!
//! Then come the lifecycle commands in the old menu's groups, each after a separator: Replace ([`super::replace`]),
//! Stop ([`super::stop`]) and Delete ([`super::delete`]), all three in the danger red. Choosing one closes the menu
//! before its question opens beside the same button (the old app turned the menu into the question; here the two are
//! separate layers, one after the other), or before its request goes out when it asks nothing. While that question is
//! open the button is inert: a click on it neither reopens the menu nor answers the question, and the question's own
//! Cancel, Escape or a press elsewhere is the way out. While the session has any request in flight, or the YOLO
//! question its Replace met or its interrupted card's Replace question is open, every command here is unavailable
//! ([`refused`]; R-DEXZZ: an open lifecycle confirmation or a pending request refuses another lifecycle action);
//! opening the session stays possible, and other sessions' menus are untouched. Replace also waits for a host change
//! ([`launch_wait`]). If the launch can't be copied, plain Replace points to Replace with so the user can edit it.
//! A refusal or a notice from the helm shows inside the menu as well as on the row, since the open
//! menu covers the row's own copy ([`super::outcome`]).
//!
//! **The button's reveal.** The button is drawn on every row but shows only while there is a reason to: the pointer is
//! over its row, any control in its row holds focus, the row is the open session's, or the button's own menu or
//! question is open. Otherwise it is transparent but still there to click and to reach with Tab. These are the old
//! `.session-row-menu` rules (`:hover`, `:focus-within`, `.selected` and `[aria-expanded="true"]` on the row); an open
//! menu keeps the button shown with the pointer elsewhere, since the pointer leaves the row to reach the menu's
//! commands. The row's hover is recorded by its list item (`super::row::RowHover`) rather than left to a hover style,
//! so that a key typed while the pointer rests on the row does not hide the button (GPUI's hover styles stand down
//! after keyboard input; the old `:hover` did not), and so that the reveal is one decision the tests can read: the
//! button's wrapper names it in its debug selector, `session-menu-<key>:shown` or `:hidden`.
//!
//! While any row's menu or a question it asked is open, the list's order hold stays on ([`RowLayers::any_open`],
//! [`super::hold`]), so the row the menu belongs to does not move away from it.
//!
//! **A retired containerized session** ([`super::retired`]) supports Delete only, so its menu holds Delete alone, with
//! the ordinary question, and its header's summary ends with the retired reason, as the old menu's did. Delete is then
//! the menu's first command as well as its last: a click, Down, Up, Home and End all land on it.
//!
//! **An environment session** ([`super::environment`]) gets the old menu's environment commands at the head of the
//! Clone group. Suspend gives way to Resume while suspended or stopped. Where Stop and suspend replaces plain Stop,
//! it stays visible but disabled beside Resume. Choosing an action closes the menu. Resume goes at once. The others
//! check host activity and ask beside the row's button when needed. The controls are unavailable while the
//! environment changes or something is pending for it, saying so in the row. While the environment is frozen
//! (suspended, stopped, changing or being deleted), Replace and Stop are unavailable. Where the provider allows
//! plain Stop its description says what stays running. Replace with… stays available while the
//! environment offers Resume, because the launcher resumes the host before it sends the request. Clone's description is the old
//! item's "New session in a new environment, keep this one", for a sandbox and a container alike, since the launcher
//! opens a Clone of an environment session on a fresh environment. While it is being deleted, every command is
//! unavailable. The metadata items use [`hold_blocker`] to explain why, as do the status dot and mute bell.
//! Otherwise Delete's description and help name the
//! environment Delete a click asks for, the session's alone or the whole environment's
//! ([`super::environment_delete::help`]). The header's summary ends with " · " and the environment's name ("dev
//! sandbox").
//!
//! NOTE: The old row menu had no Restart, which the open session's header offers instead (`session_pane/header.rs`).
//! Also not ported: the old flyout's pointer notch toward its row (the layer manager draws
//! no notch for a popover; it comes with the row hovers' notch), the beside placement's own clamp of the menu's top
//! (the layer manager's `Placement::Beside` docs record how it differs; the height cap is this menu's own, above), the
//! old reveal's 100 ms fade (the button appears and goes at once: a fade per row would need a ticker animation for each
//! row in motion, which nothing else in the list holds), and its rule that a touch screen always shows the button
//! (GPUI reports no coarse pointer to ask about).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use farhelm_helm_client::{Collections, PathError};
use farhelm_proto::ui_channel::SessionRow;
use farhelm_proto::{LaunchHarness, LaunchSelection, SessionMuteRequest};
use gpui::{
    AnyElement, App, AppContext as _, Context, Div, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, ScrollHandle, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled, WeakEntity, Window, div, prelude::FluentBuilder as _,
    px,
};

use super::availability::{Blocker, SessionAction, SessionAvailability};
use super::environment::{self, Environment, StopDisposition};
use super::row_marks::HelpPlace;
use super::{SessionList, delete, outcome, replace, seen, selection, status, stop};
use crate::actions::{DELETE_SESSION_SHORTCUT_NAME, RENAME_SESSION_SHORTCUT_NAME};
use crate::assets::Icon;
use crate::components::{
    HoverHelp, IconButton, MenuFace, MenuHeader, MenuItem, MenuStart, Role, Tier, menu_separator,
    submenu, toggle_arrow_keys, unavailable_name,
};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::launcher::{draft::harness_label, entry};
use crate::layers::{self, Anchor, LayerId, Popover, Subject};
use crate::operations::{Command, NotStarted, OpKey, Settled, Work};
use crate::prompt::{self, Question};
use crate::theme::metrics;
use crate::{local_state, session};

use super::groups::{self, Destination, MoveTargets};
use super::rename;

/// The id prefix of a row's menu button; the rest is the session's key.
pub(crate) const BUTTON_ID_PREFIX: &str = "session-menu-";

/// `.session-row-menu-panel:not(.menu-prompt)`'s width.
const PANEL_WIDTH: f32 = 246.;

/// The menu button's hover help, the old toggle's `data-tooltip` word for word.
pub(crate) const ACTIONS_HELP: &str =
    "Session actions: rename, clone, replace, stop, delete and more";

/// Clone's hover help, in the row's menu and on the open session's header: the old header button's tooltip, since the
/// old menu item had none.
pub(crate) const CLONE_HELP: &str =
    "Open the session launcher with these settings (keeps this session running)";

/// Replace with's hover help in the row's menu: the old interrupted card's Replace with tooltip, since the old menu
/// item had none.
const REPLACE_WITH_HELP: &str = "Edit the settings, then swap this session for a new one";

/// A launcher entry point a menu item opens on its session ([`entry::open_clone`],
/// [`entry::open_replace_with`]): it returns whether the launcher opened.
type LauncherEntry = fn(&str, &mut Window, &mut App) -> bool;

/// What opened a row's menu ([`SessionList::open_menu`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Opening {
    /// Its ⋯ button (a click, Enter, Space, Down or Up on it): the menu opens beside the button, and closing it returns
    /// focus to where it was before it opened (R-DK175): the button when it held focus (a key, or a click under
    /// Linux's click rule), and otherwise what held focus before the click.
    Button,
    /// A right press at this point, or Shift+F10 with `None` (the module docs, "Right-click"): the menu opens at the
    /// press, or beside the button for the key, and closing it returns focus where it was before, since neither moved
    /// focus to the button.
    Context(Option<gpui::Point<gpui::Pixels>>),
}

/// The layer a row last opened from its menu button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Opened {
    /// The row's menu, or the marked menu a right press or Shift+F10 on the row opened ([`super::marking`]): either
    /// way a menu that closes with the row and that the row's button closes.
    Menu,
    /// A question one of its commands asked (Delete's), during which the button is inert.
    Question,
}

/// What the list keeps about its rows' menus for one UI session: where each row's button was drawn, so a command or
/// the Delete shortcut can anchor a question to it, each drawn button's focus handle, which its menu names as where
/// closing returns focus, and which layer each row opened last.
///
/// The layers are kept by id and checked with the layer manager whenever they are read, so a layer closed some other
/// way (Escape, a press outside, its row gone) needs no bookkeeping here.
///
/// Shared ([`SharedRows`]) because the rows are drawn by the virtualized list's item callback, after the list's own
/// render has returned: the callback records each drawn row's anchor here, and only the rows the list draws (those in
/// view, and a few beyond its edges) have one. A row scrolled further away has none, so its open menu closes as one
/// whose row went (the old app closed a row's menu on any move of the row), and the Delete shortcut asks its question
/// centered rather than beside a row nobody can see.
#[derive(Default)]
pub(super) struct RowLayers {
    anchors: HashMap<String, Anchor>,
    /// Each drawn button's focus handle, recorded with its anchor: the handle is element state, made only while the
    /// row draws, so the menu's opener (a click handler) reads it from here.
    buttons: HashMap<String, FocusHandle>,
    open: HashMap<String, (LayerId, Opened)>,
}

/// [`RowLayers`] as the list and its item callback share it.
pub(super) type SharedRows = Rc<RefCell<RowLayers>>;

impl RowLayers {
    /// Forget the buttons drawn last frame; the list's item callback records this frame's as it draws them.
    pub(super) fn start_frame(&mut self) {
        self.anchors.clear();
        self.buttons.clear();
    }

    /// The anchor of `key`'s menu button, as last drawn.
    pub(super) fn anchor(&self, key: &str) -> Option<Anchor> {
        self.anchors.get(key).cloned()
    }

    /// Record that `key`'s row opened `layer`.
    pub(super) fn opened(&mut self, key: &str, layer: LayerId, kind: Opened) {
        self.open.insert(key.to_owned(), (layer, kind));
    }

    /// Whether any row's menu, or a question one of its commands asked, is still open: what keeps the order hold on
    /// ([`super::hold`]).
    pub(super) fn any_open(&mut self, window: &Window, cx: &App) -> bool {
        self.open
            .retain(|_, (layer, _)| layers::is_open(*layer, window, cx));
        !self.open.is_empty()
    }

    /// Whether a question one of `key`'s commands asked is still open: while it is, the row's pin grip is not drawn
    /// ([`super::pin_drag`]), as the old grip was disabled while its row confirmed something.
    pub(super) fn asks(&mut self, key: &str, window: &Window, cx: &App) -> bool {
        matches!(
            self.still_open(key, window, cx),
            Some((_, Opened::Question))
        )
    }

    /// The rows that opened a layer which may still be open, by key: a caller closing every row's menu needs only
    /// these, and [`SessionList::close_menu`] checks each with the layer manager.
    pub(super) fn opened_rows(&self) -> Vec<String> {
        self.open.keys().cloned().collect()
    }

    /// The layer `key`'s row opened that is still open, if any.
    fn still_open(&mut self, key: &str, window: &Window, cx: &App) -> Option<(LayerId, Opened)> {
        let open = *self.open.get(key)?;
        if layers::is_open(open.0, window, cx) {
            Some(open)
        } else {
            self.open.remove(key);
            None
        }
    }
}

/// The menu button of the row of `key`, a session titled `title` (as the host wrote it), with its anchor recorded in
/// `rows` for the commands and the shortcut, and its focus handle for the menu to return focus to. `row_active` says
/// whether the pointer is over the row or any control in it holds focus, two of the reveal's reasons (the module docs,
/// "The button's reveal"), which the row's drawing knows. Called from the virtualized list's item callback, once per
/// drawn row and frame: an anchor and a control's focus handle are element state, so they are made while the row's
/// elements are.
#[allow(
    clippy::too_many_arguments,
    reason = "one row's button: its row's identity and state, and the window it is drawn in"
)]
pub(super) fn menu_button(
    rows: &RefCell<RowLayers>,
    list: &WeakEntity<SessionList>,
    key: &str,
    title: &str,
    selected: bool,
    row_active: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    // Beside the button rather than below it, as the old flyout stood out past the sidebar's edge: the menu, and the
    // question a command asks from the same anchor, cover the session pane instead of the rows under this one.
    let anchor = Anchor::for_element(
        SharedString::from(format!("session-menu-anchor-{key}")),
        window,
        cx,
    )
    .beside();
    let open = {
        let mut rows = rows.borrow_mut();
        rows.anchors.insert(key.to_owned(), anchor.clone());
        // Its menu, or the question that took the menu's place.
        rows.still_open(key, window, cx).is_some()
    };
    let id: SharedString = format!("{BUTTON_ID_PREFIX}{key}").into();
    let focus = focus::control_handle(SharedString::from(format!("{id}-focus-handle")), window, cx);
    rows.borrow_mut()
        .buttons
        .insert(key.to_owned(), focus.clone());
    // Like the old `.session-row-menu`, invisible while no reveal reason holds, though still there to click and to
    // reach with Tab. None of them latches: the button goes once none holds.
    let visible = selected || open || row_active;
    let selector_id = id.clone();
    let (list, keyed_list) = (list.clone(), list.clone());
    let (toggled, keyed) = (key.to_owned(), key.to_owned());
    let (label, help) = if groups::header_id(key).is_some() {
        (
            format!(
                "Group actions for {}",
                MenuHeader::clamp_name(&HostText::from_host(title))
            ),
            "Rename, reorder or ungroup",
        )
    } else {
        (actions_label(title), ACTIONS_HELP)
    };
    let toggle = IconButton::new(
        id,
        Icon::More,
        label,
        // Beside the sidebar, as every row hover is; the ring follows the button's corners inside its 1-pixel edge.
        HelpPlace::Row { selected }
            .place(HoverHelp::tooltip(help))
            .ring_radius(metrics::RADIUS_SM - px(1.)),
        Role::Button,
    )
    .tier(Tier::RowMenu { on_fill: selected })
    .expanded(open)
    .focus(&focus)
    // Down and Up on the closed button open the menu on its first or last command, as the old toggle did.
    .on_key_down(toggle_arrow_keys(move |start, window, cx| {
        let _ = keyed_list.update(cx, |list, cx| {
            list.open_menu(&keyed, start, Opening::Button, window, cx)
        });
    }))
    .on_click(move |_, window, cx| {
        // The list may be gone with its window; then there is no menu to open.
        let _ = list.update(cx, |list, cx| list.toggle_menu(&toggled, window, cx));
    });
    // `margin: 4px 2px 0 0` and `align-self: flex-start`: beside the title line, not centered on the row.
    div()
        .relative()
        .flex_none()
        .mt(px(4.))
        .mr(px(2.))
        .opacity(if visible { 1. } else { 0. })
        // Tests read the reveal here, since the frame's record carries no opacity. The closure runs only in builds that
        // record selectors, so other builds never format the string.
        .debug_selector(move || {
            format!("{selector_id}:{}", if visible { "shown" } else { "hidden" })
        })
        .child(toggle)
        .child(anchor.track())
        .into_any_element()
}

impl SessionList {
    /// The menu button of `key`'s row was activated (a click, Enter or Space): open its menu on its first command,
    /// close the menu if it is open, and do nothing while a question it asked is open. Visible to the crate for the
    /// screenshot goldens, which open a menu without a click.
    pub(crate) fn toggle_menu(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let open = self
            .current
            .current(cx)
            .rows
            .borrow_mut()
            .still_open(key, window, cx);
        if let Some((menu, Opened::Menu)) = open {
            layers::close(menu, window, cx);
            return;
        }
        self.open_menu(key, MenuStart::First, Opening::Button, window, cx);
    }

    /// Open the context menu of `key`'s row or group header: a right press anywhere on it, at `at`, the press's point in
    /// window coordinates, or Shift+F10 while any control in it holds focus, with `at` `None`, beside its ⋯ button as
    /// the button's own menu opens (the module docs, "Right-click").
    ///
    /// Any row menu or marked menu still open closes first, so one right press moves the menu from one row to another,
    /// as the host rail's avatars do: the layer manager closes a popover on a press outside it, but a press on its own
    /// anchor (this row's ⋯ button) is left to the anchor. A right press elsewhere on the row is outside a question a
    /// row's command asked, which therefore closes first; a right press on the button itself, or Shift+F10, leaves
    /// such a question open, and the row then opens nothing, neither its own menu nor the marked one, since the row's
    /// button is inert while its question is open. With two or more sessions marked and shown, a right press or
    /// Shift+F10 on a marked session opens the marked menu with the lifecycle actions too
    /// ([`SessionList::open_marked_context_menu`]; R-3VDST); either on any other row, a group header among them, opens
    /// that row's own menu and leaves the marks as they are.
    pub(super) fn open_context_menu(
        &mut self,
        key: &str,
        at: Option<gpui::Point<gpui::Pixels>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let opened = self.current.current(cx).rows.borrow().opened_rows();
        for row in opened {
            self.close_menu(&row, window, cx);
        }
        self.close_marked_menu(window, cx);
        // What can still be open under this row now is a question one of its commands asked.
        let asking = self
            .current
            .current(cx)
            .rows
            .borrow_mut()
            .still_open(key, window, cx)
            .is_some();
        if asking {
            return;
        }
        let shown = self.marking.shown();
        if shown.len() >= 2 && shown.iter().any(|marked| marked == key) {
            self.open_marked_context_menu(key, at, window, cx);
        } else {
            self.open_menu(key, MenuStart::First, Opening::Context(at), window, cx);
        }
    }

    /// Open `key`'s menu with focus on the command `start` names: Rename, its first, or Delete, its last (Up on the
    /// closed button). Nothing opens while the row's menu or a question it asked is open, when the button was not
    /// drawn, while the window is inert, or once the user has moved on since the key or click that asked. A row
    /// scrolled out of view is scrolled back first, so the menu opens beside a row the user can see. `opening` says
    /// what opened it, which decides where it opens and where closing returns focus ([`Opening`]).
    fn open_menu(
        &mut self,
        key: &str,
        start: MenuStart,
        opening: Opening,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reveal_row(key, cx);
        let (open, anchor, button) = {
            let mut rows = self.current.current(cx).rows.borrow_mut();
            (
                rows.still_open(key, window, cx),
                rows.anchor(key),
                rows.buttons.get(key).cloned(),
            )
        };
        let (None, Some(anchor), Some(button)) = (open, anchor, button) else {
            return;
        };
        let anchor = match opening {
            Opening::Context(Some(at)) => anchor.at_point(at),
            Opening::Context(None) | Opening::Button => anchor,
        };
        let mark = Mark::take(cx);
        let rename_focus = cx.focus_handle().tab_stop(true);
        let mute_focus = cx.focus_handle().tab_stop(true);
        let group_focus = cx.focus_handle().tab_stop(true);
        let delete_focus = cx.focus_handle().tab_stop(true);
        // A retired session's menu holds Delete alone, so its first command is Delete too.
        let retired = session::current_store(cx).is_some_and(|store| {
            store
                .read(cx)
                .collections()
                .get::<SessionRow>(key)
                .is_some_and(super::retired::is)
        });
        let start = match start {
            MenuStart::First if !retired => rename_focus.clone(),
            MenuStart::First | MenuStart::Last => delete_focus.clone(),
        };
        let list = cx.weak_entity();
        let view = cx.new(|_| RowMenu {
            action_frame: Default::default(),
            drawn: None,
            header_height: None,
            key: key.to_owned(),
            list,
            rename_focus,
            mute_focus,
            group_focus,
            delete_focus,
            scroll: ScrollHandle::new(),
        });
        // From the ⋯ button, the button is named: closing returns focus to it only when it held focus as the menu
        // opened (R-60DWB), and the name tells the focus coordinator not to fall back to a button that went. A
        // context menu has no opener of its own (a right press moves no focus), so it returns focus where it was.
        let returns_to = match opening {
            Opening::Button => focus::ReturnTo::Control(button),
            Opening::Context(_) => focus::ReturnTo::Opener,
        };
        let opened = layers::open_popover(
            Popover::menu(view, cx.focus_handle(), anchor, start.clone())
                .guards_auto_close()
                .returns_to(returns_to),
            &mark,
            window,
            cx,
        );
        if let Some(menu) = opened {
            self.current
                .current(cx)
                .rows
                .borrow_mut()
                .opened(key, menu, Opened::Menu);
            // The layer manager focuses the start before the menu is first drawn, when it has no position to scroll
            // to, and nothing reveals a layer's start (the focus coordinator's module docs). The same move asked of
            // the coordinator waits for the frame that draws the start, and then scrolls it into view; `start` already
            // holds focus, so the move changes nothing but the scroll.
            focus::focus_in_layer(&start, &mark, window, cx);
        }
    }

    /// Close `key`'s menu if it is still open, which returns focus where that menu sends it: where it was before the
    /// menu opened, which is its button for a menu the button opened while holding focus (the module docs, and
    /// "Right-click" for a context menu). What every command chosen from the menu does first, at acceptance rather than
    /// at a reply. It closes the marked menu a right press on this row opened too, which is recorded as the row's menu.
    pub(super) fn close_menu(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(menu) = self.open_row_menu(key, window, cx) {
            layers::close(menu, window, cx);
        }
    }

    /// Both a command and an update can retire this menu, but neither may close a question that replaced it.
    pub(super) fn open_row_menu(
        &mut self,
        key: &str,
        window: &Window,
        cx: &App,
    ) -> Option<LayerId> {
        let open = self
            .current
            .current(cx)
            .rows
            .borrow_mut()
            .still_open(key, window, cx);
        if let Some((menu, Opened::Menu)) = open {
            Some(menu)
        } else {
            None
        }
    }

    /// The menu's Rename was chosen at `mark`: close the menu, which returns focus where the menu sends it (where it
    /// was before the menu opened), then open the Rename editor, which returns focus there when it closes.
    fn rename_from_menu(
        &mut self,
        key: &str,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_menu(key, window, cx);
        let _ = super::rename::open(key, mark, window, cx);
    }

    /// Open the shared naming editor with this menu's focus return. Its
    /// layer keeps the order hold until the name is saved or cancelled.
    pub(super) fn group_name_from_menu(
        &mut self,
        key: &str,
        id: Option<i64>,
        sessions: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mark = Mark::take(cx);
        self.close_menu(key, window, cx);
        if let Some(editor) = rename::group(
            id,
            sessions,
            Some(rename::GroupMenu {
                list: cx.weak_entity(),
                clear_marks: false,
            }),
            focus::ReturnTo::Opener,
            &mark,
            window,
            cx,
        ) {
            self.current
                .current(cx)
                .rows
                .borrow_mut()
                .opened(key, editor, Opened::Question);
        }
    }

    /// The menu's Mark read or Mark unread was chosen: close the menu, then send `toggle`, the action the item was drawn
    /// with. A refusal shows on the row, so nothing waits with the menu open.
    fn seen_from_menu(
        &mut self,
        key: &str,
        toggle: seen::Toggle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_menu(key, window, cx);
        seen::send_if_offered(key, toggle, cx);
    }

    /// One of the menu's lifecycle commands was chosen at `mark`: close the menu, which returns focus where the menu
    /// sends it (where it was before the menu opened), then go on as `command` goes on for the row
    /// (its Replace, Stop or Delete), so any question opens from there and returns focus there.
    fn lifecycle_from_menu(
        &mut self,
        target: &Actionable,
        mark: &Mark,
        command: LifecycleCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !target.allows_action(command.action(), cx) {
            return;
        }
        self.close_menu(&target.key, window, cx);
        match command {
            LifecycleCommand::Replace => self.replace(target, mark, window, cx),
            LifecycleCommand::Stop => self.stop(target, mark, window, cx),
            LifecycleCommand::Delete => self.delete(target, mark, window, cx),
        }
    }

    /// Ask the question `question` builds about `key`'s row at `mark`: beside the row's menu button while the row is in
    /// the list's view, and centered when it is not (a row scrolled away may still be drawn just past the list's edge,
    /// and a question beside it would sit next to nothing the user can see). Either way the question closes when the session is gone, and the row's button is inert
    /// while it is open ([`Opened::Question`]). Nothing opens when the user has moved on since `mark`. `on_confirm`
    /// runs at most once, with the question's frozen value. A builder rather than a question, because a question cannot
    /// be copied and the anchored attempt consumes the one it is given even when it opens nothing. Returns whether the
    /// question opened, for a caller that shows the reason elsewhere when it did not (an environment Delete's
    /// "unasked" answer, `super::environment_delete`).
    pub(super) fn ask_about_row<T: Clone + 'static>(
        &mut self,
        key: &str,
        question: impl Fn() -> Question<T>,
        mark: &Mark,
        on_confirm: impl FnOnce(T, &mut Window, &mut App) + Clone + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let centered = on_confirm.clone();
        self.ask_about_row_or(
            key,
            |_| question(),
            mark,
            on_confirm,
            |question, subject, window, cx| {
                prompt::ask(question, subject, mark, centered, window, cx)
            },
            window,
            cx,
        )
    }

    /// Ask as [`Self::ask_about_row`] does, except that `centered` asks the centered question. The two places differ in
    /// how long the question can live: beside the row it closes with the row, while the centered one stays when a
    /// filter hides the row. So its asker may need it to stay up and show a refusal ([`prompt::ask_fallible`], which
    /// has no anchored form). Build again for the fallback so extra answers use that same presentation.
    #[expect(
        clippy::too_many_arguments,
        reason = "ask_about_row's, and how the centered question is asked"
    )]
    pub(super) fn ask_about_row_or<T: Clone + 'static>(
        &mut self,
        key: &str,
        question: impl Fn(&prompt::Presentation) -> Question<T>,
        mark: &Mark,
        on_confirm: impl FnOnce(T, &mut Window, &mut App) + 'static,
        centered: impl FnOnce(Question<T>, Option<Subject>, &mut Window, &mut App) -> Option<LayerId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let anchor = if self.row_in_view(key) {
            self.current.current(cx).rows.borrow().anchor(key)
        } else {
            None
        };
        let asked = anchor.and_then(|anchor| {
            prompt::ask_anchored(
                question(&prompt::Presentation::Anchored(anchor.clone())),
                anchor,
                Subject::session(key, cx),
                mark,
                on_confirm,
                window,
                cx,
            )
        });
        let asked = asked.or_else(|| {
            centered(
                question(&prompt::Presentation::Centered),
                Subject::session(key, cx),
                window,
                cx,
            )
        });
        let Some(layer) = asked else {
            return false;
        };
        self.current
            .current(cx)
            .rows
            .borrow_mut()
            .opened(key, layer, Opened::Question);
        true
    }
}

/// Which of the menu's lifecycle commands was chosen.
#[derive(Clone, Copy)]
enum LifecycleCommand {
    Replace,
    Stop,
    Delete,
}

impl LifecycleCommand {
    /// The menu offers only these three plain lifecycle commands. Keep the lookup identical at draw and click.
    fn action(self) -> SessionAction {
        match self {
            Self::Replace => SessionAction::Replace,
            Self::Stop => SessionAction::Stop,
            Self::Delete => SessionAction::Delete,
        }
    }
}

/// The target and consent a session action was drawn from. Keep these together so a click can use the same row and
/// preferences whether it sends a request immediately or opens a question.
///
/// GPUI gives the release to the latest handler for the same element ID. Check `shown_before_press` across
/// the menu, header and cards (R-G9KB0, R-KJ5VF, R-08Z5Q). Even a Stop that still says Stop can have lost
/// its no-tabs guard while the button was down (R-9BG71).
pub(crate) struct Actionable {
    store: gpui::EntityId,
    pub(crate) key: String,
    /// The drawn row is the source of the question's wording and the request's preconditions.
    pub(crate) row: SessionRow,
    /// Whether the helm-wide **Skip session confirmations** preference is on, so the action goes ahead on the click
    /// with the guard of what the row showed (R-CR7XB).
    pub(crate) skips_questions: bool,
    pub(crate) environment: Option<environment::Shown>,
    pub(crate) stop: StopDisposition<environment::Shown>,
    pub(crate) environment_delete: Option<super::environment_delete::Asked>,
}

impl Actionable {
    /// The same session action can stay on screen through many activity updates. Compare the
    /// inputs to its wording, question, launch and guards. The frame checks availability separately.
    /// Keep both patterns exhaustive so adding a field requires deciding whether a press can reuse it.
    pub(crate) fn same_presented(&self, next: &Self) -> bool {
        let Self {
            store,
            key,
            row,
            skips_questions,
            environment,
            stop,
            environment_delete,
        } = self;
        let SessionRow {
            info,
            host,
            host_identity,
            host_name,
            stale,
            // Helm-only, skipped on the wire.
            entry_uuid: _,
            // A late success alone changes nothing the menu offers.
            late_successes: _,
            // These affect presentation, ordering and metadata items. The menu checks item
            // changes itself. Lifecycle guards use the raw status even on a blocked row.
            seen_activity_at: _,
            seen_marked_at: _,
            pinned: _,
            pin_position: _,
            group: _,
            mute: _,
            activity_order_hold: _,
            notifications_read_through: _,
            blocked: _,
        } = row;
        let farhelm_proto::SessionInfo {
            id,
            agent_instance,
            title,
            cwd,
            canonical_cwd,
            working_copy,
            launch,
            // A fresh check can settle a dispute without changing the command.
            launch_order,
            invocation,
            agent_kind,
            persistent_hook_setup,
            // A relaunch can change Restart's explanation without changing the offer.
            tracking_skip,
            github_repo,
            status,
            unknown_authoritative,
            terminal_missing,
            restart_offer,
            // An unavailable Restart's explanation names it (R-1DHJ0).
            unsaved_conversation,
            annotation,
            tabs,
            // It only silences the restart's turn-finished sound (R-5SAXR).
            restart_settling: _,
            has_background_work,
            // A gap alone cannot change Restart consent. Suspend always
            // checks a fresh host listing before it asks.
            background_work_unknown: _,
            // Ages, ordering, notices and sampled screen hints supply no consent. In particular,
            // launch permissions come from the stored launch even if the screen says otherwise.
            created_at: _,
            creation_seq: _,
            last_activity_at: _,
            last_work_started_at: _,
            notifications: _,
            workspace_trust_prompt: _,
            claude_trust_prompt: _,
            screen_yolo: _,
            permission_summary: _,
        } = info;
        let other = &next.row;
        let new = &other.info;
        store == &next.store
            && key == &next.key
            && skips_questions == &next.skips_questions
            && environment == &next.environment
            && stop == &next.stop
            && environment_delete == &next.environment_delete
            && host == &other.host
            && host_identity == &other.host_identity
            && host_name == &other.host_name
            && stale == &other.stale
            && id == &new.id
            && agent_instance == &new.agent_instance
            && title == &new.title
            && cwd == &new.cwd
            && canonical_cwd == &new.canonical_cwd
            && working_copy == &new.working_copy
            && launch == &new.launch
            && launch_order == &new.launch_order
            && invocation == &new.invocation
            && agent_kind == &new.agent_kind
            && persistent_hook_setup == &new.persistent_hook_setup
            && tracking_skip == &new.tracking_skip
            && github_repo == &new.github_repo
            // Even identical Error text can name a different failed run (R-5939G).
            && status == &new.status
            // Restart can acquire a question while the status stays Waiting.
            && has_background_work == &new.has_background_work
            && unknown_authoritative == &new.unknown_authoritative
            && terminal_missing == &new.terminal_missing
            && restart_offer == &new.restart_offer
            && unsaved_conversation == &new.unsaved_conversation
            && annotation == &new.annotation
            // These actions warn about all open tabs together (R-7KJS4).
            && tabs.len() == new.tabs.len()
    }

    /// Capture `row` along with the preferences and environment that supplied its controls' wording.
    pub(crate) fn drawn(key: &str, row: SessionRow, cx: &App) -> Option<Self> {
        let store = session::current_store(cx)?;
        let collections = store.read(cx).collections();
        Some(Self {
            store: store.entity_id(),
            key: key.to_owned(),
            skips_questions: skips_questions(collections),
            environment: environment::Environment::of(&row, collections).map(|env| env.shown()),
            stop: environment::stop_disposition(row.host, collections).shown(),
            environment_delete: super::environment_delete::asked_in(&row, collections),
            row,
        })
    }

    /// A reconnect or retarget can reuse the key. Check the store and host identities even for a standalone
    /// host's Resume.
    pub(super) fn same_session(&self, cx: &App) -> bool {
        self.live_row(cx).is_some()
    }

    /// Restrict the press to the displayed installation and agent. Even the same launch can belong to a new agent.
    fn live_row<'a>(&self, cx: &'a App) -> Option<&'a SessionRow> {
        let store = session::current_store(cx)?;
        let row = store.read(cx).collections().get::<SessionRow>(&self.key)?;
        (store.entity_id() == self.store
            && row.info.agent_instance == self.row.info.agent_instance
            && row.host == self.row.host
            && row.host_identity == self.row.host_identity)
            .then_some(row)
    }

    /// A split menu can still explain why both choices are unavailable.
    pub(crate) fn allows_caret(&self, cx: &mut App) -> bool {
        self.same_session(cx)
            && SessionAvailability::for_live_dispatch(&self.key, cx)
                .is_some_and(|live| live.caret_reason().is_none())
    }

    /// Recheck the initial press against the same rules as the drawn control. Live state can refuse the press
    /// but can't supply new consent. In particular a changed Delete lane needs a different warning, and a
    /// changed environment mustn't turn Suspend into Resume or plain Stop into Stop and suspend.
    ///
    /// An already open question keeps its own confirmation path so a refusal can say what changed.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) fn allows_action(&self, action: SessionAction, cx: &mut App) -> bool {
        let Some(live) = SessionAvailability::for_live_dispatch(&self.key, cx) else {
            return false;
        };
        let Some(row) = self.live_row(cx) else {
            return false;
        };
        if !live.get(action).is_available() {
            return false;
        }
        match action {
            SessionAction::Delete => {
                super::environment_delete::asked(row, cx) == self.environment_delete
            }
            SessionAction::Stop => live.stop == self.stop,
            SessionAction::StopAndSuspend | SessionAction::Suspend | SessionAction::Resume => {
                live.stop == self.stop && live.environment == self.environment
            }
            SessionAction::Restart
            | SessionAction::RestartWith
            | SessionAction::Replace
            | SessionAction::ReplaceWith
            | SessionAction::Clone => true,
        }
    }
}

/// Read a fresh row when the helm offers a Delete override or a whole-environment Delete.
/// A missing row or a new hold ([`refused`]) prevents the question. Initial presses use the shown frame
/// and [`Actionable::allows_action`] instead.
pub(crate) fn actionable(key: &str, cx: &App) -> Option<Actionable> {
    let store = session::current_store(cx)?;
    let collections = store.read(cx).collections();
    let row = collections.get::<SessionRow>(key).cloned()?;
    if refused(key, cx) {
        return None;
    }
    Actionable::drawn(key, row, cx)
}

/// Whether `key`'s lifecycle commands (Rename, Clone, Replace with, Replace, Stop and Delete here, and Restart, Restart
/// with and Clone in the open session's header, and New terminal in its tab strip)
/// are refused now, and drawn unavailable: R-DEXZZ's rule that an open
/// lifecycle confirmation or a pending request refuses another lifecycle action. A request of the session in flight is
/// one ([`delete::busy`]), as is a Replace with or Restart with waking the source's host before its request. Its host's
/// Suspend or Resume also holds it, through the activity read and the provider's change after it, and its environment
/// being deleted ([`environment::held`]). The other two are the inline questions, which a press elsewhere does not
/// close: the YOLO question a Replace of the session met ([`super::replace_yolo::open`]), and the Replace question the
/// session's recovery card asked ([`crate::session_pane::card::asks`]), each while it is open. The row's and the
/// header's own questions are anchored, so a press elsewhere closes them, and they refuse through their buttons, which
/// are inert while their question is open.
pub(crate) fn refused(key: &str, cx: &App) -> bool {
    delete::busy(key, cx)
        || crate::launcher::launch::wake_owns_source(key, cx)
        || super::replace_yolo::open(key, cx)
        || crate::session_pane::card::asks(key, cx)
        || environment::held(key, cx)
}

/// The metadata items, status dot and mute bell need only the session hold, even on rows whose menu is closed.
/// Keep deletion ahead of the ordinary wait as in [`SessionAvailability`]. After a failed deletion the user
/// needs to go to Hosts, and waiting won't help (R-4S0RT).
pub(super) fn hold_blocker(key: &str, cx: &App) -> Option<Blocker> {
    if !refused(key, cx) {
        return None;
    }
    Some(
        environment::of_key(key, cx)
            .and_then(Environment::deleting)
            .map_or(Blocker::Busy, Blocker::Deleting),
    )
}

/// Replace the command's instructions before taking its menu face. The short deletion label can move the
/// items below it (R-2805S), and the full help already covers it for a screen reader (R-95RYK).
pub(super) fn explain_hold(item: MenuItem, blocker: Blocker) -> MenuItem {
    let line = if let Blocker::Deleting(deleting) = blocker {
        deleting.label
    } else {
        blocker.reason()
    };
    item.disabled(true)
        .description(line)
        .help(HoverHelp::tooltip(blocker.reason()))
        .help_covers_line()
}

/// Send `command`, a row's metadata request, through the operation store under
/// `key`'s session key, so it is that session's one request in flight and its other actions wait for it. Nothing waits
/// for the reply: a refusal is the store's to keep and the row's to show ([`outcome`]), and a success needs nothing,
/// since the helm has pushed its effect by the time it replies. Nothing is sent while the session already has a
/// request in flight, while the window is inert, or for a key that cannot be a path segment (which no helm serves);
/// each is logged.
pub(super) fn send(key: &str, command: Result<Command, PathError>, cx: &mut App) {
    send_for(&OpKey::session(key), command, cx);
}

/// The ordinary operation path for both a row and a group header.
pub(super) fn send_for(key: &OpKey, command: Result<Command, PathError>, cx: &mut App) {
    send_with(key, command, cx, |_, _| {});
}

/// Drops and menu group changes also update the initiating window's order hold on success.
pub(super) fn send_with(
    key: &OpKey,
    command: Result<Command, PathError>,
    cx: &mut App,
    then: impl FnOnce(&Settled, &mut App) + 'static,
) {
    match super::start_request(key, command, cx, then) {
        Ok(()) | Err(NotStarted::Retired) => {}
        Err(NotStarted::Path(_)) => {
            tracing::warn!("an item key that cannot be a path segment was not sent a list request");
        }
        Err(refused) => tracing::debug!(?refused, "a list request was not sent"),
    }
}

/// Why every session's plain Restart and Replace wait now, if they do: while one of this window's host-registry changes
/// is in flight ([`crate::hosts::host_change_in_flight`]), the launcher's own reason for its Launch
/// ([`crate::launcher::launch::HOST_CHANGE_IN_FLIGHT`]). This menu's Replace and the header's Restart and Replace draw
/// themselves unavailable with it as their hover help, and their sends refuse ([`refuse_for_host_change`]).
///
/// R-0762X: "Launches and host-registry changes exclude each other". The migration's orchestrator decided on 2026-11-15
/// that Restart and Replace count as launches for this half of the exclusion, as they already do for the other
/// ([`Work::creates_a_session`]); the old app's wider rule, every write waiting, is not carried over. So it is not part
/// of [`refused`]. Rename, Stop and Delete do not wait for it. [`SessionAvailability`] reads the wait for the
/// controls, and the send functions check it again after any question.
pub(crate) fn launch_wait(cx: &App) -> Option<&'static str> {
    crate::hosts::host_change_in_flight(cx)
        .then_some(crate::launcher::launch::HOST_CHANGE_IN_FLIGHT)
}

/// Why the launcher cannot open now, if it cannot ([`entry::new_available`]): a host change in flight
/// ([`launch_wait`]'s words), or a launch pending ([`LAUNCH_PENDING`]). New, Start a session and Cmd+N (R-VM3S6) use
/// the same reason. This menu's Clone and Replace with…, the
/// header's Clone, Restart with… and Replace with…, the interrupted card's Replace with, and the quick switcher's and
/// template list's launch rows draw themselves unavailable with it as their hover help and description, as the plain
/// choices say [`launch_wait`]'s, so a greyed launcher trigger always says why (R-46TP5: the greyed entries' "tooltips
/// and accessible descriptions explain the specific reason").
///
/// It takes `&mut App` because the launcher reads its pending launch through `session::PerSession::current`, which
/// starts the state over when the UI session changed and so needs `&mut`. A surface that draws with `&App` reads this
/// where its caller still has `&mut App` (the pane's render, for the card and the header).
pub(crate) fn launcher_wait(cx: &mut App) -> Option<&'static str> {
    if entry::new_available(cx) {
        return None;
    }
    Some(launch_wait(cx).unwrap_or(LAUNCH_PENDING))
}

/// [`launcher_wait`]'s words while a launch is pending (the launcher holds one launch at a time). The old app had none:
/// it never greyed these triggers, and its launcher refused a second opening silently. The host commands that wait
/// for every launch say the same while one is in flight, in the Hosts attention list (`super::attention`), a host's menu
/// and the rest of Hosts (`crate::hosts`), and so does Sign in wherever it is drawn ([`crate::sign_in`]).
pub(crate) const LAUNCH_PENDING: &str = "Wait for the pending launch to finish";

/// The accessible name of a host command held back while a session launch is in flight, `label` with [`LAUNCH_PENDING`]
/// ([`unavailable_name`]): "Update all: wait for the pending launch to finish".
pub(crate) fn waiting_for_launch(label: &str) -> String {
    unavailable_name(label, LAUNCH_PENDING)
}

/// Refuse `key`'s `work` (a Restart or a Replace about to be sent) while a host change is in flight, and say why on
/// the session: the reason goes in the operation store's slot for the key, which the row, its menu and the header draw
/// as a refusal or beside an earlier notice. Nothing started, so the notice still matters.
/// Returns whether it refused.
///
/// What reaches this is a stale press or a confirmation of a question that opened before the change started (a YOLO
/// question stays open inline while the user goes on). R-0GZCQ has every failed operation surface its error and no
/// dialog close as though it succeeded, so the refusal cannot be silent.
///
/// A session with other work in flight is not refused here. The operation store refuses the start for that, and the
/// caller then reports it (`super::bulk::not_sent`, or a bulk action's own not-started line). Waiting for the host
/// change alone would not have helped it.
pub(crate) fn refuse_for_host_change(key: &str, work: Work, cx: &mut App) -> bool {
    let Some(reason) = launch_wait(cx) else {
        return false;
    };
    if outcome::in_flight(key, cx).is_some() {
        return false;
    }
    tracing::debug!(
        ?work,
        "a lifecycle request waited for a host change and was not sent"
    );
    if let Some(operations) = session::current_operations(cx) {
        operations.update(cx, |operations, cx| {
            let prefix = outcome::prefix(work).unwrap_or_default();
            operations.skipped(
                &OpKey::session(key),
                work,
                HostText::from_host(reason),
                format!("{prefix}{reason}"),
                cx,
            );
        });
    }
    true
}

/// Whether the helm-wide **Skip session confirmations** preference is on in `collections`: the lifecycle actions then
/// go ahead on the click, and the open session's header drops "asks to confirm" from its Delete's help, with the
/// exceptions of R-CR7XB (`delete::asks` for Delete, `replace::begin` for Replace).
pub(crate) fn skips_questions(collections: &Collections) -> bool {
    selection::preferences(collections)
        .is_some_and(|preferences| preferences.skip_session_confirmations == Some(true))
}

/// The menu's and its button's accessible name for a session titled `title` (as the host wrote it): "Session actions
/// for" and the title escaped as the screen shows it, cut short ([`MenuHeader::clamp_name`], which the host menu's
/// name uses too). Every row has a button, so the name must say whose.
fn actions_label(title: &str) -> String {
    format!(
        "Session actions for {}",
        MenuHeader::clamp_name(&HostText::from_host(title))
    )
}

/// One item of a row's menu: what the user picks it by, beside the element that draws it. The menu compares the faces
/// of the very entries it draws ([`RowMenu::unchanged`]), so an item cannot be drawn without being compared.
pub(super) struct MenuEntry {
    /// A submenu's is its trigger's. The choices inside the submenu are not part of it.
    pub(super) face: MenuFace,
    pub(super) element: AnyElement,
}

impl From<MenuItem> for MenuEntry {
    fn from(item: MenuItem) -> Self {
        MenuEntry {
            face: item.face(),
            element: item.into_any_element(),
        }
    }
}

/// The open menu of one row: drawn from the store while it is open, so its header and its commands' availability
/// follow the session. It closes once its items would change ([`RowMenu::unchanged`]) or move
/// ([`RowMenu::header_drawn`]).
pub(super) struct RowMenu {
    /// One shown row supplies the launcher's source, the environment verb and the destructive commands' guards.
    action_frame: crate::prompt::ActionFrame<Actionable, SessionAvailability>,
    /// The items as first drawn, in their separated groups, or `None` before that: what the user opened the menu on.
    drawn: Option<Vec<Vec<MenuFace>>>,
    /// How tall the header above the items first drew, or `None` before that ([`RowMenu::header_drawn`]).
    header_height: Option<Pixels>,
    key: String,
    list: WeakEntity<SessionList>,
    /// A click or Down opens on Rename unless this is a Delete-only menu.
    rename_focus: FocusHandle,
    /// Muting is a submenu while it is offered, and needs its own stable focus handle.
    mute_focus: FocusHandle,
    /// Move to group is a submenu and needs its own stable focus handle.
    group_focus: FocusHandle,
    /// Up on the closed button opens on the last command (Delete for a session, Ungroup for a group).
    delete_focus: FocusHandle,
    /// The panel's scroll position, kept across frames so a menu capped at the content area
    /// ([`crate::notices_bell::window_cap`]) stays where the wheel or a keyboard move scrolled it.
    scroll: ScrollHandle,
}

impl Render for RowMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Capped so the layer manager, which only shifts a popover, can keep all of it inside the content area (the
        // module docs, "It never outgrows the window"). Its children keep their full height: none is a scroll
        // container, so the flex column does not shrink them below their content.
        let panel = layers::panel(cx)
            .id("session-menu")
            .debug_selector(|| "session-menu".into())
            .w(px(PANEL_WIDTH))
            .max_h(crate::notices_bell::window_cap(window))
            .overflow_y_scroll();
        focus::scroll_region(self.contents(panel, window, cx), &self.scroll)
    }
}

impl RowMenu {
    /// Whether `groups`, the items about to be drawn, are the ones this menu already shows. When they are not, this
    /// closes the menu, and the caller draws nothing, so that a press aimed at an item the user saw never lands on the
    /// one that took its place (R-2805S).
    ///
    /// The close waits until the frame is done ([`RowMenu::close_after_drawing`]). Both this menu and the marked
    /// menu ([`SessionList::marks_projected`]) draw an empty panel until then, so no item handler needs a check of
    /// its own. The close takes an open submenu with it (R-9B0KF) and guards the return to a session (R-7W585).
    fn unchanged(
        &mut self,
        groups: &[Vec<MenuEntry>],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let faces: Vec<Vec<MenuFace>> = groups
            .iter()
            .map(|group| group.iter().map(|entry| entry.face.clone()).collect())
            .collect();
        if *self.drawn.get_or_insert_with(|| faces.clone()) == faces {
            return true;
        }
        self.action_frame.clear();
        self.close_after_drawing(window, cx);
        false
    }

    /// Close this menu once the frame being drawn is done: a layer cannot be closed while the window draws.
    fn close_after_drawing(&self, window: &mut Window, cx: &mut Context<Self>) {
        let (list, key) = (self.list.clone(), self.key.clone());
        window.defer(cx, move |window, cx| {
            // The list may be gone with its window, and the menu with it.
            let _ = list.update(cx, |list, cx| {
                if let Some(menu) = list.open_row_menu(&key, window, cx) {
                    layers::close_auto(menu, window, cx);
                }
            });
        });
    }

    /// `header`, watched for its height ([`RowMenu::header_drawn`]).
    fn header(header: MenuHeader, cx: &mut Context<Self>) -> Div {
        let menu = cx.entity().downgrade();
        div()
            .on_children_prepainted(move |bounds, window, cx| {
                let Some(header) = bounds.first() else {
                    return;
                };
                let height = header.size.height;
                let _ = menu.update(cx, |menu, cx| menu.header_drawn(height, window, cx));
            })
            .child(header)
    }

    /// The header was laid out `height` tall. Its title and status wrap and follow the store, so an agent that fails
    /// with a long reason, or a new title, can move every item although none of them changed. That closes the menu too
    /// (R-2805S). What the header says does not matter while it takes the same room: closing on that would close the
    /// menu at every new status.
    ///
    /// Unlike [`RowMenu::unchanged`] this learns of the change with the items already laid out in their new places.
    /// The close runs once that frame is drawn, but a click that arrives before the next draw still reaches the moved
    /// items. When the session's own title or status moved them, Delete, Stop and the other guarded items refuse it,
    /// because their frame was never shown. The other items accept that gap, as every item does when only the name of
    /// the session's custom agent or container host changed (R-5NHH8).
    fn header_drawn(&mut self, height: Pixels, window: &mut Window, cx: &mut Context<Self>) {
        if *self.header_height.get_or_insert(height) != height {
            self.close_after_drawing(window, cx);
        }
    }

    /// The menu's header, its commands and the session's refusal or notice line, drawn into `panel` from the store as
    /// it reads now. `panel` stays empty while the session is gone from the store, until the frame that drops its row
    /// closes the menu, and on the frame whose items differ from the ones the menu opened with
    /// ([`RowMenu::unchanged`]).
    fn contents(
        &mut self,
        panel: Stateful<Div>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if let Some(id) = groups::header_id(&self.key) {
            return self.group_contents(id, panel, window, cx);
        }
        // Read before the row, which borrows the store from the context.
        let launcher_wait = launcher_wait(cx);
        let Some(store) = session::current_store(cx) else {
            self.action_frame.clear();
            return panel;
        };
        // A session gone from the store takes its row, and so the menu's anchor, with it; until that frame there is
        // nothing to show.
        let collections = store.read(cx).collections();
        let Some(row) = collections.get::<SessionRow>(&self.key) else {
            self.action_frame.clear();
            return panel;
        };
        let title = HostText::from_host(row.info.title.as_str());
        let availability = SessionAvailability::of(&self.key, row, collections, launcher_wait, cx);
        let hold = hold_blocker(&self.key, cx);
        let retired = super::retired::is(row);
        let open = local_state::selected(cx).as_deref() == Some(self.key.as_str());
        // The menu also needs the provider's wording for commands that are available.
        let environment = Environment::of(row, collections);
        let Some(target) = Actionable::drawn(&self.key, row.clone(), cx) else {
            return panel;
        };
        // The shortcut routes through the header. Both entry points use the same guard and environment lane, but
        // the header can ask for confirmation when the menu would delete at once.
        let delete_shortcut = open
            && availability.get(SessionAction::Delete).is_available()
            && delete::asks(&target, delete::Asks::AliveOrInterrupted)
                == delete::asks(&target, delete::Asks::UnlessSkipped);
        let stop_offer = availability.stop;
        let captured = self.action_frame.capture_with(
            target,
            availability,
            Actionable::same_presented,
            window,
        );
        let environment_items = environment.map_or_else(Vec::new, |environment| {
            self.environment_items(environment, row, &availability, &captured)
        });
        let delete_help = environment.map_or("Remove this session", |environment| {
            super::environment_delete::help(environment, collections)
        });
        let (list, key) = (self.list.clone(), self.key.clone());
        let rename = MenuItem::new(
            "session-menu-rename",
            Icon::Edit,
            "Rename",
            HoverHelp::tooltip("Rename: give this session a new title"),
            Role::MenuItem,
        )
        .description("Give this session a new title")
        .when(open && hold.is_none(), |item| {
            item.shortcut(RENAME_SESSION_SHORTCUT_NAME)
        })
        .when_some(hold, explain_hold)
        .focus(&self.rename_focus)
        .on_click(move |_, window, cx| {
            let mark = Mark::take(cx);
            let _ = list.update(cx, |list, cx| {
                list.rename_from_menu(&key, &mark, window, cx)
            });
        });
        // New output on the open session leaves the label alone while the automatic
        // mark is pending. A refusal can change it and close this menu (R-2805S).
        let seen_item = seen::offered_for(row, cx).map(|toggle| {
            let (list, key) = (self.list.clone(), self.key.clone());
            MenuItem::new(
                "session-menu-seen",
                Icon::MarkSeen,
                toggle.label(),
                HoverHelp::tooltip(toggle.help()),
                Role::MenuItem,
            )
            .description(toggle.description())
            .when_some(hold, explain_hold)
            .on_click(move |_, window, cx| {
                let _ = list.update(cx, |list, cx| list.seen_from_menu(&key, toggle, window, cx));
            })
        });
        // The lifecycle commands: in the old menu's danger red, each in a group of its own, and unavailable while
        // the session has a request in flight, as Rename is.
        let lifecycle = |id: &'static str,
                         icon: Icon,
                         label: &'static str,
                         help: &'static str,
                         description: &'static str,
                         command: LifecycleCommand| {
            let (list, captured) = (self.list.clone(), captured.clone());
            let offer = availability.get(command.action());
            let reason = offer.menu_reason(command.action());
            let help = match (offer.reason(), command) {
                (Some(reason), _) => HoverHelp::tooltip(reason),
                (None, LifecycleCommand::Stop) => stop::stop_warnings(help),
                (None, _) => stop::cleanup_help(help),
            };
            MenuItem::new(id, icon, label, help, Role::MenuItem)
                .description(reason.unwrap_or(description))
                .danger()
                .disabled(!offer.is_available())
                .on_click(move |_, window, cx| {
                    let mark = Mark::take(cx);
                    if let Some(target) = captured.shown_before_press(cx) {
                        let _ = list.update(cx, |list, cx| {
                            list.lifecycle_from_menu(target, &mark, command, window, cx)
                        });
                    }
                })
        };
        // A newly drawn menu can have a different launcher source even if its key hasn't changed.
        let launcher_item = |id: &'static str,
                             icon: Icon,
                             label: &'static str,
                             help: &'static str,
                             description: &'static str,
                             action: SessionAction,
                             open: LauncherEntry| {
            let (list, captured) = (self.list.clone(), captured.clone());
            let offer = availability.get(action);
            let reason = offer.menu_reason(action);
            MenuItem::new(
                id,
                icon,
                label,
                match offer.reason() {
                    Some(reason) => HoverHelp::tooltip(reason),
                    None if action == SessionAction::ReplaceWith => stop::cleanup_help(help),
                    None => HoverHelp::tooltip(help),
                },
                Role::MenuItem,
            )
            .description(reason.unwrap_or(description))
            .disabled(!offer.is_available())
            .on_click(move |_, window, cx| {
                let Some(target) = captured.shown_before_press(cx) else {
                    return;
                };
                if !target.allows_action(action, cx) {
                    return;
                }
                // Closed first, which returns focus where the menu sends it (its button, or where it was for a context
                // menu): the entry point refuses while a menu is open,
                // and the launcher returns focus to what held it when it opened.
                let _ = list.update(cx, |list, cx| list.close_menu(&target.key, window, cx));
                if !open(&target.key, window, cx) {
                    tracing::debug!(label, "the launcher refused to open from the row menu");
                }
            })
        };
        let clone = launcher_item(
            "session-menu-clone",
            Icon::Clone,
            "Clone",
            CLONE_HELP,
            if environment.is_some() {
                "New session in a new environment, keep this one"
            } else {
                "New session, keep this one"
            },
            SessionAction::Clone,
            entry::open_clone,
        )
        // In a sandbox or container only the line says that the clone gets an environment of its own.
        .when(environment.is_none(), MenuItem::help_covers_line);
        let replace_with = launcher_item(
            "session-menu-replace-with",
            Icon::Adjust,
            "Replace with…",
            REPLACE_WITH_HELP,
            "Edit settings, then swap",
            SessionAction::ReplaceWith,
            entry::open_replace_with,
        )
        .help_covers_line();
        let replace = lifecycle(
            "session-menu-replace",
            Icon::Replace,
            "Replace",
            replace::menu_help(row),
            if row.info.launch.is_shell() {
                "Fresh shell, same settings"
            } else if stop::is_plain_command(row) {
                "Run the command again with the same settings"
            } else {
                "Fresh conversation, same settings"
            },
            LifecycleCommand::Replace,
        )
        .help_covers_line();
        let stop = lifecycle(
            "session-menu-stop",
            Icon::Stop,
            "Stop",
            stop::menu_help(row),
            environment.map_or(
                if row.info.launch.is_shell() {
                    "Ends the shell and its processes, and closes terminal tabs"
                } else if stop::is_plain_command(row) {
                    "Ends the command and its processes, and closes terminal tabs"
                } else {
                    "Ends the agent and its processes, and closes terminal tabs"
                },
                |environment| environment.ui.stop_help(),
            ),
            LifecycleCommand::Stop,
        )
        // In a sandbox or container the line is about what keeps running there, which the help leaves out. While Stop
        // is unavailable both texts are the reason, and the help has it in full.
        .when(
            environment.is_none() || !availability.get(SessionAction::Stop).is_available(),
            MenuItem::help_covers_line,
        );
        let delete = lifecycle(
            "session-menu-delete",
            Icon::Trash,
            "Delete",
            delete_help,
            delete_help,
            LifecycleCommand::Delete,
        )
        .help_covers_line()
        .when(delete_shortcut, |item| {
            item.shortcut(DELETE_SESSION_SHORTCUT_NAME)
        })
        .focus(&self.delete_focus);
        // A retired session's menu holds Delete alone (the module docs), the same item every row's menu ends with.
        let pinned = super::pins::menu_items(&self.list, &self.key, row, hold, cx);
        let muted = (!retired).then_some(status::muted(row));
        let agent = agent_name(row, Some(collections));
        let header = MenuHeader::new(
            &title,
            summary(
                &self.key,
                row,
                environment.map(Environment::label),
                agent,
                cx,
            ),
        );
        let actions = actions_label(&row.info.title);
        let mute = muted.map(|muted| self.mute_item(muted, hold, window, cx));
        let group = (!retired).then(|| {
            let (list, key) = (self.list.clone(), self.key.clone());
            groups::move_menu(
                "session-menu-group",
                &self.group_focus,
                MoveTargets::Row(key.clone()),
                hold,
                move |destination, window, cx| {
                    let _ = list.update(cx, |list, cx| {
                        if refused(&key, cx) {
                            return;
                        }
                        match destination {
                            Destination::New => {
                                list.group_name_from_menu(&key, None, vec![key.clone()], window, cx)
                            }
                            Destination::Existing(target) => {
                                list.close_menu(&key, window, cx);
                                groups::move_member(&key, target, cx);
                            }
                        }
                    });
                },
                window,
                cx,
            )
        });
        // The items in the groups the separators set apart. Every item goes in here and nowhere else, since these are
        // both what is drawn and what the menu compares to tell that its items changed.
        let mut groups: Vec<Vec<MenuEntry>> = Vec::new();
        if !retired {
            let metadata = std::iter::once(rename).chain(seen_item).chain(pinned);
            groups.push(
                metadata
                    .map(MenuEntry::from)
                    .chain(group)
                    .chain(mute)
                    .collect(),
            );
            let launches = environment_items.into_iter().chain([clone, replace_with]);
            groups.push(launches.map(MenuEntry::from).collect());
            groups.push(vec![replace.into()]);
            if !matches!(stop_offer, StopDisposition::StopAndSuspend(_)) {
                groups.push(vec![stop.into()]);
            }
        }
        groups.push(vec![delete.into()]);
        if !self.unchanged(&groups, window, cx) {
            return panel;
        }
        let mut items = div()
            .id("session-menu-items")
            .role(Role::Menu)
            .aria_label(actions)
            .flex()
            .flex_col();
        for (index, group) in groups.into_iter().enumerate() {
            items = items
                .when(index > 0, |items| items.child(menu_separator(cx)))
                .children(group.into_iter().map(|entry| entry.element));
        }
        panel
            .child(Self::header(header, cx))
            .child(items)
            .children(outcome::menu_line(&self.key, cx))
    }

    /// Group headers share the row menu's layer, keyboard navigation and
    /// focus return, but send writes under the group's operation key.
    /// They close on changed items the same way too ([`RowMenu::unchanged`]):
    /// when the group below goes, Move down goes with it and Ungroup would
    /// take its exact place.
    fn group_contents(
        &mut self,
        id: i64,
        panel: Stateful<Div>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let Some(store) = session::current_store(cx) else {
            return panel;
        };
        let Some(group) = groups::roster(store.read(cx).collections())
            .iter()
            .find(|group| group.id == id)
        else {
            return panel;
        };
        let operation = OpKey::session_group(id);
        let busy = session::current_operations(cx)
            .is_some_and(|operations| operations.read(cx).in_flight(&operation).is_some());
        let title = HostText::from_host(group.name.as_str());
        let rename = MenuItem::new(
            "session-group-rename",
            Icon::Edit,
            "Rename",
            HoverHelp::tooltip("Change the group name"),
            Role::MenuItem,
        )
        .description("Give this group a new name")
        .help_covers_line()
        .disabled(busy)
        .focus(&self.rename_focus)
        .on_click({
            let (list, key) = (self.list.clone(), self.key.clone());
            move |_, window, cx| {
                let _ = list.update(cx, |list, cx| {
                    list.group_name_from_menu(&key, Some(id), Vec::new(), window, cx)
                });
            }
        });
        let ungroup = MenuItem::new(
            "session-group-ungroup",
            Icon::Folder,
            "Ungroup",
            HoverHelp::tooltip("Remove this group and keep its sessions"),
            Role::MenuItem,
        )
        .description("Keep the sessions and their pins")
        .disabled(busy)
        .focus(&self.delete_focus)
        .on_click({
            let (list, key) = (self.list.clone(), self.key.clone());
            move |_, window, cx| {
                let _ = list.update(cx, |list, cx| list.close_menu(&key, window, cx));
                let list = list.clone();
                send_with(&operation, groups::ungroup(id), cx, move |settled, cx| {
                    groups::after_menu_change(&list, settled, cx);
                });
            }
        });
        let moves = super::pins::group_move_items(&self.list, &self.key, busy, cx);
        let items: Vec<MenuEntry> = std::iter::once(rename)
            .chain(moves)
            .chain([ungroup])
            .map(MenuEntry::from)
            .collect();
        let offered = [items];
        if !self.unchanged(&offered, window, cx) {
            return panel;
        }
        panel
            .child(Self::header(
                MenuHeader::new(
                    &title,
                    HostSentence::new("group-menu-summary").text("Session group"),
                ),
                cx,
            ))
            .child(
                div()
                    .id("session-group-menu-items")
                    .role(Role::Menu)
                    .aria_label("Group actions")
                    .flex()
                    .flex_col()
                    .children(offered.into_iter().flatten().map(|entry| entry.element)),
            )
    }

    /// An active mute has a single way to end from the row menu. An
    /// unmuted row opens the shared durations menu without closing this one.
    /// Muting and unmuting swap the item's name, so either one happening
    /// under an open menu closes it ([`RowMenu::unchanged`]).
    fn mute_item(
        &self,
        muted: bool,
        hold: Option<Blocker>,
        window: &mut Window,
        cx: &mut App,
    ) -> MenuEntry {
        let (list, key) = (self.list.clone(), self.key.clone());
        let apply = move |request, window: &mut Window, cx: &mut App| {
            let _ = list.update(cx, |list, cx| list.close_menu(&key, window, cx));
            if !refused(&key, cx) {
                super::mute::send(&key, request, cx);
            }
        };
        // Hover opens the duration menu, so the exception needs to be visible without a tooltip.
        // Keep the full explanation off the row so Replace still fits in the smallest window.
        let (id, label, description, help) = if muted {
            let unmute = "End the mute and mark the session seen";
            ("session-menu-unmute", "Unmute", unmute, unmute)
        } else {
            (
                "session-menu-mute",
                "Mute",
                "Quiet routine updates. Keep waiting alerts and approval sounds",
                "Routine activity won't mark this session unread or move it up. \
                 You can still hear waiting and approval sounds and get waiting alerts.",
            )
        };
        let item = MenuItem::new(
            id,
            Icon::BellOff,
            label,
            HoverHelp::tooltip(help),
            Role::MenuItem,
        )
        .description(description)
        .when_some(hold, explain_hold)
        .help_covers_line()
        .focus(&self.mute_focus);
        if muted {
            return item
                .on_click(move |_, window, cx| apply(SessionMuteRequest::Unmute, window, cx))
                .into();
        }
        let face = item.face();
        let element = submenu(
            id.into(),
            item,
            &self.mute_focus,
            move |cx| super::mute::durations(id, apply.clone(), cx),
            window,
            cx,
        );
        MenuEntry { face, element }
    }

    /// A provider that replaces plain Stop always has one Stop and suspend slot. Where plain Stop is available
    /// too, the menu keeps the additional Stop and suspend choice only while the machine needs no Resume.
    /// Each closes the menu and uses its shown verb and guards in [`environment::begin_shown`].
    fn environment_items(
        &self,
        environment: Environment,
        row: &SessionRow,
        availability: &SessionAvailability,
        captured: &crate::prompt::ShownAction<Actionable>,
    ) -> Vec<MenuItem> {
        let resume = environment.resumable();
        let stopped = environment.stopped();
        let stop_offer = availability.stop;
        let action = if resume {
            SessionAction::Resume
        } else {
            SessionAction::Suspend
        };
        let offer = availability.get(action);
        let reason = offer.menu_reason(action);
        let item = |stop: bool| {
            let (list, captured) = (self.list.clone(), captured.clone());
            move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                let Some(target) = captured.shown_before_press(cx) else {
                    return;
                };
                let mark = Mark::take(cx);
                let _ = list.update(cx, |list, cx| list.close_menu(&target.key, window, cx));
                let asking = list.clone();
                environment::begin_shown(
                    target,
                    stop,
                    window.window_handle(),
                    cx,
                    move |asked, ui, window, cx| {
                        let row = asked.key.clone();
                        asking
                            .update(cx, |list, cx| {
                                list.ask_about_row_or(
                                    &row,
                                    |_| environment::question(&asked, ui),
                                    &mark,
                                    environment::confirm,
                                    |question, subject, window, cx| {
                                        prompt::ask_fallible(
                                            question,
                                            subject,
                                            &mark,
                                            environment::confirm_centered,
                                            window,
                                            cx,
                                        )
                                    },
                                    window,
                                    cx,
                                )
                            })
                            .unwrap_or(false)
                    },
                );
            }
        };
        let toggle = if resume {
            MenuItem::new(
                "session-menu-resume",
                Icon::Play,
                "Resume",
                HoverHelp::tooltip(
                    offer
                        .reason()
                        .unwrap_or_else(|| environment.ui.resume_help(stopped)),
                ),
                Role::MenuItem,
            )
            .description(reason.map_or_else(
                || {
                    if stopped {
                        format!("Start this {} again", environment.ui.noun())
                    } else {
                        "Resume paused processes".to_owned()
                    }
                },
                str::to_owned,
            ))
            .help_covers_line()
            .on_click(item(false))
        } else {
            MenuItem::new(
                "session-menu-suspend",
                Icon::Pause,
                "Suspend",
                HoverHelp::tooltip(
                    offer
                        .reason()
                        .unwrap_or_else(|| environment.ui.suspend_help()),
                ),
                Role::MenuItem,
            )
            .description(reason.unwrap_or_else(|| environment.ui.suspend_description()))
            .help_covers_line()
            .on_click(item(false))
        };
        let mut items = vec![toggle.disabled(!offer.is_available())];
        if matches!(stop_offer, StopDisposition::StopAndSuspend(_))
            || (!resume && matches!(stop_offer, StopDisposition::Plain))
        {
            let stops = environment::stop_target(row);
            let offer = availability.get(SessionAction::StopAndSuspend);
            let help = offer
                .menu_reason(SessionAction::StopAndSuspend)
                .map_or_else(
                    || environment.ui.stop_and_suspend_help(stops),
                    str::to_owned,
                );
            items.push(
                MenuItem::new(
                    "session-menu-stop-and-suspend",
                    Icon::Stop,
                    "Stop and suspend",
                    offer
                        .reason()
                        .map_or_else(|| stop::stop_warnings(help.clone()), HoverHelp::tooltip),
                    Role::MenuItem,
                )
                .description(help)
                // The help adds the background-job and shared-server warnings or gives the full reason for a refusal.
                .help_covers_line()
                .danger()
                .disabled(!offer.is_available())
                .on_click(item(true)),
            );
        }
        items
    }
}

/// The line under the session's title in the menu's header: its agent, then its status, as "Codex · Running", and for
/// a retired containerized session the retired reason after them (`farhelm_proto::RETIRED_CONTAINER_REASON`), or for an
/// environment session its environment's name (`environment`, raw host text: "Codex · Running · dev sandbox"). It may
/// quote a host (a command launch's program), so it is host text. The agent is its display name for an agent Farhelm
/// knows, and the launched program's name otherwise; a status that draws no badge leaves the agent alone, with no
/// separator.
///
/// The program is drawn in the monospace face and everything else in the interface face, as the old menu set the
/// command's bytes in `.font-mono` beside its status words: of the line, only the command is a technical value.
fn summary(
    key: &str,
    row: &SessionRow,
    environment: Option<String>,
    agent: AgentName,
    cx: &App,
) -> HostSentence {
    let mut summary = HostSentence::new(SharedString::from(format!("session-menu-summary-{key}")));
    summary = match agent {
        AgentName::Known(agent) => summary.text(agent),
        AgentName::Registered(agent) => summary.host(&agent),
        AgentName::Program(program) => summary.mono(&program),
    };
    if let Some(word) = status::Badge::word(
        status::badge_for(
            row,
            SharedString::from(format!("session-menu-status-{key}")),
            cx,
        )
        .as_ref(),
    ) {
        summary = summary.text(" · ").text(word);
    }
    // A retired session's header says why its menu holds Delete alone, as the old one did.
    if super::retired::is(row) {
        summary = summary
            .text(" · ")
            .text(farhelm_proto::RETIRED_CONTAINER_REASON);
    }
    if let Some(environment) = environment {
        summary = summary.text(" · ").host(&HostText::from_host(environment));
    }
    summary
}

/// The name shared by the menu header, quick switcher help and Rename's context line.
pub(super) enum AgentName {
    /// An agent Farhelm knows, by its display name (the app's own words).
    Known(&'static str),
    /// A user-chosen registration name or its saved ID, isolated as host text.
    Registered(HostText),
    /// Anything else, by the program its command line runs ([`program_name`]), which the host supplied.
    Program(HostText),
}

/// Prefer the registered or integrated agent's name. For a generic session, check the saved agent selection
/// before falling back to the first program in the invocation.
pub(super) fn agent_name(row: &SessionRow, collections: Option<&Collections>) -> AgentName {
    let launch = &row.info.launch;
    if let Some(id) = launch.custom_agent() {
        return AgentName::Registered(collections.map_or_else(
            || HostText::from_host(id),
            |collections| crate::harness::custom_name(id, collections),
        ));
    }
    // The integration kind alone can't tell apart two generations of the same agent.
    let name = launch
        .integration_display_name()
        .or_else(|| launch.agent_selection().and_then(generic_agent_name));
    match name {
        Some(agent) => AgentName::Known(agent),
        None => AgentName::Program(HostText::from_host(program_name(&row.info.invocation))),
    }
}

/// With an explicit model, OpenCode's command starts with the shell Farhelm uses to check the environment
/// or with the user's wrapper. The saved selection identifies the agent in both cases and on older launches.
/// Leaving Model blank adds no guard, so keep the existing program label for that path.
#[warn(clippy::wildcard_enum_match_arm)]
fn generic_agent_name(selection: &LaunchSelection) -> Option<&'static str> {
    match selection.harness {
        LaunchHarness::OpenCode => selection
            .model
            .is_some()
            .then(|| harness_label(selection.harness)),
        LaunchHarness::Cursor
        | LaunchHarness::Codex
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::Claude
        | LaunchHarness::Muse
        | LaunchHarness::Goose
        | LaunchHarness::Pi
        | LaunchHarness::Omp
        | LaunchHarness::Grok
        | LaunchHarness::GrokBuild
        | LaunchHarness::Antigravity
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => None,
    }
}

/// The program a command line runs, by its file name: its first word with any directory dropped (`/usr/bin/claude
/// --resume` is `claude`). A host value: the caller escapes it. The summary card's agent line names a command launch by
/// it too ([`super::summary::agent_line`]). The old app split the command line as a shell would, so a quoted program
/// name with a space in it was one word there and is cut at the space here.
pub(super) fn program_name(invocation: &str) -> &str {
    let program = invocation.split_whitespace().next().unwrap_or("");
    program.rsplit('/').next().unwrap_or(program)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::session_list::tests::session;

    /// The menu, quick switcher and Rename must not relabel saved Grok sessions after an upgrade.
    /// All four rows have the same integration kind, including the one that predates launch kinds.
    #[test]
    fn the_saved_launch_distinguishes_grok_generations() {
        let build = session("a").grok_agent("grok-build").row();
        assert!(matches!(
            agent_name(&build, None),
            AgentName::Known("Grok Build 2.x")
        ));
        for old in [
            session("a").grok_agent("grok"),
            session("a").old_grok_command(),
            session("a").legacy_grok(),
        ] {
            let old = old.row();
            assert_eq!(old.info.agent_kind, build.info.agent_kind);
            assert!(matches!(
                agent_name(&old, None),
                AgentName::Known("Grok (old)")
            ));
        }
    }

    /// Keep the displayed invocation in sync with the saved launch. Only the leading words matter here, so the
    /// fixture leaves out the body of the guard and its arguments.
    fn opencode(model: Option<&str>, wrapper: Option<&str>, start: &[&str]) -> SessionRow {
        let mut row = session("a")
            .agent_kind("generic")
            .launch(json!({
                "kind": "agent",
                "selection": {
                    "harness": LaunchHarness::OpenCode,
                    "model": model,
                    "wrapper_prefix": wrapper.map(|word| [word])
                },
                "start": start
            }))
            .row();
        row.info.invocation = row.info.launch.display_command();
        row
    }

    /// OpenCode shares the generic integration with shells. The menu, quick switcher and Rename must name
    /// OpenCode whether the model guard or a wrapper comes first.
    #[test]
    fn an_explicit_model_names_opencode_with_or_without_a_wrapper() {
        let model = Some("glm-5.3-flash");
        let direct = opencode(model, None, &["/bin/sh", "-c"]);
        let wrapped = opencode(model, Some("env"), &["env", "/bin/sh", "-c"]);
        for (row, first) in [(direct, "sh"), (wrapped, "env")] {
            assert_eq!(program_name(&row.info.invocation), first);
            assert!(matches!(
                agent_name(&row, None),
                AgentName::Known("OpenCode")
            ));
        }
    }

    /// Leaving Model blank adds no guard, so the menu keeps the program's spelling and monospace treatment.
    #[test]
    fn opencode_without_a_model_keeps_its_program_name() {
        let plain = opencode(None, None, &["opencode", "--auto"]);
        assert!(
            matches!(agent_name(&plain, None), AgentName::Program(name) if name.raw() == "opencode")
        );
    }

    /// The menu header names a command launch's agent by the program it runs, since that is all Farhelm knows about
    /// it. Specified: the first word's file name, with arguments and directories dropped, and nothing for nothing.
    #[test]
    fn a_command_launch_is_named_by_its_program() {
        assert_eq!(program_name("/usr/local/bin/claude --resume x"), "claude");
        assert_eq!(program_name("codex -m gpt-5"), "codex");
        assert_eq!(program_name(""), "");
    }
}
