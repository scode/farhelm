//! The confirmed plan is the only description of the work: confirmation and
//! execution walk the same frozen actions.

use super::backend::{BackendFailure, Reach};
use super::http::ProvisioningRequestError;
use crate::access::RemoteRoute;
use crate::store::HostRow;
use crate::units::{SupervisorUnitInputs, render_supervisor_unit};
use farhelm_proto::AgentKind;
use serde::Serialize;
use std::path::{Path, PathBuf};

// The operation and the plan's steps live in `farhelm-proto`, because provisioning progress and the probe's reply carry
// them to the GUI; the helm-only behavior on them is in the trait below.
pub(crate) use farhelm_proto::provisioning::{
    PlanStep, PlanStepPath, PlanSteps, ProvisioningOperation,
};

/// Transport facts retained in the plan so execution cannot silently switch
/// machines or access policies between confirmation and execution.
#[derive(Debug, Clone)]
pub(crate) enum ProvisioningTarget {
    Local,
    /// Remote filesystem operations and probes always execute through their
    /// route, including a container reached by a local Podman process.
    Remote {
        route: RemoteRoute,
        /// The Tailscale peer that planning selected, and after confirmation the matching one prepared for the run
        /// (R-HG9BC). `None` on every other route. This handle stays out of plan JSON.
        prepared: Option<Box<crate::ssh::SshAccess>>,
    },
}

impl ProvisioningTarget {
    /// A target that resolves its access when each command runs. Work on a Tailscale host pins its peer into the target
    /// before the first command.
    pub(crate) fn remote(route: RemoteRoute) -> Self {
        Self::Remote {
            route,
            prepared: None,
        }
    }

    /// Route configuration describes the planned destination independently
    /// of access prepared to execute the plan.
    pub(super) fn route(&self) -> Option<&RemoteRoute> {
        match self {
            Self::Local => None,
            Self::Remote { route, .. } => Some(route),
        }
    }

    /// A pinned SSH route uses this access for both its interactive master and its batch commands.
    pub(super) fn prepared_access(&self) -> Option<&crate::ssh::SshAccess> {
        match self {
            Self::Remote { prepared, .. } => prepared.as_deref(),
            Self::Local => None,
        }
    }
}

impl PartialEq for ProvisioningTarget {
    /// Confirmation compares the same public plan the user saw. The checked
    /// SSH access is authority for running that plan and stays out of equality.
    fn eq(&self, other: &Self) -> bool {
        self.route() == other.route()
    }
}

impl Eq for ProvisioningTarget {}

impl Serialize for ProvisioningTarget {
    /// Confirmation plans retain the established flat SSH shape. Wrapping a
    /// route in Rust must not change their serialized comparison material.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Local => {
                use serde::ser::SerializeStruct as _;
                let mut value = serializer.serialize_struct("ProvisioningTarget", 1)?;
                value.serialize_field("kind", "local")?;
                value.end()
            }
            // Expose the opt-in setting in the confirmation without carrying
            // a second value that could disagree with the frozen route.
            Self::Remote {
                route:
                    RemoteRoute::Ssh {
                        destination,
                        access: crate::ssh::SshAccessKind::Tailscale,
                    },
                ..
            } => {
                use serde::ser::SerializeStruct as _;
                let mut value = serializer.serialize_struct("ProvisioningTarget", 3)?;
                value.serialize_field("kind", "ssh")?;
                value.serialize_field("destination", destination)?;
                value.serialize_field("tailscale", &true)?;
                value.end()
            }
            Self::Remote { route, .. } => route.serialize(serializer),
        }
    }
}

#[cfg(any(test, feature = "test-seams"))]
impl ProvisioningTarget {
    /// Tests only need to know whether the executor uses a route.
    #[cfg(feature = "test-seams")]
    pub(super) fn is_remote(&self) -> bool {
        self.route().is_some()
    }

    /// An ordinary ssh host reached with the user's own ssh setup, for the
    /// tests' plan and backend fixtures.
    #[cfg(any(test, target_os = "linux"))]
    pub(super) fn ssh(destination: impl Into<String>) -> Self {
        Self::remote(RemoteRoute::Ssh {
            destination: destination.into(),
            access: crate::ssh::SshAccessKind::UserConfig,
        })
    }
}

#[cfg(test)]
mod target_serialization_tests {
    use super::*;

    /// Plans are frozen confirmation material. Route refactoring must retain
    /// the flat SSH tag and omit ordinary access exactly as earlier plans did.
    #[farhelm_testtrace::test]
    fn remote_routes_keep_existing_plan_json() {
        assert_eq!(
            serde_json::to_value(ProvisioningTarget::Local).unwrap(),
            serde_json::json!({"kind": "local"})
        );
        assert_eq!(
            serde_json::to_value(ProvisioningTarget::ssh("user@host")).unwrap(),
            serde_json::json!({"kind": "ssh", "destination": "user@host"})
        );
        assert_eq!(
            serde_json::to_value(ProvisioningTarget::remote(crate::tensorlake::ssh::route(
                "sandbox"
            )))
            .unwrap(),
            serde_json::json!({"kind": "ssh", "destination": "sandbox", "access": "tensorlake"})
        );
    }
}

/// Release targets accepted before confirmation, with no unsupported OS/CPU pair.
///
/// The two Linux wire spellings predate OS-aware provisioning. Keeping them
/// avoids changing existing serialized plans while adding the Mac target.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, Hash)]
pub enum PayloadTarget {
    #[serde(rename = "x86_64")]
    LinuxX86_64,
    #[serde(rename = "aarch64")]
    LinuxAarch64,
    #[serde(rename = "macos-aarch64")]
    MacosAarch64,
}

impl PayloadTarget {
    /// The target selects the OS-specific plan; architecture alone cannot.
    pub(super) fn is_macos(self) -> bool {
        matches!(self, Self::MacosAarch64)
    }
}

/// The bare architecture spelling (`x86_64`, `aarch64`) used in the
/// confirmation plan's host line — distinct from the full target triples
/// `assets.rs` uses for release filenames, which nobody wants to read in
/// the confirmation text.
impl std::fmt::Display for PayloadTarget {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::LinuxX86_64 => "x86_64",
            Self::LinuxAarch64 | Self::MacosAarch64 => "aarch64",
        })
    }
}

/// One directory a plan needs to exist, and whose permissions it may touch.
///
/// R-AQTS5 and R-8X4A5 split these in two.
/// A directory dedicated to Farhelm (its private lib directory, the supervisor
/// state directory) converges on `mode` every run, so a rerun repairs drift.
/// A `shared` directory merely holds one of Farhelm's files next to other
/// things (the systemd user-unit directory, a registered binary's own bin
/// directory, possibly `$HOME` itself): it is created with `mode` only when it
/// is missing, and an existing one keeps exactly the permissions it had.
/// Chmodding it would expose or lock out everything else in it, and GNU
/// `install -d -m` does chmod an existing directory, which is how that used to
/// happen. If a shared directory's permissions prevent installation, the later
/// write fails and reports it; nothing here widens them.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DirectorySpec {
    pub(super) path: PathBuf,
    pub(super) mode: u32,
    pub(super) shared: bool,
}

/// Every mutating or attaching action in the order the executor performs it.
///
/// Paths, unit contents, linger's conditional boot promise, and the
/// persistent-run statement live here rather than in a parallel confirmation
/// template. Each action becomes one user-facing step for confirmation and
/// progress. Adding executor behavior therefore also changes the plan text
/// the request authorizes; remote updates consume it sight unseen.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "step", rename_all = "kebab-case")]
pub enum ProvisioningAction {
    EnsureDirectories {
        directories: Vec<DirectorySpec>,
    },
    /// Remote plans transfer the verified snapshot of the `farhelm` binary,
    /// the one payload a plan installs, to this nonce temporary before the
    /// install step can change the live executable. Local plans copy within
    /// their install action and have no upload step.
    UploadPayload {
        arch: PayloadTarget,
        destination: PathBuf,
        temporary: PathBuf,
    },
    /// Install the local snapshot or the remote upload from this same plan.
    /// A remote install must not start another network transfer.
    InstallPayload {
        arch: PayloadTarget,
        destination: PathBuf,
        temporary: PathBuf,
    },
    WriteUnit {
        unit: String,
        destination: PathBuf,
        temporary: PathBuf,
        content: String,
    },
    /// launchd consumes an argv plist, independently of Linux unit syntax.
    WriteLaunchAgent {
        destination: PathBuf,
        temporary: PathBuf,
        content: String,
    },
    /// UPDATE refreshes the loaded registration as well as the plist on
    /// disk. Domain and label are fixed by inspection and confirmation.
    StartLaunchAgent {
        domain: String,
        label: String,
        plist: PathBuf,
        refresh: bool,
    },
    RemoveLaunchAgent {
        destination: PathBuf,
    },
    /// launchd leaves terminal hosts alive deliberately; uninstall ends
    /// them explicitly before removing the binary that performs that stop.
    StopLaunchAgent {
        domain: String,
        label: String,
        farhelm_program: PathBuf,
        state_dir: PathBuf,
    },
    DaemonReload,
    EnableSupervisor {
        unit: String,
        unit_path: PathBuf,
        persistent_run: String,
    },
    /// The two outcomes the question names before anything is tried. The
    /// command that would fix a refusal appears only with the refusal itself
    /// (`linger_degraded_message` in the backend).
    EnableLinger {
        boot_start_if_enabled: String,
        login_start_if_refused: String,
    },
    RestartSupervisor {
        unit: String,
    },
    AttachSupervisor,
    /// UNINSTALL's first host change: stop the user manager from starting
    /// the supervisor at boot or login, while leaving it running. Keeping it
    /// running until the unit file is gone is what lets a failed run be
    /// retried under the ordinary connected checks (see
    /// `PlanLayout::plan_uninstall`).
    DisableSupervisor {
        unit: String,
    },
    /// Delete the supervisor's unit file.
    RemoveUnit {
        unit: String,
        destination: PathBuf,
    },
    /// Stop the supervisor and every process left in its unit's control
    /// group, then end the state directory's terminal hosts, which reach
    /// what outlived the unit. Every path is frozen before confirmation,
    /// like the removal paths: the `farhelm` that stops the hosts (the
    /// plan's binary, still in place because the lib directory goes after
    /// this step) and the state directory whose hosts it ends.
    ///
    /// There is no tmux step. A private tmux server an earlier release left
    /// running in the unit's control group ends with the unit; one that
    /// outlived an already stopped unit survives uninstall, a residual the
    /// maintainer accepted when tmux was dropped (R-YWC78).
    StopSupervisor {
        unit: String,
        farhelm_program: PathBuf,
        state_dir: PathBuf,
    },
    /// Delete Farhelm's private lib directory, with the `farhelm` binary in
    /// it. Planning refuses a layout in which the state directory lies
    /// inside it, so this never removes data.
    RemoveDirectory {
        path: PathBuf,
    },
    /// Delete the host's registry row, its cached sessions and the helm's
    /// connection to it. Helm-side, like `AttachSupervisor`, and last, so a
    /// failed run leaves the row in place to show what is left and to be
    /// retried.
    ForgetHost,
}

impl ProvisioningAction {
    /// Stable action identity shared by the frozen plan and its progress view.
    pub(super) fn label(&self) -> &'static str {
        match self {
            Self::EnsureDirectories { .. } => "create-directories",
            Self::UploadPayload { .. } => "upload-farhelm",
            Self::InstallPayload { .. } => "install-farhelm",
            Self::WriteUnit { .. } => "write-unit",
            Self::WriteLaunchAgent { .. } => "write-launch-agent",
            Self::StartLaunchAgent { refresh: false, .. } => "start-launch-agent",
            Self::StartLaunchAgent { refresh: true, .. } => "restart-launch-agent",
            Self::RemoveLaunchAgent { .. } => "remove-launch-agent",
            Self::StopLaunchAgent { .. } => "stop-launch-agent",
            Self::DaemonReload => "daemon-reload",
            Self::EnableSupervisor { .. } => "enable-supervisor",
            Self::EnableLinger { .. } => "enable-linger",
            Self::RestartSupervisor { .. } => "restart-supervisor",
            Self::AttachSupervisor => "attach-supervisor",
            Self::DisableSupervisor { .. } => "disable-supervisor",
            Self::RemoveUnit { .. } => "remove-unit",
            Self::StopSupervisor { .. } => "stop-supervisor",
            Self::RemoveDirectory { .. } => "remove-directory",
            Self::ForgetHost => "forget-host",
        }
    }

    /// Give every frozen action one user-facing step, including actions that
    /// the old confirmation text hid. The helm owns this wording so a client
    /// cannot promise a different run than the one it was asked to confirm.
    fn step(&self, home: &Path) -> PlanStep {
        let (name, paths, explanation): (&str, Vec<&Path>, Option<String>) = match self {
            Self::EnsureDirectories { directories } => (
                "Create directories",
                directories
                    .iter()
                    .map(|directory| directory.path.as_path())
                    .collect(),
                Some("Existing shared directories keep their permissions.".to_string()),
            ),
            Self::UploadPayload { temporary, .. } => {
                ("Upload the farhelm binary", vec![temporary], None)
            }
            Self::InstallPayload {
                destination,
                temporary,
                ..
            } => (
                "Install the farhelm binary",
                vec![destination, temporary],
                None,
            ),
            Self::WriteUnit {
                unit,
                destination,
                temporary,
                ..
            } => (
                "Write the systemd user unit",
                vec![destination, temporary],
                Some(format!("Unit: {unit}")),
            ),
            Self::DaemonReload => ("Reload systemd user units", vec![], None),
            Self::WriteLaunchAgent {
                destination,
                temporary,
                ..
            } => (
                "Write the per-user launchd job",
                vec![destination, temporary],
                None,
            ),
            Self::StartLaunchAgent {
                label,
                plist,
                refresh,
                ..
            } => (
                if *refresh {
                    "Restart the supervisor"
                } else {
                    "Start the supervisor"
                },
                vec![plist],
                Some(format!(
                    "Job: {label}. Runs now and restarts after a crash. After a reboot, choose Update in the host menu to start it. Automatic startup at screen login is unverified."
                )),
            ),
            Self::RemoveLaunchAgent { destination } => {
                ("Remove the launchd job's plist", vec![destination], None)
            }
            Self::StopLaunchAgent { label, .. } => (
                "Stop Farhelm’s background service and end any remaining terminals and agents on this host",
                vec![],
                Some(format!("Job: {label}")),
            ),
            Self::EnableSupervisor {
                unit_path,
                persistent_run,
                ..
            } => (
                "Enable and start the supervisor",
                vec![unit_path],
                Some(persistent_run.clone()),
            ),
            Self::EnableLinger {
                boot_start_if_enabled,
                login_start_if_refused,
            } => (
                "Enable lingering, to start at boot",
                vec![],
                Some(format!(
                    "{boot_start_if_enabled}. If lingering is refused, {login_start_if_refused}."
                )),
            ),
            Self::RestartSupervisor { .. } => ("Restart the supervisor", vec![], None),
            Self::AttachSupervisor => ("Connect to the supervisor", vec![], None),
            Self::DisableSupervisor { .. } => ("Disable the supervisor", vec![], None),
            Self::RemoveUnit { destination, .. } => {
                ("Remove the systemd user unit", vec![destination], None)
            }
            Self::StopSupervisor { .. } => (
                "Stop Farhelm’s background service and end any remaining terminals and agents on this host",
                vec![],
                None,
            ),
            Self::RemoveDirectory { path } => (
                "Remove the install directory",
                vec![path],
                Some(
                    "The Farhelm binary, and anything else in that directory, is removed."
                        .to_string(),
                ),
            ),
            Self::ForgetHost => (
                "Remove the host from the list",
                vec![],
                Some(
                    "Farhelm forgets the host's name, icon, color, permissions, checkout settings, \
                     credential choices, tunnels, recent folders and recent setups. Its sessions (including \
                     ended ones) leave the session list and lose their groups, pins, mutes and read marks. \
                     For container templates that use this host, pick a host again."
                        .to_string(),
                ),
            ),
        };
        PlanStep {
            id: self.label().to_string(),
            name: name.to_string(),
            paths: paths
                .into_iter()
                .map(|path| PlanStepPath::new(path, home))
                .collect(),
            explanation,
        }
    }
}

/// Building a plan path from the inspected host's home, which only the helm does.
trait StepPathFromHome {
    fn new(path: &Path, home: &Path) -> Self;
}

impl StepPathFromHome for PlanStepPath {
    /// Keep a path's full spelling for hover and copying, while shortening
    /// only paths that are actually inside this inspected host's home. `strip_prefix`
    /// checks path components, so a sibling whose name starts with the home directory
    /// is never shortened.
    fn new(path: &Path, home: &Path) -> Self {
        let full = path.display().to_string();
        let short = path.strip_prefix(home).map_or_else(
            |_| full.clone(),
            |relative| {
                if relative.as_os_str().is_empty() {
                    "~".to_string()
                } else {
                    format!("~/{}", relative.display())
                }
            },
        );
        Self { full, short }
    }
}

#[cfg(test)]
mod step_path_tests {
    use super::*;

    /// A path whose first characters match the home is still outside it
    /// when the next path component differs. Shortening it would mislead the
    /// user about the host path a step actually touches.
    #[test]
    fn only_paths_within_the_host_home_get_tilde_spelling() {
        let home = Path::new("/home/host-user");
        assert_eq!(
            PlanStepPath::new(Path::new("/home/host-user/lib/farhelm"), home).short,
            "~/lib/farhelm"
        );
        assert_eq!(
            PlanStepPath::new(Path::new("/home/host-user-other/lib"), home).short,
            "/home/host-user-other/lib"
        );
    }
}

/// What the confirmation of an uninstall says when nothing could tell whether sessions are running on the host: the
/// run's stop step ends them, and the user is the only one left who can know about them (R-C8FF5).
const SESSIONS_UNCHECKED: &str =
    "Farhelm couldn't check this host for running sessions. Any still running there will end.";

/// The frozen value both the confirmation text and the executor consume.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProvisioningPlan {
    pub(super) operation: ProvisioningOperation,
    pub(super) target: ProvisioningTarget,
    pub(super) farhelm_path: PathBuf,
    pub state_dir: PathBuf,
    pub actions: Vec<ProvisioningAction>,
    /// The inspected host's home directory, frozen with the actions so their
    /// path chips cannot be shortened against this client's own home.
    pub(super) host_home: PathBuf,
    /// Distribution spelling for the confirmation. Reach validates it before
    /// using it as plan text, and provisioning gates on capabilities.
    pub(super) host_distro_id: String,
    /// The approved native target. Setup and Update compare it with the host again when no supervisor answers at
    /// confirmation ([`Self::matches_reach`]).
    pub(super) host_arch: PayloadTarget,
    /// Whether this uninstall was planned without asking the host which sessions run there
    /// ([`UninstallFacts::sessions_unchecked`]); false for every other plan. Frozen with the rest because it decides
    /// what the confirmation warns about: confirming plans again and requires the same plan, so an answer given under
    /// the warning can't run a plan that has none, or the other way around.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) sessions_unchecked: bool,
    /// The agent hooks this uninstall found and leaves ([`UninstallFacts::kept_hooks`]); empty for every other plan.
    /// Frozen because the confirmation names them: one that appears or goes in between makes the plan another one.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) kept_hooks: Vec<(AgentKind, PathBuf)>,
}

impl ProvisioningPlan {
    /// Whether a host inspected again still has the facts this setup or Update plan froze into its actions: the
    /// processor type its program was chosen for, the home folder its paths start from, the folder of the service
    /// file and, on a Mac, the launchd user.
    ///
    /// The address a plan was made for can lead to another machine or login by the time the user confirms. The plan's
    /// paths and program fit the host that was inspected, so once one of these differs, a new plan is needed (R-1NQV8).
    ///
    /// `service_file` is where the caller's [`PlanLayout`] puts the file on the host as inspected now
    /// ([`PlanLayout::uninstall_paths`]). The layout can override that folder, so comparing with
    /// `reach.user_unit_dir` here would refuse an unchanged host. The distribution isn't compared: it is only shown.
    pub(super) fn matches_reach(&self, reach: &Reach, service_file: &Path) -> bool {
        let (planned_file, domain) = self
            .actions
            .iter()
            .find_map(|action| match action {
                ProvisioningAction::EnableSupervisor { unit_path, .. } => {
                    Some((unit_path.as_path(), None))
                }
                ProvisioningAction::StartLaunchAgent { domain, plist, .. } => {
                    Some((plist.as_path(), Some(domain)))
                }
                _ => None,
            })
            .unzip();
        self.host_arch == reach.arch
            && self.host_home == reach.home
            && planned_file == Some(service_file)
            && domain.flatten() == reach.launchd_domain.as_ref()
    }

    /// Describe exactly the actions the run will carry out, in run order.
    ///
    /// The heading names the destination, distribution, and architecture so
    /// distro-agnostic provisioning still gives the user a chance to notice
    /// an unexpected host before authorizing its durable changes.
    ///
    /// UNINSTALL's note about what is kept (the data, and hooks Farhelm set up for agents) is separate: no action
    /// touches those paths. So is its warning about unchecked
    /// sessions, which is a consequence to agree to and no detail of the step that ends them.
    pub(super) fn steps(&self) -> PlanSteps {
        let lead = format!(
            "Farhelm will {} {} ({}, {}):",
            match self.operation {
                ProvisioningOperation::Add | ProvisioningOperation::Update => "set up",
                ProvisioningOperation::Uninstall => "uninstall from",
            },
            match &self.target {
                ProvisioningTarget::Local => "the local host".to_string(),
                ProvisioningTarget::Remote { route, .. } => route.destination().to_string(),
            },
            if self.host_distro_id.is_empty() {
                "unknown distribution"
            } else {
                &self.host_distro_id
            },
            self.host_arch,
        );
        let kept = (self.operation == ProvisioningOperation::Uninstall).then(|| {
            // The host may have missed a removal. Its current settings cannot
            // tell us which files are still in the data folder (R-42X20).
            let mut kept = format!(
                "Farhelm data, including session data, stays on the host in {}. Deleting that folder by hand \
                 removes the data too. That folder may still contain your GitHub token (github-token) and \
                 Claude Code or Codex API tokens (agent-credentials). To clear them first, cancel. While \
                 connected, set GitHub token, Claude Code and Codex to None in Host settings → \
                 Credentials. Save and look for “Credentials saved and sent to this host”. If you can’t \
                 save or confirm delivery, check the folder on the host and remove any remaining copies by \
                 hand. If you used managed checkouts, any hidden .farhelm-spares folders stay inside your \
                 checkout folders and you can delete them by hand after uninstalling.",
                self.state_dir.display()
            );
            for (kind, path) in &self.kept_hooks {
                if let Some(note) = kind.kept_hooks_note(&path.display().to_string()) {
                    kept.push(' ');
                    kept.push_str(&note);
                }
            }
            kept
        });
        PlanSteps {
            lead,
            warning: self
                .sessions_unchecked
                .then(|| SESSIONS_UNCHECKED.to_string()),
            steps: self
                .actions
                .iter()
                .map(|action| action.step(&self.host_home))
                .collect(),
            kept,
        }
    }

    /// Render copyable plan text from the same entries the dialogs and run
    /// use. A separate prose action list could drift from the run's steps.
    pub(super) fn confirmation(&self) -> String {
        let steps = self.steps();
        let mut rendered = format!("{}\n", steps.lead);
        if let Some(warning) = steps.warning {
            rendered.push_str(&format!("{warning}\n"));
        }
        for step in steps.steps {
            rendered.push_str(&format!("- {}\n", step.name));
            for path in step.paths {
                rendered.push_str(&format!("  {}\n", path.full));
            }
            if let Some(explanation) = step.explanation {
                rendered.push_str(&format!("  {explanation}\n"));
            }
        }
        if let Some(kept) = steps.kept {
            rendered.push_str(&format!("{kept}\n"));
        }
        rendered
    }
}

/// The concrete paths an UNINSTALL acts on, from [`PlanLayout::uninstall_paths`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct UninstallPaths {
    pub(super) lib_dir: PathBuf,
    pub(super) unit_path: PathBuf,
    /// The layout's own state directory, when it overrides the host's.
    /// Otherwise a row with no recorded state directory uses whatever the
    /// supervisor's default resolves to on the host, which only the host
    /// can say (`XDG_STATE_HOME` included); see `UninstallInspection`.
    pub(super) state_dir_override: Option<PathBuf>,
}

/// What the host showed about the installation an UNINSTALL would remove,
/// resolved by the service from its inspection of the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct UninstallFacts {
    /// Whether the supervisor's unit file is still there.
    pub(super) unit_file: bool,
    /// Where the lib directory leads when it still exists; `None` when it
    /// is already gone.
    pub(super) lib_dir: Option<ResolvedPath>,
    /// The binary the supervisor was dialed through, when one answered.
    pub(super) farhelm: Option<ResolvedPath>,
    /// The state directory the host uses, which uninstall keeps.
    pub(super) state_dir: ResolvedPath,
    /// Mount points under the asked paths (`UninstallInspection::mounts`).
    pub(super) mounts: Vec<PathBuf>,
    /// Whether the host's sessions could not be listed, because no supervisor there is connected. Terminal hosts outlive
    /// their supervisor, so even a host where nothing answers can still run sessions the uninstall would end.
    pub(super) sessions_unchecked: bool,
    /// The agents' standard hook places found on the host (a folder place only when it is a real directory), which
    /// uninstall names and leaves. Only names for the plan: no check of the installation looks at them.
    pub(super) kept_hooks: Vec<(AgentKind, PathBuf)>,
}

/// A path as named to the user, beside where it really leads on the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ResolvedPath {
    pub(super) named: PathBuf,
    /// The host's resolution with a verified home alias normalized.
    pub(super) canonical: PathBuf,
    /// The same resolution before that normalization (`HostPath::raw`).
    pub(super) raw: PathBuf,
    /// Whether the host found this path inside the lib directory by file
    /// identity, whatever either is called (`HostPath::under_removed`).
    pub(super) under_lib: bool,
}

#[derive(Debug, Clone)]
pub struct PlanLayout {
    pub local_state_dir: PathBuf,
    pub override_lib_dir: Option<PathBuf>,
    pub override_farhelm_path: Option<PathBuf>,
    pub override_state_dir: Option<PathBuf>,
    pub override_unit_dir: Option<PathBuf>,
    pub unit_name: String,
}

impl PlanLayout {
    /// Production has one label; fixture unit names also isolate Mac jobs
    /// without adding another independently configurable identity.
    pub(super) fn launchd_label(&self) -> &str {
        if self.unit_name == crate::units::SUPERVISOR_UNIT_NAME {
            "io.farhelm.supervisor"
        } else {
            &self.unit_name
        }
    }

    /// Choose the service file from the same inspected target as its actions.
    fn service_file_name(&self, reach: &Reach) -> String {
        if reach.arch.is_macos() {
            format!("{}.plist", self.launchd_label())
        } else {
            self.unit_name.clone()
        }
    }
    /// Standard per-user paths, with the local supervisor sharing the helm's
    /// state directory as the local transport requires.
    pub(super) fn production(local_state_dir: PathBuf) -> Self {
        Self {
            local_state_dir,
            override_lib_dir: None,
            override_farhelm_path: None,
            override_state_dir: None,
            override_unit_dir: None,
            unit_name: "farhelm-supervisor.service".to_string(),
        }
    }

    /// Freeze every path, unit byte, and operation-specific action before
    /// confirmation; execution is not allowed to derive any of them later.
    /// A destination without a file name is refused here instead of reaching
    /// the temporary-name builder, whose old unchecked assumption panicked on
    /// values such as `/` and `..`. That refusal is a configuration problem
    /// the user has to fix, not a host failure, so it is a typed
    /// [`ProvisioningRequestError::Refused`] (409), never a
    /// [`BackendFailure`] (which the HTTP layer answers as 502, the status a
    /// client may treat as transient and retry).
    pub(super) fn plan(
        &self,
        operation: ProvisioningOperation,
        target: ProvisioningTarget,
        reach: &Reach,
        run_nonce: &str,
    ) -> anyhow::Result<ProvisioningPlan> {
        let lib_dir = self
            .override_lib_dir
            .clone()
            .unwrap_or_else(|| reach.home.join(".local/lib/farhelm"));
        let state_dir = self.override_state_dir.clone().unwrap_or_else(|| {
            if matches!(target, ProvisioningTarget::Local) {
                self.local_state_dir.clone()
            } else {
                reach.home.join(".local/state/farhelm")
            }
        });
        let unit_dir = self
            .override_unit_dir
            .clone()
            .unwrap_or_else(|| reach.user_unit_dir.clone());
        let farhelm_path = self
            .override_farhelm_path
            .clone()
            .unwrap_or_else(|| lib_dir.join("farhelm"));
        let unit_path = unit_dir.join(self.service_file_name(reach));
        let farhelm_name = farhelm_path.file_name().ok_or_else(|| {
            anyhow::Error::new(ProvisioningRequestError::Refused(format!(
                "provisioning farhelm destination {:?} has no file name",
                farhelm_path
            )))
        })?;
        let unit_name = unit_path.file_name().ok_or_else(|| {
            anyhow::Error::new(ProvisioningRequestError::Refused(format!(
                "provisioning unit destination {:?} has no file name",
                unit_path
            )))
        })?;
        let temporary = |path: &Path, name: &std::ffi::OsStr| {
            path.with_file_name(format!(
                ".{}.farhelm-tmp-{run_nonce}",
                name.to_string_lossy()
            ))
        };
        // `lib_dir` is Farhelm's private directory. An UPDATE may install the farhelm binary
        // elsewhere (the registered path, often a shared bin directory on the
        // user's PATH); that directory is ensured too, but nothing else of
        // Farhelm's is placed in it, which is why it is `shared` and never
        // chmodded (see `DirectorySpec`).
        let mut directories = vec![DirectorySpec {
            path: lib_dir.clone(),
            mode: 0o755,
            shared: false,
        }];
        if let Some(binary_dir) = farhelm_path.parent()
            && binary_dir != lib_dir
        {
            directories.push(DirectorySpec {
                path: binary_dir.to_path_buf(),
                mode: 0o755,
                shared: true,
            });
        }
        let mut actions = vec![ProvisioningAction::EnsureDirectories {
            directories: directories
                .into_iter()
                .chain([
                    DirectorySpec {
                        path: state_dir.clone(),
                        mode: 0o700,
                        shared: false,
                    },
                    DirectorySpec {
                        path: unit_dir,
                        mode: 0o755,
                        shared: true,
                    },
                ])
                .collect(),
        }];
        let remote = target.route().is_some();
        let farhelm_temporary = temporary(&farhelm_path, farhelm_name);
        if remote {
            actions.push(ProvisioningAction::UploadPayload {
                arch: reach.arch,
                destination: farhelm_path.clone(),
                temporary: farhelm_temporary.clone(),
            });
        }
        actions.push(ProvisioningAction::InstallPayload {
            arch: reach.arch,
            destination: farhelm_path.clone(),
            temporary: farhelm_temporary,
        });
        if reach.arch.is_macos() {
            let domain = reach.launchd_domain.clone().ok_or_else(|| {
                BackendFailure::new("the Mac launchd domain was not inspected", "")
            })?;
            let label = self.launchd_label().to_string();
            actions.extend([
                ProvisioningAction::WriteLaunchAgent {
                    destination: unit_path.clone(),
                    temporary: temporary(&unit_path, unit_name),
                    content: super::macos::supervisor_plist(&farhelm_path, &state_dir, &label)?,
                },
                ProvisioningAction::StartLaunchAgent {
                    domain,
                    label,
                    plist: unit_path,
                    refresh: operation == ProvisioningOperation::Update,
                },
                ProvisioningAction::AttachSupervisor,
            ]);
            return Ok(ProvisioningPlan {
                operation,
                target,
                farhelm_path,
                state_dir,
                actions,
                host_home: reach.home.clone(),
                host_distro_id: reach.distro_id.clone(),
                host_arch: reach.arch,
                sessions_unchecked: false,
                kept_hooks: Vec::new(),
            });
        }
        let content = supervisor_unit(&farhelm_path, &state_dir)?;
        actions.extend([
            ProvisioningAction::WriteUnit {
                unit: self.unit_name.clone(),
                destination: unit_path.clone(),
                temporary: temporary(&unit_path, unit_name),
                content,
            },
            ProvisioningAction::DaemonReload,
            ProvisioningAction::EnableSupervisor {
                unit: self.unit_name.clone(),
                unit_path: unit_path.clone(),
                persistent_run: "The supervisor runs persistently under the systemd user manager"
                    .to_string(),
            },
            ProvisioningAction::EnableLinger {
                boot_start_if_enabled: "The supervisor starts at boot if lingering succeeds"
                    .to_string(),
                login_start_if_refused: "the supervisor starts at login instead, and sessions \
                                         may end when this account's last login closes"
                    .to_string(),
            },
        ]);
        if operation == ProvisioningOperation::Update {
            actions.push(ProvisioningAction::RestartSupervisor {
                unit: self.unit_name.clone(),
            });
        }
        actions.push(ProvisioningAction::AttachSupervisor);
        Ok(ProvisioningPlan {
            operation,
            target,
            farhelm_path,
            state_dir,
            actions,
            host_home: reach.home.clone(),
            host_distro_id: reach.distro_id.clone(),
            host_arch: reach.arch,
            sessions_unchecked: false,
            kept_hooks: Vec::new(),
        })
    }

    /// The paths an UNINSTALL would act on for a host with this reach,
    /// frozen from the same layout and overrides an install uses.
    ///
    /// Never re-derived at run time from the host's home: the real-transport
    /// test runs uninstall against the machine executing it with fixture
    /// overrides, and a re-derived path would name the real
    /// `~/.local/lib/farhelm` and `farhelm-supervisor.service`, which may be
    /// the maintainer's own install.
    ///
    /// The recheck of a confirmed setup or Update compares `unit_path` with
    /// the service file its plan froze ([`ProvisioningPlan::matches_reach`]),
    /// so this must keep naming the path [`Self::plan`] writes. Otherwise
    /// every such run would be refused as a changed host.
    pub(super) fn uninstall_paths(&self, reach: &Reach) -> UninstallPaths {
        UninstallPaths {
            lib_dir: self
                .override_lib_dir
                .clone()
                .unwrap_or_else(|| reach.home.join(".local/lib/farhelm")),
            unit_path: self
                .override_unit_dir
                .clone()
                .unwrap_or_else(|| reach.user_unit_dir.clone())
                .join(self.service_file_name(reach)),
            state_dir_override: self.override_state_dir.clone(),
        }
    }

    /// Freeze an UNINSTALL plan for a remote host, or refuse one that would
    /// remove something provisioning does not own.
    ///
    /// Only the removals still outstanding are planned: the unit file's two
    /// steps when it exists, the lib directory's when it exists. Stopping
    /// the unit, reloading the user manager and forgetting the host are
    /// always planned, because each tolerates having happened already. That
    /// is what makes a failed run retryable from wherever it stopped.
    ///
    /// The order is disable, remove the unit file, reload, stop. Removing
    /// the file before stopping keeps the supervisor answering until nothing
    /// can start it again: until then the host stays connected and a retry
    /// goes through the ordinary checks, and after it the service lets a
    /// retry proceed without a connection. Reloading first makes systemd
    /// forget the removed unit's `KillMode=process`, so stopping ends its
    /// whole control group, including its terminal hosts. This default
    /// control-group behavior was verified against a real user manager when
    /// uninstall was built. The stop then ends the state directory's
    /// terminal hosts, which an inactive unit can leave behind even after
    /// systemd has forgotten the unit.
    ///
    /// Three refusals guard the `rm -rf` of the lib directory, all on the
    /// host's symlink-resolved paths with verified alternate home prefixes
    /// normalized by the inspection. The binary the
    /// host runs, when known, must be inside it, so the plan removes the
    /// installation actually in use (R-HNJRC: other setups get a clear
    /// refusal). The host's state directory must not
    /// be inside it in either the normalized or the unnormalized spelling,
    /// nor by the host's file-identity check of the folders above it, so
    /// data is never removed with it. And no mount point may lie at or
    /// below it, so `rm -rf` cannot reach into another folder. The kept
    /// state path must also pass the remote command-line text check and be
    /// absolute, so a path the stop step could not name (to the shell, or to
    /// the terminal-host stop) refuses here, before confirmation, instead of
    /// failing the run after the unit is gone.
    pub(super) fn plan_uninstall(
        &self,
        target: ProvisioningTarget,
        reach: &Reach,
        paths: &UninstallPaths,
        facts: &UninstallFacts,
    ) -> anyhow::Result<ProvisioningPlan> {
        let refused =
            |message: String| anyhow::Error::new(ProvisioningRequestError::Refused(message));
        if !paths.lib_dir.is_absolute() || paths.lib_dir.parent().is_none() {
            return Err(refused(format!(
                "Farhelm's lib directory {} is not a directory uninstall can remove",
                paths.lib_dir.display()
            )));
        }
        if let Some(binary) = &facts.farhelm {
            // The inspection normalizes only aliases of the home: a
            // binary reached through that alias is inside the same lib,
            // while a shared /opt install stays outside and refused. See
            // inspect_uninstall in backend.rs for the full aliasing policy.
            let inside = facts
                .lib_dir
                .as_ref()
                .is_some_and(|lib| binary.canonical.starts_with(&lib.canonical));
            if !inside {
                return Err(refused(format!(
                    "the supervisor on this host runs {}, outside Farhelm's own directory {}; \
                     uninstall only removes a supervisor set up from the hosts panel",
                    binary.named.display(),
                    paths.lib_dir.display()
                )));
            }
        }
        // The stop step names the kept data directory in its script, and
        // the kept-data notice shows this path for copying, so it must pass
        // the same text check every remote command line applies. Checking it
        // here refuses before confirmation; left to the stop step, the run
        // would fail after it had already disabled and removed the unit. The
        // host itself reports its default state path, so nothing earlier
        // has checked that one.
        if let Err(error) = crate::units::path_text(&facts.state_dir.named) {
            return Err(refused(format!(
                "the host's Farhelm data directory has a path uninstall cannot pass to the host \
                 unchanged ({error:#}); uninstall keeps that data and names it in its steps and its \
                 notice, so it does not run on this layout"
            )));
        }
        // The stop step also names the directory to
        // `farhelm internal stop-terminal-hosts`, which takes only an
        // absolute path. Registration refuses a relative one, and the host
        // reports its default from an absolute `XDG_STATE_HOME` or from
        // `HOME`, so this refuses only an unusual host environment (a
        // relative `HOME`), and does so before confirmation instead of
        // failing the run after the unit is gone.
        if !facts.state_dir.named.is_absolute() {
            return Err(refused(format!(
                "the host's Farhelm data directory {} is not an absolute path, which uninstall \
                 needs to stop the terminals kept there; uninstall keeps that data, so it does \
                 not run on this layout",
                facts.state_dir.named.display()
            )));
        }
        // The same home normalization makes an aliased state path inside
        // the lib visible here, so removing the lib cannot remove that
        // data. General folder identity would also accept shared installs;
        // inspect_uninstall in backend.rs explains why that is forbidden.
        // That normalization is per path, so containment in either spelling
        // refuses: a layout they disagree on is one uninstall cannot tell
        // apart safely (R-GKP1N, the home-alias exception).
        if let Some(lib) = &facts.lib_dir
            && (facts.state_dir.canonical.starts_with(&lib.canonical)
                || facts.state_dir.raw.starts_with(&lib.raw))
        {
            return Err(refused(format!(
                "the host's Farhelm data directory {} is inside {}, which uninstall would remove; \
                 uninstall keeps the data, so it does not run on this layout",
                facts.state_dir.named.display(),
                paths.lib_dir.display()
            )));
        }
        // Spellings cannot show every alias. Take two binds of the home,
        // the lib reached through one and the state through the other, and
        // a mount over a folder ABOVE the install folder (say ~/install,
        // which holds the lib) visible through only the home's own path.
        // Both keep their bind's spelling, so neither of the state's
        // spellings starts with either of the lib's, and no mount lies under
        // either lib spelling, so the mount check below cannot see it
        // either (a divergent mount BELOW the lib is that check's case). A
        // state that does not exist yet keeps its alias spelling the same
        // way. Only the host's -ef walk over the state's folders sees this
        // containment, so this check is not redundant with the mount check;
        // that identity only refuses.
        if facts.lib_dir.is_some() && facts.state_dir.under_lib {
            return Err(refused(format!(
                "the host's Farhelm data directory {} may be inside {}, which uninstall would \
                 remove: the data folder, or a folder above it, is that folder under another \
                 path, such as a second mount of the home folder; uninstall keeps the data, so \
                 it does not run on this layout",
                facts.state_dir.named.display(),
                paths.lib_dir.display()
            )));
        }
        // A home bound inside the lib, or a shared install mounted on it,
        // would lose its files to `rm -rf`. `rm --one-file-system` cannot
        // help: a same-filesystem bind keeps its device number, and BusyBox
        // `rm` lacks it.
        if let Some(lib) = &facts.lib_dir
            && let Some(mount) = facts
                .mounts
                .iter()
                .find(|mount| mount.starts_with(&lib.raw) || mount.starts_with(&lib.canonical))
        {
            return Err(refused(format!(
                "{} is mounted on or inside {}, which uninstall would remove; that would also \
                 delete the files the mount shows, so uninstall does not run while it is mounted",
                mount.display(),
                paths.lib_dir.display()
            )));
        }
        if reach.arch.is_macos() {
            let domain = reach.launchd_domain.clone().ok_or_else(|| {
                BackendFailure::new("the Mac launchd domain was not inspected", "")
            })?;
            let farhelm_path = facts
                .farhelm
                .as_ref()
                .map(|binary| binary.named.clone())
                .unwrap_or_else(|| paths.lib_dir.join("farhelm"));
            let mut actions = Vec::new();
            if facts.unit_file {
                actions.push(ProvisioningAction::RemoveLaunchAgent {
                    destination: paths.unit_path.clone(),
                });
            }
            actions.push(ProvisioningAction::StopLaunchAgent {
                domain,
                label: self.launchd_label().to_string(),
                farhelm_program: farhelm_path.clone(),
                state_dir: facts.state_dir.named.clone(),
            });
            if facts.lib_dir.is_some() {
                actions.push(ProvisioningAction::RemoveDirectory {
                    path: paths.lib_dir.clone(),
                });
            }
            actions.push(ProvisioningAction::ForgetHost);
            return Ok(ProvisioningPlan {
                operation: ProvisioningOperation::Uninstall,
                target,
                farhelm_path,
                state_dir: facts.state_dir.named.clone(),
                actions,
                host_home: reach.home.clone(),
                host_distro_id: reach.distro_id.clone(),
                host_arch: reach.arch,
                sessions_unchecked: facts.sessions_unchecked,
                kept_hooks: facts.kept_hooks.clone(),
            });
        }
        let mut actions = Vec::new();
        if facts.unit_file {
            actions.push(ProvisioningAction::DisableSupervisor {
                unit: self.unit_name.clone(),
            });
            actions.push(ProvisioningAction::RemoveUnit {
                unit: self.unit_name.clone(),
                destination: paths.unit_path.clone(),
            });
        }
        let farhelm_path = facts
            .farhelm
            .as_ref()
            .map(|binary| binary.named.clone())
            .unwrap_or_else(|| paths.lib_dir.join("farhelm"));
        actions.push(ProvisioningAction::DaemonReload);
        actions.push(ProvisioningAction::StopSupervisor {
            unit: self.unit_name.clone(),
            farhelm_program: farhelm_path.clone(),
            state_dir: facts.state_dir.named.clone(),
        });
        if facts.lib_dir.is_some() {
            actions.push(ProvisioningAction::RemoveDirectory {
                path: paths.lib_dir.clone(),
            });
        }
        actions.push(ProvisioningAction::ForgetHost);
        Ok(ProvisioningPlan {
            operation: ProvisioningOperation::Uninstall,
            target,
            farhelm_path,
            state_dir: facts.state_dir.named.clone(),
            actions,
            host_home: reach.home.clone(),
            host_distro_id: reach.distro_id.clone(),
            host_arch: reach.arch,
            sessions_unchecked: facts.sessions_unchecked,
            kept_hooks: facts.kept_hooks.clone(),
        })
    }

    /// UPDATE converges the installation the registry actually dials. A
    /// relative `remote_farhelm` is accepted at registration because SSH
    /// resolves it through PATH, but is refused here: installing to a guessed
    /// absolute layout would update a binary different from the one in use.
    /// Like [`Self::plan`]'s own refusals, that is a typed
    /// [`ProvisioningRequestError::Refused`]: the fix is the registration,
    /// not a retry.
    pub(super) fn plan_for_row(
        &self,
        row: &HostRow,
        target: ProvisioningTarget,
        reach: &Reach,
        run_nonce: &str,
    ) -> anyhow::Result<ProvisioningPlan> {
        let mut layout = self.clone();
        if row.kind.has_remote_install() {
            if let Some(farhelm) = &row.remote_farhelm {
                if !Path::new(farhelm).is_absolute() {
                    return Err(anyhow::Error::new(ProvisioningRequestError::Refused(
                        format!(
                            "updating in place needs an absolute remote_farhelm; registered value {farhelm:?} is resolved through the remote PATH instead",
                        ),
                    )));
                }
                // Only the binary's own path follows the registration; the
                // private lib directory stays where the layout puts it.
                layout.override_farhelm_path = Some(PathBuf::from(farhelm));
            }
            if let Some(state_dir) = &row.remote_state_dir {
                layout.override_state_dir = Some(PathBuf::from(state_dir));
            }
        }
        layout.plan(ProvisioningOperation::Update, target, reach, run_nonce)
    }
}

/// Carry a unit-rendering refusal into provisioning's failure type.
///
/// Rendering never touches the host, so there is no host stderr to
/// preserve: the whole explanation is in the message.
fn unit_failure(error: anyhow::Error) -> BackendFailure {
    BackendFailure::new(format!("{error:#}"), "")
}

/// Render the supervisor unit from the paths carried by the plan.
///
/// A thin adapter over [`crate::units::render_supervisor_unit`], which
/// keeps the unit's lifecycle policy in one reviewed template.
///
/// The unit names no tmux and puts no tmux directory on `PATH`: the
/// supervisor starts none. Its `PATH` is the directory holding `farhelm`
/// and the base directories the shared renderer appends.
pub(super) fn supervisor_unit(farhelm: &Path, state_dir: &Path) -> Result<String, BackendFailure> {
    render_supervisor_unit(&SupervisorUnitInputs { farhelm, state_dir }).map_err(unit_failure)
}

#[cfg(test)]
mod macos_plan_tests {
    use super::*;

    /// A Mac supplies a launchd domain.
    fn reach() -> Reach {
        Reach {
            home: "/Users/host".into(),
            user_unit_dir: "/Users/host/Library/LaunchAgents".into(),
            arch: PayloadTarget::MacosAarch64,
            distro_id: "macOS".into(),
            launchd_domain: Some("user/501".into()),
        }
    }

    /// Setup/Update must expose the same frozen native actions in question
    /// and progress, with no hidden systemd work or reboot promise.
    #[test]
    fn mac_actions_are_explicit_and_linux_serialization_is_preserved() {
        assert_eq!(
            serde_json::to_string(&PayloadTarget::LinuxX86_64).unwrap(),
            "\"x86_64\""
        );
        assert_eq!(
            serde_json::to_string(&PayloadTarget::LinuxAarch64).unwrap(),
            "\"aarch64\""
        );
        let layout = PlanLayout::production("/local/state".into());
        for operation in [ProvisioningOperation::Add, ProvisioningOperation::Update] {
            let plan = layout
                .plan(
                    operation,
                    ProvisioningTarget::ssh("mac.example"),
                    &reach(),
                    "nonce",
                )
                .unwrap();
            assert_eq!(
                plan.actions
                    .iter()
                    .map(ProvisioningAction::label)
                    .collect::<Vec<_>>(),
                [
                    "create-directories",
                    "upload-farhelm",
                    "install-farhelm",
                    "write-launch-agent",
                    if operation == ProvisioningOperation::Update {
                        "restart-launch-agent"
                    } else {
                        "start-launch-agent"
                    },
                    "attach-supervisor"
                ]
            );
            let text = plan.confirmation();
            assert!(
                text.contains("io.farhelm.supervisor.plist")
                    && text.contains("restarts after a crash")
            );
            assert!(!text.contains("tmux") && !text.contains("systemd"));
        }
    }

    /// Mac uninstall keeps the shared containment guarantees but has no
    /// disable override or reload to run. Its plan is built apart from the
    /// Linux one, so it could lose the warning about sessions nobody could
    /// check on its own (R-C8FF5): a plan with unchecked sessions carries the
    /// warning in its steps and right after the first line of its copied
    /// text, and one whose sessions were checked says nothing of it. The two
    /// are different plans although they do the same things: a confirmation
    /// runs only the plan it showed, so an answer given while the sessions
    /// were checked can't start an uninstall that couldn't check them.
    #[test]
    fn mac_uninstall_removes_plist_before_stopping_and_keeps_data() {
        let layout = PlanLayout::production("/local/state".into());
        let reach = reach();
        let paths = layout.uninstall_paths(&reach);
        let resolved = |path: PathBuf| ResolvedPath {
            named: path.clone(),
            canonical: path.clone(),
            raw: path,
            under_lib: false,
        };
        let facts = UninstallFacts {
            unit_file: true,
            lib_dir: Some(resolved(paths.lib_dir.clone())),
            farhelm: Some(resolved(paths.lib_dir.join("farhelm"))),
            state_dir: resolved(reach.home.join(".local/state/farhelm")),
            mounts: vec![],
            sessions_unchecked: false,
            kept_hooks: vec![],
        };
        let plan = |facts: &UninstallFacts| {
            layout
                .plan_uninstall(
                    ProvisioningTarget::ssh("mac.example"),
                    &reach,
                    &paths,
                    facts,
                )
                .unwrap()
        };
        let unchecked = plan(&UninstallFacts {
            sessions_unchecked: true,
            ..facts.clone()
        });
        let plan = plan(&facts);
        assert_eq!(
            plan.actions
                .iter()
                .map(ProvisioningAction::label)
                .collect::<Vec<_>>(),
            [
                "remove-launch-agent",
                "stop-launch-agent",
                "remove-directory",
                "forget-host"
            ]
        );
        let text = plan.confirmation();
        assert!(text.contains("Farhelm data, including session data, stays on the host in"));
        assert!(!text.contains("tmux") && !text.contains("systemd"));
        assert_eq!(plan.steps().warning, None, "sessions were checked");
        assert!(!text.contains(SESSIONS_UNCHECKED), "{text}");

        assert_eq!(
            unchecked.steps().warning.as_deref(),
            Some(SESSIONS_UNCHECKED)
        );
        assert_eq!(
            unchecked.confirmation(),
            text.replacen(":\n", &format!(":\n{SESSIONS_UNCHECKED}\n"), 1),
            "the copied text differs by the warning after its first line alone"
        );
        assert_eq!(unchecked.actions, plan.actions);
        assert_ne!(unchecked, plan, "confirming one never runs the other");
    }
}
