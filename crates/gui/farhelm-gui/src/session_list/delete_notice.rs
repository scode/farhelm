//! The Delete notice band: every notice a completed Delete carried, oldest first, shown across the list's column under
//! the status segments until the user dismisses them.
//!
//! Keep the reply's text in the band even without a saved ID (R-74JV4, R-CJASV, R-APG16). Keep any ID alongside
//! the text so Dismiss can acknowledge the right entry even when two notices read alike (R-FN8KY).
//!
//! Ported from the old app's `DeleteNotice` and its `.delete-notice` band in `list/view.rs`, and the stylesheet's
//! `.delete-notice` rules, at
//! reference commit `24bc0580`; the old band held one notice at a time. Here's the TLDR of the rules:
//!
//! - **Every Delete this window sends reports here.** The row's, the header's, the Delete shortcut's and the bulk
//!   Delete's all go through [`super::delete::start`], whose completion hands the reply's notice to [`publish`]; an
//!   environment session's Delete goes through [`super::environment_delete`]'s instead, which hands its result to
//!   [`publish_environment`]; a plain Replace and the launcher's Replace with settle through
//!   [`super::replace::settle`], which hands over the source's. A Delete that an agent or the command line sent shows
//!   nothing here, since its reply never reaches this window.
//! - **Notices add up.** A bulk Delete, or one Delete after another, can leave several folders behind. A new
//!   notice goes below the ones already there and a Delete with nothing to report (an
//!   archived checkout, or no checkout at all) changes nothing. One Dismiss clears them all.
//! - **Bounded and scrolled.** The band is at most [`MAX_HEIGHT`] and [`MAX_SHARE`] of the column high, so the sessions
//!   stay in reach however many notices wait, and past that the notices scroll in a region of their own ([`notices`]).
//!   Keep the scroll stop even alongside Copy path. Tab to a button skips text-only notices, and adding the first
//!   button must leave a focused stop in place (R-A06TZ, R-KNSJK). A new notice
//!   is scrolled into view and moves no focus (R-74JV4). It can fill the band by itself, and Dismiss forgets the ones
//!   above it too, so a thumb shows that there is more ([`overflow_cue`]). Dismiss and the "stays" count stay outside
//!   the region, always in view.
//! - **An environment Delete's "stays" count is true only for a while** ([`publish_environment`]). A session-lane
//!   Delete whose environment stayed shows "The sandbox stays: N other sessions are in it" (the provider's words,
//!   [`crate::environment_ui::ProviderUi::delete_kept`]) above the notices, and the band remembers which host that
//!   count describes ([`Kept`]). There is one count at most, the newest. A later environment Delete on the same host
//!   without a count (one that sealed the environment, a whole-environment Delete, or one the helm no longer knew)
//!   retires it. A hosts read that no longer lists the host or lists it being deleted retires it too, since the
//!   environment is then going or gone some other way ([`follow_hosts`]); a pending or failed hosts read proves
//!   nothing, and the session list is never consulted. A Delete that says nothing about that environment leaves the
//!   count alone, whatever notice it brings. Retiring a count never touches a notice, the one it came with included.
//! - **One entry per reply.** The source's [`Labels`] go above the helm's words. The paths the helm supplied
//!   separately go below them, each with Copy path. Older replies can name a path only in the text. Never guess
//!   which part to copy. The count stays on a line of its own.
//! - **Per UI session.** The band is kept in a [`PerSession`], so a reset starts the window with no band, as the old
//!   app's reload did, and switching the open session leaves it alone. The list redraws when it changes ([`observe`]).
//! - **A store of its own, not the notice center's or the operation store's.** The migration's orchestrator prescribed
//!   this shape on 2026-11-16, when it asked for the band, and its review gate asked for the reasons to be recorded.
//!   The notice center ([`crate::notices`]) keeps its posted notices across a reset. This band belongs to the UI
//!   session whose Delete reply drew it and goes away when that UI session is retired. The
//!   operation store's per-session slot (`super::outcome`) is cleared by the session's next operation and goes with
//!   its row, and the notice exists to outlive the row: showing a Replace's notice on the replacement's row was the
//!   stopgap this replaces, and it had to drop the notice whenever the replacement already had work running. And the
//!   list's own per-session state is out of reach of a Delete's completion, which runs with the app alone, not the
//!   list (the same reason [`super::delete`]'s record of this window's own Deletes is a global).
//! - **Dismiss and focus.** Dismiss takes the whole band away. If Dismiss or the notices' region held focus, that goes
//!   with it, and the focus coordinator then sends focus home (R-S0XCJ). Nothing here moves focus itself.
//! - **Rows move, menus stay.** The band moves the rows below it as it comes and goes. An open row menu stays open (the
//!   layer manager's "An overlay closes when its subject is gone, not when it moves"): one opened from its ⋯ button or
//!   with Shift+F10 follows its button, while one opened by a right press stays where it opened (R-ZQ9X6, R-MRDFC). The
//!   old app closed it instead, which the foundations' parity file records as superseded by R-ZQ9X6 and R-2805S.
//!
//! While the Hosts panel shows in place of the list's column the band is not drawn, as the old band was hidden with the
//! rest of the column, and it shows again when Sessions comes back, with the newest notice of any that arrived
//! meanwhile in view.

use farhelm_proto::SessionDeleteOutcome;
use farhelm_proto::ui_channel::{HostView, SessionRow};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, BorrowAppContext as _, Context, Global, InteractiveElement, IntoElement,
    ParentElement, Role, ScrollHandle, SharedString, StatefulInteractiveElement, Styled,
    Subscription, Window, div, px, relative,
};

use super::SessionList;
use crate::components::{Button, HoverHelp, Ring, overflow_cue, scroll_stop};
use crate::host_text::{HostSentence, HostText};
use crate::hosts::identity;
use crate::session::{self, PerSession};
use crate::theme::{self, metrics};

/// The band's element id and debug selector: tests find the band, and its place in the column, by this.
pub(super) const BAND_ID: &str = "session-delete-notice";

/// The "stays" count's element id: the app's words for it, above the notices.
pub(super) const KEPT_ID: &str = "session-delete-notice-kept";

/// The element id and debug selector of the notices' scroll stop, drawn whenever the band holds a notice.
pub(super) const LIST_ID: &str = "session-delete-notice-list";

/// What every notice's element id starts with, followed by its [`Notice::id`]: the host sentence that carries the
/// helm's words, named by them.
pub(super) const TEXT_ID_PREFIX: &str = "session-delete-notice-text-";

/// The Dismiss button's element id.
pub(super) const DISMISS_ID: &str = "session-delete-notice-dismiss";

/// `.delete-notice`'s gap between the words and Dismiss, `0.5rem`, and the gap between one notice and the next.
const GAP: f32 = 8.;

/// The band's cap, in pixels and as a share of the column. Both are below the attention list's (`attention.rs`), which
/// can fill its own cap in the same column at the same time, so that the two together never take the whole column.
pub(super) const MAX_HEIGHT: f32 = 240.;
const MAX_SHARE: f32 = 0.35;

/// What the band shows under the current UI session. App-wide, like the selection, which assumes one window (see the
/// module docs for why it is not the list's own state).
#[derive(Default)]
struct Band(PerSession<Shown>);

impl Global for Band {}

/// The band's state: an environment Delete's "stays" count while it shows one ([`Kept`]), and the helm's notices. The
/// band shows nothing while it has neither.
#[derive(Clone, Debug, Default)]
pub(super) struct Shown {
    pub(super) kept: Option<Kept>,
    /// The notices the user has not dismissed, oldest first.
    pub(super) notices: Vec<Notice>,
    /// The next notice's [`Notice::id`]. It outlives a Dismiss, so that a later notice never takes a dismissed one's
    /// id.
    next_id: u64,
    /// The notices' scroll state. It lives here rather than in the list's element state so that a notice can ask to be
    /// scrolled into view as it arrives, even while the Hosts panel hides the band: the next frame that draws the band
    /// then does it.
    scroll: ScrollHandle,
}

/// Keep the source labels, the helm's words and any copyable paths together. Even identical replies need
/// separate ids so dismissing one never gives the next one's buttons its focus or copy confirmation (R-SAMRN).
#[derive(Clone, Debug)]
pub(super) struct Notice {
    id: u64,
    /// The helm's ID. The band's own ID above exists even when the helm couldn't save its copy.
    notice_id: Option<i64>,
    labels: Labels,
    pub(super) text: HostText,
    paths: Vec<HostText>,
}

/// The session being removed can leave the store before its reply arrives (R-6XCCZ).
/// Keep only its display labels for the lifetime of the notice (R-H800G).
#[derive(Clone, Debug, Default)]
pub(crate) struct Labels {
    title: Option<HostText>,
    host: Option<HostText>,
}

/// A centered confirmation or queued action can outlive the source row. Keep the title
/// from the question but look up the host by id, so an alias change still takes effect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Source {
    /// The question can outlive a rename or a filter. Never recover its target from the latest label.
    pub(super) agent_instance: Option<String>,
    pub(super) host: i64,
    pub(super) title: HostText,
}

impl Source {
    /// A refusal from an earlier Delete must not open an override about a replacement.
    pub(super) fn still_current(&self, key: &str, cx: &App) -> bool {
        session::current_store(cx)
            .and_then(|store| store.read(cx).collections().get::<SessionRow>(key))
            .is_some_and(|row| {
                row.host == self.host && row.info.agent_instance == self.agent_instance
            })
    }

    /// Use the same escaped title as the question. Neither the title nor the host id authorizes the request.
    pub(super) fn from_row(row: &SessionRow) -> Self {
        Self {
            host: row.host,
            agent_instance: row.info.agent_instance.clone(),
            title: HostText::from_host(row.info.title.as_str()),
        }
    }
}

impl Labels {
    /// The launcher already resolves the source title, including the distinction between
    /// a missing row and an untitled session. Both can still have a known host.
    pub(crate) fn for_launcher(title: Option<HostText>, host: Option<&HostView>) -> Self {
        Self {
            title,
            host: host.map(identity::display_name),
        }
    }

    /// Capture the source at dispatch, including a rename while the question was open.
    /// Use the question's title only if the session has since left the listing.
    pub(super) fn capture(key: &str, fallback: Option<&Source>, cx: &App) -> Self {
        let Some(store) = session::current_store(cx) else {
            return Self::default();
        };
        let collections = store.read(cx).collections();
        let row = collections.get::<SessionRow>(key);
        let Some(Source { host, title, .. }) =
            row.map(Source::from_row).or_else(|| fallback.cloned())
        else {
            return Self::default();
        };
        Self {
            title: (!title.raw().is_empty()).then_some(title),
            host: collections
                .get::<HostView>(&HostView::key(host))
                .map(identity::display_name)
                .or_else(|| row.and_then(|row| identity::row_host_name(row, None))),
        }
    }

    /// Leave out the join word when only one label is known.
    fn line(&self, id: u64) -> Option<HostSentence> {
        let line = HostSentence::new(format!("session-delete-notice-context-{id}"));
        match (&self.title, &self.host) {
            (Some(title), Some(host)) => Some(line.host(title).text(" on ").host(host)),
            (Some(label), None) | (None, Some(label)) => Some(line.host(label)),
            (None, None) => None,
        }
    }
}

/// An environment Delete's "stays" count: the app's `words` for it ([`crate::environment_ui::ProviderUi::delete_kept`])
/// and the host whose environment it describes, which retires it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Kept {
    pub(super) host: i64,
    pub(super) words: String,
}

impl Shown {
    /// Append and reveal a cleanup notice. A reply without one leaves the scroll position alone.
    pub(super) fn notice(&mut self, labels: Labels, outcome: SessionDeleteOutcome) {
        let Some(notice) = outcome.notice else {
            return;
        };
        // The notices are the scrolling element's direct children in this order, so this is the new one's index there.
        self.scroll.scroll_to_item(self.notices.len());
        self.notices.push(Notice {
            id: self.next_id,
            notice_id: outcome.notice_id,
            labels,
            text: HostText::from_host(notice),
            paths: outcome
                .notice_paths
                .into_iter()
                .map(HostText::from_host)
                .collect(),
        });
        self.next_id += 1;
    }

    /// A successful environment Delete of a session on `host`, with `kept` its "stays" words when the reply carried a
    /// count. Any cleanup notice joins the band as for an ordinary Delete.
    ///
    /// A count replaces whatever count the band showed. Without one, a count for the same host is retired, since this
    /// Delete may have sealed the environment or not (a missing count proves neither), and one for another host stays.
    pub(super) fn environment_delete(
        &mut self,
        host: i64,
        kept: Option<String>,
        labels: Labels,
        outcome: SessionDeleteOutcome,
    ) {
        if let Some(words) = kept {
            self.kept = Some(Kept { host, words });
        } else if self.kept.as_ref().is_some_and(|kept| kept.host == host) {
            self.kept = None;
        }
        self.notice(labels, outcome);
    }
}

/// Ordinary Delete and both kinds of Replace publish only when the helm has something to say.
pub(super) fn publish(labels: Labels, outcome: SessionDeleteOutcome, cx: &mut App) {
    if outcome.notice.is_none() {
        return;
    }
    cx.update_default_global::<Band, _>(|band, cx| band.0.current(cx).notice(labels, outcome));
}

/// An environment Delete this window sent of a session on `host` succeeded ([`Shown::environment_delete`] has the
/// rules). One the helm answered with 404, the session already gone, counts too, with neither a count nor a notice.
pub(super) fn publish_environment(
    host: i64,
    kept: Option<String>,
    labels: Labels,
    outcome: SessionDeleteOutcome,
    cx: &mut App,
) {
    // A push may have retired the environment before the reply arrived.
    // Discard only the count. The checkout notice is independent of it.
    let kept = kept.filter(|_| !environment_gone(host, cx));
    cx.update_default_global::<Band, _>(|band, cx| {
        band.0
            .current(cx)
            .environment_delete(host, kept, labels, outcome)
    });
}

/// Use the same host evidence whether the push or the Delete reply comes first.
fn environment_gone(host: i64, cx: &App) -> bool {
    session::current_store(cx).is_some_and(|store| {
        super::environment::deleting_or_gone(store.read(cx).collections(), host)
    })
}

/// Retire a "stays" count once the environment is gone or being deleted, keeping every
/// notice; a pending or failed read proves nothing. The old `kept_band_after_hosts_read`. The session list calls it
/// whenever its store changes; it changes the band only when there is a count to retire, so the band's observers hear
/// nothing otherwise.
pub(super) fn follow_hosts(cx: &mut App) {
    let Some(host) = shown(cx).kept.map(|kept| kept.host) else {
        return;
    };
    if environment_gone(host, cx) {
        cx.update_default_global::<Band, _>(|band, cx| band.0.current(cx).kept = None);
    }
}

/// Acknowledge the whole band, including notices scrolled out of view. A reply
/// that arrived after this button was drawn belongs to the next frame.
fn dismiss(next_id: u64, kept: Option<&Kept>, cx: &mut App) {
    let ids = cx.update_default_global::<Band, _>(|band, cx| {
        let shown = band.0.current(cx);
        if shown.kept.as_ref() == kept {
            shown.kept = None;
        }
        let end = shown.notices.partition_point(|notice| notice.id < next_id);
        shown
            .notices
            .drain(..end)
            .filter_map(|notice| notice.notice_id)
            .collect()
    });
    crate::rail_notices::mark_read(ids, cx);
}

/// What the band shows now, read without starting anything over: nothing with no notice, after a reset until the next
/// publish, and while the window is inert.
fn shown(cx: &App) -> Shown {
    cx.try_global::<Band>()
        .and_then(|band| band.0.read(cx))
        .cloned()
        .unwrap_or_default()
}

/// Redraw `list` whenever the band changes. A Delete's completion runs inside the operation store's update, which the
/// list redraws for anyway, but Dismiss changes nothing else the list reads, so the list watches the band itself rather
/// than rely on whatever else changed beside it.
pub(super) fn observe(cx: &mut Context<SessionList>) -> Subscription {
    cx.observe_global::<Band>(|_, cx| cx.notify())
}

/// The band for the list's column, or `None` while it has neither a count nor a notice: the count, then the notices in
/// their scroll stop ([`notices`]), taking the width, and Dismiss (the old ghost `.btn`) at the band's top edge. The
/// words are the old `.delete-notice` row's: the old `.status` line's 14 pixels with its 28-pixel padding, wrapping
/// anywhere in a long path.
pub(super) fn band(window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let Shown {
        kept,
        notices: unread,
        scroll,
        next_id,
    } = shown(cx);
    if kept.is_none() && unread.is_empty() {
        return None;
    }
    let counted = kept.is_some();
    let count = kept.as_ref().map(|kept| {
        div()
            .flex_none()
            .px(metrics::LIST_STATUS_PAD)
            .pt(metrics::LIST_STATUS_PAD)
            // Notices below bring their own space.
            .when(unread.is_empty(), |count| {
                count.pb(metrics::LIST_STATUS_PAD)
            })
            .child(HostSentence::new(KEPT_ID).text(kept.words.clone()))
    });
    // A reset starts the band's local IDs over. A click from the previous
    // connection must never acknowledge notices in the new one.
    let connection = session::current_ui_session(cx);
    let list = (!unread.is_empty()).then(|| notices(unread, counted, &scroll, window, cx));
    let button = Button::new(
        DISMISS_ID,
        "Dismiss",
        HoverHelp::tooltip("Dismiss").below(),
        Role::Button,
    )
    .on_click(move |_, _, cx| {
        if session::current_ui_session(cx) == connection {
            dismiss(next_id, kept.as_ref(), cx);
        }
    });
    // Two boxes for the two caps, as the attention list has: the outer one takes at most its share of the column, the
    // inner one at most its pixels of that. The words' column is stretched to the inner box, so what is left under the
    // count is the height the notices scroll in.
    Some(
        div()
            .flex_none()
            .flex()
            .flex_col()
            .min_h_0()
            .max_h(relative(MAX_SHARE))
            .child(
                div()
                    .id(BAND_ID)
                    .debug_selector(|| BAND_ID.into())
                    .flex()
                    .flex_row()
                    .min_h_0()
                    .max_h(px(MAX_HEIGHT))
                    .gap(px(GAP))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .text_size(metrics::TEXT_ROW_TITLE)
                            .children(count)
                            .children(list),
                    )
                    .child(div().flex_none().self_start().child(button)),
            )
            .into_any_element(),
    )
}

/// The band's notices, `unread`, oldest first, in a region that scrolls with `scroll` once they outgrow the band.
///
/// The region is a tab stop whenever it is drawn, one short notice included, as a [`ScrollBox`] is. It is the bare
/// [`scroll_stop`] rather than that box because the band's words sit on the column's own ground, without the box's well
/// and border. `counted` is whether the "stays" count is drawn above, whose own padding already sets the notices off
/// from the status segments.
///
/// [`ScrollBox`]: crate::components::ScrollBox
fn notices(
    unread: Vec<Notice>,
    counted: bool,
    scroll: &ScrollHandle,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let id = SharedString::from(LIST_ID);
    let scroller = div()
        .id("session-delete-notice-scroller")
        .flex()
        .flex_col()
        .flex_shrink_1()
        .min_h_0()
        .overflow_y_scroll()
        .gap(px(GAP))
        .px(metrics::LIST_STATUS_PAD)
        .pt(if counted {
            px(GAP)
        } else {
            metrics::LIST_STATUS_PAD
        })
        .pb(metrics::LIST_STATUS_PAD)
        .children(unread.into_iter().map(|notice| {
            // One direct child per notice so Shown::notice can reveal it by index.
            // Keep the entry at its full height even when its paths alone fill the band.
            div()
                .flex_none()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(px(4.))
                .children(
                    notice
                        .labels
                        .line(notice.id)
                        .map(|line| div().text_size(metrics::TEXT_SM).child(line)),
                )
                .child(
                    HostSentence::new(format!("{TEXT_ID_PREFIX}{}", notice.id)).host(&notice.text),
                )
                .children(crate::rail_notices::cleanup_paths(
                    format!("session-delete-notice-{}", notice.id),
                    &notice.paths,
                    HoverHelp::below,
                ))
        }));
    let stop = div()
        .id(LIST_ID)
        .debug_selector(|| LIST_ID.into())
        .flex()
        .flex_col()
        .min_w_0()
        .min_h_0()
        .child(crate::focus::scroll_region(scroller, scroll))
        .child(overflow_cue(scroll, theme::palette(cx).fg_dim));
    scroll_stop(
        stop,
        &id,
        scroll,
        Role::Region,
        "Delete notices".into(),
        Ring::default(),
        window,
        cx,
    )
}
