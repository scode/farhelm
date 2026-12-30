//! The notices bell at the top of the host rail's foot, and the panel of notices about hosts and Farhelm it opens.
//!
//! `CONTRACT/notifications-notices.md` (the rail bell, R-MQG5A onward) and R-20W3N (a trash cleanup failure appears
//! in the rail bell). Ported from the old app's `list/rail_notices.rs` (the
//! toggle, the panel, its actions) and `notices.rs` (the reader's read mark and Clear resolved), and the stylesheet's
//! `.rail-notices*` and `.rail-notice*` rules, all at reference commit `24bc0580`. Here's the TLDR of the rules:
//!
//! - **A view of its own, placed by the rail.** [`NoticesButton`] keeps the bell's focus handle and the panel it
//!   opened, so the session list only creates it and draws it at the top of the rail's foot, above Hosts, as it draws
//!   the Help button below the gear. The bell is the rail's quiet 16-pixel glyph while nothing is unread, and the
//!   filled bell in the strong red with the unread count beside it while something is; its accessible name and hover
//!   help report the count. While the host rail is expanded it is a row of the rail with "Notifications" beside its
//!   glyph, as every foot control is, and keeps its name and help; it reads the expansion in its own render from the
//!   entity the session list owns and hands it ([`Expansion`]), keeping no copy of it.
//! - **Read from the store, every frame.** The bell and the panel draw the helm's pushed notices ([`Notice`], the
//!   `Notices` collection) straight from the store, with no notice-center step (the migration's orchestrator decided
//!   that on 2026-11-14). A notice is unread while the helm says it is unread and it is unresolved; a resolved notice is
//!   quiet whether or not anyone opened the panel. The panel keeps the ids the last frame drew for Close and
//!   Clear resolved. One clock refreshes all its ages between pushes.
//! - **The panel is a popover beside the bell.** It opens through the layer manager with the mark the click took, 360
//!   pixels wide, newest first, in the row menus' surface with their header. Focus starts on the panel itself; Tab
//!   walks its entries ([`entries_stop`], which the scroll keys then scroll) and its controls as if they stood right
//!   after the bell and goes on out of it. Escape, a press outside it, the bell again, its Close, and keyboard focus
//!   leaving it each close it (the layer manager's popover that lets Tab through closes when focus leaves it, R-K4XZ4's
//!   "leaving the panel with keyboard focus"); Escape, the bell and Close return focus to where it was before the panel
//!   opened (R-DK175): the bell only if it held focus then.
//! - **Every close sends at most one read mark** (R-J9MZ8). The panel's view goes with its layer, and if the last frame
//!   drew any unread notices, its release sends `POST /api/notices/marks` marking read those notices, and nothing else,
//!   so a notice that arrived after that frame stays unread. It is a keyless send and best effort, as the session
//!   bell's mark is: a failure is only logged, and the bell stays loud until the panel is next closed (R-K4XZ4: a
//!   failed best-effort mark may leave it loud until another close).
//! - **Clear resolved removes only the resolved notices the panel showed**, as a keyless send whose refusal the panel
//!   shows (R-0GZCQ: a failed clear surfaces like any other operation). The helm pushes the change before it answers.
//! - **The trash cleanup notice reads the live Trash listing.** Copy path stays in the panel.
//!   Retry now closes the panel and asks the Trash row's Retry question ([`TrashButton::ask_retry`], R-8P5AM).
//!   Confirming makes one attempt through the dialog's own command and guards. Progress and unavailable reasons
//!   come from [`listing::Snapshot::retry_state`]. Refusals naming a folder follow the live path (R-20W3N). Open Trash
//!   closes the panel and opens the Trash dialog through its entry point ([`TrashButton::open`]) naming the bell, so
//!   closing it returns focus to where it was before the panel opened (R-J7ZH8, R-DK175): the bell only if it held
//!   focus then.
//! - **An announcement notice opens the pending batch.** The action closes the panel through its normal read-mark
//!   path. The Announcements dialog names the bell, which gets focus back when it closes only if the bell held focus
//!   before the panel opened (R-DK175).
//! - **Late session problems and cleanup notices** share [`late_entry`] (R-068V0, R-BBMQG). A whole-environment
//!   Delete has no session line, even when the request came from one session's menu. [`cleanup_paths`] shows
//!   the folders recorded at deletion, independent of what Trash lists now.
//!
//! Host names, session titles, checkout names, paths, repositories and reasons are host text, drawn through the host-text
//! element.
//!
//! [`Expansion`]: crate::session_list::host_rail::expansion::Expansion

use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::LIST_SESSIONS_CAP;
use farhelm_proto::notices::{LateAction, LateOutcome, LateProblem, Notice, NoticeContent};
use farhelm_proto::ui_channel::{Availability, Collection, HostView};
use gpui::{
    App, AppContext as _, Context, Entity, FocusHandle, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window, div,
    prelude::FluentBuilder as _, px, svg,
};
use serde_json::json;

use crate::assets::Icon;
use crate::components::{Button, HoverHelp, MenuHeader, Role, Tier, copy_button, rail_entry};
use crate::focus::{Mark, ReturnTo};
use crate::host_text::{self, HostSentence, HostText, Line};
use crate::hosts::identity;
use crate::layers::{self, Anchor, LayerId, Popover};
use crate::local_time::{self, Zone};
use crate::notices_bell::{age_mark, entries_stop, entry_frame, hairline, list_panel};
use crate::session_list::age;
use crate::session_list::host_rail::expansion::Expansion;
use crate::theme::{self, Palette, Token};
use crate::trash::listing::{RETRYING_HELP, RetryState};
use crate::trash::{TrashButton, listing};
use crate::{operations, session, ticker};

#[cfg(test)]
mod tests;

/// The bell's element id, the old `.rail-notices-toggle`.
pub(crate) const BELL_ID: &str = "rail-notices-toggle";

/// The bell's unread count's id (the old `.rail-notices-count`), drawn only while something is unread.
pub(crate) const COUNT_ID: &str = "rail-notices-count";

/// The open panel's id, the old `#rail-notices-panel`.
pub(crate) const PANEL_ID: &str = "rail-notices-panel";

/// The footer's Clear resolved and Close.
pub(crate) const CLEAR_ID: &str = "rail-notices-clear";
pub(crate) const CLOSE_ID: &str = "rail-notices-close";

/// The id of the line that shows a refused Clear resolved.
pub(crate) const CLEAR_REFUSAL_ID: &str = "rail-notices-clear-refusal";
/// The id of the line that shows why the pending announcements could not be read.
pub(crate) const ANNOUNCEMENT_REFUSAL_ID: &str = "rail-notices-announcement-refusal";

/// The id prefixes of a notice's entry, its Retry now and its Open Trash; the rest is the notice's id.
pub(crate) const ENTRY_ID_PREFIX: &str = "rail-notice-";
pub(crate) const RETRY_ID_PREFIX: &str = "rail-notice-retry-";
pub(crate) const OPEN_TRASH_ID_PREFIX: &str = "rail-notice-open-trash-";
pub(crate) const SEND_FEEDBACK_ID_PREFIX: &str = "rail-notice-send-feedback-";

/// `.rail-notices-toggle .bell-glyph`: the bell at the rail's 16-pixel size, the gear's and the `?`'s.
const GLYPH: f32 = 16.;

/// `.host-row-menu-flyout.rail-notices-flyout`'s width.
const PANEL_WIDTH: f32 = 360.;

/// The panel's text size and line height: the old panel set neither, so its prose took the page's 16 pixels at the
/// browser's `line-height: normal`, about 1.2 for Inter (GPUI's own default, about 1.6, spaced the lines visibly wider).
const PANEL_TEXT: f32 = 16.;
const PANEL_LINE: f32 = 19.;

/// `.rail-notice-checkout` and `.rail-notice-time`: the small quiet lines, at the same `normal` line height.
const SMALL_TEXT: f32 = 11.;
const SMALL_LINE: f32 = 13.;

/// `.rail-notices-count`: the unread count's text size and line height, and its least width.
const COUNT_TEXT: f32 = 10.;
const COUNT_LINE: f32 = 13.;
const COUNT_WIDTH: f32 = 12.;

/// The panel's header summary, the old `MenuHeader`'s.
const SUMMARY: &str = "About your hosts and Farhelm";

// ---- What the bell and the panel say -------------------------------------------------------------------------------

/// Whether `notice` makes the bell loud: unread, and unresolved (the helm serves a resolved notice as read, and a
/// resolved one is quiet whatever its read mark says).
pub(crate) fn is_unread(notice: &Notice) -> bool {
    !notice.read && !notice.resolved
}

/// The bell's accessible name, the old toggle's: "Notifications: 2 unread", "Notifications: 0 unread".
pub(crate) fn bell_label(unread: usize) -> String {
    format!("Notifications: {unread} unread")
}

/// The bell's hover help: its name, then what it opens, as the old toggle's tooltip.
pub(crate) fn bell_help(unread: usize) -> String {
    format!("Notifications ({unread} unread). Click to view host and app notifications.")
}

/// The bell's ink: the inverse ink on the open look's accent fill, the strong red while something is unread
/// (`.rail-notices-toggle.loud`), and the rail's quiet `--fg-1` otherwise.
pub(crate) fn bell_ink(palette: &Palette, loud: bool, open: bool) -> Token {
    if open {
        palette.on_fill
    } else if loud {
        palette.danger_strong
    } else {
        palette.fg_1
    }
}

/// `notices` newest first: by when each was raised, then by id, as the helm serves them; ordered here too so the panel
/// does not depend on arrival order.
pub(crate) fn newest_first(mut notices: Vec<&Notice>) -> Vec<&Notice> {
    notices.sort_by_key(|notice| std::cmp::Reverse((notice.raised_at, notice.id)));
    notices
}

// ---- The bell ------------------------------------------------------------------------------------------------------

/// The notices bell at the top of the rail's foot, with the panel it opens (see the module docs). Created once by the
/// session list, which draws it in the foot for the window's life.
pub struct NoticesButton {
    /// The bell's focus handle, a tab stop: the control the panel and the Trash dialog Open Trash opens name as their
    /// opener, where closing them returns focus only if it held focus before they opened (R-DK175, R-J7ZH8).
    focus: FocusHandle,
    /// Where the bell was last drawn, for the panel to open beside: element state, so it is taken while rendering.
    anchor: Option<Anchor>,
    /// The panel this bell opened last; checked with the layer manager whenever it is read, so a panel closed some other
    /// way (Escape, a press outside, focus leaving, a reset) needs no bookkeeping here.
    panel: Option<(LayerId, WeakEntity<NoticesPanel>)>,
    /// The Trash, whose dialog and Retry the trash cleanup notice's actions use.
    trash: WeakEntity<TrashButton>,
    /// The host rail's expansion, the session list's, read as the bell draws: expanded, the bell is a row with its
    /// "Notifications" label beside the glyph (R-S9E1X: expanded, the rail labels all its controls; the
    /// old label's word).
    rail: Entity<Expansion>,
}

impl NoticesButton {
    /// A bell with no panel open, whose notices' actions go to `trash`, at the foot of the rail whose expansion is
    /// `rail`.
    pub(crate) fn new(
        trash: WeakEntity<TrashButton>,
        rail: Entity<Expansion>,
        cx: &mut Context<Self>,
    ) -> Self {
        NoticesButton {
            focus: cx.focus_handle().tab_stop(true),
            anchor: None,
            panel: None,
            trash,
            rail,
        }
    }

    /// The panel this bell opened, if it is still open.
    fn open_panel(&self, window: &Window, cx: &App) -> Option<LayerId> {
        self.panel
            .as_ref()
            .map(|(id, _)| *id)
            .filter(|panel| layers::is_open(*panel, window, cx))
    }

    /// The bell was pressed: close the panel if it is open, otherwise open it beside the bell with the mark this press
    /// took. Visible to the crate for the screenshot goldens, which open the panel without a click.
    pub(crate) fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open_panel(window, cx).is_some() {
            self.close(window, cx);
            return;
        }
        let Some(anchor) = self.anchor.clone() else {
            return;
        };
        // Taken in the press's handler, after the focus coordinator counted this press or key.
        let mark = Mark::take(cx);
        let button = cx.weak_entity();
        let (bell, trash) = (self.focus.clone(), self.trash.clone());
        let view = cx.new(|cx| NoticesPanel::new(button, bell, trash, cx));
        let weak_view = view.downgrade();
        let container = view.read(cx).container.clone();
        // The layer holds the view's only strong handle, so its release, which sends the read mark, is the panel's
        // close, whatever closed it. Focus starts on the panel itself, as the old panel took focus (`tabindex: -1`), so
        // a stray Enter presses nothing; Tab walks the panel's controls after the bell and on out of it, and focus
        // leaving it closes it: the old panel closed on `focusout` once focus was outside both it and its toggle.
        let popover = Popover::menu(view, container.clone(), anchor.beside(), container)
            .returns_to(ReturnTo::Control(self.focus.clone()))
            .tab_through();
        self.panel = layers::open_popover(popover, &mark, window, cx).map(|id| (id, weak_view));
        cx.notify();
    }

    /// Capture the real panel's retry state without running a read in the renderer.
    #[cfg(test)]
    pub(crate) fn stage_announcement_refusal(&self, reason: &str, cx: &mut App) {
        let (_, view) = self
            .panel
            .as_ref()
            .expect("the captured bell panel is open");
        NoticesPanel::announcement_refused(view, Some(HostText::from_host(reason)), cx);
    }

    /// Close the panel if it is still open, which returns focus where R-DK175 says (the bell, if it held focus as the
    /// panel opened).
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(panel) = self.open_panel(window, cx) {
            layers::close(panel, window, cx);
        }
        self.panel = None;
        cx.notify();
    }

    /// Read the pending batch before dismissing the popover. Notice and queue
    /// pushes are independent, so the visible notice can be newer than the
    /// window's cached queue. A delayed reply belongs to the panel that asked.
    fn open_announcements(&self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((panel, view)) = &self.panel else {
            return;
        };
        let panel = *panel;
        if !layers::is_open(panel, window, cx) {
            return;
        }
        let mark = Mark::take(cx);
        let button = cx.weak_entity();
        let window = window.window_handle();
        NoticesPanel::announcement_refused(view, None, cx);
        let original = view.clone();
        let sent = crate::announcements::read_pending(cx, move |answer, cx| {
            // Ordered replies let a successful retry clear a refusal even if the dialog stays closed.
            NoticesPanel::announcement_refused(&original, answer.as_ref().err().cloned(), cx);
            let Ok(pending) = answer else {
                return;
            };
            if pending.is_empty() || crate::focus::has_moved_on(&mark, cx) {
                return;
            }
            let _ = window.update(cx, |_, window, cx| {
                let bell = button.update(cx, |button, cx| {
                    if button.open_panel(window, cx) != Some(panel) {
                        return None;
                    }
                    button.close(window, cx);
                    Some(button.focus.clone())
                });
                if let Ok(Some(bell)) = bell {
                    crate::announcements::open_from_bell(pending, &bell, &mark, window, cx);
                }
            });
        });
        if !sent {
            let words = HostText::from_host("Not connected to the helm.");
            NoticesPanel::announcement_refused(view, Some(words), cx);
        }
    }
}

impl Render for NoticesButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let anchor = Anchor::for_element("rail-notices-anchor", window, cx);
        self.anchor = Some(anchor.clone());
        let open = self.open_panel(window, cx).is_some();
        let rail_expanded = self.rail.read(cx).shown(cx);
        let unread = session::current_store(cx).map_or(0, |store| {
            store
                .read(cx)
                .collections()
                .ordered::<Notice>()
                .into_iter()
                .filter(|notice| is_unread(notice))
                .count()
        });
        let loud = unread > 0;
        let ink = theme::color(bell_ink(palette, loud, open));
        // `.host-rail-icon` with the count over its top right corner (`.rail-notices-count`).
        let glyph = div()
            .relative()
            .size(px(GLYPH))
            .child(
                svg()
                    .path(if loud { Icon::BellFilled } else { Icon::Bell }.path())
                    .size(px(GLYPH))
                    .text_color(ink),
            )
            .when(loud, |glyph| {
                glyph.child(
                    div()
                        .id(COUNT_ID)
                        .absolute()
                        .top(px(-6.))
                        .right(px(-8.))
                        .min_w(px(COUNT_WIDTH))
                        .text_size(px(COUNT_TEXT))
                        .line_height(px(COUNT_LINE))
                        .font_weight(FontWeight::BOLD)
                        .text_color(ink)
                        .child(unread.to_string()),
                )
            });
        let button = Button::new(
            BELL_ID,
            bell_label(unread),
            HoverHelp::tooltip(bell_help(unread)),
            Role::Button,
        )
        .tier(Tier::Rail)
        .expanded(open)
        .focus(&self.focus)
        .content(rail_entry(
            glyph,
            rail_expanded.then(|| {
                div()
                    .text_color(ink)
                    .child("Notifications")
                    .into_any_element()
            }),
        ))
        .when(rail_expanded, Button::rail_row)
        .on_click(cx.listener(|bell, _, window, cx| bell.toggle(window, cx)));
        div()
            .relative()
            .when(rail_expanded, |wrapper| wrapper.w_full())
            .child(button)
            .child(anchor.track())
    }
}

// ---- The panel -----------------------------------------------------------------------------------------------------

/// The open panel draws from the store and Trash each frame. It remembers which
/// notices it drew so Close and Clear resolved don't act on unseen arrivals.
struct NoticesPanel {
    /// The bell that opened it, which closes it before opening another layer.
    button: WeakEntity<NoticesButton>,
    /// The control that receives focus when a dialog opened from the panel closes.
    bell: FocusHandle,
    trash: WeakEntity<TrashButton>,
    /// The panel's own focus handle, where focus starts.
    container: FocusHandle,
    /// The entries' scroll position, for a panel taller than the window allows.
    scroll: ScrollHandle,
    /// The unread notices the last frame drew: what the close marks read.
    unread_shown: Vec<i64>,
    /// The resolved notices the last frame drew: what Clear resolved removes.
    resolved_shown: Vec<i64>,
    /// Whether Clear resolved's request is waiting for its answer; the button is unavailable meanwhile.
    clearing: bool,
    /// The helm's words for the last refused Clear resolved, until the next one.
    refusal: Option<HostText>,
    /// This panel's Open Announcements refusal. A press clears it, and replies update it in command order.
    announcement_refusal: Option<HostText>,
    /// Only the open panel needs the ages to advance. The bell outlives it.
    _clock: ticker::Clock,
    /// Sends the read mark when the view is released, which is when the panel closes.
    _mark_on_close: Subscription,
}

impl NoticesPanel {
    fn new(
        button: WeakEntity<NoticesButton>,
        bell: FocusHandle,
        trash: WeakEntity<TrashButton>,
        cx: &mut Context<Self>,
    ) -> Self {
        NoticesPanel {
            button,
            bell,
            trash,
            container: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            unread_shown: Vec::new(),
            resolved_shown: Vec::new(),
            clearing: false,
            refusal: None,
            announcement_refusal: None,
            _clock: ticker::clock(cx),
            // Kept in the view: GPUI takes an entity's release callbacks before it drops the entity.
            _mark_on_close: cx.on_release(|panel: &mut NoticesPanel, cx| {
                let ids = std::mem::take(&mut panel.unread_shown);
                mark_read(ids, cx);
            }),
        }
    }

    /// Update the panel that issued the read. A panel reopened while it was pending has its own state.
    fn announcement_refused(panel: &WeakEntity<Self>, refusal: Option<HostText>, cx: &mut App) {
        let _ = panel.update(cx, |panel, cx| {
            panel.announcement_refusal = refusal;
            cx.notify();
        });
    }

    /// Clear resolved was pressed: remove the resolved notices the last frame drew. The helm pushes what is left
    /// before it answers, so a success needs nothing here; a refusal is kept to show.
    fn clear(&mut self, cx: &mut Context<Self>) {
        if self.clearing || self.resolved_shown.is_empty() {
            return;
        }
        let panel = cx.weak_entity();
        self.refusal = None;
        self.clearing = send_mark(
            "clear_resolved",
            self.resolved_shown.clone(),
            cx,
            move |answer, cx| {
                // The panel may have closed meanwhile; then nobody is told.
                let _ = panel.update(cx, |panel, cx| {
                    panel.clearing = false;
                    panel.refusal = answer.err();
                    cx.notify();
                });
            },
        );
        cx.notify();
    }
}

/// Both closing the panel and dismissing inline cleanup notices acknowledge exactly
/// the IDs shown. Only a push from the helm can quiet the bell, so a lost mark is safe.
pub(crate) fn mark_read(ids: Vec<i64>, cx: &mut App) {
    send_mark("read", ids, cx, |answer, _| {
        if let Err(reason) = answer {
            tracing::warn!(?reason, "could not mark the shown notices read");
        }
    });
}

/// `POST /api/notices/marks` with `action` (`read` or `clear_resolved`) for `ids`, as a keyless send handing `then` the
/// answer. Nothing is sent for no ids, and then `false` comes back, as it does while there is no UI session.
fn send_mark(
    action: &str,
    ids: Vec<i64>,
    cx: &mut App,
    then: impl FnOnce(Result<Option<serde_json::Value>, HostText>, &mut App) + 'static,
) -> bool {
    if ids.is_empty() {
        return false;
    }
    let Ok(path) = ApiPath::api(&["notices", "marks"]) else {
        return false;
    };
    operations::send(
        Method::Post,
        path,
        Some(json!({ "action": action, "ids": ids })),
        "POST /api/notices/marks",
        cx,
        then,
    )
}

impl Render for NoticesPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let panel = list_panel(PANEL_ID, px(PANEL_WIDTH), window, cx)
            .aria_label(SharedString::from("Notifications"))
            .text_size(px(PANEL_TEXT))
            .line_height(px(PANEL_LINE))
            .text_color(theme::color(palette.fg_0))
            .child(MenuHeader::app("Notifications", SUMMARY));
        let Some(store) = session::current_store(cx) else {
            return panel;
        };
        // Taken out of the store first, since asking the Trash for its state needs the app mutably.
        let (notices, state) = {
            let collections = store.read(cx).collections();
            let notices: Vec<(Notice, Option<HostSentence>)> =
                newest_first(collections.ordered::<Notice>())
                    .into_iter()
                    .map(|notice| {
                        let host = notice
                            .host
                            .and_then(|host| collections.get::<HostView>(&HostView::key(host)))
                            .map(|host| {
                                // Two environments can share a recipe. Keep the exact registry name
                                // alongside it. The bell uses the registry's wording even for the local host.
                                let id = SharedString::from(format!(
                                    "{ENTRY_ID_PREFIX}{}-host",
                                    notice.id
                                ));
                                let exact = HostText::from_host(host.name.as_str());
                                identity::environment_with_exact(id.clone(), host, &exact)
                                    .unwrap_or_else(|| HostSentence::new(id).host(&exact))
                            });
                        (notice.clone(), host)
                    })
                    .collect();
            // What the collection's own state says, above the entries, as the old panel's lines did.
            let state = match collections
                .meta(Collection::Notices)
                .map(|meta| &meta.availability)
            {
                None => {
                    Some(HostSentence::new("rail-notices-loading").text("Loading notifications…"))
                }
                Some(Availability::Unavailable { error }) => Some(
                    HostSentence::new("rail-notices-error")
                        .text("Could not refresh notifications: ")
                        .host(&HostText::from_host(error.as_str())),
                ),
                Some(_) if notices.is_empty() => {
                    Some(HostSentence::new("rail-notices-empty").text("No notifications"))
                }
                Some(_) => None,
            };
            (notices, state)
        };
        self.unread_shown = notices
            .iter()
            .filter(|(notice, _)| is_unread(notice))
            .map(|(notice, _)| notice.id)
            .collect();
        self.resolved_shown = notices
            .iter()
            .filter(|(notice, _)| notice.resolved)
            .map(|(notice, _)| notice.id)
            .collect();
        // One look at the Trash per frame, which every notice's actions read.
        let trash = self
            .trash
            .upgrade()
            .map(|trash| trash.read(cx).snapshot(cx));
        let zone = local_time::zone(cx);
        let now = age::seconds(ticker::wall_now(cx));
        let mut body = div()
            .id("rail-notices-entries")
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_y_scroll();
        let any = !notices.is_empty();
        for (at, (notice, host)) in notices.into_iter().enumerate() {
            if at > 0 {
                body = body.child(hairline(palette));
            }
            let mut content = entry(
                &notice,
                host,
                trash.as_ref(),
                &self.button,
                &self.bell,
                &self.trash,
                zone,
                palette,
            );
            // A recurring Trash failure keeps its original raise time. Its own
            // "Last failed" line dates the attempt the user is reading about.
            if !matches!(notice.content, NoticeContent::StuckTrash { .. }) {
                content = content.children(age_mark(
                    format!("{ENTRY_ID_PREFIX}{}-age", notice.id),
                    "Raised",
                    notice.raised_at,
                    now,
                    zone,
                ));
            }
            body = body.child(entry_frame(
                PANEL_WIDTH,
                SharedString::from(format!("{ENTRY_ID_PREFIX}{}", notice.id)),
                is_unread(&notice),
                palette,
                content,
            ));
        }
        let clear = Button::new(
            CLEAR_ID,
            "Clear resolved",
            HoverHelp::tooltip("Remove resolved notifications").beside_menu(),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .disabled(self.resolved_shown.is_empty() || self.clearing)
        .on_click(cx.listener(|panel, _, _, cx| panel.clear(cx)));
        let button = self.button.clone();
        let close = Button::new(
            CLOSE_ID,
            "Close",
            HoverHelp::tooltip("Close and mark shown notifications as read").beside_menu(),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .on_click(move |_, window, cx| {
            let _ = button.update(cx, |button, cx| button.close(window, cx));
        });
        panel
            .children(state.map(|state| div().flex_none().mx(px(12.)).my(px(10.)).child(state)))
            .children(
                self.refusal
                    .iter()
                    .map(|refusal| HostSentence::new(CLEAR_REFUSAL_ID).host(refusal))
                    .chain(self.announcement_refusal.iter().map(|refusal| {
                        HostSentence::new(ANNOUNCEMENT_REFUSAL_ID)
                            .text("Could not open announcements: ")
                            .host(refusal)
                    }))
                    .map(|sentence| {
                        div()
                            .flex_none()
                            .mx(px(12.))
                            .my(px(10.))
                            .text_color(theme::color(palette.danger_strong))
                            .child(sentence)
                    }),
            )
            // Without entries there is nothing to scroll, and the stop would be an empty one: the line that says there
            // are none stands above it.
            .children(any.then(|| {
                entries_stop(
                    body,
                    "rail-notices-entries-stop",
                    "Notification list",
                    &self.scroll,
                    window,
                    cx,
                )
            }))
            // `.rail-notices-footer`: Clear resolved and Close at the two ends, under a hairline.
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_none()
                    .justify_between()
                    .py(px(10.))
                    .px(px(12.))
                    .border_t_1()
                    .border_color(theme::color(palette.border_row))
                    .child(clear)
                    .child(close),
            )
    }
}

/// What the live Trash listing adds to a stored cleanup notice this frame.
struct Actions {
    /// A resolved notice is history, even if the host lists the same checkout again.
    path: Option<HostText>,
    /// The last failure can outlive the attempt it describes. Only the live state tells us about a retry.
    retry: RetryState,
    /// The refusal the Trash keeps for this checkout, from its last delete or retry, if any.
    refused: Option<HostText>,
}

impl Actions {
    /// Use the same snapshot for progress, the path and any refusal that repeats it.
    /// A resolved notice never borrows progress from a later attempt on the same checkout.
    fn of(notice: &Notice, checkout_id: &str, trash: Option<&listing::Snapshot>) -> Actions {
        let Some((trash, host)) = trash.zip(notice.host) else {
            return Actions {
                path: None,
                retry: RetryState::Unavailable,
                refused: None,
            };
        };
        let path = if notice.resolved {
            None
        } else {
            trash.checkout_path(host, checkout_id)
        };
        // The dialog keeps the original refusal across reconnects. Its message can repeat the path,
        // so hiding just the Copy row would still leave a stale location in the bell (R-20W3N).
        let refused = trash
            .hosts
            .iter()
            .find(|entry| entry.id == host)
            .and_then(|host| {
                host.notices
                    .iter()
                    .find(|kept| kept.ids.iter().any(|id| id == checkout_id))
            })
            .filter(|kept| kept.path.is_none() || kept.path == path)
            .map(|kept| kept.message.clone());
        Actions {
            path,
            retry: if notice.resolved {
                RetryState::Unavailable
            } else {
                trash.retry_state(host, checkout_id)
            },
            refused,
        }
    }
}

/// Only a cleanup notice quotes a path in a single sentence (R-BHA03).
/// The absence of a session title doesn't tell us this. Failures concerning
/// a whole environment also have no session to name.
enum LateDetail<'a> {
    Cleanup(&'a str),
    Failure(&'a str),
}

/// A finished operation gets a bold title and detail, greyed once resolved.
/// Cleanup and failure notices can both name a session, even after
/// it disappears from the list. Older cleanup notices have no title.
fn late_entry(
    notice: &Notice,
    title: HostSentence,
    session_title: Option<&str>,
    detail: LateDetail<'_>,
    palette: &Palette,
) -> gpui::Div {
    // label_element keeps a single line's own paragraph direction. Longer output
    // isolates each line and still has one name for a screen reader.
    let detail_id = SharedString::from(format!("{ENTRY_ID_PREFIX}{}-detail", notice.id));
    let reason = HostSentence::new(detail_id.clone());
    let reason = match detail {
        LateDetail::Cleanup(text) => reason.host(&HostText::from_host(text)),
        LateDetail::Failure(text) => reason.host_lines(&HostText::from_host(text)),
    };
    let name = reason.accessible_name();
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .when(notice.resolved, |content| {
            content.text_color(theme::color(palette.fg_1))
        })
        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
        .children(session_title.map(|session_title| {
            HostSentence::new(format!("{ENTRY_ID_PREFIX}{}-session", notice.id))
                .text("Session: ")
                .host(&HostText::from_host(session_title))
        }))
        .child(
            reason
                .label_element()
                .id(detail_id)
                .role(Role::Label)
                .aria_label(name),
        )
}

/// Folder rows for the Delete band and the saved notice. An uncertain move
/// can leave two possible locations. Give each its own name and keep the
/// button's focus and copy confirmation tied to the exact path in this notice.
/// Only the clipboard and element ids use the raw spelling.
pub(crate) fn cleanup_paths(
    id: String,
    paths: &[HostText],
    place: impl Fn(HoverHelp) -> HoverHelp,
) -> Vec<gpui::Div> {
    paths
        .iter()
        .map(|path| {
            let raw = path.raw();
            let copy = copy_button(
                format!("{id}-copy-path-{raw}"),
                "Copy path",
                place(HoverHelp::tooltip("Copy folder path")),
                raw.to_owned(),
            )
            .compact()
            .keeps_focus_on_press();
            let copy = if paths.len() > 1 {
                copy.accessible_name(
                    HostSentence::new("copy-path-name")
                        .text("Copy path ")
                        .host(path)
                        .accessible_name(),
                )
            } else {
                copy
            };
            // Leave room for the compact button in the bell. In a narrow
            // sidebar the button can wrap below its path.
            div()
                .flex()
                .flex_none()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .flex_wrap()
                .child(
                    div()
                        .w(gpui::relative(0.7))
                        .flex_none()
                        .child(HostSentence::new(format!("{id}-path-{raw}")).mono(path)),
                )
                .child(div().flex_none().child(copy))
        })
        .collect()
}

/// How a session operation's title begins, before its host's name. An unconfirmed outcome is never
/// called a failure, since the operation may have completed.
///
/// Only Stop reports a partial result today (R-068V0). Give every pair a title
/// so a new action has to account for each outcome.
fn late_title(problem: Option<&LateProblem>) -> &'static str {
    match problem.map(|problem| (problem.action, problem.outcome)) {
        None | Some((LateAction::Delete, LateOutcome::Partial)) => "Session deleted on ",
        Some((LateAction::Delete, LateOutcome::Failed)) => "Delete failed on ",
        Some((LateAction::Delete, LateOutcome::Unconfirmed)) => "Could not confirm Delete on ",
        Some((LateAction::Replace, LateOutcome::Failed)) => "Replace failed on ",
        Some((LateAction::Replace, LateOutcome::Unconfirmed)) => "Could not confirm Replace on ",
        Some((LateAction::Replace, LateOutcome::Partial)) => "Session replaced on ",
        Some((LateAction::Stop, LateOutcome::Failed)) => "Stop failed on ",
        Some((LateAction::Stop, LateOutcome::Unconfirmed)) => "Could not confirm Stop on ",
        Some((LateAction::Stop, LateOutcome::Partial)) => "Stop may have left tabs open on ",
        Some((LateAction::Restart, LateOutcome::Failed)) => "Restart failed on ",
        Some((LateAction::Restart, LateOutcome::Unconfirmed)) => "Could not confirm Restart on ",
        Some((LateAction::Restart, LateOutcome::Partial)) => "Restart incomplete on ",
        Some((LateAction::Rename, LateOutcome::Failed)) => "Rename failed on ",
        Some((LateAction::Rename, LateOutcome::Unconfirmed)) => "Could not confirm Rename on ",
        Some((LateAction::Rename, LateOutcome::Partial)) => "Rename incomplete on ",
        Some((LateAction::Create, LateOutcome::Failed)) => "Session launch failed on ",
        Some((LateAction::Create, LateOutcome::Unconfirmed)) => {
            "Could not confirm session launch on "
        }
        Some((LateAction::Create, LateOutcome::Partial)) => "Session launch incomplete on ",
        Some((LateAction::OpenTab, LateOutcome::Failed)) => "Failed to open a terminal tab on ",
        Some((LateAction::OpenTab, LateOutcome::Unconfirmed)) => {
            "Could not confirm that a terminal tab opened on "
        }
        Some((LateAction::OpenTab, LateOutcome::Partial)) => {
            "Could not finish opening a terminal tab on "
        }
        Some((LateAction::CloseTab, LateOutcome::Failed)) => "Failed to close a terminal tab on ",
        Some((LateAction::CloseTab, LateOutcome::Unconfirmed)) => {
            "Could not confirm that a terminal tab closed on "
        }
        Some((LateAction::CloseTab, LateOutcome::Partial)) => {
            "Could not finish closing a terminal tab on "
        }
    }
}

/// Older supervisors included an absolute path in these saved errors. A notice can outlive
/// both the folder and the upgrade, and even a live listing can have a different path.
/// Keep the failure but don't try to split a possibly truncated path at punctuation that
/// could be part of the name (R-20W3N). New relative entry names pass through unchanged.
fn trash_reason(reason: &str) -> &str {
    if reason.starts_with(
        "could not move this archive aside for background removal; its record is retained at ",
    ) {
        // The old message also covered verification after a successful rename.
        "Farhelm couldn’t finish setting the folder aside for cleanup."
    } else if reason.starts_with("identity mismatch at /") {
        "Farhelm stopped cleanup because an item it checked no longer matches the folder it expected."
    } else if reason.starts_with('/') {
        "Farhelm couldn’t confirm this was the folder it created."
    } else if reason.starts_with("the device number of /") {
        "The checkout folder’s device number changed. Without a creation time, Farhelm couldn’t verify the folder."
    } else {
        reason
    }
}

/// Draw one record and the actions appropriate to its condition. A trash cleanup notice (`.rail-notice`) shows the host
/// and what happened, the checkout's repository and last measured size, the reason in red (greyed with the rest once
/// resolved) and when it last failed (to the minute, in the viewer's local time). An unresolved notice adds
/// the current path when known. Progress describes the live attempt, while the saved failure
/// stays visible until the helm updates the notice. Session limits and historical login PATH notices
/// offer Send feedback. A failed agent environment launch names its recipe and destination.
/// Host-specific titles use the current registry label or "Unknown host" while it is missing.
#[allow(
    clippy::too_many_arguments,
    reason = "one notice's parts and the handles its actions reach, passed through once"
)]
fn entry(
    notice: &Notice,
    host: Option<HostSentence>,
    trash_snapshot: Option<&listing::Snapshot>,
    button: &WeakEntity<NoticesButton>,
    bell: &FocusHandle,
    trash: &WeakEntity<TrashButton>,
    zone: Zone,
    palette: &Palette,
) -> gpui::Div {
    let host = host
        .map(Line::Sentence)
        .unwrap_or_else(|| Line::App("Unknown host".into()));
    let (checkout_id, name, repository, bytes, reason, at) = match &notice.content {
        NoticeContent::StuckTrash {
            checkout_id,
            name,
            repository,
            bytes,
            reason,
            at,
        } => (checkout_id, name, repository, bytes, reason, at),
        NoticeContent::HostSessionLimit | NoticeContent::FleetSessionLimit => {
            return session_limit_entry(notice, &host, button, bell, palette);
        }
        NoticeContent::DesktopLoginPathUnavailable => {
            let title = HostSentence::new(format!("{ENTRY_ID_PREFIX}{}-title", notice.id))
                .text("Could not read your login shell's PATH");
            return feedback_notice_entry(
                notice,
                title,
                "On an earlier launch, Farhelm used the PATH it inherited to find tools like ssh.",
                "Tools outside that PATH may have been unavailable.",
                button,
                bell,
                palette,
            );
        }
        NoticeContent::NewAnnouncement => return announcement_entry(notice, button, palette),
        NoticeContent::AgentEnvironmentLaunchFailed {
            recipe,
            provider,
            place_name,
            reason,
        } => {
            let title = crate::environment_ui::ProviderUi(*provider).agent_launch_failed(
                HostSentence::new(format!("{ENTRY_ID_PREFIX}{}-title", notice.id)),
                &HostText::from_host(recipe.as_str()),
                place_name.as_deref().map(HostText::from_host).as_ref(),
            );
            return late_entry(notice, title, None, LateDetail::Failure(reason), palette);
        }
        NoticeContent::LateEnvironmentDeleteFailed { provider, detail } => {
            let title = HostSentence::new(format!("{ENTRY_ID_PREFIX}{}-title", notice.id))
                .text(crate::environment_ui::ProviderUi(*provider).delete_failure_title())
                .line(&host);
            return late_entry(notice, title, None, LateDetail::Failure(detail), palette);
        }
        NoticeContent::LateDelete {
            detail,
            problem,
            paths,
            ..
        } => {
            let problem = problem.as_ref();
            let title = HostSentence::new(format!("{ENTRY_ID_PREFIX}{}-title", notice.id))
                .text(late_title(problem))
                .line(&host);
            let detail = match problem {
                Some(_) => LateDetail::Failure(detail),
                None => LateDetail::Cleanup(detail),
            };
            let paths: Vec<_> = paths
                .iter()
                .map(|path| HostText::from_host(path.as_str()))
                .collect();
            return late_entry(
                notice,
                title,
                notice.content.late_session_title(),
                detail,
                palette,
            )
            .children(cleanup_paths(
                format!("{ENTRY_ID_PREFIX}{}", notice.id),
                &paths,
                HoverHelp::beside_menu,
            ));
        }
    };
    let actions = Actions::of(notice, checkout_id, trash_snapshot);
    let name = HostText::from_host(name.as_str());
    let id = notice.id;
    let quiet = |line: gpui::Div| {
        line.text_size(px(SMALL_TEXT))
            .line_height(px(SMALL_LINE))
            .text_color(theme::color(palette.fg_2))
    };
    let title = HostSentence::new(format!("{ENTRY_ID_PREFIX}{id}-title")).line(&host);
    let size = match bytes {
        Some(bytes) => format!(" · {} last measured", listing::space(Some(*bytes), false)),
        None => " · size unknown".to_owned(),
    };
    let reason_ink = if notice.resolved {
        palette.fg_1
    } else {
        palette.danger_strong
    };
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .when(notice.resolved, |content| {
            content.text_color(theme::color(palette.fg_1))
        })
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.text(": couldn't clean up trash")),
        )
        .when(notice.resolved, |content| {
            content.child(div().font_weight(FontWeight::SEMIBOLD).child("Resolved"))
        })
        .child(
            HostSentence::new(format!("{ENTRY_ID_PREFIX}{id}-name"))
                .text("Farhelm could not finish removing ")
                .host(&name)
                .text("."),
        )
        .child(
            quiet(div()).child(
                HostSentence::new(format!("{ENTRY_ID_PREFIX}{id}-checkout"))
                    .host(&HostText::from_host(repository.as_str()))
                    .text(size),
            ),
        )
        .child(
            div()
                .text_color(theme::color(reason_ink))
                .child(host_text::element(&HostText::from_host(trash_reason(
                    reason.as_str(),
                )))),
        )
        .children(actions.path.as_ref().map(|path| {
            crate::trash::dialog::folder_path(
                format!("{ENTRY_ID_PREFIX}{id}"),
                path,
                HoverHelp::beside_menu,
            )
        }))
        .child(
            quiet(div()).child(
                HostSentence::new(format!("{ENTRY_ID_PREFIX}{id}-time"))
                    .text("Last failed ")
                    .mono(&HostText::from_host(local_time::minute(*at, zone))),
            ),
        )
        .when(!notice.resolved, |content| {
            let advice = if matches!(actions.retry, RetryState::Ready(_)) {
                "Farhelm tries again when this host’s supervisor restarts. You can also retry now."
            } else {
                "Farhelm tries again when this host’s supervisor restarts."
            };
            content
                .child(HostSentence::new(format!("{ENTRY_ID_PREFIX}{id}-advice")).text(advice))
                .when(matches!(actions.retry, RetryState::Retrying), |content| {
                    content.child(
                        div().font_weight(FontWeight::SEMIBOLD).child(
                            HostSentence::new(format!("{ENTRY_ID_PREFIX}{id}-progress"))
                                .text("Retrying…"),
                        ),
                    )
                })
        })
        .child(actions_row(
            notice,
            checkout_id,
            &name,
            &actions,
            button,
            bell,
            trash,
        ))
        .children(actions.refused.map(|refused| {
            div()
                .text_color(theme::color(palette.danger_strong))
                .child(HostSentence::new(format!("{ENTRY_ID_PREFIX}{id}-refused")).host(&refused))
        }))
}

/// A fresh feed batch offers the ordinary pending dialog until the helm records it as shown.
fn announcement_entry(
    notice: &Notice,
    button: &WeakEntity<NoticesButton>,
    palette: &Palette,
) -> gpui::Div {
    let id = notice.id;
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child("New announcement"),
        )
        .when(notice.resolved, |content| {
            content
                .text_color(theme::color(palette.fg_1))
                .child("Resolved")
        })
        .when(!notice.resolved, |content| {
            let button = button.clone();
            let open = Button::new(
                format!("rail-notice-open-announcements-{id}"),
                "Open Announcements",
                HoverHelp::tooltip("Read new announcements").beside_menu(),
                Role::Button,
            )
            .tier(Tier::Neutral)
            .on_click(move |_, window, cx| {
                let _ = button.update(cx, |button, cx| button.open_announcements(window, cx));
            });
            content.child(div().flex().child(open))
        })
}

/// Suggest filters only for the merged list. By the time they apply,
/// older sessions from a host over its own limit are already missing (R-DS2K6).
fn session_limit_entry(
    notice: &Notice,
    host: &Line,
    button: &WeakEntity<NoticesButton>,
    bell: &FocusHandle,
    palette: &Palette,
) -> gpui::Div {
    let id = notice.id;
    let mut title = HostSentence::new(format!("{ENTRY_ID_PREFIX}{id}-title"));
    let detail = if notice.content == NoticeContent::HostSessionLimit {
        title = title.line(host).text(": session limit reached");
        if notice.resolved {
            format!(
                "This host had more than {LIST_SESSIONS_CAP} sessions. Farhelm showed only its newest {LIST_SESSIONS_CAP}."
            )
        } else {
            format!(
                "This host has more than {LIST_SESSIONS_CAP} sessions. Farhelm shows only the newest \
                 {LIST_SESSIONS_CAP} by creation time. Older sessions may be hidden even if they’re still running. \
                 Delete sessions you no longer need on this host to see older ones again."
            )
        }
    } else {
        title = title.text("Farhelm session limit reached");
        if notice.resolved {
            format!("Farhelm showed only {LIST_SESSIONS_CAP} sessions across all hosts.")
        } else {
            format!(
                "Farhelm shows only {LIST_SESSIONS_CAP} sessions across all hosts in the full list. \
                 Choose one host to see sessions the full list may leave out. For sessions that haven’t ended, \
                 you can also choose Running, Waiting, or Idle. Delete sessions you no longer need to free up room."
            )
        }
    };
    feedback_notice_entry(
        notice,
        title,
        HostSentence::new(format!("{ENTRY_ID_PREFIX}{id}-detail")).text(detail),
        "Farhelm is built for tens of sessions. Send feedback if you need this many or think a bug caused it.",
        button,
        bell,
        palette,
    )
}

/// Conditions that offer feedback share the ordinary panel dismissal and read mark, and the feedback dialog returns
/// focus as R-DK175 says when it closes: to the bell only if it held focus (R-B3WX3).
fn feedback_notice_entry(
    notice: &Notice,
    title: HostSentence,
    detail: impl IntoElement,
    guidance: &'static str,
    button: &WeakEntity<NoticesButton>,
    bell: &FocusHandle,
    palette: &Palette,
) -> gpui::Div {
    let id = notice.id;
    let (button, bell) = (button.clone(), bell.clone());
    let feedback = Button::new(
        format!("{SEND_FEEDBACK_ID_PREFIX}{id}"),
        "Send feedback",
        HoverHelp::tooltip("Open the Farhelm feedback dialog").beside_menu(),
        Role::Button,
    )
    .tier(Tier::Neutral)
    .on_click(move |_, window, cx| {
        let mark = Mark::take(cx);
        let _ = button.update(cx, |button, cx| button.close(window, cx));
        crate::feedback::open(&bell, &mark, window, cx);
    });
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .when(notice.resolved, |content| {
            content.text_color(theme::color(palette.fg_1))
        })
        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
        .when(notice.resolved, |content| {
            content.child(div().font_weight(FontWeight::SEMIBOLD).child("Resolved"))
        })
        .child(detail)
        .child(guidance)
        .child(div().flex().child(feedback))
}

/// Explain the guard that actually blocked Retry now. In particular, a failed read
/// can be a failure to read the host list itself, before checking this host.
fn retry_help(state: &RetryState) -> &'static str {
    match state {
        RetryState::Ready(_) => "Try deleting this checkout’s files again (asks to confirm)",
        RetryState::Retrying => RETRYING_HELP,
        RetryState::Checking => "Farhelm is checking Trash.",
        RetryState::Disconnected => "This host isn’t connected.",
        RetryState::ReadFailed => "Farhelm couldn’t check Trash. Open Trash for details.",
        RetryState::HostNeedsUpdate => {
            "Update Farhelm on this host to retry from here. Open Trash to review its entries."
        }
        RetryState::TooManyCheckouts => {
            "This host has too many entries in Trash for Farhelm to clean up."
        }
        RetryState::Unavailable => "Trash no longer lists this checkout as needing a retry.",
        RetryState::BusyOtherCleanup => "Another Trash cleanup is in progress.",
        RetryState::HostBusy => "Another operation on this host is blocking cleanup.",
    }
}

/// The two actions that close the panel for a dialog. Copy path stays with the path itself.
fn actions_row(
    notice: &Notice,
    checkout_id: &str,
    name: &HostText,
    actions: &Actions,
    button: &WeakEntity<NoticesButton>,
    bell: &FocusHandle,
    trash: &WeakEntity<TrashButton>,
) -> impl IntoElement {
    let (host, checkout) = (notice.host, checkout_id.to_owned());
    let (retry_button, retry_trash) = (button.clone(), trash.clone());
    let retry = host.filter(|_| !notice.resolved).map(|host| {
        let retrying = matches!(actions.retry, RetryState::Retrying);
        Button::new(
            format!("{RETRY_ID_PREFIX}{}", notice.id),
            if retrying { "Retrying…" } else { "Retry now" },
            HoverHelp::tooltip(retry_help(&actions.retry)).beside_menu(),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .when(retrying, |button| {
            button.accessible_name(
                HostSentence::new(format!("{RETRY_ID_PREFIX}{}-label", notice.id))
                    .text("Retrying cleanup of ")
                    .host(name)
                    .accessible_name(),
            )
        })
        .disabled(!matches!(actions.retry, RetryState::Ready(_)))
        .on_click(move |_, window, cx| {
            // Taken in the handler, after the focus coordinator counted this press or key.
            let mark = Mark::take(cx);
            let _ = retry_button.update(cx, |button, cx| button.close(window, cx));
            TrashButton::ask_retry(&retry_trash, host, &checkout, &mark, window, cx);
        })
    });
    let (button, bell, trash) = (button.clone(), bell.clone(), trash.clone());
    let open_trash = Button::new(
        format!("{OPEN_TRASH_ID_PREFIX}{}", notice.id),
        "Open Trash",
        HoverHelp::tooltip("Open Trash to view trashed checkouts across your hosts").beside_menu(),
        Role::Button,
    )
    .tier(Tier::Neutral)
    .on_click(move |_, window, cx| {
        // Taken in the handler, after the focus coordinator counted this press or key.
        let mark = Mark::take(cx);
        let _ = button.update(cx, |button, cx| button.close(window, cx));
        let returns_to = ReturnTo::Control(bell.clone());
        let _ = trash.update(cx, |trash, cx| trash.open(returns_to, &mark, window, cx));
    });
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(8.))
        .children(retry)
        .child(open_trash)
}
