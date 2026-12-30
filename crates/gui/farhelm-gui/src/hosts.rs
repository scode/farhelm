//! Host management: the Hosts panel the sidebar shows in place of its session list while its Hosts control is pressed,
//! and the per-host rules behind it.
//!
//! `CONTRACT/hosts-ui.md` (the Hosts control, host rows, the update button and Too new) and
//! `CONTRACT/hosts-provisioning.md`, ported from
//! the old app's `hosts.rs` (`HostsPanel`, `HostRow`, the phase vocabulary) and `provisioning.rs`
//! (`ProvisioningMenuState::offered`) and the stylesheet's `.hosts-heading` and `.host-row` rules at reference commit
//! `24bc0580`.
//!
//! ## Entry points
//!
//! [`HostsPanel`] is the view. The sidebar makes one with `cx.new(HostsPanel::new)` and keeps it for the window's life,
//! drawing it as a child in place of the session list's column while Hosts is pressed and not drawing it otherwise.
//! Keeping the one instance across the swap is what keeps the Details choice (R-Q4HRN: opening or closing Hosts "keeps
//! ... details choice"); nothing in the panel needs to run while it is hidden, since everything it shows is
//! read from the store when it draws. It fills the box it is given and scrolls its rows inside it, so the box needs a
//! definite height.
//!
//! [`open_menu`] opens a host's actions menu at an anchor ([`menu`]): the panel's row toggle calls it, and so does the
//! host rail's avatar on a secondary click or Shift+F10. [`open_settings`] opens a host's settings dialog
//! ([`settings`]), which the menu's Settings calls.
//!
//! The Add host dialog is [`add::open`], which the host rail's Add host and the heading's add button (`+`) call, each
//! naming itself as where closing the dialog returns focus. A new host without Farhelm goes on to the setup
//! confirmation and the setup's submission ([`setup`]); a setup the helm refused after the user moved on from it shows
//! at the top of the panel, since it has no row. Add host, a setup's submission, a row's Re-run, Remove, Update, Update
//! all, Uninstall, Retry and Adopt refuse to start while a session launch is in flight ([`launch_in_flight`]), as the
//! old app refused a host change during a launch.
//!
//! SSH setup, update and uninstall can wait for sign-in before their first remote command. A registered host's
//! question appears beside its attention row. A question for a draft stays within Add host.
//!
//! The menu's Remove asks the removal confirmation, or with "Remove hosts without asking" on goes ahead at once
//! ([`remove`]). A removal asked through the confirmation reports a refusal inside it, which stays up through the
//! request, and so does one that was not started at all (the host busy, a session launch in flight). A removal the helm
//! says carries on closes the question. A machine's row shows the deletion. An SSH host's row follows that attempt
//! through to its outcome, including a confirmed Forget. A timely refusal without a question shows in
//! the host refusal dialog ([`refusal`]), or under its row once the user has moved on, and a Remove not started at the
//! top of the panel. While Hosts is closed, a window notice leads to each message that only Hosts shows (R-1AZV3).
//!
//! The menu's Uninstall removes Farhelm from an SSH host ([`uninstall`]): it asks the helm for a plan, shows it for
//! confirmation, and shows the run in the host's row like a setup's. Once the run has forgotten the host, a one-line
//! removal notice at the top of the panel says where the host's data stays.
//!
//! Take over asks before it transfers ownership and replaces or removes delivered credentials.
//! The menu's Retry tries a host's connection again now, and its Adopt accepts the identity a mismatched host reports
//! ([`remedies`]); the duplicate entry's remedy ends in Retry, and fixing the destination instead is the host settings
//! dialog's.
//!
//! A remote host's Update ([`update`]) is sent the same way from the menu's Update and its rerun of a failed one, from
//! a row's inline `↑ Update` and, for every host whose Update is available, from the heading's Update all. A refused
//! Update plan opens the host refusal dialog ([`refusal`]) if the user has not moved on since the press. The attention
//! list's Update rows call [`update::start`] and [`update::start_all`] too.
//!
//! What the host rail and the attention list show about each host is [`status`], which draws nothing: the sidebar
//! reads [`status::host_status`] (the update badge, work going on and host warnings) and
//! [`status::auto_updates_on`] and [`status::auto_update_failed`], redraws on [`status::observe_changes`], and calls
//! [`update::start`] for one host's Update, [`update::start_all`] for Update all over the hosts it shows,
//! [`status::always_update`] and [`status::retry_auto_update`]. Opening Hosts acknowledges failures, so the sidebar calls
//! [`HostsPanel::shown`] wherever it shows the panel, as it calls [`HostsPanel::hidden`] wherever it hides it. The
//! attention list's Details shows the panel and then asks it to bring that host's row into view with its menu toggle
//! focused and its details open ([`HostsPanel::reveal_row`]). A completed run's warning stays on the host across visits to Hosts.
//!
//! [`progress_card`] makes the progress card of a host's running setup, Update or uninstall ([`progress::card`]): the
//! hover card R-CM77P and R-S21X7 give the Hosts row's inline status and the attention list's working rows alike. Both
//! offer it as lazy card help beside the sidebar: the row's running status ([`progress::status_mark`]) and the
//! attention list's working rows.
//!
//! How a host is named and marked, here and in every other area that shows a host, is [`identity`].
//!
//! ## What it shows
//!
//! A heading band with the host count ("Hosts 3", read out as "3 hosts"), the Details switch, Update all (unavailable
//! while no host's Update is) and the add button, then one row per host in the registry's order, session-owned hosts
//! included (R-JHRV0: they "take part in host management"). A row is the host's identity mark, its name (the
//! alias, a recipe and suffix for a session-owned environment, or the registry name with the local spelling,
//! as [`identity::row_name`] describes), a suspended or stopped sandbox's or container's inline Resume
//! ([`lifecycle`]), its phase dot and words ([`identity::phase`]) with the inline `↑ Update` after them for a host on
//! an older build whose Update is available, and the ⋯ toggle that opens its actions menu. Under it, while the row is
//! open, the details: the destination behind an alias, what the helm knows about the phase (for a connected host its
//! version, identity and session count) and the remedy where waiting will not help. The last refusal of work on the
//! host shows under the row whether it is open or not.
//!
//! A row is open while the Details switch is on, or while the row opens itself ([`disclosed`]): a setup is running on
//! it that the user has not folded, its last provisioning run failed, the last work on it was refused, or it is the
//! helm's own machine with no supervisor running. The switch is the user's alone: nothing else turns it on, and it is
//! not saved anywhere (R-VQBJT: "an unpersisted details switch"). The old app turned the switch on for a failed local
//! setup; the port opens that row instead. An attention press opens one row's details without unfolding a run.
//! That disclosure is independent of the run's fold and the Details switch.
//!
//! A host with a setup, an Update or an uninstall running, or its requests out, shows the run's inline status on a line
//! of its own under its name in place of the phase words and the inline Update, and an open row shows the run's steps
//! under its details ([`progress`], which also keeps the one fact the UI holds about a host's run: when it first saw the
//! run, and whether the user folded it). A running setup or uninstall opens its row; a running Update leaves it
//! folded, and its failure opens it like any failure. A Suspend's or Resume's request, and the provider's change after
//! it, also put the status on a line of its own, "Suspending…" or "Resuming…" with how long ago Farhelm asked, while an
//! inline Resume stays on the name's line. A suspension first seen at the provider has no request time.
//!
//! While any row shows a run's elapsed time (a setup, an Update or an uninstall) or how long ago Farhelm asked a
//! provider to suspend or resume a machine ([`phase::asked_ago`]), the panel holds the ticker's shared one-second clock
//! ([`ticker::every_second`]), which redraws it once a second in an inactive window and under reduced motion too, so
//! the count moves on with nothing pushed; while its window is active and a row shows a run in progress or a machine
//! changing, it also holds the shared pulse, which is the changing row's spinner (R-6HA0W). It lets go of
//! both the moment the sidebar hides it ([`HostsPanel::hidden`]) and when a reset replaces the UI session, so a panel
//! nobody sees keeps no ticker loop awake.
//!
//! A host list never read says "Loading hosts…"; a failed first read says so in red; a failed refresh keeps the rows it
//! had and says above them that they are the last state read. The panel never invents a host.
//!
//! The helm's own machine with no supervisor running reads "Farhelm not running" and opens its own row. Reopening
//! the app starts that supervisor (R-8E43S), so the row gives that instruction first. The socket error stays under
//! Last connection error when disclosed, ahead of the plain evidence line (R-PJQMQ).
//! It offers no install ([`offers`]). The old app also probed the machine for the helm's
//! `farhelm helm setup` handoff; the migration's settings-and-hosts area decided on 2026-11-14 that the row shows the
//! remedy instead, and no probe is planned.

pub mod add;
pub(crate) mod forget;
pub(crate) mod identity;
mod lifecycle;
mod menu;
pub(crate) mod offers;
pub(crate) mod progress;
pub(crate) mod refusal;
pub(crate) mod remedies;
pub(crate) mod remove;
mod settings;
pub(crate) mod setup;
pub(crate) mod setup_sign_in;
pub mod status;
pub(crate) mod uninstall;
pub(crate) mod update;

pub use menu::open_menu;
pub use progress::card::{ProgressCard, progress_card};
pub use settings::open_settings;
pub(crate) use settings::{busy as settings_busy, settings_button};
pub(crate) use status::dismiss_notice;
// The launcher's YOLO question sends exactly what the host settings' "Start YOLO sessions without asking" switch
// sends.
pub(crate) use settings::start_yolo_without_asking_command;

#[cfg(test)]
pub(crate) use lifecycle::show_suspend_question_for_golden;
#[cfg(test)]
pub(crate) use settings::{
    enable_tailscale_for_golden, show_credentials_for_golden, show_tunnels_for_golden,
};

#[cfg(test)]
mod environment_tests;
#[cfg(test)]
mod notice_tests;
#[cfg(test)]
pub(crate) mod tests;

use std::collections::HashMap;

use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::provisioning::{DismissHostWarning, ProvisioningView};
use farhelm_proto::ui_channel::{Availability, Collection, HostStateView, HostView, RetryProbe};
use gpui::{
    AnyElement, App, Context, Div, EntityId, FocusHandle, FontWeight, Global, InteractiveElement,
    IntoElement, ParentElement, Render, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Subscription, WeakEntity, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::assets::Icon;
use crate::components::{
    Button, Checkbox, HoverHelp, IconButton, MenuStart, StatusMark, Tier, copy_button,
    pulse_opacity,
};
use crate::environment_ui::ProviderUi;
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::layers::{self, Anchor, LayerId};
use crate::local_time::{self, Zone};
use crate::notices::{self, Notice};
use crate::operations::{Command, Failure, NotStarted, OpKey, Outcome, Work};
use crate::prompt::ActionFrame;
use crate::render_count;
use crate::session::{self, PerSession};
use crate::session_list::menu::{LAUNCH_PENDING, waiting_for_launch};
use crate::theme::{self, Palette, Token, metrics};
use crate::ticker;
use identity::host_mark;
use identity::phase::{self, Kind, Tone};
use offers::{HostKind, Locality};

/// `.hosts-heading`'s padding (vertical then horizontal) and the gap between its parts.
const HEADING_PAD: (f32, f32) = (4., 10.);
const HEADING_GAP: f32 = 8.;

/// `.hosts-heading .add-host-button`: the add button's side, which with the padding sets the heading's 32-pixel height.
const ADD_SIZE: f32 = 24.;

/// What a host action from this module refuses with while a session launch is in flight ([`launch_in_flight`]), after
/// the name of the action that was not started ("Add host: ", or "Set up <host>: ", "Re-run <host>: ",
/// "Remove <host>: ", "Update <host>: ", "Update all: ", "Uninstall <host>: ", "Retry <host>: ", "Adopt <host>: " on
/// the Hosts panel's line, "Destination: " in the host settings): the old app's form for an action refused while
/// another runs ("<action>: not started, another operation is in progress; try again", `list/lifecycle.rs` at the
/// reference commit), naming the launch.
pub(crate) const LAUNCH_IN_FLIGHT: &str =
    "can't start while a session is launching. Try again once it finishes.";

/// Why a control waits while its host has other work in flight: Sign in ([`crate::sign_in`]), and the greyed **Open
/// Host settings** ([`settings_button`]), which waits for a run that is going on as well.
pub(crate) const HOST_WORK_PENDING: &str = "Wait for the current work on this host to finish";

/// `.hosts-heading-actions`'s gap between Update all and the add button.
const ACTIONS_GAP: f32 = 4.;

/// `.hosts-heading .host-count`'s `gap: 1ch`: the width of a digit at the label's 13 pixels.
const COUNT_GAP: f32 = 7.;

/// `.host-row-main`: its height (a 32-pixel content box inside 4 pixels of padding above and below), its left padding,
/// and the gap between its parts.
const ROW_HEIGHT: f32 = 40.;
const ROW_PAD: (f32, f32) = (4., 12.);
const ROW_GAP: f32 = 6.;

/// `.host-kind-icon` in a row: the identity mark's size.
const MARK: f32 = 12.;

/// `.host-name`'s `min-width: 4em`, at its 13 pixels: the floor a long name gives way to before the phase words do.
const NAME_FLOOR: f32 = 52.;

/// `.host-status`'s gap between the dot and the words.
const STATUS_GAP: f32 = 5.;

/// The gap between a row's name and the inline progress on the line under it (`.host-row-main`'s `row-gap` while it
/// shows progress).
const PROGRESS_GAP: f32 = 2.;

/// `.host-detail` and its siblings: their side padding, the pixel above each line, and their line height (the old
/// `normal` line height of 12-pixel Inter, as the reference screens measure it).
const DETAIL_PAD_X: f32 = 12.;
const DETAIL_PAD_TOP: f32 = 1.;
const DETAIL_LINE: f32 = 15.;

/// The space under an open row's last line, before its border, as the reference screens show it (the old stylesheet
/// has no rule for it: it fell out of the old page's line boxes).
const DETAILS_PAD_BOTTOM: f32 = 6.;

/// `.host-error`'s padding above.
const ERROR_PAD_TOP: f32 = 2.;

/// The Hosts panel. See the module docs.
pub struct HostsPanel {
    /// The Details switch: whether every row is open. Starts off and is never saved.
    details: bool,
    /// The host whose menu a row toggle last opened, and the menu's layer: what draws that toggle pressed and makes a
    /// second press close the menu. Checked with the layer manager whenever it is read, so a menu closed some other
    /// way (Escape, a press outside, a chosen command) needs no bookkeeping here.
    menu: Option<(i64, LayerId)>,
    /// Each drawn row's toggle, by host id, as last drawn: its anchor and its focus handle, which a press of the toggle
    /// opens the menu at ([`HostsPanel::toggle_menu`]). A row not drawn last frame has none.
    toggles: HashMap<i64, (Anchor, FocusHandle)>,
    /// A host whose row the next frames are to bring into view with its toggle focused, and the mark of the press that
    /// asked ([`HostsPanel::reveal`]).
    reveal: Option<(i64, Mark)>,
    /// The rows' scroll state, kept across frames: the row list is a focus coordinator scroll region, which is how a
    /// focus move onto a toggle below the fold (Tab, or [`HostsPanel::reveal`]'s) scrolls it into view. Kept on the
    /// panel, which lives as long as the window, so the list keeps its scroll position when Hosts closes and opens
    /// again, as the old panel did: it stayed mounted, only hidden, while Sessions showed.
    scroll: ScrollHandle,
    /// The heading's add button's focus handle, kept for the panel's life so the Add host dialog it opens can return
    /// focus to it by name when it closes.
    add_focus: FocusHandle,
    /// Redraws the panel when its top line changes (a setup refused after the user moved on, a refused "don't ask
    /// again"): that line lives in a global of the setup module, which notifies no view by itself.
    _lines: Subscription,
    /// The same for the removal module's lines (a Remove that was not started, a refused "don't ask again").
    _removal_lines: Subscription,
    /// The same for the uninstall module's removal notice, which shows at the top of the panel.
    _uninstall_notice: Subscription,
    /// A wake or accepted environment create can finish without another operation reply.
    _launch_slot: Subscription,
    /// The panel's ticker and failure disclosure ([`Runs`]) both end with the current UI session.
    runs: PerSession<Runs>,
    /// Keeps what the UI keeps about each host's run ([`progress::follow_current`]) up to date with every change of the
    /// current store, whether or not the panel is drawn, so a run's clock starts when it is first pushed even while
    /// Hosts is closed, and starts it over on every change of UI session, a reset's included.
    _following: session::ObservingCurrent,
}

/// What the panel holds for one UI session, mostly the ticker, dropped with that session: a reset lets go of the pulse
/// and the one-second clock, which the next draw takes again if it needs them. What the UI keeps about each run (its
/// first sight and fold, [`progress::Seen`]) is not here but in `progress`'s app global, since the attention list's
/// progress card counts the same elapsed time.
#[derive(Default)]
struct Runs {
    /// Only the choice lives here. Retries can change the evidence under
    /// it without asking for another scroll or focus move.
    failure_target: Option<Disclosure>,
    /// The shared pulse's ticks, held exactly while the panel is drawn in an active window and a row shows a run in
    /// progress (a setup or an Update, pending or running).
    pulse: Option<ticker::Pulsing>,
    /// The ticker's one-second clock, held exactly while the panel is drawn and a row shows a run's elapsed time
    /// (`progress`'s module docs say why it is this clock and not the pulse). It redraws the panel once a second,
    /// whatever the window's activity and the reduced-motion setting.
    clock: Option<ticker::Clock>,
    /// Rechecks launch refusals and notices when the operation store changes. It owns both launch reservations
    /// and failures under host rows. [`session::observe_current`] follows the pushed store only. Made with the
    /// panel's first look at the session and dropped with it, so a retired store is never observed.
    operations: Option<Subscription>,
}

impl HostsPanel {
    /// A panel with Details off. It reads everything else from the store while it draws, so it can be made before the
    /// connection or the first snapshot and needs nothing from them.
    pub fn new(cx: &mut Context<Self>) -> Self {
        HostsPanel {
            details: false,
            menu: None,
            toggles: HashMap::new(),
            reveal: None,
            scroll: ScrollHandle::new(),
            add_focus: cx.focus_handle().tab_stop(true),
            _lines: setup::observe_panel_lines(cx),
            runs: PerSession::default(),
            _following: session::observe_current(cx, |panel: &mut Self, cx| panel.follow_runs(cx)),
            _removal_lines: remove::observe_panel_lines(cx),
            _uninstall_notice: uninstall::observe_notices(cx),
            _launch_slot: crate::launcher::launch::observe_slot(cx, |_, cx| {
                status::settle_launch_refusals(cx)
            }),
        }
    }

    /// Record what the current store's host progress says about each host's run ([`progress::follow_current`]), now.
    /// Reaching the panel's ticker hold through [`PerSession::current`] here, on every change of the connection, is
    /// also what drops the pulse and the clock as soon as a reset replaces the UI session, whether or not the panel is
    /// drawn. The rail's state ([`status::follow`]), the uninstall's removal notice ([`uninstall::follow`]) and the
    /// window notices that lead to Hosts or its settings ([`status::settle_notices`], [`settle_question_notices`])
    /// follow the same changes from here, also while Hosts is closed. A launch can finish in either store
    /// or in the launcher's slot, so all three recheck pending refusal lines.
    fn follow_runs(&mut self, cx: &mut Context<Self>) {
        status::follow(cx);
        uninstall::follow(cx);
        status::settle_launch_refusals(cx);
        status::settle_notices(cx);
        settle_question_notices(cx);
        let runs = self.runs.current(cx);
        if runs.operations.is_none()
            && let Some(operations) = session::current_operations(cx)
        {
            runs.operations = Some(cx.observe(&operations, |_, _, cx| {
                status::settle_launch_refusals(cx);
                status::settle_notices(cx);
            }));
        }
        // A successful list can clear a loss between draws. Retire the choice on the push
        // so a later failure can't reopen it, even if the words are the same.
        runs.failure_target = runs.failure_target.and_then(|mut target| {
            let store = session::current_store(cx)?;
            let host = store
                .read(cx)
                .collections()
                .get::<HostView>(&HostView::key(target.id))?;
            target.failure = target.failure.and_then(|choice| choice.follow(host));
            target.warning &= status::persisted_warning(host).is_some();
            (target.details || target.failure.is_some() || target.warning).then_some(target)
        });
        progress::follow_current(cx);
    }

    /// Returning to Sessions ends this visit's disclosure and any outstanding focus move. Drop the pulse and
    /// the one-second clock too. Only a drawn panel needs them, and the panel cannot tell it is hidden, so without
    /// this a pulse taken while Hosts showed would keep the ticker's loop waking ten times a second for a panel nobody
    /// sees (the ticker's rule: no view holds a pulse while it draws no pulsing mark), and the clock would keep its own
    /// loop waking every second. The sidebar calls it where it hides the panel; a reset needs no call
    /// ([`HostsPanel::follow_runs`]). The next draw takes what it needs again.
    ///
    /// It also tells the rail's state that Hosts no longer shows, so a failed or uncertain setup, Update or uninstall
    /// marks the host's avatar again ([`status`]). That state keeps its own copy of whether Hosts shows. Every path
    /// that hides the panel must call this, and every path that shows it must call [`HostsPanel::shown`]. Missing
    /// a call can leave warnings raised while Hosts shows or suppress them after it closes.
    pub fn hidden(&mut self, cx: &mut App) {
        self.reveal = None;
        let runs = self.runs.current(cx);
        runs.failure_target = None;
        runs.pulse = None;
        runs.clock = None;
        status::closed(cx);
    }

    /// Opening Hosts acknowledges failed and uncertain runs. Persisted warnings stay until explicitly dismissed,
    /// fixed or cleared by Adopt (R-6V03Q). The sidebar calls this wherever it shows the panel, the attention list's
    /// Details included, as it calls [`HostsPanel::hidden`] wherever it hides it; a reset needs no call, since what the
    /// rail's state keeps belongs to one UI session and the sidebar shows Sessions after a reset. Every path that shows
    /// the panel must call it, a test's or a golden scene's included, since the rail's state keeps its own copy of
    /// whether Hosts shows.
    pub fn shown(&mut self, cx: &mut App) {
        status::opened(cx);
    }

    /// Bring `host`'s row into view with its menu toggle focused, for the press that took `mark`.
    /// The warning indicator has its own narrower target. Attention uses [`Self::reveal_row`] for full details.
    ///
    /// The panel draws only once shown, and a toggle's focus handle is element state, so the move waits for the frames
    /// that draw the row: the first frame that draws its toggle after this call records where it is, and the frame after
    /// it moves focus there through the focus coordinator ([`focus::focus_control`] with `mark`), which scrolls the row
    /// list as far as the toggle needs. So a user who pressed or typed anything since `mark` keeps where they are. A
    /// frame that draws no row for `host` (it left the registry) drops the reveal for good, so a later host under the
    /// same id is never revealed for it. `_window` is unused: the move happens while the panel draws.
    pub fn reveal(&mut self, host: i64, mark: &Mark, _window: &mut Window, cx: &mut Context<Self>) {
        self.reveal_row(host, mark, false, cx);
    }

    /// The attention list promises the whole row, even when there's no failure.
    pub(crate) fn reveal_row(
        &mut self,
        host: i64,
        mark: &Mark,
        details: bool,
        cx: &mut Context<Self>,
    ) {
        self.reveal_target(host, mark, failure_target(host, details, cx), cx);
    }

    /// Focus and scrolling are the same for every route. Only the
    /// initiating control knows which diagnostics it promised to open.
    fn reveal_target(
        &mut self,
        host: i64,
        mark: &Mark,
        target: Option<Disclosure>,
        cx: &mut Context<Self>,
    ) {
        self.runs.current(cx).failure_target = target;
        self.reveal = Some((host, *mark));
        cx.notify();
    }

    /// The reveal this frame makes, if any, once [`HostsPanel::toggles`] has recorded this frame's toggles; `before` is
    /// the pending host's toggle handle as the last frame drew it. The toggle is focused only once a frame before this
    /// one drew the same handle, since that frame's layout is where the coordinator reads how far to scroll; until then
    /// the reveal waits one more frame, which it asks for.
    fn take_reveal(
        &mut self,
        before: Option<FocusHandle>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<(FocusHandle, Mark)> {
        let (host, mark) = self.reveal.take()?;
        let (_, now) = self.toggles.get(&host)?;
        if before.as_ref() == Some(now) {
            return Some((now.clone(), mark));
        }
        self.reveal = Some((host, mark));
        // Request the next draw after layout (R-6A4K7). On Mac the click can leave focus
        // on a control that stays drawn, so a focus change might never supply that draw.
        window.defer(cx, |window, _| window.refresh());
        None
    }

    /// Fold `host`'s run `run_id`, as its Collapse does: the row closes unless something else holds it open, and the
    /// inline status stays.
    fn fold(&mut self, host: i64, run_id: &str, cx: &mut Context<Self>) {
        progress::fold_current(host, run_id, cx);
        cx.notify();
    }

    /// A global choice supersedes the local details and failure. A
    /// warning opened on its own stays open for the rest of this visit
    /// unless the helm clears or dismisses it.
    fn set_details(&mut self, on: bool, cx: &mut Context<Self>) {
        // Include warnings that arrived while the user was reading the row.
        let choice = self.runs.current(cx).failure_target;
        self.runs.current(cx).failure_target = choice
            .filter(|choice| choice.details || choice.warning)
            .and_then(|choice| warning_target(choice.id, cx));
        self.details = on;
        cx.notify();
    }

    /// `host`'s row toggle was pressed: close its menu if it is open, and open it otherwise, beside the toggle with
    /// focus going back to it when it closes ([`open_menu`]). Does nothing for a row not drawn last frame. Another
    /// host's open menu has already closed by then, since the press was outside it. Visible to the crate for the
    /// screenshot goldens, which open a menu without a click.
    pub(crate) fn toggle_menu(&mut self, host: i64, window: &mut Window, cx: &mut Context<Self>) {
        if !self.toggles.contains_key(&host) {
            return;
        }
        if let Some((open, layer)) = self.menu.take()
            && open == host
            && layers::is_open(layer, window, cx)
        {
            layers::close(layer, window, cx);
            cx.notify();
            return;
        }
        self.open_row_menu(host, MenuStart::First, window, cx);
    }

    /// Open `host`'s menu beside its row toggle with focus on the command `start` names: a click's or Down's first, or
    /// Up's last ([`open_menu`]). Does nothing for a row not drawn last frame. Down and Up reach the toggle only while
    /// its menu is closed, since the open menu holds focus.
    fn open_row_menu(
        &mut self,
        host: i64,
        start: MenuStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((anchor, opener)) = self.toggles.get(&host).cloned() else {
            return;
        };
        let mark = Mark::take(cx);
        self.menu =
            open_menu(host, start, anchor, &opener, &mark, window, cx).map(|layer| (host, layer));
        cx.notify();
    }

    /// Whether `host`'s row toggle was drawn last frame, so a golden scene presses it only once that press can open
    /// the menu.
    #[cfg(test)]
    pub(crate) fn toggle_drawn(&self, host: i64) -> bool {
        self.toggles.contains_key(&host)
    }

    /// Turn Details on or off from a test or a golden scene, as a toggle of the switch would.
    #[cfg(test)]
    pub(crate) fn show_details(&mut self, on: bool, cx: &mut Context<Self>) {
        self.set_details(on, cx);
    }
}

/// Whether `host`'s row is open: the Details switch is on, a setup or an uninstall is running on the host that the user
/// has not folded (`progress`, and what the panel keeps about it, `seen`), the host's last provisioning run failed, the
/// last work on the host was refused (`refused`), or the host is the helm's own machine with no supervisor running. All
/// but the switch open the row by themselves: a running setup or uninstall once, so its steps show as they go (R-ZCG2R:
/// "the running row expands once"), a failure always, so it shows its evidence and remedies whatever was folded, and
/// the local host without a supervisor so it shows what to do rather than reading as a phantom unreachable host
/// (R-8E43S). Each closes it again once it no longer holds: success ends the first, a new run or new work
/// on the host replaces the next two, and a supervisor starting ends the last.
/// The attention list additionally opens the details without changing this decision for steps.
pub(crate) fn disclosed(
    details: bool,
    host: &HostView,
    progress: Option<&ProvisioningView>,
    seen: Option<&progress::Seen>,
    refused: bool,
) -> bool {
    details
        || matches!(host.state, HostStateView::OwnedElsewhere { .. })
        || progress::opens_row(progress, seen)
        || offers::failed_operation(progress).is_some()
        || refused
        || offers::needs_app_supervisor(host)
}

/// What one row is drawn from, borrowed from the store and the operation store for the frame being drawn, with what the
/// panel keeps about its run and the inline status worked out from them.
struct RowInput<'a> {
    host: &'a HostView,
    /// The attention list chose this host's failure independently of the global Details switch.
    chosen: bool,
    warning_chosen: bool,
    details_chosen: bool,
    dismissing: bool,
    dismissal_error: Option<&'a Failure>,
    removal: Option<&'a Failure>,
    progress: Option<&'a ProvisioningView>,
    /// Acknowledged warnings whose run is no longer in the progress section.
    detail_warnings: status::Warnings,
    refusal: Option<&'a Failure>,
    seen: Option<&'a progress::Seen>,
    status: Option<progress::Status>,
    sign_in: Option<crate::sign_in::Status>,
    /// Whether the host's Update is available ([`update::available`]), which the inline Update needs.
    updatable: bool,
    /// Whether a session launch holds host-registry changes back ([`launch_in_flight`]), which dims the inline Update.
    launch_pending: bool,
    /// The host's lifecycle offer ([`offers::Offers::lifecycle`]), which the inline Resume needs.
    lifecycle: Option<(offers::Lifecycle, bool)>,
    /// Why a launch holds this host's lifecycle controls, independent of registry changes.
    lifecycle_refusal: Option<&'static str>,
    /// Whether the host's settings can be opened now ([`offers::Offers::settings_enabled`]), which the button under a
    /// remedy that is fixed there needs.
    settings_enabled: bool,
    /// The viewer's time zone for this frame, for the times the row's details give.
    zone: Zone,
    /// How long ago Farhelm asked the provider to change the host's machine, which its status gives after the changing
    /// phase's words ([`phase::asked_ago`]); `None` unless it is changing at Farhelm's request.
    asked_ago: Option<String>,
}

impl Render for HostsPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        render_count::record("hosts-panel", cx);
        let palette = theme::palette(cx);
        let weak = cx.weak_entity();
        // The pending reveal's toggle as the last frame drew it, read before this frame's replace them.
        let before = self
            .reveal
            .and_then(|(host, _)| self.toggles.get(&host).map(|(_, focus)| focus.clone()));
        let mut toggles = self.toggles(window, cx);
        let reveal = self.take_reveal(before, window, cx);
        let runs = self.runs.current(cx);
        let target = runs.failure_target;
        let operations = session::current_operations(cx);
        let now = ticker::wall_now(cx);
        let zone = local_time::zone(cx);
        // Copied out for the frame: the rows borrow the store. A handful of entries at most, one per host with a run.
        let seen = progress::seen_now(cx);
        // The running pulse's opacity now, which every row's setup dot and running step share.
        let pulse = pulse_opacity(
            runs.pulse.as_ref().map_or(0, |pulse| pulse.step(cx)),
            palette.status_pulse_min,
        );
        // Whether a row shows a run in progress (for the pulse), and whether one shows a run's elapsed time (for the
        // one-second clock): a pending "Setting up…" pulses but has no time to count.
        let mut pulsing = false;
        let mut counting = false;
        let mut status = None;
        let mut drawn: Vec<AnyElement> = Vec::new();
        let mut reveal_failure = None;
        // `None` while no read of the hosts has succeeded: the count is not known.
        let mut count = None;
        // Whether any host's Update is available now, which makes Update all available.
        let mut any_updatable = false;
        let launch_pending = launch_in_flight(cx);
        if let Some(store) = session::current_store(cx) {
            let collections = store.read(cx).collections();
            if let Some(meta) = collections.meta(Collection::Hosts) {
                let hosts = collections.ordered::<HostView>();
                // A first read that failed lists no hosts either, but it found nothing out: "0" would claim there are
                // none (R-7M61P).
                count = match &meta.availability {
                    Availability::Unavailable { .. } if hosts.is_empty() => None,
                    Availability::Available | Availability::Unavailable { .. } => Some(hosts.len()),
                };
                status = match &meta.availability {
                    Availability::Available => None,
                    // A failed read is no evidence that a host went: the rows it had stay, under a line that says so.
                    Availability::Unavailable { error } if !hosts.is_empty() => Some((
                        "Showing the last known host list. Refresh failed: ",
                        HostText::from_host(error.as_str()),
                    )),
                    Availability::Unavailable { error } => Some((
                        "Couldn't load the hosts list: ",
                        HostText::from_host(error.as_str()),
                    )),
                };
                let operations = operations.as_ref().map(|operations| operations.read(cx));
                // A duplicate's details name the other entry and word their advice by its kind.
                let twin = |id: i64| hosts.iter().copied().find(|host| host.id == id);
                drawn = hosts
                    .iter()
                    .enumerate()
                    .map(|(index, host)| {
                        let target = target.filter(|target| target.id == host.id);
                        let chosen = target
                            .and_then(|target| target.failure)
                            .and_then(|choice| choice.follow(host))
                            .is_some();
                        let warning_chosen = target.is_some_and(|target| target.warning);
                        let details_chosen = target.is_some_and(|target| target.details);
                        if (chosen || warning_chosen || details_chosen) && reveal.is_some() {
                            reveal_failure = Some(index);
                        }
                        let key = HostView::key(host.id);
                        let op_key = OpKey::host(&key);
                        let dismissal = OpKey::dismiss_host_warning(&key);
                        let progress = collections.get::<ProvisioningView>(&key);
                        let seen = seen.get(&host.id);
                        let in_flight: Option<Work> =
                            operations.and_then(|operations| operations.in_flight(&op_key));
                        let status = progress::status(progress, seen, in_flight, now);
                        let available = update::available(host, progress, in_flight.is_some());
                        let offered = offers::offers(host, progress, in_flight.is_some());
                        any_updatable |= available;
                        let asked_ago = phase::asked_ago(host, now);
                        // A changing machine's dot is its spinner, for as long as the pushed phase says it changes.
                        pulsing |= status.is_some()
                            || matches!(host.state, HostStateView::EnvironmentChanging { .. });
                        counting |= matches!(status, Some(progress::Status::Running { .. }))
                            || asked_ago.is_some();
                        let input = RowInput {
                            host,
                            chosen,
                            warning_chosen,
                            details_chosen,
                            dismissing: operations.is_some_and(|operations| {
                                operations.in_flight(&dismissal).is_some()
                            }),
                            dismissal_error: operations
                                .and_then(|operations| operations.failure(&dismissal)),
                            progress,
                            detail_warnings: status::detail_warnings(host.id, progress, cx),
                            removal: operations
                                .and_then(|operations| operations.removal_line(&op_key)),
                            refusal: operations.and_then(|operations| operations.failure(&op_key)),
                            seen,
                            status,
                            sign_in: crate::sign_in::status(host, cx),
                            updatable: available,
                            launch_pending,
                            lifecycle: offered.lifecycle,
                            settings_enabled: offered.settings_enabled,
                            lifecycle_refusal: crate::launcher::launch::host_lifecycle_refusal(
                                host.id, cx,
                            ),
                            zone,
                            asked_ago,
                        };
                        self.row(
                            &input,
                            &twin,
                            toggles.remove(&host.id),
                            &weak,
                            pulse,
                            palette,
                        )
                    })
                    .collect();
            }
        }

        self.keep_time(pulsing, counting, window, cx);
        // `.hosts-heading-actions`: Update all at the heading's end, the free room split around the Details switch, as
        // both carried `margin-left: auto`.
        // During a session launch it names the launch, as the attention list's Update all does, unless no host could
        // be updated anyway.
        let update_all_waits = launch_pending && any_updatable;
        let update_all = Button::new(
            "hosts-update-all",
            "Update all",
            HoverHelp::tooltip(if update_all_waits {
                LAUNCH_PENDING
            } else {
                "Update every remote host with an available update. Sessions keep running."
            })
            .below(),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .compact()
        .disabled(!any_updatable)
        .when(update_all_waits, |button| {
            button
                .busy(true)
                .accessible_name(waiting_for_launch("Update all"))
        })
        .on_click(|_, window, cx| {
            // Every host the registry lists at the press; `update::start_all` decides there which of them it updates.
            let mark = Mark::take(cx);
            let listed: Vec<i64> = session::current_store(cx)
                .map(|store| {
                    let collections = store.read(cx).collections();
                    collections
                        .ordered::<HostView>()
                        .iter()
                        .map(|host| host.id)
                        .collect()
                })
                .unwrap_or_default();
            update::start_all(&listed, mark, window, cx);
        });
        let heading = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(HEADING_GAP))
            .py(px(HEADING_PAD.0))
            .px(px(HEADING_PAD.1))
            .bg(theme::color(palette.bg_2))
            .child(count_heading(count, palette))
            .child(
                div()
                    .ml_auto()
                    .py(px(2.))
                    .text_size(metrics::TEXT_SM)
                    .child(
                    Checkbox::new(
                        "host-details-toggle",
                        "Details",
                        HoverHelp::tooltip(
                            "Show version, session count, and connection details for every host",
                        )
                        .below(),
                        Role::Switch,
                    )
                    .switch()
                    .inline()
                    .checked(self.details)
                    .on_toggle(move |on, _, cx| {
                        let _ = weak.update(cx, |panel, cx| panel.set_details(on, cx));
                    }),
                ),
            )
            // The old actions group (`.hosts-heading-actions`): Update all and the add button at the heading's end, 4
            // pixels apart, its automatic margin beside the switch's, as the old sheet gave both, so the two share the
            // heading's free space. A button takes no margin of its own, so this holder carries it.
            .child(
                div()
                    .ml_auto()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(ACTIONS_GAP))
                    .child(update_all)
                    .child(add_button(&self.add_focus)),
            );
        let status = match (status, count) {
            (Some((words, error)), _) => Some(
                div()
                    .py(px(4.))
                    .px(px(10.))
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.danger))
                    .child(
                        HostSentence::new("hosts-load-error")
                            .text(words)
                            .host(&error),
                    )
                    .into_any_element(),
            ),
            (None, None) => Some(
                div()
                    .id("hosts-status")
                    .role(Role::Status)
                    .aria_label("Loading hosts…")
                    .py(px(4.))
                    .px(px(10.))
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.fg_1))
                    .child("Loading hosts…")
                    .into_any_element(),
            ),
            (None, Some(_)) => None,
        };
        // A setup refused after the user moved on from it, and a refused "don't ask again": no row exists for a host
        // the helm did not add, and the question that asked has closed, so they show here (`setup::panel_lines`). A
        // Remove that was not started shows here too, for now (`remove::panel_lines`).
        let refused_setup = setup::panel_lines(cx).into_iter();
        let refused_removal = remove::panel_lines(cx).into_iter();
        let refused = refused_setup.chain(refused_removal).map(|line| {
            div()
                .py(px(4.))
                .px(px(10.))
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.danger))
                .child(line)
        });
        // The removal notice of an uninstall this window confirmed, once its host has left the list: no row is left to
        // show it under.
        let uninstalled = uninstall::notice(cx);
        if let Some((toggle, mark)) = reveal {
            // Made while this frame draws, so the toggle is focused in it and the row list scrolls before its layout.
            focus::focus_control(&toggle, &mark, window, cx);
            // The least scroll to show the toggle can leave the entire diagnostic below the fold. Reveal
            // the row in this layout, starting at its header if it is taller than the viewport.
            if let Some(index) = reveal_failure
                && toggle.is_focused(window)
                && !focus::has_moved_on(&mark, cx)
            {
                self.scroll.scroll_to_item(index);
            }
        }
        // The last error can extend below the last tab stop. Let the
        // focused controls page through the rest of the list.
        let list = div()
            .id("host-list")
            .debug_selector(|| "host-list".into())
            .role(Role::List)
            .aria_label("Hosts")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .children(drawn);
        div()
            .id("hosts-panel")
            // Tests and the bridge find the panel by this; it records nothing outside test builds.
            .debug_selector(|| "hosts-panel".into())
            .role(Role::Region)
            .aria_label("Host management")
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .child(heading)
            .children(status)
            .children(refused)
            .children(uninstalled)
            .child(focus::scroll_region(
                crate::components::scroll_from_controls(list, &self.scroll),
                &self.scroll,
            ))
    }
}

impl HostsPanel {
    /// Hold the pulse while the window is active and a row shows a run in progress (`pulsing`), and the one-second
    /// clock while a row shows a run's elapsed time (`counting`), whatever the window's activity. The ticker's rule for
    /// the pulse: never held for a window nobody is looking at, where it would keep the tick loop firing for nothing.
    /// The clock has no such rule, since a count must still be right when the user looks back at the window.
    fn keep_time(
        &mut self,
        pulsing: bool,
        counting: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let pulses = pulsing && ticker::is_active(window, cx);
        let runs = self.runs.current(cx);
        if pulses != runs.pulse.is_some() {
            runs.pulse = pulses.then(|| ticker::pulse(window, cx));
        }
        if counting != runs.clock.is_some() {
            runs.clock = counting.then(|| ticker::every_second(cx));
        }
    }

    /// Every listed host's menu toggle ([`menu::toggle`]), by host id, the one whose menu is open drawn pressed, with
    /// each one's anchor and focus handle recorded for [`HostsPanel::toggle_menu`]. Made before the rows, which borrow
    /// the store, since a toggle's anchor and focus handle are element state.
    fn toggles(&mut self, window: &mut Window, cx: &mut Context<Self>) -> HashMap<i64, AnyElement> {
        let listed: Vec<(i64, HostSentence)> = session::current_store(cx)
            .map(|store| {
                let collections = store.read(cx).collections();
                collections
                    .ordered::<HostView>()
                    .into_iter()
                    .map(|host| (host.id, identity::row_name(host)))
                    .collect()
            })
            .unwrap_or_default();
        let open = self
            .menu
            .filter(|(_, layer)| layers::is_open(*layer, window, cx))
            .map(|(host, _)| host);
        self.toggles.clear();
        listed
            .into_iter()
            .map(|(id, name)| {
                let parts = menu::toggle_parts(id, window, cx);
                let (for_click, for_arrow) = (cx.weak_entity(), cx.weak_entity());
                let toggle = menu::toggle(
                    id,
                    &name,
                    open == Some(id),
                    &parts,
                    move |window, cx| {
                        let _ = for_click.update(cx, |panel, cx| panel.toggle_menu(id, window, cx));
                    },
                    move |start, window, cx| {
                        let _ = for_arrow
                            .update(cx, |panel, cx| panel.open_row_menu(id, start, window, cx));
                    },
                );
                self.toggles.insert(id, parts);
                (id, toggle)
            })
            .collect()
    }

    /// One host's row (`.host-row`): its header line ending in its menu `toggle` (with the inline status of a run in
    /// progress under it), any missing-machine or local reopen advice, any disclosed connection failure, details
    /// while open, the last refusal of work on it (open or not), then a run's steps while open.
    /// `twin` finds a host by id for a duplicate's details; `panel`
    /// is what a run's Collapse folds it in, and `pulse` the running pulse's opacity for this frame.
    fn row<'a>(
        &self,
        input: &RowInput,
        twin: &impl Fn(i64) -> Option<&'a HostView>,
        toggle: Option<AnyElement>,
        panel: &WeakEntity<HostsPanel>,
        pulse: f32,
        palette: &Palette,
    ) -> AnyElement {
        let host = input.host;
        let id = host.id;
        let name = identity::row_name(host);
        let show_steps = disclosed(
            self.details,
            host,
            input.progress,
            input.seen,
            input.refusal.is_some() || input.removal.is_some(),
        );
        let open = show_steps || input.details_chosen;
        let sign_in = input
            .sign_in
            .map(|state| crate::sign_in::action(host, state, format!("host-sign-in-{id}"), false));
        let line = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(ROW_GAP))
            .children(
                HostKind::of(host)
                    .locality()
                    .map(|locality| identity_mark(host, &name, locality, palette)),
            )
            .child(
                name.clone()
                    .label_element()
                    .flex_1()
                    .min_w(px(NAME_FLOOR))
                    .truncate()
                    .text_size(metrics::TEXT_MD)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::color(palette.fg_0)),
            );
        let line = line.children(sign_in);
        let main = div()
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(PROGRESS_GAP))
            .min_h(px(ROW_HEIGHT))
            .py(px(ROW_PAD.0))
            .pl(px(ROW_PAD.1));
        // Progress takes a line of its own under the name, lined up with it, so a long step cannot take the name's
        // place; the toggle stays on the name's line (`.host-row-main:has(.host-status.updating)`).
        let main = match (input.sign_in, &input.status) {
            (Some(state), _) => main.child(
                line.child(sign_in_status(id, state, palette))
                    .children(toggle),
            ),
            // A Suspend's or Resume's request, and the provider's change it starts (the pushed phase, counting the
            // seconds since Farhelm asked), put the status on a line of its own under the name, as the old row's grid
            // moved `.host-status` to its second row beside `.host-lifecycle-progress`; the unavailable inline Resume
            // stays on the name's line before the toggle, as the old grid kept `.host-resume` there.
            (None, Some(status @ progress::Status::Lifecycle(_))) => {
                let opener = self.toggles.get(&id).map(|(_, focus)| focus.clone());
                main.child(
                    line.children(lifecycle::button(
                        host,
                        input.lifecycle,
                        opener,
                        input.lifecycle_refusal,
                    ))
                    .children(toggle),
                )
                .child(
                    div()
                        .pl(px(MARK + ROW_GAP))
                        .pr(px(DETAIL_PAD_X))
                        .min_w_0()
                        .child(progress::status_mark(id, &name, status, pulse, palette)),
                )
            }
            (None, None) if matches!(host.state, HostStateView::EnvironmentChanging { .. }) => {
                let opener = self.toggles.get(&id).map(|(_, focus)| focus.clone());
                main.child(
                    line.children(lifecycle::button(
                        host,
                        input.lifecycle,
                        opener,
                        input.lifecycle_refusal,
                    ))
                    .children(toggle),
                )
                .child(
                    div()
                        .pl(px(MARK + ROW_GAP))
                        .pr(px(DETAIL_PAD_X))
                        .min_w_0()
                        .child(phase_status(
                            host,
                            input.asked_ago.as_deref(),
                            pulse,
                            palette,
                        )),
                )
            }
            (None, Some(status)) => main.child(line.children(toggle)).child(
                div()
                    .pl(px(MARK + ROW_GAP))
                    .pr(px(DETAIL_PAD_X))
                    .min_w_0()
                    .child(progress::status_mark(id, &name, status, pulse, palette)),
            ),
            (None, None) => {
                let opener = self.toggles.get(&id).map(|(_, focus)| focus.clone());
                main.child(
                    // The inline Resume sits between the name and the phase, as the old row drew it.
                    line.children(lifecycle::button(
                        host,
                        input.lifecycle,
                        opener.clone(),
                        input.lifecycle_refusal,
                    ))
                    .child(phase_status(host, None, 1., palette))
                    .children(update::button(
                        host,
                        input.updatable,
                        input.launch_pending,
                        opener,
                    ))
                    .children(toggle),
                )
            }
        };
        let chosen = input.chosen;
        let mut lines: Vec<AnyElement> = if open {
            phase::detail_lines(host, twin, input.zone)
                .into_iter()
                // A first setup can still be installing Farhelm when the dial finds it missing.
                // Don't point at Update until the menu offers it. Keep the dial evidence either way.
                .filter(|(kind, _)| {
                    *kind != Kind::Remedy
                        || input.updatable
                        || !phase::remote_supervisor_stopped(&host.state)
                })
                .map(|(kind, line)| detail_line(kind, line, palette))
                .collect()
        } else if chosen
            && host.state == HostStateView::SignInNeeded
            && host.connection_failure.is_none()
        {
            // A restored sign-in wait has no diagnostic to copy. The phase is all the helm knows.
            phase::connection_line(
                host,
                SharedString::from(format!("host-detail-{id}-0")),
                twin,
                input.zone,
            )
            .into_iter()
            .map(|line| detail_line(Kind::Evidence, line, palette))
            .collect()
        } else {
            Vec::new()
        };
        // A vanished run can leave an otherwise folded row with no explanation at all. Show the same words
        // the user followed here without forcing the other details open.
        if input.detail_warnings.any() {
            let words = input.detail_warnings.words().collect::<Vec<_>>().join("; ");
            let line =
                HostSentence::new(SharedString::from(format!("host-run-warning-{id}"))).text(words);
            lines.insert(0, detail_line(Kind::Evidence, line, palette));
        }
        // The settings remedy is the last detail line, so its button follows it.
        if open
            && phase::fixed_in_settings(host)
            && let Some((_, opener)) = self.toggles.get(&id)
        {
            let button = settings_button(
                format!("host-open-settings-{id}"),
                id,
                opener,
                !input.settings_enabled,
            )
            .accessible_name(
                identity::row_name(host)
                    .prepend_text("Open Host settings for ")
                    .accessible_name(),
            );
            lines.push(
                div()
                    .pt(px(DETAIL_PAD_TOP))
                    .px(px(DETAIL_PAD_X))
                    .flex()
                    .child(button)
                    .into_any_element(),
            );
        }
        // The expanded step already carries this explanation.
        if !show_steps && let Some(wait) = progress::folded_wait(id, input.progress) {
            lines.push(detail_line(Kind::Evidence, wait, palette));
        }
        // The warning can open independently of the retained run's steps.
        let warning = host
            .provisioning_warning
            .as_ref()
            .filter(|warning| self.details || !warning.dismissed)
            .and_then(|warning| warning_block(input, warning, open, panel, palette));
        // The run's steps under an open row, with Collapse while the row is open for the run alone and the user may
        // fold it (with Details on, the switch holds every row open, so there is nothing to fold).
        let run = progress::shown(input.progress)
            .filter(|_| show_steps)
            .map(|run| {
                let collapse = (!self.details && progress::opens_row(Some(run), input.seen))
                    .then(|| run.run_id.clone())
                    .flatten()
                    .map(|run_id| {
                        let panel = panel.clone();
                        progress::collapse(id, move |_, cx| {
                            let _ = panel.update(cx, |panel, cx| panel.fold(id, &run_id, cx));
                        })
                    });
                let warnings = host
                    .provisioning_warning
                    .as_ref()
                    .map_or(&[][..], |warning| warning.warnings.as_slice());
                progress::run_section(id, &name, run, warnings, collapse, pulse, palette)
            });
        let refusals = [
            ("host-error", input.refusal),
            ("host-removal", input.removal),
            ("host-dismiss-error", input.dismissal_error),
        ];
        let refusal = refusals.into_iter().filter_map(|(prefix, failure)| {
            let refusal = failure?;
            let ink = if matches!(refusal.tone, crate::operations::Tone::Notice { .. }) {
                palette.fg_1
            } else {
                palette.danger
            };
            let mut line = HostSentence::new(SharedString::from(format!("{prefix}-{id}")))
                .host_lines(&refusal.message);
            // A failed SSH sign-in never reaches the helm's refusal dialog.
            // Isolate its output from the app's alternative on the row.
            if refusal.work == Work::UninstallHost
                && let Some(advice) = &refusal.detail
            {
                line = line
                    .text(crate::host_text::sentence_gap(&refusal.message))
                    .host(advice);
            }
            Some(
                div()
                    .pt(px(ERROR_PAD_TOP))
                    .px(px(DETAIL_PAD_X))
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(ink))
                    .child(line),
            )
        });
        // Keep the failure ahead of long reports. Even when Details is on, provisioning or tunnel reports shouldn't
        // push the reason the user opened Hosts out of view. A setup opening its own steps doesn't authorize
        // showing an unrelated SSH exchange.
        let failure = host
            .connection_failure
            .as_ref()
            .filter(|_| self.details || chosen)
            .map(|failure| {
                let line = phase::failure_line(
                    HostSentence::new(SharedString::from(format!("host-failure-{id}"))),
                    failure,
                );
                let help = name
                    .clone()
                    .with_id(SharedString::from(format!("host-copy-failure-help-{id}")))
                    .prepend_text("Copy the last connection error for ");
                // Copy this frame's escaped words. A retry can push a replacement before the click arrives.
                let copy = copy_button(
                    format!("host-copy-failure-{id}"),
                    "Copy",
                    HoverHelp::sentence(help).beside(),
                    line.accessible_name(),
                )
                .compact();
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(DETAIL_PAD_X))
                            .text_size(metrics::TEXT_SM)
                            .text_color(theme::color(palette.fg_0))
                            .child("Last connection error")
                            .child(copy),
                    )
                    .child(detail_line(Kind::Evidence, line, palette))
            });
        // These remedies come before even a selected host's saved error and stay visible with Details off.
        // Waiting won't restore a missing machine or start the local supervisor (R-08DR0, R-PJQMQ).
        let missing = phase::missing_environment(host)
            .map(|ui| ui.missing_message())
            .or_else(|| offers::needs_app_supervisor(host).then(|| phase::LOCAL_REMEDY.to_owned()))
            .map(|message| {
                let line = HostSentence::new(SharedString::from(format!("host-missing-{id}")))
                    .text(message);
                detail_line(Kind::Remedy, line, palette)
            });
        let under = (!lines.is_empty()
            || input.refusal.is_some()
            || input.removal.is_some()
            || input.dismissal_error.is_some()
            || run.is_some())
        .then(|| {
            div()
                .pb(px(DETAILS_PAD_BOTTOM))
                .children(lines)
                .children(refusal)
                .children(run)
        });
        div()
            .id(SharedString::from(format!("host-row-{id}")))
            .role(Role::ListItem)
            .aria_label(name.accessible_name())
            .flex()
            .flex_col()
            .flex_none()
            .border_b_1()
            .border_color(theme::color(palette.border_row))
            .hover(|row| row.bg(theme::color(palette.bg_2)))
            .child(main)
            .children(missing)
            .children(failure)
            .children(warning)
            .children(under)
            .into_any_element()
    }
}

/// The heading's count (`.host-count`): "Hosts" in the heading's weight with the number after it in the quiet ink,
/// read out as "3 hosts" (or "1 host"), the way the old markup kept the number first for screen readers and only drew
/// it second. Before the host list arrives, "Hosts" alone.
fn count_heading(count: Option<usize>, palette: &Palette) -> impl IntoElement {
    let (label, name) = match count {
        Some(1) => ("Host", "1 host".to_owned()),
        Some(n) => ("Hosts", format!("{n} hosts")),
        None => ("Hosts", "Hosts".to_owned()),
    };
    div()
        .id("host-count")
        .role(Role::Heading)
        .aria_label(name)
        .flex()
        .flex_row()
        .items_baseline()
        .gap(px(COUNT_GAP))
        .child(
            div()
                .text_size(metrics::TEXT_MD)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::color(palette.fg_0))
                .child(label),
        )
        .children(count.map(|n| {
            div()
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.fg_1))
                .child(n.to_string())
        }))
}

/// The heading's add button (`.hosts-heading .add-host-button`): the old Add glyph, a plus, in a 24-pixel neutral
/// square, named "Add host". It opens the Add host dialog with `focus`, its kept handle, as the opener, so closing the
/// dialog returns focus to it, as the host rail's Add host does for its own. Never disabled, like the rail's: the old
/// button was, while the old page's one token for launches and host registry changes was held, but here the dialog's
/// Add refuses during a launch instead ([`launch_in_flight`]).
fn add_button(focus: &FocusHandle) -> AnyElement {
    let opener = focus.clone();
    IconButton::new(
        "hosts-add",
        Icon::Add,
        "Add host",
        HoverHelp::tooltip(add::ADD_HOST_HELP).below(),
        Role::Button,
    )
    .tier(Tier::Neutral)
    .square(px(ADD_SIZE))
    .focus(focus)
    .on_click(move |_, window, cx| {
        // Taken in the handler, after the coordinator counted this press or key, so the dialog opens for this press and
        // not for one the user has since moved on from.
        let mark = Mark::take(cx);
        add::open(&opener, &mark, window, cx);
    })
    .into_any_element()
}

/// The attention list opens details for one visit. The warning belongs to the installation
/// and can outlive both the connection and its last failure.
#[derive(Clone, Copy)]
struct Disclosure {
    id: i64,
    details: bool,
    failure: Option<FailureChoice>,
    warning: bool,
}

/// Opening a loss while reconnecting chooses both the current retries
/// (R-QSNZS) and the loss that can outlive them (R-FNM4N). Each expires
/// independently. A retry can replace the loss, or a hello can end the
/// retries while the loss is still current.
#[derive(Clone, Copy)]
struct FailureChoice {
    retry: Option<u64>,
    loss: Option<u64>,
}

impl FailureChoice {
    /// Keep only the user's choice. The displayed and copied evidence comes
    /// from the current row (R-H800G).
    fn loss(host: &HostView) -> Option<u64> {
        host.connection_failure.as_ref()?.loss_incarnation
    }

    /// A restored Sign in wait has no diagnostic yet. Open the next attempt's
    /// evidence too, even if the helm has nothing to show until it fails.
    fn open(host: &HostView) -> Option<Self> {
        if host.connection_failure.is_none() && host.state != HostStateView::SignInNeeded {
            return None;
        }
        Self {
            retry: Some(host.incarnation),
            loss: Self::loss(host),
        }
        .follow(host)
    }

    /// A hello followed by Retry can fit between two pushes. The row can be
    /// Connecting both times, with a new incarnation and the same loss.
    fn follow(self, host: &HostView) -> Option<Self> {
        let retry = self.retry.filter(|&incarnation| {
            incarnation == host.incarnation
                && !matches!(host.state, HostStateView::Connected { .. })
        });
        let loss = self.loss.filter(|&loss| Self::loss(host) == Some(loss));
        (retry.is_some() || loss.is_some()).then_some(Self { retry, loss })
    }
}

/// A press about a host without a failure must not expose a later error,
/// even on the same row. A details visit can still show a later warning.
fn failure_target(id: i64, details: bool, cx: &App) -> Option<Disclosure> {
    let store = session::current_store(cx)?;
    let host = store
        .read(cx)
        .collections()
        .get::<HostView>(&HostView::key(id))?;
    let failure = FailureChoice::open(host);
    let warning = status::persisted_warning(host).is_some();
    (details || failure.is_some() || warning).then_some(Disclosure {
        details,
        id,
        failure,
        warning,
    })
}

/// Opening a saved warning alone must not expose an unrelated SSH exchange.
fn warning_target(id: i64, cx: &App) -> Option<Disclosure> {
    let mut target = failure_target(id, false, cx)?;
    target.failure = None;
    target.warning.then_some(target)
}

/// Keep the administrator's command in one place regardless of whether
/// the helm still has the run. Only the global Details switch brings back
/// a dismissed warning, even when a different run opens the row.
fn warning_block(
    input: &RowInput,
    warning: &farhelm_proto::provisioning::ProvisioningWarning,
    open: bool,
    panel: &WeakEntity<HostsPanel>,
    palette: &Palette,
) -> Option<AnyElement> {
    let host = input.host;
    let id = host.id;
    let label = status::persisted_warning(host);
    let block = div()
        .px(px(DETAIL_PAD_X))
        .py(px(DETAIL_PAD_TOP))
        .flex()
        .flex_col()
        .items_start()
        .text_size(metrics::TEXT_SM);
    if !open && !input.warning_chosen {
        let words = label?;
        let panel = panel.clone();
        let indicator = Button::new(
            format!("host-warning-open-{id}"),
            words,
            HoverHelp::tooltip("Show the warning and what to do about it"),
            Role::Button,
        )
        .compact()
        .accessible_name(
            identity::row_name(host)
                .prepend_text(format!("{words} on "))
                .accessible_name(),
        )
        .content(
            div()
                .text_color(theme::color(palette.warn_bright))
                .child(words),
        )
        .on_click(move |_, _, cx| {
            let mark = Mark::take(cx);
            let _ = panel.update(cx, |panel, cx| {
                panel.reveal_target(id, &mark, warning_target(id, cx), cx)
            });
        });
        return Some(block.child(indicator).into_any_element());
    }
    let dismiss = label.map(|_| DismissWarning {
        host: id,
        name: identity::row_name(host)
            .prepend_text("Dismiss warning for ")
            .accessible_name(),
        busy: input.dismissing,
        request: DismissHostWarning {
            warnings: warning.warnings.clone(),
        },
    });
    // The status belongs to the same accessible label as the advice.
    let mut advice = HostSentence::new(SharedString::from(format!("host-warning-{id}")))
        .text(label.unwrap_or("Dismissed warning"));
    for message in &warning.warnings {
        advice = advice
            .text("\n")
            .host_lines(&HostText::from_host(message.as_str()));
    }
    Some(
        block
            .text_color(theme::color(if warning.dismissed {
                palette.fg_dim
            } else {
                palette.warn_bright
            }))
            .child(advice)
            .children(dismiss)
            .into_any_element(),
    )
}

/// A press can span an automatic Update, or a redraw can move another
/// host's button under the pointer before the user sees it. The helm
/// can only compare the list we send, so send it only for a button
/// already shown here with that list when the press began.
#[derive(IntoElement)]
struct DismissWarning {
    host: i64,
    name: SharedString,
    busy: bool,
    request: DismissHostWarning,
}

impl RenderOnce for DismissWarning {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = SharedString::from(format!("host-warning-dismiss-{}", self.host));
        let frame = window.use_keyed_state(
            (gpui::ElementId::from(id.clone()), "dismiss"),
            cx,
            |_, _| ActionFrame::<DismissHostWarning, (bool, gpui::Bounds<gpui::Pixels>)>::default(),
        );
        let drawn = frame.clone();
        let button = Button::new(
            id,
            "Dismiss",
            HoverHelp::tooltip("Hide this warning. You can still read it under Details."),
            Role::Button,
        )
        .accessible_name(self.name)
        .tier(Tier::Neutral)
        .compact()
        .busy(self.busy)
        .on_click(move |_, _, cx| {
            if let Some(action) = frame.read(cx).current()
                && let Some(request) = action.shown_before_press(cx)
            {
                dismiss_warning(self.host, request, cx);
            }
        });
        div()
            .flex_none()
            .child(button)
            .on_children_prepainted(move |bounds, window, cx| {
                let clip = window.content_mask().bounds;
                drawn.update(cx, |frame, _| {
                    if let Some(button) = bounds.first().filter(|button| button.intersects(&clip)) {
                        frame.capture(
                            self.request.clone(),
                            (self.busy, button.intersect(&clip)),
                            window,
                        );
                    } else {
                        frame.clear();
                    }
                });
            })
    }
}

/// Only the pushed host can remove the indicator. A refusal stays on
/// this action's own key, with a notice if the user has left Hosts.
fn dismiss_warning(id: i64, request: &DismissHostWarning, cx: &mut App) {
    let Some(operations) = session::current_operations(cx) else {
        return;
    };
    let host = HostView::key(id);
    let Ok(path) = ApiPath::api(&["hosts", &host, "dismiss-warning"]) else {
        return;
    };
    let command = Command::new(
        Work::DismissHostWarning,
        Method::Post,
        path,
        Some(serde_json::json!(request)),
        "POST /api/hosts/[host]/dismiss-warning",
    );
    let started = operations.update(cx, |operations, cx| {
        operations.start(
            &OpKey::dismiss_host_warning(&host),
            command,
            cx,
            move |settled, cx| {
                if matches!(settled.outcome, Outcome::Refused(_)) {
                    status::dismissal_refused(id, cx);
                }
            },
        )
    });
    if let Err(reason) = started {
        tracing::debug!(host, ?reason, "host warning dismissal did not start");
    }
}

/// Host `host` as the registry lists it now, or `None` when the window is inert or it is not listed: how this module's
/// actions find the host a press or a reply is about, by id, at that moment. One copy for every submodule that needs
/// it.
fn listed(host: i64, cx: &App) -> Option<HostView> {
    let store = session::current_store(cx)?;
    let collections = store.read(cx).collections();
    collections.get::<HostView>(&HostView::key(host)).cloned()
}

/// The entity id of the current UI session's operation store; `None` while the window is inert. What this module's app
/// globals (the Hosts panel's lines in [`setup`] and [`remove`], the rail's state in [`status`], the removal notices in
/// [`uninstall`]) tag what they keep with, and compare on every read: a reset makes a new operation store, so whatever
/// was kept under the old one stops showing, as everything from the helm does after a reset. Private to this module and
/// its submodules, which own those globals.
fn current_operations_id(cx: &App) -> Option<EntityId> {
    session::current_operations(cx).map(|operations| operations.entity_id())
}

/// Host-panel state belongs to the operation store that first observed it.
/// Each payload type is a separate global so unrelated changes wake only its observers.
struct SessionState<T> {
    store: EntityId,
    value: T,
}

impl<T: 'static> Global for SessionState<T> {}

impl<T: 'static> SessionState<T> {
    /// A reset hides state tagged with the previous operation store.
    fn read(cx: &App) -> Option<&T> {
        Self::for_store(current_operations_id(cx)?, cx)
    }

    /// Both reads and edits check the recorded owner against the store they use.
    fn for_store(store: EntityId, cx: &App) -> Option<&T> {
        cx.try_global::<Self>()
            .filter(|state| state.store == store)
            .map(|state| &state.value)
    }
}

impl<T: Clone + Default + PartialEq + 'static> SessionState<T> {
    /// Start from the new store's default on its first edit. Later edits only
    /// publish when the value changes, so observers can redraw on publication.
    fn change(cx: &mut App, change: impl FnOnce(&mut T)) {
        let Some(store) = current_operations_id(cx) else {
            return;
        };
        let before = Self::for_store(store, cx);
        let mut value = before.cloned().unwrap_or_default();
        change(&mut value);
        if before != Some(&value) {
            cx.set_global(Self { store, value });
        }
    }
}

/// The panel clears its line at admission and supplies its own wording for
/// a busy preference save or a refusal from the helm.
enum PermanentAnswer {
    Admitted,
    Busy,
    Refused(HostText),
}

/// The questions a host dialog's "don't ask again" turns off. Each has a switch under Settings → Hosts that turns it
/// back on, which is also where a user goes when the answer could not be saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HostQuestion {
    /// The question before setting up a new SSH host.
    Setup,
    /// The question before a host is forgotten.
    Remove,
}

impl HostQuestion {
    /// The preference save that turns the question off, as its switch sends it.
    fn command(self) -> Result<Command, farhelm_helm_client::PathError> {
        match self {
            HostQuestion::Setup => crate::settings::skip_host_setup_command(),
            HostQuestion::Remove => crate::settings::skip_host_remove_command(),
        }
    }

    /// Whether the question is still asked, as far as the helm's pushed preferences say.
    fn asks(self, cx: &App) -> bool {
        match self {
            HostQuestion::Setup => setup::asks_first(cx),
            HostQuestion::Remove => remove::asks_first(cx),
        }
    }
}

/// Withdraw the notice about a "don't ask again" that was not saved ([`Notice::HostQuestionStays`]) once its question is
/// off, however that came about: the notice would contradict the switch. The panel calls it whenever the store changes.
fn settle_question_notices(cx: &mut App) {
    for question in [HostQuestion::Setup, HostQuestion::Remove] {
        if !question.asks(cx) {
            notices::withdraw(Notice::HostQuestionStays(question), cx);
        }
    }
}

/// Save `question`'s permanent answer under the same key Settings uses, and report what became of it: `show` writes the
/// panel's line, and while Hosts is closed, where nobody sees that line, a notice says it too (R-GP73S). Sending an
/// answer withdraws the notice of an earlier one, whose failure it overtakes (R-FN7TM).
/// A reset retires the store and leaves its generic connection notice to explain the loss.
fn save_permanent_answer(
    question: HostQuestion,
    show: fn(PermanentAnswer, &mut App),
    cx: &mut App,
) {
    let report = move |answer: PermanentAnswer, cx: &mut App| {
        let notice = Notice::HostQuestionStays(question);
        match answer {
            PermanentAnswer::Admitted => notices::withdraw(notice, cx),
            PermanentAnswer::Busy | PermanentAnswer::Refused(_) => {
                if !status::hosts_show(cx) && question.asks(cx) {
                    notices::post(notice, cx);
                }
            }
        }
        show(answer, cx);
    };
    let Some(operations) = session::current_operations(cx) else {
        return;
    };
    let command = match question.command() {
        Ok(command) => command,
        Err(error) => {
            tracing::debug!(?error, "the permanent answer's preference not built");
            return;
        }
    };
    let started = operations.update(cx, |operations, cx| {
        operations.start(&OpKey::preferences(), command, cx, move |settled, cx| {
            if let Outcome::Refused(refusal) = &settled.outcome {
                report(PermanentAnswer::Refused(refusal.words.clone()), cx);
            }
        })
    });
    match started {
        Ok(()) => report(PermanentAnswer::Admitted, cx),
        Err(NotStarted::Busy(_)) => report(PermanentAnswer::Busy, cx),
        Err(not_started) => {
            tracing::debug!(?not_started, "the permanent answer's preference not sent")
        }
    }
}

/// Whether a session launch is in flight anywhere in the operation store: what this module's host actions (Add host's
/// probe, a setup's submission, a row's Re-run, a host's removal, a host's Update and Update all, its uninstall, and
/// its Retry and Adopt) refuse to start during. The old app refused a host change during a launch and
/// the reverse, through one page-wide token; the migration's orchestrator decided on 2026-11-14 that each side refuses
/// its own action instead, with a reason, while the other's work is in flight in the operation store. What counts as a
/// launch is mostly the operation store's to say ([`Work::creates_a_session`]: the launcher's New and Clone, and a
/// session's Restart and Replace), besides the environment create below. `false` in an inert window, which has no
/// store and starts nothing anyway.
///
/// A launch waking an existing host counts through hidden preparation. An environment create the launcher still waits
/// on counts too (`launcher::launch::environment_create_running`): its
/// operation key clears on the helm's 202, while the launch goes on for minutes, so the launcher's wait for it is what
/// keeps launches and host-registry changes exclusive for the whole create (R-0762X: "Launches and host-registry
/// changes exclude each other").
pub(crate) fn launch_in_flight(cx: &App) -> bool {
    crate::launcher::launch::waking(cx)
        || crate::launcher::launch::environment_create_running(cx)
        || session::current_operations(cx)
            .is_some_and(|operations| operations.read(cx).any_in_flight(Work::creates_a_session))
}

/// Whether a host-registry change is in flight anywhere in the operation store: what refuses the launcher's Launch and
/// a fresh New, and the card's open of an agent's Add host. The other half of [`launch_in_flight`]'s exclusion, which
/// the migration's orchestrator decided on 2026-11-14 is kept by each side refusing its own action while the other's
/// work is in flight, rather than by the old app's shared token. `false` in an inert window.
///
/// What counts is the operation store's own classification ([`Work::changes_host_registry`]): a host's probe and setup
/// (a new host's, or a registered one's re-run), its removal and its Update. The orchestrator decided on 2026-11-14
/// that the probe counts, which the old app left outside its token, and that a save of a registered host's settings
/// does not, its destination and alias included: that window is one short save, so a launch does not wait for it (a
/// destination save refuses itself during a launch instead: [`settings::Field::waits_for_launches`]). Suspend and
/// Resume are not registry changes (R-0762X), and nothing done to a session is.
pub(crate) fn host_change_in_flight(cx: &App) -> bool {
    session::current_operations(cx).is_some_and(|operations| {
        operations
            .read(cx)
            .any_in_flight(Work::changes_host_registry)
    })
}

/// A host's identity mark in its row: its chosen shape and color at 12 pixels, a status named "Local" or "Remote" for
/// assistive technology, or for a sandbox or container its provider's word ("Sandbox", "Container"), with hover help
/// saying what that means for the machine. The session rows in that environment use the same word, so the panel and
/// those rows agree on what the machine is; their help describes a session in it instead. It never gives way to a long
/// name.
fn identity_mark(
    host: &HostView,
    name: &HostSentence,
    locality: Locality,
    palette: &Palette,
) -> AnyElement {
    let (word, help) = match locality {
        Locality::Local => ("Local", "Local: this machine"),
        Locality::Remote => ("Remote", "Remote: on another machine, reached over SSH"),
        Locality::Environment(provider) => {
            let words = ProviderUi(provider);
            (words.locality_label(), words.host_mark_help())
        }
    };
    // A narrow row can lose the suffix that distinguishes two launches of one
    // recipe. Keep the full label in the mark's existing hover help.
    let help = if host.is_session_owned {
        HoverHelp::sentence(
            name.clone()
                .with_id(SharedString::from(format!("host-mark-help-{}", host.id)))
                .text(" — ")
                .text(help),
        )
    } else {
        HoverHelp::tooltip(help)
    };
    div()
        .flex_none()
        .child(
            StatusMark::new(
                SharedString::from(format!("host-mark-{}", host.id)),
                word,
                help.beside(),
                Role::Image,
                word,
            )
            .content(host_mark(host.icon, host.color, px(MARK), palette)),
        )
        .into_any_element()
}

/// A host's phase (`.host-status`): the dot and the words in the phase's tone, the words cut short before the toggle's
/// place leaves the row. Named by its words; its hover is the words, or for a host running a newer Farhelm both
/// versions and the remedy, which is then also its description, as the old status described only Too new.
/// Every changing machine gets a pulsing dot (steady under reduced motion). Only requests Farhelm made add
/// elapsed time after the words, outside the accessible name, wrapping where the line is too narrow.
fn phase_status(
    host: &HostView,
    asked_ago: Option<&str>,
    pulse: f32,
    palette: &Palette,
) -> AnyElement {
    // Only the Hosts row reports the user's dial. Keep the phase words used by
    // the rail, attention list and launcher stable through the attempt.
    let trying = host.retry_probe == Some(RetryProbe::Running);
    let words = if trying {
        "Unreachable, trying now…"
    } else {
        phase::host_words(host)
    };
    // The host's tone, which turns amber for failed forwards beside a working connection ([`phase::host_tone`]).
    let tone = phase::host_tone(host);
    let ink = tone_ink(tone, palette);
    let help = HostSentence::new(SharedString::from(format!("host-status-help-{}", host.id)));
    let hover = match phase::missing_environment(host) {
        Some(ui) => help.text(format!(
            "{}. {}",
            phase::host_words(host),
            ui.missing_cause()
        )),
        None => phase::hover(help, &host.state),
    };
    // `min_w_0` lets the status shrink below its words, so they are cut short rather than pushed out of the row.
    div()
        .min_w_0()
        .child(
            StatusMark::new(
                SharedString::from(format!("host-status-{}", host.id)),
                words,
                HoverHelp::sentence(hover).beside(),
                Role::Status,
                words,
            )
            .ink(ink)
            .described(offers::runs_newer_version(&host.state))
            .content(
                phase_dot_and_words(words, tone, pulse, palette)
                    // The count wraps under the words where the line is too narrow for both, as the old
                    // `.host-lifecycle-progress` wrapped, and is cut short only when it alone does not fit.
                    .when(asked_ago.is_some(), |line| line.flex_wrap())
                    // `.host-lifecycle-elapsed`: subdued and a size smaller than the words.
                    .children(asked_ago.map(|ago| {
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(px(11.))
                            .text_color(theme::color(palette.fg_2))
                            .child(ago.to_owned())
                    })),
            ),
        )
        .into_any_element()
}

/// The live question may outrank the phase for the row label while an older ownership refusal stays in its details.
fn sign_in_status(id: i64, state: crate::sign_in::Status, palette: &Palette) -> AnyElement {
    let words = state.words();
    div()
        .min_w_0()
        .child(
            StatusMark::new(
                format!("host-status-{id}"),
                words,
                HoverHelp::tooltip(words).beside(),
                Role::Status,
                words,
            )
            .ink(palette.warn),
        )
        .into_any_element()
}

/// A phase's dot and words in its tone's ink, on one line, the words cut short when they do not fit: what a row's
/// status and the host settings' header both show (the old `.host-status` span, which both drew). The host rail's
/// connection dot takes its ink from the same tone ([`tone_ink`]), so the rail and the panel cannot disagree on a
/// phase's color; change them together. `tone` is the phase's, or the host's where the caller knows the host
/// ([`phase::host_tone`]). The dot is drawn at `pulse` opacity, 1 for a still one.
fn phase_dot_and_words(words: &'static str, tone: Tone, pulse: f32, palette: &Palette) -> Div {
    let ink = tone_ink(tone, palette);
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(STATUS_GAP))
        .whitespace_nowrap()
        .text_color(theme::color(ink))
        .child(
            div()
                .flex_none()
                .size(metrics::STATUS_DOT)
                .rounded_full()
                .bg(theme::color(ink))
                .when(pulse < 1., |dot| dot.opacity(pulse)),
        )
        .child(div().min_w_0().truncate().child(words))
}

/// The ink of a phase's tone (the old `.host-status.<class>` colors). The host rail's connection dot shares it (the
/// old `.host-rail-state.<class>` rules gave the same colors), so a phase reads the same on the rail as in the panel.
pub(crate) fn tone_ink(tone: Tone, palette: &Palette) -> Token {
    match tone {
        Tone::Connected => palette.ok,
        Tone::Advisory => palette.warn,
        Tone::Pending | Tone::Quiet => palette.fg_1,
        Tone::Attention => palette.danger_strong,
    }
}

/// One detail line (`.host-detail`, `.host-destination-detail`, `.host-remedy`): 12-pixel text, the remedy in the
/// ordinary ink and the rest in the quiet one. The sentence is the line's one labelled node for assistive technology;
/// this wrapper adds only the line's spacing and ink, which the sentence inherits.
fn detail_line(kind: Kind, line: HostSentence, palette: &Palette) -> AnyElement {
    let ink = match kind {
        Kind::Evidence => palette.fg_1,
        Kind::Remedy => palette.fg_0,
    };
    div()
        .pt(px(DETAIL_PAD_TOP))
        .px(px(DETAIL_PAD_X))
        .text_size(metrics::TEXT_SM)
        .line_height(px(DETAIL_LINE))
        .text_color(theme::color(ink))
        .child(line)
        .into_any_element()
}

/// A host dialog's error line (`.create-session-error`): `line`, which names the helm's or a host's words through the
/// sentence's host parts, at 12 pixels in the danger ink. Host actions use this because a refusal can include
/// the destination or a remote host's own diagnostic.
fn problem_line(line: HostSentence, palette: &Palette) -> AnyElement {
    div()
        .pt(px(2.))
        .px(px(14.))
        .pb(px(8.))
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(palette.danger))
        .child(line)
        .into_any_element()
}
