//! The rail shows the running count. Only the open panel reads byte counts, since even a single
//! progress update to a view in this window makes GPUI draw the uncached session list again.
//! The panel belongs to its layer. Closing it leaves the transfers in the UI session's store.
//! Finished results outlive both. Only the user closing the panel acknowledges the ones it showed.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::{Rc, Weak};

use gpui::{
    App, AppContext as _, Context, Entity, FocusHandle, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, ScrollHandle, StatefulInteractiveElement as _,
    Styled as _, Subscription, Window, div, prelude::FluentBuilder as _, px, relative, svg,
};

use super::{Anchor, LayerId, Popover};
use crate::assets::Icon;
use crate::components::{Button, HoverHelp, MenuHeader, Role, Tier, format_size, rail_entry};
use crate::focus::{self, Mark, ReturnTo};
use crate::host_text::HostSentence;
use crate::notices::{DownloadEnd, EndedDownload};
use crate::notices_bell::{
    ENTRY_PADDING_Y, entries_stop, entry_frame, hairline, list_panel, window_cap,
};
use crate::prompt::{ActionFrame, ShownAction, when_shown};
use crate::session_list::host_rail::expansion::Expansion;
use crate::store::downloads::{DownloadId, Downloads, Running, waiting};
use crate::theme::{self, Palette};
use crate::{session, ticker};

#[cfg(test)]
pub(crate) mod tests;

const BUTTON: &str = "rail-downloads";
const PANEL: &str = "downloads-panel";
const STOP: &str = "downloads-entries-stop";
const WIDTH: f32 = 360.;
const LINE_HEIGHT: f32 = 17.;

/// Keep the toggle alive across openings so Escape can return to its original focus handle.
pub(crate) struct DownloadsButton {
    rail: Entity<Expansion>,
    focus: FocusHandle,
    anchor: Option<Anchor>,
    panel: Option<LayerId>,
    /// Only needed for a second press of the toggle. Leave no ids here after the layer goes.
    seen: Weak<RefCell<Presented>>,
}

impl DownloadsButton {
    /// Use the rail's current width even when it changed while the button was absent.
    pub(crate) fn new(rail: Entity<Expansion>, cx: &mut Context<Self>) -> Self {
        Self {
            rail,
            focus: cx.focus_handle().tab_stop(true),
            anchor: None,
            panel: None,
            seen: Weak::new(),
        }
    }

    /// Escape, Tab and a reset all close the panel without calling the button.
    fn open_panel(&self, window: &Window, cx: &App) -> Option<LayerId> {
        self.panel.filter(|id| super::is_open(*id, window, cx))
    }

    /// The open panel still needs its anchor when the last row goes. The footer can give the space
    /// back to the host column as soon as the user closes the empty panel.
    pub(crate) fn visible(&self, window: &Window, cx: &App) -> bool {
        session::download_count(cx) > 0
            || waiting(cx).is_some_and(|results| results.read(cx).counts() != (0, 0))
            || self.open_panel(window, cx).is_some()
    }

    /// Open beside this press's button. Start on the panel itself so Enter can't cancel a download
    /// before the user has moved to its button. Tab then walks the list after its toggle.
    pub(crate) fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.open_panel(window, cx) {
            // A toggle is an ordinary close. Using dismissal here would swallow the next quick press.
            if let Some(seen) = self.seen.upgrade() {
                acknowledge(&seen, cx);
            }
            super::close(id, window, cx);
            return;
        }
        let (Some(anchor), Some(downloads)) = (self.anchor.clone(), session::current_downloads(cx))
        else {
            return;
        };
        let press = Mark::take(cx);
        let view = cx.new(|cx| DownloadsPanel::new(downloads, window, cx));
        let container = view.read(cx).container.clone();
        let popover = Popover::menu(view.clone(), container.clone(), anchor.beside(), container)
            .returns_to(ReturnTo::Control(self.focus.clone()))
            .tab_through();
        self.panel = super::open_popover(popover, &press, window, cx);
        view.update(cx, |panel, _| panel.layer = self.panel);
        if let Some(id) = self.panel {
            let seen = view.read(cx).seen.clone();
            self.seen = Rc::downgrade(&seen);
            super::on_user_close(id, window, cx, move |cx| acknowledge(&seen, cx));
        }
        cx.notify();
    }
}

impl Render for DownloadsButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::render_count::record(BUTTON, cx);
        let anchor = Anchor::for_element("rail-downloads-anchor", window, cx);
        self.anchor = Some(anchor.clone());
        let expanded = self.rail.read(cx).shown(cx);
        let count = session::download_count(cx);
        let (saved, failed) = waiting(cx).map_or((0, 0), |results| results.read(cx).counts());
        let open = self.open_panel(window, cx).is_some();
        let palette = theme::palette(cx);
        let ink = theme::color(if open { palette.on_fill } else { palette.fg_1 });
        let name = format!("Downloads ({count} running, {saved} saved, {failed} failed)");
        let glyph = div()
            .flex()
            .items_center()
            .gap(px(2.))
            .child(
                svg()
                    .path(Icon::Download.path())
                    .size(px(16.))
                    .flex_none()
                    .text_color(ink),
            )
            .when(!expanded && failed > 0, |glyph| {
                glyph.child(failure_badge(failed, false, palette))
            })
            .when(!expanded && count > 0 && failed == 0, |glyph| {
                glyph.child(div().text_size(px(10.)).child(count.to_string()))
            });
        let button = Button::new(
            BUTTON,
            name.clone(),
            HoverHelp::tooltip(format!(
                "{name}. View progress and results or cancel a download."
            )),
            Role::Button,
        )
        .tier(Tier::Rail)
        .expanded(open)
        .focus(&self.focus)
        .content(rail_entry(
            glyph,
            expanded.then(|| {
                div()
                    .flex()
                    .gap(px(8.))
                    .child("Downloads")
                    .when(count > 0, |label| label.child(count.to_string()))
                    .when(failed > 0, |label| {
                        label.child(failure_badge(failed, true, palette))
                    })
                    .into_any_element()
            }),
        ))
        .when(expanded, Button::rail_row)
        .on_click(cx.listener(|button, _, window, cx| button.toggle(window, cx)));
        div()
            .relative()
            .when(expanded, |wrapper| wrapper.w_full())
            .child(button)
            .child(anchor.track())
    }
}

/// Even a row without a Cancel can move another file's button under the pointer when it goes.
/// A progress bar changes the row's height when it appears. Filling it changes nothing about a press.
#[derive(PartialEq)]
struct DrawnRow {
    id: DownloadId,
    has_bar: bool,
    publishing: bool,
}

/// In the collapsed rail the badge takes the running count's place. With room for both counts,
/// name what this one counts so the user needn't rely on the color.
fn failure_badge(failed: usize, expanded: bool, palette: &Palette) -> impl IntoElement + use<> {
    div()
        .id("downloads-failed")
        .flex_none()
        .rounded(px(6.))
        .px(px(3.))
        .text_size(px(10.))
        .line_height(px(14.))
        .bg(theme::color(palette.danger_bg))
        .text_color(theme::color(palette.on_fill))
        .child(if expanded {
            format!("{failed} failed")
        } else {
            failed.to_string()
        })
}

/// One opening of Downloads. A reset closes the layer, so no Cancel can cross into a new store.
struct DownloadsPanel {
    layer: Option<LayerId>,
    container: FocusHandle,
    scroll: ScrollHandle,
    downloads: Entity<Downloads>,
    cancels: ActionFrame<Vec<DrawnRow>>,
    /// An entry counts even after it scrolls back out of view. A reset discards this set.
    seen: Rc<RefCell<Presented>>,
    _progress: Subscription,
    _results: Option<Subscription>,
}

impl DownloadsPanel {
    /// Keep the space this opening has already taken, unless the window shrinks. When the panel
    /// sits against the bottom edge, losing a row would otherwise move its top down past the first
    /// Cancel. The second press of a double-click could then open a session underneath.
    fn previous_height(&self, window: &Window, cx: &App) -> Option<gpui::Pixels> {
        let id = self.layer?;
        let stack = super::stack(window, cx)?;
        let layer = stack.read(cx).layers.iter().find(|layer| layer.id == id)?;
        let super::Kind::Popover { surface, .. } = &layer.kind else {
            return None;
        };
        Some(surface.get()?.size.height)
    }

    /// Either store can remove the last row. In particular, a failure can move to a banner
    /// when the host becomes unreachable (R-9XT34) without any running download changing.
    fn new(downloads: Entity<Downloads>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let progress = cx.observe_in(&downloads, window, Self::rows_changed);
        let results = waiting(cx).map(|rows| cx.observe_in(&rows, window, Self::rows_changed));
        Self {
            layer: None,
            container: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            downloads,
            cancels: ActionFrame::default(),
            seen: Rc::default(),
            _progress: progress,
            _results: results,
        }
    }

    /// If Cancel or the scroll stop disappears while focused, recover to the panel. The ordinary
    /// nearest-control rule could put the next Enter on a different file or Close. A covering
    /// layer needs the same fallback for when it closes and finds its opener gone.
    fn rows_changed<T: 'static>(
        &mut self,
        _: Entity<T>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Even a progress update can add a bar above a result. Let the redraw establish which
        // rows are still in view before counting any of them as seen.
        self.seen.borrow_mut().pending.clear();
        if let Some(layer) = self.layer {
            if super::top_container(window, cx).as_ref() == Some(&self.container) {
                focus::recover_in_layer_to(&self.container, &Mark::take(cx), window, cx);
            } else {
                super::return_instead_to(layer, &self.container, window, cx);
            }
        }
        cx.notify();
    }

    /// GPUI can replace a frame drawn for a key after its callback runs (R-TS3VJ). A second
    /// scroll key already changed the offset in that case. Count only rows still in view.
    fn presented(&self, window: &Window, cx: &App) {
        let Presented { ids, pending, .. } = &mut *self.seen.borrow_mut();
        if ticker::is_active(window, cx)
            && super::top_container(window, cx).as_ref() == Some(&self.container)
        {
            for row in pending.drain(..) {
                // An approval card can cover just one result without taking focus. Only the
                // finished frame can tell us, and its hitbox speaks only for that rectangle.
                if in_view(&self.scroll, row.index, window) == Some(row.bounds)
                    && super::pointer_covers(row.hitbox, row.bounds, window, cx) == Some(false)
                {
                    ids.insert(row.id);
                }
            }
        }
    }
}

impl Render for DownloadsPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::render_count::record(PANEL, cx);
        // Consume the handoff even if the new frame has no visible rows. A later draw
        // for a key has no claim on this frame request.
        let replacement = std::mem::take(&mut self.seen.borrow_mut().replacement);
        let palette = theme::palette(cx);
        let rows = self.downloads.read(cx).rows();
        // GPUI can dispatch a click against a redraw before it reaches the screen. A button the
        // user saw on the second row isn't authorized to take a click meant for the first.
        let drawn = rows
            .iter()
            .map(|row| DrawnRow {
                id: row.id,
                has_bar: row.total.is_some(),
                publishing: row.publishing,
            })
            .collect();
        let cancels = self.cancels.capture(drawn, (), window);
        let results = waiting(cx).map_or_else(Vec::new, |results| results.read(cx).rows());
        let ids: Vec<_> = results.iter().map(|result| result.key()).collect();
        let running = rows.len();
        let scroll = self.scroll.clone();
        let seen = self.seen.clone();
        let layer = self.layer;
        let container = self.container.clone();
        let panel_view = cx.weak_entity();
        let panel = list_panel(PANEL, px(WIDTH), window, cx)
            .when_some(self.previous_height(window, cx), |panel, height| {
                panel.min_h(height.min(window_cap(window)))
            })
            .aria_label("Downloads")
            .text_size(px(13.))
            .line_height(px(LINE_HEIGHT))
            .text_color(theme::color(palette.fg_0))
            .child(MenuHeader::title("Downloads"));
        let mut body = div()
            .on_children_prepainted(move |_, window, cx| {
                // Child bounds and offset agree only after layout clamps the scroll position.
                // An inactive or covered window can receive new results without showing them.
                seen.borrow_mut().pending.clear();
                if ids.is_empty()
                    || !ticker::is_active(window, cx)
                    || super::top_container(window, cx).as_ref() != Some(&container)
                {
                    return;
                }
                let mut shown = seen.borrow_mut();
                for (at, &id) in ids.iter().enumerate() {
                    // Every two neighboring entries share a hairline, also a direct child.
                    let index = 2 * (running + at);
                    if !shown.ids.contains(&id)
                        && let Some(bounds) = in_view(&scroll, index, window)
                    {
                        let hitbox = window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal);
                        shown.pending.push(PendingRow {
                            index,
                            id,
                            bounds,
                            hitbox: hitbox.id,
                        });
                    }
                }
                if !shown.pending.is_empty() {
                    let view = panel_view.clone();
                    let check = move |window: &mut Window, cx: &mut App| {
                        if let Some(view) = view.upgrade() {
                            view.read(cx).presented(window, cx);
                        }
                    };
                    if replacement {
                        // Defer from the replacement draw itself so the hitboxes belong to
                        // the frame GPUI presents. Deferring from the callback is too early.
                        window.defer(cx, check);
                    } else {
                        let seen = seen.clone();
                        when_shown(window, move |window, cx| {
                            if window.driver_frame_pending() {
                                // GPUI redraws a dirty window and presents it in this same
                                // request (R-TS3VJ). An approval may now cover the result.
                                // The uncached panel will render again before the next input.
                                let mut shown = seen.borrow_mut();
                                shown.pending.clear();
                                shown.replacement = true;
                            } else {
                                check(window, cx);
                            }
                        });
                    }
                }
            })
            .id("downloads-entries")
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_y_scroll();
        for (at, row) in rows.iter().enumerate() {
            if at > 0 {
                body = body.child(hairline(palette));
            }
            body = body.child(entry(row, &self.downloads, &cancels, palette, window, cx));
        }
        for (at, result) in results.iter().enumerate() {
            if running + at > 0 {
                body = body.child(hairline(palette));
            }
            body = body.child(outcome(result, palette));
        }
        let close = Button::new(
            "downloads-close",
            "Close",
            HoverHelp::tooltip(
                "Close the list and clear the results you’ve seen. Downloads continue.",
            )
            .beside_menu(),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .on_click(move |_, window, cx| {
            if let Some(id) = layer {
                super::dismiss(id, window, cx);
            }
        });
        panel
            .when_else(
                rows.is_empty() && results.is_empty(),
                |panel| {
                    panel.child(
                        div()
                            .px(px(12.))
                            .py(px(10.))
                            .child(HostSentence::new("downloads-empty").text("No downloads")),
                    )
                },
                |panel| {
                    panel.child(entries_stop(
                        body,
                        STOP,
                        "Downloads list",
                        &self.scroll,
                        window,
                        cx,
                    ))
                },
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .mt_auto()
                    .justify_end()
                    .py(px(6.))
                    .px(px(11.))
                    .border_t_1()
                    .border_color(theme::color(palette.border_row))
                    .child(close),
            )
    }
}

/// Once seen, an id stays seen for this opening even if it scrolls away again. Pending child
/// indices belong to just the last layout. Either store changing invalidates them.
#[derive(Default)]
struct Presented {
    ids: HashSet<u64>,
    pending: Vec<PendingRow>,
    /// A dirty frame request will replace the last draw. Waiting for a clean request
    /// instead could keep a visible result forever in a window that redraws continuously.
    replacement: bool,
}

/// The hitbox records draw order without blocking input. The child index lets us check whether
/// this same part of the list is still in view at presentation.
struct PendingRow {
    index: usize,
    id: u64,
    bounds: gpui::Bounds<gpui::Pixels>,
    hitbox: gpui::HitboxId,
}

/// Don't consult the current rows on close. Another result could have arrived since the last frame.
fn acknowledge(seen: &RefCell<Presented>, cx: &mut App) {
    if let Some(results) = waiting(cx) {
        results.update(cx, |results, cx| results.seen(&seen.borrow().ids, cx));
    }
}

/// The part of a result to check for covers, if enough of it has scrolled into view.
/// GPUI stores unscrolled child bounds and snaps the scroll offset to pixels when drawing.
/// Snap the edges too so the last row counts even at a fractional scale.
fn in_view(
    scroll: &ScrollHandle,
    index: usize,
    window: &Window,
) -> Option<gpui::Bounds<gpui::Pixels>> {
    use gpui::Bounds;

    let viewport = scroll.bounds();
    let row = scroll.bounds_for_item(index)? + window.pixel_snap_point(scroll.offset());
    // End can leave just the padding of an oversized result above the following rows.
    // Require its whole last line. For a row that fits, require all of it up to a
    // viewport less three lines. That leaves room for one Down step (40 px) even
    // when the row fits so closely that no keyboard stop would show it whole.
    let last_line = px(ENTRY_PADDING_Y + LINE_HEIGHT);
    let required_height = if row.size.height > viewport.size.height {
        last_line
    } else {
        row.size
            .height
            .min(viewport.size.height - px(3. * LINE_HEIGHT))
            .max(last_line)
    };
    let required_top = window.pixel_snap(row.bottom() - required_height);
    let snapped = |bounds: Bounds<gpui::Pixels>| {
        Bounds::from_corners(
            window.pixel_snap_point(bounds.origin),
            window.pixel_snap_point(bounds.bottom_right()),
        )
    };
    let viewport = snapped(viewport);
    let row = snapped(row);
    let visible = row.intersect(&viewport);
    (!visible.is_empty() && row.bottom() <= viewport.bottom() && required_top >= viewport.top())
        .then_some(visible)
}

/// A failure to open a saved file still leaves it in Downloads. Only a failure to save gets a red
/// edge. The banner's wording includes the final path (possibly numbered) and any reason for refusal.
fn outcome(result: &EndedDownload, palette: &Palette) -> impl IntoElement + use<> {
    entry_frame(
        WIDTH,
        format!("download-result-{}", result.key()).into(),
        matches!(result.end(), DownloadEnd::Failed(_)),
        palette,
        result.sentence(),
    )
}

/// The total is the size at open. A growing file can pass it (even if it was empty), so clamp only
/// the bar, leave both counts alone and use the publication event to decide when Cancel goes.
fn progress(received: u64, total: Option<u64>) -> (String, Option<f32>) {
    let bytes = format_size(received);
    match total {
        None => (format!("{bytes} received"), None),
        Some(total) => (
            format!("{bytes} of {}", format_size(total)),
            Some((received as f32 / total.max(1) as f32).min(1.)),
        ),
    }
}

/// Only the text carries the numbers for assistive technology. The bar repeats that information.
fn entry(
    row: &Running,
    downloads: &Entity<Downloads>,
    cancels: &ShownAction<Vec<DrawnRow>>,
    palette: &Palette,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let key = row.id.0;
    let (bytes, ratio) = progress(row.received, row.total);
    let details = div()
        .flex()
        .flex_col()
        .min_w_0()
        .w(px(WIDTH - 112.))
        .flex_none()
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .truncate()
                .child(HostSentence::new(format!("download-file-{key}")).host(&row.file)),
        )
        .children(row.title.as_ref().map(|title| {
            div()
                .truncate()
                .text_color(theme::color(palette.fg_1))
                .child(HostSentence::new(format!("download-session-{key}")).host(title))
        }))
        .child(HostSentence::new(format!("download-progress-{key}")).text(bytes))
        .children(ratio.map(|ratio| {
            div()
                .mt(px(3.))
                .h(px(3.))
                .bg(theme::color(palette.border_dim))
                .child(
                    div()
                        .h_full()
                        .w(relative(ratio))
                        .bg(theme::color(palette.accent)),
                )
        }));
    let action = if row.publishing {
        HostSentence::new(format!("download-saving-{key}"))
            .text("Saving…")
            .into_any_element()
    } else {
        let words = HostSentence::new(format!("download-help-{key}"))
            .text("Cancel download of ")
            .host(&row.file);
        let handle = focus::control_handle(format!("download-button-{key}"), window, cx);
        let id = row.id;
        let cancels = cancels.clone();
        let downloads = downloads.downgrade();
        Button::new(
            format!("download-cancel-{key}"),
            "Cancel",
            HoverHelp::sentence(words.clone()).beside_menu(),
            Role::Button,
        )
        .accessible_name(words.accessible_name())
        .tier(Tier::Neutral)
        .compact()
        .first_click_only(true)
        .focus(&handle)
        .on_click(move |_, window, cx| {
            // A scroll can leave keyboard focus on an invisible button. Don't cancel an unseen file.
            if cancels.shown_before_press(cx).is_some()
                && !focus::fully_clipped(&handle, window, cx)
            {
                let _ = downloads.update(cx, |downloads, cx| downloads.cancel(id, cx));
            }
        })
        .into_any_element()
    };
    entry_frame(
        WIDTH,
        format!("download-row-{key}").into(),
        false,
        palette,
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(details)
            .child(action),
    )
}
