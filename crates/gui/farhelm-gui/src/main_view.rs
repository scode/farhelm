//! The main window's root view: the sidebar with the session list beside the session pane, the connection's inert
//! states, the notice banners, and the overlay layer.
//!
//! The window is live only while the UI channel is connected. In every other state (connecting, reconnecting after a
//! break, displaced by another window, refused, or the helm gone) it shows that state instead of anything from the
//! helm, which is what makes it inert (R-RPC8S and R-D7EJM): the session that held helm state was retired, so there is
//! nothing stale to draw or act on.
//!
//! The open session's Delete and Rename shortcuts ([`DeleteSession`], [`RenameSession`]), the quick switcher's
//! ([`QuickSwitcher`]) and the template list's ([`TemplateList`], the switcher in its templates-only mode) are handled
//! on the window's ground, so they reach the session pane's header (Delete) and the session list (Rename, the switcher)
//! from wherever focus is on the page (a row, the terminal), and those decide what they do. From inside a dialog or
//! menu they reach these handlers too, because `root::wrap` draws the overlay inside the ground, and each refuses while
//! a layer that holds the keyboard is open (`layers::focus_layer_open`), which is R-QZBPF's "a visible modal keeps
//! keyboard ownership". A popover that takes no focus, such as a terminal link's destination display, does not count:
//! it owns no keys.
//!
//! The live ground is a column: the posted notices' banners across the whole window, then the sidebar and the pane
//! side by side below them, so a banner pushes both down rather than covering the list's first row. The sidebar
//! ([`Sidebar`]) narrows temporarily to leave the pane its floor ([`sidebar::MAIN_PANE_MIN_WIDTH`], R-3WZ1J).
//! The row draws the divider's grip after the pane ([`Sidebar::grip`]). Only a window too narrow for both minimum
//! widths needs sideways scrolling. Of the
//! wheel's movements only a sideways one scrolls it, so a wheel over the list or the terminal scrolls only those. A view
//! in the pane that needs the user to see something there first scrolls it too ([`reveal_main_pane`]).
//!
//! The main view also keeps the theme following the helm's stored appearance, beside the operating system's: it holds
//! the subscription for the window's life, and the Settings area decides what a change does
//! ([`settings::follow_stored_appearance`]). Together they give R-0TGP5 ("System follows each device's current
//! appearance ... an explicit choice overrides it"); the theme module decides how a choice and the system resolve to
//! a palette.
//!
//! The Keyboard shortcuts overview's chord ([`ShowKeyboardShortcuts`]) is handled on the ground like the session
//! shortcuts and the switcher's above, and the overview refuses it while a layer holds the keyboard as they do
//! ([`crate::shortcuts`]).
//!
//! The quick-launch sequence's prefix ([`BeginSequence`]) is handled on the ground too, so it reaches the templates
//! module from a terminal, a row or empty space; the templates module refuses it while a dialog keeps the keyboard. The
//! main pane is what its pill is centered over ([`crate::templates::armed`]): the view draws an anchor there in every
//! connected state, session open or not, so a pill shown on it stays put when a session opens or closes. The ground also
//! draws the sequence's one window-wide press watcher, since a click anywhere cancels it. The ⚡ chord ([`QuickLaunch`])
//! and the number keys ([`TemplateNumberKey`]) are handled on the ground for the same reason, and the templates module's
//! dispatcher decides what they do.
//!
//! The main view also keeps the owner of the dialogs that open by themselves when the window starts or resets (R-ZQ22V,
//! R-MQ7CY), the first batch of announcements and upgrade highlights ([`welcome::StartDialogs`]), for the window's
//! life; it is made after the session pane, so the ordinary home is set before an automatic dialog opens. It keeps the
//! status sounds' owner ([`sounds::StatusSounds`]) for the window's life the same way, over the sidebar's session list,
//! whose query tells it when the sidebar's view changes.
//!
//! In the macOS window the sidebar's app bar and the session pane's top row are the window's title band
//! (`desktop::title_band`); this view draws the band's one window-wide press watcher, gives the connection screens a
//! band strip of their own above their content, and puts a strip of the band above any notice banner.

use std::collections::HashMap;

use farhelm_helm_client::ChannelState;
use farhelm_input_mapping::Platform;
use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, EntityId, Global, InteractiveElement as _,
    IntoElement, ParentElement, Render, RenderOnce, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled, Subscription, WeakEntity, Window, WindowId,
    accesskit::Live, div, prelude::FluentBuilder as _, relative,
};

use crate::actions::{
    BeginSequence, NextTerminalTab, PreviousTerminalTab, QuickLaunch, ShowKeyboardShortcuts,
    TemplateNumberKey,
};
use crate::actions::{
    CloseTerminalTab, DeleteSession, FocusApprovalCard, NewSession, NewTerminalTab, OpenSettings,
    QuickSwitcher, RenameSession, TemplateList, ToggleSessionListFocus,
};
use crate::components::{Banner, Button, HoverHelp, Role, Tier};
use crate::components::{scroll_from_controls, scroll_handle};
use crate::desktop::linux_title_bar;
use crate::desktop::title_band::{self, Row};
use crate::focus::Mark;
use crate::host_text::HostSentence;
use crate::hosts::HostQuestion;
use crate::layers::Anchor;
use crate::notices::{self, Notice};
use crate::prompt::{ActionFrame, ShownAction};
use crate::session_list::quick_switcher::Mode;
use crate::session_list::{self, SessionList};
use crate::session_pane::{SessionPane, header};
use crate::settings::Link;
use crate::sidebar::{self, Sidebar};
use crate::templates;
use crate::terminal::set::TabStep;
use crate::theme::metrics;
use crate::{launcher, layers, render_count, root, session, settings, sounds, theme, welcome};

/// The scroll position of the row that holds the sidebar and the main pane, sideways in a window too narrow for both
/// (R-3WZ1J). An entity only so that [`MainRows`] can hold it weakly.
struct MainRow(ScrollHandle);

/// Each window's [`MainRow`], by window, for the views inside the pane, which know their window and not the main view
/// around them. Weak, so a closed window's row goes with its main view.
#[derive(Default)]
struct MainRows(HashMap<WindowId, WeakEntity<MainRow>>);

impl Global for MainRows {}

/// The main pane's place among the children of the row, which is how GPUI names what to scroll to.
const MAIN_PANE_CHILD: usize = 1;

/// Scroll the window's main pane into view, sideways, at the next draw, which the caller asks for. For a view in the pane
/// that won't act on something partly outside the window (a permission answer, R-K1HWE). Focus alone doesn't do it: the
/// focus coordinator's reveal scrolls only up and down.
///
/// The pane always fits the window, whose minimum width is more than the pane's floor, so all of it is then in view.
/// Nothing moves when it already is, or in a window without a main view (a test's).
pub(crate) fn reveal_main_pane(window: &Window, cx: &App) {
    reveal_column(MAIN_PANE_CHILD, window, cx);
}

/// The sidebar is the first child of the same horizontal scroller (R-3WZ1J).
pub(crate) fn reveal_sidebar(window: &Window, cx: &App) {
    reveal_column(0, window, cx);
}

/// Ask the row to show one column without changing the saved sidebar width.
fn reveal_column(index: usize, window: &Window, cx: &App) {
    let row = cx
        .try_global::<MainRows>()
        .and_then(|rows| rows.0.get(&window.window_handle().window_id()))
        .and_then(WeakEntity::upgrade);
    if let Some(row) = row {
        row.read(cx).0.scroll_to_item(index);
    }
}

/// The window's root view.
pub struct MainView {
    /// Keeps the theme following the operating system's appearance for this window's lifetime.
    _appearance: Subscription,
    /// Redraws the window when the compositor's answer about decorations changes, so the Linux window's own title bar
    /// appears or goes with it (`desktop::linux_title_bar`).
    _decorations: Subscription,
    /// Keeps the theme following the helm's stored appearance for this window's lifetime: at the first snapshot, on
    /// every change of the store (a no-op unless the choice changed), and again after a reset
    /// ([`settings::follow_stored_appearance`]).
    _appearance_choice: session::ObservingCurrent,
    /// This window's layer stack (which redraws this view, and so the overlay it draws, when an overlay changes), its
    /// focus state and the coordinator's focus recovery.
    root: root::Attachment,
    /// Follows the connection and notice center, and refreshes the motion preference on macOS activation.
    _observed: Vec<Subscription>,
    /// The latest banner in the previous connected frame. Only a new banner post, including a repost, scrolls the
    /// region. Dismissals and approval-region notices leave its scroll position alone.
    drawn_banner_sequence: Option<u64>,
    /// The sidebar's session list, which the sidebar keeps for the window's life (it holds only per-UI-session state,
    /// which it starts over by itself after a reset). A handle is kept here for the quick switcher, which this view
    /// opens and which tells the list what a pick opened, and for tests, which ask the list for a row's action the way
    /// its menu does.
    session_list: Entity<SessionList>,
    /// The sidebar around the list, kept for the window's life like the list.
    sidebar: Entity<Sidebar>,
    /// The pane beside the list, kept for the window's life like the list: it remakes the selected session's terminal
    /// by itself on every change of selection or UI session.
    session_pane: Entity<SessionPane>,
    /// Posts a notice for every dictated recording that waits out of sight, for the window's life.
    _kept_recordings: Entity<crate::voice::notice::Presenter>,
    /// The owner of the window-start dialogs (announcements and upgrade highlights), kept for the
    /// window's life; it starts over by itself with each UI session.
    _start_dialogs: Entity<welcome::StartDialogs>,
    /// Owns the layer and the input marks for SSH questions in this window.
    _sign_in: Entity<crate::sign_in::SignIn>,
    /// The owner of the status sounds, kept for the window's life; it starts over by itself with each UI session.
    _sounds: Entity<sounds::StatusSounds>,
    /// The main pane's anchor as last drawn, which the sequence pill is centered over (the module docs); `None` before
    /// the first connected frame. Kept weakly by the anchor itself, so a pill on it goes when the pane is not drawn.
    pane_anchor: Option<Anchor>,
    /// Where the row with the sidebar and the pane is scrolled to ([`reveal_main_pane`]). It is kept while the window
    /// is inert, so a reconnect brings the row back where it was.
    main_row: Entity<MainRow>,
}

impl MainView {
    /// Resolve page controls from the event's window. Notices and standalone scenes have no main view.
    pub(crate) fn for_window(window: &Window, cx: &App) -> Option<Entity<Self>> {
        let root = window.root::<gpui_component::Root>()??;
        root.read(cx).view().clone().downcast::<Self>().ok()
    }

    /// The key interceptor needs the pane before the binding becomes indistinguishable from a menu action.
    pub(crate) fn composing_in_window(window: &mut Window, cx: &mut App) -> bool {
        let Some(main) = Self::for_window(window, cx) else {
            return false;
        };
        let pane = main.read(cx).session_pane.clone();
        SessionPane::surface_is_composing(&pane, window, cx)
    }

    /// The main view, following the operating system's appearance, the layer manager, the connection, the notice
    /// center and the helm's stored appearance while it lives.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut observed = Vec::new();
        if let Some(connection) = session::connection(cx) {
            observed.push(cx.observe(&connection, |_, _, cx| cx.notify()));
        }
        if let Some(notices) = notices::entity(cx) {
            observed.push(cx.observe(&notices, |_, _, cx| cx.notify()));
        }
        let session_list = cx.new(SessionList::new);
        let status_sounds = cx.new(|cx| sounds::StatusSounds::new(&session_list, window, cx));
        // Kit only samples the macOS setting at startup. Read it again on activation, before the layer stack's
        // activation observer starts the cues that were waiting for this window.
        #[cfg(target_os = "macos")]
        observed.push(cx.observe_window_activation(window, |_, window, cx| {
            if window.is_window_active() {
                gpui_base::apply_system_reduce_motion(cx);
            }
        }));
        let root = root::attach(window, cx);
        // The agent approval cards' slot, once per window, as the layer stack it belongs to is attached.
        crate::approvals::region::install(window, cx);
        let main_row = cx.new(|_| MainRow(ScrollHandle::new()));
        let rows = &mut cx.default_global::<MainRows>().0;
        rows.retain(|_, row| row.upgrade().is_some());
        rows.insert(window.window_handle().window_id(), main_row.downgrade());
        let session_pane = cx.new(|cx| SessionPane::new(window, cx));
        MainView {
            _appearance: theme::observe_window(window),
            _decorations: linux_title_bar::follow_decorations(window),
            _appearance_choice: session::observe_current(cx, |_, cx| {
                settings::follow_stored_appearance(cx)
            }),
            root,
            _observed: observed,
            drawn_banner_sequence: None,
            sidebar: cx.new(|cx| Sidebar::new(session_list.clone(), cx)),
            session_list,
            _kept_recordings: cx.new(|cx| crate::voice::notice::Presenter::new(&session_pane, cx)),
            session_pane,
            // After the session pane, whose first sync is deferred the same way and so runs first.
            _start_dialogs: cx.new(|cx| welcome::StartDialogs::new(window, cx)),
            _sign_in: crate::sign_in::SignIn::attach(window, cx),
            _sounds: status_sounds,
            pane_anchor: None,
            main_row,
        }
    }

    /// The session list, for a hand-off that starts outside the list and must still show Sessions
    /// ([`session_list::show_sessions`]), and for tests that ask it for a row's action the way its menu does.
    pub(crate) fn session_list(&self) -> &Entity<SessionList> {
        &self.session_list
    }

    /// Whether a session shortcut must leave the key alone: a dialog, menu or question holds the keyboard (R-QZBPF: "a
    /// visible modal keeps keyboard ownership"), or the shown surface is composing (a focused terminal, or a drawn and
    /// focused text field of a direct agent, its prompt editor or its form's, with marked text from an input method:
    /// R-VDCN9), which GPUI's key-down does not flag (`actions.rs`, "Shortcuts that act once per press"). The overlay is
    /// drawn inside the ground, so a key pressed in a layer reaches these handlers too, and this is what refuses it
    /// there.
    fn keyboard_held_elsewhere(&self, window: &mut Window, cx: &mut App) -> bool {
        layers::focus_layer_open(window, cx)
            || SessionPane::surface_is_composing(&self.session_pane, window, cx)
    }

    /// Recheck ownership at dispatch. The tree can still describe a menu that the gear press
    /// just dismissed, or the page before a dialog opened.
    fn open_settings(&mut self, _: &OpenSettings, window: &mut Window, cx: &mut Context<Self>) {
        if !layers::focus_layer_open(window, cx) {
            self.session_list
                .update(cx, |list, cx| list.open_settings(window, cx));
        }
    }

    /// Move between the displayed session pane and Sessions, leaving selection, visits and marks alone.
    /// The pane includes its header and every question control. Approval cards and window banners
    /// belong to neither side and keep the keyboard.
    fn toggle_session_list_focus(&self, window: &mut Window, cx: &mut App) {
        if self.keyboard_held_elsewhere(window, cx) {
            return;
        }
        let Some(key) = self.session_pane.read(cx).open_key(cx) else {
            return;
        };
        // A selection can change before its pane mounts. Never pair the new row with the old home.
        if crate::local_state::selected(cx).as_ref() != Some(&key) {
            return;
        }
        let Some(home) = crate::focus::drawn_home(window, cx) else {
            return;
        };
        let mark = Mark::take(cx);
        if crate::actions::in_session_pane(&window.context_stack()) {
            self.session_pane
                .update(cx, |pane, cx| pane.remember_sessions_origin(window, cx));
            reveal_sidebar(window, cx);
            self.session_list.update(cx, |list, cx| {
                list.focus_open_session(&key, &mark, window, cx);
            });
        } else if self
            .session_list
            .read(cx)
            .sessions_sidebar_focused(window, cx)
        {
            reveal_main_pane(window, cx);
            let target = self
                .session_pane
                .update(cx, |pane, cx| pane.question_focus_after_sessions(&home, cx));
            crate::focus::focus_control(&target.unwrap_or(home), &mark, window, cx);
        }
    }

    /// The Delete shortcut on `platform`: on a Mac, Cmd+W closes the open session's shown shell tab when one is shown
    /// (R-453WA), as a terminal emulator's Cmd+W closes a tab, and deletes the session only from its main terminal
    /// (R-X3S14) or while a card covers the terminals (R-M0DN7); on Linux, Ctrl+Shift+Backspace always deletes, since
    /// closing a tab has its own chord there ([`CloseTerminalTab`]). Deleting goes through the header's Delete, with
    /// its question and busy rules, and on a Mac it also asks right after a shown shell tab went, whatever **Skip
    /// session confirmations** says ([`SessionPane::close_tab_or_delete`]). On a Mac the press does nothing at all,
    /// neither closing nor deleting, while the shown tab's close is in flight; when it was made against that busy × and
    /// the helm's refusal has re-enabled the × only in a frame not yet on screen; or when the shown terminal changed on
    /// its own and that change is not on screen yet: a tab that became shown, or a shown tab that has gone, leaving the
    /// main terminal the user has not seen yet ([`SessionPane::close_shown_terminal_tab`], R-XEHXG, R-M0DN7). The
    /// platform is a parameter, not the build's, so the tests, which run on Linux, can drive the Mac's path.
    pub(crate) fn delete_or_close_tab(
        &mut self,
        platform: Platform,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let pane = self.session_pane.clone();
        if platform == Platform::Mac {
            SessionPane::close_tab_or_delete(&pane, window, cx);
            return;
        }
        let mark = Mark::take(cx);
        pane.update(cx, |pane, cx| {
            pane.header_action(header::Action::Delete, &mark, window, cx)
        });
    }

    /// The physical-key interceptor consumes the chord before dispatch. Leave keyboard layers and marked terminal
    /// text alone even when the action reaches the ground behind them.
    fn step_terminal_tab(
        &mut self,
        direction: TabStep,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.keyboard_held_elsewhere(window, cx) {
            return;
        }
        let mark = Mark::take(cx);
        self.session_pane.update(cx, |pane, cx| {
            pane.step_terminal_tab(direction, &mark, window, cx);
        });
    }
}

#[cfg(test)]
impl MainView {
    /// The pane, for tests that reach the terminal it shows.
    pub(crate) fn session_pane(&self) -> &Entity<SessionPane> {
        &self.session_pane
    }

    /// The readout that stays alive while a disconnected window hides its header.
    pub(crate) fn update_readout(
        &self,
        cx: &App,
    ) -> Option<Entity<crate::update_readout::view::VersionReadout>> {
        self.sidebar.read(cx).update_readout()
    }
}

impl Render for MainView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        render_count::record("main", cx);
        let palette = theme::palette(cx);
        let list = self.session_list.downgrade();
        let new_list = list.clone();
        let state = session::connection(cx)
            .map(|connection| connection.read(cx).state().clone())
            .unwrap_or(ChannelState::Connecting);
        let layer_open = layers::focus_layer_open(window, cx);
        let body = if state == ChannelState::Connected {
            // Under its own key, apart from the pane's id, as the anchor's element state must be.
            let pane_anchor = Anchor::for_element("main-pane-anchor", window, cx);
            let pane_tracker = pane_anchor.track();
            self.pane_anchor = Some(pane_anchor.clone());
            // The approval region centers its cards in this pane and reaches at most its height.
            crate::approvals::region::set_pane(pane_anchor.clone(), cx);
            let posted: Vec<_> = notices::posted_with_sequence(cx)
                .into_iter()
                .filter(|(_, notice)| is_banner(notice))
                .collect();
            let latest = posted.last().map(|(sequence, _)| *sequence);
            let reveal_latest = latest > self.drawn_banner_sequence;
            self.drawn_banner_sequence = latest;
            // In the macOS window a posted notice's banner would sit under the traffic lights, so a strip of the title
            // band goes above the banners while any is shown.
            let above_banners = (!posted.is_empty())
                .then(|| title_band::strip("above-banners", Row::AboveBanners))
                .flatten();
            div()
                .flex()
                .flex_col()
                .size_full()
                // A menu disables the Mac command by keeping its handler off the overlay's path.
                // Leave it on the page so the gear can dispatch before the next draw.
                .when(layer_open, |body| {
                    body.on_action(cx.listener(Self::open_settings))
                })
                .children(above_banners)
                .children(
                    (!posted.is_empty()).then(|| notice_banners(posted, reveal_latest, window, cx)),
                )
                // In a narrow macOS window the app header leaves the sidebar's column and runs across the window's top
                // here, above the row that scrolls sideways (`Sidebar::floating_header`).
                .children(
                    self.sidebar
                        .update(cx, |sidebar, cx| sidebar.floating_header(window, cx)),
                )
                .child(
                    div()
                        .id("main-shell")
                        .relative()
                        .flex()
                        .flex_row()
                        .flex_1()
                        .min_h_0()
                        .overflow_x_scroll()
                        .restrict_scroll_to_axis()
                        .track_scroll(&self.main_row.read(cx).0)
                        .child(self.sidebar.clone())
                        // This child's place in the row is `MAIN_PANE_CHILD`.
                        .child(
                            div()
                                .id("main-pane")
                                .debug_selector(|| "main-pane".into())
                                .relative()
                                .flex_1()
                                .min_w(sidebar::MAIN_PANE_MIN_WIDTH)
                                .h_full()
                                .child(self.session_pane.clone())
                                .child(pane_tracker),
                        )
                        // Drawn last, so it takes the pointer over the pane's edge. It is placed from the sidebar's
                        // shown width, which assumes the sidebar starts at this row's left edge and that the window
                        // redraws when that width changes (`Sidebar::grip`).
                        .child(
                            self.sidebar
                                .update(cx, |sidebar, cx| sidebar.grip(window, cx)),
                        ),
                )
                .into_any_element()
        } else {
            // The scroll handle is tied to the drawn region. Reveal the latest notice when that region returns.
            self.drawn_banner_sequence = None;
            self.sidebar
                .update(cx, |sidebar, cx| sidebar.suspend_update_reminder(cx));
            inert(&state, cx)
        };
        let ground = session_list::pin_drag::catch_sweep_escape(div(), &self.session_list)
            // The open session's header Delete, with its ordinary question (R-X3S14), unless a
            // dialog, menu or question keeps the keyboard (a popover that never takes focus, such as a terminal link's
            // destination display, does not). Taken whatever the header does with it, as a once-per-press
            // shortcut's handler must be (`actions.rs`).
            //
            // On a Mac the chord is Cmd+W, which closes the shown shell tab instead when one is shown
            // ([`MainView::delete_or_close_tab`]).
            .on_action(cx.listener(|main, _: &DeleteSession, window, cx| {
                if main.keyboard_held_elsewhere(window, cx) {
                    return;
                }
                main.delete_or_close_tab(crate::actions::THIS_PLATFORM, window, cx);
            }))
            // New terminal tab and the Linux Close terminal tab, refused the way Delete is, and taken whatever the
            // terminals do with them, as a once-per-press shortcut's handler must be (`actions.rs`).
            .on_action(cx.listener(|main, _: &NewTerminalTab, window, cx| {
                if !main.keyboard_held_elsewhere(window, cx) {
                    SessionPane::new_terminal_tab(&main.session_pane, window, cx);
                }
            }))
            .on_action(cx.listener(|main, _: &CloseTerminalTab, window, cx| {
                if !main.keyboard_held_elsewhere(window, cx) {
                    SessionPane::close_shown_terminal_tab(&main.session_pane, window, cx);
                }
            }))
            // Taken whatever the editor does with it, as a once-per-press shortcut's handler must be (`actions.rs`).
            .on_action(cx.listener(|main, _: &RenameSession, window, cx| {
                if !SessionPane::surface_is_composing(&main.session_pane, window, cx) {
                    session_list::rename::open_for_selected(window, cx);
                }
            }))
            // R-54J4H reaches through dialogs and menus. A composing TextInput has already stopped the
            // action at the field. Check the terminal here and consume the chord even with no card.
            .on_action(cx.listener(|main, _: &FocusApprovalCard, window, cx| {
                if !SessionPane::surface_is_composing(&main.session_pane, window, cx) {
                    crate::focus::focus_approval_card(window, cx);
                }
            }))
            .on_action(cx.listener(|main, _: &ToggleSessionListFocus, window, cx| {
                main.toggle_session_list_focus(window, cx);
            }))
            // Outside a layer the command must also work when focus rests on the window root.
            .when(state == ChannelState::Connected && !layer_open, |ground| {
                ground.on_action(cx.listener(Self::open_settings))
            })
            // Taken whatever the switcher does with it, as a once-per-press shortcut's handler must be (`actions.rs`).
            // The switcher holds the list weakly, so that a pick can show the session it opened.
            .on_action({
                let list = list.clone();
                move |_: &QuickSwitcher, window, cx| {
                    session_list::quick_switcher::open(list.clone(), Mode::Sessions, window, cx)
                }
            })
            // The template list is the switcher listing templates only; taken the same way, for the same reason.
            .on_action(move |_: &TemplateList, window, cx| {
                session_list::quick_switcher::open(list.clone(), Mode::Templates, window, cx)
            })
            // R-VM3S6. A modal owns its keys. Outside it a refused shortcut
            // explains the wait without switching away from the current panel.
            .on_action(move |_: &NewSession, window, cx| {
                if !layers::focus_layer_open(window, cx) {
                    if let Some(reason) = session_list::menu::launcher_wait(cx) {
                        launcher::launch::report_wait(reason, window, cx);
                    } else {
                        session_list::open_new(&new_list, None, window, cx);
                    }
                }
            })
            // Taken whatever the overview does with it, as a once-per-press shortcut's handler must be (`actions.rs`).
            // Check the focused terminal's marked text at dispatch. Native input handling may already have processed
            // the key by the time this action reaches the main view.
            .on_action(cx.listener(|main, _: &ShowKeyboardShortcuts, window, cx| {
                if !SessionPane::surface_is_composing(&main.session_pane, window, cx) {
                    crate::shortcuts::open_from_chord(window, cx);
                }
            }))
            // Taken whatever the sequence does with it, as a once-per-press shortcut's handler must be (`actions.rs`).
            // Called outside an update of this view, because the prefix can bring back a waiting New form, which reads
            // this view to return the sidebar from its Hosts panel (`session_list::show_sessions`).
            .on_action({
                let main = cx.weak_entity();
                move |_: &BeginSequence, window, cx| {
                    let anchor = main.read_with(cx, |main, _| main.pane_anchor.clone());
                    templates::begin_sequence(anchor.ok().flatten(), window, cx)
                }
            })
            // The terminal text size shortcut works wherever focus is while a terminal is open (R-WQ1JJ), a direct
            // agent's surface counting as one (R-Q52B9, `text_size::enroll`); the terminal area steps every open surface
            // together.
            .on_action(|_: &crate::actions::IncreaseTerminalTextSize, _, cx| {
                if crate::terminal::text_size::any_terminal_open(cx) {
                    crate::terminal::text_size::step(1, cx);
                }
            })
            .on_action(|_: &crate::actions::DecreaseTerminalTextSize, _, cx| {
                if crate::terminal::text_size::any_terminal_open(cx) {
                    crate::terminal::text_size::step(-1, cx);
                }
            })
            .on_action(cx.listener(|main, _: &PreviousTerminalTab, window, cx| {
                main.step_terminal_tab(TabStep::Previous, window, cx);
            }))
            .on_action(cx.listener(|main, _: &NextTerminalTab, window, cx| {
                main.step_terminal_tab(TabStep::Next, window, cx);
            }))
            // Taken whatever the quick launch does with it, as a once-per-press shortcut's handler must be
            // (`actions.rs`); the dispatcher decides whether it may act here at all.
            .on_action(|_: &QuickLaunch, window, cx| templates::quick_launch(window, cx))
            // A number key's chord, the same way: it reaches the ground from wherever focus is, since the physical-key
            // table dispatches it to the focused element (`actions.rs`).
            .on_action(|key: &TemplateNumberKey, window, cx| {
                templates::number_key(key.digit, window, cx)
            })
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::color(palette.bg_0))
            .text_color(theme::color(palette.fg_0))
            .font_family(crate::assets::UI_FONT)
            // The Linux window's own title bar, where the compositor draws none, above everything else.
            .children(linux_title_bar::bar(
                "main-title-bar",
                crate::bootstrap::WINDOW_TITLE,
                "Close Farhelm",
                window,
                cx,
            ))
            .child(div().flex_1().min_h_0().w_full().child(body))
            // Once for the whole window: it lets the title band pair a double-click with the press before it, wherever
            // that press was (`desktop::title_band`).
            .child(title_band::watch_presses())
            // Once for the whole window: a press anywhere cancels an armed sequence (`templates::armed`).
            .child(templates::watch_sequence_presses());
        root::wrap(ground, &self.root, window, cx)
    }
}

/// What the window says while the channel is not connected, with the one action the state offers, if any.
///
/// The words are announced to a screen reader when the screen appears and when a change of state changes them, since
/// the window has just stopped working under the user (R-AMCX3). Their id is constant, so a new state is new words on
/// the same element and is read out once.
fn inert(state: &ChannelState, cx: &App) -> AnyElement {
    let palette = theme::palette(cx);
    let (message, action): (SharedString, Option<Button>) = match state {
        ChannelState::Connecting | ChannelState::Connected => {
            ("Connecting to the helm…".into(), None)
        }
        ChannelState::Reconnecting => ("Reconnecting to the helm…".into(), None),
        ChannelState::Displaced => (
            "Another window took over this helm.".into(),
            Some(
                Button::new(
                    "connection-take-back",
                    "Take back",
                    HoverHelp::tooltip(
                        "Use this window instead. The other window will be disconnected.",
                    ),
                    Role::Button,
                )
                .help_below()
                .tier(Tier::Primary)
                .on_click(|_, _, cx| {
                    if let Some(connection) = session::connection(cx) {
                        connection.read(cx).take_back();
                    }
                }),
            ),
        ),
        ChannelState::CannotConnect { .. } => (
            "Couldn't connect — the helm refused this window.".into(),
            Some(
                Button::new(
                    "connection-retry",
                    "Retry",
                    HoverHelp::tooltip("Try connecting to the helm again"),
                    Role::Button,
                )
                .help_below()
                .tier(Tier::Primary)
                .on_click(|_, _, cx| {
                    if let Some(connection) = session::connection(cx) {
                        connection.read(cx).retry();
                    }
                }),
            ),
        ),
        ChannelState::HelmEnded => ("The helm stopped.".into(), None),
    };
    // R-7V291: startup screens keep their content clear of the native controls. In the macOS
    // window a strip of the title band runs across the screen's top, as tall as the band, as the old window's startup
    // pages kept 48 pixels there (`padding-top: 48px`); unlike the old padding the strip also moves the window, which
    // with the app owning the title bar's drag would otherwise have no place to be grabbed until the helm connects.
    let content = div()
        .flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .child(
            div()
                .text_size(metrics::TEXT_MD)
                .text_color(theme::color(palette.fg_1))
                .child(
                    HostSentence::new("connection-status")
                        .text(message)
                        .announced(Live::Polite),
                ),
        )
        .children(action);
    div()
        .size_full()
        .flex()
        .flex_col()
        .children(title_band::strip("connection-titlebar", Row::EmptyPane))
        .child(content)
        .into_any_element()
}

/// Whether `notice` shows as a banner across the top of the window. Exhaustive, so a new notice decides where it is
/// drawn: a late answer to an approval card shows in the approval region above its waiting list, as the old app drew it
/// (`approvals.rs` at `24bc0580`), not across the window.
///
/// Add a new kind that shows as a banner to the test `every_window_notice_is_announced_in_its_own_words` as well: its
/// list is written by hand, so it cannot miss a kind by itself.
fn is_banner(notice: &Notice) -> bool {
    match notice {
        Notice::ConnectionLost
        | Notice::WaitingLaunch(_)
        | Notice::TemplateChoices(_)
        | Notice::UpgradeHighlightsOptOutFailed
        | Notice::HostSetupNotStarted
        | Notice::HostCommand(_)
        | Notice::UpdateAllNotStarted
        | Notice::HostQuestionStays(_)
        | Notice::VoiceInputFailed(_)
        | Notice::MicrophoneNotChanged(..)
        | Notice::KeptRecording(_)
        | Notice::TransferDropped(_)
        | Notice::SessionsSkipped(_)
        | Notice::InterruptedUpload(_)
        | Notice::UploadFailed(_)
        | Notice::DownloadEnded(_)
        | Notice::CopyInterrupted(_)
        | Notice::TabCloseRefused(_)
        | Notice::TypingDiscarded(_) => true,
        Notice::LateAnswer { .. } => false,
    }
}

/// Leave room for the workspace even when several transfer notices are waiting for Dismiss. A new or restored
/// stack reveals its latest notice without moving keyboard focus. Tab can still reach earlier Dismiss buttons.
///
/// The region is not live. Its buttons would be announced with the words, so each banner announces its own words
/// ([`banner`]).
pub(crate) fn notice_banners(
    posted: Vec<(u64, Notice)>,
    reveal_latest: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let scroll = scroll_handle("window-notice-scroll".into(), window, cx);
    // An interrupted batch can fill more than the whole region. Reveal its outcome first in that case.
    // scroll_to_item measures direct children, so each banner needs to be a child of the scrolling div.
    if reveal_latest && matches!(posted.last(), Some((_, Notice::InterruptedUpload(_)))) {
        scroll.scroll_to_item(posted.len() - 1);
    } else if reveal_latest {
        scroll.scroll_to_bottom();
    }
    let banners = div()
        .id("window-notice-banners")
        .debug_selector(|| "window-notice-banners".into())
        .role(Role::Region)
        .aria_label("Notices")
        .flex_none()
        .min_h_0()
        .max_h(relative(0.5))
        .overflow_y_scroll()
        .children(posted.into_iter().map(banner));
    crate::focus::scroll_region(scroll_from_controls(banners, &scroll), &scroll)
}

/// Keep Hide notice's focus across a save failure, but not a press begun before the warning
/// appeared (R-3J7J9). Each recording has its own presentation history, so an unrelated redraw
/// or a change to another recording doesn't interrupt a click.
#[derive(IntoElement)]
struct RecordingBanner(std::rc::Rc<notices::KeptRecording>, HostSentence);

impl RenderOnce for RecordingBanner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self(kept, words) = self;
        let id = kept.id;
        let key = SharedString::from(format!("voice-notice-save-status-{id}"));
        let status = window
            .use_keyed_state(key, cx, |_, _| ActionFrame::default())
            .update(cx, |frame, _| frame.capture(kept.saved, (), window));
        crate::voice::notice::banner(&kept, words, move |cx| {
            if let Some(&saved) = status.shown_before_press(cx) {
                crate::voice::recordings::dismiss(id, saved, cx);
            }
        })
    }
}

/// One shared notice can change forms during a click. Keep one previous presentation so a held
/// press can still reach its form across one change. After two changes neither snapshot qualifies.
#[derive(Default)]
struct LaunchFrames {
    current: ActionFrame<EntityId>,
    previous: Option<ShownAction<EntityId>>,
}

/// The button ids and the presentation history belong to the kind of notice, even across reports.
/// Keep the history only while this window draws that banner.
#[derive(IntoElement)]
struct LaunchBanner(std::rc::Rc<notices::WaitingLaunch>, HostSentence);

impl RenderOnce for LaunchBanner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self(launch, words) = self;
        let kind = launch.kind;
        let key = SharedString::from(format!("notice-forms-{}", kind.id()));
        let (current, previous) = window
            .use_keyed_state(key, cx, |_, _| LaunchFrames::default())
            .update(cx, |frames, _| {
                // A key can cause several draws before presentation. Only a shown form can have
                // been under the pointer, so don't let an intermediate draw displace it.
                if let Some(last) = frames.current.current()
                    && last.shown().is_some_and(|form| *form != launch.form)
                {
                    frames.previous = Some(last);
                }
                (
                    frames.current.capture(launch.form, (), window),
                    frames.previous.clone(),
                )
            });
        let open = current.clone();
        open_launcher_banner(&launch, words, move |window, cx| {
            if let Some(&form) = open
                .shown_before_press(cx)
                .or_else(|| previous.as_ref()?.shown_before_press(cx))
            {
                launcher::launch::open_behind(kind, form, window, cx);
            }
        })
        .action(
            dismiss_button(format!("notice-dismiss-{}", kind.id())).on_click(move |_, _, cx| {
                // Dismissing the previous presentation must leave the current one up.
                if let Some(&form) = current.shown_before_press(cx) {
                    notices::dismiss_launch(kind, form, cx);
                }
            }),
        )
    }
}

/// Keep the count available to assistive technology outside the live sentence. Opening an older form
/// can change just that count, which shouldn't announce the newest form again (R-AMCX3).
///
/// Notices of different kinds can be up together. Open launcher and Dismiss each need an id
/// per kind because only the first button with a given id would take a press.
fn open_launcher_banner(
    launch: &notices::WaitingLaunch,
    words: HostSentence,
    open: impl Fn(&mut Window, &mut App) + 'static,
) -> Banner {
    let kind = launch.kind;
    let content = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .min_w_0()
        .child(words)
        .when(launch.more > 0, |row| {
            row.child(
                HostSentence::new(SharedString::from(format!("notice-more-{}", kind.id())))
                    .text(format!("(+{} more waiting)", launch.more)),
            )
        });
    Banner::new(content).flush_wrapped_actions().lead_action(
        Button::new(
            SharedString::from(format!("notice-open-launcher-{}", kind.id())),
            "Open launcher",
            HoverHelp::tooltip(launch.help()),
            Role::Button,
        )
        .on_click(move |_, window, cx| open(window, cx)),
    )
}

/// A banner whose words send the user to a setting, with a button that opens Settings there (R-9BKQW), hovering as
/// `help` says. A press that opens Settings also withdraws the notice, as Open launcher does for a launch notice: the
/// user is acting on it, so it has nothing left to say. The button's id names the notice, as Open launcher's does and
/// for the same reason.
fn open_settings_banner(
    notice: &Notice,
    words: HostSentence,
    link: Link,
    help: &'static str,
) -> Banner {
    let pressed = notice.clone();
    Banner::new(words).lead_action(
        Button::new(
            SharedString::from(format!("notice-open-settings-{notice:?}")),
            link.label(),
            HoverHelp::tooltip(help),
            Role::Button,
        )
        .on_click(move |_, window, cx| {
            let mark = Mark::take(cx);
            // Settings names the control that opened it so closing can return focus there. This button goes away with
            // its notice, so nothing is left to return to, and a handle no control draws says so: closing puts focus
            // back where it was before the press, or home when this button held it (R-DK175, R-S0XCJ).
            let opener = cx.focus_handle();
            if link.open(&opener, &mark, window, cx).is_some() {
                notices::withdraw(pressed.clone(), cx);
            }
        }),
    )
}

/// A banner for a message that shows only in Hosts, with a button that opens Hosts there (R-1AZV3), hovering as `help`
/// says. Opening Hosts withdraws the notice by itself (`hosts::status`), however the user got there.
fn open_hosts_banner(notice: &Notice, words: HostSentence, help: &'static str) -> Banner {
    Banner::new(words).lead_action(
        Button::new(
            SharedString::from(format!("notice-open-hosts-{notice:?}")),
            "Open Hosts",
            HoverHelp::tooltip(help),
            Role::Button,
        )
        .on_click(|_, window, cx| crate::session_list::open_hosts(window, cx)),
    )
}

/// All dismissible banners use the same control, including the ones that check which report was shown.
fn dismiss_button(id: String) -> Button {
    Button::new(
        SharedString::from(id),
        "Dismiss",
        HoverHelp::tooltip("Dismiss this notice"),
        Role::Button,
    )
}

/// One posted notice as a banner across the top of the window, with the way to dismiss it.
///
/// A successful background download and a continuing host removal get the neutral band (R-M97AP).
/// Both tones keep the old detach banner's layout, with the button right after the text.
/// Visible to the crate so the goldens can pin it.
///
/// Every notice's words are built here, readable and announced to a screen reader when the banner appears
/// (R-AMCX3). Their id comes from `sequence`, the post's own number ([`notices::posted_with_sequence`]): a redraw
/// keeps it and announces nothing, while the same notice reported again gets a new one and is announced again. The
/// buttons' ids name the notice instead, so focus on one survives the second report.
pub(crate) fn banner((sequence, notice): (u64, Notice)) -> AnyElement {
    let words = notice
        .sentence(("notice-words", sequence))
        .announced(Live::Polite);
    // What a notice offers besides dismissing it, before Dismiss. Exhaustive, so a new notice decides.
    let banner = match &notice {
        // Plain notices offer only Dismiss. Late answers are drawn in the approval region (see [`is_banner`]).
        Notice::ConnectionLost
        | Notice::LateAnswer { .. }
        | Notice::VoiceInputFailed(_)
        | Notice::MicrophoneNotChanged(..)
        | Notice::TransferDropped(_)
        | Notice::TemplateChoices(_)
        | Notice::SessionsSkipped(_) => Banner::new(words),
        Notice::UpgradeHighlightsOptOutFailed => open_settings_banner(
            &notice,
            words,
            Link::WhatsNew,
            "Open the setting that turns off What's new popups",
        ),
        Notice::HostSetupNotStarted | Notice::UpdateAllNotStarted => {
            open_hosts_banner(&notice, words, "Open Hosts to see why it didn't start")
        }
        // As above, but the message can be under the host's row, so the button leads there.
        Notice::HostCommand(command) => {
            let host = command.host();
            Banner::new(words)
                .when(command.neutral_banner(), Banner::neutral)
                .flush_wrapped_actions()
                .lead_action(
                    Button::new(
                        SharedString::from(format!("notice-open-host-{host}")),
                        "Open Hosts",
                        HoverHelp::tooltip("Show this host in Hosts"),
                        Role::Button,
                    )
                    .on_click(move |_, window, cx| {
                        crate::session_list::open_host(host, Mark::take(cx), window, cx);
                    }),
                )
        }
        Notice::HostQuestionStays(question) => open_settings_banner(
            &notice,
            words,
            Link::HostQuestion(*question),
            match question {
                HostQuestion::Setup => "Open \"Set up new hosts without asking\" in Settings",
                HostQuestion::Remove => "Open \"Remove hosts without asking\" in Settings",
            },
        ),
        Notice::WaitingLaunch(launch) => {
            return LaunchBanner(launch.clone(), words).into_any_element();
        }
        Notice::DownloadEnded(download) => Banner::new(words)
            .flush_wrapped_actions()
            .when(download.end().neutral_banner(), Banner::neutral),
        Notice::InterruptedUpload(_)
        | Notice::UploadFailed(_)
        | Notice::CopyInterrupted(_)
        | Notice::TabCloseRefused(_)
        | Notice::TypingDiscarded(_) => Banner::new(words).flush_wrapped_actions(),
        // Only a session that still exists can show the recording again if we hide its notice.
        // Remember that choice with the recording.
        Notice::KeptRecording(kept) => {
            return RecordingBanner(kept.clone(), words).into_any_element();
        }
    };
    let dismiss = match &notice {
        Notice::InterruptedUpload(upload) => {
            format!("notice-dismiss-interrupted-upload-{}", upload.key())
        }
        Notice::UploadFailed(upload) => format!("notice-dismiss-failed-upload-{}", upload.key()),
        Notice::DownloadEnded(download) => format!("notice-dismiss-download-{}", download.key()),
        Notice::CopyInterrupted(copy) => format!("notice-dismiss-copy-{}", copy.key()),
        Notice::SessionsSkipped(skipped) => {
            format!("notice-dismiss-skipped-sessions-{}", skipped.key())
        }
        Notice::TabCloseRefused(refused) => {
            format!("notice-dismiss-refused-tab-close-{}", refused.key())
        }
        Notice::TypingDiscarded(discard) => {
            format!("notice-dismiss-discarded-typing-{}", discard.key())
        }
        Notice::HostCommand(command) => format!("notice-dismiss-host-{}", command.host()),
        _ => format!("notice-dismiss-{notice:?}"),
    };
    banner
        .action(
            dismiss_button(dismiss)
                // Host command banners compare equal across different reports for the same host.
                // Hosts needs the post number the button was drawn for, even to withdraw it.
                .on_click(move |_, _, cx| match &notice {
                    Notice::HostCommand(_)
                    | Notice::HostSetupNotStarted
                    | Notice::UpdateAllNotStarted => {
                        crate::hosts::dismiss_notice(sequence, &notice, cx);
                    }
                    _ => notices::withdraw(notice.clone(), cx),
                }),
        )
        .into_any_element()
}
