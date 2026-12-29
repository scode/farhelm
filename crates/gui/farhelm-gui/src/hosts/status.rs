//! What the host rail and the attention list read about each host, and the attention list's Always update: the update
//! badge, the work going on, setup, Update and uninstall warnings, and Always update's failed save with its Try again. This
//! module draws nothing; the sidebar draws the rail's marks and the attention list from it.
//!
//! `CONTRACT/hosts-ui.md` (the rail's badge, ring and warning mark, the Hosts control's `↑`, the attention list's
//! Always update) and R-6V03Q (when a warning shows and what clears it). Ported from the old app's `hosts/updates.rs`
//! (`classify`), `hosts/attention.rs` (`HostAttention`) and the Always update parts of `list/view.rs` and
//! `hosts/attention_list.rs`, at reference commit `24bc0580`. Here's the TLDR of its rules:
//!
//! - **The update badge** ([`update_badge`]) is a pure function of the pushed host entry, its retained run and whether
//!   work on it is in flight: the host's Update is available ([`update::available`]: a remote host with nothing
//!   running or in flight on it that does not run a newer Farhelm) and its phase says it runs an older build (optional)
//!   or speaks a lower protocol (required) ([`update::urgency`]). An available Update alone is not a badge: R-CCWQD
//!   says having one "does not itself mean the host needs an update". The inline `↑ Update` in Hosts uses the same
//!   two tests, so the badge and the button always agree.
//! - **Live work** ([`live`]) is derived, never stored: a setup, Update or uninstall run going on, with its step count
//!   and current step, or else the host's requests out in the operation store (a confirmed setup's submission, an
//!   Update's plan or confirmation) before any run shows.
//! - **The warning mark** ([`Warnings`]) remembers failures and uncertain outcomes while Hosts was closed. Setup
//!   and Update refusals count too. For uninstall only a run counts, since a refusal before it starts already has
//!   its own dialog or notice. Each mark lasts until Hosts opens ([`opened`]) or that action succeeds. Adopt
//!   also clears a failed uninstall while the helm still has that run (R-6V03Q). The row can explain a mark
//!   throughout the visit that acknowledges it, even if the helm has since replaced that run ([`detail_warnings`]).
//!   A completed run’s warning comes from the host and stays visible while Hosts is open.
//! - **Always update** ([`always_update`]) asks for the hosts the attention list shows, exactly as its Update all does
//!   ([`update::start_all`]), then turns on "Update remote hosts automatically" under the preference row's key, as the
//!   Settings switch saves it. The save waits until every Update asked for has its first planning answer
//!   ([`plans_asked`], [`plan_answered`]): turning the preference on starts automatic Updates in the helm, and one of
//!   those could otherwise claim a host before the user's own request for it (R-WG0C4). Meanwhile nothing holds the
//!   preference row's key, so other preferences save as usual, and a newer choice of this one drops the waiting save. A
//!   failed save leaves the updates running; [`auto_update_failed`] then says so while the preference still reads off,
//!   until a newer choice of that preference: a later Always update, its Try again ([`retry_auto_update`], which saves
//!   only the preference), or a press of the Settings switch ([`auto_update_chosen`]). An import that might have
//!   replaced the configuration also retires the error ([`clear_auto_update_failure`]). A save refused because
//!   another preference save is in flight counts as a failed save too.
//!
//! - **The notice for a message only Hosts shows** (R-1AZV3): a new host's setup that didn't start has no row and no
//!   avatar to mark, and the mark of a listed host covers setup, Update and uninstall, so it would be untrue for a refused
//!   Suspend or Remove. While Hosts is closed a window notice says that there is something to read there
//!   ([`announce`]). It goes when Hosts opens, when the message goes ([`settle_notices`]) or when the user chooses
//!   another command on that host ([`command_chosen`]). A result that raises the warning posts no notice, and a warning
//!   that already shows holds none back. When a launch blocks setup, Update or removal, Dismiss
//!   acknowledges the line. Once launches end, [`settle_launch_refusals`] clears acknowledged
//!   lines and changes the others to explain why the command didn't start.
//! - **A removal that outlasts its reply**. The operation store owns the line after the key is free.
//!   [`follow_removals`] watches for a failure while Hosts is closed too. That failure gets its own
//!   announcement even if the user has already dismissed the progress notice.
//!
//! ## What is kept, and for how long
//!
//! The unseen failures and uncertain outcomes, whether Hosts is open, and Always update's choice, waiting save and
//! failure live in one app global tagged with the operation store's entity id. Every read compares that id with the current
//! UI session's store, so a reset forgets all of it, as it forgets R-M8TK3's update dismissal, and as the old app's
//! reload did. A global rather than a field of the Hosts panel, because the completions of refused requests
//! ([`failed`]) and of Always update's save have no handle on the panel. The panel's store subscription follows the
//! pushed host progress into it ([`follow`]), whether or not Hosts shows; the sidebar tells the panel when it shows and
//! hides it, which is how this module knows whether Hosts is open.
//!
//! A run already failed when this UI session first sees it warns too (the old app's first read did the same), so after
//! a reset a failure the helm still retains warns again.
//!
//! ## Not ported
//!
//! R-NCQ3X has an uncertain first Add warn the host that registered for it, if one did; here a new host's setup refused
//! before the helm registered it has no host to warn and gets the window notice above, and a first Add whose run then
//! fails warns through the pushed progress like any setup. A destination or installation change has no warning of its
//! own (R-8TFXG: one "that leaves an Update outcome uncertain warns that same host entry"): an Update left uncertain
//! around such a change warns only through its own refusal, its run's failure, or its run's withdrawal. The old app's
//! revisions, which kept a late success from clearing a newer failure (`HostAttention`), are not ported: the pushed
//! progress arrives in order, so a completion clears a warning raised before it, even in the one case where that run
//! started before the refused request that raised it (a refusal because the host was busy with that very run).
//!
//! The rule for a run that ends unseen is not exact. The panel's store subscription may hand several pushed changes to
//! one follow, so a run's completion and a new run on the same host arriving together read as the first run ending
//! without a result, which warns. That takes a new run started right after a completion on the same host, which the
//! user rarely does.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use farhelm_proto::provisioning::{ProvisioningOperation, ProvisioningView, RunStatus};
use farhelm_proto::ui_channel::{Availability, Collection, HostView, PREFERENCES_KEY, Preferences};
use gpui::{App, Context, Subscription, Window};

use super::identity::row_name;
use super::progress;
use super::update;
pub use super::update::Urgency;
use super::{remove, setup};
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText};
use crate::notices::{self, HostCommand, HostMessage, Notice};
use crate::operations::{NotStarted, OpKey, Outcome, Tone, Work};
use crate::session;

/// What the attention list says under its heading after Always update's save failed, while the preference still reads
/// off ([`auto_update_failed`]): the old alert's words, before its Try again.
pub const AUTO_UPDATE_FAILED: &str =
    "Could not turn on automatic updates. Later updates will still wait for you.";

// ---- The update badge ------------------------------------------------------------------------------------------------

/// The rail badge's update test for `host`, given its retained run `progress` and whether work on it is in flight
/// (under `OpKey::host` for its id): its urgency when its Update is available and its phase says it is behind, `None`
/// otherwise. The port of the old `classify`; the attention list's Update rows and the Hosts control's `↑` use it too.
pub fn update_badge(
    host: &HostView,
    progress: Option<&ProvisioningView>,
    in_flight: bool,
) -> Option<Urgency> {
    update::urgency(&host.state).filter(|_| update::available(host, progress, in_flight))
}

// ---- Live work -------------------------------------------------------------------------------------------------------

/// What work is going on on a host, which decides the rail's ring and the attention list's working row and its verb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    /// A setup run, or a confirmed setup's submission out ("Setting up"). A rerun's probe is not yet a setup: nothing
    /// was confirmed, as the old app showed setup as working only once confirmed.
    Setup,
    /// An Update run, or its plan or confirming request out ("Updating").
    Update,
    /// An uninstall run ("Uninstalling").
    Uninstall,
}

impl Activity {
    /// The words for this work where they stand alone, the attention list's working rows' state: "Setting up",
    /// "Updating" or "Uninstalling" (R-7PNC1). The rail's avatar names it in the same words, lowercased
    /// inside its sentence, so both say the same thing about one host.
    pub fn verb(self) -> &'static str {
        match self {
            Activity::Setup => "Setting up",
            Activity::Update => "Updating",
            Activity::Uninstall => "Uninstalling",
        }
    }
}

/// A run's progress as the attention list's bar and step name show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Steps {
    /// Steps completed, unchanged, warned or failed.
    pub done: usize,
    /// Every step of the run; zero when the helm has not sent them yet, which the bar shows empty.
    pub total: usize,
    /// The running step's name, as host text.
    pub current: Option<HostText>,
}

/// The work going on on a host: what it is, and the run's steps once a run shows (`None` while only requests are out).
#[derive(Clone, Debug, PartialEq)]
pub struct Live {
    /// What the work is.
    pub activity: Activity,
    /// The running run's progress; `None` while only requests are out, which the attention list shows as a bar left
    /// empty and the plain verb.
    pub steps: Option<Steps>,
}

/// The work going on on a host whose retained run is `progress` and whose key has `in_flight` work: the run when one is
/// running, else a confirmed setup's submission or an Update's requests out (R-2CZJV: live work shows in preference to
/// a problem). `None` when the host is idle. R-7PNC1's working rows and R-X5SGW's rings are setup, Update and uninstall
/// only, so a rerun's probe, a removal and a host settings save are not live work.
pub fn live(progress: Option<&ProvisioningView>, in_flight: Option<Work>) -> Option<Live> {
    let running = progress.filter(|run| run.run_id.is_some() && run.status == RunStatus::Running);
    if let Some((run, operation)) = running.and_then(|run| Some((run, run.operation?))) {
        let (done, current) = progress::counts(run);
        let activity = match operation {
            ProvisioningOperation::Add => Activity::Setup,
            ProvisioningOperation::Update => Activity::Update,
            ProvisioningOperation::Uninstall => Activity::Uninstall,
        };
        return Some(Live {
            activity,
            steps: Some(Steps {
                done,
                total: run.steps.len(),
                current,
            }),
        });
    }
    // Exhaustive, so a new kind of work decides here whether a host shows it as working. An uninstall's requests are
    // not: its plan request asks for a question the user may still cancel, as a rerun's probe does, and its confirming
    // request is accepted with the run already pushed, which the branch above shows. Retry and Adopt start no run.
    let activity = match in_flight? {
        Work::Setup => Activity::Setup,
        Work::UpdateHost => Activity::Update,
        Work::UninstallHost
        | Work::RetryHost
        | Work::AdoptHost
        | Work::TakeOverHost { .. }
        | Work::Probe
        | Work::RemoveHost
        | Work::ForgetHost
        | Work::Save
        | Work::DeleteRecipe
        | Work::Rename
        | Work::Delete(_)
        | Work::Stop
        | Work::Replace
        | Work::Seen { .. }
        | Work::Restart
        | Work::TunnelOpen
        | Work::TunnelClose
        | Work::Launch
        | Work::Answer
        | Work::SendFeedback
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
        | Work::ImportConfig => return None,
    };
    Some(Live {
        activity,
        steps: None,
    })
}

// ---- One host, as the rail reads it ----------------------------------------------------------------------------------

/// Everything this module says about one host, read from the current UI session: what the rail's avatar and an
/// attention row need beside the host entry itself.
#[derive(Clone, Debug, PartialEq)]
pub struct HostStatus {
    /// The update badge ([`update_badge`]).
    pub update: Option<Urgency>,
    /// A waiting SSH question or a sign-in the user must start again.
    pub(crate) sign_in: Option<crate::sign_in::Status>,
    /// The work going on ([`live`]).
    pub live: Option<Live>,
    /// All the reasons for the warning mark, including ones a later run has displaced in Hosts.
    pub(crate) warnings: Warnings,
}

/// [`HostStatus`] for `host`, from the current store and operation store; everything off while the window is inert.
pub fn host_status(host: &HostView, cx: &App) -> HostStatus {
    let key = HostView::key(host.id);
    let in_flight = session::current_operations(cx)
        .and_then(|operations| operations.read(cx).in_flight(&OpKey::host(&key)));
    let store = session::current_store(cx);
    let progress = store
        .as_ref()
        .and_then(|store| store.read(cx).collections().get::<ProvisioningView>(&key));
    HostStatus {
        update: update_badge(host, progress, in_flight.is_some()),
        sign_in: crate::sign_in::status(host, cx),
        live: live(progress, in_flight),
        warnings: Warnings {
            persisted: persisted_warning(host),
            ..kept(cx)
                .map(|state| state.warnings(host.id))
                .unwrap_or_default()
        },
    }
}

// ---- The warning -----------------------------------------------------------------------------------------------------

/// Only these two actions warn on a refused request. Uninstall warns through pushed progress alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// The helm's `add` operation: a host's setup, or its rerun.
    Setup,
    Update,
}

/// Opening Hosts acknowledges failures. Only the helm can clear a
/// completed run's warning, so read it straight from the pushed host.
pub(super) fn persisted_warning(host: &HostView) -> Option<&'static str> {
    let warning = host
        .provisioning_warning
        .as_ref()
        .filter(|warning| !warning.dismissed)?;
    match warning.operation {
        ProvisioningOperation::Add => Some("Set up with a warning"),
        ProvisioningOperation::Update => Some("Updated with a warning"),
        ProvisioningOperation::Uninstall => None,
    }
}

/// The avatar and the attention list share the same words and order. Keep both uninstall outcomes since an
/// uncertain retry doesn't settle an earlier failure, and Adopt can clear a failure without settling uncertainty.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Warnings {
    pub(crate) uninstall_failed: bool,
    pub(crate) uninstall_unknown: bool,
    pub(crate) setup_or_update: bool,
    pub(crate) persisted: Option<&'static str>,
}

impl Warnings {
    /// Standalone labels, most important first. The avatar uses them mid-sentence.
    pub(crate) fn words(self) -> impl Iterator<Item = &'static str> {
        [
            self.uninstall_failed.then_some("Uninstall failed"),
            self.uninstall_unknown.then_some("Uninstall status unknown"),
            self.setup_or_update
                .then_some("Setup or update needs attention"),
            self.persisted,
        ]
        .into_iter()
        .flatten()
    }

    pub(crate) fn any(self) -> bool {
        self != Self::default()
    }
}

/// A host's retained run as last followed. What a change of the pushed progress is compared with, so that each
/// failure, completion or withdrawn run counts once.
#[derive(Clone, Debug, PartialEq)]
struct Observed {
    /// The helm's id for the run.
    run: String,
    operation: ProvisioningOperation,
    status: RunStatus,
}

/// What this module keeps about one host.
#[derive(Clone, Debug, Default, PartialEq)]
struct HostWarning {
    /// The host's run as last followed; `None` when the helm retains none for it, or before the first follow.
    last: Option<Observed>,
    /// Whether a setup warning shows.
    setup: bool,
    /// Whether an Update warning shows.
    update: bool,
    uninstall_failed: bool,
    uninstall_unknown: bool,
}

impl HostWarning {
    /// Combine setup and Update for display only. In Hosts the current failed run already has a heading and
    /// diagnostics, so omit that action's label there. An unknown uninstall is always a separate outcome.
    fn warnings(&self, shown_failure: Option<ProvisioningOperation>) -> Warnings {
        Warnings {
            setup_or_update: (self.setup && shown_failure != Some(ProvisioningOperation::Add))
                || (self.update && shown_failure != Some(ProvisioningOperation::Update)),
            uninstall_failed: self.uninstall_failed
                && shown_failure != Some(ProvisioningOperation::Uninstall),
            uninstall_unknown: self.uninstall_unknown,
            persisted: None,
        }
    }

    /// Each action clears only its own mark on success, even though Setup and Update share a label. A missing
    /// outcome means we lost track of the run before seeing how it ended.
    fn record(&mut self, operation: ProvisioningOperation, outcome: Option<RunStatus>) {
        match (operation, outcome) {
            (_, Some(RunStatus::Running)) => {}
            (ProvisioningOperation::Add, result) => {
                self.setup = result != Some(RunStatus::Completed)
            }
            (ProvisioningOperation::Update, result) => {
                self.update = result != Some(RunStatus::Completed)
            }
            (ProvisioningOperation::Uninstall, None) => self.uninstall_unknown = true,
            (ProvisioningOperation::Uninstall, Some(RunStatus::Failed)) => {
                self.uninstall_failed = true
            }
            (ProvisioningOperation::Uninstall, Some(RunStatus::Completed)) => {
                self.uninstall_failed = false;
                self.uninstall_unknown = false;
            }
        }
    }

    /// The helm now retains `now` for this host (`None`: no run), with `open` whether Hosts shows. Nothing happens when
    /// that is the run as last followed. Otherwise: a run last seen running that is no longer the retained run ended
    /// without the helm saying how, which warns its action; a run newly failed warns its action; a run newly completed
    /// clears its action's warning (a later run of the same action succeeded, or a setup recovery by discovery
    /// resolved the failed run). Warnings are raised only while Hosts is closed.
    fn follow(&mut self, now: Option<Observed>, open: bool) {
        let before = std::mem::replace(&mut self.last, now.clone());
        if before == now {
            return;
        }
        if let Some(before) = &before {
            if !open
                && before.status == RunStatus::Running
                && now.as_ref().is_none_or(|now| now.run != before.run)
            {
                self.record(before.operation, None);
            }
            // Adopt withdraws a retained failure with nothing in its place. A replacement run says nothing
            // about the old failure, even if that replacement is itself later withdrawn.
            if before.operation == ProvisioningOperation::Uninstall
                && before.status == RunStatus::Failed
                && now.is_none()
            {
                self.uninstall_failed = false;
            }
        }
        if let Some(now) = now
            && (!open || now.status == RunStatus::Completed)
        {
            self.record(now.operation, Some(now.status));
        }
    }
}

/// What this module keeps for one UI session. Pure, so its rules are tested without a window.
#[derive(Clone, Debug, Default, PartialEq)]
struct State {
    /// Whether Hosts shows: a failure then warns nothing, since the user sees it there.
    open: bool,
    /// Each host's warnings and last followed run, by registry id.
    hosts: HashMap<i64, HostWarning>,
    /// How many choices of "Update remote hosts automatically" this UI session made: each Always update, Try again
    /// and Settings press counts one. A failed save matters only while it is the newest choice.
    choice: u64,
    /// The choice whose save failed, if it was the newest when it failed.
    failed_save: Option<u64>,
    /// How many Updates asked for in this UI session have no first planning answer yet, those Update all still holds
    /// back included.
    planning: usize,
    /// The choice whose save waits for `planning` to reach zero. A newer choice drops it.
    waiting_save: Option<u64>,
}

impl State {
    /// `host`'s `action` failed or ended uncertainly: warn, unless Hosts shows.
    fn raise(&mut self, host: i64, action: Action) {
        if !self.open {
            let warning = self.hosts.entry(host).or_default();
            match action {
                Action::Setup => warning.setup = true,
                Action::Update => warning.update = true,
            }
        }
    }

    /// Acknowledge the marks immediately. Keep their reasons available to the row for this visit, since the
    /// helm retains only the latest run and it needn't be the one that sent the user here.
    fn opened(&mut self) {
        self.open = true;
    }

    /// Forget the acknowledged reasons, keeping the last observation so a retained failure can't warn again.
    fn closed(&mut self) {
        if !self.open {
            return;
        }
        self.open = false;
        for warning in self.hosts.values_mut() {
            *warning = HostWarning {
                last: warning.last.take(),
                ..Default::default()
            };
        }
    }

    /// Only unacknowledged warnings belong on the rail or in the attention list.
    fn warnings(&self, host: i64) -> Warnings {
        if self.open {
            return Warnings::default();
        }
        self.hosts
            .get(&host)
            .map(|warning| warning.warnings(None))
            .unwrap_or_default()
    }

    #[cfg(test)]
    fn warned(&self, host: i64) -> bool {
        self.warnings(host).any()
    }

    /// Follow the pushed host progress, with `runs` the collection's entries (each host's retained run) once it has
    /// been read, `listed` the hosts the registry lists once it has been read, and `auto_updates_on` the preference as
    /// pushed.
    ///
    /// Each entry is followed ([`HostWarning::follow`]). The helm leaves a host with no retained run out of the
    /// collection rather than listing it idle, and removes the entry when it withdraws a run, so a host followed with a
    /// run that has no entry now is followed as having none: that is how a withdrawn running run warns, and why the
    /// host's next run does not. A host the registry no longer lists is forgotten. The preference reading on retires
    /// Always update's failed save for good: someone chose it since, so the failure is no longer the newest choice even
    /// if the preference is turned off again.
    fn observe(
        &mut self,
        runs: Option<&[(i64, Option<Observed>)]>,
        listed: Option<&HashSet<i64>>,
        auto_updates_on: bool,
    ) {
        if let Some(runs) = runs {
            let open = self.open;
            let pushed: HashSet<i64> = runs.iter().map(|(host, _)| *host).collect();
            let withdrawn: Vec<i64> = self
                .hosts
                .iter()
                .filter(|(host, warning)| warning.last.is_some() && !pushed.contains(host))
                .map(|(host, _)| *host)
                .collect();
            let changes = runs
                .iter()
                .cloned()
                .chain(withdrawn.into_iter().map(|host| (host, None)));
            for (host, now) in changes {
                self.hosts.entry(host).or_default().follow(now, open);
            }
        }
        if let Some(listed) = listed {
            self.hosts.retain(|host, _| listed.contains(host));
        }
        if auto_updates_on {
            self.failed_save = None;
        }
    }

    /// A new choice of "Update remote hosts automatically": its number, which retires any earlier failed save and drops
    /// any earlier save still waiting.
    fn choose(&mut self) -> u64 {
        self.choice += 1;
        self.waiting_save = None;
        self.choice
    }

    /// The waiting save's choice, once no Update waits for its first planning answer. Taken, so each choice saves once.
    fn save_due(&mut self) -> Option<u64> {
        if self.planning > 0 {
            return None;
        }
        self.waiting_save.take()
    }

    /// The save of choice `choice` failed: keep it while it is the newest choice.
    fn save_failed(&mut self, choice: u64) {
        if choice == self.choice {
            self.failed_save = Some(choice);
        }
    }

    /// Whether the newest choice's save failed.
    fn save_error(&self) -> bool {
        self.failed_save == Some(self.choice)
    }
}

/// The rail and attention list observe status independently of progress and uninstall notices.
type Kept = super::SessionState<State>;

/// What is kept for the current UI session; `None` while the window is inert or when nothing was kept under it yet.
fn kept(cx: &App) -> Option<&State> {
    Kept::read(cx)
}

/// Apply `change` to the current UI session's state, starting it from empty when it was made under another session,
/// and store it only when it changed, so the global's observers redraw only then. Nothing while the window is inert.
fn change(cx: &mut App, change: impl FnOnce(&mut State)) {
    Kept::change(cx, change);
}

/// Tests read the mark independently of the connection and the update badge beside it.
#[cfg(test)]
pub fn warned(host: i64, cx: &App) -> bool {
    kept(cx).is_some_and(|state| state.warned(host))
}

/// Host `host`'s `action` was refused, or its request's reply cannot be used: warn its rail avatar unless Hosts shows.
/// Called from the completions that already show the refusal under the host's row or in the refusal dialog.
pub(crate) fn failed(host: i64, action: Action, cx: &mut App) {
    change(cx, |state| state.raise(host, action));
}

/// Hosts shows now. Acknowledge failures and uncertain outcomes. The notices that a message waits
/// there have done their work. The Hosts panel's `shown`.
pub(super) fn opened(cx: &mut App) {
    change(cx, State::opened);
    update_lines(LineEvent::Opened, cx);
    withdraw_where(|_, _, _| true, cx);
}

/// Whether Hosts shows now, so that a line drawn there is where the user sees it. `false` while the window is inert.
pub(super) fn hosts_show(cx: &App) -> bool {
    kept(cx).is_some_and(|state| state.open)
}

/// Hosts no longer shows. The Hosts panel's `hidden`.
pub(super) fn closed(cx: &mut App) {
    change(cx, State::closed);
    update_lines(LineEvent::Closed, cx);
    settle_dismissals(true, cx);
}

/// What brought the user to Hosts that the latest run can't explain. Keep only the labels for this visit.
/// Actual error messages and step diagnostics come from pushed progress alone.
pub(super) fn detail_warnings(
    host: i64,
    progress: Option<&ProvisioningView>,
    cx: &App,
) -> Warnings {
    kept(cx)
        .filter(|state| state.open)
        .and_then(|state| state.hosts.get(&host))
        .map(|warning| warning.warnings(super::offers::failed_operation(progress)))
        .unwrap_or_default()
}

/// Dismiss compares the exact list, so connection changes alone leave
/// the same refusal and retry button in place.
fn dismissible(host: &HostView) -> Option<&[String]> {
    host.provisioning_warning
        .as_ref()
        .filter(|warning| !warning.dismissed)
        .map(|warning| warning.warnings.as_slice())
}

/// A changed warning may already have reached us by the time the helm
/// refuses Dismiss. Keep the answer beside what the user can review now.
pub(super) fn dismissal_refused(id: i64, cx: &mut App) {
    if let Some(host) = super::listed(id, cx)
        && let Some(warnings) = dismissible(&host)
        && let Some(operations) = session::current_operations(cx)
    {
        let key = OpKey::dismiss_host_warning(&HostView::key(id));
        operations.update(cx, |operations, _| {
            operations.note_dismissal_warnings(&key, warnings)
        });
    }
    announce(About::Host(id), cx);
}

/// Retire the message with the warning so a later warning, even an
/// identical one, can't bring back a stale error. A clean Update may
/// have cleared the warning *before* the refusal arrived. In that case
/// keep the answer through the next visit to Hosts (R-97RYH), unless
/// another warning replaces it first.
fn settle_dismissals(leaving: bool, cx: &mut App) {
    let (Some(store), Some(operations)) =
        (session::current_store(cx), session::current_operations(cx))
    else {
        return;
    };
    let collections = store.read(cx).collections();
    if !matches!(
        collections
            .meta(Collection::Hosts)
            .map(|meta| &meta.availability),
        Some(Availability::Available)
    ) {
        return;
    }
    let stale: Vec<_> = operations
        .read(cx)
        .dismissal_failures()
        .filter(|(_, host, previous)| {
            collections.get::<HostView>(host).is_none_or(|host| {
                dismissible(host) != *previous || (leaving && previous.is_none())
            })
        })
        .map(|(key, _, _)| key.clone())
        .collect();
    if !stale.is_empty() {
        operations.update(cx, |operations, cx| {
            for key in &stale {
                operations.forget(key, cx);
            }
        });
    }
}

// ---- The notices for a message only Hosts shows ---------------------------------------------------------------------

/// What a message in Hosts concerns, which decides the window notice that leads to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum About {
    /// A host or sandbox that Hosts doesn't list yet, so nothing but the line at the top can say that adding it
    /// stopped.
    NewHost,
    /// The registered host with this id. The message is a line at the top or stands under the host's row.
    Host(i64),
    /// Update all, which is about no one host.
    AllHosts,
}

impl About {
    /// What `notice` leads to in Hosts, or `None` for a notice that isn't one of these.
    fn of(notice: &Notice) -> Option<About> {
        match notice {
            Notice::HostSetupNotStarted => Some(About::NewHost),
            Notice::HostCommand(command) => Some(About::Host(command.host())),
            Notice::UpdateAllNotStarted => Some(About::AllHosts),
            _ => None,
        }
    }

    /// A removal and an unrelated command can leave separate messages at the same time.
    /// Neither can keep the other’s banner alive. Ordinary messages still share one check. A host
    /// that is no longer listed has no row to lead to, so a line that still names it doesn't count.
    fn has_message(self, notice: &Notice, cx: &App) -> bool {
        if let Notice::HostCommand(command) = notice
            && command.message != HostMessage::Ordinary
        {
            let host = command.host();
            return super::listed(host, cx).is_some()
                && session::current_operations(cx).is_some_and(|operations| {
                    operations
                        .read(cx)
                        .removal_advertised(&OpKey::host(&HostView::key(host)))
                });
        }
        let under_the_row = match self {
            About::NewHost | About::AllHosts => false,
            About::Host(host) => {
                if super::listed(host, cx).is_none() {
                    return false;
                }
                let key = HostView::key(host);
                session::current_operations(cx).is_some_and(|operations| {
                    let operations = operations.read(cx);
                    operations.failure(&OpKey::host(&key)).is_some()
                        || operations
                            .failure(&OpKey::dismiss_host_warning(&key))
                            .is_some()
                })
            }
        };
        under_the_row || setup::has_line(self, cx) || remove::has_line(self, cx)
    }
}

/// The two panel slots replace their lines independently. Only a refusal due to a launch
/// changes when that launch ends, even if another refusal has exactly the same words.
pub(super) struct RefusalLine {
    store: gpui::EntityId,
    pub(super) about: About,
    /// The complete sentence for ordinary lines, the action including any host name for a launch.
    words: HostSentence,
    state: StateOfLine,
}

/// A notice can go away without the user seeing the line. Keep its post number
/// until an explicit dismissal or visit so a later report for the same host can't count.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StateOfLine {
    Ordinary,
    Waiting(Option<u64>),
    Seen,
    Past(Option<u64>),
    Reading,
}

/// Only explicit Dismiss counts as acknowledgement. Replacing or withdrawing
/// a notice on another command never sends a dismissal here.
#[derive(Clone, Copy)]
pub(super) enum LineEvent {
    Opened,
    Closed,
    Dismissed(u64),
    Unblocked,
}

impl RefusalLine {
    /// Post the notice and return the line with its post number. The caller must install
    /// the line through its panel's `show` before anything settles notices.
    pub(super) fn new(
        about: About,
        words: HostSentence,
        during_launch: bool,
        cx: &mut App,
    ) -> Option<Self> {
        let store = super::current_operations_id(cx)?;
        let post = post_message(about, HostMessage::Ordinary, cx);
        let state = if !during_launch {
            StateOfLine::Ordinary
        } else if !super::launch_in_flight(cx) {
            // The deferred Add host fallback can arrive after the launch finished.
            // Hosts hasn't shown this line yet, even if it's about to draw it.
            if hosts_show(cx) {
                StateOfLine::Reading
            } else {
                StateOfLine::Past(post)
            }
        } else if hosts_show(cx) {
            StateOfLine::Seen
        } else {
            StateOfLine::Waiting(post)
        };
        Some(Self {
            store,
            about,
            words,
            state,
        })
    }

    /// A reset leaves no line for the new session to show or acknowledge.
    pub(super) fn current(&self, cx: &App) -> bool {
        Some(self.store) == super::current_operations_id(cx)
    }

    /// Keep the typed host spans and element id through the change of tense.
    pub(super) fn sentence(&self) -> HostSentence {
        let words = self.words.clone();
        match self.state {
            StateOfLine::Ordinary => words,
            StateOfLine::Waiting(_) | StateOfLine::Seen => {
                words.text(format!(": {}", super::LAUNCH_IN_FLIGHT))
            }
            StateOfLine::Past(_) | StateOfLine::Reading => {
                words.text(": didn't start because a session was launching. Try again.")
            }
        }
    }

    /// Return the edit for the slot's owner to apply through its usual `show` path.
    /// Taking a mutable reference to the global would notify the panel on every store push,
    /// even when nothing changed. While blocked, acknowledgement takes effect at completion.
    /// Afterwards a visit lasts through close, but Dismiss takes effect immediately.
    pub(super) fn change(
        &self,
        event: LineEvent,
        cx: &App,
    ) -> Option<impl FnOnce(&mut Option<Self>) + use<>> {
        use LineEvent::*;
        use StateOfLine::*;
        if !self.current(cx) {
            return None;
        }
        let next = match (self.state, event) {
            (Waiting(_), Opened) => Some(Seen),
            (Waiting(Some(post)), Dismissed(id)) if post == id => Some(Seen),
            (Waiting(post), Unblocked) => Some(Past(post)),
            (Seen, Unblocked) => None,
            (Past(_), Opened) => Some(Reading),
            (Past(Some(post)), Dismissed(id)) if post == id => None,
            (Reading, Closed) => None,
            _ => return None,
        };
        Some(move |slot: &mut Option<Self>| {
            *slot = slot
                .take()
                .and_then(|line| next.map(|state| Self { state, ..line }));
        })
    }
}

fn update_lines(event: LineEvent, cx: &mut App) {
    setup::update_line(event, cx);
    remove::update_line(event, cx);
}

/// Finishing one operation can leave another launch, a wake or a pending
/// environment create. Only the same check that refused the command can release it.
pub(super) fn settle_launch_refusals(cx: &mut App) {
    if !super::launch_in_flight(cx) {
        update_lines(LineEvent::Unblocked, cx);
    }
}

/// A replacement can compare equal to the notice on screen. In that case the
/// old button must neither acknowledge the new line nor withdraw the new banner.
pub(crate) fn dismiss_notice(sequence: u64, notice: &Notice, cx: &mut App) {
    if !notices::posted_with_sequence(cx)
        .iter()
        .any(|(id, posted)| *id == sequence && posted == notice)
    {
        return;
    }
    notices::withdraw(notice.clone(), cx);
    update_lines(LineEvent::Dismissed(sequence), cx);
}

/// Hosts has a new message about `about` that shows nowhere else: post the notice that leads there, unless Hosts shows
/// or no longer lists the host. Call it after writing the message, since a notice without one is withdrawn
/// ([`settle_notices`]), and not for a result that raises the host's warning ([`failed`]), which announces itself.
pub(super) fn announce(about: About, cx: &mut App) {
    post_message(about, HostMessage::Ordinary, cx);
}

/// The banner points to Hosts for the reason. The post number lets a line track
/// whether this particular banner was dismissed before the line expired.
fn post_message(about: About, message: HostMessage, cx: &mut App) -> Option<u64> {
    if hosts_show(cx) {
        return None;
    }
    let notice = match about {
        About::NewHost => Notice::HostSetupNotStarted,
        About::AllHosts => Notice::UpdateAllNotStarted,
        About::Host(host) => {
            let view = super::listed(host, cx)?;
            let mut command = HostCommand::new(host, row_name(&view));
            command.message = message;
            Notice::HostCommand(Rc::new(command))
        }
    };
    notices::post_with_sequence(notice, cx)
}

/// Record the continuing reply even if the collection hasn't caught up. A host removed
/// before the reply has no message to show and mustn't leave a notice behind.
pub(super) fn removal_continues(
    host: i64,
    request: String,
    work: Work,
    words: HostText,
    cx: &mut App,
) {
    let Some(operations) = session::current_operations(cx) else {
        return;
    };
    let Some(view) = super::listed(host, cx) else {
        operations.update(cx, |operations, cx| {
            operations.forget(&OpKey::host(&HostView::key(host)), cx)
        });
        return;
    };
    operations.update(cx, |operations, cx| {
        operations.removal_continues(&view, request, work, words, cx);
    });
    announce_removal(host, cx);
}

/// The failure can precede the reply. Read the tone we actually put on the row.
fn announce_removal(host: i64, cx: &mut App) {
    let Some(operations) = session::current_operations(cx) else {
        return;
    };
    let Some(line) = operations
        .read(cx)
        .removal_line(&OpKey::host(&HostView::key(host)))
    else {
        return;
    };
    post_message(
        About::Host(host),
        if matches!(line.tone, Tone::Notice { .. }) {
            HostMessage::RemovalProgress
        } else {
            HostMessage::RemovalFailure
        },
        cx,
    );
}

/// A failed registry read keeps its last good values. Only a successful read can
/// establish that the removal finished or the host has gone.
fn follow_removals(cx: &mut App) {
    let (Some(store), Some(operations)) =
        (session::current_store(cx), session::current_operations(cx))
    else {
        return;
    };
    let changed = operations.update(cx, |operations, cx| {
        let collections = store.read(cx).collections();
        if !matches!(
            collections
                .meta(Collection::Hosts)
                .map(|meta| &meta.availability),
            Some(Availability::Available)
        ) {
            return Vec::new();
        }
        let hosts = collections.ordered::<HostView>();
        let reports: Vec<_> = hosts
            .iter()
            .map(|host| (host.id, host.removal_outcome.clone()))
            .collect();
        let listed: HashSet<_> = hosts.iter().map(|host| HostView::key(host.id)).collect();
        operations.retain_removals(|id| listed.contains(id), cx);
        reports
            .into_iter()
            .filter_map(|(id, report)| {
                operations
                    .follow_removal(id, report.as_ref(), cx)
                    .then_some(id)
            })
            .collect()
    });
    for host in changed {
        announce_removal(host, cx);
    }
}

/// Withdraw each notice once Hosts no longer has a message about what it is about. Called wherever a line at the top of
/// Hosts changes, on every change of the operation store, and on every change of the pushed store, which covers a host
/// that leaves the list and a reset: that drops the messages along with everything else from the helm.
pub(super) fn settle_notices(cx: &mut App) {
    withdraw_where(|about, notice, cx| !about.has_message(notice, cx), cx);
}

/// The user chose a command on `host`, from any surface: a notice about an earlier one has nothing left to say. Every
/// command calls it before it can refuse, so that its own refusal posts afresh. The menu's Settings doesn't, since it
/// starts nothing on the host.
pub(super) fn command_chosen(host: i64, cx: &mut App) {
    withdraw_where(|about, _, _| about == About::Host(host), cx);
}

/// Withdraw the notices that lead to Hosts and are about something `goes` picks.
fn withdraw_where(goes: impl Fn(About, &Notice, &App) -> bool, cx: &mut App) {
    for notice in notices::posted(cx) {
        if About::of(&notice).is_some_and(|about| goes(about, &notice, cx)) {
            notices::withdraw(notice, cx);
        }
    }
}

/// Follow the current store's host progress, host list and preferences ([`State::observe`]): the Hosts panel calls it
/// on every change of the store, whether or not Hosts shows.
pub(super) fn follow(cx: &mut App) {
    settle_dismissals(false, cx);
    follow_removals(cx);
    let Some(store) = session::current_store(cx) else {
        return;
    };
    let collections = store.read(cx).collections();
    let runs: Option<Vec<(i64, Option<Observed>)>> =
        collections.meta(Collection::HostProgress).map(|_| {
            collections
                .ordered::<ProvisioningView>()
                .into_iter()
                .map(|run| {
                    let observed = run
                        .run_id
                        .clone()
                        .zip(run.operation)
                        .map(|(id, operation)| Observed {
                            run: id,
                            operation,
                            status: run.status.clone(),
                        });
                    (run.host_id, observed)
                })
                .collect()
        });
    let listed: Option<HashSet<i64>> = collections.meta(Collection::Hosts).map(|_| {
        collections
            .ordered::<HostView>()
            .into_iter()
            .map(|host| host.id)
            .collect()
    });
    let on = auto_updates_on(cx);
    change(cx, |state| {
        state.observe(runs.as_deref(), listed.as_ref(), on)
    });
}

/// Redraw the observing view whenever what this module keeps changes (a warning raised or acknowledged, Always
/// update's save failing or retired), for as long as it holds the subscription: the global notifies no view by itself.
/// For the sidebar, which draws the rail and the attention list.
pub fn observe_changes<V: 'static>(cx: &mut Context<V>) -> Subscription {
    cx.observe_global::<Kept>(|_, cx| cx.notify())
}

// ---- Always update ---------------------------------------------------------------------------------------------------

/// Whether automatic remote-host updates are on, including before the helm pushes a preference row.
pub fn auto_updates_on(cx: &App) -> bool {
    session::current_store(cx).is_none_or(|store| {
        store
            .read(cx)
            .collections()
            .get::<Preferences>(PREFERENCES_KEY)
            .and_then(|preferences| preferences.auto_update_remote_hosts)
            != Some(false)
    })
}

/// The attention list's Always update, pressed with `mark` taken in its handler: Update every host of `hosts` (the
/// displayed Update rows) whose Update is available, as Update all does, then save the preference on once each has its
/// first planning answer (the module docs), at once when none is waiting for one. The save goes out even when a session
/// launch holds the updates back, which the Hosts panel's line reports as for Update all.
///
/// The choice is made at the press, not when the save goes out, so whatever the user chooses in between is newer.
pub fn always_update(hosts: &[i64], mark: Mark, window: &mut Window, cx: &mut App) {
    choose_auto_update(cx);
    update::start_all(hosts, mark, window, cx);
    save_when_planned(cx);
}

/// The Try again beside Always update's failure: save the preference on again, without asking for any Update. Updates
/// asked for elsewhere hold it back as they do Always update's own save.
pub fn retry_auto_update(cx: &mut App) {
    choose_auto_update(cx);
    save_when_planned(cx);
}

/// Choose automatic updates on, with the save waiting for [`save_when_planned`].
fn choose_auto_update(cx: &mut App) {
    change(cx, |state| state.waiting_save = Some(state.choose()));
}

/// `count` more Updates were asked for, each to be reported by one [`plan_answered`].
pub(super) fn plans_asked(count: usize, cx: &mut App) {
    change(cx, |state| state.planning += count);
}

/// One of those Updates has its first planning answer, of any kind, or will never be sent.
pub(super) fn plan_answered(cx: &mut App) {
    change(cx, |state| {
        state.planning = state.planning.saturating_sub(1)
    });
    save_when_planned(cx);
}

/// Send Always update's waiting save if no Update waits for its first planning answer any more.
fn save_when_planned(cx: &mut App) {
    let mut due = None;
    change(cx, |state| due = state.save_due());
    if let Some(choice) = due {
        save_auto_update(choice, cx);
    }
}

/// The user made a newer choice of "Update remote hosts automatically" than any earlier Always update, from the
/// Settings switch: an earlier failed save stops showing, and one still waiting is never sent.
pub(crate) fn auto_update_chosen(cx: &mut App) {
    change(cx, |state| {
        state.choose();
    });
}

/// A configuration import can preserve this machine's opt-out. Seeing the preference still off
/// doesn't tell us whether the old failure applies. Clear it on possible replacement without
/// making a new choice, which would also cancel a save waiting for host planning.
pub(crate) fn clear_auto_update_failure(cx: &mut App) {
    change(cx, |state| state.failed_save = None);
}

/// Whether the attention list shows Always update's failure ([`AUTO_UPDATE_FAILED`]) with its Try again: the newest
/// choice of the preference was an Always update or Try again whose save failed, and the preference still reads off. It
/// survives opening and closing Hosts. A reset or possible configuration replacement clears it.
pub fn auto_update_failed(cx: &App) -> bool {
    !auto_updates_on(cx) && kept(cx).is_some_and(State::save_error)
}

/// Save "Update remote hosts automatically" on, for the choice `choice`, under the preference row's key: as the
/// Settings switch saves it, and not retried. A refusal, or a start refused because another preference save holds the
/// key, records the failure for [`auto_update_failed`].
fn save_auto_update(choice: u64, cx: &mut App) {
    let Some(operations) = session::current_operations(cx) else {
        return;
    };
    let command = match crate::settings::auto_update_command() {
        Ok(command) => command,
        Err(error) => {
            tracing::debug!(?error, "automatic updates' preference not built");
            return;
        }
    };
    let started = operations.update(cx, |operations, cx| {
        operations.start(&OpKey::preferences(), command, cx, move |settled, cx| {
            if let Outcome::Refused(_) = settled.outcome {
                change(cx, |state| state.save_failed(choice));
            }
        })
    });
    match started {
        Ok(()) => {}
        Err(NotStarted::Busy(_)) => change(cx, |state| state.save_failed(choice)),
        Err(not_started) => tracing::debug!(?not_started, "automatic updates' preference not sent"),
    }
}
