//! The rail shows the running count. Only the open panel reads byte counts, since even a single
//! progress update to a view in this window makes GPUI draw the uncached session list again.
//! The panel belongs to its layer. Closing it leaves the transfers in the UI session's store.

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
use crate::notices_bell::{entries_stop, entry_frame, hairline, list_panel, window_cap};
use crate::prompt::{ActionFrame, ShownAction};
use crate::session;
use crate::session_list::host_rail::expansion::Expansion;
use crate::store::downloads::{DownloadId, Downloads, Running};
use crate::theme::{self, Palette};

#[cfg(test)]
pub(crate) mod tests;

const BUTTON: &str = "rail-downloads";
const PANEL: &str = "downloads-panel";
const STOP: &str = "downloads-entries-stop";
const WIDTH: f32 = 360.;

/// Keep the toggle alive across openings so Escape can return to its original focus handle.
pub(crate) struct DownloadsButton {
    rail: Entity<Expansion>,
    focus: FocusHandle,
    anchor: Option<Anchor>,
    panel: Option<LayerId>,
}

impl DownloadsButton {
    /// Use the rail's current width even when it changed while the button was absent.
    pub(crate) fn new(rail: Entity<Expansion>, cx: &mut Context<Self>) -> Self {
        Self {
            rail,
            focus: cx.focus_handle().tab_stop(true),
            anchor: None,
            panel: None,
        }
    }

    /// Escape, Tab and a reset all close the panel without calling the button.
    fn open_panel(&self, window: &Window, cx: &App) -> Option<LayerId> {
        self.panel.filter(|id| super::is_open(*id, window, cx))
    }

    /// The open panel still needs its anchor when the last row goes. The footer can give the space
    /// back to the host column as soon as the user closes the empty panel.
    pub(crate) fn visible(&self, window: &Window, cx: &App) -> bool {
        session::download_count(cx) > 0 || self.open_panel(window, cx).is_some()
    }

    /// Open beside this press's button. Start on the panel itself so Enter can't cancel a download
    /// before the user has moved to its button. Tab then walks the list after its toggle.
    pub(crate) fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.open_panel(window, cx) {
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
        cx.notify();
    }
}

impl Render for DownloadsButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let anchor = Anchor::for_element("rail-downloads-anchor", window, cx);
        self.anchor = Some(anchor.clone());
        let expanded = self.rail.read(cx).shown(cx);
        let count = session::download_count(cx);
        let open = self.open_panel(window, cx).is_some();
        let palette = theme::palette(cx);
        let ink = theme::color(if open { palette.on_fill } else { palette.fg_1 });
        let name = format!("Downloads ({count} running)");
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
            .when(!expanded && count > 0, |glyph| {
                glyph.child(div().text_size(px(10.)).child(count.to_string()))
            });
        let button = Button::new(
            BUTTON,
            name.clone(),
            HoverHelp::tooltip(format!("{name}. View progress or cancel a download.")),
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

/// One opening of Downloads. A reset closes the layer, so no Cancel can cross into a new store.
struct DownloadsPanel {
    layer: Option<LayerId>,
    container: FocusHandle,
    scroll: ScrollHandle,
    downloads: Entity<Downloads>,
    cancels: ActionFrame<Vec<DrawnRow>>,
    _progress: Subscription,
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

    /// If Cancel or the last row's scroll stop disappears while focused, recover to the panel.
    /// The ordinary nearest-control rule could put the next Enter on a different file. A covering
    /// layer needs the same fallback for when it closes and finds its opener gone.
    fn new(downloads: Entity<Downloads>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let progress = cx.observe_in(&downloads, window, |panel: &mut Self, _, window, cx| {
            if let Some(layer) = panel.layer {
                if super::top_container(window, cx).as_ref() == Some(&panel.container) {
                    focus::recover_in_layer_to(&panel.container, &Mark::take(cx), window, cx);
                } else {
                    super::return_instead_to(layer, &panel.container, window, cx);
                }
            }
            cx.notify();
        });
        Self {
            layer: None,
            container: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            downloads,
            cancels: ActionFrame::default(),
            _progress: progress,
        }
    }
}

impl Render for DownloadsPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
        let panel = list_panel(PANEL, px(WIDTH), window, cx)
            .when_some(self.previous_height(window, cx), |panel, height| {
                panel.min_h(height.min(window_cap(window)))
            })
            .aria_label("Downloads")
            .text_size(px(13.))
            .line_height(px(17.))
            .text_color(theme::color(palette.fg_0))
            .child(MenuHeader::title("Downloads"));
        let mut body = div()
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
        let layer = self.layer;
        let close = Button::new(
            "downloads-close",
            "Close",
            HoverHelp::tooltip("Close the list and leave downloads running").beside_menu(),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .on_click(move |_, window, cx| {
            if let Some(id) = layer {
                super::close(id, window, cx);
            }
        });
        panel
            .when_else(
                rows.is_empty(),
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
