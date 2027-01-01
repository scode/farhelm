//! What a session says about its own operations beyond "in flight": the refusal of the last one, the notice a
//! successful one left, and whether a Restart or Replace is queued or waiting on the host. The row, header
//! and recovery card share the same lines. A refused or still waiting tab close has its own
//! operation key and line but uses the same Dismiss control ([`tab_outcome`]).
//!
//! R-FYHV7: "a failure or partial result shows on the source row", and R-4WWSV, R-N3XXK: after a Replace or Restart
//! request "has waited about two seconds, the sidebar row, session header and interrupted-session card share a spinner,
//! the host and elapsed seconds until the reply", and "The display updates about once a second". Ported from the old
//! app's one error slot per session (`errors` in `session_ops.rs`, filled by `list/view.rs` with "Stop: …" and
//! "Replace: …") and its `LaunchProgress` (`launch_progress.rs`) at the reference commit. Cleanup notices from
//! Delete and Replace go to the list's Delete notice band (`super::delete_notice`), since the row they were
//! about is gone. Here's the TLDR of the rules:
//!
//! - **One dismissible line per session.** The row, header and cards act on one operation store slot
//!   ([`crate::operations::Operations::failure`]): a refusal, or a partial result a success carried (a Stop that could
//!   not close a tab), which the operation's completion records there with [`crate::operations::Operations::note`]. The
//!   menu repeats the words without Dismiss. Starting another operation on the session or resetting the
//!   window also clears the line. At the helm's own reply bound the line uses neutral ink with no prefix. A pushed result
//!   can clear it earlier ([`forget_settled`], R-0AM7N). A slow environment session Delete uses its own neutral
//!   notice (R-1CJK0).
//!   A Stop and suspend deadline and a successful Stop whose sibling failed use the same slot in
//!   neutral ink, without a prefix. Both clear once the host is suspended or deleting. A failed Suspend or incomplete
//!   cleanup when every Stop succeeded has the same lifetime and no prefix, but keeps the failure ink. Its Suspend
//!   button belongs on the row and in the open session's pane: below the header's top row, or on the recovery card
//!   while that draws the line instead. The menu already has Suspend. Refusals and partial results are drawn in the
//!   danger ink. Rename names the action like Stop and Restart if the editor wasn't there to take
//!   the refusal itself. Delete shows the words alone. The open session's
//!   header shows the same line below its top row ([`pane_line`]), as the old header's error lines did, or on the
//!   recovery card while that is drawn.
//! - **A not-started line is one of them.** A marked row a bulk action skipped because its commands were refused says
//!   so ("Pin: not started, …", "Delete: not started, …"), and so does a session whose own confirmed action found it
//!   busy. [`super::bulk`] records that line in the same slot with [`crate::operations::Operations::skipped`], so a
//!   refusal the busy request settles with replaces it. When a skipped action finds a waiting line, host notice or recovery
//!   offer, the explanation shares that line and its lifetime. The earlier outcome
//!   still determines the ink and the action offered.
//! - **The wait clock is the ticker's, never a timer of its own.** One clock serves Replace and Restart, the two
//!   requests R-4WWSV and R-N3XXK give this line, and a session has at most one, since it has at most one request in
//!   flight. A [`ticker::after`] deadline shows the line two seconds after the request; from then the line counts the
//!   whole seconds since it, read from [`ticker::wall_now`], and the ticker's shared one-second clock
//!   ([`ticker::every_second`]) moves it on. Both fire whether or not the window is active (R-43P5B). The threshold is
//!   a deadline of its own because the shared clock's cadence would show the line up to a second late. The line hides
//!   the moment its request settles; the clock goes at its threshold or at the next second, whichever comes first.
//! - **One UI session.** A clock shows only while the current operation store has its work in flight, and every prune
//!   checks the same, so after a reset (R-XC6EG) a clock kept from before shows nothing and goes at the next prune: the
//!   new store has none of the old requests in flight, and a request started under it starts that key's clock over
//!   ([`start_clock`]). So the clocks need no keying on the store.
//!
//! The words and lines are functions of a session's key, so the row and the open session's header show the same ones.

use std::collections::HashMap;
use std::time::{Duration, SystemTime};

use farhelm_helm_client::Collections;
use farhelm_proto::notices::{LateAction, Notice, NoticeContent};
use farhelm_proto::ui_channel::SessionRow;
use gpui::{
    App, AppContext as _, Context, Div, ElementId, Entity, Global, Hsla, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, Role, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled, Subscription, div, prelude::FluentBuilder as _, px,
};

use super::availability::{Availability, SessionAction, SessionAvailability};
use super::row_marks::HelpPlace;
use super::{environment, menu};
use crate::assets::Icon;
use crate::components::{Button, HoverHelp, IconButton, Tier, spinner_icon};
use crate::host_text::{HostSentence, Line, duplicate_identity_sentence};
use crate::operations::{Failure, OpKey, ReplyBound, Tone, Work};
use crate::theme::{self, metrics};
use crate::{session, ticker};

/// How long a Restart or a Replace waits before its line shows: the old `LaunchProgress`'s two whole seconds, so a quick
/// reply adds nothing.
pub(crate) const PROGRESS_SHOWS_AFTER: Duration = Duration::from_secs(2);

// ---- The words -------------------------------------------------------------------------------------------------------

/// Name the action in front of a refusal or partial result, including a Rename its editor
/// didn't show. Delete keeps the helm's words alone. [`sentence`] leaves waiting lines and
/// host notices unprefixed (R-0AM7N, R-VFSWX).
pub(super) fn prefix(work: Work) -> Option<&'static str> {
    match work {
        Work::Stop => Some("Stop: "),
        Work::Replace => Some("Replace: "),
        Work::Seen { read: true } => Some("Mark read: "),
        Work::Seen { read: false } => Some("Mark unread: "),
        Work::Restart => Some("Restart: "),
        Work::Rename => Some("Rename: "),
        // The old app's tab error line ("Open tab: " and the supervisor's words: a vanished folder, a shell that died
        // at once). A new tab is the session's own work, so its refusal shows where the session's others do.
        Work::TabOpen => Some("Open tab: "),
        // The old app's pin lines (`on_pin` and `on_move_pin` in `list/view.rs`): a pin's and a move's refusals are
        // told apart by their names.
        Work::Pin => Some("Pin: "),
        Work::Mute => Some("Mute: "),
        Work::MovePin => Some("Move pin: "),
        Work::SessionGroup => Some("Move to group: "),
        // Suspend and Resume apply to both providers.
        Work::Suspend => Some("Suspend: "),
        Work::Resume => Some("Resume: "),
        Work::StopAndSuspend => Some("Stop: "),
        // A probe, a setup, a host's removal, Update and uninstall are host work, never on a session's key, so no row
        // line ever names them; tunnel work has a key of its own, a launch is the launcher's, on a launch key, and an
        // approval answer is on its request's key, whose card shows its refusal. A tab's close is on the tab's key,
        // whose refusal the tab strip shows. A configuration import is on its own key, and its question shows its
        // refusal.
        Work::Delete(_)
        | Work::EnvironmentDelete
        | Work::Save
        | Work::DeleteRecipe
        | Work::Probe
        | Work::Setup
        | Work::TunnelOpen
        | Work::TunnelClose
        | Work::Launch
        | Work::RemoveHost
        | Work::ForgetHost
        | Work::SendFeedback
        | Work::Answer
        | Work::UpdateHost
        | Work::UninstallHost
        | Work::RetryHost
        | Work::AdoptHost
        | Work::TakeOverHost { .. }
        | Work::TrashDelete
        | Work::EnableLingering
        | Work::DismissHostWarning
        | Work::TabClose
        | Work::ImportConfig => None,
    }
}

/// The one outcome shared by the row, menu and header, including a deadline notice while work carries on.
pub(crate) fn current_line(key: &str, cx: &App) -> Option<Failure> {
    session::current_operations(cx)
        .and_then(|operations| operations.read(cx).failure(&OpKey::session(key)).cloned())
}

/// Compare against what the window knew when it sent this session's request (R-0AM7N).
/// This only clears the shared line. The Rename editor needs proof about one specific Save (R-XRY0V).
fn is_settled(
    wait: &mut ReplyBound,
    key: &str,
    tab: Option<&str>,
    collections: &Collections,
) -> bool {
    for notice in collections.ordered::<Notice>() {
        if notice.id > wait.newest_notice
            && let NoticeContent::LateDelete {
                problem: Some(problem),
                ..
            } = &notice.content
            && !problem.agent_replace
            && problem.action == wait.action
            && problem.session_id.as_deref() == Some(key)
            && problem.tab_id.as_deref() == tab
        {
            return true;
        }
    }

    if let Some(id) = tab {
        // A filtered-out session says nothing about its tabs. A listed session has the whole roster.
        let gone = match collections.get::<SessionRow>(key) {
            Some(row) => !row.info.tabs.iter().any(|tab| tab.id == id),
            None => session::listing_proves_gone(collections, key),
        };
        return gone;
    }
    if matches!(wait.action, LateAction::Delete | LateAction::Replace) {
        return session::listing_proves_gone(collections, key);
    }
    let Some(current) = ReplyBound::success(collections, key, wait.action) else {
        return false;
    };
    // A queued bulk action can be sent while a filter hides its row. The first number we see may predate
    // the request. Only a subsequent increase proves success.
    current > *wait.seen.get_or_insert(current)
}

/// Leave late problems to Notifications. Their arrival retires the waiting line just as a late success does.
pub(super) fn forget_settled(cx: &mut App) {
    if let Some(operations) = session::current_operations(cx) {
        operations.update(cx, |operations, cx| {
            operations.forget_settled(is_settled, cx);
        });
    }
}

// ---- The lines -------------------------------------------------------------------------------------------------------

const CONTROL_GAP: gpui::Pixels = px(6.);
const SUSPEND: &str = "Suspend";

/// `key`'s operation outcome under its row. The selected row always uses the fill's ink for legibility.
pub(super) fn row_line(
    key: &str,
    selected: bool,
    window: &mut gpui::Window,
    cx: &mut App,
) -> Option<Div> {
    let line = current_line(key, cx)?;
    // A bulk refusal can put this message on every visible row (R-44AXK). Give the text the
    // row's full width after any group indent, reserving the controls in padding. Return
    // that space as margin so the buttons stay in flow and still count toward row height.
    // Dismiss uses the compact icon (13), RowMenu side padding (5) and border (1).
    let mut reserved = px(13. + 2. * (5. + 1.)) + CONTROL_GAP;
    let recovery = recovery(key, "session", window, cx).map(|button| {
        // Match the ordinary button's label, side padding and border. Only reserve
        // this space when Suspend is actually offered on this frame.
        let run = gpui::TextStyle {
            font_family: crate::assets::UI_FONT.into(),
            font_weight: gpui::FontWeight::MEDIUM,
            ..Default::default()
        }
        .to_run(SUSPEND.len());
        let label = window
            .text_system()
            .shape_line(SUSPEND.into(), metrics::TEXT_SM, &[run], None);
        let width = label.width.ceil() + (metrics::BUTTON_PAD.1 + px(1.)) * 2.;
        reserved += width + CONTROL_GAP;
        div().w(width).flex_none().child(button)
    });
    Some(
        with_controls(
            div()
                .w_full()
                .flex_none()
                .pr(reserved)
                .mr(-reserved)
                .child(line_text(
                    SharedString::from(format!("session-outcome-{key}")),
                    &line,
                    outcome_ink(line.tone, selected, theme::palette(cx)),
                )),
            recovery,
            Dismiss::session(key, "session-line", HelpPlace::Row { selected }, line),
        )
        .capture_key_down(super::reveal_before_activation(key.to_owned())),
    )
}

/// A post-Stop marker or a grouped outcome determines whether to show recovery. Only Suspend's availability matters for
/// the frame, even on a host that cannot be stopped. `begin_shown` rechecks Suspend at the press, so
/// a new launch can refuse it and a newly suspended environment cannot turn it into Resume.
pub(crate) fn recovery(
    key: &str,
    surface: &str,
    window: &mut gpui::Window,
    cx: &mut App,
) -> Option<Button> {
    let Tone::RecoverSuspend { host } = current_line(key, cx)?.tone else {
        return None;
    };
    let launcher_wait = menu::launcher_wait(cx);
    let store = session::current_store(cx)?;
    let collections = store.read(cx).collections();
    let row = collections.get::<SessionRow>(key)?;
    let env = environment::Environment::of(row, collections)?;
    if env.host.id != host || env.suspended() || env.stopped() || env.deleting().is_some() {
        return None;
    }
    let target = menu::Actionable::drawn(key, row.clone(), cx)?;
    // A failed registry refresh withholds plain Stop, but this is Suspend. The retained host can
    // still be suspended with consent. The activity read requires a fresh registry to skip asking.
    let suspend = SessionAvailability::of(key, row, collections, launcher_wait, cx)
        .get(SessionAction::Suspend);
    let help = HoverHelp::tooltip(suspend.reason().unwrap_or_else(|| env.ui.suspend_help()));
    let frame = window.use_keyed_state(
        SharedString::from(format!("{surface}-recovery-frame-{key}")),
        cx,
        |_, _| crate::prompt::ActionFrame::<menu::Actionable, Availability>::default(),
    );
    let captured = frame.update(cx, |frame, _| {
        frame.capture_with(target, suspend, menu::Actionable::same_presented, window)
    });
    Some(
        Button::new(
            format!("{surface}-recover-suspend-{key}"),
            SUSPEND,
            help,
            Role::Button,
        )
        .disabled(!suspend.is_available())
        .on_click(move |_, window, cx| {
            let Some(target) = captured.shown_before_press(cx) else {
                return;
            };
            if current_line(&target.key, cx)
                .is_none_or(|line| line.tone != (Tone::RecoverSuspend { host }))
            {
                return;
            }
            let mark = crate::focus::Mark::take(cx);
            environment::begin_shown(
                target,
                false,
                window.window_handle(),
                cx,
                move |asked, ui, window, cx| {
                    crate::prompt::ask_fallible(
                        environment::question(&asked, ui),
                        crate::layers::Subject::session(&asked.key, cx),
                        &mark,
                        environment::confirm_centered,
                        window,
                        cx,
                    )
                    .is_some()
                },
            );
        }),
    )
}

/// The caller sizes the message. Only the open pane has a single copy that can flex.
fn with_controls(line: Div, recovery: Option<impl IntoElement>, dismiss: Dismiss) -> Div {
    div()
        .flex()
        .items_center()
        .gap(CONTROL_GAP)
        .pr(px(8.))
        .child(line)
        .children(recovery)
        .child(dismiss)
}

/// A tab can learn its number after a close was refused. The strip owns both
/// that name and the notice that would follow the user to another session.
struct TabDismiss {
    label: String,
    /// Check that the strip is still live and shows the label captured above.
    current: Box<CurrentTab>,
    /// Retire the pending notice only if the store accepted the dismissal.
    dismissed: Box<dyn Fn(&mut App)>,
}

type CurrentTab = dyn Fn(&App, &str) -> bool;

/// The strip supplies the text because it owns the tab's current name. Keep the
/// controls in the same row even when a long refusal needs several lines.
pub(crate) fn tab_outcome(
    text: Div,
    key: OpKey,
    id: String,
    line: Failure,
    label: String,
    current: impl Fn(&App, &str) -> bool + 'static,
    dismissed: impl Fn(&mut App) + 'static,
) -> Div {
    with_controls(
        text.flex_1().min_w_0(),
        None::<Button>,
        Dismiss {
            key,
            id,
            place: HelpPlace::Ordinary,
            line,
            tab: Some(TabDismiss {
                label,
                current: Box::new(current),
                dismissed: Box::new(dismissed),
            }),
        },
    )
}

/// Each copy needs its own presentation history. Capture it at render time so the row
/// and recovery card can build their lines while borrowing the store.
#[derive(IntoElement)]
struct Dismiss {
    key: OpKey,
    id: String,
    place: HelpPlace,
    line: Failure,
    tab: Option<TabDismiss>,
}

impl Dismiss {
    /// Copies in different places act on the same slot, but a press on one
    /// must never count as having seen another.
    fn session(key: &str, surface: &str, place: HelpPlace, line: Failure) -> Self {
        Self {
            key: OpKey::session(key),
            id: format!("{surface}-dismiss-{key}"),
            place,
            line,
            tab: None,
        }
    }
}

impl RenderOnce for Dismiss {
    fn render(self, window: &mut gpui::Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let frame =
            window.use_keyed_state(SharedString::from(format!("{id}-frame")), cx, |_, _| {
                crate::prompt::ActionFrame::<Failure, _>::default()
            });
        let connection = session::current_ui_session(cx);
        let offer = (
            connection,
            self.key.clone(),
            self.tab.as_ref().map(|tab| tab.label.clone()),
        );
        let shown = frame.update(cx, |frame, _| {
            frame.capture_with(self.line, offer, Failure::same_line, window)
        });
        let tier = match self.place {
            HelpPlace::Ordinary => Tier::Ghost,
            HelpPlace::Row { selected } => Tier::RowMenu { on_fill: selected },
        };
        IconButton::new(
            id,
            Icon::Close,
            "Dismiss",
            self.place.place(HoverHelp::tooltip("Dismiss")),
            Role::Button,
        )
        .tier(tier)
        .compact()
        .keeps_focus_on_press()
        .first_click_only(true)
        .on_click(move |event, _, cx| {
            let Some(line) = shown.shown_before_press(cx) else {
                return;
            };
            if session::current_ui_session(cx) == connection
                && self
                    .tab
                    .as_ref()
                    .is_none_or(|tab| (tab.current)(cx, &tab.label))
                && let Some(operations) = session::current_operations(cx)
                && operations.update(cx, |operations, cx| {
                    operations.dismiss_session_line(&self.key, line, cx)
                })
            {
                if let Some(tab) = &self.tab {
                    (tab.dismissed)(cx);
                }
                if matches!(event, gpui::ClickEvent::Mouse(_)) {
                    crate::focus::absorb_remaining_clicks(cx);
                }
            }
        })
    }
}

/// `key`'s line inside its open menu, where the menu's own surface determines the ink.
pub(super) fn menu_line(key: &str, cx: &App) -> Option<Div> {
    let line = current_line(key, cx)?;
    Some(line_text(
        SharedString::from(format!("session-menu-outcome-{key}")),
        &line,
        outcome_ink(line.tone, false, theme::palette(cx)),
    ))
}

/// `key`'s outcome below the open session header or on its recovery card. Both use the same words and tone.
pub(crate) fn pane_line(
    key: &str,
    surface: &'static str,
    recovery: Option<Button>,
    cx: &App,
) -> Option<Div> {
    let line = current_line(key, cx)?;
    Some(pane_outcome(
        key,
        surface,
        format!("session-header-outcome-{key}").into(),
        line,
        recovery,
        cx,
    ))
}

/// A card can keep focus on a button above a long diagnostic after End or a
/// wheel scroll. Reveal it before a keyboard press can clear a refusal or
/// start work. Sidebar rows have their own list scroller and reveal handler.
pub(crate) fn reveal_card_action(
    event: &gpui::KeyDownEvent,
    window: &mut gpui::Window,
    cx: &mut App,
) {
    if crate::components::activates_a_button(event)
        && let Some(focused) = window.focused(cx)
        && crate::focus::fully_clipped(&focused, window, cx)
    {
        cx.stop_propagation();
        crate::focus::reveal_control(&focused, window, cx);
    }
}

/// The unavailable card owns Resume failures while it offers Resume. Give it the same
/// wording and emphasis as the header, with its own accessible node.
pub(crate) fn pane_outcome(
    key: &str,
    surface: &'static str,
    id: SharedString,
    line: Failure,
    recovery: Option<Button>,
    cx: &App,
) -> Div {
    let text = div()
        .py(px(4.))
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(outcome_ink(
            line.tone,
            false,
            theme::palette(cx),
        )))
        .child(sentence(id, &line));
    with_controls(
        text.flex_1().min_w_0(),
        recovery,
        Dismiss::session(key, surface, HelpPlace::Ordinary, line),
    )
    .pl(px(10.))
    .capture_key_down(reveal_card_action)
}

/// A notice is explanatory. A failure needs attention. On the selected row the fill's ink gives both enough contrast.
pub(crate) fn outcome_ink(tone: Tone, selected: bool, palette: &theme::Palette) -> theme::Token {
    if selected {
        palette.on_fill
    } else {
        match tone {
            Tone::Danger | Tone::UnprefixedDanger | Tone::RecoverSuspend { .. } => palette.danger,
            Tone::Notice { .. } | Tone::ReplyBound(_) => palette.fg_1,
        }
    }
}

/// `line` in `.action-error`'s look and `ink`, for the row and its menu alike: the operation's name as the app's words
/// and the host's words as their own element, so a direction override in them reorders nothing around them.
fn line_text(id: SharedString, line: &Failure, ink: theme::Token) -> Div {
    div()
        .pt(px(2.))
        .pb(px(8.))
        .px(px(14.))
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(ink))
        .child(sentence(id, line))
}

/// Isolate each host message separately. A session's cleanup notice can accompany the explanation of why
/// its environment stayed up, and a later bulk Stop can add a skip to that same line. A Replace whose permanent YOLO
/// answer changed the host's setting says that last ([`Failure::yolo_allowed_on`]), in the launcher's words for it.
fn sentence(id: SharedString, line: &Failure) -> HostSentence {
    // A later bulk skip gets its own explanation without bringing the dismissed
    // Replace wait back. The store still needs the wait to know when to unlock the editor.
    if line.dismissed_wait
        && let Some(reason) = &line.bulk_skip
    {
        return HostSentence::new(id).text(reason.clone());
    }
    // Ordinary diagnostics can include whole lines of output. A duplicate names
    // individual hosts, where a newline is part of a name and must stay visible.
    let mut sentence = match &line.duplicate_identity {
        Some(dup) => duplicate_identity_sentence(id, dup),
        None => HostSentence::new(id).host_lines(&line.message),
    };
    if line.tone == Tone::Danger
        && let Some(prefix) = prefix(line.work)
    {
        sentence = sentence.prepend_text(prefix);
    }
    if let Some(detail) = &line.detail {
        // A grouped Stop can include the provider's output. Restart's detail is a registration ID.
        sentence = sentence.text(" ");
        sentence = if line.work == Work::StopAndSuspend {
            sentence.host_lines(detail)
        } else {
            sentence.host(detail)
        };
    }
    if let Some(reason) = &line.bulk_skip {
        sentence = sentence.text(" · ").text(reason.clone());
    }
    if let Some(host) = &line.yolo_allowed_on {
        // The duplicate-ID explanation ends in a period. Another program's output might not.
        let ended = line.duplicate_identity.is_some()
            || line.message.raw().trim_end().ends_with(['.', '!', '?']);
        sentence = sentence
            .text(if ended { " " } else { ". " })
            .line(&Line::Sentence(host.clone()))
            .text(" will now start YOLO sessions without asking.");
    }
    sentence
}

// ---- Queued and running requests ------------------------------------------------------------------------------------

/// How a long wait's line names `work` ("Replacing on buildbox…"), and the noun its element ids carry; `None` for work
/// that shows no wait. Exhaustive, so a new kind of work decides.
fn waiting(work: Work) -> Option<(&'static str, &'static str)> {
    match work {
        Work::Replace => Some(("Replacing", "replace")),
        Work::Restart => Some(("Restarting", "restart")),
        Work::Rename
        | Work::Delete(_)
        | Work::Save
        | Work::DeleteRecipe
        | Work::Stop
        | Work::Seen { .. }
        | Work::Probe
        | Work::Setup
        | Work::TunnelOpen
        | Work::TunnelClose
        | Work::Launch
        | Work::RemoveHost
        | Work::ForgetHost
        | Work::SendFeedback
        | Work::Answer
        | Work::UpdateHost
        | Work::UninstallHost
        | Work::RetryHost
        | Work::AdoptHost
        | Work::TakeOverHost { .. }
        | Work::TrashDelete
        | Work::EnableLingering
        | Work::DismissHostWarning
        | Work::TabOpen
        | Work::TabClose
        | Work::Pin
        | Work::Mute
        | Work::MovePin
        | Work::SessionGroup
        | Work::Suspend
        | Work::Resume
        | Work::StopAndSuspend
        | Work::EnvironmentDelete
        | Work::ImportConfig => None,
    }
}

/// Show a queued bulk start immediately (R-E517W). Once its turn comes the request has its own
/// threshold and clock (R-N3XXK, R-4WWSV). A goal inspection on an individual Restart uses that clock too.
/// The caller supplies padding and ink. Each surface gives its copy a distinct id.
///
/// Give only one copy the status role. The selected row leaves that to the header or recovery card
/// ([`row_wait_line`]). Other rows have no such copy.
#[allow(
    clippy::too_many_arguments,
    reason = "one line's inputs: where it is drawn, what it waits on, and how it is drawn"
)]
pub(crate) fn wait_line(
    surface: &str,
    work: Work,
    announce: bool,
    key: &str,
    row: &SessionRow,
    step: u8,
    ink: Hsla,
    cx: &App,
) -> Option<Stateful<Div>> {
    let (verb, noun) = waiting(work)?;
    // The pane asks about both operations. Draw only the one this batch reserved.
    if session::current_operations(cx)?
        .read(cx)
        .queued(&OpKey::session(key))
        == Some(work)
    {
        let label = format!("Waiting to {noun}");
        let selector = format!("{surface}-{noun}-queued");
        return Some(
            div()
                .id(ElementId::Name(format!("{selector}-{key}").into()))
                .debug_selector(move || selector.clone())
                .when(announce, |line| {
                    line.role(Role::Status).aria_label(label.clone())
                })
                .text_size(metrics::TEXT_SM)
                .text_color(ink)
                .child(label),
        );
    }
    let seconds = waited_seconds(key, work, cx)?;
    let store = session::current_store(cx);
    let collections = store.as_ref().map(|store| store.read(cx).collections());
    // A session runs in its own sandbox or container. A container's label also says "on <host>" itself.
    let own = collections
        .is_some_and(|collections| environment::Environment::of(row, collections).is_some());
    let place = if own { "in" } else { "on" };
    let mut label = HostSentence::new(SharedString::from(format!(
        "{surface}-{noun}-progress-label-{key}"
    )))
    .text(format!("{verb} {place} "));
    label = match environment::host_name(row, collections) {
        Some(host) => label.host(&host),
        None => label.text("this host"),
    };
    let label = label.text("…");
    let name = label.accessible_name();
    let selector = format!("{surface}-{noun}-progress");
    Some(
        div()
            .id(ElementId::Name(
                format!("{surface}-{noun}-progress-{key}").into(),
            ))
            .debug_selector(move || selector.clone())
            .when(announce, |line| line.role(Role::Status).aria_label(name))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.))
            .min_w_0()
            .text_size(metrics::TEXT_SM)
            .text_color(ink)
            .child(spinner_icon(step, px(12.), ink))
            .child(div().flex_1().min_w_0().child(label))
            .child(div().flex_none().child(format!("{seconds} s"))),
    )
}

/// Draw [`wait_line`] below the row in its own ink. A session has one operation key, so a queued
/// start (R-E517W) and a slow request (R-N3XXK, R-4WWSV) share one slot.
///
/// The row shows a Restart's wait as it shows a Replace's, whichever surface sent it (the open session's header, its
/// interrupted card, or the launcher's Restart with, whose request runs as the same work on the same key), so a row
/// waiting on its host says so wherever the user looks.
pub(super) fn row_wait_line(
    key: &str,
    row: &SessionRow,
    step: u8,
    selected: bool,
    cx: &App,
) -> Option<Stateful<Div>> {
    // `wait_line` draws nothing for any other work, so whatever is in flight can go to it as it is.
    let work = in_flight(key, cx)?;
    let palette = theme::palette(cx);
    let ink = theme::color(if selected {
        palette.on_fill
    } else {
        palette.fg_0
    });
    // The open session's header announces the wait; its row's copy stays a plain line (see `wait_line`).
    let line = wait_line("session", work, !selected, key, row, step, ink, cx)?;
    Some(line.pt(px(2.)).pb(px(8.)).px(px(14.)))
}

// ---- What is kept ----------------------------------------------------------------------------------------------------

/// The wait clocks of one UI session, by session key, and the one-second clock that moves their lines on. Each clock
/// goes once the work it was started for is no longer in flight on its session.
///
/// An entity rather than plain state so that every view that reads it while drawing (the row, the header) redraws
/// when it changes, as views redraw for the operation store, with no observer of its own; the one-second clock's
/// notifications reach those views the same way.
///
/// It holds the one-second clock itself, though the foundation ownership doc says a view holds one: GPUI redraws
/// every window that read this entity when the clock notifies it. The notification also runs [`RowOutcomes::prune`],
/// which lets a settled request's clock go, something neither of the two views drawing these lines could do alone.
pub(crate) struct RowOutcomes {
    clocks: HashMap<String, Clock>,
    /// The ticker's one-second clock, held exactly while some clock's line shows (its threshold passed and its work
    /// still in flight), so the app is woken once a second only while some line has a count to move on.
    second: Option<ticker::Clock>,
    /// Prunes the clocks on every notification of this entity, the one-second clock's included: nothing else calls
    /// back here once a line shows, so this is where a settled request's clock goes.
    _prune: Subscription,
}

/// One request's clock: the work it waits on (a Restart or a Replace), when it was sent by the ticker's wall clock,
/// and the deadline that shows its line two seconds later, which is `None` once it has fired. Dropping the clock drops
/// the deadline.
struct Clock {
    work: Work,
    sent: SystemTime,
    threshold: Option<ticker::Deadline>,
}

impl Clock {
    /// Whether the line shows: its threshold has passed.
    fn shows(&self) -> bool {
        self.threshold.is_none()
    }
}

/// Where the [`RowOutcomes`] is kept: a global because the list and the header read the same one. It is not keyed on
/// the UI session (see the module docs, "One UI session").
#[derive(Default)]
struct Kept(Option<Entity<RowOutcomes>>);

impl Global for Kept {}

/// The [`RowOutcomes`], if one was made.
fn current(cx: &App) -> Option<Entity<RowOutcomes>> {
    cx.try_global::<Kept>()?.0.clone()
}

/// The [`RowOutcomes`], made when there is none.
fn current_or_new(cx: &mut App) -> Entity<RowOutcomes> {
    if let Some(outcomes) = current(cx) {
        return outcomes;
    }
    let outcomes = cx.new(|cx| RowOutcomes {
        clocks: HashMap::new(),
        second: None,
        _prune: cx.observe_self(RowOutcomes::prune),
    });
    cx.set_global(Kept(Some(outcomes.clone())));
    outcomes
}

impl RowOutcomes {
    /// `key`'s threshold passed: its line shows from now, and the one-second clock moves it on. A clock whose work has
    /// settled meanwhile goes instead, with no second clock taken for it.
    fn threshold_passed(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(clock) = self.clocks.get_mut(key) {
            clock.threshold = None;
        }
        // The notification runs the prune (`_prune`), which drops a settled clock or takes the one-second clock.
        cx.notify();
    }

    /// Drop every clock whose work is no longer in flight on its session (settled, or gone with a reset's store), and
    /// hold the one-second clock exactly while a remaining line shows. Changes nothing a view draws, since a line is
    /// drawn only while its work is in flight, so it notifies nobody.
    fn prune(&mut self, cx: &mut Context<Self>) {
        self.clocks
            .retain(|key, clock| in_flight(key, cx) == Some(clock.work));
        self.hold_second(cx);
    }

    /// Take the one-second clock while some clock's line shows, and let go of it once none does.
    fn hold_second(&mut self, cx: &mut Context<Self>) {
        let counting = self.clocks.values().any(Clock::shows);
        if counting != self.second.is_some() {
            self.second = counting.then(|| ticker::every_second(cx));
        }
    }
}

/// Drop `key`'s clock, if it has one. A bulk Restart/Replace holds a queued row as its Restart or Replace before that
/// request goes out (`super::bulk`), and the hold reads as that work in flight: a clock an earlier request of the same
/// work left behind, settled but not pruned yet (the prune runs on the one-second tick), would then show a wait counted
/// from that earlier request. The row's own request starts a fresh clock when it is sent ([`start_clock`]).
pub(super) fn forget_clock(key: &str, cx: &mut App) {
    let Some(outcomes) = current(cx) else {
        return;
    };
    outcomes.update(cx, |outcomes, cx| {
        if outcomes.clocks.remove(key).is_some() {
            outcomes.hold_second(cx);
            cx.notify();
        }
    });
}

/// Start `key`'s clock for `work` (a Restart or a Replace), at the moment its request was sent: it shows two seconds
/// from now. A clock already running for the key (an earlier request whose settle has not been heard yet) starts over.
pub(crate) fn start_clock(key: &str, work: Work, cx: &mut App) {
    let outcomes = current_or_new(cx);
    let weak = outcomes.downgrade();
    let shown = key.to_owned();
    let threshold = ticker::after(PROGRESS_SHOWS_AFTER, cx, move |cx| {
        // Gone with its UI session; then there is nothing to show.
        let _ = weak.update(cx, |outcomes, cx| outcomes.threshold_passed(&shown, cx));
    });
    let sent = ticker::wall_now(cx);
    outcomes.update(cx, |outcomes, cx| {
        outcomes.clocks.insert(
            key.to_owned(),
            Clock {
                work,
                sent,
                threshold: Some(threshold),
            },
        );
        cx.notify();
    });
}

/// The whole seconds `key`'s `work` has waited, once it has waited two; `None` before that, once it has settled, and for
/// any other work. Read from the wall clock, and never less than the two seconds the line waits for, so a wall clock
/// that a slewing or a reset puts behind the deadline's timer never shows "1 s" or "0 s".
pub(crate) fn waited_seconds(key: &str, work: Work, cx: &App) -> Option<u64> {
    if in_flight(key, cx) != Some(work) {
        return None;
    }
    let outcomes = current(cx)?;
    let clock = outcomes.read(cx).clocks.get(key)?;
    if clock.work != work || !clock.shows() {
        return None;
    }
    let waited = ticker::wall_now(cx)
        .duration_since(clock.sent)
        .unwrap_or_default();
    Some(waited.max(PROGRESS_SHOWS_AFTER).as_secs())
}

/// Whether `key` has work going on whose words turn a spinner wherever they show, in the open session's header and on
/// the session's row alike: a Stop in flight, a Restart or Replace that has waited long enough to say so, or a change
/// to the session's environment. One function for both places, since a kind of work that only one of them counted would
/// stand beside a frozen spinner in the other. A Delete is not among them: each caller asks about it separately
/// ([`super::delete::in_flight`]).
pub(crate) fn spins(key: &str, cx: &App) -> bool {
    super::stop::in_flight(key, cx)
        || waited_seconds(key, Work::Restart, cx).is_some()
        || waited_seconds(key, Work::Replace, cx).is_some()
        || environment::pending_of(key, cx).is_some()
}

/// Whether the kept clocks hold the ticker's one-second clock, and how many request clocks they keep: what the tests
/// read to show that a settled request lets go of the one-second clock. `None` before any clock was started.
#[cfg(test)]
pub(crate) fn kept(cx: &App) -> Option<(bool, usize)> {
    current(cx).map(|outcomes| {
        let outcomes = outcomes.read(cx);
        (outcomes.second.is_some(), outcomes.clocks.len())
    })
}

/// The work sent or held on `key` in the current UI session's operation store.
/// Each action interprets only the kinds of work it presents or refuses.
pub(super) fn in_flight(key: &str, cx: &App) -> Option<Work> {
    session::current_operations(cx)?
        .read(cx)
        .in_flight(&OpKey::session(key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host_text::{HostText, tests::painted_words};

    /// A rejected preliminary read can leave the reason on the session. Both the spoken
    /// and drawn line must name the action and show the compared ID exactly once.
    #[gpui::test]
    fn restart_keeps_duplicate_names_and_identity_separate(cx: &mut gpui::TestAppContext) {
        use crate::host_text::tests::paints_isolated;
        use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface};

        let (_helm, handle, _events) = farhelm_helm_client::fake::FakeHelm::new();
        let operations = cx.new(|_| crate::operations::Operations::new(handle));
        let key = OpKey::session("a");
        let duplicate = DuplicateIdentityRefusal {
            identity: "prod 1".into(),
            holder_name: Some("ב\nב".into()),
            surface: DuplicateIdentitySurface::HostAction {
                host_name: "א".into(),
            },
        };
        operations.update(cx, |ops, cx| {
            ops.note_duplicate(
                &key,
                Work::Restart,
                HostText::from_host("fallback"),
                Some(duplicate),
                cx,
            );
            let line = sentence("outcome".into(), ops.failure(&key).unwrap());
            let spoken = line.accessible_name();
            let painted = line.drawn_text();
            assert!(spoken.starts_with("Restart: "));
            assert_eq!(painted_words(&painted), spoken.as_ref());
            for value in ["א", "prod<U+0020>1", "ב<U+000A>ב"] {
                assert!(paints_isolated(&painted, value), "{painted:?}");
            }
        });
    }

    /// A provider can report the error directly or in the detail of a grouped Stop and
    /// suspend. Restart uses that same field for an ID, where a second line could fake app text.
    #[gpui::test]
    fn session_outcomes_keep_output_lines_but_escape_a_registration_id(
        cx: &mut gpui::TestAppContext,
    ) {
        let (_helm, handle, _events) = farhelm_helm_client::fake::FakeHelm::new();
        let operations = cx.new(|_| crate::operations::Operations::new(handle));
        let key = OpKey::session("a");
        let reason = HostText::from_host("pause failed\npermission denied");
        let check = |operations: &crate::operations::Operations, expected: &str| {
            let line = sentence("outcome".into(), operations.failure(&key).unwrap());
            assert_eq!(line.accessible_name().as_ref(), expected);
            assert_eq!(painted_words(&line.drawn_text()), expected);
        };
        operations.update(cx, |ops, cx| {
            ops.note(&key, Work::Suspend, reason.clone(), cx);
            check(ops, "Suspend: pause failed\npermission denied");
            ops.grouped_stop_line(
                &key,
                HostText::from_host("Stopped."),
                Some(reason),
                Tone::RecoverSuspend { host: 2 },
                cx,
            );
            check(ops, "Stopped. pause failed\npermission denied");
            ops.note_missing_registration(&key, "Missing", HostText::from_host("agent\nid"), cx);
            check(ops, "Restart: Missing agent<U+000A>id");
        });
    }

    /// A refusal on the selected row was once drawn red on the accent fill, near unreadable; the old sheet switched it
    /// to the fill's ink (`.session-row.selected .action-error`). Specified, in both palettes: the fill's ink when
    /// selected, `--danger` otherwise.
    #[test]
    fn a_refusal_on_the_selected_row_takes_the_fills_ink() {
        for palette in [&theme::DARK, &theme::LIGHT] {
            assert_eq!(outcome_ink(Tone::Danger, true, palette), palette.on_fill);
            assert_eq!(outcome_ink(Tone::Danger, false, palette), palette.danger);
        }
    }

    /// The helm deadline leaves the result unknown, so its explanation uses neutral ink. Selected rows retain
    /// their fill's contrast in either palette.
    #[test]
    fn a_notice_uses_neutral_ink_off_the_selection_fill() {
        for palette in [&theme::DARK, &theme::LIGHT] {
            for tone in [
                Tone::Notice { host: 2 },
                Tone::ReplyBound(ReplyBound {
                    request: 1,
                    action: LateAction::Restart,
                    seen: Some(0),
                    newest_notice: 0,
                }),
            ] {
                assert_eq!(outcome_ink(tone, true, palette), palette.on_fill);
                assert_eq!(outcome_ink(tone, false, palette), palette.fg_1);
            }
        }
    }

    /// A refusal names the pressed action even when several share a route. A Rename refusal
    /// that reaches the row has no editor left to tell the user which action failed.
    #[test]
    fn a_refusal_names_the_pressed_action() {
        assert_eq!(prefix(Work::Stop), Some("Stop: "));
        assert_eq!(prefix(Work::Replace), Some("Replace: "));
        assert_eq!(prefix(Work::Seen { read: false }), Some("Mark unread: "));
        assert_eq!(prefix(Work::Suspend), Some("Suspend: "));
        assert_eq!(prefix(Work::Restart), Some("Restart: "));
        assert_eq!(prefix(Work::Rename), Some("Rename: "));
        assert_eq!(prefix(Work::Pin), Some("Pin: "));
        assert_eq!(prefix(Work::MovePin), Some("Move pin: "));
        for work in [
            Work::Save,
            Work::DeleteRecipe,
            Work::Delete(farhelm_proto::DeleteGuard::Unconditional),
        ] {
            assert_eq!(prefix(work), None, "{work:?}");
        }
    }
}
