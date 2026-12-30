//! The system-facing half of provisioning executes the same action vocabulary
//! for the local machine or through a remote machine's execution route.

use super::command_status::Tag;
use super::plan::{DirectorySpec, PayloadTarget, ProvisioningTarget};
use crate::access::RemoteRoute;
use crate::diagnostic::{display_line, display_lines};
use crate::manager::peer_text;
use crate::ssh::startup_banner::{
    EXCERPT_LIMIT, PreNulExcerpt, StartupBannerError, StartupState, StartupStdoutReader,
    StdoutStartMarker, UnameOs, classify_uname_os,
};
use async_trait::async_trait;
use farhelm_proto::io::{
    ClosedBeforeHello, FrameReader, FrameWriter, VersionSkew, handshake, handshake_as_helm,
};
use farhelm_proto::{ControlMsg, HelmHello, HelmOwnerRefusal};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing::warn;

const PROBE_TIMEOUT: Duration = Duration::from_secs(15);
pub(super) const COMMAND_TIMEOUT: Duration = Duration::from_secs(30);
/// What the uninstall stop step needs on either platform apart from waiting
/// for the service manager to stop the supervisor: [`COMMAND_TIMEOUT`] for
/// its service-manager and cleanup commands, plus the time this build's
/// `farhelm internal stop-terminal-hosts` takes at most between them, and ten
/// seconds for starting that program and its runtime on a loaded host. The
/// remote `farhelm` may come from another release, whose bound is not part of
/// the command's stable contract; the ten seconds are also the margin for
/// that.
const STOP_STEP_BASE_TIMEOUT: Duration = COMMAND_TIMEOUT
    .saturating_add(farhelm_common::terminal_hosts::STOP_COMMAND_BUDGET)
    .saturating_add(Duration::from_secs(10));
/// The uninstall stop step's bound on Linux: [`STOP_STEP_BASE_TIMEOUT`] plus
/// the longest `systemctl --user stop` may block while systemd lets the
/// supervisor finish its orderly stop
/// ([`crate::units::SUPERVISOR_STOP_GRACE`]). Uninstall's stop runs after
/// the reload that forgets the unit file, so systemd applies the manager's
/// `DefaultTimeoutStopSec=`, which is that same 90 seconds unless the host
/// changed it; a host that raised it can still outlast this bound, failing
/// the step into a retry. Before this allowance the whole step had 70
/// seconds, shared between the stop and stopping the terminal hosts, so a
/// supervisor that took most of systemd's 90 seconds to stop failed uninstall
/// at the helm while systemd was still, correctly, waiting.
pub(super) const STOP_SUPERVISOR_TIMEOUT: Duration =
    STOP_STEP_BASE_TIMEOUT.saturating_add(crate::units::SUPERVISOR_STOP_GRACE);
/// The bound of a Linux `systemctl --user restart` of the supervisor:
/// [`COMMAND_TIMEOUT`] for the start half (the unit is `Type=simple`, so
/// starting returns at once) and the SSH round trip, plus the stop grace
/// ([`crate::units::SUPERVISOR_STOP_GRACE`]) for the stop half. Before this
/// the restart had only [`COMMAND_TIMEOUT`], so a supervisor that took more
/// than about 30 seconds to stop failed Update at the helm.
///
/// Update writes the unit and reloads the manager before restarting, so the
/// unit's own `TimeoutStopSec=` is the one in force even when the host's
/// previous unit predates it. The podman environment's restart of its
/// in-container supervisor reloads nothing first, so a unit an older build
/// installed there stops under the manager's default, normally the same 90
/// seconds.
pub(super) const RESTART_SUPERVISOR_TIMEOUT: Duration =
    COMMAND_TIMEOUT.saturating_add(crate::units::SUPERVISOR_STOP_GRACE);
// The helm must never give up on a Linux restart or stop before systemd
// itself would, and needs room beyond systemd's grace for the SSH round trip
// and the step's other commands. Both bounds once sat below the grace, so a
// supervisor still inside it failed Update or uninstall at the helm.
const _: () = assert!(
    RESTART_SUPERVISOR_TIMEOUT.as_secs()
        >= crate::units::SUPERVISOR_STOP_GRACE.as_secs() + COMMAND_TIMEOUT.as_secs()
);
const _: () = assert!(
    STOP_SUPERVISOR_TIMEOUT.as_secs()
        >= crate::units::SUPERVISOR_STOP_GRACE.as_secs() + STOP_STEP_BASE_TIMEOUT.as_secs()
);
/// The uninstall stop step's bound on a remote Mac:
/// [`STOP_STEP_BASE_TIMEOUT`] plus the longest the stop may wait for launchd
/// to drop the booted-out job ([`super::macos::BOOTOUT_WAIT`]), which covers
/// the supervisor's whole orderly-stop grace. Without it the helm would cut
/// the SSH command off while launchd is still, correctly, letting the
/// supervisor finish.
pub(super) const MAC_STOP_SUPERVISOR_TIMEOUT: Duration =
    STOP_STEP_BASE_TIMEOUT.saturating_add(super::macos::BOOTOUT_WAIT);
/// Update's start step on a remote Mac: [`COMMAND_TIMEOUT`] for its
/// inspection and bootstrap, plus the bootout wait, as in
/// [`MAC_STOP_SUPERVISOR_TIMEOUT`].
pub(super) const MAC_REFRESH_TIMEOUT: Duration =
    COMMAND_TIMEOUT.saturating_add(super::macos::BOOTOUT_WAIT);
/// `case` patterns, for a remote shell, matching exactly the diagnostics the
/// supported `stat` implementations (GNU, uutils, BusyBox) print in the C
/// locale for a path that does not exist. Only these excuse treating a lookup
/// as absence: every other failure, permission and I/O errors included, says
/// nothing about whether the path is there.
const STAT_MISSING_PATH_PATTERNS: &str = "'stat: cannot stat'*': No such file or directory'|\
     'stat: cannot stat'*': No such file or directory (os error 2)'|\
     'stat: can'\"'\"'t stat'*': No such file or directory'";
// A transfer has no observable byte progress until the remote temporary exists.
// Once it does, only verified growth of that file renews the idle deadline.
const TRANSFER_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
const TRANSFER_PROGRESS_POLL: Duration = Duration::from_secs(2);
// Once a child has exited or been killed, its pipes reach EOF unless another
// process inherited them and outlived it (a local ssh helper, say). Expiry
// fails the command on steps every install takes, so this exceeds the probe's
// 2 s: a ControlPersist check saw EOF about 0.5 s after exit, a thin margin
// under load, and a helper that lingers briefly used to cost only a delay.
// Ten seconds still ends an indefinite wait and frees the planning slot.
pub(super) const CAPTURE_PIPE_GRACE: Duration = Duration::from_secs(10);
pub(super) const MAX_CHILD_STREAM_BYTES: usize = 64 * 1024;
const POSITIVE_ABSENCE_EXIT: i32 = 75;
pub(super) const REMOTE_PROBE_MARKER: &str = "farhelm-probe-command-started-v1";
pub(super) const REMOTE_RESOLVED_PREFIX: &str = "farhelm-probe-resolved-v1:";
pub(super) const REACH_RECORD_MARKER: &str = "farhelm-reach-v1";
pub(super) const PAYLOAD_COPY_BUFFER: usize = 64 * 1024;

/// Probe-time transport plus the binary and state directory the stdio proxy
/// must use before any install plan exists.
#[derive(Debug, Clone)]
pub(crate) struct ProbeTarget {
    pub(super) transport: ProvisioningTarget,
    pub(super) probe_farhelm: PathBuf,
    pub(super) probe_state_dir: Option<PathBuf>,
}

/// What completing the protocol hello proves about discovery.
#[derive(Debug)]
pub(crate) enum ProbeObservation {
    Supervisor {
        build_version: String,
        host_identity: Option<String>,
        dial_farhelm: PathBuf,
        dial_state_dir: Option<PathBuf>,
        /// The host supervisor's database schema version, when it reports one.
        /// Update refuses a host whose schema is above the one this helm's
        /// supervisor opens; `None` (an older supervisor) is never refused.
        database_schema: Option<i64>,
    },
    /// The supervisor answered but refused this helm. Keep the dial
    /// coordinates so an explicit Add host confirmation can register it
    /// without installing anything.
    OwnedSupervisor {
        owner: HelmOwnerRefusal,
        build_version: String,
        host_identity: Option<String>,
        dial_farhelm: PathBuf,
        dial_state_dir: Option<PathBuf>,
    },
    /// A supervisor answered the hello but speaks a DIFFERENT protocol
    /// version, so the exchange stopped at the version refusal. Presence is
    /// PROVEN, since only a live supervisor sends a hello at all, and the
    /// skew payload carries its build. There is no host identity here: an old
    /// supervisor may report none, and one that a refused hello does report
    /// proves nothing (R-DMXPN). Consumers that need identity must decide
    /// explicitly what an unverifiable-but-present peer means for them.
    ///
    /// This variant is what makes UPDATE work on the hosts it exists for:
    /// a host left behind by a protocol bump is exactly the one the panel's
    /// update action must reach, and before this variant existed the skew
    /// refusal was misclassified as a transport failure ("the supervisor
    /// probe closed before hello completion"), making a skewed host
    /// un-updatable — found 2026-09-01 on the first real cross-protocol
    /// update attempt (protocol 12 host, protocol 14 helm).
    SkewedSupervisor {
        /// The peer's own build version, from the skew payload — what the
        /// hosts panel shows and what update logs name.
        peer_build: String,
        dial_farhelm: PathBuf,
        dial_state_dir: Option<PathBuf>,
        /// The database schema the skewed supervisor reported, if any, for
        /// the same Update refusal as [`ProbeObservation::Supervisor`]'s.
        database_schema: Option<i64>,
    },
    Absent,
}

/// Result of applying provisioning's positive-absence probe to the local row.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum LocalSupervisorDiscovery {
    /// A supervisor completed the protocol hello and should be reused as-is.
    Answering,
    /// Every probe failure was one the convergence classifier proves absent.
    Absent,
}

/// Discover the reserved local supervisor without installing or registering it.
///
/// Desktop startup uses the same hello and positive-absence classifier as the
/// shipped provisioning workflow. An answering supervisor is therefore an
/// ownership boundary: callers must reuse it rather than start a rival process.
pub async fn discover_local_supervisor(
    farhelm: &Path,
    state_dir: &Path,
) -> anyhow::Result<LocalSupervisorDiscovery> {
    let backend = SystemBackend::new(state_dir.to_path_buf());
    let target = ProbeTarget {
        transport: ProvisioningTarget::Local,
        probe_farhelm: farhelm.to_path_buf(),
        probe_state_dir: Some(state_dir.to_path_buf()),
    };
    match backend.probe(&target).await.map_err(anyhow::Error::new)? {
        ProbeObservation::Supervisor { .. } | ProbeObservation::OwnedSupervisor { .. } => {
            Ok(LocalSupervisorDiscovery::Answering)
        }
        // A skewed supervisor is still a supervisor OWNING the socket and
        // the state directory: starting a rival because we cannot talk to
        // it would be strictly worse than reusing it and letting the
        // connection manager surface the skew as the per-host state it
        // already has for exactly this situation.
        ProbeObservation::SkewedSupervisor { .. } => Ok(LocalSupervisorDiscovery::Answering),
        ProbeObservation::Absent => Ok(LocalSupervisorDiscovery::Absent),
    }
}

/// Host facts needed to select payloads and render absolute install paths,
/// including the native service-file directory and, on a Mac, launchd domain.
#[derive(Debug, Clone)]
pub(crate) struct Reach {
    pub(super) home: PathBuf,
    pub(super) user_unit_dir: PathBuf,
    pub(super) arch: PayloadTarget,
    /// The Linux `/etc/os-release` `ID`, empty when absent, or `macOS`.
    ///
    /// Informational only: nothing in this struct's construction branches
    /// on it, because it predicts none of the capabilities provisioning
    /// actually needs (the native payload, service manager and commands). It is
    /// carried through purely so the plan text can name the host it
    /// inspected — see `ProvisioningPlan::confirmation`.
    pub(super) distro_id: String,
    /// The inspected per-user launchd domain on a Mac. Kept in frozen plan
    /// actions so execution cannot switch the service to a different user.
    pub(super) launchd_domain: Option<String>,
}

/// Supported hosts continue to a plan; refusals retain a reason for the panel.
/// A Mac owned by its desktop app is refused without a competing-start remedy.
#[derive(Debug, Clone)]
pub(crate) enum ReachOutcome {
    Supported(Reach),
    Manual(String),
    /// The desktop app owns startup. Only the caller knows which
    /// operation to explain and which alternative is available.
    MacDesktopApp,
}

/// What [`ProvisioningBackend::inspect_uninstall`] found on the host.
///
/// Canonical paths resolve symlinks on the host, then normalize a second
/// name for the login's home only when both full paths name the same file.
/// Every uninstall guard consumes that spelling: the unit must be the file
/// removed, the running binary must be inside the removed lib folder, and
/// the state directory must stay outside it, which is also checked in the
/// spelling from before normalization and by file identity
/// ([`HostPath::under_removed`], which can only refuse). Aliases of other
/// folders remain distinct, per R-GKP1N's narrow uninstall exception.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UninstallInspection {
    /// One entry per asked path, in the order asked.
    pub(super) paths: Vec<HostPath>,
    /// The state directory a supervisor started without `--state-dir`
    /// picks on this host (`$XDG_STATE_HOME/farhelm` when that is absolute,
    /// `~/.local/state/farhelm` otherwise, the supervisor's own rule), as
    /// the same ssh environment the probe dials through resolves it.
    pub(super) default_state_dir: HostPath,
    /// The unit's `ActiveState` (`active`, `inactive`, `failed`, ...).
    /// systemd reports `inactive` for a unit it does not know.
    pub(super) unit_active_state: String,
    /// Where systemd loaded the unit from (`FragmentPath`), with its
    /// canonical form, or `None` when systemd knows no file for it. A
    /// unit loaded from anywhere but the plan's unit path is not the one
    /// uninstall would remove, and "no unit file left" says nothing about
    /// it.
    pub(super) unit_fragment: Option<HostPath>,
    /// The state directory that the service's running supervisor was started
    /// with, or `None` when no process runs under the service or its folder
    /// could not be read. `ActiveState` says only that some supervisor runs
    /// there; this says which one, so that uninstall can tell it from a
    /// second supervisor on the same account (R-Y1A56).
    pub(super) running_state_dir: Option<HostPath>,
    /// Mount points at or below an asked path's two spellings, octal escapes
    /// decoded as `readlink -f` would print them.
    pub(super) mounts: Vec<PathBuf>,
}

/// One path as the host sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct HostPath {
    pub(super) path: PathBuf,
    /// Whether anything is at the path (a dangling symlink counts).
    pub(super) exists: bool,
    /// Whether the path itself is a symlink (`[ -L ]`), dangling or not.
    /// Only the last component counts: a path under a symlinked parent is
    /// not one, because removing it reaches the real directory. Uninstall
    /// refuses a lib directory that is one, since `rm -rf` of the link
    /// would remove only the link and leave the installation behind.
    pub(super) symlink: bool,
    /// Whether the final component is a real directory. A symlink to a
    /// directory resolves to the same place but cannot justify folder advice.
    pub(super) dir: bool,
    /// The host's `readlink -f` answer, with a verified alternate home
    /// prefix rewritten to the login home's canonical spelling. No other
    /// folder aliases are folded. `None` means the host could not resolve
    /// the path (a missing parent, a symlink loop).
    pub(super) canonical: Option<PathBuf>,
    /// The host's `readlink -f` answer before home normalization, `None`
    /// exactly when `canonical` is; `inspect_uninstall` says why
    /// containment checks need it.
    pub(super) raw: Option<PathBuf>,
    /// Whether `raw`, or a folder above it, is the same file (`-ef`) as
    /// the folder uninstall would remove: containment no spelling shows,
    /// such as state and lib reached through different binds of the home.
    /// It only ever adds a refusal, never accepts an alias.
    pub(super) under_removed: bool,
}

impl UninstallInspection {
    /// Whether the supervisor unit is running or changing state, as opposed
    /// to stopped or unknown to systemd.
    pub(super) fn unit_running(&self) -> bool {
        !matches!(self.unit_active_state.as_str(), "inactive" | "failed")
    }
}

/// Idempotent actions distinguish useful no-ops and optional degradation
/// from ordinary completion in the progress record.
#[derive(Debug)]
pub enum ActionOutcome {
    Completed,
    Skipped(String),
    Degraded(String),
}

/// Usually startup output explains the failure. When SSH itself failed, its
/// diagnostic comes first and the shell advice follows as a separate observation.
#[derive(Debug)]
enum StartupDiagnosis {
    Primary,
    AfterSsh(StartupBannerError),
}

/// Keep host output separate from the explanation. REST progress needs to
/// escape stderr, and only the app can quote startup text from stdout.
#[derive(Debug)]
pub struct BackendFailure {
    /// Farhelm's single-line explanation. Bound and quote individual peer
    /// values before embedding them here. Applying the stderr cap to the
    /// whole sentence could cut off the remedy after a long quoted value.
    pub(crate) context: String,
    /// What the host printed, or with `own_detail` Farhelm's own reason.
    stderr: String,
    /// Set by [`Self::own`], so that [`Self::rendered`] doesn't present the
    /// detail as the host's words.
    own_detail: bool,
    incomplete_stderr: bool,
    /// The command or Attach wait reached its deadline. Callers distinguish
    /// this from a refusal without depending on the wording.
    timed_out: bool,
    safe_refusal: Option<crate::transport::SessionLimitRefusal>,
    /// A disconnected uninstall retry needs to distinguish a broken login
    /// shell from an unreachable host even when there's no printable excerpt.
    startup_reason: Option<StartupDiagnosis>,
    /// Only for the app. Neither the public reason nor any error formatter
    /// can contain this because automatic Update logs planning refusals.
    startup_excerpt: Option<Box<PreNulExcerpt>>,
    /// A malformed frame length can end a read before EOF, independently
    /// of how much room remains in the excerpt.
    incomplete_stdout: bool,
}

/// Internal refusal identity, assigned from the final guard rather than peer text.
pub(super) const DESTINATION_CHANGED: &str = "destination changed before replacement";

/// A second merge cannot fix this. Only the fixed diagnosis may cross
/// the upload boundary, since the document sent on stdin can contain tokens.
pub(super) const NOT_REGULAR: &str = "the destination is a symlink or not a regular file";

const CLEANUP_FAILED: &str = "; temporary cleanup also failed";

/// Snapshot of a settings destination before merging its bytes. The Claude
/// first-run file may be linked by the recipe image, so it needs a physical
/// file at the selected path before replacement is allowed.
#[derive(Clone, Copy)]
pub(crate) struct ExpectedSettings<'a> {
    pub(super) hash: Option<&'a str>,
    pub(super) regular_only: bool,
}

impl std::fmt::Display for BackendFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.rendered())
    }
}

impl std::error::Error for BackendFailure {}

impl BackendFailure {
    /// Podman knows which proxy credentials or verification digests the
    /// command could echo. Mask them while exact matches are still possible,
    /// before `rendered` escapes the text or truncates it inside a secret.
    pub(crate) fn map_stderr(mut self, sanitize: impl FnOnce(&str) -> String) -> Self {
        // A failed drain can cut a password or challenge in two. The
        // masker knows only the whole value. A normal exit can still
        // have a complete diagnostic without a trailing newline.
        if self.incomplete_stderr {
            self.stderr
                .truncate(self.stderr.rfind('\n').map_or(0, |i| i + 1));
        }
        self.stderr = sanitize(&self.stderr);
        self
    }

    /// A failed capture has no reliable exit status or stdout. Pass its
    /// stderr through the same per-line formatter as a completed command.
    /// Callers must mask private inputs with `map_stderr` first.
    pub(crate) fn into_capture_output(self) -> CommandResult {
        CommandResult {
            code: None,
            signal: None,
            stdout: Vec::new(),
            stderr: self.stderr,
        }
    }

    pub(super) fn new(context: impl Into<String>, stderr: impl Into<String>) -> Self {
        Self {
            context: context.into(),
            stderr: stderr.into(),
            own_detail: false,
            incomplete_stderr: false,
            timed_out: false,
            safe_refusal: None,
            startup_excerpt: None,
            startup_reason: None,
            incomplete_stdout: false,
        }
    }

    /// A failure on Farhelm's side: `detail` is a local error's text or
    /// Farhelm's own reason, not something the host printed.
    ///
    /// The detail stays out of `context` even so. Podman setup passes the
    /// context on as a public reason, while the detail goes through the same
    /// masking, bounding and escaping as host output. A reason that needs none
    /// of that because Farhelm wrote all of it is a [`Self::new`] with the
    /// whole sentence as context and no second part.
    pub(super) fn own(context: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            own_detail: true,
            ..Self::new(context, detail)
        }
    }

    /// A command that was still running at its deadline and was ended there.
    fn timed_out(context: &str) -> Self {
        Self {
            timed_out: true,
            ..Self::new(format!("{context} timed out"), "")
        }
    }

    /// Setup and Update keep this wording. A new environment launch can
    /// still recover the connection error before it removes the host.
    pub(super) fn attach_timeout() -> Self {
        Self {
            timed_out: true,
            ..Self::new("timed out waiting for the supervisor to connect", "")
        }
    }

    /// Whether the operation got no answer in time, as opposed to failing.
    pub(super) fn is_timeout(&self) -> bool {
        self.timed_out
    }

    /// Lead with what the caller could not do, keeping this failure's own text
    /// as the detail. That text is Farhelm's, so it stays out of the half that
    /// is shown as the host's stderr. The session-limit refusal stays as it
    /// is: it already names its cause and the remedy.
    pub(super) fn explained_as(self, context: &str) -> Self {
        if self.safe_refusal.is_some() {
            return self;
        }
        Self {
            context: format!("{context}: {}", self.context),
            ..self
        }
    }

    /// Keep the prefix for ordinary commands. Only callers masking
    /// private data need to know the last line might be incomplete.
    fn failed_drain(context: &str, failure: DrainFailure) -> Self {
        let mut error = Self::new(
            format!("reading {context} {} ({})", failure.stream, failure.detail),
            String::from_utf8_lossy(&failure.prefix),
        );
        error.incomplete_stderr = failure.stream == "stderr";
        error
    }

    /// A failed cleanup adds context but leaves the install guard's
    /// refusal intact. Only compare against locally assigned reasons here.
    pub(super) fn install_refused(&self, reason: &str) -> bool {
        self.context
            .strip_suffix(CLEANUP_FAILED)
            .unwrap_or(&self.context)
            == reason
    }

    /// Both the shell and probe call this only for a refusal classified
    /// by `nested_session_failure`, which requires an observed SSH exit 255.
    /// Keep the bare diagnosis for uploads and add the status in `rendered`.
    fn session_limit(reason: crate::transport::SessionLimitRefusal, stderr: String) -> Self {
        Self {
            context: reason.to_string(),
            stderr,
            own_detail: false,
            incomplete_stderr: false,
            timed_out: false,
            safe_refusal: Some(reason),
            startup_excerpt: None,
            startup_reason: None,
            incomplete_stdout: false,
        }
    }

    /// Secret-bearing uploads suppress peer diagnostics. Only the locally
    /// typed session-limit diagnosis survives, even if stderr looks identical.
    pub(crate) fn redacted_reason(&self, fallback: &str) -> String {
        if self.safe_refusal.is_some() {
            self.context.clone()
        } else {
            fallback.to_owned()
        }
    }

    /// Keep the diagnosis usable in logs, with any permitted host output
    /// separate until we know we're building an app response.
    fn startup(
        route: &RemoteRoute,
        reason: StartupBannerError,
        excerpt: PreNulExcerpt,
        status: &str,
        stderr: String,
    ) -> Self {
        Self::new(format!("{reason} ({status})"), stderr).with_startup(
            route,
            StartupDiagnosis::Primary,
            excerpt,
        )
    }

    /// The same disclosure rule applies whether startup output is the
    /// primary diagnosis or accompanies an SSH failure (R-7WGKD).
    fn with_startup(
        mut self,
        route: &RemoteRoute,
        diagnosis: StartupDiagnosis,
        excerpt: PreNulExcerpt,
    ) -> Self {
        self.startup_reason = Some(diagnosis);
        if route.may_show_setup_stdout() && !excerpt.bytes().is_empty() {
            self.startup_excerpt = Some(Box::new(excerpt));
        }
        self
    }

    /// The startup diagnosis survives wrapping and withholding the excerpt.
    pub(super) fn is_startup_failure(&self) -> bool {
        self.startup_reason.is_some()
    }

    /// A command's final line terminator would show up as a stray escape
    /// in delivery warnings. Keep blank lines within the output and lone
    /// carriage returns, which still need escaping.
    fn detail(&self) -> &str {
        self.stderr
            .strip_suffix("\r\n")
            .or_else(|| self.stderr.strip_suffix('\n'))
            .unwrap_or(&self.stderr)
    }

    /// Keep the lines of a step's explanation in the setup dialog and Hosts.
    /// When startup advice accompanies an SSH failure, put it below SSH's
    /// diagnostic, with any quoted shell output on a line between them.
    pub(super) fn rendered_for_app(&self) -> String {
        let detail = display_lines(self.detail());
        let excerpt = self.app_excerpt();
        if let Some(StartupDiagnosis::AfterSsh(reason)) = &self.startup_reason {
            return format!("{}{excerpt}\n{reason}", self.render_diagnostic(&detail, ""));
        }
        self.render_diagnostic(&detail, &excerpt)
    }

    /// Startup stdout is a separate, quoted value even in the app. Escape
    /// any invisible characters left in the quote by Debug.
    fn app_excerpt(&self) -> String {
        let Some(excerpt) = &self.startup_excerpt else {
            return String::new();
        };
        let bytes = excerpt.bytes();
        let text = String::from_utf8_lossy(&bytes[..bytes.len().min(EXCERPT_LIMIT)]);
        let quote = display_line(&peer_text(&text));
        let cut = if self.incomplete_stdout || excerpt.truncated() || bytes.len() > EXCERPT_LIMIT {
            " (truncated)"
        } else {
            ""
        };
        let label = match self.startup_reason {
            Some(StartupDiagnosis::AfterSsh(_)) => "\nhost stdout:",
            _ => "; host stdout:",
        };
        format!("{label} {quote}{cut}")
    }

    /// Logs and delivery warnings need the diagnosis on one line.
    /// This is also Display, so it must never include the stdout excerpt.
    /// Stderr must already be safe to show. Podman masks proxy secrets
    /// first with `map_stderr`. Credential uploads use `redacted_reason`.
    pub(crate) fn rendered(&self) -> String {
        // Context can contain Farhelm's numbered recovery instructions.
        // Keep their line breaks in the app and fold them here without
        // applying the host output size limit to our own instructions.
        let diagnostic = self
            .render_diagnostic(&display_line(self.detail()), "")
            .replace("\r\n", " ")
            .replace(['\r', '\n'], " ");
        if let Some(StartupDiagnosis::AfterSsh(reason)) = &self.startup_reason {
            let gap = farhelm_proto::text::sentence_gap(&diagnostic);
            return format!("{diagnostic}{gap}{reason}");
        }
        diagnostic
    }

    /// Attribute only the host's words to stderr. A local error can also
    /// include a path or command, so both sources need the same escaping.
    fn render_diagnostic(&self, detail: &str, excerpt: &str) -> String {
        let status = if self.safe_refusal.is_some() {
            " (SSH exit status 255)"
        } else {
            ""
        };
        if detail.is_empty() {
            format!("{}{status}{excerpt}", self.context)
        } else {
            let source = if self.own_detail { "" } else { "host stderr: " };
            let separator = if !excerpt.is_empty() {
                ";"
            } else if self.own_detail {
                ":"
            } else {
                " —"
            };
            format!(
                "{}{status}{excerpt}{separator} {source}{detail}",
                self.context
            )
        }
    }
}

/// The latest (received, total) byte counts for a binary upload. Until
/// the remote file grows there's no progress to display.
pub(crate) type TransferProgress = tokio::sync::watch::Sender<Option<(u64, u64)>>;

/// The system-facing half of provisioning. Tests replace it with a recorder
/// for failure taxonomy and linger behavior; real transport tests use the
/// production implementation with only linger faked.
#[async_trait]
pub(crate) trait ProvisioningBackend: Send + Sync {
    /// Prepare the SSH address, host keys and policy of a Tailscale peer together, for a plan or a confirmed run to
    /// keep for all of its commands.
    async fn prepare_tailscale_access(
        &self,
        state_dir: &Path,
        destination: &str,
    ) -> anyhow::Result<crate::ssh::tailscale::TailscaleSshAccess> {
        crate::ssh::tailscale::TailscaleSshAccess::prepare(state_dir, destination).await
    }

    /// Remove the temporary copies that interrupted installs left in
    /// `directory`: the regular files named `prefix` and a canonical UUID.
    ///
    /// An install's own sweep only logs a failure. Credential delivery needs
    /// the result on replacement as well as removal, since a temporary copy
    /// can still hold a token the user withdrew
    /// (R-42X20). The caller must own the prefix and keep installs of that file
    /// out meanwhile.
    async fn remove_temporary_copies(
        &self,
        _target: &ProvisioningTarget,
        _directory: &Path,
        _prefix: &str,
    ) -> Result<(), BackendFailure> {
        Err(BackendFailure::new(
            "this backend cannot remove the managed credential file",
            "",
        ))
    }

    /// Remove one Farhelm-owned credential file. Absence is already clean.
    async fn remove_owned_file(
        &self,
        _target: &ProvisioningTarget,
        _path: &Path,
    ) -> Result<(), BackendFailure> {
        Err(BackendFailure::new(
            "this backend cannot remove the managed credential file",
            "",
        ))
    }

    /// Configure gh's own github.com helper without receiving a token. A host
    /// without gh has nothing to configure, which is a success (R-3241S).
    async fn setup_github_git(&self, _target: &ProvisioningTarget) -> Result<(), BackendFailure> {
        Err(BackendFailure::new(
            "this backend cannot configure the GitHub helper",
            "",
        ))
    }
    /// Recover the physical login home for agent settings. Claude keys its
    /// project state by canonical paths. This probe never changes the host.
    async fn host_home(&self, _target: &ProvisioningTarget) -> Result<PathBuf, BackendFailure> {
        Err(BackendFailure::new(
            "this backend cannot read the sandbox home",
            "",
        ))
    }
    /// Wait for the gateway after the API reports Running, without changing
    /// services or files. Prepared clones must be reachable before admission
    /// and credential delivery; unsupported backends refuse that boundary.
    async fn wait_tensorlake_ssh(
        &self,
        _target: &ProvisioningTarget,
    ) -> Result<(), BackendFailure> {
        Err(BackendFailure::new(
            "this backend cannot wait for Tensorlake SSH",
            "",
        ))
    }

    /// Prepare a newly created sandbox's user manager and return its home.
    /// Unsupported backends fail explicitly rather than skipping preparation.
    async fn prepare_tensorlake_sandbox(
        &self,
        _target: &ProvisioningTarget,
    ) -> Result<PathBuf, BackendFailure> {
        Err(BackendFailure::new(
            "this backend cannot prepare Tensorlake sandboxes",
            "",
        ))
    }

    /// Read at most 1 MiB, distinguishing an absent file from an unreadable
    /// one. Implementations must never quote the contents in their errors.
    async fn read_small_file(
        &self,
        _target: &ProvisioningTarget,
        _path: &Path,
    ) -> Result<Option<Vec<u8>>, BackendFailure> {
        Err(BackendFailure::new(
            "this backend cannot read agent settings",
            "",
        ))
    }

    /// Refuse a copied supervisor state before starting it under another
    /// host. Reruns of the same host may keep its own state.
    async fn refuse_copied_supervisor(
        &self,
        _target: &ProvisioningTarget,
        _state_dir: &Path,
    ) -> Result<(), BackendFailure> {
        Err(BackendFailure::new(
            "this backend cannot check copied supervisor state",
            "",
        ))
    }
    /// Leave the installed supervisor enabled for clone boot, but stop all
    /// of its processes and remove its entire planned state before capture.
    /// Success also verifies state absence and clears machine-id. Injected
    /// backends must opt in explicitly; ordinary setup never needs this proof.
    async fn finish_snapshot_install(
        &self,
        _target: &ProvisioningTarget,
        _unit: &str,
        _state_dir: &Path,
    ) -> Result<(), BackendFailure> {
        Err(BackendFailure::new(
            "this backend cannot verify a prepared snapshot installation",
            "",
        ))
    }

    async fn probe(&self, target: &ProbeTarget) -> Result<ProbeObservation, BackendFailure>;

    /// Ask the `farhelm` program installed on the host for its version, for a
    /// host where [`Self::probe`] found nothing answering (R-V0PFN).
    ///
    /// `None` when there is no program, or it doesn't answer as R-1ABB0
    /// says. Setup and Update go ahead on such a host (R-V0PFN), so that must
    /// not read as a failure. A connection that failed, or a program that didn't answer
    /// in time, is an error: neither says which version is installed. The
    /// default suits backends with no installed program to ask.
    async fn installed_version(
        &self,
        _target: &ProbeTarget,
    ) -> Result<Option<String>, BackendFailure> {
        Ok(None)
    }

    async fn inspect(&self, target: &ProbeTarget) -> Result<ReachOutcome, BackendFailure>;
    async fn ensure_directories(
        &self,
        target: &ProvisioningTarget,
        directories: &[DirectorySpec],
    ) -> Result<ActionOutcome, BackendFailure>;
    /// Transfer the `farhelm` payload into its nonce temporary before
    /// installation. Local plans have no upload action and must not call
    /// this method.
    async fn upload_path(
        &self,
        target: &ProvisioningTarget,
        payload: &PreparedPayload,
        destination: &Path,
        temporary: &Path,
    ) -> Result<ActionOutcome, BackendFailure>;
    /// A host run can show the amount received while the upload is in
    /// flight. Backends without remote size reports leave the step alone.
    async fn upload_path_with_progress(
        &self,
        target: &ProvisioningTarget,
        payload: &PreparedPayload,
        destination: &Path,
        temporary: &Path,
        _progress: TransferProgress,
    ) -> Result<ActionOutcome, BackendFailure> {
        self.upload_path(target, payload, destination, temporary)
            .await
    }
    async fn install_path(
        &self,
        target: &ProvisioningTarget,
        payload: &PreparedPayload,
        destination: &Path,
        temporary: &Path,
        mode: u32,
    ) -> Result<ActionOutcome, BackendFailure>;
    /// Install bytes without an old-generation condition, retaining ordinary
    /// provisioning convergence and mode repair for non-settings callers.
    async fn install_bytes(
        &self,
        target: &ProvisioningTarget,
        content: &[u8],
        destination: &Path,
        temporary: &Path,
        mode: u32,
    ) -> Result<ActionOutcome, BackendFailure> {
        self.install_bytes_checked(target, content, destination, temporary, mode, None)
            .await
    }
    /// No expectation is unconditional. An expectation requires either absence
    /// or the old bytes at the final rename boundary and can forbid replacing links.
    async fn install_bytes_checked(
        &self,
        target: &ProvisioningTarget,
        content: &[u8],
        destination: &Path,
        temporary: &Path,
        mode: u32,
        expected: Option<ExpectedSettings<'_>>,
    ) -> Result<ActionOutcome, BackendFailure>;
    async fn daemon_reload(
        &self,
        target: &ProvisioningTarget,
    ) -> Result<ActionOutcome, BackendFailure>;
    async fn enable_now(
        &self,
        target: &ProvisioningTarget,
        unit: &str,
        unit_path: &Path,
    ) -> Result<ActionOutcome, BackendFailure>;
    async fn enable_linger(
        &self,
        target: &ProvisioningTarget,
    ) -> Result<ActionOutcome, BackendFailure>;
    async fn restart(
        &self,
        target: &ProvisioningTarget,
        unit: &str,
    ) -> Result<ActionOutcome, BackendFailure>;

    /// Start or refresh only the frozen per-user launchd registration.
    async fn launch_agent(
        &self,
        _target: &ProvisioningTarget,
        _domain: &str,
        _label: &str,
        _plist: &Path,
        _refresh: bool,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(BackendFailure::new(
            "this backend does not support launchd",
            "",
        ))
    }

    /// End a launchd supervisor and confirm its owned terminal hosts ended.
    async fn stop_launch_agent(
        &self,
        _target: &ProvisioningTarget,
        _domain: &str,
        _label: &str,
        _farhelm: &Path,
        _state: &Path,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(BackendFailure::new(
            "this backend does not support launchd",
            "",
        ))
    }

    /// Read, without changing anything, what UNINSTALL needs to know about
    /// the installation on the target: which of `paths` exist, whether each
    /// is itself a symlink, and where they really lead, the state directory
    /// a supervisor started without `--state-dir` would use there, and the
    /// supervisor unit's run state and loaded unit-file location. Each path
    /// also says whether it lies in `removed`, the folder the uninstall
    /// would delete, by file identity rather than spelling
    /// ([`HostPath::under_removed`]). See [`UninstallInspection`].
    /// `launchd_domain` selects a Mac job label in `unit`; `None` keeps the
    /// existing Linux unit inspection. The domain is frozen by host inspection,
    /// never inferred from the session which later executes the uninstall.
    async fn inspect_uninstall(
        &self,
        target: &ProvisioningTarget,
        unit: &str,
        launchd_domain: Option<&str>,
        paths: &[&Path],
        removed: &Path,
    ) -> Result<UninstallInspection, BackendFailure>;
    /// Disable the supervisor unit without stopping it.
    async fn disable(
        &self,
        target: &ProvisioningTarget,
        unit: &str,
    ) -> Result<ActionOutcome, BackendFailure>;
    /// Delete the supervisor unit file; an absent file is a skip.
    async fn remove_unit(
        &self,
        target: &ProvisioningTarget,
        destination: &Path,
    ) -> Result<ActionOutcome, BackendFailure>;
    /// Stop the supervisor, then end the terminal hosts of `state_dir` with
    /// the installed `farhelm_program`. Planning removes and reloads the
    /// unit first; an inactive unit skips only the systemd command, since
    /// its hosts may survive. Failure to confirm every host stopped fails
    /// the step and permits retry.
    async fn stop(
        &self,
        target: &ProvisioningTarget,
        unit: &str,
        farhelm_program: &Path,
        state_dir: &Path,
    ) -> Result<ActionOutcome, BackendFailure>;
    /// Delete one directory tree; an absent one is a skip, and one that is
    /// itself a symlink is refused rather than unlinked, because removing
    /// the link would leave the tree it points to behind.
    async fn remove_directory(
        &self,
        target: &ProvisioningTarget,
        path: &Path,
    ) -> Result<ActionOutcome, BackendFailure>;

    /// Let a deliberately injected backend complete attachment without a
    /// real manager transport. Production returns `None`, preserving the
    /// manager-owned attach path below.
    async fn injected_attach(
        &self,
        _target: &ProvisioningTarget,
    ) -> Result<Option<ActionOutcome>, BackendFailure> {
        Ok(None)
    }
}

/// Offline provisioning backend used by test-built helms that did not inject
/// a backend explicitly.
///
/// Matches [`crate::tensorlake::shell::OfflineShell`] and the offline
/// Tensorlake API selected in `Tensorlake::production_with_delivery`: unit
/// tests that assemble a helm through [`super::ProductionProvisioning::new`]
/// (such as `rest_harness`) must never spawn real `ssh` against fixture
/// hostnames like `*.sandbox.tensorlake.ai`, which resolve on the public
/// internet and can stall credential delivery for the full
/// [`COMMAND_TIMEOUT`] budget. Tests that intentionally exercise
/// [`SystemBackend`] construct it directly.
#[cfg(test)]
pub(super) struct OfflineBackend;

#[cfg(test)]
impl OfflineBackend {
    fn unavailable() -> BackendFailure {
        BackendFailure::new("this test helm has no provisioning transport", "")
    }
}

#[cfg(test)]
#[async_trait]
impl ProvisioningBackend for OfflineBackend {
    async fn prepare_tailscale_access(
        &self,
        _state_dir: &Path,
        _destination: &str,
    ) -> anyhow::Result<crate::ssh::tailscale::TailscaleSshAccess> {
        anyhow::bail!("this test helm has no provisioning transport")
    }

    async fn probe(&self, _target: &ProbeTarget) -> Result<ProbeObservation, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn inspect(&self, _target: &ProbeTarget) -> Result<ReachOutcome, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn ensure_directories(
        &self,
        _target: &ProvisioningTarget,
        _directories: &[DirectorySpec],
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn upload_path(
        &self,
        _target: &ProvisioningTarget,
        _payload: &PreparedPayload,
        _destination: &Path,
        _temporary: &Path,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn install_path(
        &self,
        _target: &ProvisioningTarget,
        _payload: &PreparedPayload,
        _destination: &Path,
        _temporary: &Path,
        _mode: u32,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn install_bytes_checked(
        &self,
        _target: &ProvisioningTarget,
        _content: &[u8],
        _destination: &Path,
        _temporary: &Path,
        _mode: u32,
        _expected: Option<ExpectedSettings<'_>>,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn daemon_reload(
        &self,
        _target: &ProvisioningTarget,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn enable_now(
        &self,
        _target: &ProvisioningTarget,
        _unit: &str,
        _unit_path: &Path,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn enable_linger(
        &self,
        _target: &ProvisioningTarget,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn restart(
        &self,
        _target: &ProvisioningTarget,
        _unit: &str,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn inspect_uninstall(
        &self,
        _target: &ProvisioningTarget,
        _unit: &str,
        _launchd_domain: Option<&str>,
        _paths: &[&Path],
        _removed: &Path,
    ) -> Result<UninstallInspection, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn disable(
        &self,
        _target: &ProvisioningTarget,
        _unit: &str,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn remove_unit(
        &self,
        _target: &ProvisioningTarget,
        _destination: &Path,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn stop(
        &self,
        _target: &ProvisioningTarget,
        _unit: &str,
        _farhelm_program: &Path,
        _state_dir: &Path,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(Self::unavailable())
    }

    async fn remove_directory(
        &self,
        _target: &ProvisioningTarget,
        _path: &Path,
    ) -> Result<ActionOutcome, BackendFailure> {
        Err(Self::unavailable())
    }
}

/// Optional linger is the one host action real transport tests must not run
/// against the developer's account.
#[derive(Clone)]
pub(super) enum LingerBehavior {
    Real,
    #[cfg(any(test, feature = "test-seams"))]
    Simulated(Result<(), String>),
}

/// Production process and file operations for both supported transports.
pub struct SystemBackend {
    pub(super) control_dir: PathBuf,
    pub(super) linger: LingerBehavior,
    pub(super) launcher: Arc<dyn CommandLauncher>,
    pub(super) runtime_units: bool,
    /// Reused preparer names must never ride a previous sandbox's SSH master.
    pub(super) one_shot: bool,
    /// Serving probes identify their helm. The desktop's pre-registry
    /// socket discovery only determines if a supervisor is present.
    pub(super) helm_store: Option<crate::store::HelmStore>,
    #[cfg(test)]
    pub(super) fail_before_rename: bool,
}

/// Process-creation seam that tests use to exercise production classifiers
/// without invoking a real SSH endpoint. Test launchers that stand in for
/// `ssh` go through `super::ssh_stand_in`, which gives the helm's pipes the
/// lifetimes a real shared connection gives them; the one exception is a
/// test that builds a deliberately unmeasured shape and says so.
pub trait CommandLauncher: Send + Sync {
    fn spawn(
        &self,
        command: &mut tokio::process::Command,
    ) -> std::io::Result<tokio::process::Child>;
}

/// Ordinary launcher: all lifecycle and stream policy stays with the caller.
pub(crate) struct SystemLauncher;

impl CommandLauncher for SystemLauncher {
    fn spawn(
        &self,
        command: &mut tokio::process::Command,
    ) -> std::io::Result<tokio::process::Child> {
        command.spawn()
    }
}

/// Put a command and any helpers it spawns in a disposable process group.
/// A shell timeout must stop the actual mutator, not only its waiting shell.
pub(crate) fn isolate_process_group(command: &mut tokio::process::Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.as_std_mut().process_group(0);
    }
}

impl SystemBackend {
    /// Remove only abandoned Farhelm staging files for one destination.
    ///
    /// The nonce is part of the filename so a killed install can leave a
    /// payload behind after its owning task disappears.  Matching the exact
    /// destination basename and canonical UUID shape keeps this best-effort
    /// sweep from treating an unrelated dotfile as ours.
    async fn cleanup_orphaned_temporaries(
        &self,
        target: &ProvisioningTarget,
        destination: &Path,
    ) -> Result<(), BackendFailure> {
        let Some(name) = destination.file_name().and_then(|name| name.to_str()) else {
            return Ok(());
        };
        let prefix = format!(".{name}.farhelm-tmp-");
        match target {
            ProvisioningTarget::Local => {
                let Some(parent) = destination.parent() else {
                    return Ok(());
                };
                let mut entries = match tokio::fs::read_dir(parent).await {
                    Ok(entries) => entries,
                    Err(error) => {
                        warn!(directory = %parent.display(), %error, "could not inspect Farhelm temporary files");
                        return Ok(());
                    }
                };
                loop {
                    let entry = match entries.next_entry().await {
                        Ok(Some(entry)) => entry,
                        Ok(None) => break,
                        Err(error) => {
                            warn!(directory = %parent.display(), %error, "could not finish inspecting Farhelm temporary files");
                            break;
                        }
                    };
                    let path = entry.path();
                    let Some(candidate) = path.file_name().and_then(|name| name.to_str()) else {
                        continue;
                    };
                    let Some(suffix) = candidate.strip_prefix(&prefix) else {
                        continue;
                    };
                    let Ok(uuid) = uuid::Uuid::parse_str(suffix) else {
                        continue;
                    };
                    if uuid.to_string() != suffix {
                        continue;
                    }
                    let metadata = match tokio::fs::symlink_metadata(&path).await {
                        Ok(metadata) => metadata,
                        Err(error) => {
                            warn!(path = %path.display(), %error, "could not inspect a Farhelm temporary file");
                            continue;
                        }
                    };
                    if !metadata.file_type().is_file() {
                        continue;
                    }
                    if let Err(error) = tokio::fs::remove_file(&path).await {
                        warn!(path = %path.display(), %error, "could not remove an orphaned Farhelm temporary file");
                    }
                }
            }
            ProvisioningTarget::Remote { .. } => {
                let Some(parent) = destination.parent() else {
                    return Ok(());
                };
                let script = match orphan_cleanup_script(parent, &prefix) {
                    Ok(script) => script,
                    Err(error) => {
                        warn!(directory = %parent.display(), %error, "could not construct Farhelm temporary-file cleanup");
                        return Ok(());
                    }
                };
                if let Err(error) = self
                    .require_shell(target, &script, "cleaning orphaned Farhelm temporary files")
                    .await
                {
                    warn!(error = ?error.rendered(), "could not complete orphaned Farhelm temporary-file cleanup");
                }
            }
        }
        Ok(())
    }

    /// Production uses the real optional linger action.
    pub(super) fn new(control_dir: PathBuf) -> Self {
        Self {
            control_dir,
            linger: LingerBehavior::Real,
            launcher: Arc::new(SystemLauncher),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            #[cfg(test)]
            fail_before_rename: false,
        }
    }

    /// Make provisioning probes use the same identity as host connections.
    pub(super) fn with_helm_store(mut self, store: crate::store::HelmStore) -> Self {
        self.helm_store = Some(store);
        self
    }

    /// Use a new SSH transport for every preparer command, including inspect
    /// and uploads. The normal host backend keeps its shared connection.
    pub(super) fn one_shot(control_dir: PathBuf) -> Self {
        Self {
            one_shot: true,
            ..Self::new(control_dir)
        }
    }

    /// Real transport tests replace only linger; every install and systemd
    /// action around it still reaches the host. Runtime-only unit links keep
    /// the fixture's unit file out of the user's persistent configuration.
    #[cfg(feature = "test-seams")]
    pub fn with_simulated_linger(
        control_dir: PathBuf,
        result: Result<(), String>,
        runtime_units: bool,
    ) -> Self {
        Self {
            linger: LingerBehavior::Simulated(result),
            runtime_units,
            ..Self::new(control_dir)
        }
    }

    /// Keep the real executor in charge of the command and its pipes
    /// while a test records or redirects the actual spawn.
    #[cfg(feature = "test-seams")]
    pub fn with_launcher(mut self, launcher: Arc<dyn CommandLauncher>) -> Self {
        self.launcher = launcher;
        self
    }

    /// Build every remote operation through the shared route lowering.
    /// Ordinary host work rides provisioning's own shared connection;
    /// preparation uses one-shot connections because its sandbox name recurs.
    ///
    /// The separate connection is what lets provisioning run while the helm
    /// is connected on a host whose sshd allows one session per connection:
    /// the supervisor connection's master spends that session on the
    /// long-lived proxy (see the `crate::ssh` module docs). Every caller in
    /// this file goes through here, including inspect and uploads, so no
    /// preparation step can accidentally reuse a previous sandbox's master.
    ///
    /// Nested container commands borrow the place's supervisor master, as
    /// defined by the route. They never open a provisioning master there.
    /// The wrapper's tag lets the caller recover the real script status even
    /// when the transport reports a different one. Keep the marker the route
    /// actually used, since a local Podman exec has no login shell.
    pub(super) async fn remote_command(
        &self,
        route: &crate::access::RemoteRoute,
        remote_command: String,
        prepared: Option<&crate::ssh::SshAccess>,
    ) -> anyhow::Result<(tokio::process::Command, CommandMarkers)> {
        let policy = if self.one_shot {
            crate::access::ConnectionPolicy::OneShot
        } else {
            crate::access::ConnectionPolicy::Shared(crate::ssh::SharedConnection::Provisioning)
        };
        let tag = Tag::new();
        let script = tag.wrap(&format!("{REMOTE_RUNTIME_PREFIX}{remote_command}"));
        let command = route
            .command_with_access(
                &self.control_dir,
                policy,
                crate::access::RemoteCommand::Script(&script),
                prepared,
            )
            .await?;
        Ok((
            command.command(),
            CommandMarkers {
                tag,
                stdout: command.marker,
            },
        ))
    }

    /// Existing SSH-focused fixtures exercise the same route lowering while
    /// keeping their authentication and destination inputs explicit.
    #[cfg(test)]
    pub(super) async fn ssh_command(
        &self,
        destination: &str,
        access: crate::ssh::SshAccessKind,
        script: String,
    ) -> anyhow::Result<tokio::process::Command> {
        self.remote_command(
            &crate::access::RemoteRoute::Ssh {
                destination: destination.into(),
                access,
            },
            script,
            None,
        )
        .await
        .map(|(command, _)| command)
    }

    /// Fetch the user manager's `XDG_CONFIG_HOME` from the host and choose
    /// the unit directory it loads units from (see
    /// [`manager_unit_dir_from_probe`]).
    ///
    /// `show-environment` doubles as the "is there a usable manager" probe
    /// the reach check always made; `busctl` then supplies the value itself
    /// when the user bus answers, and `show-environment`'s own line stands in
    /// when it does not.
    ///
    /// Only the `XDG_CONFIG_HOME` line leaves the host. The manager's
    /// environment can hold credentials and values of any size, and the
    /// whole block would travel into diagnostics a failure renders for the
    /// hosts panel, and past the capture limit for host output. `busctl`'s
    /// pretty JSON puts each array element on a line of its own (a newline
    /// in a value is escaped), and `show-environment` prints one variable per
    /// line, so a line filter picks exactly the one entry.
    async fn manager_unit_dir_choice(
        &self,
        target: &ProbeTarget,
    ) -> Result<ManagerUnitDir, BackendFailure> {
        let busctl = crate::units::MANAGER_ENVIRONMENT_BUSCTL_ARGS
            .iter()
            .map(|arg| {
                crate::ssh::shell_quote(if *arg == "--json=short" {
                    "--json=pretty"
                } else {
                    arg
                })
            })
            .collect::<Vec<_>>()
            .join(" ");
        let script = format!(
            "if se=$(systemctl --user show-environment 2>/dev/null); then \
               if bj=$(busctl --user {busctl} 2>/dev/null); then \
                 printf 'busctl\\0'; \
                 printf '%s\\n' \"$bj\" | grep '^[[:space:]]*\"XDG_CONFIG_HOME=' | head -n 1; \
               else \
                 printf 'show-environment\\0'; \
                 printf '%s\\n' \"$se\" | grep '^XDG_CONFIG_HOME=' | head -n 1; \
               fi; \
               printf '\\0'; \
             else printf 'unavailable\\0\\0'; fi"
        );
        let output = self
            .run_shell(&target.transport, &script, COMMAND_TIMEOUT)
            .await?;
        if output.code != Some(0) {
            return Err(BackendFailure::new(
                "reading the systemd user manager's environment failed",
                output.stderr,
            ));
        }
        manager_unit_dir_from_probe(&output.stdout)
    }

    /// Run one bounded shell script locally or through a route, retaining output
    /// for structured parsing and escaped diagnostics.
    pub(super) async fn run_shell(
        &self,
        target: &ProvisioningTarget,
        script: &str,
        timeout: Duration,
    ) -> Result<CommandResult, BackendFailure> {
        let (mut command, status_tag) = match target {
            ProvisioningTarget::Local => {
                let mut command = tokio::process::Command::new("sh");
                command.args(["-c", script]);
                (command, None)
            }
            ProvisioningTarget::Remote { route, prepared } => self
                .remote_command(route, script.to_string(), prepared.as_deref())
                .await
                .map(|(command, tag)| (command, Some((route, tag))))
                .map_err(|error| {
                    BackendFailure::own("building the remote command", error.to_string())
                })?,
        };
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        isolate_process_group(&mut command);
        let child = self
            .launcher
            .spawn(&mut command)
            .map_err(|error| BackendFailure::own("spawning the host command", error.to_string()))?;
        let (output, startup) = capture_child_with_status(
            child,
            timeout,
            "the host command",
            status_tag.as_ref().map(|(_, markers)| &markers.tag),
            status_tag
                .as_ref()
                .and_then(|(_, markers)| markers.stdout.as_ref()),
        );
        let output = output.await?;
        match status_tag {
            Some((route, markers)) => output.resolve_remote_status(route, &markers.tag, &startup),
            None => Ok(output),
        }
    }

    /// Require a zero exit status while preserving the host's stderr.
    pub(super) async fn require_shell(
        &self,
        target: &ProvisioningTarget,
        script: &str,
        context: &str,
    ) -> Result<CommandResult, BackendFailure> {
        self.require_shell_within(target, script, context, COMMAND_TIMEOUT)
            .await
    }

    /// [`Self::require_shell`] for a script that runs a command with its own,
    /// longer bound than [`COMMAND_TIMEOUT`].
    pub(super) async fn require_shell_within(
        &self,
        target: &ProvisioningTarget,
        script: &str,
        context: &str,
        timeout: Duration,
    ) -> Result<CommandResult, BackendFailure> {
        let output = self.run_shell(target, script, timeout).await?;
        if output.code == Some(0) {
            Ok(output)
        } else {
            Err(output.into_failure(context))
        }
    }

    /// Read an installed artifact's SHA-256 and mode. Only a verified missing
    /// path is `None`; command, permission, and I/O failures remain errors.
    pub(super) async fn metadata_on_target(
        &self,
        target: &ProvisioningTarget,
        path: &Path,
    ) -> Result<Option<TargetMetadata>, BackendFailure> {
        match target {
            ProvisioningTarget::Local => match tokio::fs::File::open(path).await {
                Ok(mut file) => {
                    use std::os::unix::fs::PermissionsExt;
                    let metadata = file.metadata().await.map_err(|error| {
                        BackendFailure::own(
                            format!("reading metadata for {}", path.display()),
                            error.to_string(),
                        )
                    })?;
                    let mut digest = Sha256::new();
                    let mut buffer = vec![0_u8; PAYLOAD_COPY_BUFFER];
                    loop {
                        let read = file.read(&mut buffer).await.map_err(|error| {
                            BackendFailure::own(
                                format!("reading {} for its hash", path.display()),
                                error.to_string(),
                            )
                        })?;
                        if read == 0 {
                            break;
                        }
                        digest.update(&buffer[..read]);
                    }
                    Ok(Some(TargetMetadata {
                        hash: lower_hex(&digest.finalize()),
                        mode: metadata.permissions().mode() & 0o7777,
                    }))
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(error) => Err(BackendFailure::own(
                    format!("reading {} for its hash", path.display()),
                    error.to_string(),
                )),
            },
            ProvisioningTarget::Remote { .. } => {
                let path = shell_path(path)?;
                // Read the file through stdin. GNU coreutils escapes a
                // backslash or newline in a filename in its output, so
                // passing the path as an argument would corrupt the digest
                // parser; this follows install.sh's sha256_of convention.
                // `stat -L` reads the mode of the file the hash describes:
                // `-e` and the digest follow a symlink, and without `-L` the
                // mode was the link's own (always 777 on Linux), so an
                // unchanged symlinked binary or unit was "repaired" by a
                // chmod through the link on every run, or failed with EPERM.
                // The local transport already reads the opened target's mode.
                // This shared path also installs credentials, so choose native
                // stat syntax here rather than relying on an earlier plan's OS.
                // Homebrew can put GNU stat first on a Mac's SSH PATH; only
                // the system path guarantees the BSD arguments below apply.
                let output = self
                    .run_shell(
                        target,
                        &format!(
                            "if [ ! -e {path} ]; then exit 44; fi; \
                             {} && os=$(uname -s) && case \"$os\" in \
                             Darwin) /usr/bin/stat -L -f '%Lp' -- {path} ;; \
                             *) stat -L -c '%a' -- {path} ;; esac",
                            remote_sha256sum(&path)
                        ),
                        COMMAND_TIMEOUT,
                    )
                    .await?;
                if output.code == Some(44) {
                    return Ok(None);
                }
                if output.code != Some(0) {
                    return Err(BackendFailure::new(
                        "inspecting the remote artifact",
                        output.stderr,
                    ));
                }
                let text = String::from_utf8(output.stdout).map_err(|error| {
                    BackendFailure::own("reading remote artifact metadata", error.to_string())
                })?;
                let mut fields = text.split_whitespace();
                let hash = fields.next().unwrap_or_default();
                if hash.len() != 64 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                    return Err(BackendFailure::own(
                        "reading the remote hash",
                        format!("sha256sum returned malformed output {text:?}"),
                    ));
                }
                let mode = fields
                    .last()
                    .and_then(|mode| u32::from_str_radix(mode, 8).ok())
                    .ok_or_else(|| {
                        BackendFailure::own(
                            "reading the remote mode",
                            format!("stat returned malformed output {text:?}"),
                        )
                    })?;
                Ok(Some(TargetMetadata {
                    hash: hash.to_ascii_lowercase(),
                    mode,
                }))
            }
        }
    }

    /// Repair an installed artifact's mode without retransferring bytes.
    async fn set_target_mode(
        &self,
        target: &ProvisioningTarget,
        path: &Path,
        mode: u32,
    ) -> Result<(), BackendFailure> {
        match target {
            ProvisioningTarget::Local => set_mode(path, mode).await,
            ProvisioningTarget::Remote { .. } => {
                self.require_shell(
                    target,
                    // BSD chmod ends option parsing at the mode. Its `--`
                    // must precede the mode, or it becomes a filename; GNU
                    // chmod accepts this ordering too.
                    &format!("chmod -- {mode:o} {}", shell_path(path)?),
                    "repairing installed permissions",
                )
                .await?;
                Ok(())
            }
        }
    }

    /// Remove exactly one Farhelm-owned file on either transport: a run's
    /// temporary or a managed credential file. Callers own the path's authority.
    async fn remove_owned_file(
        &self,
        target: &ProvisioningTarget,
        path: &Path,
    ) -> Result<(), BackendFailure> {
        match target {
            ProvisioningTarget::Local => match tokio::fs::remove_file(path).await {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(BackendFailure::own(
                    format!("removing file {}", path.display()),
                    error.to_string(),
                )),
            },
            ProvisioningTarget::Remote { .. } => {
                self.require_shell(
                    target,
                    &format!("rm -f -- {}", shell_path(path)?),
                    "removing the file on the host",
                )
                .await?;
                Ok(())
            }
        }
    }

    /// Converge bytes and mode through a same-directory atomic replacement.
    /// Open path sources only when an install is needed. Inline sources stay
    /// in memory until they reach the target, even if the helm exits abruptly.
    /// Any failed copy, transfer, chmod, or rename removes the temporary while
    /// preserving the previously installed path.
    async fn install_source(
        &self,
        target: &ProvisioningTarget,
        source: InstallSource<'_>,
        source_hash: &str,
        install: InstallDestination<'_>,
    ) -> Result<ActionOutcome, BackendFailure> {
        let InstallDestination {
            path: destination,
            temporary,
            mode,
            description,
            expected,
        } = install;
        self.cleanup_orphaned_temporaries(target, destination)
            .await?;
        if expected.is_none()
            && let Some(installed) = self.metadata_on_target(target, destination).await?
            && installed.hash == source_hash
        {
            let repaired = installed.mode != mode;
            if repaired {
                self.set_target_mode(target, destination, mode).await?;
            }
            return Ok(ActionOutcome::Skipped(format!(
                "{} already has the requested {description}{}",
                destination.display(),
                if repaired {
                    format!("; repaired mode to {mode:04o}")
                } else {
                    String::new()
                }
            )));
        }

        self.remove_owned_file(target, temporary).await?;
        let install: Result<(), BackendFailure> = match target {
            ProvisioningTarget::Local => {
                async {
                    let mut input = source.reader().await?;
                    let mut options = tokio::fs::OpenOptions::new();
                    options.write(true).create_new(true);
                    #[cfg(unix)]
                    {
                        options.custom_flags(libc::O_NOFOLLOW).mode(mode);
                    }
                    let mut output = options.open(temporary).await.map_err(|error| {
                        BackendFailure::own(
                            format!("creating temporary {description} {}", temporary.display()),
                            error.to_string(),
                        )
                    })?;
                    tokio::io::copy(&mut input, &mut output)
                        .await
                        .map_err(|error| {
                            BackendFailure::own(
                                format!("copying {description} to {}", temporary.display()),
                                error.to_string(),
                            )
                        })?;
                    output.flush().await.map_err(|error| {
                        BackendFailure::own(
                            format!("flushing temporary {description} {}", temporary.display()),
                            error.to_string(),
                        )
                    })?;
                    drop(output);
                    set_mode(temporary, mode).await?;
                    #[cfg(test)]
                    if self.fail_before_rename {
                        return Err(BackendFailure::new(
                            "planted failure before atomic rename",
                            "",
                        ));
                    }
                    if let Some(expected) = expected {
                        let present = match tokio::fs::symlink_metadata(destination).await {
                            Ok(metadata) if expected.regular_only && !metadata.is_file() => {
                                return Err(BackendFailure::new(NOT_REGULAR, ""));
                            }
                            Ok(_) => true,
                            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
                            Err(error) => {
                                return Err(BackendFailure::own(
                                    "inspecting settings destination",
                                    error.to_string(),
                                ));
                            }
                        };
                        let current = self.metadata_on_target(target, destination).await?;
                        if current.as_ref().map(|file| file.hash.as_str()) != expected.hash
                            || (expected.hash.is_none() && present)
                        {
                            return Err(BackendFailure::new(DESTINATION_CHANGED, ""));
                        }
                    }
                    tokio::fs::rename(temporary, destination)
                        .await
                        .map_err(|error| {
                            BackendFailure::own(
                                format!("atomically installing {}", destination.display()),
                                error.to_string(),
                            )
                        })?;
                    Ok(())
                }
                .await
            }
            ProvisioningTarget::Remote { route, prepared } => {
                async {
                    // This path also carries credentials. Only binary
                    // uploads have a progress message.
                    self.upload(route, prepared.as_deref(), source, temporary, None)
                        .await?;
                    // Only a generation mismatch (79) merits a second merge.
                    // A link or special file (80) can also appear after a missing
                    // file read, so check the type before either hash case.
                    let dest = shell_path(destination)?;
                    let regular_only = expected.is_some_and(|settings| settings.regular_only);
                    let type_guard = if regular_only {
                        format!("if [ -L {dest} ] || {{ [ -e {dest} ] && [ ! -f {dest} ]; }}; then exit 80; fi; ")
                    } else {
                        String::new()
                    };
                    let generation_guard = match expected {
                        None => String::new(),
                        Some(ExpectedSettings { hash: None, .. }) => format!(
                            "[ ! -e {dest} ] && [ ! -L {dest} ] || exit 79; "
                        ),
                        Some(ExpectedSettings { hash: Some(hash), .. }) => format!(
                            "if [ ! -e {dest} ] && [ ! -L {dest} ]; then exit 79; fi; \
                             old=$({sha}) || exit 78; [ \"${{old%% *}}\" = {hash} ] || exit 79; ",
                            sha = remote_sha256sum(&dest),
                            hash = crate::ssh::shell_quote(hash)
                        ),
                    };
                    // Keep the checksum input on stdin. GNU coreutils escapes
                    // backslashes and newlines in argument-based output; the
                    // stdin form follows install.sh's sha256_of convention.
                    let output = self
                        .run_shell(
                            target,
                            &format!(
                                "actual=$({}) || exit; \
                             [ \"${{actual%% *}}\" = {} ] || {{ \
                               printf '%s\\n' 'uploaded payload digest mismatch' >&2; exit 76; \
                             }}; {type_guard}{generation_guard}chmod -- {mode:o} {} && mv -f -- {} {dest}",
                                remote_sha256sum(&shell_path(temporary)?),
                                crate::ssh::shell_quote(source_hash),
                                shell_path(temporary)?,
                                shell_path(temporary)?,
                            ),
                            COMMAND_TIMEOUT,
                        )
                        .await?;
                    if output.code != Some(0) {
                        return Err(BackendFailure::new(
                            if output.code == Some(79) && expected.is_some() {
                                DESTINATION_CHANGED.to_owned()
                            } else if output.code == Some(80) && regular_only {
                                NOT_REGULAR.to_owned()
                            } else {
                                format!(
                                    "finishing the atomic {description} install: {}",
                                    output.failure_status()
                                )
                            },
                            output.stderr,
                        ));
                    }
                    Ok(())
                }
                .await
            }
        };
        if let Err(primary) = install {
            return Err(self
                .cleanup_temporary_failure(target, temporary, primary)
                .await);
        }
        Ok(ActionOutcome::Completed)
    }

    /// Upload one remote binary to the plan's temporary and verify its bytes.
    /// An already-correct destination skips network transfer; the following
    /// install action still owns mode repair and the final skip record.
    async fn upload_source(
        &self,
        target: &ProvisioningTarget,
        payload: &PreparedPayload,
        destination: &Path,
        temporary: &Path,
        progress: Option<TransferProgress>,
    ) -> Result<ActionOutcome, BackendFailure> {
        let ProvisioningTarget::Remote { route, prepared } = target else {
            return Err(BackendFailure::own(
                "uploading a local payload",
                "local plans have no upload action",
            ));
        };
        // Remote provisioning now reports upload and install separately. Sweep
        // abandoned nonce files before creating this run's temporary so the
        // cleanup cannot remove the verified upload that the following install
        // action must consume.
        self.cleanup_orphaned_temporaries(target, destination)
            .await?;
        if let Some(installed) = self.metadata_on_target(target, destination).await?
            && installed.hash == payload.hash
        {
            self.remove_owned_file(target, temporary).await?;
            return Ok(ActionOutcome::Skipped(format!(
                "{} already has the requested payload",
                destination.display()
            )));
        }
        self.remove_owned_file(target, temporary).await?;
        let upload = async {
            self.remote_put(
                route,
                prepared.as_deref(),
                payload.path(),
                temporary,
                progress,
            )
            .await?;
            self.require_shell(
                target,
                &format!(
                    "actual=$({}) || exit; \
                     [ \"${{actual%% *}}\" = {} ] || {{ \
                       printf '%s\\n' 'uploaded payload digest mismatch' >&2; exit 76; \
                     }}",
                    remote_sha256sum(&shell_path(temporary)?),
                    crate::ssh::shell_quote(&payload.hash)
                ),
                "verifying the uploaded payload",
            )
            .await?;
            Ok::<(), BackendFailure>(())
        }
        .await;
        if let Err(primary) = upload {
            return Err(self
                .cleanup_temporary_failure(target, temporary, primary)
                .await);
        }
        Ok(ActionOutcome::Completed)
    }

    /// Install only the verified remote temporary, without a second upload.
    /// Rechecking the digest at this boundary protects the bytes across the
    /// separately reported upload and install actions.
    pub(super) async fn install_uploaded_source(
        &self,
        target: &ProvisioningTarget,
        source_hash: &str,
        destination: &Path,
        temporary: &Path,
        mode: u32,
    ) -> Result<ActionOutcome, BackendFailure> {
        // Every failure from here on happens with the uploaded temporary
        // (a complete payload, tens of megabytes) already on the host, so it
        // goes through `cleanup_temporary_failure`: returning early would
        // leave that file behind in the host's farhelm or bin directory on
        // one transient ssh failure. That includes the already-installed
        // branch's own removal: its failure earns the same one further
        // cleanup attempt. The helper stays outside this block so a failed
        // cleanup is reported, not retried recursively.
        let already_installed = async {
            let Some(installed) = self.metadata_on_target(target, destination).await? else {
                return Ok(None);
            };
            if installed.hash != source_hash {
                return Ok(None);
            }
            let repaired = installed.mode != mode;
            if repaired {
                self.set_target_mode(target, destination, mode).await?;
            }
            self.remove_owned_file(target, temporary).await?;
            Ok::<_, BackendFailure>(Some(ActionOutcome::Skipped(format!(
                "{} already has the requested payload{}",
                destination.display(),
                if repaired {
                    format!("; repaired mode to {mode:04o}")
                } else {
                    String::new()
                }
            ))))
        };
        match already_installed.await {
            Ok(Some(outcome)) => return Ok(outcome),
            Ok(None) => {}
            Err(primary) => {
                return Err(self
                    .cleanup_temporary_failure(target, temporary, primary)
                    .await);
            }
        }
        let install = self
            .require_shell(
                target,
                &format!(
                    "actual=$({}) || exit; \
                     [ \"${{actual%% *}}\" = {} ] || {{ \
                       printf '%s\\n' 'uploaded payload digest mismatch' >&2; exit 76; \
                     }}; chmod -- {mode:o} {} && mv -f -- {} {}",
                    remote_sha256sum(&shell_path(temporary)?),
                    crate::ssh::shell_quote(source_hash),
                    shell_path(temporary)?,
                    shell_path(temporary)?,
                    shell_path(destination)?
                ),
                "finishing the atomic payload install",
            )
            .await;
        if let Err(primary) = install {
            return Err(self
                .cleanup_temporary_failure(target, temporary, primary)
                .await);
        }
        Ok(ActionOutcome::Completed)
    }

    /// Preserve the first failure while reporting a failed nonce cleanup too.
    ///
    /// The cleanup's own reason is left out: the first failure is the one to
    /// act on, and a later upload sweeps abandoned temporaries.
    async fn cleanup_temporary_failure(
        &self,
        target: &ProvisioningTarget,
        temporary: &Path,
        primary: BackendFailure,
    ) -> BackendFailure {
        match self.remove_owned_file(target, temporary).await {
            Ok(()) => primary,
            Err(_) => BackendFailure {
                context: format!("{}{CLEANUP_FAILED}", primary.context),
                ..primary
            },
        }
    }

    /// Stream one local file to `remote` over the same route every other
    /// provisioning step uses, by running `cat > <remote>` there with
    /// the file on its stdin. The same session reports the temporary file's
    /// size, so supervising an upload never needs a second remote command.
    ///
    /// This replaced an `sftp` upload. sftp parses its destination with its
    /// own grammar (`[user@]host[:path]`, the first colon ending the host), so
    /// an IPv6-literal or `ssh://user@host:port` registration dialed a
    /// different host for this one step than ssh did for all the others. One
    /// command builder means one host, and the remote side needs nothing
    /// beyond the `sh`, `cat`, `stat`, `sleep` and `kill` used here
    /// (no sftp subsystem). The pipe is byte-exact because the helm's ssh never
    /// requests a terminal.
    ///
    /// A successful return does not prove the bytes arrived intact: a local
    /// read that ends early looks like EOF to `cat`. The caller's digest check
    /// on the remote temporary is what proves the transfer. The remote file's
    /// byte growth is the only progress signal, reported on upload stdout.
    /// Local writes into ssh can run ahead of the host and cannot renew the
    /// deadline, including while the final buffered bytes drain remotely.
    ///
    /// `prepared` is the target's pinned access, if it has one. The payload
    /// has to reach the machine that the steps around it check and change.
    async fn remote_put(
        &self,
        route: &crate::access::RemoteRoute,
        prepared: Option<&crate::ssh::SshAccess>,
        source: &Path,
        remote: &Path,
        progress: Option<TransferProgress>,
    ) -> Result<(), BackendFailure> {
        self.upload(
            route,
            prepared,
            InstallSource::Path(source),
            remote,
            progress,
        )
        .await
    }

    /// Both sources use the same remote growth reports and feeder supervision.
    /// Only the non-secret label may reach transfer diagnostics.
    async fn upload(
        &self,
        route: &crate::access::RemoteRoute,
        prepared: Option<&crate::ssh::SshAccess>,
        source: InstallSource<'_>,
        remote: &Path,
        progress: Option<TransferProgress>,
    ) -> Result<(), BackendFailure> {
        let (source_bytes, label) = match &source {
            InstallSource::Path(path) => (
                tokio::fs::metadata(path)
                    .await
                    .map_err(|error| {
                        BackendFailure::own("reading staged payload size", error.to_string())
                    })?
                    .len(),
                path.display().to_string(),
            ),
            InstallSource::Bytes(bytes) => (bytes.len() as u64, format!("the {SERVICE_FILE}")),
        };
        let (mut command, status_tag) = self
            .remote_command(route, upload_script(remote)?, prepared)
            .await
            .map_err(|error| {
                BackendFailure::own("building the payload transfer command", error.to_string())
            })?;
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        isolate_process_group(&mut command);
        let mut input = source.reader().await?;
        let mut child = self.launcher.spawn(&mut command).map_err(|error| {
            BackendFailure::own("spawning the payload transfer", error.to_string())
        })?;
        let mut stdin = child.stdin.take().expect("piped transfer stdin");
        // Feed stdin from its own task so the supervision loop below can watch
        // the remote file grow (and kill a stalled transfer) while the copy is
        // blocked on a full pipe. Dropping `stdin` at the end is the EOF that
        // lets the remote `cat` finish.
        let feeder = tokio::spawn(async move {
            use tokio::io::AsyncWriteExt;
            let copied = tokio::io::copy(&mut input, &mut stdin).await;
            let flushed = stdin.shutdown().await;
            copied.and(flushed)
        });
        let output = capture_transfer_child(
            child,
            source_bytes,
            TRANSFER_IDLE_TIMEOUT,
            Some(feeder.abort_handle()),
            Some(&status_tag),
            progress,
        )
        .await
        .and_then(|(output, startup)| {
            output.resolve_remote_status(route, &status_tag.tag, &startup)
        });
        // Unless the copy succeeded, nothing will read the rest of the input,
        // and the feeder's write fails only once every holder of the pipe's
        // read end is gone. With OpenSSH that happens as soon as the ssh
        // process exits or is killed, shared connection or not (see
        // `ssh_stand_in`), so this cancel is defensive: a process that keeps
        // the pipe without reading it must not make the join below wait
        // forever. The capture's own error, or the exit status, is what gets
        // reported.
        if !matches!(&output, Ok(result) if result.code == Some(0)) {
            feeder.abort();
        }
        let fed = feeder.await;
        let output = output?;
        if output.code != Some(0) {
            return Err(output.into_failure(&format!("transferring {label} to the host")));
        }
        match fed {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(error)) => Err(BackendFailure::own(
                format!("streaming {label} to the host"),
                error.to_string(),
            )),
            Err(error) => Err(BackendFailure::own(
                "joining the payload transfer feeder",
                error.to_string(),
            )),
        }
    }

    /// Shell that sets `$resolved` to the host's farhelm program, or to
    /// nothing when it has none.
    ///
    /// `farhelm` is already shell-quoted. A bare `farhelm` is
    /// looked up on the remote PATH and then in Farhelm's two standard install
    /// locations, because a non-interactive ssh command does not read the
    /// login profile that usually puts `~/.local/bin` on PATH: the private
    /// ADD layout (`~/.local/lib/farhelm`) and the install script's
    /// `~/.local/bin`. Missing the latter reported a host that runs Farhelm
    /// from the standard installer as empty, and offered to install a second
    /// copy over it.
    fn resolve_farhelm_sh(farhelm: &str) -> String {
        format!(
            "resolved=''; \
             if command -v {farhelm} >/dev/null 2>&1; then resolved=$(command -v {farhelm}); \
             elif [ {farhelm} = farhelm ] && [ -x \"$HOME/.local/lib/farhelm/farhelm\" ]; \
             then resolved=\"$HOME/.local/lib/farhelm/farhelm\"; \
             elif [ {farhelm} = farhelm ] && [ -x \"$HOME/.local/bin/farhelm\" ]; \
             then resolved=\"$HOME/.local/bin/farhelm\"; fi; "
        )
    }

    /// The remote shell script an ssh probe runs: find the farhelm binary
    /// ([`Self::resolve_farhelm_sh`]) and exec its stdio proxy, or exit with
    /// the positive-absence status. `farhelm` and `state` are already
    /// shell-quoted.
    ///
    /// Environment helpers must expire even during a short probe. Ordinary
    /// SSH probes never claim tunnel ports and must work with old helpers
    /// that reject the deadline flag before they can report protocol skew.
    pub(super) fn probe_script(farhelm: &str, state: Option<&str>, route: &RemoteRoute) -> String {
        let state_arg = state
            .map(|path| format!(" --state-dir {path}"))
            .unwrap_or_default();
        let idle_arg = route
            .stdin_idle_limit_secs()
            .map(|seconds| format!(" --stdin-idle-limit-secs {seconds}"))
            .unwrap_or_default();
        // The login shell may have left stderr mid-line. Give the record
        // its own line, as the status wrapper does at the other end.
        format!(
            "printf '\\n%s\\n' {marker} >&2; {resolve}\
             if [ -n \"$resolved\" ]; then printf '%s%s\\n' {resolved_prefix} \"$resolved\" >&2; \
             exec \"$resolved\" internal stdio{state_arg}{idle_arg}; fi; exit {POSITIVE_ABSENCE_EXIT}",
            marker = crate::ssh::shell_quote(REMOTE_PROBE_MARKER),
            resolve = Self::resolve_farhelm_sh(farhelm),
            resolved_prefix = crate::ssh::shell_quote(REMOTE_RESOLVED_PREFIX),
        )
    }

    /// Start the stdio proxy without interpreting its bytes. The caller owns
    /// hello completion and the positive-absence exit taxonomy.
    async fn spawn_probe(
        &self,
        target: &ProbeTarget,
    ) -> Result<(tokio::process::Child, Option<CommandMarkers>), BackendFailure> {
        let (mut command, status_tag) = match &target.transport {
            ProvisioningTarget::Local => {
                let mut command = tokio::process::Command::new(&target.probe_farhelm);
                command.args(["internal", "stdio"]);
                if let Some(state) = &target.probe_state_dir {
                    command.arg("--state-dir").arg(state);
                }
                (command, None)
            }
            ProvisioningTarget::Remote { route, prepared } => {
                let farhelm = shell_path(&target.probe_farhelm)?;
                let state = target
                    .probe_state_dir
                    .as_ref()
                    .map(|path| shell_path(path))
                    .transpose()?;
                let script = Self::probe_script(&farhelm, state.as_deref(), route);
                self.remote_command(route, script, prepared.as_deref())
                    .await
                    .map(|(command, tag)| (command, Some(tag)))
                    .map_err(|error| {
                        BackendFailure::own("building the remote probe", error.to_string())
                    })?
            }
        };
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        isolate_process_group(&mut command);
        let child = self.launcher.spawn(&mut command).map_err(|error| {
            BackendFailure::own("spawning the supervisor probe", error.to_string())
        })?;
        Ok((child, status_tag))
    }

    /// Both a short read and a bad frame length can mean the host printed
    /// text. Check SSH's own failures first (R-3WMEJ), then startup output,
    /// before trusting a command status or reporting a missing one.
    fn probe_ssh_failure(
        &self,
        target: &ProvisioningTarget,
        status: Option<std::process::ExitStatus>,
        stderr: &ProbeStderr,
        startup: &StartupState,
        excerpt: PreNulExcerpt,
        eof: bool,
    ) -> Option<BackendFailure> {
        let route = target.route().filter(|r| route_uses_ssh(r))?;
        if status.is_some_and(|s| s.code() == Some(255)) {
            if let Some(reason) =
                crate::transport::nested_session_failure(route, Some(255), &stderr.prefix)
            {
                return Some(BackendFailure::session_limit(reason, stderr.diagnostic()));
            }
            if stderr.command_started || startup.matched() {
                return Some(BackendFailure::new(
                    "the supervisor probe closed before hello completion with exit status 255",
                    stderr.diagnostic(),
                ));
            }
            // A greeting proves neither a successful login nor why SSH exited.
            // Keep even unfamiliar stderr first without trying to parse it.
            // Overflow by itself says nothing about the bytes. A binary
            // reply from a forced command isn't a shell greeting.
            let banner = startup
                .failure(false)
                .filter(|_| route.may_show_setup_stdout() && startup.has_startup_text());
            let mut detail = if banner.is_some() {
                "SSH failed (exit status 255)".to_owned()
            } else {
                "SSH could not connect or log in to the host (exit status 255)".to_owned()
            };
            // Setup's socket can exceed the limit by one byte while the sessions socket still fits.
            if let Some(reason) = self.probe_sign_in_unavailable(target) {
                // Keep the host's words attached to the SSH failure, clear of the local socket warning.
                detail = format!("{reason} {detail}");
            }
            let failure = BackendFailure::new(detail, stderr.diagnostic());
            if let Some(reason) = banner {
                return Some(failure.with_startup(
                    route,
                    StartupDiagnosis::AfterSsh(reason),
                    startup.excerpt(),
                ));
            }
            return Some(failure);
        }
        let (reason, text) = if let Some(reason) = startup.failure(false) {
            (reason, startup.excerpt())
        } else if excerpt.readable() {
            (StartupBannerError::Unexpected, excerpt)
        } else {
            return None;
        };
        let status = match status {
            Some(status) => status
                .code()
                .map_or_else(|| status.to_string(), |code| format!("exit status {code}")),
            None => "Farhelm stopped the command".to_owned(),
        };
        let mut failure =
            BackendFailure::startup(route, reason, text, &status, stderr.diagnostic());
        // A bad length needs only four bytes. Don't wait for the rest of
        // a possibly endless stream to find out how long the message was.
        failure.incomplete_stdout = reason == StartupBannerError::Unexpected && !eof;
        Some(failure)
    }

    /// Only ordinary SSH puts the provisioning socket in the helm's state directory.
    /// An unreachable Tailscale peer must not inherit that directory's socket warning.
    fn probe_sign_in_unavailable(&self, target: &ProvisioningTarget) -> Option<String> {
        let Some(RemoteRoute::Ssh {
            access: crate::ssh::SshAccessKind::UserConfig,
            ..
        }) = target.route()
        else {
            return None;
        };
        crate::ssh::sign_in_unavailable(
            &self.control_dir,
            crate::ssh::SharedConnection::Provisioning,
        )
    }
}

/// Tensorlake's gateway does not run PAM. Ordinary ssh hosts benefit from
/// the same fallback; an existing runtime setting is always authoritative.
pub(super) const REMOTE_RUNTIME_PREFIX: &str = "if [ -z \"${XDG_RUNTIME_DIR-}\" ] && [ -d \"/run/user/$(id -u)\" ]; then XDG_RUNTIME_DIR=\"/run/user/$(id -u)\"; export XDG_RUNTIME_DIR; fi; ";

#[path = "tensorlake_backend.rs"]
mod tensorlake_backend;
pub(super) use tensorlake_backend::{COPIED_STATE, NO_SYSTEMD};

/// Render the bounded remote sweep used for one destination directory.
///
/// Its exit status is the proof that no copy is left: withdrawing a credential
/// records the withdrawal on it (R-42X20). So the script fails when it cannot
/// list an existing directory, cannot check a name (`grep` missing or killed
/// is not "no match") or cannot remove a copy, and it tries the remaining
/// copies first. A directory that does not exist holds no copies.
pub(super) fn orphan_cleanup_script(parent: &Path, prefix: &str) -> anyhow::Result<String> {
    let parent = shell_path(parent)?;
    let prefix = crate::ssh::shell_quote(prefix);
    Ok(format!(
        "prefix={prefix}; if [ -e {parent} ]; then [ -r {parent} ] && [ -x {parent} ] || exit 1; fi; failed=0; for path in {parent}/\"$prefix\"*; do [ -f \"$path\" ] && [ ! -L \"$path\" ] || continue; base=${{path##*/}}; suffix=${{base#\"$prefix\"}}; printf '%s' \"$suffix\" | grep -Eq '^[0-9a-f]{{8}}-[0-9a-f]{{4}}-[0-9a-f]{{4}}-[0-9a-f]{{4}}-[0-9a-f]{{12}}$'; case $? in 0) rm -f -- \"$path\" || failed=1 ;; 1) ;; *) failed=1 ;; esac; done; exit $failed",
    ))
}

/// A status record on stderr is required even on a local container route.
/// Only SSH has a shell startup prefix on stdout.
pub(super) struct CommandMarkers {
    pub(super) tag: Tag,
    pub(super) stdout: Option<StdoutStartMarker>,
}

/// Bounded captured result of one local or remote host shell.
#[derive(Debug)]
pub(crate) struct CommandResult {
    pub(crate) code: Option<i32>,
    pub(crate) signal: Option<i32>,
    pub(crate) stdout: Vec<u8>,
    pub(crate) stderr: String,
}

impl CommandResult {
    /// An empty response gives no evidence of startup noise. With extra
    /// text we can't tell which OS answered, even if a line says Linux.
    fn unreadable_uname(self, target: &ProvisioningTarget) -> BackendFailure {
        if self.stdout.is_empty() {
            return self.into_failure("the host did not report its operating system");
        }
        if let Some(route) = target.route().filter(|r| route_uses_ssh(r)) {
            let mut excerpt = PreNulExcerpt::default();
            excerpt.append(&self.stdout);
            return BackendFailure::startup(
                route,
                StartupBannerError::Unexpected,
                excerpt,
                &self.failure_status(),
                self.stderr,
            );
        }
        self.into_failure("the host printed unexpected text instead of its operating system")
    }

    /// This unsuccessful result as the failure of `context`, quoting what the
    /// host printed when it printed anything. How the command ended is this
    /// helm's own finding, so it goes beside the context, outside the quote.
    pub(super) fn into_failure(self, context: &str) -> BackendFailure {
        BackendFailure::new(
            format!("{context} ({})", self.failure_status()),
            self.stderr,
        )
    }

    /// Describe unsuccessful termination without relying on host stderr.
    /// A capture stopped on overflow has no natural status. In particular
    /// the signal we sent to the client isn't evidence about the host.
    pub(crate) fn failure_status(&self) -> String {
        match (self.code, self.signal) {
            (Some(code), _) => format!("exit status {code}"),
            (None, Some(signal)) => format!("terminated by signal {signal}"),
            (None, None) => "Farhelm stopped the command".to_string(),
        }
    }

    /// The result of the script comes from its stderr record. A 255 from SSH
    /// itself still belongs to the transport, including a refused mux session.
    /// A killed local client may have delivered the record but left stdout incomplete.
    /// Keep the resolver above the shared capture layer, where the tag is known.
    fn resolve_remote_status(
        mut self,
        route: &RemoteRoute,
        tag: &Tag,
        startup: &StartupState,
    ) -> Result<Self, BackendFailure> {
        let record = tag.find_record(self.stderr.as_bytes());
        if let Some((_, range)) = &record {
            self.stderr.replace_range(range.clone(), "");
        }
        if self.code == Some(255) && route_uses_ssh(route) {
            if let Some(reason) =
                crate::transport::nested_session_failure(route, self.code, self.stderr.as_bytes())
            {
                return Err(BackendFailure::session_limit(reason, self.stderr));
            }
            // Keep a transport failure available to callers that retry it
            // (R-40V4W), even if the login shell printed something first.
            return Ok(self);
        }
        // A shell that exits during startup never runs the status wrapper.
        // Explain why before falling back to the missing record (R-2TYD7).
        if let Some(reason) = startup.failure(false) {
            return Err(BackendFailure::startup(
                route,
                reason,
                startup.excerpt(),
                &self.failure_status(),
                self.stderr,
            ));
        }
        if self.code.is_none() && record.is_some() {
            return Ok(self);
        }
        let Some((code, _)) = record else {
            let status = self.failure_status();
            return Err(missing_command_status(
                route,
                self.code,
                &status,
                self.stderr,
            ));
        };
        self.code = Some(code);
        self.signal = None;
        Ok(self)
    }
}

/// The version in what `farhelm --version` prints (R-1ABB0), or `None` for
/// anything that isn't exactly that with a version that can be compared. The
/// host is untrusted, so what comes back is at least a version by its syntax.
fn parse_version_output(stdout: &[u8]) -> Option<String> {
    let version = std::str::from_utf8(stdout)
        .ok()?
        .trim_end()
        .strip_prefix("farhelm ")?;
    semver::Version::parse(version)
        .is_ok()
        .then(|| version.to_string())
}

/// SSH reserves 255 for failures of its own, including when it carries a
/// Podman command. A local Podman exec has no SSH layer to report that failure.
fn route_uses_ssh(route: &RemoteRoute) -> bool {
    matches!(
        route,
        RemoteRoute::Ssh { .. }
            | RemoteRoute::PodmanExec {
                via: crate::access::BaseRoute::Ssh { .. },
                ..
            }
    )
}

/// Explain a missing record without treating the transport's zero as proof
/// that the script ran. Exit zero from a lossy SSH server is a common cause.
fn missing_command_status(
    route: &RemoteRoute,
    code: Option<i32>,
    status: &str,
    stderr: String,
) -> BackendFailure {
    let mut context =
        format!("the host did not report how the command ended (transport: {status})");
    if code == Some(0) && route_uses_ssh(route) {
        context.push_str(
            ". Some SSH servers, including Tailscale SSH on macOS, can lose command exit statuses",
        );
    }
    BackendFailure::new(context, stderr)
}

/// Content and permission facts required for an idempotent skip decision.
#[derive(Debug)]
pub(super) struct TargetMetadata {
    pub(super) hash: String,
    mode: u32,
}

/// One payload snapshot whose digest and install bytes come from the same
/// read. The temporary file stays alive until every plan action is done.
pub(crate) struct PreparedPayload {
    file: tempfile::NamedTempFile,
    hash: String,
}

impl PreparedPayload {
    /// Expose only the private snapshot, never the caller-controlled source
    /// path that may change after preflight.
    pub(super) fn path(&self) -> &Path {
        self.file.path()
    }
}

/// Copy a payload through a fixed-size buffer while computing the digest of
/// those exact bytes. Later installation reads only this private snapshot,
/// so replacing the source path cannot change what the plan installs.
pub(super) async fn stage_payload(source: &Path) -> Result<PreparedPayload, BackendFailure> {
    let mut input = tokio::fs::File::open(source).await.map_err(|error| {
        BackendFailure::own(
            format!("opening provisioning payload {}", source.display()),
            error.to_string(),
        )
    })?;
    let file = tempfile::NamedTempFile::new().map_err(|error| {
        BackendFailure::own("creating the validated payload snapshot", error.to_string())
    })?;
    let mut output = tokio::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(file.path())
        .await
        .map_err(|error| {
            BackendFailure::own("opening the validated payload snapshot", error.to_string())
        })?;
    let mut digest = Sha256::new();
    let mut buffer = vec![0_u8; PAYLOAD_COPY_BUFFER];
    loop {
        let read = input.read(&mut buffer).await.map_err(|error| {
            BackendFailure::own(
                format!("reading provisioning payload {}", source.display()),
                error.to_string(),
            )
        })?;
        if read == 0 {
            break;
        }
        digest.update(&buffer[..read]);
        output.write_all(&buffer[..read]).await.map_err(|error| {
            BackendFailure::own("staging the validated payload bytes", error.to_string())
        })?;
    }
    output.flush().await.map_err(|error| {
        BackendFailure::own("flushing the validated payload snapshot", error.to_string())
    })?;
    Ok(PreparedPayload {
        file,
        hash: lower_hex(&digest.finalize()),
    })
}

/// The visible diagnostics cover both systemd units and launchd jobs.
/// Callers sending private settings or credentials replace these diagnostics.
const SERVICE_FILE: &str = "service file";

/// Only executable payloads have a staging path. Inline data can contain
/// credentials, so never stage it in a named file or derive Debug here.
enum InstallSource<'a> {
    Path(&'a Path),
    Bytes(&'a [u8]),
}

impl InstallSource<'_> {
    /// The upload feeder runs in its own task and must own its input.
    /// Defer copying the bytes until convergence actually needs a write.
    async fn reader(self) -> Result<Box<dyn tokio::io::AsyncRead + Send + Unpin>, BackendFailure> {
        match self {
            Self::Path(path) => {
                let file = tokio::fs::File::open(path).await.map_err(|error| {
                    BackendFailure::own("opening the staged payload", error.to_string())
                })?;
                Ok(Box::new(file))
            }
            Self::Bytes(bytes) => Ok(Box::new(std::io::Cursor::new(bytes.to_vec()))),
        }
    }
}

/// Final and temporary coordinates plus convergence policy for one artifact.
struct InstallDestination<'a> {
    path: &'a Path,
    temporary: &'a Path,
    mode: u32,
    description: &'a str,
    /// Same three-state contract as `ProvisioningBackend::install_bytes_checked`.
    expected: Option<ExpectedSettings<'a>>,
}

/// Why a child stream stopped before EOF. The retained prefix is bounded and
/// safe to include in an escaped peer diagnostic.
pub(super) struct DrainFailure {
    stream: &'static str,
    detail: String,
    prefix: Vec<u8>,
}

/// Probe stderr keeps a bounded diagnostic prefix while scanning every byte
/// for the wrapper records that decide remote absence and resolved dialing.
#[derive(Default, Clone)]
pub(super) struct ProbeStderr {
    pub(super) prefix: Vec<u8>,
    pub(super) command_started: bool,
    resolved_farhelm: Option<Vec<u8>>,
    command_status: Option<i32>,
}

/// Count only bytes after the login shell's marker (R-XWR3K). Even a NUL
/// rules out absence, though only the text before it can explain a bad hello.
/// Only EOF proves a short excerpt of a broken reply is complete.
struct CountingReader<R> {
    inner: R,
    bytes: usize,
    excerpt: PreNulExcerpt,
    eof: bool,
}

impl<R> tokio::io::AsyncRead for CountingReader<R>
where
    R: tokio::io::AsyncRead + Unpin,
{
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        context: &mut std::task::Context<'_>,
        buffer: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        let before = buffer.filled().len();
        let capacity = buffer.remaining();
        let result = std::pin::Pin::new(&mut self.inner).poll_read(context, buffer);
        if matches!(result, std::task::Poll::Ready(Ok(()))) {
            let added = &buffer.filled()[before..];
            self.eof |= capacity > 0 && added.is_empty();
            self.bytes += added.len();
            self.excerpt.append(added);
        }
        result
    }
}

impl ProbeStderr {
    /// Recognize only complete wrapper records while the byte stream is
    /// drained; diagnostic truncation must not hide a later control record.
    /// A recognized line is Farhelm's own and must stay out of diagnostics.
    fn observe_line(&mut self, line: &[u8]) -> bool {
        if line == REMOTE_PROBE_MARKER.as_bytes() {
            self.command_started = true;
            return true;
        }
        if let Some(path) = line.strip_prefix(REMOTE_RESOLVED_PREFIX.as_bytes())
            && !path.is_empty()
        {
            self.resolved_farhelm = Some(path.to_vec());
            return true;
        }
        line == farhelm_proto::io::SUPERVISOR_CONNECTED_MARKER.as_bytes()
    }

    /// Retain the diagnostic prefix independently of line recognition. The
    /// return value tells the next line whether it can remove the wrapper's
    /// leading newline without removing an earlier diagnostic's newline.
    fn retain_line(&mut self, line: &[u8], newline: bool) -> bool {
        let remaining = MAX_CHILD_STREAM_BYTES.saturating_sub(self.prefix.len());
        self.prefix
            .extend_from_slice(&line[..line.len().min(remaining)]);
        let keep_newline = newline && remaining > line.len();
        if keep_newline {
            self.prefix.push(b'\n');
        }
        keep_newline
    }

    /// Render the bounded prefix retained for a safe peer diagnostic.
    fn diagnostic(&self) -> String {
        String::from_utf8_lossy(&self.prefix).into_owned()
    }
}

/// Drain probe stderr to EOF even after its diagnostic budget is full.
/// Marker recognition is line-framed and therefore independent of where a
/// long SSH banner falls relative to the retained prefix. Production probes
/// read through [`ProbeStderrReader`], which also keeps partial progress.
#[cfg(test)]
pub(super) async fn drain_probe_stderr<R>(
    stream: R,
    signal: tokio::sync::mpsc::UnboundedSender<DrainFailure>,
) -> ProbeStderr
where
    R: tokio::io::AsyncRead + Unpin,
{
    drain_probe_stderr_into(stream, signal, &std::sync::Mutex::default(), None).await
}

/// [`drain_probe_stderr`], also publishing everything recognized so far to
/// `progress` after each read, so an owner that stops waiting before EOF
/// still has the records that already arrived (see [`ProbeStderrReader`]).
async fn drain_probe_stderr_into<R>(
    mut stream: R,
    signal: tokio::sync::mpsc::UnboundedSender<DrainFailure>,
    progress: &std::sync::Mutex<ProbeStderr>,
    tag: Option<&Tag>,
) -> ProbeStderr
where
    R: tokio::io::AsyncRead + Unpin,
{
    let mut result = ProbeStderr::default();
    let mut line = Vec::new();
    let mut line_overflow = false;
    let mut retained_break = false;
    let mut buffer = [0_u8; 4096];
    loop {
        match stream.read(&mut buffer).await {
            Ok(0) => {
                if line_overflow || !result.observe_line(&line) {
                    result.retain_line(&line, false);
                }
                return result;
            }
            Ok(read) => {
                for byte in &buffer[..read] {
                    if *byte == b'\n' {
                        let record = tag
                            .filter(|_| !line_overflow)
                            .and_then(|tag| tag.parse_line(&line));
                        if let Some(code) = record {
                            result.command_status = Some(code);
                            if retained_break {
                                result.prefix.pop();
                            }
                            retained_break = false;
                        } else if !line_overflow && result.observe_line(&line) {
                            // The tagged probe adds its own leading newline.
                            // Retain any diagnostic that preceded it verbatim.
                            if retained_break
                                && tag.is_some()
                                && line == REMOTE_PROBE_MARKER.as_bytes()
                            {
                                result.prefix.pop();
                            }
                            retained_break = false;
                        } else {
                            retained_break = result.retain_line(&line, !line_overflow);
                        }
                        line.clear();
                        line_overflow = false;
                    } else if line.len() < MAX_CHILD_STREAM_BYTES {
                        line.push(*byte);
                    } else {
                        line_overflow = true;
                    }
                }
                let mut snapshot = progress
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                snapshot.clone_from(&result);
                snapshot.retain_line(&line, false);
            }
            Err(error) => {
                result.retain_line(&line, false);
                let _ = signal.send(DrainFailure {
                    stream: "stderr",
                    detail: error.to_string(),
                    prefix: result.prefix.clone(),
                });
                return result;
            }
        }
    }
}

/// Drain a child pipe concurrently, signalling the owner when peer output
/// exceeds the memory budget or the pipe itself fails.
async fn drain_capped<R>(
    mut stream: R,
    name: &'static str,
    signal: tokio::sync::mpsc::UnboundedSender<DrainFailure>,
    tag: Option<Tag>,
) -> Vec<u8>
where
    R: tokio::io::AsyncRead + Unpin,
{
    let mut kept = Vec::new();
    let mut buffer = [0_u8; 4096];
    // A tagged stderr stream has room for one additional record. The extra
    // space belongs only to a complete matching record, measured in raw bytes.
    let limit = MAX_CHILD_STREAM_BYTES + tag.as_ref().map_or(0, Tag::max_record_bytes);
    // The owner turns a failed drain's prefix into host stderr. Stdout can
    // contain a settings file even when the read fails halfway through.
    let report = |detail: String, bytes: &[u8]| {
        let _ = signal.send(DrainFailure {
            stream: name,
            detail,
            prefix: if name == "stderr" {
                bytes.to_vec()
            } else {
                Vec::new()
            },
        });
    };
    let overflow = loop {
        match stream.read(&mut buffer).await {
            Ok(0) => break false,
            Ok(read) => {
                let remaining = limit - kept.len();
                kept.extend_from_slice(&buffer[..read.min(remaining)]);
                if read > remaining {
                    break true;
                }
            }
            Err(error) => {
                kept.truncate(MAX_CHILD_STREAM_BYTES);
                report(error.to_string(), &kept);
                return kept;
            }
        }
    };
    if kept.len() > MAX_CHILD_STREAM_BYTES || overflow {
        let record = tag.as_ref().and_then(|tag| tag.find_record(&kept));
        let diagnostics = kept.len() - record.as_ref().map_or(0, |(_, range)| range.len());
        if overflow || diagnostics > MAX_CHILD_STREAM_BYTES {
            if let Some((_, range)) = record {
                kept.drain(range);
            }
            kept.truncate(MAX_CHILD_STREAM_BYTES);
            report(
                format!("exceeded the {MAX_CHILD_STREAM_BYTES}-byte limit"),
                &kept,
            );
        }
    }
    kept
}

/// Wait for one child while concurrently draining bounded stdout and stderr.
/// Every timeout or stream failure kills and reaps before control returns.
/// Output readers then get [`CAPTURE_PIPE_GRACE`]; after a normal exit, a
/// helper still holding a pipe when it expires is not killed.
/// The caller must isolate the command with [`isolate_process_group`] before
/// spawning so descendants cannot outlive a timed-out shell.
pub(crate) async fn capture_child(
    child: tokio::process::Child,
    timeout: Duration,
    context: &str,
) -> Result<CommandResult, BackendFailure> {
    capture_child_with_marker(child, timeout, context, None)
        .0
        .await
}

/// Like [`capture_child`], with the SSH login shell's output separated
/// from the command's. The caller must check the startup state even on
/// success. We return the transport result on overflow too, so callers can
/// recognize SSH's own exit 255 before diagnosing startup output.
///
/// Return the reader's state before waiting. A caller with an outer
/// deadline needs to know whether the host answered even when that
/// deadline cancels the wait.
pub(crate) fn capture_child_with_marker(
    child: tokio::process::Child,
    timeout: Duration,
    context: &str,
    marker: Option<&StdoutStartMarker>,
) -> (
    impl Future<Output = Result<CommandResult, BackendFailure>>,
    StartupState,
) {
    capture_child_with_status(child, timeout, context, None, marker)
}

/// Capture the same bounded diagnostics for provisioning. Its tag allows
/// the pipe reader to account for the record separately before resolving it.
fn capture_child_with_status(
    mut child: tokio::process::Child,
    timeout: Duration,
    context: &str,
    tag: Option<&Tag>,
    marker: Option<&StdoutStartMarker>,
) -> (
    impl Future<Output = Result<CommandResult, BackendFailure>>,
    StartupState,
) {
    let stdout = child.stdout.take().expect("captured child stdout");
    let (stdout, startup) = StartupStdoutReader::new(stdout, marker);
    let capture = wait_for_capture(child, stdout, timeout, context, tag, startup.clone());
    (capture, startup)
}

/// A stream failure ends the process group immediately. Only startup
/// overflow needs the other stream and exit status to settle its cause.
async fn wait_for_capture(
    mut child: tokio::process::Child,
    stdout: StartupStdoutReader<tokio::process::ChildStdout>,
    timeout: Duration,
    context: &str,
    tag: Option<&Tag>,
    startup: StartupState,
) -> Result<CommandResult, BackendFailure> {
    let stderr = child.stderr.take().expect("captured child stderr");
    let (signal_tx, mut signal_rx) = tokio::sync::mpsc::unbounded_channel();
    let _signal_guard = signal_tx.clone();
    let stdout_task = tokio::spawn(drain_capped(stdout, "stdout", signal_tx.clone(), None));
    let stderr_task = tokio::spawn(drain_capped(stderr, "stderr", signal_tx, tag.cloned()));
    let deadline = tokio::time::Instant::now() + timeout;

    let status = tokio::select! {
        result = child.wait() => match result {
            Ok(status) => status,
            Err(error) => {
                terminate_child(&mut child).await;
                let _ = join_orphaned_readers([stdout_task, stderr_task]).await;
                // Like a pipe read error, a local wait error belongs in
                // the context. Callers can withhold child stderr entirely.
                return Err(BackendFailure::new(
                    format!("waiting for {context}: {error}"),
                    "",
                ));
            }
        },
        failure = signal_rx.recv() => {
            let failure = failure.expect("stream drain signal sender disappeared");
            let status = terminate_child(&mut child).await;
            if matches!(startup.failure(false), Some(StartupBannerError::Overflow)) {
                return finish_child_output(status, stdout_task, stderr_task, &mut signal_rx, context, &startup).await;
            }
            let _ = join_orphaned_readers([stdout_task, stderr_task]).await;
            return Err(BackendFailure::failed_drain(context, failure));
        }
        _ = tokio::time::sleep_until(deadline) => {
            terminate_child(&mut child).await;
            let _ = join_orphaned_readers([stdout_task, stderr_task]).await;
            return Err(BackendFailure::timed_out(context));
        }
    };
    finish_child_output(
        Some(status),
        stdout_task,
        stderr_task,
        &mut signal_rx,
        context,
        &startup,
    )
    .await
}

/// Upload through foreground `cat`, with file-size reports on the same SSH session.
///
/// A background `cat` loses its stdin under noninteractive POSIX shells, so only
/// the reporter runs in the background. Its sleeping child must inherit no SSH
/// output pipe: stopping the reporter then lets small uploads close immediately,
/// rather than waiting for the polling interval before a later command can run.
/// The final report covers bytes received after the last periodic sample. The
/// caller still checks the file's digest; size reports prove progress, not content.
/// Darwin pins the system stat so a GNU-first PATH cannot suppress those reports.
/// The temporary is private from its first redirection, including in existing
/// shared directories: this path also carries agent tokens. The finishing
/// command applies the requested final mode for binaries and unit files.
pub(super) fn upload_script(remote: &Path) -> Result<String, BackendFailure> {
    let path = shell_path(remote)?;
    let interval = TRANSFER_PROGRESS_POLL.as_secs();
    Ok(format!(
        "case $(uname -s) in Darwin) stat=/usr/bin/stat; size_format='-f %z' ;; *) stat=stat; size_format='-c %s' ;; esac; \
         report_size() {{ if test -e {path}; then \"$stat\" $size_format -- {path} 2>/dev/null; fi; }}; \
         (while :; do report_size; sleep {interval} >/dev/null 2>&1; done) & \
         reporter=$!; \
         trap 'kill \"$reporter\" 2>/dev/null; wait \"$reporter\" 2>/dev/null' 0; \
         umask 077; cat > {path}; result=$?; report_size; exit \"$result\""
    ))
}

/// Retain only the latest complete size report while continuously draining stdout.
///
/// Invalid or overlong lines cannot arm or renew the stall deadline. A bounded
/// partial line also keeps a peer that never writes a newline from growing helm
/// memory indefinitely. A watch channel coalesces valid reports instead of queuing
/// one allocation per sample while the supervisor is busy elsewhere.
pub(super) async fn drain_transfer_sizes<R>(
    mut stream: R,
    sizes: tokio::sync::watch::Sender<Option<u64>>,
    signal: tokio::sync::mpsc::UnboundedSender<DrainFailure>,
) -> Vec<u8>
where
    R: tokio::io::AsyncRead + Unpin,
{
    let mut buffer = [0_u8; 4096];
    let mut line = Vec::new();
    let mut overflow = false;
    loop {
        match stream.read(&mut buffer).await {
            Ok(0) => return Vec::new(),
            Ok(read) => {
                for byte in &buffer[..read] {
                    if *byte == b'\n' {
                        if !overflow
                            && let Some(bytes) = std::str::from_utf8(&line)
                                .ok()
                                .and_then(|text| text.trim().parse::<u64>().ok())
                        {
                            sizes.send_replace(Some(bytes));
                        }
                        line.clear();
                        overflow = false;
                    } else if line.len() < MAX_CHILD_STREAM_BYTES {
                        line.push(*byte);
                    } else {
                        overflow = true;
                    }
                }
            }
            Err(error) => {
                let _ = signal.send(DrainFailure {
                    stream: "stdout",
                    detail: error.to_string(),
                    prefix: line,
                });
                return Vec::new();
            }
        }
    }
}

/// Supervise remote-file growth without opening another command or blocking exit checks.
///
/// As with ordinary commands, the caller checks startup output before
/// trusting the command's status. No byte before the marker is progress.
///
/// No transfer deadline runs before a complete size report proves the temporary
/// exists. Thereafter only growth within the expected source size renews it;
/// malformed output and local feeder activity do not. Closing stdout does not
/// stop the deadline: ssh may still be draining buffered input or waiting for the
/// remote command after the helm has written its final byte.
///
/// Every failure kills the child and then joins its stream readers within
/// [`CAPTURE_PIPE_GRACE`], like a normal exit's. That bound is what keeps a
/// stalled transfer from hanging (#3006): over a shared ssh connection the
/// master holds the session's stderr after the ssh process is killed, until
/// the remote command ends, and a stalled remote command may never end.
///
/// `input` is the task feeding the child's stdin, if one does, and every
/// failure cancels it first. This is defensive rather than load-bearing: as
/// measured (see `ssh_stand_in`), killing the ssh process already closes the
/// remote command's stdin and makes the feeder's next write fail.
/// A tagged transfer keeps the same stderr diagnostic limit as a shell command.
/// Report only the growth that renews the deadline. That way a banner,
/// an empty temporary or a bogus size can't move the running step either.
pub(super) async fn capture_transfer_child(
    mut child: tokio::process::Child,
    source_bytes: u64,
    idle_timeout: Duration,
    input: Option<tokio::task::AbortHandle>,
    markers: Option<&CommandMarkers>,
    progress: Option<TransferProgress>,
) -> Result<(CommandResult, StartupState), BackendFailure> {
    let context = "the payload transfer";
    let stdout = child.stdout.take().expect("captured transfer stdout");
    // A numeric greeting must never start the stall clock (R-6TQR6).
    let (stdout, startup) =
        StartupStdoutReader::new(stdout, markers.and_then(|m| m.stdout.as_ref()));
    let tag = markers.map(|m| &m.tag);
    let stderr = child.stderr.take().expect("captured transfer stderr");
    let (signal_tx, mut signal_rx) = tokio::sync::mpsc::unbounded_channel();
    let _signal_guard = signal_tx.clone();
    let (sizes_tx, mut sizes_rx) = tokio::sync::watch::channel(None);
    let stdout_task = tokio::spawn(drain_transfer_sizes(stdout, sizes_tx, signal_tx.clone()));
    let mut sizes_open = true;
    let stderr_task = tokio::spawn(drain_capped(stderr, "stderr", signal_tx, tag.cloned()));
    let mut deadline: Option<tokio::time::Instant> = None;
    let mut observed_bytes = 0;
    let status = loop {
        // Prefer an already completed child to a deadline that expired in the
        // same scheduling turn, as the ordinary command supervisor does.
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {}
            Err(error) => {
                stop_transfer(&mut child, stdout_task, stderr_task, input.as_ref()).await;
                return Err(BackendFailure::own(
                    format!("waiting for {context}"),
                    error.to_string(),
                ));
            }
        }
        if deadline.is_some_and(|at| tokio::time::Instant::now() >= at) {
            stop_transfer(&mut child, stdout_task, stderr_task, input.as_ref()).await;
            return Err(BackendFailure::new(format!("{context} stalled"), ""));
        }
        tokio::select! {
            result = child.wait() => match result {
                Ok(status) => break Some(status),
                Err(error) => {
                    stop_transfer(&mut child, stdout_task, stderr_task, input.as_ref()).await;
                    return Err(BackendFailure::own(format!("waiting for {context}"), error.to_string()));
                }
            },
            failure = signal_rx.recv() => {
                let failure = failure.expect("stream drain signal sender disappeared");
                if matches!(startup.failure(false), Some(StartupBannerError::Overflow)) {
                    if let Some(input) = &input {
                        input.abort();
                    }
                    break terminate_child(&mut child).await;
                }
                stop_transfer(&mut child, stdout_task, stderr_task, input.as_ref()).await;
                return Err(BackendFailure::new(
                    format!("reading {context} {} ({})", failure.stream, failure.detail),
                    String::from_utf8_lossy(&failure.prefix),
                ));
            },
            _ = async {
                if let Some(at) = deadline {
                    tokio::time::sleep_until(at).await;
                } else {
                    std::future::pending::<()>().await;
                }
            } => {
                stop_transfer(&mut child, stdout_task, stderr_task, input.as_ref()).await;
                return Err(BackendFailure::new(format!("{context} stalled"), ""));
            },
            changed = sizes_rx.changed(), if sizes_open => {
                if changed.is_err() {
                    sizes_open = false;
                    continue;
                }
                let bytes = *sizes_rx.borrow_and_update();
                if let Some(bytes) = bytes {
                    deadline.get_or_insert_with(|| tokio::time::Instant::now() + idle_timeout);
                    if bytes > observed_bytes && bytes <= source_bytes {
                        observed_bytes = bytes;
                        deadline = Some(tokio::time::Instant::now() + idle_timeout);
                        if let Some(progress) = &progress {
                            progress.send_replace(Some((observed_bytes, source_bytes)));
                        }
                    }
                }
            },
        }
    };
    let result = finish_child_output(
        status,
        stdout_task,
        stderr_task,
        &mut signal_rx,
        context,
        &startup,
    )
    .await?;
    Ok((result, startup))
}

/// End a failed transfer: cancel the feeder, kill the child's group, and join
/// its readers within the shared grace, so a pipe that stays open cannot hang
/// the failure. See [`capture_transfer_child`] for which part matters.
async fn stop_transfer(
    child: &mut tokio::process::Child,
    stdout_task: tokio::task::JoinHandle<Vec<u8>>,
    stderr_task: tokio::task::JoinHandle<Vec<u8>>,
    input: Option<&tokio::task::AbortHandle>,
) {
    if let Some(input) = input {
        input.abort();
    }
    terminate_child(child).await;
    let _ = join_orphaned_readers([stdout_task, stderr_task]).await;
}

/// Interpret the same bounded stream drains for fixed-deadline commands and
/// progress-supervised transfers, so neither path can hide an overflow.
async fn finish_child_output(
    status: Option<std::process::ExitStatus>,
    stdout_task: tokio::task::JoinHandle<Vec<u8>>,
    stderr_task: tokio::task::JoinHandle<Vec<u8>>,
    signal_rx: &mut tokio::sync::mpsc::UnboundedReceiver<DrainFailure>,
    context: &str,
    startup: &StartupState,
) -> Result<CommandResult, BackendFailure> {
    // After a normal exit only a lingering holder's bytes can be cut off, but a
    // surfaced error beats silently missing stderr (the probe carries on instead).
    let [stdout, stderr] = join_orphaned_readers([stdout_task, stderr_task]).await;
    // The exit and the overflow signal can race. Both paths must keep
    // SSH's stderr and leave the startup diagnosis to the caller.
    let (stdout, stderr) = if matches!(startup.failure(false), Some(StartupBannerError::Overflow)) {
        (Vec::new(), stderr.unwrap_or_default())
    } else {
        let status = status.expect("only a stopped overflowing child can lack a status");
        let failed = |stream, detail| format!("reading {context} {stream} ({detail}; {status})");
        let stdout = stdout.map_err(|detail| BackendFailure::new(failed("stdout", detail), ""))?;
        let stderr = stderr.map_err(|detail| BackendFailure::new(failed("stderr", detail), ""))?;
        if let Ok(failure) = signal_rx.try_recv() {
            return Err(BackendFailure::failed_drain(context, failure));
        }
        (stdout, stderr)
    };
    #[cfg(unix)]
    let signal = {
        use std::os::unix::process::ExitStatusExt;
        status.and_then(|status| status.signal())
    };
    #[cfg(not(unix))]
    let signal = None;
    Ok(CommandResult {
        code: status.and_then(|status| status.code()),
        signal,
        stdout,
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
    })
}

/// Join a gone child's stdout and stderr readers within one shared
/// [`CAPTURE_PIPE_GRACE`], aborting any reader still waiting for EOF so it
/// releases the pipe instead of waiting on as a detached task.
async fn join_orphaned_readers(
    readers: [tokio::task::JoinHandle<Vec<u8>>; 2],
) -> [Result<Vec<u8>, String>; 2] {
    let until = tokio::time::Instant::now() + CAPTURE_PIPE_GRACE;
    let mut joined = [Ok(Vec::new()), Ok(Vec::new())];
    for (slot, mut reader) in joined.iter_mut().zip(readers) {
        *slot = match tokio::time::timeout_at(until, &mut reader).await {
            Ok(result) => result.map_err(|error| error.to_string()),
            Err(_) => Err("still open after the command exited".to_string()),
        };
        reader.abort(); // Harmless once joined.
    }
    joined
}

/// Kill a child and every helper in its isolated process group, then reap
/// the direct child before releasing a provisioning lock. Return only an
/// already observed exit. Our SIGKILL says nothing about the host.
pub(super) async fn terminate_child(
    child: &mut tokio::process::Child,
) -> Option<std::process::ExitStatus> {
    // try_wait can reap the child. Its helpers still belong to the same
    // group, but child.id() will no longer give us that group's id.
    #[cfg(unix)]
    let group = child.id();
    let status = child.try_wait().ok().flatten();
    #[cfg(unix)]
    if let Some(pid) = group {
        // SAFETY: every production caller invokes `isolate_process_group`
        // before spawn, so the negative pid names only this child's group.
        unsafe {
            libc::kill(-(pid as i32), libc::SIGKILL);
        }
    }
    let _ = child.kill().await;
    let _ = child.wait().await;
    status
}

/// A probe's stderr reader together with what it has recognized so far.
///
/// The probe's records (the wrapper's marker and its resolved binary) arrive
/// before the handshake, but stderr can stay open long after the probe is
/// stopped: a shared ssh connection's master holds the session's stderr until
/// the remote command ends, and an escaped helper can hold it indefinitely.
/// Waiting for EOF is therefore bounded, and an expired bound must not throw
/// away records that were read long before it. Losing them made a remote
/// probe whose remote command outlived the bound report "answered without
/// reporting its resolved binary", which refused remote uninstall outright
/// (#3005).
struct ProbeStderrReader {
    task: tokio::task::JoinHandle<ProbeStderr>,
    progress: Arc<std::sync::Mutex<ProbeStderr>>,
}

impl ProbeStderrReader {
    fn spawn<R>(
        stream: R,
        signal: tokio::sync::mpsc::UnboundedSender<DrainFailure>,
        tag: Option<Tag>,
    ) -> Self
    where
        R: tokio::io::AsyncRead + Unpin + Send + 'static,
    {
        let progress = Arc::new(std::sync::Mutex::new(ProbeStderr::default()));
        let shared = Arc::clone(&progress);
        let task = tokio::spawn(async move {
            drain_probe_stderr_into(stream, signal, &shared, tag.as_ref()).await
        });
        Self { task, progress }
    }

    /// Wait up to `bound` for stderr EOF. If it does not come, cancel the
    /// reader (it must not outlive the probe) and return what it had read.
    async fn finish(mut self, bound: Duration) -> ProbeStderr {
        let drained = tokio::time::timeout(bound, &mut self.task).await;
        // Aborting a joined task is harmless.
        self.task.abort();
        match drained {
            Ok(Ok(complete)) => complete,
            _ => self
                .progress
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone(),
        }
    }
}

/// Terminate a protocol probe and retain its bounded stderr prefix.
///
/// Probe stdout belongs to the framed handshake, so this is the common cleanup
/// half for the independently drained diagnostic stream. Over a shared ssh
/// connection, stderr reaches EOF only once the remote command is done.
/// Killing the ssh process closes the remote command's stdin and stdout, so a
/// remote stdio proxy then ends on the EOF or on its next write, but how soon
/// that happens is up to the remote side. The two-second bound keeps a slow
/// remote command, or an escaped helper, from retaining a host planning slot;
/// see [`ProbeStderrReader`] for why expiry keeps what was read.
async fn stop_probe(child: &mut tokio::process::Child, stderr: ProbeStderrReader) -> ProbeStderr {
    stop_probe_with_status(child, stderr).await.1
}

/// The SSH client may have exited on its own just before a bad read.
/// Preserve that evidence for the diagnosis, including exit 255.
async fn stop_probe_with_status(
    child: &mut tokio::process::Child,
    stderr: ProbeStderrReader,
) -> (Option<std::process::ExitStatus>, ProbeStderr) {
    let status = terminate_child(child).await;
    (status, stderr.finish(Duration::from_secs(2)).await)
}

/// Whether the hello failed because the connection ended, as opposed to the
/// host having answered something the reader couldn't understand.
///
/// Only these failures are eligible for positive-absence exit
/// classification, and only for them is "closed before hello completion" the
/// truth. Other failures keep the reader's complaint about what arrived
/// (such as malformed JSON), unless SSH or unexpected text explains it.
/// They can never become absence through a later exit status. The kinds
/// are listed rather than excluded because the reader reports bad data as
/// `ErrorKind::Other`.
///
/// Two kinds of unreadable answer still land here. A banner of fewer than four
/// bytes, followed by the end of the stream, is a cut-off frame to the reader.
/// And a program that prints a banner and exits before this helm's own hello is
/// written fails that write with a broken pipe before the banner is read.
fn handshake_io_failure(error: &std::io::Error) -> bool {
    use std::io::ErrorKind;
    ClosedBeforeHello::is_cause_of(error)
        || matches!(
            error.kind(),
            ErrorKind::UnexpectedEof | ErrorKind::BrokenPipe | ErrorKind::ConnectionReset
        )
}

#[async_trait]
impl ProvisioningBackend for SystemBackend {
    async fn remove_temporary_copies(
        &self,
        target: &ProvisioningTarget,
        directory: &Path,
        prefix: &str,
    ) -> Result<(), BackendFailure> {
        let context = "removing temporary copies on the host";
        let script = orphan_cleanup_script(directory, prefix)
            .map_err(|error| BackendFailure::own(context, error.to_string()))?;
        self.require_shell(target, &script, context).await?;
        Ok(())
    }

    async fn remove_owned_file(
        &self,
        target: &ProvisioningTarget,
        path: &Path,
    ) -> Result<(), BackendFailure> {
        SystemBackend::remove_owned_file(self, target, path).await
    }

    async fn setup_github_git(&self, target: &ProvisioningTarget) -> Result<(), BackendFailure> {
        let output = self.run_shell(target,
            "command -v gh >/dev/null 2>&1 || exit 0\ngh auth setup-git --force --hostname github.com >/dev/null",
            COMMAND_TIMEOUT).await?;
        match output.code {
            Some(0) => Ok(()),
            _ => Err(BackendFailure::new(
                format!(
                    "could not configure GitHub's git helper ({})",
                    output.failure_status()
                ),
                output.stderr,
            )),
        }
    }
    async fn host_home(&self, target: &ProvisioningTarget) -> Result<PathBuf, BackendFailure> {
        let failure = || BackendFailure::new("could not read the host's home folder", "");
        let output = self
            .require_shell(
                target,
                "case \"$HOME\" in /*) cd -P -- \"$HOME\" && printf '%s' \"$PWD\" ;; *) exit 1 ;; esac",
                "could not read the host's home folder",
            )
            .await?;
        let home = PathBuf::from(String::from_utf8(output.stdout).map_err(|_| failure())?);
        if !home.is_absolute() {
            return Err(failure());
        }
        Ok(home)
    }
    async fn wait_tensorlake_ssh(&self, target: &ProvisioningTarget) -> Result<(), BackendFailure> {
        self.wait_sandbox_ssh(target).await
    }

    async fn prepare_tensorlake_sandbox(
        &self,
        target: &ProvisioningTarget,
    ) -> Result<PathBuf, BackendFailure> {
        self.prepare_sandbox(target).await
    }

    async fn read_small_file(
        &self,
        target: &ProvisioningTarget,
        path: &Path,
    ) -> Result<Option<Vec<u8>>, BackendFailure> {
        self.read_agent_file(target, path).await
    }

    async fn refuse_copied_supervisor(
        &self,
        target: &ProvisioningTarget,
        state_dir: &Path,
    ) -> Result<(), BackendFailure> {
        self.check_copied_state(target, state_dir).await
    }

    async fn finish_snapshot_install(
        &self,
        target: &ProvisioningTarget,
        unit: &str,
        state_dir: &Path,
    ) -> Result<(), BackendFailure> {
        self.finish_prepared_install(target, unit, state_dir).await
    }
    async fn probe(&self, target: &ProbeTarget) -> Result<ProbeObservation, BackendFailure> {
        let identity = match &self.helm_store {
            Some(store) => Some(store.helm_identity().await.map_err(|error| {
                BackendFailure::own("reading the helm's identity", error.to_string())
            })?),
            None => None,
        };
        let (mut child, markers) = self.spawn_probe(target).await?;
        let remote = markers.is_some();
        // The probe's process group, kept for the path below where the child
        // has already been reaped and `child.id()` no longer answers.
        let group = child.id();
        let stdout = child.stdout.take().expect("piped probe stdout");
        let (stdout, startup) =
            StartupStdoutReader::new(stdout, markers.as_ref().and_then(|m| m.stdout.as_ref()));
        let stdin = child.stdin.take().expect("piped probe stdin");
        let stderr = child.stderr.take().expect("piped probe stderr");
        let (stderr_signal_tx, mut stderr_signal_rx) = tokio::sync::mpsc::unbounded_channel();
        let _stderr_signal_guard = stderr_signal_tx.clone();
        let stderr_task =
            ProbeStderrReader::spawn(stderr, stderr_signal_tx, markers.map(|m| m.tag));
        let mut counted = CountingReader {
            inner: stdout,
            bytes: 0,
            excerpt: PreNulExcerpt::default(),
            eof: false,
        };
        let mut reader = FrameReader::new(&mut counted);
        let mut writer = FrameWriter::new(stdin);
        // Probing checks ownership even while a host connection is up.
        // It never registers an upward link or changes the stored owner.
        let handshake_result = tokio::select! {
            result = tokio::time::timeout(
                PROBE_TIMEOUT,
                async {
                    match identity {
                        Some(identity) => handshake_as_helm(
                            &mut reader,
                            &mut writer,
                            HelmHello {
                                identity,
                                answers_agent_requests: false,
                                expected_host_identity: None,
                                take_over: None,
                            },
                        ).await,
                        None => handshake(&mut reader, &mut writer, "helm").await,
                    }
                },
            ) => result,
            failure = stderr_signal_rx.recv() => {
                let failure = failure.expect("probe stderr signal sender disappeared");
                drop(writer);
                let stderr = stop_probe(&mut child, stderr_task).await;
                return Err(BackendFailure::new(
                    format!("reading supervisor probe {} ({})", failure.stream, failure.detail),
                    if stderr.prefix.is_empty() {
                        String::from_utf8_lossy(&failure.prefix).into_owned()
                    } else {
                        stderr.diagnostic()
                    },
                ));
            }
        };
        // Nothing is written after the hello, so stdin closes here. The
        // remote stdio proxy ends once it reads that EOF, but stopping the
        // probe delivers the same EOF to it, so this close does not decide
        // when a shared connection's master releases stderr (see
        // `stop_probe`).
        drop(writer);
        // The frame reader borrows the counter. A failed write may have
        // left it untouched, in which case we still need to read stdout.
        drop(reader);
        match handshake_result {
            Ok(Ok(ControlMsg::Hello {
                build_version,
                host_identity,
                database_schema,
                helm_owner_refusal,
                ..
            })) => {
                let stderr = stop_probe(&mut child, stderr_task).await;
                if let Ok(failure) = stderr_signal_rx.try_recv() {
                    return Err(BackendFailure::new(
                        format!(
                            "reading supervisor probe {} ({})",
                            failure.stream, failure.detail
                        ),
                        String::from_utf8_lossy(&failure.prefix),
                    ));
                }
                let dial_farhelm = if remote {
                    stderr
                        .resolved_farhelm
                        .as_deref()
                        .map(bytes_path)
                        .transpose()
                        .map_err(|error| {
                            BackendFailure::own(
                                "the remote probe reported an unusable resolved binary",
                                error.to_string(),
                            )
                        })?
                        .ok_or_else(|| {
                            BackendFailure::new(
                                "the remote probe answered without reporting its resolved binary",
                                stderr.diagnostic(),
                            )
                        })?
                } else {
                    target.probe_farhelm.clone()
                };
                path_text(&dial_farhelm)?;
                if let Some(owner) = helm_owner_refusal {
                    return Ok(ProbeObservation::OwnedSupervisor {
                        owner,
                        build_version,
                        host_identity,
                        dial_farhelm,
                        dial_state_dir: target.probe_state_dir.clone(),
                    });
                }
                Ok(ProbeObservation::Supervisor {
                    build_version,
                    host_identity,
                    dial_farhelm,
                    dial_state_dir: target.probe_state_dir.clone(),
                    database_schema,
                })
            }
            // A version-skew refusal must be recognized BEFORE the failure
            // arms below: `handshake` returns it as an error, and any of them
            // would turn a supervisor that is there into a failed probe.
            // Until 2026-09-01 one did, and the first cross-protocol UPDATE
            // attempt ended in "closed before hello completion with exit
            // status 0". The hello DID complete; the peer was refused for
            // speaking another protocol, which is a positive presence
            // observation, not a failure.
            Ok(Err(error)) if VersionSkew::cause_of(&error).is_some() => {
                let skew =
                    VersionSkew::cause_of(&error).expect("guard established the skew payload");
                // The owner and the identity in the refused hello are left
                // out: a plan must not rest on them (R-DMXPN), and the
                // connection manager is what acts on the owner (R-39HEM).
                let (peer_build, database_schema) =
                    (skew.peer_build.clone(), skew.peer_database_schema);
                let stderr = stop_probe(&mut child, stderr_task).await;
                // Same post-stop drain-failure check as the completed-hello
                // arm above, for the same reason: a stderr READ failure is a
                // broken probe transport whichever hello came back, and the
                // two sibling arms must not drift on it.
                if let Ok(failure) = stderr_signal_rx.try_recv() {
                    return Err(BackendFailure::new(
                        format!(
                            "reading supervisor probe {} ({})",
                            failure.stream, failure.detail
                        ),
                        String::from_utf8_lossy(&failure.prefix),
                    ));
                }
                // The dial coordinates resolve exactly as in the completed-
                // hello arm above: the remote script printed its resolved
                // binary to stderr before exec'ing it, and the local target
                // named the binary directly.
                let dial_farhelm = if remote {
                    stderr
                        .resolved_farhelm
                        .as_deref()
                        .map(bytes_path)
                        .transpose()
                        .map_err(|error| {
                            BackendFailure::own(
                                "the remote probe reported an unusable resolved binary",
                                error.to_string(),
                            )
                        })?
                        .ok_or_else(|| {
                            BackendFailure::new(
                                "the remote probe answered without reporting its resolved binary",
                                stderr.diagnostic(),
                            )
                        })?
                } else {
                    target.probe_farhelm.clone()
                };
                path_text(&dial_farhelm)?;
                Ok(ProbeObservation::SkewedSupervisor {
                    peer_build,
                    dial_farhelm,
                    dial_state_dir: target.probe_state_dir.clone(),
                    database_schema,
                })
            }
            Ok(Err(error)) if handshake_io_failure(&error) => {
                let status = tokio::select! {
                    result = child.wait() => match result {
                        Ok(status) => status,
                        Err(wait_error) => {
                            let stderr = stop_probe(&mut child, stderr_task).await;
                            let context = "waiting for the failed supervisor probe";
                            return Err(if stderr.prefix.is_empty() {
                                BackendFailure::own(context, wait_error.to_string())
                            } else {
                                BackendFailure::new(context, stderr.diagnostic())
                            });
                        }
                    },
                    failure = stderr_signal_rx.recv() => {
                        let failure = failure.expect("probe stderr signal sender disappeared");
                        let stderr = stop_probe(&mut child, stderr_task).await;
                        return Err(BackendFailure::new(
                            format!("reading supervisor probe {} ({})", failure.stream, failure.detail),
                            if stderr.prefix.is_empty() {
                                String::from_utf8_lossy(&failure.prefix).into_owned()
                            } else {
                                stderr.diagnostic()
                            },
                        ));
                    },
                    _ = tokio::time::sleep(Duration::from_secs(2)) => {
                        let stderr = stop_probe(&mut child, stderr_task).await;
                        return Err(BackendFailure::new(
                            "the supervisor probe closed without a hello but did not exit",
                            stderr.diagnostic(),
                        ));
                    }
                };
                // The child is gone but a helper it started (an ssh
                // `ProxyCommand`, say) may not be, and it would hold the
                // stderr pipe the wait below needs closed: kill the rest of
                // the group now. The group id cannot have been reused while
                // any such member is alive, which is the only case the kill
                // is for.
                #[cfg(unix)]
                if let Some(pid) = group {
                    // SAFETY: `spawn_probe` isolated the child in its own
                    // process group, whose id is the child's pid.
                    unsafe {
                        libc::kill(-(pid as i32), libc::SIGKILL);
                    }
                }
                // A child can close stdin after writing stdout, so the
                // handshake writer may report BrokenPipe before its reader
                // has been polled. Drain one frame after exit to distinguish
                // genuinely empty positive absence from buffered malformed
                // protocol bytes without trusting task scheduling order.
                let stdout_empty = if counted.bytes == 0 {
                    tokio::time::timeout(
                        Duration::from_secs(2),
                        FrameReader::new(&mut counted).read_frame(),
                    )
                    .await
                    .is_ok()
                        && counted.bytes == 0
                } else {
                    false
                };
                // Bounded even so, because this probe runs on a helm-owned
                // task that nothing cancels: a helper that left the group (one
                // that started its own session or process group) could
                // otherwise hold stderr open, just as in `stop_probe`.
                let stderr = stderr_task.finish(Duration::from_secs(2)).await;
                if let Ok(failure) = stderr_signal_rx.try_recv() {
                    return Err(BackendFailure::new(
                        format!(
                            "reading supervisor probe {} ({})",
                            failure.stream, failure.detail
                        ),
                        String::from_utf8_lossy(&failure.prefix),
                    ));
                }
                let mut code = status.code();
                if let Some(failure) = self.probe_ssh_failure(
                    &target.transport,
                    Some(status),
                    &stderr,
                    &startup,
                    counted.excerpt,
                    counted.eof,
                ) {
                    return Err(failure);
                }
                // The reported script result cannot replace a local transport signal.
                if let Some(route) = target.transport.route()
                    && code.is_some()
                {
                    let Some(reported) = stderr.command_status else {
                        return Err(missing_command_status(
                            route,
                            code,
                            &status.to_string(),
                            stderr.diagnostic(),
                        ));
                    };
                    code = Some(reported);
                }
                if code == Some(POSITIVE_ABSENCE_EXIT)
                    && startup.matched()
                    && stdout_empty
                    && (!remote || stderr.command_started)
                {
                    return Ok(ProbeObservation::Absent);
                }
                let status =
                    code.map_or_else(|| status.to_string(), |code| format!("exit status {code}"));
                let detail =
                    format!("the supervisor probe closed before hello completion with {status}");
                Err(BackendFailure::new(detail, stderr.diagnostic()))
            }
            result => {
                // Scanner overflow is a read error. End the command now,
                // retaining a natural exit if one already happened.
                let (status, stderr) = stop_probe_with_status(&mut child, stderr_task).await;
                if matches!(&result, Ok(Err(_)))
                    && (startup.failure(false).is_some() || counted.excerpt.readable())
                    && let Some(failure) = self.probe_ssh_failure(
                        &target.transport,
                        status,
                        &stderr,
                        &startup,
                        counted.excerpt,
                        counted.eof,
                    )
                {
                    return Err(failure);
                }
                // Both descriptions can repeat what the host sent, and
                // `rendered` bounds and escapes only the stderr part.
                let message = match result {
                    Ok(Ok(other)) => format!(
                        "Couldn't understand the host's response while checking for a supervisor ({})",
                        peer_text(&format!("{other:?}"))
                    ),
                    Err(_) => "the supervisor probe timed out".to_string(),
                    Ok(Err(error)) => format!(
                        "Couldn't read the host's response while checking for a supervisor ({})",
                        peer_text(&error.to_string())
                    ),
                };
                Err(BackendFailure::new(message, stderr.diagnostic()))
            }
        }
    }

    async fn installed_version(
        &self,
        target: &ProbeTarget,
    ) -> Result<Option<String>, BackendFailure> {
        // The program's own status is folded into 1, so that a 255 can only be SSH's. Its output is cut on the host: a
        // program that prints a lot is one more that can't be read, not a command that failed over its output limit.
        let script = format!(
            "{}[ -n \"$resolved\" ] || exit 1; \
             version=$(\"$resolved\" --version 2>/dev/null) || exit 1; printf '%.300s' \"$version\"",
            Self::resolve_farhelm_sh(&shell_path(&target.probe_farhelm)?),
        );
        let output = self
            .run_shell(&target.transport, &script, COMMAND_TIMEOUT)
            .await?;
        match output.code {
            Some(0) => Ok(parse_version_output(&output.stdout)),
            None | Some(255) => {
                Err(output
                    .into_failure("Couldn't check the installed Farhelm version on this host"))
            }
            Some(_) => Ok(None),
        }
    }

    async fn inspect(&self, target: &ProbeTarget) -> Result<ReachOutcome, BackendFailure> {
        // The Linux inspection itself runs systemd commands. Choose the OS
        // before it, so remote Macs never probe that substrate.
        let system = self
            .require_shell(
                &target.transport,
                "uname -s",
                "identifying the host operating system",
            )
            .await?;
        match classify_uname_os(&system.stdout) {
            UnameOs::Linux => {},
            UnameOs::Darwin => {
                let output = self.require_shell(&target.transport, MACOS_REACH_SH, "inspecting the Mac host").await?;
                return parse_macos_reach_output(&output.stdout);
            },
            UnameOs::Other => return Ok(ReachOutcome::Manual("automatic provisioning does not support this host operating system; run the supervisor manually".into())),
            UnameOs::Empty | UnameOs::Unexpected => return Err(system.unreadable_uname(&target.transport)),
        }
        // Unit discovery must read the user manager's environment, not only
        // the login shell's. Those environments can disagree about
        // XDG_CONFIG_HOME, and writing to the shell's directory would leave
        // a valid-looking unit that this manager never searches.
        //
        // The environment is fetched by a first command and read here in
        // Rust (`manager_unit_dir_choice`), not with `sed` in the script
        // below: `show-environment` escapes values that need it, so a config
        // directory with a space came back as `$'…'` and was refused as
        // relative. The reach script then gets the chosen directory as a
        // quoted literal, and an empty one means `$HOME/.config/systemd/user`
        // with the shell's own HOME, as before.
        let (manager, unit_dir) = match self.manager_unit_dir_choice(target).await? {
            ManagerUnitDir::Unavailable => ("unavailable", String::new()),
            ManagerUnitDir::RelativeXdg => ("unsupported-xdg", String::new()),
            ManagerUnitDir::UnreadableXdg => {
                return Ok(ReachOutcome::Manual(
                    "the systemd user manager reports XDG_CONFIG_HOME in an escaped form, and \
                     busctl could not read it from the user bus, so Farhelm cannot determine its \
                     unit directory; run the supervisor manually on this host."
                        .to_string(),
                ));
            }
            ManagerUnitDir::Xdg(dir) => ("usable", dir),
            ManagerUnitDir::HomeDefault => ("usable", String::new()),
        };
        let script = format!(
            "if [ -r /etc/os-release ]; then . /etc/os-release; fi; \
                      printf '%s\\0%s\\0%s\\0' 'farhelm-reach-v1' \"${{ID-}}\" \"${{HOME-}}\"; \
                      uname -m | tr -d '\\n'; printf '\\0'; \
                      manager={manager}; unit_dir={unit_dir}; \
                      if [ \"$manager\" = usable ] && [ -z \"$unit_dir\" ]; then \
                        unit_dir=$HOME/.config/systemd/user; fi; \
                      printf '%s\\0%s\\0' \"$manager\" \"$unit_dir\"",
            manager = manager,
            unit_dir = crate::ssh::shell_quote(&unit_dir),
        );
        let output = self
            .run_shell(&target.transport, &script, COMMAND_TIMEOUT)
            .await?;
        if output.code != Some(0) {
            return Err(BackendFailure::new(
                "the provisioning reach check failed",
                output.stderr,
            ));
        }
        parse_reach_output(&output.stdout)
    }

    async fn ensure_directories(
        &self,
        target: &ProvisioningTarget,
        directories: &[DirectorySpec],
    ) -> Result<ActionOutcome, BackendFailure> {
        match target {
            ProvisioningTarget::Local => {
                for directory in directories {
                    // A shared directory that already exists is left exactly
                    // as it is; see `DirectorySpec`.
                    if directory.shared
                        && tokio::fs::metadata(&directory.path)
                            .await
                            .is_ok_and(|metadata| metadata.is_dir())
                    {
                        continue;
                    }
                    tokio::fs::create_dir_all(&directory.path)
                        .await
                        .map_err(|error| {
                            BackendFailure::own(
                                format!("creating folder {}", directory.path.display()),
                                error.to_string(),
                            )
                        })?;
                    set_mode(&directory.path, directory.mode).await?;
                }
            }
            ProvisioningTarget::Remote { .. } => {
                // `install -d -m` chmods a directory that already exists, so a
                // shared one is only handed to it when it is missing.
                let commands = directories
                    .iter()
                    .map(|directory| {
                        let path = shell_path(&directory.path)?;
                        Ok(if directory.shared {
                            format!(
                                "{{ [ -d {path} ] || install -d -m {:o} -- {path}; }}",
                                directory.mode
                            )
                        } else {
                            format!("install -d -m {:o} -- {path}", directory.mode)
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()?
                    .join(" && ");
                self.require_shell(target, &commands, "creating folders on the host")
                    .await?;
            }
        }
        Ok(ActionOutcome::Completed)
    }

    async fn upload_path(
        &self,
        target: &ProvisioningTarget,
        payload: &PreparedPayload,
        destination: &Path,
        temporary: &Path,
    ) -> Result<ActionOutcome, BackendFailure> {
        self.upload_source(target, payload, destination, temporary, None)
            .await
    }

    async fn upload_path_with_progress(
        &self,
        target: &ProvisioningTarget,
        payload: &PreparedPayload,
        destination: &Path,
        temporary: &Path,
        progress: TransferProgress,
    ) -> Result<ActionOutcome, BackendFailure> {
        self.upload_source(target, payload, destination, temporary, Some(progress))
            .await
    }

    async fn install_path(
        &self,
        target: &ProvisioningTarget,
        payload: &PreparedPayload,
        destination: &Path,
        temporary: &Path,
        mode: u32,
    ) -> Result<ActionOutcome, BackendFailure> {
        match target {
            ProvisioningTarget::Local => {
                self.install_source(
                    target,
                    InstallSource::Path(payload.path()),
                    &payload.hash,
                    InstallDestination {
                        path: destination,
                        temporary,
                        mode,
                        description: "payload",
                        expected: None,
                    },
                )
                .await
            }
            ProvisioningTarget::Remote { .. } => {
                self.install_uploaded_source(target, &payload.hash, destination, temporary, mode)
                    .await
            }
        }
    }

    async fn install_bytes_checked(
        &self,
        target: &ProvisioningTarget,
        content: &[u8],
        destination: &Path,
        temporary: &Path,
        mode: u32,
        expected: Option<ExpectedSettings<'_>>,
    ) -> Result<ActionOutcome, BackendFailure> {
        self.install_source(
            target,
            InstallSource::Bytes(content),
            &hex_sha256(content),
            InstallDestination {
                path: destination,
                temporary,
                mode,
                description: SERVICE_FILE,
                expected,
            },
        )
        .await
    }

    async fn daemon_reload(
        &self,
        target: &ProvisioningTarget,
    ) -> Result<ActionOutcome, BackendFailure> {
        self.require_shell(
            target,
            "systemctl --user daemon-reload",
            "reloading the systemd user manager",
        )
        .await?;
        Ok(ActionOutcome::Completed)
    }

    async fn enable_now(
        &self,
        target: &ProvisioningTarget,
        unit: &str,
        unit_path: &Path,
    ) -> Result<ActionOutcome, BackendFailure> {
        let enable_target = if self.runtime_units {
            shell_path(unit_path)?
        } else {
            crate::ssh::shell_quote(unit)
        };
        let runtime = if self.runtime_units { " --runtime" } else { "" };
        self.require_shell(
            target,
            &format!("systemctl --user{runtime} enable --now -- {enable_target}"),
            "enabling and starting the supervisor unit",
        )
        .await?;
        Ok(ActionOutcome::Completed)
    }

    async fn enable_linger(
        &self,
        target: &ProvisioningTarget,
    ) -> Result<ActionOutcome, BackendFailure> {
        match &self.linger {
            LingerBehavior::Real => {
                let output = self
                    .run_shell(target, ENABLE_LINGER_SCRIPT, ENABLE_LINGER_TIMEOUT)
                    .await?;
                if output.code == Some(0) {
                    return Ok(ActionOutcome::Completed);
                }
                let account = String::from_utf8_lossy(&output.stdout);
                let outcome = linger_failure_outcome(output.code, &account, &output.stderr);
                if matches!(outcome, Ok(ActionOutcome::Degraded(_))) {
                    // The host's own words go to the log, not the step
                    // message: remote stderr is untrusted text, and the
                    // step only needs to say what linger being off means and
                    // how to change it.
                    warn!(
                        code = ?output.code,
                        stderr = %linger_log_stderr(&output.stderr),
                        "enabling linger failed; the supervisor starts at login, not at boot"
                    );
                }
                outcome
            }
            #[cfg(any(test, feature = "test-seams"))]
            LingerBehavior::Simulated(Ok(())) => Ok(ActionOutcome::Completed),
            #[cfg(any(test, feature = "test-seams"))]
            LingerBehavior::Simulated(Err(message)) => Ok(ActionOutcome::Degraded(
                linger_degraded_message(&format!("Lingering was refused ({message})"), "dev"),
            )),
        }
    }

    async fn restart(
        &self,
        target: &ProvisioningTarget,
        unit: &str,
    ) -> Result<ActionOutcome, BackendFailure> {
        let unit = crate::ssh::shell_quote(unit);
        self.require_shell_within(
            target,
            &format!("systemctl --user restart -- {unit}"),
            "systemctl --user restart",
            RESTART_SUPERVISOR_TIMEOUT,
        )
        .await?;
        Ok(ActionOutcome::Completed)
    }

    async fn launch_agent(
        &self,
        target: &ProvisioningTarget,
        domain: &str,
        label: &str,
        plist: &Path,
        refresh: bool,
    ) -> Result<ActionOutcome, BackendFailure> {
        require_remote(target, "starting the launchd supervisor")?;
        let script = super::macos::start_script(domain, label, plist, refresh)?;
        // Only a refresh boots out a running job and may wait out its stop.
        let timeout = if refresh {
            MAC_REFRESH_TIMEOUT
        } else {
            COMMAND_TIMEOUT
        };
        self.require_shell_within(target, &script, "starting the launchd supervisor", timeout)
            .await?;
        Ok(ActionOutcome::Completed)
    }

    async fn stop_launch_agent(
        &self,
        target: &ProvisioningTarget,
        domain: &str,
        label: &str,
        farhelm: &Path,
        state: &Path,
    ) -> Result<ActionOutcome, BackendFailure> {
        require_remote(
            target,
            "stopping the launchd supervisor and its terminal and agent hosts",
        )?;
        let script = super::macos::stop_script(domain, label, farhelm, state)?;
        self.require_shell_within(
            target,
            &script,
            "stopping the launchd supervisor and its terminal and agent hosts",
            MAC_STOP_SUPERVISOR_TIMEOUT,
        )
        .await?;
        Ok(ActionOutcome::Completed)
    }

    /// Read-only, so it runs on either transport, though only UNINSTALL
    /// planning asks and that refuses the local row before it gets here.
    ///
    /// The output is NUL-separated: existence, symlink and real-directory flags, a
    /// canonical path (empty when unresolvable) with a verified alternate
    /// home prefix normalized, that path before normalization, and an
    /// inside-`removed` flag, per asked path, then the default state
    /// directory and its six fields, then the unit's `ActiveState`, then
    /// its `FragmentPath` and the state directory its running supervisor was
    /// started with, each with its six fields (a path that is not known
    /// prints empty, then three `0` flags, two empty paths and a `0` flag,
    /// through `%s` because a literal `\00` would read the second flag's
    /// digit as part of an octal escape), then the mount points at or below
    /// each asked path's two spellings ([`MOUNT_POINTS_SH`], or on a Mac
    /// [`super::macos::MAC_MOUNT_POINTS_SH`]), ended by an empty field. A
    /// failed service inspection or mount listing fails the whole command
    /// on either platform. On a Mac, a successful listing can still have
    /// ambiguous lines that the parser skips. The resolver uses `readlink -f`
    /// because GNU and BusyBox both provide it.
    async fn inspect_uninstall(
        &self,
        target: &ProvisioningTarget,
        unit: &str,
        launchd_domain: Option<&str>,
        paths: &[&Path],
        removed: &Path,
    ) -> Result<UninstallInspection, BackendFailure> {
        // Only the home may have two names. For example, alex logs in with
        // /home/alex while systemd still loads its unit through
        // /srv/accounts/a1, a bind mount of that same home. readlink -f
        // leaves both names intact. The reach probe derives planned paths
        // from this same SSH login's HOME (or the manager's XDG_CONFIG_HOME),
        // so normalize every resolved path against that login home once.
        // This also catches a registered state directory spelled
        // /srv/accounts/a1/.local/lib/farhelm/data: without normalization,
        // the text containment check misses data inside the removed lib.
        //
        // Walk from the resolved path toward the root; the nearest home
        // identity wins if a home is itself mounted inside that home. Keep
        // the rewrite only if the TWO FULL PATHS are -ef. A non-recursive
        // home bind can expose different files below a nested mount: home
        // identity alone would then approve a unit uninstall won't remove.
        // Missing files and unsupported -ef tests retain today's spelling.
        // An absent/unresolvable home, or / as home, disables rewriting.
        //
        // Do not replace this with identity comparisons of arbitrary
        // folders or files. /srv/shared-units mounted at each account's
        // .config/systemd/user, or /opt/farhelm mounted at each account's
        // .local/lib/farhelm, must stay refused: removing them affects
        // everyone. Neither has a home ancestor to rewrite. A hard-linked
        // unit under .local/share/systemd/user remains a DIFFERENT path
        // after home normalization too; removing the planned unit would
        // leave that copy for systemd to start again. The comparisons in
        // service.rs and PlanLayout::plan_uninstall that accept a path
        // deliberately stay text comparisons over these normalized values,
        // not general identities; identity only ever adds a refusal (below).
        // The rewrite is per path, so a lib rewritten to the login home can
        // hold state left in the alias spelling (a nested mount the bind
        // lacks fails that state's -ef); the unnormalized spelling printed
        // beside each path lets planning still see that containment.
        //
        // Two spellings still miss the lib reached through one bind of the
        // home and the state through another, with a mount over a folder
        // above the install folder (~/install, say) visible through only
        // the home's own path: each keeps its bind's spelling, so neither
        // spelling of the state starts with either of the lib's, and no
        // mount lies under either lib spelling for MOUNT_POINTS_SH to
        // report, yet `rm -rf` of the lib reaches the data. So
        // each path also reports whether a folder on its unnormalized
        // resolution's way to the root is -ef the folder to be removed. That
        // identity only refuses (R-GKP1N: uninstall "still refuses layouts it
        // cannot tell apart safely"); it never accepts.
        let mut script = format!("removed={}\n", shell_path(removed)?);
        script.push_str(UNINSTALL_CANONICAL_PATH_SH);
        script.push_str(
            r#"home=''
if [ -n "${HOME-}" ]; then
    canonical_path "$HOME"
    home=$canonical
fi
resolve() {
    if [ -e "$1" ] || [ -L "$1" ]; then printf 1; else printf 0; fi
    printf '\0'
    if [ -L "$1" ]; then printf 1; else printf 0; fi
    printf '\0'
    if [ -d "$1" ] && [ ! -L "$1" ]; then printf 1; else printf 0; fi
    printf '\0'
    canonical_path "$1"
    resolved=$canonical
    raw=$resolved
    case "$home" in
        ''|/) ;;
        *)
            parent=$resolved
            suffix=''
            while [ -n "$parent" ]; do
                if [ "$parent" -ef "$home" ] 2>/dev/null; then
                    rewritten=$home$suffix
                    if [ "$rewritten" -ef "$resolved" ] 2>/dev/null; then
                        resolved=$rewritten
                    fi
                    break
                fi
                case "$parent" in /) break ;; esac
                suffix=/${parent##*/}$suffix
                case "$parent" in
                    */*) parent=${parent%/*} ;;
                    *) break ;;
                esac
                if [ -z "$parent" ]; then parent=/; fi
            done
            ;;
    esac
    under=0
    ancestor=$raw
    while [ -n "$ancestor" ]; do
        if [ "$ancestor" -ef "$removed" ] 2>/dev/null; then under=1; break; fi
        case "$ancestor" in
            /*/*) ancestor=${ancestor%/*} ;;
            /?*) ancestor=/ ;;
            *) break ;;
        esac
    done
    printf '%s\0%s\0%s\0' "$resolved" "$raw" "$under"
}
resolve_if_known() {
    printf '%s\0' "$1"
    if [ -n "$1" ]; then resolve "$1"; else printf '%s\0%s\0%s\0\0\0%s\0' 0 0 0 0; fi
}
"#,
        );
        // Only mounts under each path's spellings (collected in "$@", empty
        // under `sh -c`) leave the host: a whole table can pass the 64 KiB cap.
        script.push_str(if launchd_domain.is_some() {
            super::macos::MAC_MOUNT_POINTS_SH
        } else {
            MOUNT_POINTS_SH
        });
        for path in paths {
            script.push_str(&format!("resolve {}; ", shell_path(path)?));
            script.push_str("set -- \"$@\" \"$resolved\" \"$raw\"; ");
        }
        let service_inspection = match launchd_domain {
            Some(domain) => super::macos::job_inspection_script(domain, unit)?,
            None => format!(
                "{RUNNING_STATE_DIR_SH}\
                active=$(systemctl --user show -p ActiveState --value -- {unit}) || exit 1; \
                fragment=$(systemctl --user show -p FragmentPath --value -- {unit}) || exit 1; \
                main_pid=$(systemctl --user show -p MainPID --value -- {unit}) || exit 1; \
                running_state=$(running_state_dir \"$main_pid\");",
                unit = crate::ssh::shell_quote(unit)
            ),
        };
        // A relative folder counts as unknown: it would resolve against this
        // login's folder, not the service's. Farhelm's own service files
        // always name an absolute one.
        script.push_str(&format!(
            "case \"${{XDG_STATE_HOME-}}\" in /*) state=\"$XDG_STATE_HOME/farhelm\" ;; \
               *) state=\"$HOME/.local/state/farhelm\" ;; esac; \
             printf '%s\\0' \"$state\"; resolve \"$state\"; \
             {service_inspection} \
             case \"$running_state\" in /*) ;; *) running_state='' ;; esac; \
             printf '%s\\0' \"$active\"; \
             resolve_if_known \"$fragment\"; resolve_if_known \"$running_state\"; \
             for p in \"$@\"; do if [ -n \"$p\" ]; then \
               mount_points \"$p\" '\\0' || exit 1; fi; done; printf '\\0'",
        ));
        let output = self
            .require_shell(target, &script, "inspecting the installation to remove")
            .await?;
        parse_uninstall_inspection(&output.stdout, paths).ok_or_else(|| {
            BackendFailure::new(
                "inspecting the installation to remove returned malformed output",
                String::from_utf8_lossy(&output.stdout),
            )
        })
    }

    async fn disable(
        &self,
        target: &ProvisioningTarget,
        unit: &str,
    ) -> Result<ActionOutcome, BackendFailure> {
        require_remote(target, "disabling the supervisor unit")?;
        // `--runtime` mirrors `enable_now`: the real-transport fixture links
        // its unit for this boot only, and only a runtime disable removes
        // that link. An implicit reload is harmless: uninstall deliberately
        // forgets process-only termination before stopping the unit. Its
        // explicit reload follows file removal for units still on disk.
        let runtime = if self.runtime_units { " --runtime" } else { "" };
        let unit = crate::ssh::shell_quote(unit);
        self.require_shell(
            target,
            &format!("systemctl --user{runtime} disable -- {unit}"),
            "disabling the supervisor unit",
        )
        .await?;
        Ok(ActionOutcome::Completed)
    }

    async fn remove_unit(
        &self,
        target: &ProvisioningTarget,
        destination: &Path,
    ) -> Result<ActionOutcome, BackendFailure> {
        require_remote(target, "removing the supervisor unit file")?;
        let script = format!(
            "f={file}; \
             if [ ! -e \"$f\" ] && [ ! -L \"$f\" ]; then printf absent; exit 0; fi; \
             rm -f -- \"$f\"",
            file = shell_path(destination)?,
        );
        let output = self
            .require_shell(target, &script, "removing the supervisor unit file")
            .await?;
        Ok(if output.stdout == b"absent" {
            ActionOutcome::Skipped(format!("{} was already gone", destination.display()))
        } else {
            ActionOutcome::Completed
        })
    }

    /// End the service and the state directory's terminal and agent hosts.
    /// A retry may find the unit forgotten but its hosts still alive, or all
    /// of them gone and the lib directory, with the installed `farhelm` in
    /// it, already removed.
    async fn stop(
        &self,
        target: &ProvisioningTarget,
        unit: &str,
        farhelm_program: &Path,
        state_dir: &Path,
    ) -> Result<ActionOutcome, BackendFailure> {
        const CONTEXT: &str = "stopping the supervisor and its terminal and agent hosts";
        require_remote(target, CONTEXT)?;
        // Stop the supervisor before ending its hosts directly. The
        // daemon-reload before this step has already dropped the removed
        // unit's process-only stop policy, so this stop signals the
        // supervisor and everything in its group together (a private tmux
        // server an earlier release left there included). The steps after it
        // end what outlived the supervisor, such as hosts left running by a
        // stop under the old policy.
        //
        // Terminal and agent hosts come first of those, through the installed
        // farhelm's `internal stop-terminal-hosts`, which ends both kinds
        // (agent hosts in `agents`, terminal hosts in `hosts`) and whose
        // command line and the meaning of its exit status 0 every release
        // keeps (R-MAH6H). That 0 is the only proof that every host is
        // stopped, so any other status, 2 included (a farhelm from before the
        // command), fails the step and leaves the host listed for a retry.
        // The command runs whenever the state directory has a `hosts` or an
        // `agents`, of any kind and whatever it holds: the command's contract
        // has callers decide by whether those exist and leaves judging their
        // contents to the command. Only a state directory with neither (an
        // install from before hosts, or one that never started any) skips
        // it. An `agents` alone runs it too: agent hosts with no terminal
        // host beside them must not be left running.
        //
        // That makes the retry after the lib removal, which deletes this
        // farhelm, depend on both being gone. So once the command has
        // confirmed every host stopped, the step removes what the hosts left
        // in each (socket files the command could not remove, which it
        // reports only as a note) and then the directory itself, and fails,
        // while the farhelm is still there to run again, if anything else is
        // in one or a removal fails. A socket directory whose farhelm is
        // already gone can only follow a removal from outside; it fails the
        // step with a way to end the hosts by hand, never reading as success.
        // The state directory is absolute, as the command requires: planning
        // refuses any other.
        //
        // Lookups go through `stat` in the C locale rather than shell
        // existence predicates, which collapse every error into false: only
        // the known GNU, uutils and BusyBox missing-path diagnostics excuse
        // treating `hosts` or `agents`, or the `farhelm` a lib-gone retry no
        // longer has, as absent. Other lookup errors retain the host, failing
        // the step before `stop-terminal-hosts` runs (the unit is already
        // stopped by then). The two directory names are fixed words, so
        // `$present`, the list of those that exist, splits safely unquoted.
        let script = format!(
            "export LC_ALL=C; farhelm={farhelm}; \
             data={data}; changed=no; present=; \
             state=$(systemctl --user show -p ActiveState --value -- {unit}) || exit 1; \
             case \"$state\" in inactive|failed) ;; \
               *) systemctl --user stop -- {unit} || exit 1; changed=yes ;; esac; \
             for name in {hosts} {agents}; do dir=$data/$name; \
               if inspection=$(stat -c '%F' -- \"$dir\" 2>&1); then present=\"$present $name\"; \
               else status=$?; case \"$inspection\" in \
                 {missing}) ;; \
                 *) printf '%s\\n' \"$inspection\" >&2; exit \"$status\" ;; esac; fi; done; \
             kinds() {{ case \"$1\" in {hosts}) what='terminal hosts'; one='terminal host' ;; \
               *) what='agent hosts'; one='agent host' ;; esac; }}; \
             if [ -n \"$present\" ]; then \
               if program=$(stat -L -c '%F' -- \"$farhelm\" 2>&1); then :; else status=$?; \
                 case \"$program\" in \
                   {missing}) for name in $present; do kinds \"$name\"; dir=$data/$name; \
                     printf '%s\\n' \"$what may still be running: $dir exists, \
             but $farhelm, which would stop them, is gone; end every process whose command line \
             names a socket in $dir, remove $dir, and run uninstall again\" >&2; done; exit 1 ;; \
                   *) printf '%s\\n' \"$program\" >&2; exit \"$status\" ;; esac; fi; \
               if error=$(\"$farhelm\" internal stop-terminal-hosts --state-dir \"$data\" 2>&1); \
               then changed=yes; else status=$?; \
                 if [ -n \"$error\" ]; then printf '%s\\n' \"$error\" >&2; fi; \
                 for name in $present; do kinds \"$name\"; \
                   printf '%s\\n' \"$farhelm internal stop-terminal-hosts exited with status $status; \
             $what in $data/$name may still be running\" >&2; done; \
                 exit \"$status\"; fi; \
               for name in $present; do kinds \"$name\"; dir=$data/$name; \
                 others=$(find \"$dir\" -mindepth 1 -maxdepth 1 ! -type s -print 2>&1) || {{ \
                   printf '%s\\n' \"$others\" \"cannot list $dir to remove what its stopped $what \
             left\" >&2; exit 1; }}; \
                 if [ -n \"$others\" ]; then \
                   printf '%s\\n' \"the $what stopped, but $dir holds entries that are not \
             $one sockets, which uninstall does not remove; remove them and run uninstall \
             again:\" \"$others\" >&2; exit 1; fi; \
                 removal=$(find \"$dir\" -mindepth 1 -maxdepth 1 -type s \
             -exec rm -f -- {{}} \\; 2>&1); \
                 if error=$(rmdir -- \"$dir\" 2>&1); then :; else \
                   left=$(ls -A -- \"$dir\" 2>&1); \
                   for line in \"$removal\" \"$error\"; do \
                     if [ -n \"$line\" ]; then printf '%s\\n' \"$line\" >&2; fi; done; \
                   printf '%s\\n' \"the $what stopped, but $dir could not be removed; \
             left in it:\" \"$left\" >&2; exit 1; fi; done; \
             fi; \
             if [ \"$changed\" = no ]; then printf absent; fi",
            unit = crate::ssh::shell_quote(unit),
            farhelm = shell_path(farhelm_program)?,
            data = shell_path(state_dir)?,
            hosts = farhelm_common::terminal_hosts::HOSTS_DIR_NAME,
            agents = farhelm_common::terminal_hosts::AGENTS_DIR_NAME,
            missing = STAT_MISSING_PATH_PATTERNS,
        );
        let output = self
            .require_shell_within(target, &script, CONTEXT, STOP_SUPERVISOR_TIMEOUT)
            .await?;
        Ok(if output.stdout == b"absent" {
            ActionOutcome::Skipped(
                "the supervisor and its terminal and agent hosts were already gone".to_string(),
            )
        } else {
            ActionOutcome::Completed
        })
    }

    /// Planning refuses a lib directory that is itself a symlink, and
    /// confirmation plans again, so a link made before the user confirmed
    /// is caught there. The test is repeated here, in the same shell as the
    /// `rm`, for a link made after that re-check, while the earlier steps
    /// (disable, unit removal, reload, stop) ran. A dangling link refuses
    /// too: `-L` sees it where `-e` does not. Planning's refusal of a mount
    /// on or inside the directory is repeated here for the same reason.
    async fn remove_directory(
        &self,
        target: &ProvisioningTarget,
        path: &Path,
    ) -> Result<ActionOutcome, BackendFailure> {
        require_remote(target, "removing Farhelm's lib directory")?;
        // This transport helper is also used after the host's binary is gone.
        // Detect the native mount table directly rather than persist OS state
        // in the host registry solely for a retry's filesystem guard.
        let system = self
            .require_shell(target, "uname -s", "identifying the host filesystem")
            .await?;
        let mounts = match classify_uname_os(&system.stdout) {
            UnameOs::Darwin => super::macos::MAC_MOUNT_POINTS_SH,
            UnameOs::Linux => MOUNT_POINTS_SH,
            UnameOs::Empty | UnameOs::Unexpected => return Err(system.unreadable_uname(target)),
            UnameOs::Other => {
                return Err(BackendFailure::new(
                    "unsupported host filesystem inspection",
                    "",
                ));
            }
        };
        let script = format!(
            "{mounts}d={dir}; \
             if [ ! -e \"$d\" ] && [ ! -L \"$d\" ]; then printf absent; exit 0; fi; \
             if [ -L \"$d\" ]; then \
               printf '%s\\n' \"refusing to remove $d: it has become a symbolic link since uninstall \
             last checked it, and removing it would leave the installation it points to in place; \
             nothing was removed\" >&2; exit 81; fi; \
             r=$(readlink -f -- \"$d\") && [ -n \"$r\" ] || exit 1; \
             inside=$(mount_points \"$r\" '\\n') || exit 1; \
             if [ -n \"$inside\" ]; then \
               printf '%s\\n' \"refusing to remove $d: something is mounted on or inside it ($inside), and \
             removing it would also delete the files that mount shows; nothing was removed\" >&2; \
             exit 82; fi; \
             rm -rf -- \"$d\"",
            dir = shell_path(path)?,
        );
        let output = self
            .require_shell(target, &script, "removing Farhelm's lib directory")
            .await?;
        Ok(if output.stdout == b"absent" {
            ActionOutcome::Skipped(format!("{} was already gone", path.display()))
        } else {
            ActionOutcome::Completed
        })
    }
}

/// Preserve the name for Uninstall's containment and file-identity checks.
///
/// The sentinel keeps shell substitution from stripping newlines in the
/// path itself. Remove just the terminator printed by `readlink`. Refuse
/// the inspection if a newline remains, including one at the end of a name.
/// An unresolved path still has the empty spelling expected by the caller.
const UNINSTALL_CANONICAL_PATH_SH: &str = r#"newline='
'
canonical_path() {
    canonical=$(readlink -f -- "$1" 2>/dev/null && printf '%s' x) || { canonical=''; return; }
    canonical=${canonical%x}
    canonical=${canonical%"$newline"}
    case "$canonical" in
        *"$newline"*)
            printf '%s\n' 'Uninstall cannot safely inspect a path containing a newline. Use Remove in Hosts to stop using this host.' >&2
            exit 1
            ;;
    esac
}
"#;

/// Shell function `mount_points DIR SEP`: print each mount point at or below
/// DIR, a non-empty resolved path, each followed by SEP (`'\0'` or `'\n'`).
///
/// Field 5 of `/proc/self/mountinfo` is a resolved path with `\ooo` octal
/// escapes for space, tab, newline and backslash, decoded here through
/// `printf %b`'s `\0ooo` form so it compares with `readlink -f` output.
/// An unreadable mount table fails the caller on both platforms. A Mac
/// uses [`super::macos::MAC_MOUNT_POINTS_SH`] to parse its native listing.
const MOUNT_POINTS_SH: &str = r#"mount_points() {
    [ -r /proc/self/mountinfo ] || {
        printf '%s\n' 'cannot read the mount table /proc/self/mountinfo' >&2
        return 1
    }
    while read -r _ _ _ _ point _; do
        case $point in *\\*)
            point=$(printf '%s' "$point" | sed 's/\\/\\0/g')
            point=$(printf '%b' "$point") ;;
        esac
        case $point in "$1" | "$1"/*) printf "%s$2" "$point" ;; esac
    done < /proc/self/mountinfo
}
"#;

/// Shell function `running_state_dir PID`: print the argument after
/// `--state-dir` on the command line of process PID, or nothing.
///
/// The running process is asked, not the unit file, which may have been edited
/// since the process started. PID 0 is systemd's answer for a unit with no main
/// process. A process that is gone, cannot be read or names no folder prints
/// nothing and fails nothing: only planning knows whether that matters.
/// `2>/dev/null` stands before the input redirection so that it also covers
/// the shell's own error for a process that has just exited.
const RUNNING_STATE_DIR_SH: &str = r#"running_state_dir() {
    case "$1" in ''|0|*[!0-9]*) return 0 ;; esac
    tr '\000' '\n' 2>/dev/null < "/proc/$1/cmdline" | sed -n '/^--state-dir$/{n;p;q;}'
}
"#;

/// Parse [`SystemBackend::inspect_uninstall`]'s output, or `None` when it
/// does not have exactly the fields asked for.
pub(super) fn parse_uninstall_inspection(
    output: &[u8],
    asked: &[&Path],
) -> Option<UninstallInspection> {
    fn host_path<'a>(
        fields: &mut impl Iterator<Item = &'a [u8]>,
        path: PathBuf,
    ) -> Option<HostPath> {
        fn flag<'a>(fields: &mut impl Iterator<Item = &'a [u8]>) -> Option<bool> {
            match fields.next()? {
                b"1" => Some(true),
                b"0" => Some(false),
                _ => None,
            }
        }
        let exists = flag(fields)?;
        let symlink = flag(fields)?;
        let dir = flag(fields)?;
        let canonical = fields.next()?;
        let raw = fields.next()?;
        let under_removed = flag(fields)?;
        let resolved = |field: &[u8]| {
            (!field.is_empty())
                .then(|| bytes_path(field).ok())
                .flatten()
        };
        Some(HostPath {
            path,
            exists,
            symlink,
            dir,
            canonical: resolved(canonical),
            raw: resolved(raw),
            under_removed,
        })
    }
    /// A path the host may not know: an empty one is `None`, and its six
    /// placeholder fields are still read and checked.
    fn known_path<'a>(fields: &mut impl Iterator<Item = &'a [u8]>) -> Option<Option<HostPath>> {
        let path = bytes_path(fields.next()?).ok()?;
        let known = !path.as_os_str().is_empty();
        let found = host_path(fields, path)?;
        Some(known.then_some(found))
    }
    let mut fields = output.split(|byte| *byte == 0);
    let paths = asked
        .iter()
        .map(|path| host_path(&mut fields, path.to_path_buf()))
        .collect::<Option<Vec<_>>>()?;
    let default_state = bytes_path(fields.next()?).ok()?;
    let default_state_dir = host_path(&mut fields, default_state)?;
    let unit_active_state = String::from_utf8(fields.next()?.to_vec()).ok()?;
    let unit_fragment = known_path(&mut fields)?;
    let running_state_dir = known_path(&mut fields)?;
    // Mount points never print empty, so an empty field ends their list.
    let mounts = fields
        .by_ref()
        .take_while(|field| !field.is_empty())
        .map(|field| bytes_path(field).ok())
        .collect::<Option<Vec<_>>>()?;
    // The output ends with a NUL, which leaves one empty trailing field.
    if fields.next() != Some(b"") || fields.next().is_some() {
        return None;
    }
    Some(UninstallInspection {
        paths,
        default_state_dir,
        unit_active_state,
        unit_fragment,
        running_state_dir,
        mounts,
    })
}

/// Refuse an UNINSTALL host action on the direct local transport.
///
/// Uninstall is planned only for remote rows (the helm's own machine is
/// `farhelm uninstall`'s), so a local plan cannot reach these actions; this
/// keeps the local executor from growing an implementation nothing can call.
fn require_remote(target: &ProvisioningTarget, what: &str) -> Result<(), BackendFailure> {
    match target {
        ProvisioningTarget::Remote { .. } => Ok(()),
        ProvisioningTarget::Local => Err(BackendFailure::new(
            format!("{what} is not done on the helm's own machine; use farhelm uninstall there"),
            "",
        )),
    }
}

/// Encode a path as one remote shell word, refusing bytes that cannot cross
/// SSH's text command boundary without changing meaning.
pub(super) fn shell_path(path: &Path) -> Result<String, BackendFailure> {
    Ok(crate::ssh::shell_quote(&path_text(path)?))
}

/// Build a remote checksum command whose filename is the shell redirection
/// operand rather than a `sha256sum` argument.
pub(super) fn remote_sha256sum(path: &str) -> String {
    format!("sha256sum < {path}")
}

/// Preserve a path exactly at every text-only SSH, registry, and systemd
/// boundary. Rejecting before confirmation is safer than displaying one path
/// and later mutating a lossy approximation of it.
///
/// Provisioning's failure type over [`crate::units::path_text`], which owns
/// the rule so that unit rendering and remote command lines cannot come to
/// disagree about which paths are representable. No host ran anything, so
/// there is no host stderr to carry.
pub(super) fn path_text(path: &Path) -> Result<String, BackendFailure> {
    crate::units::path_text(path).map_err(|error| BackendFailure::new(format!("{error:#}"), ""))
}

/// Set the final mode on a temporary file before its atomic rename.
#[cfg(unix)]
pub(super) async fn set_mode(path: &Path, mode: u32) -> Result<(), BackendFailure> {
    use std::os::unix::fs::PermissionsExt;
    tokio::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .await
        .map_err(|error| {
            BackendFailure::own(
                format!("setting permissions on {}", path.display()),
                error.to_string(),
            )
        })
}

/// Non-Unix builds do not carry Unix executable mode bits.
#[cfg(not(unix))]
pub(super) async fn set_mode(_path: &Path, _mode: u32) -> Result<(), BackendFailure> {
    Ok(())
}

/// Preserve native Unix HOME bytes until a later text-only boundary rejects
/// them explicitly.
#[cfg(unix)]
fn bytes_path(bytes: &[u8]) -> anyhow::Result<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    Ok(PathBuf::from(std::ffi::OsString::from_vec(bytes.to_vec())))
}

/// Non-Unix paths in command output must decode as UTF-8.
#[cfg(not(unix))]
fn bytes_path(bytes: &[u8]) -> anyhow::Result<PathBuf> {
    Ok(PathBuf::from(std::str::from_utf8(bytes)?))
}

/// Lowercase digest spelling shared with `sha256sum` output.
pub(super) fn hex_sha256(bytes: &[u8]) -> String {
    lower_hex(&Sha256::digest(bytes))
}

/// Lowercase hex of a finished digest, the spelling `sha256sum` prints.
///
/// Written out by hand because sha2 0.11's digest output (a `hybrid_array`
/// array) no longer implements `LowerHex`, so `format!("{:x}", ...)` stopped
/// compiling.
fn lower_hex(digest: &[u8]) -> String {
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write;
        write!(&mut out, "{byte:02x}").expect("writing to String cannot fail");
    }
    out
}

/// The remote host's stderr from a degraded `loginctl enable-linger`, as the
/// helm's log line carries it: escaped and bounded by [`peer_text`].
///
/// The host is untrusted (R-BN9KY), and the field is written with the
/// Display formatter, which would pass terminal control sequences straight
/// into the operator's terminal; peer error text is escaped wherever it is
/// logged, as R-GZX6D has the host manager do. A function of its own so the
/// escaping can be tested without capturing the log.
pub(crate) fn linger_log_stderr(stderr: &str) -> String {
    peer_text(stderr.trim())
}

/// Turns lingering on for the account the script runs as, or confirms that it
/// is on.
///
/// A host's policy can refuse the request although lingering is already on:
/// an administrator ran the command an earlier refusal showed, and every
/// Update asks again. So a failed request reads the setting before it counts.
/// Only an exact `yes` is success, and a setting that cannot be read keeps
/// the request's failure.
///
/// On a failure, the script prints the account's name on stdout, so the
/// message about the failure can name the account in the command an
/// administrator runs ([`linger_admin_command`]). It exits with loginctl's own
/// status either way, which is what [`linger_failure_outcome`] reads. The C
/// locale keeps the refusal's wording recognizable there, and
/// `--no-ask-password` turns a password question nobody could answer into a
/// refusal.
pub(crate) const ENABLE_LINGER_SCRIPT: &str = "account=$(id -un)\n\
     LC_ALL=C loginctl --no-ask-password enable-linger \"$account\" && exit 0\n\
     status=$?\n\
     [ \"$(loginctl show-user -p Linger --value -- \"$account\" 2>/dev/null)\" = yes ] && exit 0\n\
     printf '%s\\n' \"$account\"; exit \"$status\"";

/// How long the setup step waits for [`ENABLE_LINGER_SCRIPT`].
///
/// The script asks the login service up to twice, and when that service has
/// stopped answering, each `loginctl` call gives up only after its own bus
/// timeout, by default about 25 seconds. Both have to fit, so that the script
/// itself reports the failure and the step is skipped with a warning. With
/// [`COMMAND_TIMEOUT`] the second call would be cut off, which fails the whole
/// run and leaves an Update with its new files installed and the old
/// supervisor running ([`linger_failure_outcome`]).
const ENABLE_LINGER_TIMEOUT: Duration = Duration::from_secs(60);

/// The command an administrator can run to turn lingering on for `account`,
/// the name the host reported for its own account.
///
/// People paste this after reading it in Farhelm, and it starts with `sudo`,
/// while the name is text from an untrusted host (R-BN9KY, R-4MRGE). So the
/// name goes in only if it is a plain one: ASCII letters, digits, `.`, `_` and
/// `-`, not starting with `-` (which loginctl would read as an option), and at
/// most 64 characters. For anything else the command shows `<account>` for the
/// reader to fill in; quoting an odd name instead would leave it to the reader
/// to notice what it does.
pub(crate) fn linger_admin_command(account: &str) -> String {
    let account = account.strip_suffix('\n').unwrap_or(account);
    let plain = (1..=64).contains(&account.len())
        && !account.starts_with('-')
        && account
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'));
    let account = if plain { account } else { "<account>" };
    format!("sudo loginctl enable-linger {account}")
}

/// The words for a host left without lingering: `reason` as a sentence without
/// its full stop, what the missing setting means for the user, and the command
/// that would fix it (R-QS055).
///
/// Both the step and the finished run show this text. It says sessions "may"
/// end because that depends on the host's login settings and on whether the
/// account is logged in some other way.
pub(super) fn linger_degraded_message(reason: &str, account: &str) -> String {
    format!(
        "{reason}. The supervisor starts at login, not at boot. Sessions may end when this \
         account's last login closes (for example, when Farhelm disconnects). To prevent that, an \
         administrator can run: {}",
        linger_admin_command(account)
    )
}

/// What a failed `loginctl enable-linger` means for the run. `account` is what
/// [`ENABLE_LINGER_SCRIPT`] printed, and only [`linger_admin_command`] decides
/// whether any of it is shown.
///
/// Linger is the optional step (R-23V6X: an optional step that
/// cannot be done is reported and skipped), and it runs before an Update
/// restarts the supervisor onto its new binary. So any failure of the remote
/// command itself degrades the step, whatever loginctl said: a missing
/// loginctl, an unreachable system bus, or a refusal worded in a way nothing
/// here recognizes would otherwise fail every Update of that host, leaving it
/// on the old version with the new files already installed. Only a failure
/// of ssh itself (status 255, or no status) stays fatal, because then the
/// host was not reached at all and the steps after this one cannot work
/// either.
pub(super) fn linger_failure_outcome(
    code: Option<i32>,
    account: &str,
    stderr: &str,
) -> Result<ActionOutcome, BackendFailure> {
    match linger_failure_reason(code, stderr) {
        Some(reason) => Ok(ActionOutcome::Degraded(linger_degraded_message(
            &reason, account,
        ))),
        None => Err(BackendFailure::new("enabling linger", stderr.to_string())),
    }
}

/// Why `loginctl enable-linger` did not turn lingering on, as a sentence
/// without its full stop: refused, or the status loginctl ended with. `None`
/// when the exit does not show that loginctl ran at all (ssh's own 255, or no
/// status).
///
/// The words are fixed. The host's stderr only tells the two apart and is
/// never quoted, so host setup and a container host's button say the same.
pub(crate) fn linger_failure_reason(code: Option<i32>, stderr: &str) -> Option<String> {
    if linger_was_refused(code, stderr) {
        return Some("Lingering was refused".to_owned());
    }
    code.filter(|code| !matches!(code, 0 | 255))
        .map(|code| format!("Lingering could not be enabled (loginctl exited with status {code})"))
}

/// Recognize only a loginctl authorization refusal after the remote command
/// actually ran. SSH also reports authentication failures as permission
/// errors, commonly with status 255, so stderr text alone cannot justify
/// reporting a degraded boot-persistence outcome.
pub(super) fn linger_was_refused(code: Option<i32>, stderr: &str) -> bool {
    // Exit 255 belongs to ssh, not to the remote loginctl command. Requiring
    // a command exit code and its own diagnostic prevents an authentication
    // refusal containing "permission denied" from becoming a benign
    // best-effort linger degradation.
    if !code.is_some_and(|code| code != 0 && code != 255) {
        return false;
    }
    let lower = stderr.to_ascii_lowercase();
    let refusal = [
        "permission denied",
        "access denied",
        "authentication is required",
        "interactive authentication required",
        "not authorized",
    ]
    .iter()
    .any(|message| lower.contains(message));
    let loginctl_evidence = lower.contains("loginctl") || lower.contains("linger");
    refusal && loginctl_evidence
}

/// Where the reach check should look for the host's user units, as decided
/// from the manager's environment.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum ManagerUnitDir {
    /// No usable user manager answered.
    Unavailable,
    /// `XDG_CONFIG_HOME` is set but relative, which the reach check has
    /// always refused as undeterminable.
    RelativeXdg,
    /// `XDG_CONFIG_HOME` could be read only in `show-environment`'s escaped
    /// form (the user bus was unavailable to `busctl`).
    UnreadableXdg,
    /// An absolute `XDG_CONFIG_HOME`; the value is the unit directory.
    Xdg(String),
    /// No `XDG_CONFIG_HOME`: the host shell's `$HOME/.config/systemd/user`.
    HomeDefault,
}

/// Decode the environment probe's output: a source tag (`busctl`,
/// `show-environment` or `unavailable`) and that source's `XDG_CONFIG_HOME`
/// line, if any, each NUL-terminated.
///
/// The directory rule is the one the reach script applied in shell before
/// the environment moved here, kept identical: an absolute
/// `XDG_CONFIG_HOME` names `…/systemd/user`, a relative one is refused, and
/// none at all defers to the host shell's HOME.
///
/// A malformed record is reported without its contents: however carefully
/// the host filters, what came back is unvetted host output, and this
/// diagnostic is shown in the hosts panel.
pub(super) fn manager_unit_dir_from_probe(output: &[u8]) -> Result<ManagerUnitDir, BackendFailure> {
    use crate::units::{ManagerEnvironment, ManagerValue};
    let malformed = |detail: &str| {
        BackendFailure::own(
            "reading the systemd user manager's environment returned malformed output",
            detail.to_string(),
        )
    };
    let fields: Vec<&[u8]> = output.split(|byte| *byte == 0).collect();
    let [tag, text, rest] = fields.as_slice() else {
        return Err(malformed("expected a source tag and one value line"));
    };
    if !rest.is_empty() {
        return Err(malformed("unexpected output after the value line"));
    }
    let text = std::str::from_utf8(text).map_err(|_| malformed("the value line is not UTF-8"))?;
    let environment = match *tag {
        b"unavailable" => return Ok(ManagerUnitDir::Unavailable),
        b"busctl" => ManagerEnvironment::from_busctl_pretty_lines(text)
            .map_err(|_| malformed("busctl's value line is not a JSON string"))?,
        b"show-environment" => ManagerEnvironment::from_show_environment(text),
        _ => return Err(malformed("unknown source tag")),
    };
    Ok(match environment.get("XDG_CONFIG_HOME") {
        ManagerValue::Absent => ManagerUnitDir::HomeDefault,
        ManagerValue::Unreadable => ManagerUnitDir::UnreadableXdg,
        ManagerValue::Value(xdg) if xdg.starts_with('/') => {
            ManagerUnitDir::Xdg(format!("{xdg}/systemd/user"))
        }
        ManagerValue::Value(_) => ManagerUnitDir::RelativeXdg,
    })
}

/// Turn the reach probe's NUL-delimited record into a support decision.
///
/// Nothing here gates on the distro ID. Every real requirement is a
/// capability the probe measured directly: a payload architecture and a
/// usable systemd user manager (with a resolvable, absolute unit
/// directory). The ID is parsed and carried into `Reach` purely so the
/// confirmation plan can name the host it inspected; an empty ID (no
/// `/etc/os-release` at all) is not a reason to refuse a host whose manager
/// is otherwise usable, so it flows through as an empty string rather than
/// a rejection.
pub(super) fn parse_reach_output(output: &[u8]) -> Result<ReachOutcome, BackendFailure> {
    let fields: Vec<&[u8]> = output.split(|byte| *byte == 0).collect();
    if fields.len() != 7 || fields[0] != REACH_RECORD_MARKER.as_bytes() || !fields[6].is_empty() {
        return Err(BackendFailure::new(
            "the provisioning reach check returned malformed output",
            String::from_utf8_lossy(output),
        ));
    }
    if fields[1].len() > 64 {
        return Err(BackendFailure::new(
            "the provisioning reach check returned malformed output",
            String::from_utf8_lossy(output),
        ));
    }
    // This value is shown in the confirmation plan. Validate it before it
    // can become a line in that plan; the ID remains informational and is
    // not treated as a distribution allowlist.
    let distro_id = String::from_utf8_lossy(fields[1]).into_owned();
    if distro_id.chars().any(char::is_control) {
        return Err(BackendFailure::new(
            "the provisioning reach check returned malformed output",
            String::from_utf8_lossy(output),
        ));
    }
    let arch_text = String::from_utf8_lossy(fields[3]);
    let arch = match arch_text.as_ref() {
        "x86_64" => PayloadTarget::LinuxX86_64,
        "aarch64" | "arm64" => PayloadTarget::LinuxAarch64,
        other => {
            return Ok(ReachOutcome::Manual(format!(
                "automatic provisioning has no payload for architecture {other:?}. Run the supervisor manually."
            )));
        }
    };
    // A host without a working manager is no use to a supervisor started by
    // hand either, since that one refuses every session (R-5TGQN), so only the
    // other obstacle points there.
    match fields[4] {
        b"usable" => {}
        b"unsupported-xdg" => {
            return Ok(ReachOutcome::Manual(
                "the systemd user manager reports a relative XDG_CONFIG_HOME, so Farhelm cannot determine its unit directory; run the supervisor manually on this host."
                    .to_string(),
            ));
        }
        _ => {
            return Ok(ReachOutcome::Manual(
                "Farhelm needs a working systemd user manager on a Linux host, but this account's manager didn't answer. Once `systemctl --user status` works on the host, try again."
                    .to_string(),
            ));
        }
    }
    let home = bytes_path(fields[2]).map_err(|error| {
        BackendFailure::own("the host reported an unusable HOME", error.to_string())
    })?;
    if home.as_os_str().is_empty() || !home.is_absolute() {
        return Err(BackendFailure::own(
            "the host reported an unusable HOME",
            format!("expected an absolute path, got {}", home.display()),
        ));
    }
    if let Err(error) = path_text(&home) {
        return Ok(ReachOutcome::Manual(format!(
            "automatic provisioning cannot represent this host's HOME at its text-only plan boundary ({error}); run the supervisor manually with explicit paths."
        )));
    }
    let user_unit_dir = bytes_path(fields[5]).map_err(|error| {
        BackendFailure::own(
            "the host reported an unusable systemd user unit directory",
            error.to_string(),
        )
    })?;
    if user_unit_dir.as_os_str().is_empty()
        || !user_unit_dir.is_absolute()
        || path_text(&user_unit_dir).is_err()
    {
        return Ok(ReachOutcome::Manual(format!(
            "automatic provisioning cannot use the systemd user unit directory {}; run the supervisor manually with explicit paths.",
            user_unit_dir.display()
        )));
    }
    Ok(ReachOutcome::Supported(Reach {
        home,
        user_unit_dir,
        arch,
        distro_id,
        launchd_domain: None,
    }))
}

/// Mac discovery does not ask about systemd. A missing command is a
/// capability refusal, while the desktop app is an ownership refusal shared
/// by setup, Update and uninstall. The current helm owns this private record.
/// The list includes `date` because Update and uninstall need a clock while
/// launchd is removing the supervisor job.
const MACOS_REACH_SH: &str = r#"
missing=''
for tool in launchctl readlink sha256sum stat install chmod mkdir mv cat head tr rm rmdir find ls grep id uname env sh mount sleep date; do
    if ! command -v "$tool" >/dev/null 2>&1; then missing=$tool; break; fi
done
if [ -z "$missing" ] && ! readlink -f -- "$HOME" >/dev/null 2>&1; then missing='readlink -f'; fi
desktop=''
if [ -e "$HOME/Applications/Farhelm.app" ] || [ -e /Applications/Farhelm.app ]; then desktop=installed; fi
printf '%s\0%s\0' farhelm-reach-macos-v1 "${HOME-}"
uname -m | tr -d '\n'; printf '\0'
id -u | tr -d '\n'; printf '\0'
printf '%s\0%s\0' "$missing" "$desktop"
"#;

/// Validate all fields before any remote value becomes a plan path or a
/// launchctl domain. Intel Macs stay outside the representable payload set.
pub(super) fn parse_macos_reach_output(output: &[u8]) -> Result<ReachOutcome, BackendFailure> {
    let malformed = || BackendFailure::new("the Mac reach check returned malformed output", "");
    let fields: Vec<_> = output.split(|byte| *byte == 0).collect();
    if fields.len() != 7 || fields[0] != b"farhelm-reach-macos-v1" || !fields[6].is_empty() {
        return Err(malformed());
    }
    let text = fields
        .iter()
        .map(|field| std::str::from_utf8(field))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| malformed())?;
    if text.iter().any(|field| field.chars().any(char::is_control))
        || !matches!(text[5], "" | "installed")
    {
        return Err(malformed());
    }
    if text[5] == "installed" {
        return Ok(ReachOutcome::MacDesktopApp);
    }
    if !matches!(text[2], "arm64" | "aarch64") {
        return Ok(ReachOutcome::Manual(format!(
            "automatic provisioning has no payload for Mac architecture {:?}",
            text[2]
        )));
    }
    if !text[4].is_empty() {
        return Ok(ReachOutcome::Manual(format!(
            "remote Mac provisioning requires the command {}",
            text[4]
        )));
    }
    let home = PathBuf::from(text[1]);
    if !home.is_absolute() || path_text(&home).is_err() {
        return Err(BackendFailure::new("the Mac reported an unusable HOME", ""));
    }
    let uid = text[3].parse::<u32>().map_err(|_| malformed())?;
    if text[3] != uid.to_string() {
        return Err(malformed());
    }
    Ok(ReachOutcome::Supported(Reach {
        user_unit_dir: home.join("Library/LaunchAgents"),
        home,
        arch: PayloadTarget::MacosAarch64,
        distro_id: "macOS".into(),
        launchd_domain: Some(format!("user/{uid}")),
    }))
}

#[cfg(test)]
mod macos_reach_tests {
    use super::*;

    /// Match the private shell record, including its terminal empty field.
    fn record(home: &str, arch: &str, uid: &str, missing: &str, desktop: &str) -> Vec<u8> {
        [
            "farhelm-reach-macos-v1",
            home,
            arch,
            uid,
            missing,
            desktop,
            "",
        ]
        .join("\0")
        .into_bytes()
    }

    /// Apple silicon must choose Darwin bytes and freeze the SSH user's
    /// domain without requiring any Linux manager evidence.
    #[test]
    fn mac_reach_selects_darwin_payload() {
        let ReachOutcome::Supported(reach) =
            parse_macos_reach_output(&record("/Users/host", "arm64", "501", "", "")).unwrap()
        else {
            panic!("supported Mac refused")
        };
        assert_eq!(reach.arch, PayloadTarget::MacosAarch64);
        assert_eq!(reach.launchd_domain.as_deref(), Some("user/501"));
        assert_eq!(
            reach.user_unit_dir,
            Path::new("/Users/host/Library/LaunchAgents")
        );
    }

    /// Capability/ownership refusals must name the obstacle and never send
    /// a desktop-app owner toward starting a competing supervisor by hand.
    #[test]
    fn mac_reach_refuses_intel_missing_commands_and_desktop_ownership() {
        assert!(matches!(
            parse_macos_reach_output(&record("/Users/host", "arm64", "501", "", "installed"))
                .unwrap(),
            ReachOutcome::MacDesktopApp
        ));
        for (arch, missing, desktop, expected) in [
            ("x86_64", "", "", "no payload"),
            ("arm64", "sha256sum", "", "sha256sum"),
        ] {
            let ReachOutcome::Manual(reason) =
                parse_macos_reach_output(&record("/Users/host", arch, "501", missing, desktop))
                    .unwrap()
            else {
                panic!("unsupported Mac accepted")
            };
            assert!(reason.contains(expected), "{reason}");
            assert!(!reason.contains("manually"));
        }
        for bytes in [
            record("/Users/host", "arm64", "0501", "", ""),
            record("/Users/host\nother", "arm64", "501", "", ""),
            record("relative", "arm64", "501", "", ""),
            b"truncated".to_vec(),
        ] {
            assert!(parse_macos_reach_output(&bytes).is_err());
        }
    }

    /// The inspection itself must record the missing clock before Update or
    /// uninstall can unload a job. Simulate command discovery in the child
    /// shell so this covers the real command list without depending on a Mac.
    #[test]
    fn mac_reach_reports_missing_date_before_planning() {
        let shell = format!(
            r#"
command() {{ [ "$1" = -v ] && [ "$2" != date ]; }}
uname() {{ printf 'arm64\n'; }}
id() {{ printf '501\n'; }}
readlink() {{ return 0; }}
{MACOS_REACH_SH}
"#
        );
        let output = std::process::Command::new("/bin/sh")
            .args(["-c", &shell])
            .env("HOME", "/fixture")
            .output()
            .expect("run the inspection shell");
        assert!(
            output.status.success(),
            "the inspection must return a record"
        );
        let fields: Vec<_> = output.stdout.split(|byte| *byte == 0).collect();
        assert_eq!(
            fields.first().copied(),
            Some(&b"farhelm-reach-macos-v1"[..])
        );
        // The capability field is independent of the desktop ownership check.
        assert_eq!(fields.get(4).copied(), Some(&b"date"[..]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provisioning::ssh_stand_in::{LyingSsh, control_root};

    /// Discovery and Update have to reach a helper too old for the input
    /// deadline, whatever the host's supervisor connection uses and with
    /// tunnels saved. Use the same registered route for both commands so
    /// moving the deadline into the route itself would break this test.
    #[farhelm_testtrace::test]
    async fn saved_ssh_host_tunnels_never_enable_the_probe_watchdog() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("helm.db");
        let store = crate::store::HelmStore::open(&path).await.unwrap();
        let host = store
            .add_ssh_host("remote.example", None, None)
            .await
            .unwrap();
        store
            .save_host_tunnels(
                host,
                vec![farhelm_proto::recipes::Tunnel {
                    sandbox_port: 8000,
                    host: "localhost".into(),
                    port: 9000,
                }],
                None,
            )
            .await
            .unwrap();
        let tunnels = store.tunnels_for_host(host).await.unwrap();
        assert_eq!(tunnels.len(), 1);
        let places = crate::environment::podman_probe::PodmanPlaces::new(directory.path());
        let access = crate::access::resolve_host_access(&store, host, &places)
            .await
            .unwrap();
        let (argv, heartbeat) = access.stdio_argv("farhelm", None);
        assert!(heartbeat);
        assert_eq!(&argv[argv.len() - 2..], ["--stdin-idle-limit-secs", "120"]);
        let crate::access::HostAccess::Remote(route) = access else {
            panic!("expected SSH access");
        };
        let probe = SystemBackend::probe_script("farhelm", None, &route);
        assert!(probe.contains("exec \"$resolved\" internal stdio;"));
        assert!(!probe.contains("--stdin-idle-limit-secs"));
    }

    /// The version a host's installed program reports, asked with the real
    /// script. Anything that can't be read as a version is `None`, which lets
    /// Setup or Update go ahead (R-V0PFN).
    #[farhelm_testtrace::test]
    async fn installed_version_reads_the_real_program() {
        let control = control_root();
        let mut backend = SystemBackend::new(control.path().to_owned());
        backend.launcher = Arc::new(LyingSsh { omit_record: false });
        let program = control.path().join("farhelm");
        let ask = async || {
            backend
                .installed_version(&ProbeTarget {
                    transport: ProvisioningTarget::ssh("fixture.example"),
                    probe_farhelm: program.clone(),
                    probe_state_dir: None,
                })
                .await
                .unwrap()
        };
        assert_eq!(ask().await, None, "no program");
        for (body, expected) in [
            (
                "[ \"$*\" = --version ] && echo 'farhelm 1.2.3-rc.1'",
                Some("1.2.3-rc.1"),
            ),
            ("echo 'farhelm 1.2.3'; exit 3", None),
            ("exit 255", None),
            ("echo 'farhelm 1.2.3 and more'", None),
            ("echo 'farhelm soon'", None),
            ("echo 'other 1.2.3'", None),
            ("echo warning; echo 'farhelm 1.2.3'", None),
            ("head -c 200000 /dev/zero | tr '\\0' x", None),
        ] {
            // Written by a child: a file this process holds open for writing can be inherited by a child that another
            // test spawns at that moment, and running it then fails with "Text file busy".
            let written = std::process::Command::new("sh")
                .args([
                    "-c",
                    "printf '#!/bin/sh\\n%s\\n' \"$2\" >\"$1\" && chmod 755 \"$1\"",
                ])
                .arg("sh")
                .arg(&program)
                .arg(body)
                .status()
                .unwrap();
            assert!(written.success(), "premise: the program is installed");
            assert_eq!(ask().await.as_deref(), expected, "{body}");
        }
    }

    /// A connection that fails while the host is asked is an error, never "no
    /// version", which would let Setup or Update go ahead unchecked.
    ///
    /// Specified: SSH's own exit status 255 and a client ended by a signal
    /// both fail, the signal also when the host had already reported a
    /// successful command.
    #[farhelm_testtrace::test]
    async fn installed_version_fails_with_the_connection() {
        /// Runs this shell text instead of ssh, with the tagged command in
        /// `$1`. Spawned directly, because the shared-connection stand-in
        /// reports a killed remote session as 255 and never dies itself.
        struct FailingSsh(&'static str);
        impl CommandLauncher for FailingSsh {
            fn spawn(
                &self,
                command: &mut tokio::process::Command,
            ) -> std::io::Result<tokio::process::Child> {
                let tagged = crate::provisioning::ssh_stand_in::replacement_script(command, "true");
                tokio::process::Command::new("sh")
                    .args(["-c", self.0, "ssh", &tagged])
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .kill_on_drop(true)
                    .spawn()
            }
        }
        let control = control_root();
        let mut backend = SystemBackend::new(control.path().to_owned());
        for (client, expected) in [
            ("echo 'connection closed' >&2; exit 255", "exit status 255"),
            ("kill -KILL $$", "terminated by signal 9"),
            ("sh -c \"$1\"; kill -KILL $$", "terminated by signal 9"),
        ] {
            backend.launcher = Arc::new(FailingSsh(client));
            let failure = backend
                .installed_version(&ProbeTarget {
                    transport: ProvisioningTarget::ssh("fixture.example"),
                    probe_farhelm: "farhelm".into(),
                    probe_state_dir: None,
                })
                .await
                .unwrap_err()
                .rendered();
            assert!(failure.contains(expected), "{client}: {failure}");
        }
    }

    /// Attributing a local reason to the host sends people to the wrong
    /// computer. Keep masking and escaping both, since either may repeat
    /// a command's arguments. The final line terminator is layout and
    /// should leave no trace even in single-line warnings.
    #[test]
    fn rendered_says_host_stderr_only_for_host_output() {
        for stderr in ["denied", "denied\n", "denied\r\n"] {
            let host = BackendFailure::new("checking the host", stderr);
            assert_eq!(host.rendered(), "checking the host — host stderr: denied");
            assert_eq!(host.rendered_for_app(), host.rendered());
        }
        let own = |detail: &str| BackendFailure::own("opening the staged payload", detail);
        assert_eq!(
            own("no such\u{1b} file").rendered(),
            r"opening the staged payload: no such\u{1b} file"
        );
        assert!(own(&"x".repeat(5000)).rendered().ends_with("(truncated)"));
        assert_eq!(
            own("proxy secret")
                .map_stderr(|detail| detail.replace("secret", "***"))
                .rendered(),
            "opening the staged payload: proxy ***"
        );
        assert_eq!(BackendFailure::new("whole", "").rendered(), "whole");
    }

    /// A failed step can include commands the user needs to copy. Keep their
    /// quotes, backslashes and line breaks in the app. A log or delivery
    /// warning still has to fit one line, and neither can carry raw controls.
    #[test]
    fn only_the_app_keeps_step_diagnostic_lines() {
        let detail = "failed\r\n\ntry \"a\\b\"\r\u{202e}\n";
        for (failure, prefix) in [
            (BackendFailure::new("step", detail), "step — host stderr: "),
            (BackendFailure::own("step", detail), "step: "),
        ] {
            assert_eq!(
                failure.rendered_for_app(),
                format!("{prefix}failed\n\ntry \"a\\b\"\\u{{d}}\\u{{202e}}")
            );
            assert_eq!(
                failure.to_string(),
                format!(r#"{prefix}failed\u{{d}}\u{{a}}\u{{a}}try "a\b"\u{{d}}\u{{202e}}"#)
            );
        }
        let long = BackendFailure::new("step", "line\n".repeat(1024));
        let app = long.rendered_for_app();
        assert!(app.len() < 1100 && app.ends_with("(truncated)"));
    }

    /// Real failures from both sides of an upload read as what they are.
    ///
    /// Specified: a payload file missing on this computer fails without
    /// "host stderr", and so does a host command that failed without printing
    /// anything, since only its exit status is known. A command that printed
    /// something keeps the label, for its own text and not for the status.
    #[farhelm_testtrace::test]
    async fn an_upload_failure_names_the_side_it_came_from() {
        let control = control_root();
        let mut backend = SystemBackend::new(control.path().to_owned());
        backend.launcher = Arc::new(LyingSsh { omit_record: false });
        let target = ProvisioningTarget::ssh("fixture.example");
        let local = backend
            .remote_put(
                target.route().unwrap(),
                None,
                &control.path().join("missing-payload"),
                &control.path().join("remote"),
                None,
            )
            .await
            .unwrap_err()
            .rendered();
        assert!(
            local.starts_with("reading staged payload size: ") && !local.contains("host stderr"),
            "{local}"
        );
        for (script, expected) in [
            ("exit 3", "fixture (exit status 3)"),
            (
                "echo denied >&2; exit 3",
                "fixture (exit status 3) — host stderr: denied",
            ),
        ] {
            let failure = backend
                .require_shell(&target, script, "fixture")
                .await
                .unwrap_err();
            assert_eq!(failure.rendered(), expected);
        }
    }

    /// When removing the temporary file fails too, the message is still about
    /// the first failure, shown once.
    ///
    /// Why it matters: the finished cleanup message used to be nested inside
    /// the quoted host output, so the user read a quote within a quote and the
    /// first reason was hard to find. The install guard must still recognize
    /// its own refusal behind the suffix.
    #[farhelm_testtrace::test]
    async fn a_failed_cleanup_keeps_the_first_reason_once() {
        let control = control_root();
        let backend = SystemBackend::new(control.path().to_owned());
        // Removing a file refuses a directory, which is the failing cleanup.
        let temporary = control.path().join("temporary");
        std::fs::create_dir(&temporary).unwrap();
        for (primary, expected) in [
            (
                BackendFailure::new(DESTINATION_CHANGED, "denied"),
                " — host stderr: denied",
            ),
            (
                BackendFailure::own(DESTINATION_CHANGED, "denied"),
                ": denied",
            ),
        ] {
            let failure = backend
                .cleanup_temporary_failure(&ProvisioningTarget::Local, &temporary, primary)
                .await;
            assert!(failure.install_refused(DESTINATION_CHANGED));
            assert_eq!(
                failure.rendered(),
                format!("{DESTINATION_CHANGED}{CLEANUP_FAILED}{expected}")
            );
        }
        assert!(temporary.is_dir(), "premise: the cleanup failed");
    }

    /// Canonical path parsing must refuse ambiguous bytes before containment
    /// checks use them. A terminating newline in the path survives capture too.
    #[test]
    fn uninstall_rejects_newlines_in_canonical_paths() {
        let root = tempfile::tempdir().unwrap();
        let resolve = |name: &str| {
            let path = root.path().join(name);
            std::fs::create_dir(&path).unwrap();
            std::process::Command::new("sh")
                .arg("-c")
                .arg(format!(
                    "{UNINSTALL_CANONICAL_PATH_SH}canonical_path \"$1\"; printf '%s' \"$canonical\""
                ))
                .arg("fixture")
                .arg(path)
                .output()
                .unwrap()
        };
        let ordinary = resolve("ordinary directory");
        assert!(ordinary.status.success());
        assert!(ordinary.stdout.ends_with(b"/ordinary directory"));
        for name in ["part\nbreak", "ends\n"] {
            let rejected = resolve(name);
            assert!(!rejected.status.success(), "{name:?} was accepted");
            assert!(rejected.stdout.is_empty());
            let refusal = String::from_utf8_lossy(&rejected.stderr);
            assert!(
                refusal.contains("cannot safely inspect") && refusal.contains("Remove in Hosts")
            );
        }
    }

    /// A long state directory prevents SSH config sharing. Tailscale uses a different socket path,
    /// so its connection failure must keep the diagnostic about the actual peer.
    #[test]
    fn probe_socket_warning_only_applies_to_ordinary_ssh() {
        let backend = SystemBackend::new(PathBuf::from("/fixture").join("a".repeat(120)));
        let route = |access| {
            ProvisioningTarget::remote(RemoteRoute::Ssh {
                destination: "fixture.example".into(),
                access,
            })
        };
        let ordinary = route(crate::ssh::SshAccessKind::UserConfig);
        assert!(
            backend
                .probe_sign_in_unavailable(&ordinary)
                .unwrap()
                .contains("SSH socket needs")
        );
        let tailscale = route(crate::ssh::SshAccessKind::Tailscale);
        assert!(backend.probe_sign_in_unavailable(&tailscale).is_none());
    }

    /// A script can use all one-byte exit codes. Preserve the client's signal
    /// and SSH's own 255 even when the script reported success.
    #[test]
    fn transport_failure_takes_precedence_over_a_recorded_status() {
        let tag = Tag::new();
        let route = RemoteRoute::Ssh {
            destination: "fixture.example".into(),
            access: crate::ssh::SshAccessKind::UserConfig,
        };
        for (body, wrapper_status, transport_status, signal, resolved_status) in [
            ("exit 255", 254, Some(254), None, Some(255)),
            ("exit 0", 0, Some(255), None, Some(255)),
            ("exit 0", 0, None, Some(libc::SIGTERM), None),
        ] {
            let child = std::process::Command::new("sh")
                .args(["-c", &tag.wrap(body)])
                .output()
                .unwrap();
            assert_eq!(child.status.code(), Some(wrapper_status));
            let captured = CommandResult {
                code: transport_status,
                signal,
                stdout: child.stdout,
                stderr: String::from_utf8(child.stderr).unwrap(),
            };
            let result = captured
                .resolve_remote_status(&route, &tag, &StartupState::default())
                .unwrap();
            assert_eq!(result.code, resolved_status);
            assert_eq!(result.signal, signal);
            assert!(result.stderr.is_empty());
        }
        let missing = CommandResult {
            code: None,
            signal: Some(libc::SIGTERM),
            stdout: Vec::new(),
            stderr: "connection closed".into(),
        }
        .resolve_remote_status(&route, &tag, &StartupState::default())
        .unwrap_err();
        assert!(missing.context.contains("terminated by signal"));
        assert!(missing.to_string().contains("connection closed"));
    }

    /// Status framing gets its own allowance. A command can write the entire
    /// diagnostic budget, but an extra peer byte is still a capture failure.
    #[farhelm_testtrace::test]
    async fn tagged_shell_keeps_the_full_stderr_diagnostic_budget() {
        let control = control_root();
        let mut backend = SystemBackend::new(control.path().to_owned());
        backend.launcher = Arc::new(LyingSsh { omit_record: false });
        let target = ProvisioningTarget::ssh("fixture.example");
        let script = |bytes| format!("head -c {bytes} /dev/zero >&2");
        let output = backend
            .require_shell(&target, &script(MAX_CHILD_STREAM_BYTES), "fixture")
            .await
            .unwrap();
        assert_eq!(output.stderr.len(), MAX_CHILD_STREAM_BYTES);
        let failure = backend
            .require_shell(&target, &script(MAX_CHILD_STREAM_BYTES + 1), "fixture")
            .await
            .unwrap_err();
        assert!(failure.context.contains("exceeded the 65536-byte limit"));
    }

    /// Delivery reads private documents on stdout. Even on overflow only
    /// stderr can contribute bytes to an error, bounded for the host view.
    #[farhelm_testtrace::test]
    async fn failed_shell_keeps_only_bounded_stderr() {
        let control = control_root();
        let backend = SystemBackend::new(control.path().to_owned());
        let target = ProvisioningTarget::Local;
        let overflow = backend
            .require_shell(
                &target,
                &format!(
                    "printf 'private-token'; head -c {} /dev/zero",
                    MAX_CHILD_STREAM_BYTES
                ),
                "fixture",
            )
            .await
            .unwrap_err();
        assert!(overflow.context.contains("stdout (exceeded"), "{overflow}");
        assert!(overflow.stderr.is_empty());
        let failure = backend
            .require_shell(
                &target,
                "printf 'private-token'; printf 'denied\\n%2048sEND' '' >&2; exit 13",
                "fixture",
            )
            .await
            .unwrap_err()
            .rendered();
        assert!(failure.contains("exit status 13") && failure.contains(r"denied\u{a}"));
        assert!(failure.ends_with("(truncated)"));
        assert!(!failure.contains("END") && !failure.contains("private-token"));
    }

    /// An empty source cannot fail a data write in the local input feeder.
    /// The earlier remote redirection failure must come from the status record.
    #[farhelm_testtrace::test]
    async fn remote_put_fails_when_ssh_hides_the_upload_error() {
        let control = control_root();
        let mut backend = SystemBackend::new(control.path().to_owned());
        backend.launcher = Arc::new(LyingSsh { omit_record: false });
        let source = control.path().join("empty-payload");
        std::fs::write(&source, []).unwrap();
        let route = RemoteRoute::Ssh {
            destination: "fixture.example".into(),
            access: crate::ssh::SshAccessKind::UserConfig,
        };
        let error = backend
            .remote_put(&route, None, &source, control.path(), None)
            .await
            .unwrap_err();
        assert!(error.context.starts_with("transferring "), "{error:?}");
        assert!(control.path().is_dir());
    }

    /// A lying transport reports zero for a failed command. The record must
    /// preserve the actual code and stderr while binary stdout bypasses it.
    #[farhelm_testtrace::test]
    async fn remote_shell_uses_the_record_when_ssh_reports_zero() {
        let control = control_root();
        let mut backend = SystemBackend::new(control.path().to_owned());
        backend.launcher = Arc::new(LyingSsh { omit_record: false });
        let target = ProvisioningTarget::ssh("fixture.example");
        let output = backend
            .run_shell(
                &target,
                "printf 'x\\000y'; printf 'broken' >&2; exit 44",
                COMMAND_TIMEOUT,
            )
            .await
            .unwrap();
        assert_eq!(output.stdout, b"x\0y");
        assert_eq!(output.stderr, "broken");
        assert_eq!(output.code, Some(44));
        let error = backend
            .require_shell(&target, "exit 42", "fixture command")
            .await
            .unwrap_err();
        assert_eq!(error.context, "fixture command (exit status 42)");
        assert_eq!(error.stderr, "");

        backend.launcher = Arc::new(LyingSsh { omit_record: true });
        let error = backend
            .require_shell(
                &target,
                "printf 'closed early' >&2; exit 17",
                "fixture command",
            )
            .await
            .unwrap_err();
        assert!(
            error
                .context
                .contains("the host did not report how the command ended")
        );
        assert!(error.context.contains("exit status 0"));
        assert!(error.context.contains("Tailscale SSH on macOS"));
        assert_eq!(error.stderr, "closed early");
    }

    /// A real wrapper around the probe can report positive absence even when
    /// SSH says zero. Both the missing executable and the exec'd proxy's own
    /// exit 75 must reach that result. Silence from the wrapper cannot prove it.
    #[farhelm_testtrace::test]
    async fn remote_probe_reads_absence_from_the_record_when_ssh_reports_zero() {
        use std::os::unix::fs::PermissionsExt as _;

        let control = control_root();
        let mut backend = SystemBackend::new(control.path().to_owned());
        backend.launcher = Arc::new(LyingSsh { omit_record: false });
        let executable = control.path().join("fixture-proxy");
        let witness = executable.with_extension("ran");
        let target = ProbeTarget {
            transport: ProvisioningTarget::ssh("fixture.example"),
            probe_farhelm: executable.clone(),
            probe_state_dir: None,
        };
        assert!(!executable.exists());
        assert!(matches!(
            backend.probe(&target).await.unwrap(),
            ProbeObservation::Absent
        ));
        assert!(!witness.exists());
        // Both paths report absence. Only the installed proxy can leave this
        // witness, which proves the second probe ran it.
        std::fs::write(&executable, "#!/bin/sh\nprintf ran > \"$0.ran\"\nexit 75\n").unwrap();
        std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(matches!(
            backend.probe(&target).await.unwrap(),
            ProbeObservation::Absent
        ));
        assert_eq!(std::fs::read(&witness).unwrap(), b"ran");

        backend.launcher = Arc::new(InterruptedProbeClient);
        let error = backend.probe(&target).await.unwrap_err();
        assert!(error.context.contains("signal"), "{error}");

        backend.launcher = Arc::new(LyingSsh { omit_record: true });
        let error = backend.probe(&target).await.unwrap_err();
        assert!(
            error
                .context
                .contains("the host did not report how the command ended")
        );
        assert!(!error.stderr.contains(REMOTE_PROBE_MARKER));
        assert!(!error.stderr.contains("farhelm-command-status-v1"));
    }

    /// Model the local client itself, including its exit by signal after delivering the wrapper's record.
    struct InterruptedProbeClient;

    impl CommandLauncher for InterruptedProbeClient {
        fn spawn(
            &self,
            command: &mut tokio::process::Command,
        ) -> std::io::Result<tokio::process::Child> {
            let script = command.as_std().get_args().last().unwrap();
            let mut client = tokio::process::Command::new("sh");
            client
                .args(["-c", "sh -c \"$1\"; kill -TERM $$", "interrupted-ssh"])
                .arg(script)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .kill_on_drop(true);
            isolate_process_group(&mut client);
            client.spawn()
        }
    }

    /// Proxy environment files use the credential installer's exact bytes,
    /// private mode and atomic replacement. A failed replacement must preserve
    /// the earlier environment and remove its sensitive transfer temporary.
    #[farhelm_testtrace::test]
    async fn private_environment_file_install_preserves_bytes_mode_and_failed_replacement() {
        use std::os::unix::fs::PermissionsExt as _;
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("90-farhelm-proxy.conf");
        let temporary = root.path().join(format!(
            ".90-farhelm-proxy.conf.farhelm-tmp-{}",
            uuid::Uuid::new_v4()
        ));
        let content = b"HTTP_PROXY=\"\"\nhttps_proxy=\"https://u:private-file-marker@proxy.example/\nline\"\n";
        assert!(
            !path.exists() && !temporary.exists(),
            "installation starts from absent owned paths"
        );
        let mut backend = SystemBackend::new(root.path().to_owned());
        backend
            .install_bytes(
                &ProvisioningTarget::Local,
                content,
                &path,
                &temporary,
                0o600,
            )
            .await
            .unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), content);
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert!(
            !temporary.exists(),
            "success must consume the private temporary"
        );
        backend.fail_before_rename = true;
        assert!(
            backend
                .install_bytes(
                    &ProvisioningTarget::Local,
                    b"replacement",
                    &path,
                    &temporary,
                    0o600
                )
                .await
                .is_err()
        );
        assert_eq!(
            std::fs::read(&path).unwrap(),
            content,
            "a failed transfer cannot erase the selected proxy settings"
        );
        assert!(
            !temporary.exists(),
            "failure must remove its sensitive temporary too"
        );
    }

    /// An interrupted upload used to leave a named file in the helm's temp
    /// directory. At the point ssh starts, the fictional credential must be
    /// absent from open regular files and still arrive intact and private.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn remote_credentials_stream_without_a_local_staging_file() {
        use std::os::unix::fs::PermissionsExt as _;
        use std::sync::atomic::{AtomicBool, Ordering};

        /// Inspect open regular files for the marker before the
        /// stand-in creates the simulated remote copy in this process's tree.
        struct CheckUpload {
            marker: String,
            checked: AtomicBool,
        }

        impl CommandLauncher for CheckUpload {
            fn spawn(
                &self,
                command: &mut tokio::process::Command,
            ) -> std::io::Result<tokio::process::Child> {
                if command
                    .as_std()
                    .get_args()
                    .last()
                    .unwrap()
                    .to_string_lossy()
                    .contains("umask 077; cat >")
                {
                    for entry in std::fs::read_dir("/proc/self/fd")? {
                        let path = entry?.path();
                        // The iterator can include a descriptor that just closed.
                        let metadata = match std::fs::metadata(&path) {
                            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                            result => result?,
                        };
                        if !metadata.is_file() || metadata.len() < self.marker.len() as u64 {
                            continue;
                        }
                        let file = match std::fs::File::open(path) {
                            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                            result => result?,
                        };
                        // Scan the original extent in overlapping chunks. A header or
                        // newline must not conceal a copy, even across a chunk boundary.
                        use std::os::unix::fs::FileExt as _;
                        let mut buffer = [0u8; 16384];
                        let mut offset = 0;
                        while metadata.len() - offset >= self.marker.len() as u64 {
                            let len = (metadata.len() - offset).min(buffer.len() as u64) as usize;
                            file.read_exact_at(&mut buffer[..len], offset)?;
                            assert!(
                                !buffer[..len]
                                    .windows(self.marker.len())
                                    .any(|part| part == self.marker.as_bytes()),
                                "credential staged locally"
                            );
                            offset += (len - self.marker.len() + 1) as u64;
                        }
                    }
                    self.checked.store(true, Ordering::Relaxed);
                }
                LoginShell("").spawn(command)
            }
        }

        let root = control_root();
        let mut backend = SystemBackend::new(root.path().to_owned());
        let check = Arc::new(CheckUpload {
            marker: format!("fictional-{}", uuid::Uuid::new_v4()),
            checked: AtomicBool::new(false),
        });
        backend.launcher = check.clone();
        let destination = root.path().join("agent-credentials");
        let temporary = root.path().join(format!(
            ".agent-credentials.farhelm-tmp-{}",
            uuid::Uuid::new_v4()
        ));
        backend
            .install_bytes(
                &ProvisioningTarget::ssh("fixture.example"),
                check.marker.as_bytes(),
                &destination,
                &temporary,
                0o600,
            )
            .await
            .unwrap();
        assert!(check.checked.load(Ordering::Relaxed));
        assert_eq!(
            std::fs::read(destination.as_path()).unwrap(),
            check.marker.as_bytes()
        );
        assert_eq!(
            std::fs::metadata(destination).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    /// Run the real script through a login shell whose startup file
    /// can prevent it from ever reaching the wrapper.
    struct LoginShell(&'static str);

    impl CommandLauncher for LoginShell {
        fn spawn(
            &self,
            command: &mut tokio::process::Command,
        ) -> std::io::Result<tokio::process::Child> {
            assert_eq!(command.as_std().get_program(), "ssh");
            let script = command
                .as_std()
                .get_args()
                .last()
                .unwrap()
                .to_str()
                .unwrap();
            assert!(script.starts_with("printf ") && script.contains("farhelm-stdout-start-v1"));
            let mut remote = tokio::process::Command::new("sh");
            remote.args(["-c", &format!("{}\n{script}", self.0)]);
            super::super::ssh_stand_in::spawn_remote(command, remote)
        }
    }

    /// A new sandbox can drop a connection even after it prints a greeting.
    /// SSH exit 255 must still reach the readiness retry (R-40V4W).
    #[farhelm_testtrace::test]
    async fn sandbox_readiness_retries_a_connection_lost_during_shell_startup() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        /// Fail outside the wrapper on the first connection. Allow exactly
        /// one retry to run the real readiness command.
        struct StartingGateway(AtomicUsize);
        impl CommandLauncher for StartingGateway {
            fn spawn(
                &self,
                command: &mut tokio::process::Command,
            ) -> std::io::Result<tokio::process::Child> {
                match self.0.fetch_add(1, Ordering::Relaxed) {
                    0 => {
                        LoginShell("printf welcome; echo disconnected >&2; exit 255").spawn(command)
                    }
                    1 => LoginShell("").spawn(command),
                    _ => panic!("the second connection was ready"),
                }
            }
        }
        let root = control_root();
        let mut backend = SystemBackend::new(root.path().to_owned());
        let gateway = Arc::new(StartingGateway(AtomicUsize::new(0)));
        backend.launcher = gateway.clone();
        let target = ProvisioningTarget::remote(crate::tensorlake::ssh::route(
            "clone@clone.sandbox.tensorlake.ai",
        ));
        backend.wait_sandbox_ssh(&target).await.unwrap();
        assert_eq!(gateway.0.load(Ordering::Relaxed), 2);
    }

    /// The login shell can run successfully before SSH drops the connection.
    /// A later exit 255 must still win over the wrapper's success record,
    /// without blaming login or quoting the probe's own markers.
    /// Only a failure before login should mention the unavailable prompt.
    #[farhelm_testtrace::test]
    async fn a_probe_transport_failure_after_login_keeps_the_exit_and_diagnostic() {
        /// Report the client's failure independently of the script status.
        /// Both the login shell and the probe record that they started.
        struct DropAfterLogin;
        impl CommandLauncher for DropAfterLogin {
            fn spawn(
                &self,
                command: &mut tokio::process::Command,
            ) -> std::io::Result<tokio::process::Child> {
                let script = super::super::ssh_stand_in::replacement_script(
                    command,
                    &format!("echo '{REMOTE_PROBE_MARKER}' >&2; echo diagnostic >&2"),
                );
                let mut remote = tokio::process::Command::new("sh");
                remote.args([
                    "-c",
                    "printf skipped; sh -c \"$1\"; exit 255",
                    "dropped-ssh",
                    &script,
                ]);
                super::super::ssh_stand_in::spawn_remote(command, remote)
            }
        }
        let root = control_root();
        // All attempts use a socket path too long for interactive sign-in.
        let mut backend = SystemBackend::new(root.path().join("a".repeat(120)));
        backend.launcher = Arc::new(DropAfterLogin);
        let target = ProbeTarget {
            transport: ProvisioningTarget::ssh("fixture.example"),
            probe_farhelm: root.path().join("unused"),
            probe_state_dir: None,
        };
        let message = backend.probe(&target).await.unwrap_err().rendered_for_app();
        assert!(
            message.contains("closed before hello completion with exit status 255"),
            "{message}"
        );
        assert!(!message.contains("skipped"), "{message}");
        assert!(
            message.contains("diagnostic")
                && !message.contains("log in")
                && !message.contains("SSH socket needs"),
            "{message}"
        );
        assert!(
            !message.contains(".:") && !message.contains(REMOTE_PROBE_MARKER),
            "{message}"
        );

        // A greeting doesn't displace the socket warning or the actual SSH diagnostic.
        backend.launcher = Arc::new(LoginShell(
            "printf welcome; echo 'Permission denied (publickey).' >&2; exit 255",
        ));
        let failure = backend.probe(&target).await.unwrap_err();
        let message = failure.rendered_for_app();
        let (first, _) = message.split_once("The host printed text").unwrap();
        assert!(
            first.contains("SSH socket needs") && first.contains("Permission denied (publickey)"),
            "{message}"
        );
        assert!(
            first.contains("connection. SSH failed (exit status 255) — host stderr")
                && first.ends_with("Permission denied (publickey).\nhost stdout: \"welcome\"\n"),
            "{message}"
        );
        assert!(
            failure
                .to_string()
                .contains("Permission denied (publickey). The host printed text"),
            "{failure}"
        );

        backend.launcher = Arc::new(LoginShell("echo diagnostic >&2; exit 255"));
        let message = backend.probe(&target).await.unwrap_err().rendered_for_app();
        assert!(
            message.contains("SSH socket needs") && message.contains("exit status 255"),
            "{message}"
        );
        assert!(
            message.contains(" — host stderr: diagnostic") && !message.contains(".: host stderr"),
            "{message}"
        );
    }

    /// Feed the scanner an overflow and supply an already observed SSH exit.
    /// Racing a real child's exit against the probe's kill would only sometimes
    /// exercise this case. A binary stream over the same limit gets no shell advice.
    #[farhelm_testtrace::test]
    async fn probe_overflow_keeps_an_observed_ssh_failure_first() {
        use std::os::unix::process::ExitStatusExt;
        let root = control_root();
        let backend = SystemBackend::new(root.path().to_owned());
        let stderr = ProbeStderr {
            prefix: b"diagnostic".to_vec(),
            ..Default::default()
        };
        for (byte, padding) in [(b'x', 0), (b'x', PreNulExcerpt::LIMIT), (0, 0)] {
            let mut bytes = vec![byte; 65537];
            bytes[..padding].fill(b' ');
            let (mut reader, startup) =
                StartupStdoutReader::new(bytes.as_slice(), Some(&StdoutStartMarker::new()));
            reader.read_to_end(&mut Vec::new()).await.unwrap_err();
            assert_eq!(startup.failure(false), Some(StartupBannerError::Overflow));
            let diagnose = |target: &ProvisioningTarget| {
                backend
                    .probe_ssh_failure(
                        target,
                        Some(std::process::ExitStatus::from_raw(255 << 8)),
                        &stderr,
                        &startup,
                        PreNulExcerpt::default(),
                        false,
                    )
                    .unwrap()
            };
            let error = diagnose(&ProvisioningTarget::ssh("fixture.example"));
            let app = error.rendered_for_app();
            assert!(
                app.contains("exit status 255") && app.contains("diagnostic"),
                "{app}"
            );
            assert_eq!(app.contains("shell startup"), byte != 0, "{app}");
            assert_eq!(app.contains("(truncated)"), byte != 0, "{app}");
            assert!(!error.to_string().contains("xxxx"));

            // An environment's failure can reach an agent. Even printable
            // output must leave its original SSH diagnosis alone.
            for route in [
                nested_route(),
                RemoteRoute::Ssh {
                    destination: "sandbox.example".into(),
                    access: crate::ssh::SshAccessKind::Tensorlake,
                },
            ] {
                let failure = diagnose(&ProvisioningTarget::remote(route));
                let report = failure.rendered_for_app();
                assert!(!failure.is_startup_failure());
                assert!(
                    report.contains("could not connect or log in")
                        && !report.contains("shell startup")
                        && !report.contains("xxxx"),
                    "{report}"
                );
            }
        }
    }

    /// Without a separator, an unterminated stderr greeting would swallow
    /// the probe's first record and rule out a legitimate absence.
    #[farhelm_testtrace::test]
    async fn a_probe_record_starts_on_its_own_stderr_line() {
        let root = control_root();
        let mut backend = SystemBackend::new(root.path().to_owned());
        backend.launcher = Arc::new(LoginShell("printf welcome; printf diagnostic >&2"));
        let target = ProbeTarget {
            transport: ProvisioningTarget::ssh("fixture.example"),
            probe_farhelm: root.path().join("missing"),
            probe_state_dir: None,
        };
        assert!(!target.probe_farhelm.exists());
        assert!(matches!(
            backend.probe(&target).await.unwrap(),
            ProbeObservation::Absent
        ));
    }

    /// An early exit before the upload wrapper leaves no record. Keep its
    /// actual status and diagnostic. Even in the app a startup greeting
    /// occupies one quoted line. Neither stream may reach a warning about
    /// credential delivery, and agents must never receive the excerpt.
    #[farhelm_testtrace::test]
    async fn startup_output_is_private_on_upload_and_environment_failures() {
        let root = control_root();
        let source = root.path().join("payload");
        let destination = root.path().join("uploaded");
        std::fs::write(&source, b"x\0y").unwrap();
        let mut backend = SystemBackend::new(root.path().to_owned());
        let target = ProvisioningTarget::ssh("fixture.example");
        let route = target.route().unwrap();
        backend.launcher = Arc::new(LoginShell("printf '42\\nhello'"));
        backend
            .remote_put(route, None, &source, &destination, None)
            .await
            .unwrap();
        assert_eq!(std::fs::read(&destination).unwrap(), b"x\0y");

        backend.launcher = Arc::new(LoginShell(
            "printf 'private\\033[2J\\nhello'; echo diagnostic >&2; exit 3",
        ));
        let error = backend
            .remote_put(route, None, &source, &destination, None)
            .await
            .unwrap_err();
        let app = error.rendered_for_app();
        assert!(app.contains("(exit status 3); host stdout: "), "{app}");
        assert!(app.contains("; host stderr: diagnostic"), "{app}");
        assert!(
            app.contains(r#"host stdout: "private\u{1b}[2J\nhello""#) && !app.contains('\x1b'),
            "{app}"
        );
        assert!(!error.to_string().contains("private"));
        assert!(
            error
                .to_string()
                .contains("(exit status 3) — host stderr: diagnostic")
        );
        assert_eq!(error.redacted_reason("fixed warning"), "fixed warning");
        for environment in [
            nested_route(),
            RemoteRoute::Ssh {
                destination: "sandbox.example".into(),
                access: crate::ssh::SshAccessKind::Tensorlake,
            },
        ] {
            let mut excerpt = PreNulExcerpt::default();
            excerpt.append(b"private");
            let error = BackendFailure::startup(
                &environment,
                StartupBannerError::Ended,
                excerpt,
                "exit status 3",
                "diagnostic".into(),
            );
            assert_eq!(error.rendered_for_app(), error.to_string());
            assert!(!error.rendered_for_app().contains("private"));
            assert!(
                error
                    .to_string()
                    .contains(&StartupBannerError::Ended.to_string())
            );
        }
    }

    /// A prefix one byte over the budget fails at all three readers. A
    /// transfer must fail even though the stall clock hasn't started yet.
    /// The client stays alive until stopped, so its signal is Farhelm's own
    /// and must never appear as evidence of a crash on the host.
    #[farhelm_testtrace::test]
    async fn an_oversized_banner_fails_shell_upload_and_probe() {
        let root = control_root();
        let source = root.path().join("payload");
        std::fs::write(&source, b"payload").unwrap();
        // Use an unshared client so stopping it also reaps the sleeper.
        let mut backend = SystemBackend::one_shot(root.path().to_owned());
        backend.launcher = Arc::new(LoginShell(
            "echo diagnostic >&2; printf 'welcome%65530s' ''; exec sleep 60",
        ));
        let target = ProbeTarget {
            transport: ProvisioningTarget::ssh("fixture.example"),
            probe_farhelm: root.path().join("unused"),
            probe_state_dir: None,
        };
        for error in [
            backend
                .require_shell(&target.transport, "true", "fixture")
                .await
                .unwrap_err(),
            backend
                .remote_put(
                    target.transport.route().unwrap(),
                    None,
                    &source,
                    &root.path().join("upload"),
                    None,
                )
                .await
                .unwrap_err(),
            backend.probe(&target).await.unwrap_err(),
        ] {
            let message = error.rendered_for_app();
            assert!(
                message.contains(&StartupBannerError::Overflow.to_string()),
                "{message}"
            );
            assert!(
                message.contains("welcome") && message.contains("(truncated)"),
                "{message}"
            );
            assert!(!error.to_string().contains("welcome"));
            assert!(
                message.contains("Farhelm stopped the command") && message.contains("diagnostic"),
                "{message}"
            );
            assert!(
                !message.contains("signal") && !message.contains("SIGKILL"),
                "{message}"
            );
        }
    }

    /// Model a full master followed by either a failed fallback login or a
    /// remote Podman failure. The real backend still owns route lowering,
    /// upload/probe pipes, exit classification and bounded stderr capture.
    struct MuxRefusalLauncher(i32);

    impl CommandLauncher for MuxRefusalLauncher {
        fn spawn(
            &self,
            command: &mut tokio::process::Command,
        ) -> std::io::Result<tokio::process::Child> {
            let args: Vec<_> = command
                .as_std()
                .get_args()
                .map(|arg| arg.to_string_lossy())
                .collect();
            assert!(args.iter().any(|arg| arg == "LogLevel=ERROR"));
            assert!(
                args.iter().any(|arg| arg == "ControlMaster=auto")
                    || args.iter().any(|arg| arg == "ControlMaster=no")
            );
            let script = format!(
                "printf '%s\\n' 'mux_client_request_session: session request failed: Session open refused by peer' 'actual remote command failure' >&2; exit {}",
                self.0,
            );
            let mut remote = tokio::process::Command::new("sh");
            let script = if self.0 == 255 {
                // A greeting on the failed login can't supersede the session limit.
                format!("printf welcome; {script}")
            } else {
                super::super::ssh_stand_in::replacement_script(command, &script)
            };
            remote.args(["-c", &script]);
            super::super::ssh_stand_in::spawn_remote(command, remote)
        }
    }

    /// A container whose place is an SSH host with an alias.
    fn nested_route() -> crate::access::RemoteRoute {
        crate::access::RemoteRoute::PodmanExec {
            via: crate::access::BaseRoute::Ssh {
                destination: "place.example".into(),
                access: crate::ssh::SshAccessKind::UserConfig,
                name: crate::access::PlaceName::new("Place box"),
            },
            podman: "/usr/bin/podman".into(),
            container: "a".repeat(64),
            user: crate::access::ContainerUser {
                name: "developer".into(),
                home: "/home/developer".into(),
                uid: 1000,
            },
        }
    }

    /// A full session limit usually stops the cleanup of an upload as well as
    /// the upload, and the message must still name the limit (R-3WMEJ).
    ///
    /// Why: credential and settings uploads show only a reason that is marked
    /// as Farhelm's own (`safe_refusal`). Rebuilding the failure to add the
    /// cleanup note once dropped that mark, and the user saw a generic upload
    /// error.
    /// Specified: with both refused, `redacted_reason` and `rendered` name the
    /// place, the limit and the failed cleanup, and only `rendered` has what
    /// the host printed.
    #[farhelm_testtrace::test]
    async fn a_refused_upload_whose_cleanup_fails_too_names_the_session_limit() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("payload");
        tokio::fs::write(&source, b"payload").await.unwrap();
        let mut backend = SystemBackend::new(root.path().to_path_buf());
        backend.launcher = Arc::new(MuxRefusalLauncher(255));
        let route = nested_route();
        let target = ProvisioningTarget::remote(route.clone());
        let temporary = Path::new("/home/developer/.payload.tmp");
        let primary = backend
            .remote_put(&route, None, &source, temporary, None)
            .await
            .unwrap_err();
        let cleanup = backend
            .remove_owned_file(&target, temporary)
            .await
            .unwrap_err();
        assert!(
            cleanup.safe_refusal.is_some(),
            "premise: the same limit stops the cleanup: {cleanup}"
        );
        let failure = backend
            .cleanup_temporary_failure(&target, temporary, primary)
            .await;
        let redacted = failure.redacted_reason("fixed credential warning");
        let rendered = failure.rendered();
        for text in [&redacted, &rendered] {
            assert!(text.contains("container host Place box"), "{text}");
            assert!(text.contains("SSH session limit"), "{text}");
            assert!(text.contains(CLEANUP_FAILED), "{text}");
        }
        assert!(!redacted.contains("actual remote command failure"));
        assert!(rendered.contains("actual remote command failure"));
        assert!(rendered.contains("SSH exit status 255"), "{rendered}");
    }

    /// Launch setup can fail before any supervisor hello, through a normal
    /// command, payload upload, or discovery. All three must name the place, by
    /// its alias alone (R-SD8RV), and its session limit only when the refused
    /// mux channel ends in SSH exit 255, and the diagnosis must preserve that
    /// status on non-secret commands. A successful fallback followed by exit
    /// 125 retains its actual failure. A greeting before a refused login
    /// must not mask the limit either.
    #[farhelm_testtrace::test]
    async fn nested_setup_paths_preserve_mux_refusal_without_masking_remote_failure() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("payload");
        tokio::fs::write(&source, b"payload").await.unwrap();
        let route = nested_route();
        for code in [255, 125] {
            let mut backend = SystemBackend::new(root.path().to_path_buf());
            backend.launcher = Arc::new(MuxRefusalLauncher(code));
            let target = ProvisioningTarget::remote(route.clone());
            let shell = backend
                .require_shell(&target, "true", "fixture command")
                .await
                .unwrap_err();
            let upload = backend
                .remote_put(&route, None, &source, &root.path().join("uploaded"), None)
                .await
                .unwrap_err();
            let probe = backend
                .probe(&ProbeTarget {
                    transport: target,
                    probe_farhelm: "farhelm".into(),
                    probe_state_dir: None,
                })
                .await
                .unwrap_err();
            for error in [shell, upload, probe] {
                let message = error.rendered();
                assert_eq!(
                    message.contains("SSH session limit"),
                    code == 255,
                    "{message}"
                );
                if code == 255 {
                    assert!(message.contains("container host Place box"), "{message}");
                    assert!(!message.contains("place.example"), "{message}");
                    assert!(message.contains("SSH exit status 255"), "{message}");
                } else {
                    assert!(
                        message.contains("actual remote command failure"),
                        "{message}"
                    );
                }
            }
            // Home and settings reads keep stderr. The upload boundary below
            // permits only the locally classified place diagnosis.
            let sensitive_target = ProvisioningTarget::remote(route.clone());
            let home = backend.host_home(&sensitive_target).await.unwrap_err();
            let settings = backend
                .read_small_file(&sensitive_target, Path::new("/home/developer/settings"))
                .await
                .unwrap_err();
            for error in [home, settings] {
                let message = error.rendered();
                assert_eq!(
                    message.contains("SSH session limit"),
                    code == 255,
                    "{message}"
                );
                assert!(
                    message.contains("actual remote command failure"),
                    "{message}"
                );
                assert!(
                    message.contains(&format!("exit status {code}")),
                    "{message}"
                );
                let warning = error.redacted_reason("fixed credential warning");
                assert_eq!(
                    warning.contains("SSH session limit"),
                    code == 255,
                    "{warning}"
                );
                assert!(!warning.contains("actual remote command failure"));
                assert!(!warning.contains("exit status"));
                if code != 255 {
                    assert_eq!(warning, "fixed credential warning");
                }
            }
        }
    }

    /// Let the upload fail with status 7 while a detached holder keeps its
    /// pipes open without reading. The uploader waits briefly for the holder
    /// to publish its PID, which proves the holder inherited those pipes
    /// before the test relies on the upload failure.
    ///
    /// NOTE: This is a defensive shape, not one measured from OpenSSH. A live
    /// shared-connection client exits only once the session's output has
    /// closed (see `super::super::ssh_stand_in`), so over real ssh the exit
    /// and the held pipes do not coexist like this.
    #[cfg(target_os = "linux")]
    struct HeldUploadLauncher {
        holder_pid: PathBuf,
    }

    #[cfg(target_os = "linux")]
    impl CommandLauncher for HeldUploadLauncher {
        fn spawn(
            &self,
            command: &mut tokio::process::Command,
        ) -> std::io::Result<tokio::process::Child> {
            assert_eq!(command.as_std().get_program(), "ssh");
            // A non-interactive shell gives a background job /dev/null as stdin
            // unless it is redirected, and dash does not count `<&0` as one, so
            // the upload's stdin reaches the holder through fd 3.
            let script = format!(
                "exec 3<&0; setsid sh -c 'echo $$ > \"$1.tmp\" && mv \"$1.tmp\" \"$1\" && exec sleep 60' holder {pid} <&3 & \
                 n=0; while [ ! -s {pid} ] && [ \"$n\" -lt 100 ]; do n=$((n + 1)); sleep .02; done; \
                 [ -s {pid} ] || exit 1; exit 7",
                pid = shell_words::quote(self.holder_pid.to_str().unwrap())
            );
            let mut child = tokio::process::Command::new("sh");
            child
                .args(["-c", &script])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .kill_on_drop(true);
            isolate_process_group(&mut child);
            child.spawn()
        }
    }

    /// Why: when an upload's process exits unsuccessfully while another
    /// process still holds its pipes, the feeder stays blocked writing input
    /// nobody reads. Joining it unconditionally would hang the upload, and so
    /// the whole install or update, instead of failing it. (The stall over
    /// the shared-connection stand-in, which follows measured OpenSSH, is
    /// `a_stalled_transfer_fails_while_a_shared_session_holds_stderr`.)
    ///
    /// Spec: with a payload larger than a pipe buffer, an upload that exits with
    /// status 7 while a holder keeps its pipes open returns an error within the
    /// reader grace plus a margin, rather than waiting on the feeder.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn a_failed_upload_does_not_wait_on_a_blocked_feeder() {
        let root = tempfile::tempdir().unwrap();
        let holder_pid = root.path().join("holder.pid");
        let source = root.path().join("payload");
        // Well past any pipe buffer, so the feeder blocks once the holder stops
        // nothing from reading.
        tokio::fs::write(&source, vec![b'x'; 4 * 1024 * 1024])
            .await
            .unwrap();
        let backend = SystemBackend {
            control_dir: root.path().to_path_buf(),
            linger: LingerBehavior::Simulated(Ok(())),
            launcher: Arc::new(HeldUploadLauncher {
                holder_pid: holder_pid.clone(),
            }),
            runtime_units: false,
            one_shot: false,
            helm_store: None,
            fail_before_rename: false,
        };
        let result = tokio::time::timeout(
            CAPTURE_PIPE_GRACE + Duration::from_secs(10),
            backend.remote_put(
                &crate::access::RemoteRoute::Ssh {
                    destination: "held.example".into(),
                    access: crate::ssh::SshAccessKind::UserConfig,
                },
                None,
                &source,
                &root.path().join("upload"),
                None,
            ),
        )
        .await;
        // End the holder whatever happened; its pid file is complete once present.
        let pid = std::fs::read_to_string(&holder_pid)
            .ok()
            .and_then(|text| text.trim().parse::<i32>().ok())
            .filter(|pid| *pid > 1);
        if let Some(pid) = pid {
            // SAFETY: the holder is this test's own fixture process.
            unsafe {
                libc::kill(pid, libc::SIGKILL);
            }
        }
        assert!(pid.is_some(), "the fixture never started its pipe holder");
        let failure = result
            .expect("a failed upload must not wait on a feeder blocked by held pipes")
            .expect_err("an upload that exits with status 7 fails");
        assert!(
            failure
                .context
                .contains("still open after the command exited; exit status: 7"),
            "the holder must keep the pipes open after the upload exits: {failure:?}"
        );
    }

    /// The helper's connection progress cannot authorize provisioning or
    /// supply a resolved executable path. Those facts still come only from
    /// the wrapper's own records, even when both kinds share stderr.
    /// Neither kind may be quoted as a diagnostic from the host.
    #[farhelm_testtrace::test]
    async fn connected_marker_does_not_replace_probe_wrapper_records() {
        let connected = format!("{}\n", farhelm_proto::io::SUPERVISOR_CONNECTED_MARKER);
        let (signal, mut failures) = tokio::sync::mpsc::unbounded_channel();
        let helper_only = drain_probe_stderr(connected.as_bytes(), signal).await;
        assert!(!helper_only.command_started);
        assert!(helper_only.resolved_farhelm.is_none());
        assert!(helper_only.prefix.is_empty());
        assert!(failures.try_recv().is_err());

        let wrapped =
            format!("{REMOTE_PROBE_MARKER}\n{REMOTE_RESOLVED_PREFIX}/fixture/farhelm\n{connected}");
        let (signal, mut failures) = tokio::sync::mpsc::unbounded_channel();
        let with_wrapper = drain_probe_stderr(wrapped.as_bytes(), signal).await;
        assert!(with_wrapper.command_started);
        assert_eq!(
            with_wrapper.resolved_farhelm.as_deref(),
            Some(b"/fixture/farhelm".as_slice())
        );
        assert!(with_wrapper.prefix.is_empty());
        assert!(failures.try_recv().is_err());
    }

    /// Reap an isolated child before pausing time, so OS scheduling cannot
    /// consume the virtual deadline meant only for its diagnostic reader.
    async fn reaped_probe() -> tokio::process::Child {
        let mut command = tokio::process::Command::new("true");
        command.kill_on_drop(true);
        isolate_process_group(&mut command);
        let mut child = command.spawn().expect("spawn isolated probe fixture");
        assert!(child.wait().await.expect("reap probe fixture").success());
        child
    }

    /// An open diagnostic stream must not retain planning capacity after
    /// the probe child is gone. EOF on the peer proves the reader was
    /// cancelled, rather than detached to keep waiting after the timeout.
    #[farhelm_testtrace::test]
    async fn stop_probe_bounds_and_cancels_an_open_stderr_reader() {
        let mut child = reaped_probe().await;
        let (mut producer, consumer) = tokio::io::duplex(64);
        let (signal, _failures) = tokio::sync::mpsc::unbounded_channel();
        let stderr_task = ProbeStderrReader::spawn(consumer, signal, None);
        assert!(
            !stderr_task.task.is_finished(),
            "the producer still holds stderr open"
        );
        tokio::time::pause();
        let started = tokio::time::Instant::now();
        let drained =
            tokio::time::timeout(Duration::from_secs(3), stop_probe(&mut child, stderr_task))
                .await
                .expect("an open stderr pipe must not keep the probe alive");
        // Timer ticks can round up: require the two-second wait without
        // reaching the three-second failure guard, rather than exact precision.
        assert_eq!(started.elapsed().as_secs(), 2);
        assert!(drained.prefix.is_empty());
        assert!(child.try_wait().unwrap().is_some());
        let mut byte = [0];
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(1), producer.read(&mut byte))
                .await
                .expect("the cancelled reader must release its pipe")
                .expect("read peer EOF"),
            0
        );
    }

    /// Normal cleanup still returns completed diagnostics; adding a bound
    /// must not turn an ordinary probe failure into an empty explanation.
    #[farhelm_testtrace::test]
    async fn stop_probe_retains_completed_stderr() {
        let mut child = reaped_probe().await;
        let (mut producer, consumer) = tokio::io::duplex(64);
        producer.write_all(b"retained diagnostic").await.unwrap();
        producer.shutdown().await.unwrap();
        let (signal, _failures) = tokio::sync::mpsc::unbounded_channel();
        let stderr_task = ProbeStderrReader::spawn(consumer, signal, None);
        let drained = stop_probe(&mut child, stderr_task).await;
        assert_eq!(drained.prefix, b"retained diagnostic");
    }

    /// Why: a shared ssh connection's master holds the probe session's stderr
    /// open after the probe's own ssh process is killed, until the remote
    /// command ends, so the bounded wait for EOF expires whenever the remote
    /// side takes longer than the bound. Discarding what was read by then
    /// made such a probe report "answered without reporting its resolved
    /// binary", refusing remote uninstall (#3005).
    ///
    /// Spec: when stderr stays open past the bound, `stop_probe` still returns
    /// the wrapper records and the diagnostic prefix that arrived before it.
    #[farhelm_testtrace::test]
    async fn stop_probe_keeps_records_read_before_its_bound_expires() {
        let mut child = reaped_probe().await;
        let (mut producer, consumer) = tokio::io::duplex(1024);
        let records = format!(
            "diagnostic\n{REMOTE_PROBE_MARKER}\n{REMOTE_RESOLVED_PREFIX}/fixture/farhelm\n"
        );
        producer.write_all(records.as_bytes()).await.unwrap();
        let (signal, _failures) = tokio::sync::mpsc::unbounded_channel();
        let stderr_task = ProbeStderrReader::spawn(consumer, signal, None);
        // Premise: the reader has consumed both records while the producer,
        // standing in for the master, still holds stderr open.
        tokio::time::timeout(Duration::from_secs(10), async {
            while stderr_task
                .progress
                .lock()
                .unwrap()
                .resolved_farhelm
                .is_none()
            {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the reader recognizes the records written before the stop");
        assert!(!stderr_task.task.is_finished(), "stderr is still open");
        tokio::time::pause();
        let drained = stop_probe(&mut child, stderr_task).await;
        assert!(drained.command_started);
        assert_eq!(
            drained.resolved_farhelm.as_deref(),
            Some(b"/fixture/farhelm".as_slice())
        );
        assert_eq!(drained.prefix, b"diagnostic\n");
        drop(producer);
    }
}
