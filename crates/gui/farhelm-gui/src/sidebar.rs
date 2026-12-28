//! The sidebar draws the app header above the session list, narrowing to fit beside the main pane (R-3WZ1J).
//!
//! `CONTRACT/desktop-chrome-and-ui.md` (the resize, R-VJJZA to R-629FX, and the app bar, R-TWR1P and R-N25GD;
//! `desktop/INTERNALS.md` has the app bar's contents, R-Z7WHP to R-S1EJY). Ported from the old app's
//! `.app-sidebar` column, its `app_bar.rs` and the `sidebar-width.js` script with its `.sidebar-resize-handle`, at the
//! reference commit. The column is, top to bottom, the app header ([`header`]: the wordmark and the version readout,
//! across the whole sidebar, the host rail's column included), a warning if this copy cannot update here (R-T6ZEB),
//! and the session list, whose own row holds the host rail and the list beside it.
//!
//! - **The width is a helm preference.** It is [`Preferences::sidebar_width`], the whole sidebar with the 56-pixel
//!   collapsed rail included, shared by every client of the helm (the maintainer's decision of 2026-11-13; the old app
//!   kept it per device and nothing carries over), and [`default_width`] while it is unset. The view keeps no copy of
//!   it beyond the hold below: it reads the store as it draws, so a change the helm pushes moves the sidebar too.
//! - **A drag follows every move and writes once.** While the primary button is held on the divider, the sidebar takes
//!   the pointer's width within the window and preference limits. The helm hears only the width the drag ended at,
//!   as the old script persisted "completed gestures, never every pointer sample". A drag that ends without
//!   its release being seen (the window never got it) ends the same way, at the last width it showed. A press and
//!   release that moved nothing writes nothing.
//! - **Double-click and the arrows write at once.** A double-click on the divider resets to the default and writes it;
//!   Left and Right on the focused divider step by [`STEP`] and keep focus. A step writes even at the preference
//!   limits, except where it would lose a wider preference at the window's limit (R-HMEQP).
//! - **What it set, it shows until the helm answers.** A write takes a moment to come back as a pushed preference, and
//!   in that moment the store still holds the width from before. So the width this window last sent is held and shown
//!   until the helm replies to it, by which time the store holds it (the helm pushes a command's changes before its
//!   reply); a second press meanwhile steps from the held width, not the stale one. Only the latest write's reply drops
//!   the hold, so an earlier reply cannot pull the sidebar back. A refused write drops it too, and the sidebar shows
//!   what the helm stores. R-51HMW allows this hold (R-Z9VG6, decided by the migration's orchestrator on 2026-11-14),
//!   and it must stay that narrow: only the width the user is moving, only until its write's reply. The helm refuses a
//!   width outside the range rather than clamping it, which is why every width is clamped before it is sent.
//!
//! - **Expanding the rail widens what is shown, never what is stored.** While the host rail is expanded
//!   ([`SessionList::rail_expanded`]), the sidebar shows its width plus the expanded rail's extra 164 pixels, taken from
//!   the main pane, so the session list beside the rail keeps its width ([`shown_width`], the old `shownWidth`). In a
//!   window too narrow for that, the sidebar grows only as far as leaves the pane its floor, and the session list gives
//!   up the rest. The divider reports and changes the width that would show with the rail collapsed (R-629FX).
//!   If even that width has to narrow, the saved width comes back when the window grows. Neither resizing the window
//!   nor dragging back to the narrowed width replaces it (R-3WZ1J).
//!
//! The drag and the hold belong to the UI session ([`PerSession`]): a reset forgets both, and the sidebar draws what
//! the new snapshot holds.
//!
//! The divider sits between the sidebar's column and the pane, over the column's 1-pixel edge and 4 pixels of the pane
//! ([`DIVIDER_REACH`]), as the old handle did. It cannot stay inside the sidebar: each row's actions-menu button sits 2
//! pixels inside the column's inner edge, so a 5-pixel strip there would cover part of every button, and a strip that
//! missed them would be narrower than the old 5-pixel hit area. The 4 pixels it reaches into the pane land in the
//! terminal's 8-pixel padding (`PANE_PADDING` in `terminal/attached.rs`). It is drawn in two parts
//! ([`crate::components::Divider`] has the whole reason): the strip, the tab stop drawn here after the column, so Tab
//! and assistive technology meet it between the sidebar and the pane; and its grip, which takes the pointer, drawn by
//! the main view after the pane ([`Sidebar::grip`]), since GPUI gives the pointer to whatever is drawn last and the
//! pane would otherwise take the 4 pixels the divider reaches over.
//!
//! The sidebar also draws the help edge its controls' beside-placed hover help sits against ([`layers::beside_edge`];
//! lists and dialogs elsewhere draw their own). It is drawn on a borderless box around the bordered
//! column, the host rail and the list included: a tracker covers the box inside its element's border, and the old app
//! measured the help's 6-pixel gap from outside the column's 1-pixel right border, so drawing it on the column itself
//! would put help a pixel nearer than the old app did. Without it, help that asks to sit beside the sidebar takes
//! ordinary placement.

mod header;

#[cfg(test)]
pub(crate) use header::header_row;
#[cfg(test)]
mod tests;

use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::ui_channel::{PREFERENCES_KEY, Preferences, SIDEBAR_WIDTH_RANGE};
use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, ParentElement, Pixels, Render, StatefulInteractiveElement as _, Styled, Window,
    div, prelude::FluentBuilder as _, px,
};

use crate::components::{Divider, DividerDrag, DividerStep, HoverHelp, Role};
use crate::desktop::{MovedApp, linux_title_bar, title_band, updates};
use crate::session::{self, PerSession};
use crate::session_list::SessionList;
use crate::session_list::host_rail::expansion;
use crate::theme::{self, metrics};
use crate::update_readout::view::VersionReadout;
use crate::{layers, operations, render_count};

/// The sidebar's width while the helm stores none: `--sidebar-width`'s default, the rail included, which the theme
/// keeps as [`metrics::SIDEBAR_WIDTH`] (the screenshot goldens draw the session list at it too).
pub fn default_width() -> u32 {
    f32::from(metrics::SIDEBAR_WIDTH).round() as u32
}

/// How far Left or Right on the focused divider moves the width.
pub const STEP: u32 = 10;

/// The main pane's floor. Only once both panes reach their minimum widths can the row overflow (R-3WZ1J).
pub const MAIN_PANE_MIN_WIDTH: Pixels = px(320.);

/// How far the divider reaches over the pane beside the sidebar (the old handle's `margin-right: -4px`).
const DIVIDER_REACH: Pixels = px(4.);

/// Fit the preferred width and any rail expansion in the window's content area (R-3WZ1J). Ask with
/// `expanded = false` for the divider's value even when expanded, so no part of the expansion gets saved.
///
/// Leave two pixels beyond the main pane's floor where possible. One would trigger [`header_floats`], so
/// expanding the rail could move the macOS app header into the window's top row.
pub(crate) fn shown_width(width: u32, expanded: bool, viewport: Pixels) -> u32 {
    let target = width + if expanded { expansion::EXTRA } else { 0 };
    let room = (f32::from(viewport - MAIN_PANE_MIN_WIDTH) - 2.)
        .floor()
        .max(0.) as u32;
    target.min(room).max(*SIDEBAR_WIDTH_RANGE.start())
}

/// The divider's width: the old handle's 5-pixel strip, one pixel over the sidebar's edge and the rest over the pane.
const DIVIDER_WIDTH: Pixels = px(5.);

/// The divider's hover help, the old handle's tooltip.
const DIVIDER_HELP: &str = "Drag to resize the sidebar, or double-click to reset";

/// The sidebar view. The main view holds one for the window's life, around the session list it also holds.
pub struct Sidebar {
    /// The list below the header, the same entity the main view hands its shortcuts to.
    session_list: Entity<SessionList>,
    /// What belongs to the current UI session alone: the drag in progress and the width held until the helm answers.
    current: PerSession<Current>,
    /// The divider's focus handle, a tab stop. Kept here rather than in the divider's element state, so it survives the
    /// frames in which the window is inert and draws no sidebar.
    divider_focus: FocusHandle,
    /// The version readout, while the desktop updater runs (`update_readout::view`); without one the header draws the
    /// plain build text. Kept here, for the window's life, rather than in the header's element state, so Up to date's
    /// five seconds and a dismissal survive the header moving into the narrow window's top row and back.
    readout: Option<Entity<VersionReadout>>,
}

/// The sidebar's state in one UI session.
#[derive(Default)]
struct Current {
    /// The drag in progress, if one is.
    drag: Option<Drag>,
    /// The width this window last sent and the number it was sent under, shown until the helm replies to it, ahead of
    /// the store as R-51HMW allows.
    held: Option<(u64, u32)>,
    /// How many widths this UI session sent; the last one's number.
    sent: u64,
}

impl Current {
    /// What the user would get after widening the window and ending an unchanged drag. A step can
    /// arrive with the mouse down, when the drag's narrowed width already hides this value.
    fn preferred(&self, cx: &App) -> u32 {
        self.held.map_or_else(|| stored(cx), |(_, width)| width)
    }
}

/// A drag on the divider: where it started and what it shows now.
#[derive(Clone, Copy, Debug)]
struct Drag {
    /// The pointer's horizontal position when the button went down.
    start_x: Pixels,
    /// The divider's value at the press, after narrowing and without the rail's extra pixels.
    start_width: u32,
    /// The width the latest move gave.
    width: u32,
}

impl Sidebar {
    /// The main view keeps the sidebar entity across a disconnect, even though it stops drawing the header.
    pub(crate) fn suspend_update_reminder(&self, cx: &mut App) {
        if let Some(readout) = &self.readout {
            readout.update(cx, |readout, _| readout.suspend_reminder());
        }
    }

    /// The retained readout, including during frames where the channel is disconnected.
    #[cfg(test)]
    pub(crate) fn update_readout(&self) -> Option<Entity<VersionReadout>> {
        self.readout.clone()
    }

    /// The sidebar around `session_list`.
    pub fn new(session_list: Entity<SessionList>, cx: &mut Context<Self>) -> Self {
        Sidebar {
            session_list,
            current: PerSession::default(),
            divider_focus: cx.focus_handle().tab_stop(true),
            readout: updates::entity(cx)
                .map(|updater| cx.new(|cx| VersionReadout::new(updater, cx))),
        }
    }

    /// A drag takes precedence over an unanswered write and the stored width (R-Z9VG6).
    fn width(&mut self, cx: &App) -> u32 {
        let current = self.current.current(cx);
        current
            .drag
            .map_or_else(|| current.preferred(cx), |drag| drag.width)
    }

    /// The column's outer edge includes whatever part of the rail expansion fits.
    fn shown(&mut self, window: &Window, cx: &App) -> u32 {
        let expanded = self.session_list.read(cx).rail_expanded(cx);
        shown_width(
            self.width(cx),
            expanded,
            linux_title_bar::content_area(window).size.width,
        )
    }

    /// Measure the whole gesture from the narrowed width. Returning there leaves the original preference
    /// (including any unanswered write) alone, even after showing a narrower width along the way.
    fn drag(&mut self, event: DividerDrag, viewport: Pixels, cx: &mut Context<Self>) {
        match event {
            DividerDrag::Start(x) => {
                let width = shown_width(self.width(cx), false, viewport);
                self.current.current(cx).drag = Some(Drag {
                    start_x: x,
                    start_width: width,
                    width,
                });
                cx.notify();
            }
            DividerDrag::Move(x) => {
                let current = self.current.current(cx);
                let Some(drag) = current.drag.as_mut() else {
                    return;
                };
                let width = clamp(
                    f64::from(drag.start_width) + f64::from(f32::from(x - drag.start_x)),
                    viewport,
                );
                if width != drag.width {
                    drag.width = width;
                    cx.notify();
                }
            }
            DividerDrag::End => {
                let Some(drag) = self.current.current(cx).drag.take() else {
                    return;
                };
                // The window can shrink between a move and release. A change hidden entirely by that
                // resize should leave the preference alone, just like dragging back to the limit.
                let target = shown_width(drag.width, false, viewport);
                if target != shown_width(drag.start_width, false, viewport) {
                    self.save_resize(target, viewport, cx);
                }
                cx.notify();
            }
        }
    }

    /// Left and Right step from the divider's current value, including earlier unanswered steps.
    fn step(&mut self, step: DividerStep, viewport: Pixels, cx: &mut Context<Self>) {
        let width = shown_width(self.width(cx), false, viewport);
        let next = match step {
            DividerStep::Back => width.saturating_sub(STEP),
            DividerStep::Forward => width + STEP,
        };
        self.save_resize(clamp(f64::from(next), viewport), viewport, cx);
    }

    /// A step at either end of the preference range still writes. A step or drag to the window's limit
    /// must never replace a wider preference (R-3WZ1J). Double-click deliberately bypasses this check.
    fn save_resize(&mut self, target: u32, viewport: Pixels, cx: &mut Context<Self>) {
        let preferred = self.current.current(cx).preferred(cx);
        if preferred <= target || shown_width(preferred, false, viewport) != target {
            self.write(target, cx);
        }
    }

    /// A double-click on the divider: back to the default, written at once.
    fn reset(&mut self, cx: &mut Context<Self>) {
        self.current.current(cx).drag = None;
        self.write(default_width(), cx);
    }

    /// Send `width` as the helm's `sidebar_width` preference and hold it on screen until the helm replies (R-51HMW; see
    /// the module docs). The write is a keyless one ([`operations::send`]): nothing draws it busy and no refusal is
    /// kept for it. Any reply ends the hold if it is to the latest write, a refusal and a command the channel lost
    /// included, so the sidebar then shows what the helm stores; a failure is logged, never shown. A reset drops the
    /// reply, and the hold goes with the UI session's state. While the window is inert nothing is sent: the sidebar is
    /// not drawn then, so nothing calls this.
    fn write(&mut self, width: u32, cx: &mut Context<Self>) {
        let path = match ApiPath::api(&["preferences"]) {
            Ok(path) => path,
            Err(error) => {
                tracing::warn!(%error, "could not save the sidebar's width");
                return;
            }
        };
        let current = self.current.current(cx);
        current.sent += 1;
        let number = current.sent;
        current.held = Some((number, width));
        let sidebar = cx.weak_entity();
        operations::send(
            Method::Put,
            path,
            Some(serde_json::json!({ "sidebar_width": width })),
            "PUT /api/preferences",
            cx,
            move |answer, cx| {
                if let Err(reason) = answer {
                    tracing::warn!(?reason, "could not save the sidebar's width");
                }
                // A reply to anything but the latest write leaves the latest one held.
                let _ = sidebar.update(cx, |sidebar, cx| {
                    let current = sidebar.current.current(cx);
                    if current.held.is_some_and(|(held, _)| held == number) {
                        current.held = None;
                        cx.notify();
                    }
                });
            },
        );
        cx.notify();
    }

    /// The strip and grip share a divider value that excludes the rail's extra pixels. Take the viewport
    /// again at each input event, since it can change during a drag.
    fn divider(&self, width: u32, window: &Window, cx: &mut Context<Self>) -> Divider {
        let (dragged, stepped, reset) = (cx.weak_entity(), cx.weak_entity(), cx.weak_entity());
        Divider::new(
            "sidebar-divider",
            "Sidebar width",
            HoverHelp::tooltip(DIVIDER_HELP),
            Role::Splitter,
            &self.divider_focus,
            shown_width(
                width,
                false,
                linux_title_bar::content_area(window).size.width,
            ),
            SIDEBAR_WIDTH_RANGE,
        )
        .on_drag(move |event, window, cx| {
            let viewport = linux_title_bar::content_area(window).size.width;
            let _ = dragged.update(cx, |sidebar, cx| sidebar.drag(event, viewport, cx));
        })
        .on_step(move |step, window, cx| {
            let viewport = linux_title_bar::content_area(window).size.width;
            let _ = stepped.update(cx, |sidebar, cx| sidebar.step(step, viewport, cx));
        })
        .on_double_click(move |_, cx| {
            let _ = reset.update(cx, |sidebar, cx| sidebar.reset(cx));
        })
    }

    /// The divider's grip, for the main view to draw after the pane, in the row that holds the sidebar and the pane
    /// (which must be its positioned ancestor): over the strip's box, from the column's edge to 4 pixels into the pane.
    ///
    /// NOTE: Its position is worked out here, from the shown width ([`Self::shown`]), rather than from where the strip
    /// was drawn, so it stays over the strip only while two things hold: the sidebar starts at the row's left edge, and
    /// the window redraws whenever the shown width changes (it does: the main view and the sidebar are uncached views,
    /// redrawn on every frame, and a width change, an expansion's write and its push all notify).
    pub fn grip(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let width = self.width(cx);
        let shown = self.shown(window, cx);
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(shown as f32) - px(1.))
            .w(DIVIDER_WIDTH)
            // The grip overlaps the title rows. Its ordinary pointer block is hidden by a dialog,
            // but those same pixels must still be excluded from window dragging.
            .child(crate::desktop::title_band::exclusion())
            .child(self.divider(width, window, cx).grip())
            .into_any_element()
    }
}

impl Sidebar {
    /// The app header for the main view to draw above both panes at the narrow macOS cutoff. Otherwise
    /// the sidebar draws it in its own column.
    ///
    /// R-M3ANW: "In narrow macOS windows the app-level row stays fixed above both scrolling panes so horizontal
    /// scrolling cannot move controls under the native window buttons." The panes
    /// scroll sideways once the window cannot fit both, so a header inside the sidebar's column would slide under the
    /// traffic lights. The cutoff is the old app's `sidebar-narrow-window` class (`window width <= sidebar width + 321`
    /// in `assets/sidebar-width.js` at reference commit `24bc0580`): the pane's floor and the sidebar's 1-pixel edge.
    pub fn floating_header(&mut self, window: &Window, cx: &App) -> Option<AnyElement> {
        let width = self.shown(window, cx);
        header_floats(width, window).then(|| {
            // Here the header is drawn outside the sidebar's own row, but its controls still belong to it.
            header::header(self.readout.clone(), window, cx)
                .key_context(crate::actions::SESSIONS_CONTEXT)
                .into_any_element()
        })
    }
}

/// Whether the app header floats above both panes ([`Sidebar::floating_header`]) for a sidebar shown `width` wide.
fn header_floats(width: u32, window: &Window) -> bool {
    title_band::ON
        && linux_title_bar::content_area(window).size.width
            <= px(width as f32) + MAIN_PANE_MIN_WIDTH + px(1.)
}

/// The desktop checked the destination once at launch. Even if it was empty then, telling the user
/// unconditionally to move this copy there could have them overwrite a newer installation (R-T6ZEB).
fn location_warning(moved: MovedApp, palette: &theme::Palette) -> impl IntoElement {
    let words = match moved {
        MovedApp::Vacant => {
            "This copy can’t update here. Quit Farhelm. If there’s no Farhelm.app in Applications in \
             your home folder, move this copy there as Farhelm.app and reopen it. Don’t replace anything."
        }
        MovedApp::Installed => {
            "You opened another copy of Farhelm. This copy can’t update here. Quit and open Farhelm.app in \
             Applications in your home folder if it’s still there."
        }
        MovedApp::Uncertain => {
            "This copy can’t update here. Quit Farhelm and check Applications in your home folder first. \
             If Farhelm.app isn’t there, move this copy into that folder as Farhelm.app and reopen it. Don’t replace anything."
        }
    };
    div()
        .id("app-location-warning")
        .role(Role::Label)
        .aria_label(words)
        .flex_none()
        .w_full()
        .px(px(10.))
        .py(px(4.))
        .bg(theme::color(palette.warn_bg))
        .text_color(theme::color(palette.warn_bright))
        .text_size(metrics::TEXT_SM)
        .line_height(px(16.))
        .child(words)
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        render_count::record("sidebar", cx);
        let palette = theme::palette(cx);
        let width = self.width(cx);
        let shown = self.shown(window, cx);
        let column = div()
            .id("sidebar")
            .w(px(shown as f32))
            .flex_none()
            .h_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .bg(theme::color(palette.bg_1))
            .border_r_1()
            .border_color(theme::color(palette.border_sidebar_edge))
            .when(!header_floats(shown, window), |column| {
                column.child(header::header(self.readout.clone(), window, cx))
            })
            // Keep the warning out of the draggable title band, even when the app bar floats above both panes.
            .when_some(cx.try_global::<MovedApp>(), |column, moved| {
                column.child(location_warning(*moved, palette))
            })
            .child(div().flex_1().min_h_0().child(self.session_list.clone()));
        // The column inside a box of exactly its size with no border of its own, which records the column's outer edge
        // for help beside the sidebar (the module docs): positioned, so the edge's tracker covers it.
        let column = div()
            .relative()
            .flex()
            .flex_none()
            .h_full()
            .child(column)
            .child(layers::beside_edge("sidebar-help-edge", window, cx));
        // The column, then the divider's strip over the column's edge and reaching over the pane, its negative right
        // margin handing those pixels back so the pane starts at the column's edge. The context goes around all of it,
        // so the Sessions focus shortcut also returns home from the version readout and the divider (R-59R82).
        div()
            .key_context(crate::actions::SESSIONS_CONTEXT)
            .flex()
            .flex_row()
            .flex_none()
            .h_full()
            .child(column)
            .child(
                div()
                    .flex_none()
                    .w(DIVIDER_WIDTH)
                    .h_full()
                    .ml(px(-1.))
                    .mr(-DIVIDER_REACH)
                    .child(self.divider(width, window, cx)),
            )
    }
}

/// The width the helm stores, or the default while it stores none. A stored width outside the range (which the helm
/// reads back as unset, so no helm sends one) is the default too.
fn stored(cx: &App) -> u32 {
    session::current_store(cx)
        .and_then(|store| {
            store
                .read(cx)
                .collections()
                .get::<Preferences>(PREFERENCES_KEY)
                .and_then(|preferences| preferences.sidebar_width)
        })
        .filter(|width| SIDEBAR_WIDTH_RANGE.contains(width))
        .unwrap_or_else(default_width)
}

/// Only a whole-pixel width that fits both the helm's range and this window can be a drag or step target.
fn clamp(width: f64, viewport: Pixels) -> u32 {
    let width = (width.round() as u32).min(*SIDEBAR_WIDTH_RANGE.end());
    shown_width(width, false, viewport)
}
