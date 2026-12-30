//! Which actions a host offers: one pure function of what the helm pushed about the host, its retained provisioning
//! run, and whether work on it is in flight.
//!
//! Ported from the old app's `ProvisioningMenuState::offered` (`provisioning.rs`) and the parts of `hosts.rs` that
//! decided the menu's items (`host_menu_order`, `update_menu_item`) at reference commit `24bc0580`, and from the old
//! `HostKind` methods in `lib.rs`. The old function took a dozen facts, several of them about mechanisms the GPUI app
//! does not have; the settings-and-hosts goal (2026-11-14) asks for the derivation from current state alone:
//!
//! - The old "confirmation planning" (a setup probe out) and "update owned" (an Update's plan or submission out) are
//!   both work in flight under the host's key in the operation store, so they are one input, `in_flight`. Once the
//!   helm accepts a run (202) the run is already pushed as running, so the run itself covers the rest of what "update
//!   owned" used to track.
//! - The old "pending plan" (a setup confirmation on screen) is dropped: the open question's dialog holds the frozen
//!   plan and blocks the menu while it is open, so the menu never has to know about it.
//! - The automatic local setup and its `can_retry_local_setup` fact are dropped: the panel never installs a supervisor
//!   on the helm's own machine (R-8E43S), and the migration's orchestrator settled on 2026-11-14 that the
//!   local host without a supervisor offers no install.
//! - The `confirmation_may_open` output, which made Settings on every host wait for another host's confirmation, is
//!   dropped with the old modal queue it existed for. A host's own Settings still waits for that host's own work.
//! - A sandbox's or container's Suspend and Resume are offered here ([`Offers::lifecycle`]).
//!
//! The host menu ([`super::menu`]) renders only what this says; the rules are tested here, without a window. The menu
//! draws Retry ([`Offers::retry`]), which on a host whose machine's deletion failed deletes it again, and, for a
//! mismatched identity, Adopt ([`Offers::adopt`], [`adoptable`]), then the rerun of a failed setup on an SSH host or a
//! Tensorlake sandbox ([`HostKind::setup_rerun`]) and of a sandbox's unfinished one ([`setup_unfinished`]), the rerun
//! of a failed Update, Update (live, greyed on the helm's own machine, or the app's own check there in the installed
//! desktop app), Settings, Uninstall on an SSH host
//! ([`Offers::uninstall`]), and Remove on a host whose removal only forgets it ([`Offers::remove`]) or Delete sandbox
//! or Delete container on one whose removal deletes its machine ([`Offers::delete`]); the inline Update and Update all
//! ask the panel's own offer (`super::update::available`), which never includes the app's check.

use farhelm_input_mapping::Platform;
use farhelm_proto::LifecycleDirection;
use farhelm_proto::ProviderKind;
use farhelm_proto::http::LOCAL_SUPERVISOR_NOT_RUNNING;
use farhelm_proto::provisioning::{ProvisioningOperation, ProvisioningView, RunStatus};
use farhelm_proto::ui_channel::{HostStateView, HostView, RetryProbe};

#[cfg(test)]
mod tests;

/// A host's kind, from the wire word in [`HostView::kind`]. Every per-kind decision is an exhaustive method here, so a
/// kind added later has to decide each of them rather than inherit whatever a shared branch does.
///
/// A word this build does not know is [`HostKind::Unrecognized`], which gets no verbs this build cannot vouch for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HostKind {
    /// The helm's own machine, the one reserved row.
    Local,
    /// A registered SSH destination.
    Ssh,
    /// A Tensorlake sandbox.
    Tensorlake,
    /// A container Farhelm created.
    Podman,
    /// A kind this build does not know.
    Unrecognized,
}

impl HostKind {
    /// The kind of `host`.
    pub(crate) fn of(host: &HostView) -> HostKind {
        match host.kind.as_str() {
            "local" => HostKind::Local,
            "ssh" => HostKind::Ssh,
            "tensorlake" => HostKind::Tensorlake,
            "podman" => HostKind::Podman,
            _ => HostKind::Unrecognized,
        }
    }

    /// Whether the host offers provisioning actions (Update, a rerun) at all. The helm's own machine does, but its
    /// Update is greyed ([`HostKind::updates_from_panel`]); only an unrecognized kind is offered nothing.
    pub(crate) fn offers_provisioning_actions(self) -> bool {
        match self {
            HostKind::Local | HostKind::Ssh | HostKind::Tensorlake | HostKind::Podman => true,
            HostKind::Unrecognized => false,
        }
    }

    /// Whether the panel's Update can update this host: the GUI's side of the helm's own rule. The helm refuses to
    /// update its own machine, which is updated outside the panel (the installer again on macOS, a newer install on
    /// Linux), so that row's Update is shown greyed and never sends anything (R-TSR6T).
    pub(crate) fn updates_from_panel(self) -> bool {
        match self {
            HostKind::Ssh | HostKind::Tensorlake | HostKind::Podman => true,
            HostKind::Local | HostKind::Unrecognized => false,
        }
    }

    /// Whether removing the host only forgets its entry, which the menu's Remove does: an SSH host, whose supervisor and
    /// sessions keep running (R-NJ35R). Removing a Tensorlake host deletes its sandbox and removing a
    /// container host deletes its container, so theirs is a different command with its own question
    /// ([`HostKind::provider`], Delete sandbox or Delete container). The helm's own machine is never removed.
    pub(crate) fn removal_only_forgets(self) -> bool {
        match self {
            HostKind::Ssh => true,
            HostKind::Local | HostKind::Tensorlake | HostKind::Podman | HostKind::Unrecognized => {
                false
            }
        }
    }

    /// The disposable-environment provider whose machine the host is: removing the host deletes that machine, which the
    /// menu offers as the provider's own command (Delete sandbox, Delete container) with a question that always asks,
    /// and the GUI words the host's machine in that provider's terms (`crate::environment_ui::ProviderUi`). `None` for
    /// a host whose removal deletes nothing, and for a kind this build does not know, which gets no command that
    /// deletes a machine.
    pub(crate) fn provider(self) -> Option<ProviderKind> {
        match self {
            HostKind::Tensorlake => Some(ProviderKind::Tensorlake),
            HostKind::Podman => Some(ProviderKind::Podman),
            HostKind::Local | HostKind::Ssh | HostKind::Unrecognized => None,
        }
    }

    /// Whether the host is one of this helm's Tensorlake sandboxes, so a host of this kind coming or going changes which
    /// sandboxes the helm owns, and Settings → Tensorlake reads its list of Sandboxes not on this helm again.
    pub(crate) fn is_a_tensorlake_sandbox(self) -> bool {
        match self {
            HostKind::Tensorlake => true,
            HostKind::Local | HostKind::Ssh | HostKind::Podman | HostKind::Unrecognized => false,
        }
    }

    /// Whether the host can hold containers, so Settings → Containers lists it: the helm's own machine and an SSH host,
    /// the GUI's side of the helm's `can_host_environments`. A sandbox or a container cannot, and a kind this build
    /// does not know is not assumed to.
    pub(crate) fn holds_containers(self) -> bool {
        match self {
            HostKind::Local | HostKind::Ssh => true,
            HostKind::Tensorlake | HostKind::Podman | HostKind::Unrecognized => false,
        }
    }

    /// Whether the desktop app's own updater updates this host: the helm's own machine, which in the desktop app is the
    /// machine the app runs on, so a newer release the app installs is that machine's update (R-TSR6T: "in the
    /// installed desktop app the local row always offers Update, and choosing it checks for a newer release and
    /// installs it").
    pub(crate) fn updates_with_the_app(self) -> bool {
        match self {
            HostKind::Local => true,
            HostKind::Ssh | HostKind::Tensorlake | HostKind::Podman | HostKind::Unrecognized => {
                false
            }
        }
    }

    /// Whether the panel's Uninstall removes Farhelm from the host: an SSH host only (R-GW9SV, R-KA1G1). The helm's
    /// own machine is uninstalled with `farhelm uninstall` there, and a Tensorlake sandbox or a container goes with its
    /// machine (Delete sandbox); the helm refuses an uninstall plan for each of those, and the menu offers none.
    pub(crate) fn uninstalls_from_panel(self) -> bool {
        match self {
            HostKind::Ssh => true,
            HostKind::Local | HostKind::Tensorlake | HostKind::Podman | HostKind::Unrecognized => {
                false
            }
        }
    }

    /// Whether the host's supervisor is the one the desktop app starts on its own machine when it opens, rather than
    /// one the panel provisions over SSH.
    pub(crate) fn starts_with_the_app(self) -> bool {
        match self {
            HostKind::Local => true,
            HostKind::Ssh | HostKind::Tensorlake | HostKind::Podman | HostKind::Unrecognized => {
                false
            }
        }
    }

    /// How the menu's Re-run runs the host's failed or unfinished setup again ([`super::setup::rerun`]), or `None` where it cannot:
    /// an SSH host probes its registered destination. Environment hosts
    /// support this recovery wherever the provider offers host setup, even
    /// if the original host was created for a session.
    pub(crate) fn setup_rerun(self) -> Option<SetupRerun> {
        match self {
            HostKind::Ssh => Some(SetupRerun::Ssh),
            HostKind::Tensorlake | HostKind::Podman => self
                .provider()
                .and_then(crate::environment_ui::StandaloneUi::for_provider)
                .map(SetupRerun::Environment),
            HostKind::Local | HostKind::Unrecognized => None,
        }
    }

    /// Whether the host's SSH destination can be changed in its settings: only a registered SSH host has one the user
    /// chose. The helm's own machine has none, and a sandbox's or a container's address is Farhelm's to manage.
    pub(crate) fn edits_destination(self) -> bool {
        match self {
            HostKind::Ssh => true,
            HostKind::Local | HostKind::Tensorlake | HostKind::Podman | HostKind::Unrecognized => {
                false
            }
        }
    }

    /// Whether the host's settings offer a Credentials section of its own (a GitHub token and Claude Code's and Codex's
    /// None or API endpoint, from Settings → Credentials): an ordinary SSH host only. The helm's own machine never has
    /// credentials delivered to it, and a sandbox's or a container's come from its recipe, so neither has choices of its
    /// own to make; a kind this build does not know is not assumed to. The helm sends [`HostView::credentials`] for
    /// exactly the hosts that have them, but this is the GUI's own gate, decided per kind like every other offer.
    pub(crate) fn offers_credentials(self) -> bool {
        match self {
            HostKind::Ssh => true,
            HostKind::Local | HostKind::Tensorlake | HostKind::Podman | HostKind::Unrecognized => {
                false
            }
        }
    }

    /// Whether to show a separate tunnel editor in Host settings (R-35CEX).
    pub(crate) fn offers_tunnels(self) -> bool {
        match self {
            HostKind::Ssh => true,
            HostKind::Local | HostKind::Tensorlake | HostKind::Podman | HostKind::Unrecognized => {
                false
            }
        }
    }

    /// Whether the host has an identity mark the user can choose (its icon and color): every kind this build knows.
    /// A kind it does not know draws no mark, so its settings offer none to choose.
    pub(crate) fn supports_appearance(self) -> bool {
        match self {
            HostKind::Local | HostKind::Ssh | HostKind::Tensorlake | HostKind::Podman => true,
            HostKind::Unrecognized => false,
        }
    }

    /// Where the host is, as its identity mark names it (`Local`, `Remote`, or a sandbox's or container's own word), or
    /// `None` for a kind this build cannot place, which the old row drew no mark for. A sandbox or container is its
    /// provider's environment ([`HostKind::provider`]), so its mark takes the provider's word, as the session rows in
    /// it do, rather than `Remote` and its "reached over SSH", which says nothing true of a container on this machine.
    pub(crate) fn locality(self) -> Option<Locality> {
        match self {
            HostKind::Local => Some(Locality::Local),
            HostKind::Ssh => Some(Locality::Remote),
            HostKind::Tensorlake => Some(Locality::Environment(ProviderKind::Tensorlake)),
            HostKind::Podman => Some(Locality::Environment(ProviderKind::Podman)),
            HostKind::Unrecognized => None,
        }
    }
}

/// Where a host is, for its identity mark's word and hover help.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Locality {
    /// The helm's own machine.
    Local,
    /// A machine of the user's, reached over SSH.
    Remote,
    /// A provider's disposable environment: its words are the provider's (`crate::environment_ui::ProviderUi`).
    Environment(ProviderKind),
}

/// Whether `host` is the helm's own machine with no supervisor running there: the state R-8E43S answers by
/// telling the user to reopen Farhelm, rather than with an install, and in which the row offers no Update.
pub(crate) fn needs_app_supervisor(host: &HostView) -> bool {
    HostKind::of(host).starts_with_the_app()
        && matches!(
            &host.state,
            HostStateView::Unreachable { cause, .. } if cause == LOCAL_SUPERVISOR_NOT_RUNNING
        )
}

/// Whether the host runs a newer Farhelm than the helm: connected with a build the helm calls newer, or refused at the
/// handshake with the higher protocol. Such a host reads "Too new" and is never offered Update, which would install
/// the helm's older build over it (R-V0PFN: Update never downgrades a host).
pub(crate) fn runs_newer_version(state: &HostStateView) -> bool {
    match state {
        HostStateView::Connected { newer_version, .. } => *newer_version,
        HostStateView::VersionSkew {
            peer_protocol,
            our_protocol,
            ..
        } => peer_protocol > our_protocol,
        HostStateView::Connecting { .. }
        | HostStateView::Unreachable { .. }
        | HostStateView::SignInNeeded
        | HostStateView::IdentityMismatch { .. }
        | HostStateView::OwnedElsewhere { .. }
        | HostStateView::IdentityUnverified { .. }
        | HostStateView::Duplicate { .. }
        | HostStateView::EnvironmentChanging { .. }
        | HostStateView::Suspended { .. }
        | HostStateView::Stopped { .. }
        | HostStateView::Retired { .. }
        | HostStateView::Deleting { .. } => false,
    }
}

/// The operation of the host's retained run when that run failed: what a rerun would repeat.
pub(crate) fn failed_operation(
    progress: Option<&ProvisioningView>,
) -> Option<ProvisioningOperation> {
    progress
        .filter(|run| run.run_id.is_some() && run.status == RunStatus::Failed)
        .and_then(|run| run.operation)
}

/// Whether `host` is a sandbox or container whose first setup never recorded where Farhelm is installed. The helm says
/// so from the stored host, so it is known after a restart too, when the failed or interrupted run is gone (R-RHMWC).
pub(crate) fn setup_unfinished(host: &HostView) -> bool {
    host.environment
        .as_ref()
        .is_some_and(|environment| environment.setup_unfinished)
}

/// Whether the host has a provisioning run going on now.
pub(crate) fn run_active(progress: Option<&ProvisioningView>) -> bool {
    progress.is_some_and(|run| run.run_id.is_some() && run.status == RunStatus::Running)
}

/// What the host's actions menu offers, and which of its offers can be chosen now. The menu lists them in the old order
/// (Retry, Suspend or Resume, Adopt, a rerun, Update, Settings, then Uninstall and Remove behind a separator); an
/// absent offer leaves no gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Offers {
    /// Settings is always offered: every host has its permissions, whatever else its dialog lets the user change.
    /// `false` while the host has work in flight or a run going on, so a host's settings never change under its own
    /// running setup or Update.
    pub(crate) settings_enabled: bool,
    /// The rerun of the host's failed or unfinished setup, or of its failed Update, if one is offered, and whether it
    /// can be chosen now: a failed Update on the helm's own machine is offered greyed, like that machine's Update, since
    /// the panel cannot update it.
    pub(crate) rerun: Option<(Rerun, bool)>,
    /// Update, if offered: live, or greyed with the reason on the helm's own machine.
    pub(crate) update: Option<Update>,
    /// Remove, which forgets the host, offered only where removing it does nothing more
    /// ([`HostKind::removal_only_forgets`]: a sandbox's or a container's removal deletes the machine and will be an
    /// offer of its own): `Some(true)` when it can be chosen now, `Some(false)` while the host is
    /// busy with work in flight or a run.
    pub(crate) remove: Option<bool>,
    /// The provider's command that deletes the host's machine (Delete sandbox, Delete container), offered on a host
    /// whose removal deletes it ([`HostKind::provider`]) in every phase but a deletion under way, with whether it can
    /// be chosen now: `false` while the host is busy. A deletion that failed offers it again beside Retry.
    pub(crate) delete: Option<(ProviderKind, bool)>,
    /// Suspend or Resume, on a sandbox or container ([`HostKind::provider`]) in every phase but its deletion, as the
    /// old menu offered them: Resume where it is suspended, stopped, or between states (the old row's
    /// `offers_resume`), Suspend otherwise, an unreachable one included. With whether it can be chosen now: `false`
    /// while the host is busy or its change is under way, as the old item was disabled then. The menu draws both, the
    /// row's inline Resume only Resume (`super::lifecycle`).
    pub(crate) lifecycle: Option<(Lifecycle, bool)>,
    /// Uninstall, which removes Farhelm from the host, offered only where the panel uninstalls
    /// ([`HostKind::uninstalls_from_panel`]): `Some(true)` when it can be chosen now, `Some(false)` while the host is
    /// busy. A failed uninstall is continued by choosing it again, so a failed run leaves it available.
    pub(crate) uninstall: Option<bool>,
    /// Retry, which asks the helm to try the host's connection again now, on every kind of host (the helm's retry does
    /// not depend on the kind, and the old menu offered it on every row) and in every phase but a machine's deletion
    /// under way; on a host whose machine's deletion failed it deletes the machine again instead, as the old Retry did
    /// (`super::remedies`). An outstanding user probe keeps Retry unavailable beyond the command's reply.
    /// Use `retry_blocked` for the reason, including a pending launch.
    pub(crate) retry: Option<bool>,
    /// Adopt, offered only while the host reports an identity other than the recorded one ([`adoptable`]):
    /// `Some(true)` when it can be chosen now, `Some(false)` while the host is busy. Which identity it adopts is the
    /// menu's to freeze from the state it drew.
    pub(crate) adopt: Option<bool>,
}

impl Offers {
    /// Name the work that holds the host's commands, including Try now on the session card.
    /// Settings waits for exactly that work (`in_flight` or `run_active`). Only some of it
    /// has a name in the progress display, e.g. a save has no provisioning step.
    pub(super) fn busy_reason(&self, host: &HostView, cx: &gpui::App) -> Option<&'static str> {
        use super::status::{Activity, live};
        if self.settings_enabled {
            return None;
        }
        let key = HostView::key(host.id);
        let store = crate::session::current_store(cx);
        let progress = store
            .as_ref()
            .and_then(|store| store.read(cx).collections().get(&key));
        let work = crate::session::current_operations(cx).and_then(|ops| {
            ops.read(cx)
                .in_flight(&crate::operations::OpKey::host(&key))
        });
        Some(match live(progress, work).map(|live| live.activity) {
            Some(Activity::Setup) => "Available when setup finishes",
            Some(Activity::Update) => "Available when the update finishes",
            Some(Activity::Uninstall) => "Unavailable while uninstalling",
            None => super::HOST_WORK_PENDING,
        })
    }

    /// Both Try now and Retry wait for the same work. The retry request itself settles as
    /// soon as the helm starts dialing, so the operation key alone can't protect the attempt.
    /// Keep an existing reason when a launch starts elsewhere (R-X9EF2).
    pub(crate) fn retry_blocked(&self, host: &HostView, cx: &gpui::App) -> Option<&'static str> {
        if host.retry_probe == Some(RetryProbe::Running) {
            Some("Already trying to connect to this host")
        } else if self.retry != Some(true) {
            self.busy_reason(host, cx)
                .or(Some(super::HOST_WORK_PENDING))
        } else {
            super::launch_in_flight(cx).then_some(crate::session_list::menu::LAUNCH_PENDING)
        }
    }
}

/// The identity an Adopt would accept: the one a mismatched host reports, raw, exactly as the helm compares it, and
/// `None` in every other phase. An unverified host reports no identity, so there is nothing to adopt there, and the
/// helm refuses the verb (R-NEN0F: the helm "asks whether to adopt the new host or fix the destination").
/// Ported from the old app's `adoptable`.
pub(crate) fn adoptable(state: &HostStateView) -> Option<&str> {
    match state {
        HostStateView::IdentityMismatch { reported, .. } => Some(reported),
        HostStateView::Connecting { .. }
        | HostStateView::Unreachable { .. }
        | HostStateView::SignInNeeded
        | HostStateView::Connected { .. }
        | HostStateView::VersionSkew { .. }
        | HostStateView::OwnedElsewhere { .. }
        | HostStateView::IdentityUnverified { .. }
        | HostStateView::Duplicate { .. }
        | HostStateView::EnvironmentChanging { .. }
        | HostStateView::Suspended { .. }
        | HostStateView::Stopped { .. }
        | HostStateView::Retired { .. }
        | HostStateView::Deleting { .. } => None,
    }
}

/// How a failed or unfinished setup is run again ([`HostKind::setup_rerun`]): what the rerun's probe asks the helm, and
/// what kind of plan comes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SetupRerun {
    /// Probe the host's registered SSH destination; a plan is the setup confirmation's ("Set up host").
    Ssh,
    /// Reuse the provider's creation question and skip policy. The helm
    /// looks up the original ownership even for a session's host.
    Environment(crate::environment_ui::StandaloneUi),
}

/// The provider lifecycle command a sandbox's or container's row offers ([`Offers::lifecycle`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lifecycle {
    /// Freeze a machine, asked first unless its activity is known (`super::lifecycle`).
    Suspend,
    /// Resume a suspended or stopped machine, never asked first.
    Resume,
}

impl Lifecycle {
    /// What the row says while this request is out, the words of the pushed phase that follows it
    /// ([`super::identity::phase::changing_words`]): "Suspending…" or "Resuming…".
    pub(crate) fn pending_words(self) -> &'static str {
        super::identity::phase::changing_words(match self {
            Lifecycle::Suspend => LifecycleDirection::Suspending,
            Lifecycle::Resume => LifecycleDirection::Resuming,
        })
    }
}

/// The change that blocks lifecycle commands, retaining the distinction
/// between starting a stopped machine and resuming one. Retry can observe
/// suspension while the ownership refusal still takes precedence.
pub(crate) fn lifecycle_change(state: &HostStateView) -> Option<(LifecycleDirection, bool)> {
    match state {
        HostStateView::EnvironmentChanging {
            direction,
            starting,
            ..
        } => Some((*direction, *starting)),
        HostStateView::OwnedElsewhere {
            suspending_observed_at: Some(_),
            ..
        } => Some((LifecycleDirection::Suspending, false)),
        _ => None,
    }
}

/// Both kinds of observation in [`lifecycle_change`] block competing commands.
pub(crate) fn lifecycle_changing(state: &HostStateView) -> bool {
    lifecycle_change(state).is_some()
}

/// The provider lifecycle command `host` offers in its phase, whatever is in flight on it: Resume where it is
/// [`resumable`] or between states, and Suspend on the other provider phases that allow it. The Hosts panel checks the
/// offer again before asking and before sending, since the phase can change during the activity read or confirmation.
pub(super) fn lifecycle_of(host: &HostView) -> Option<Lifecycle> {
    HostKind::of(host).provider()?;
    match &host.state {
        // Any deletion, a failed one included, unlike `deleting` in [`offers`], which is a deletion under way only:
        // the old menu withheld Suspend and Resume on every deletion, so Retry or Delete is a failed one's only remedy.
        HostStateView::Deleting { .. } => None,
        state if lifecycle_changing(state) || resumable(state) => Some(Lifecycle::Resume),
        _ => Some(Lifecycle::Suspend),
    }
}

/// Whether a machine in `state` is resumable: suspended or stopped. A stopped container needs no Farhelm connection on
/// its container host (R-3B3G0, R-JXX48): Podman reported it stopped, and Podman starts it.
/// The one predicate for both surfaces: a session's control reads it too
/// (`crate::session_list::environment::Environment::resumable`), though the two offer different things around it.
pub(crate) fn resumable(state: &HostStateView) -> bool {
    matches!(
        state,
        HostStateView::Suspended { .. } | HostStateView::Stopped { .. }
    )
}

/// What a rerun repeats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rerun {
    /// The host's setup (the helm's `add` operation): one whose run failed, or one that never finished and may have no
    /// run left to show for it ([`setup_unfinished`]).
    Setup,
    /// The host's Update.
    Update,
}

impl Rerun {
    /// The menu item's description line. A setup is not called failed here: one that Farhelm's own restart cut short is
    /// offered too, with no failed run on screen.
    pub(crate) fn description(self) -> &'static str {
        match self {
            Rerun::Setup => "Run this host's setup again",
            Rerun::Update => "Try the failed update again",
        }
    }
}

/// How the Update item is offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Update {
    /// The panel can update the host.
    Available,
    /// The host is the helm's own machine: the item shows, greyed, and choosing it sends nothing (R-TSR6T).
    Greyed,
    /// The host is the helm's own machine in a desktop app whose updater runs: choosing it asks that updater to check
    /// for a newer release and install it, and sends nothing to the helm ([`menu_offers`]).
    CheckForRelease,
}

impl Update {
    /// Whether choosing the item does something: the panel's Update and the app's check do; the greyed item, which
    /// takes no click, does not. The menu draws an item that cannot act greyed and never starts focus on it.
    pub(crate) fn acts(self) -> bool {
        match self {
            Update::Available | Update::CheckForRelease => true,
            Update::Greyed => false,
        }
    }

    /// The item's description line: what Update does, or for the greyed item how this machine is updated instead on
    /// `platform` (the build's own, [`crate::actions::THIS_PLATFORM`], which tests vary). macOS has a desktop installer
    /// to run again; Linux has none, so there the line says to install a newer Farhelm, as the migration's orchestrator
    /// decided on 2026-11-17 (R-TSR6T).
    ///
    /// A connection tells us Farhelm is installed. Its build may have no comparable version,
    /// so say reinstall without promising a particular version difference unless the helm knows.
    pub(crate) fn description(self, platform: Platform, state: &HostStateView) -> &'static str {
        match (self, platform) {
            (Update::Available, _) if super::identity::phase::remote_supervisor_stopped(state) => {
                "Install and start Farhelm"
            }
            (Update::Available, _) if super::update::urgency(state).is_some() => {
                "Install the newer Farhelm version"
            }
            (Update::Available, _) if matches!(state, HostStateView::Connected { .. }) => {
                "Reinstall Farhelm on this host"
            }
            (Update::Available, _) => "Install this version of Farhelm",
            (Update::Greyed, Platform::Mac) => "Run the installer again to update this machine",
            (Update::Greyed, Platform::Linux) => {
                "Install a newer Farhelm on this machine to update it"
            }
            (Update::CheckForRelease, _) => "Check for a newer Farhelm and install it",
        }
    }

    /// The item's hover help: what choosing it does, or for the greyed item the same platform's way to update this
    /// machine as [`Update::description`] gives.
    pub(crate) fn help(self, platform: Platform) -> &'static str {
        match (self, platform) {
            (Update::Available, _) => {
                "Install or reinstall this app's version of Farhelm and start it on this host. The supervisor may restart. Sessions keep running."
            }
            (Update::Greyed, Platform::Mac) => {
                "Update: run the installer again to update this machine"
            }
            (Update::Greyed, Platform::Linux) => {
                "Update: install a newer Farhelm on this machine to update it"
            }
            (Update::CheckForRelease, _) => {
                "Update: check for a newer Farhelm release and install it"
            }
        }
    }
}

/// What `host`'s menu offers, given its retained run `progress` (`None` when the helm retains no run for it) and
/// whether work on it is in flight in the operation store (`in_flight`, under `OpKey::host` for its id).
///
/// Both Rerun and Update require a kind that offers provisioning. Withhold both when another helm owns the host,
/// its machine is being deleted or deletion failed, or its environment is suspended, stopped or changing state.
/// A retained failure doesn't override the helm's lifecycle check (R-C4QBW).
///
/// - **Rerun** of the failed run's operation, unless work is in flight or the Update would downgrade Farhelm.
///   A failed uninstall is continued by its own item, never rerun.
///   A sandbox or container whose setup never finished ([`setup_unfinished`]) is offered the setup rerun with no
///   failed run too, unless a run is going on. The menu then drops it for a kind with no setup of its own to run again.
///   The rerun of a failed Update is greyed where the panel cannot update the host (the helm's own machine), as the old
///   menu greyed it; the helm refuses that Update before any run exists, so only a run an older helm retained can get
///   here.
/// - **Update** when nothing runs or is in flight, the host is not the helm's own machine waiting for the app to start
///   its supervisor, and it does not run a newer Farhelm. Never while its setup is unfinished: the helm could only
///   refuse it. On the helm's own machine it is [`Update::Greyed`] wherever it would otherwise be offered.
/// - **Settings** always, chosen only while the host is idle.
/// - **Uninstall** for a kind the panel uninstalls, chosen only while the host is idle; after a failed uninstall too,
///   since choosing it again is how that run is continued.
/// - **Remove** for a kind whose removal only forgets the host, and **Delete sandbox** or **Delete container** for one
///   whose removal deletes its machine, except while that deletion is under way, each chosen only while the host is
///   idle.
/// - **Retry** in every phase of every kind but a deletion under way, and **Adopt** only for a mismatched identity,
///   both chosen only while the host is idle. The old menu offered Retry "in every phase, like the button it replaces",
///   and on a failed deletion its Retry deleted again.
/// - **Resume** on a sandbox or container that is suspended, stopped, or between states ([`resumable`], the old row's
///   `offers_resume`), chosen only while the host is idle and its change is not running; **Suspend** on one in any
///   other phase but a deletion, an unreachable one included, chosen only while the host is idle ([`lifecycle_of`]).
pub(crate) fn offers(
    host: &HostView,
    progress: Option<&ProvisioningView>,
    in_flight: bool,
) -> Offers {
    let kind = HostKind::of(host);
    let owned_elsewhere = matches!(host.state, HostStateView::OwnedElsewhere { .. });
    let changing = lifecycle_changing(&host.state);
    let provisioning_allowed = kind.offers_provisioning_actions()
        && !owned_elsewhere
        && !changing
        && !matches!(
            host.state,
            HostStateView::Suspended { .. } | HostStateView::Stopped { .. }
        );
    let too_new = runs_newer_version(&host.state);
    let running = run_active(progress);
    let busy = in_flight || running;
    // A deletion under way offers nothing that touches the machine: Retry, Delete sandbox and the like come back if it
    // fails, which the helm reports as a deletion with a failure.
    let deleting = matches!(host.state, HostStateView::Deleting { failure: None });
    // A machine being deleted, or whose deletion failed, is on its way out: its sessions are being deleted with it
    // (their actions are unavailable) and Retry finishes the deletion, so installing Farhelm on it again (Update, or a
    // rerun of its setup or Update) only spends time on a machine the user chose to delete. The old menu offered Update
    // there; the old row's own rule for Suspend and Resume ("Retry or Delete is what a failed deletion needs") is the
    // one followed here.
    let leaving = matches!(host.state, HostStateView::Deleting { .. });
    let unfinished = setup_unfinished(host);
    let rerun = failed_operation(progress)
        .or((unfinished && !running).then_some(ProvisioningOperation::Add))
        .filter(|_| provisioning_allowed && !in_flight && !leaving)
        .and_then(|operation| match operation {
            ProvisioningOperation::Add => Some((Rerun::Setup, true)),
            ProvisioningOperation::Update if !too_new => {
                Some((Rerun::Update, kind.updates_from_panel()))
            }
            ProvisioningOperation::Update | ProvisioningOperation::Uninstall => None,
        });
    let update_offered = !running
        && !in_flight
        && provisioning_allowed
        && !needs_app_supervisor(host)
        && !too_new
        && !leaving
        && !unfinished;
    let update = update_offered.then(|| {
        if kind.updates_from_panel() {
            Update::Available
        } else {
            Update::Greyed
        }
    });
    Offers {
        settings_enabled: !busy,
        rerun,
        update,
        remove: kind.removal_only_forgets().then_some(!busy),
        delete: kind
            .provider()
            .filter(|_| !deleting)
            .map(|provider| (provider, !busy)),
        uninstall: (kind.uninstalls_from_panel() && !owned_elsewhere).then_some(!busy),
        retry: (!deleting).then_some(!busy && host.retry_probe != Some(RetryProbe::Running)),
        // A Suspend is never offered while the change runs ([`lifecycle_of`]), so `changing` only greys a Resume.
        lifecycle: lifecycle_of(host).map(|verb| (verb, !busy && !changing)),
        adopt: adoptable(&host.state).map(|_| !busy),
    }
}

/// What `host`'s actions menu offers: [`offers`], except that in a desktop app whose updater runs (`app_updater`, the
/// updater's own answer, `desktop::updates::runs`) the helm's own machine's Update is [`Update::CheckForRelease`],
/// offered and available whatever the panel's rules say about that host (R-TSR6T: "in the installed desktop app the
/// local row always offers Update"), as the old app offered it while setup was missing, a run was going on or work was
/// in flight: the check plans nothing on the host, and the updater serializes checks itself.
///
/// Kept apart from [`offers`] because the inline Update and Update all ask that one: they are the panel's Update of
/// remote hosts, which the app's check never is. A failed Update's rerun on the helm's own machine stays greyed here
/// too, as in the old app: the app's check never makes the panel able to update that machine.
pub(crate) fn menu_offers(
    host: &HostView,
    progress: Option<&ProvisioningView>,
    in_flight: bool,
    app_updater: bool,
) -> Offers {
    let offered = offers(host, progress, in_flight);
    if app_updater && HostKind::of(host).updates_with_the_app() {
        Offers {
            update: Some(Update::CheckForRelease),
            ..offered
        }
    } else {
        offered
    }
}

/// The menu, Try now and the removal question use the live host hold. A detached sign-in frees only Remove and an
/// accepted provisioning run still owns the host as shown in its progress.
pub(crate) fn current_menu_offers(
    host: &HostView,
    progress: Option<&ProvisioningView>,
    cx: &gpui::App,
) -> Offers {
    let operations = crate::session::current_operations(cx);
    let operations = operations.as_ref().map(|operations| operations.read(cx));
    let key = crate::operations::OpKey::host(&HostView::key(host.id));
    let mut offered = menu_offers(
        host,
        progress,
        operations.is_some_and(|operations| operations.in_flight(&key).is_some()),
        crate::desktop::updates::runs(cx),
    );
    if offered.remove == Some(false)
        && !run_active(progress)
        && operations.is_some_and(|operations| operations.can_remove_during_setup_sign_in(&key))
    {
        offered.remove = Some(true);
    }
    offered
}
