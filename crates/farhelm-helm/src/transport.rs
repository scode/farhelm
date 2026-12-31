//! Host transports connect actors to local sockets and routed child processes.

use crate::access::{HostAccess, ProcessCommand, RemoteRoute};
use crate::diagnostic::CommandFailure;
use crate::ssh::startup_banner::{
    EXCERPT_LIMIT, PreNulExcerpt, StartupBannerError, StartupState, StartupStdoutReader,
};
use crate::store::{HelmStore, HostId, HostRow};
use anyhow::Context as _;
use std::{
    collections::VecDeque,
    future::Future,
    path::PathBuf,
    pin::Pin,
    process::{ExitStatus, Stdio},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::{Notify, watch};
use tracing::warn;

/// One opened connection's reader/writer pair, type-erased.
///
/// Boxed `dyn` rather than generics because the manager holds a
/// heterogeneous set of actors behind one trait object: the local row
/// speaks over a unix socket, ssh rows over an exec channel, and a test
/// peer over an in-memory duplex. `SupervisorClient` is already
/// transport-blind by construction (`crates/farhelm-helm/src/client/CONTRACT.md`), so
/// erasing the type here costs nothing it was relying on.
pub type TransportPair = (
    Box<dyn AsyncRead + Send + Unpin>,
    Box<dyn AsyncWrite + Send + Unpin>,
);

/// An opened byte stream and its optional child-process ownership.
///
/// The client consumes `io` without knowing its transport. The actor keeps
/// `ssh` until connection failure has settled, so dropping the client's reader
/// does not kill the child before its natural exit status can be observed.
pub struct TransportConnection {
    pub io: TransportPair,
    pub ssh: Option<SshDiagnostics>,
    /// Whether this stream's proxy was started with the input deadline
    /// (R-D7275). Its writer then owes the heartbeat that keeps an idle
    /// connection alive.
    pub(crate) watchdog_enabled: bool,
    /// The peer and policy that opened this exact Tailscale byte stream.
    pub(crate) tailscale_peer: Option<Box<crate::ssh::tailscale::TailscaleSshAccess>>,
}

impl TransportConnection {
    /// Local sockets and scripted peers have no SSH evidence or child to retain.
    pub fn plain(io: TransportPair) -> Self {
        Self {
            io,
            ssh: None,
            watchdog_enabled: false,
            tailscale_peer: None,
        }
    }
}

/// How an actor opens a FRESH connection to its host.
///
/// One method, called once per connection attempt, returning a brand-new
/// pair every time — there is no reuse and no pooling, because a reconnect
/// after a loss must not be able to hand back the corpse of the connection
/// that just died.
///
/// A trait rather than a concrete enum so tests inject scripted supervisor
/// peers over `tokio::io::duplex` without a real process, a real socket,
/// or a real ssh anywhere in the loop — which is what makes the full
/// state machine (backoff timing, skew, identity, duplicates) testable
/// under a paused clock at all.
///
/// The returned future is boxed by hand rather than declared with `async
/// fn`: an `async fn` in a trait is not dyn-compatible, and dyn dispatch
/// is the entire point here.
pub trait HostTransport: Send + Sync + 'static {
    /// Prepare the shared connection before the noninteractive dial. Only real, ordinary SSH hosts need this step.
    /// The actor keeps the retry decision and publishes the sign-in stage only while this attempt still owns the row.
    fn sign_in<'a>(
        &'a self,
        _host: &'a HostRow,
        _deadline: Duration,
        _startup: bool,
        _on_question: &'a mut (dyn FnMut(bool) + Send),
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>> {
        Box::pin(std::future::ready(Ok(())))
    }

    /// A batch failure can explain why an interactive prompt was unavailable. This is independent of the reason
    /// the noninteractive command failed.
    fn sign_in_unavailable(&self, _host: &HostRow) -> Option<String> {
        None
    }

    /// Open a connection for `host`. The row is passed whole (not just its
    /// destination) because an ssh row's `remote_farhelm` and
    /// `remote_state_dir` are part of how it is reached, and a test
    /// transport keys off `id`.
    fn connect<'a>(
        &'a self,
        host: &'a HostRow,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>>;

    /// Open a connection whose proxy has no input deadline, for a host whose
    /// helper refused [`HostTransport::connect`]'s. Its only use is learning
    /// the host's version from the hello (R-6E396). The caller must not keep
    /// the connection, since nothing would end its proxy after this helm
    /// vanished.
    ///
    /// The default dials as usual, which is right for a transport that
    /// starts no proxy.
    fn connect_without_deadline<'a>(
        &'a self,
        host: &'a HostRow,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>> {
        self.connect(host)
    }

    /// Close the shared ssh connections owned by `host`
    /// (both masters, see [`crate::ssh::SharedConnection`]), best effort and
    /// bounded. Called when a Tensorlake sandbox is found suspended and
    /// before one is deleted: a master outlives its sandbox's suspension,
    /// and a new session on it hangs rather than failing. A container borrows
    /// its place's master, which this operation must leave open.
    ///
    /// Park or retire an old Tailscale route first. Releasing it can remove
    /// its private socket directory once the directory is empty.
    ///
    /// The default does nothing, which is right for every transport that
    /// keeps no shared connections (the scripted test peers).
    fn release_shared_connections<'a>(
        &'a self,
        host: &'a HostRow,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        let _ = host;
        Box::pin(std::future::ready(()))
    }
}

/// The production transport opens the local socket or runs a route's stdio
/// helper, with the same child ownership for SSH and Podman exec.
///
/// The exact two paths `connect_supervisor` in `lib.rs` has taken since
/// M1, generalized from "whatever argv said" to "whatever this row says".
/// The shared route lowering owns execution layers and authentication. This
/// transport owns the byte stream and the child's diagnostic lifetime.
pub struct SystemTransport {
    /// The helm's own state directory: where the local supervisor's socket
    /// lives, and where ssh ControlMaster sockets are kept.
    state_dir: std::path::PathBuf,
    /// Injecting the executable keeps process-ordering tests independent of
    /// the running test process's PATH and the operator's SSH configuration.
    ssh_program: PathBuf,
    sign_in: Option<Arc<crate::ssh_sign_in::SignIn>>,
    /// Production refreshes registry routes per attempt. Row-injected fixtures
    /// can omit the store while using the same command and lifetime machinery.
    store: Option<HelmStore>,
    places: Arc<crate::environment::podman_probe::PodmanPlaces>,
}

impl SystemTransport {
    /// `state_dir` must be the helm's OWN state directory, already
    /// established at `0700` by its caller — it is both where the local
    /// supervisor's socket is looked for and where ssh ControlMaster
    /// sockets are written, and neither is a location this type is free to
    /// choose for itself.
    pub fn new(state_dir: impl Into<std::path::PathBuf>) -> SystemTransport {
        let state_dir = state_dir.into();
        SystemTransport {
            places: crate::environment::podman_probe::PodmanPlaces::new(&state_dir),
            state_dir,
            ssh_program: PathBuf::from("ssh"),
            sign_in: None,
            store: None,
        }
    }

    /// Bind production dialing to the live registry. Container routes will
    /// resolve their editable place host through this same lookup.
    pub(crate) fn with_store(
        state_dir: impl Into<PathBuf>,
        store: HelmStore,
        places: Arc<crate::environment::podman_probe::PodmanPlaces>,
        sign_in: Option<Arc<crate::ssh_sign_in::SignIn>>,
    ) -> Self {
        Self {
            store: Some(store),
            places,
            sign_in,
            ..Self::new(state_dir)
        }
    }

    /// Keep the real SSH transport and its argument construction in actor
    /// tests while replacing only the process being launched. This seam is
    /// instance-local; it never changes PATH or the test process environment.
    #[cfg(test)]
    pub(crate) fn with_ssh_program(
        state_dir: impl Into<PathBuf>,
        ssh_program: impl Into<PathBuf>,
    ) -> Self {
        Self {
            ssh_program: ssh_program.into(),
            ..Self::new(state_dir)
        }
    }

    /// A standalone dial uses the actor's exact row, which is also the row
    /// whose identity the handshake can update. Containers need the current
    /// registry to resolve their place and the place's Podman probe.
    async fn access(&self, host: &HostRow) -> anyhow::Result<HostAccess> {
        use crate::store::HostKind;
        // Exhaustive over host kinds (AGENTS.md, "Code rules"): a new kind must decide whether its dial needs the
        // registry, rather than inherit the row-only path from a wildcard.
        match host.kind {
            HostKind::Podman => match &self.store {
                Some(store) => {
                    crate::access::resolve_host_access(store, host.id, &self.places).await
                }
                // Fixtures without a registry; `host_access` refuses a container row.
                None => crate::access::host_access(host),
            },
            HostKind::Local | HostKind::Ssh | HostKind::Tensorlake => {
                crate::access::host_access(host)
            }
        }
    }

    /// Open the local socket, or start the remote proxy with or without the input deadline. `with_deadline` changes
    /// nothing for the local supervisor, which has no proxy.
    async fn open(
        &self,
        host: &HostRow,
        with_deadline: bool,
    ) -> anyhow::Result<TransportConnection> {
        let access = self.access(host).await?;
        match &access {
            HostAccess::Local => {
                let stream = farhelm_common::supervisor_socket::connect(&self.state_dir)
                    .await
                    .map_err(classify_local_dial)?;
                let (r, w) = tokio::io::split(stream);
                Ok(TransportConnection::plain((
                    Box::new(r) as Box<dyn AsyncRead + Send + Unpin>,
                    Box::new(w) as Box<dyn AsyncWrite + Send + Unpin>,
                )))
            }
            HostAccess::Remote(route) => {
                let farhelm = host.remote_farhelm.as_deref().unwrap_or("farhelm");
                let state_dir = host.remote_state_dir.as_deref();
                let (argv, watchdog_enabled) = if with_deadline {
                    access.stdio_argv(farhelm, state_dir)
                } else {
                    (
                        crate::access::stdio_argv_without_deadline(farhelm, state_dir),
                        false,
                    )
                };
                // Keep the access used to open the bytes alongside the resulting connection.
                // Looking it up later could describe a different peer still using this name.
                let prepared = match route {
                    crate::access::RemoteRoute::Ssh {
                        destination,
                        access: crate::ssh::SshAccessKind::Tailscale,
                    } => Some(
                        crate::ssh::SshAccess::prepare(
                            crate::ssh::SshAccessKind::Tailscale,
                            &self.state_dir,
                            destination,
                        )
                        .await?,
                    ),
                    _ => None,
                };
                let mut lowered = route
                    .command_with_access(
                        &self.state_dir,
                        crate::access::ConnectionPolicy::Shared(
                            crate::ssh::SharedConnection::Supervisor,
                        ),
                        crate::access::RemoteCommand::Argv(&argv),
                        prepared.as_ref(),
                    )
                    .await?;
                let process_route = ProcessRoute::for_route(route);
                if process_route.runs_ssh() {
                    lowered.program = self.ssh_program.clone();
                }
                let mut cmd = lowered.command();
                // stderr is PIPED and relayed as tracing events, not
                // inherited. Inheriting is what the M1 single-host path
                // does, and it was defensible there: one connection the
                // user started by hand, whose ssh diagnostics belong on
                // the terminal they are watching. Here the far end is a
                // registered host running a command the helm chose but
                // the REMOTE side controls the output of — and anything
                // written to an inherited stderr reaches the operator's
                // terminal as raw bytes, unbounded, with escape
                // sequences intact. A remote that repaints the screen,
                // hides the cursor, or simply never stops writing would
                // be doing it to the helm's own console. Relaying
                // instead keeps ssh's genuinely actionable diagnostics
                // (auth failure, unresolvable host) while making them
                // bounded, escaped, and attributable to a host.
                let child = cmd
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .kill_on_drop(true)
                    .spawn()
                    .map_err(|error| {
                        process_route.launch_failure(
                            dial_command(&lowered, false, None, &[]),
                            &error,
                            format!("spawning the supervisor connection process: {error}"),
                        )
                    })?;
                let mut connection = process_connection(
                    child,
                    host.id,
                    route.destination().to_string(),
                    process_route,
                    Some(lowered),
                    watchdog_enabled,
                );
                if let Some(crate::ssh::SshAccess::Tailscale(peer)) = prepared {
                    connection.tailscale_peer = Some(Box::new(peer));
                }
                Ok(connection)
            }
        }
    }

    /// Ask an already selected local master to exit without leaving a child behind if it stalls.
    async fn exit_master(&self, host: HostId, args: Vec<String>) {
        let output = tokio::process::Command::new(&self.ssh_program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .output();
        match tokio::time::timeout(RELEASE_TIMEOUT, output).await {
            Ok(Ok(output)) => tracing::debug!(
                host,
                status = %output.status,
                stderr = %String::from_utf8_lossy(&output.stderr).trim(),
                "asked a shared ssh connection to exit"
            ),
            Ok(Err(error)) => warn!(host, %error, "could not run ssh -O exit"),
            Err(_) => warn!(
                host,
                "ssh -O exit did not finish within {RELEASE_TIMEOUT:?}"
            ),
        }
    }

    /// Retire every generation of this destination. Looking up the daemon's
    /// current view could miss a master that used previous keys or a different proxy.
    /// The caller has already parked or retired the route before empty directories can be removed.
    async fn exit_tailscale_masters(&self, host: HostId, destination: &str) {
        let sockets = match crate::ssh::tailscale::shared_sockets(&self.state_dir, destination) {
            Ok(sockets) => sockets,
            Err(error) => {
                warn!(host, %error, "could not find shared Tailscale SSH connections");
                return;
            }
        };
        let released = tokio::time::timeout(RELEASE_TIMEOUT * 2, async {
            for socket in &sockets.paths {
                match crate::ssh::ssh_exact_control_exit_args(destination, socket) {
                    Ok(args) => self.exit_master(host, args).await,
                    Err(error) => warn!(host, %error, "could not build the ssh -O exit command"),
                }
            }
        })
        .await;
        if released.is_err() {
            warn!(host, "timed out retiring Tailscale SSH masters");
        }
        sockets.remove_empty_directories();
    }
}

/// Marker attached to a local-row dial that failed because nothing is
/// listening — the evidence `manager::HostActor` classifies
/// [`crate::manager::UnreachableCause::LocalSupervisorNotRunning`] from.
///
/// A typed payload rather than a string match on the error, for the same
/// reason `farhelm_proto::io::ClosedBeforeHello` is one: the message text
/// is a diagnostic for humans and must stay free to change, while a state
/// machine reading it would silently break on a rewording.
#[derive(Debug, thiserror::Error)]
#[error("no supervisor is running on this machine")]
pub struct LocalSupervisorNotRunning;

impl HostTransport for SystemTransport {
    fn sign_in<'a>(
        &'a self,
        host: &'a HostRow,
        deadline: Duration,
        startup: bool,
        on_question: &'a mut (dyn FnMut(bool) + Send),
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>> {
        Box::pin(async move {
            let Some(sign_in) = &self.sign_in else {
                return Ok(());
            };
            let Some(kind) = host.ssh_access().filter(|kind| kind.asks_user()) else {
                return Ok(());
            };
            let destination = host
                .destination
                .as_deref()
                .context("an SSH host has no destination")?;
            let attempt = crate::ssh_sign_in::Attempt::for_sessions(host.id, startup);
            sign_in
                .establish(
                    &self.ssh_program,
                    destination,
                    crate::ssh_sign_in::SignInAccess::Resolve(kind),
                    &attempt,
                    deadline,
                    on_question,
                )
                .await
        })
    }

    fn sign_in_unavailable(&self, host: &HostRow) -> Option<String> {
        if self.sign_in.is_some()
            && host.ssh_access() == Some(crate::ssh::SshAccessKind::UserConfig)
        {
            crate::ssh::sign_in_unavailable(
                &self.state_dir,
                crate::ssh::SharedConnection::Supervisor,
            )
        } else {
            None
        }
    }

    fn connect<'a>(
        &'a self,
        host: &'a HostRow,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>> {
        Box::pin(self.open(host, true))
    }

    fn connect_without_deadline<'a>(
        &'a self,
        host: &'a HostRow,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>> {
        Box::pin(self.open(host, false))
    }

    /// `ssh -O exit` on both of the host's masters, one after the other,
    /// each bounded by [`RELEASE_TIMEOUT`]. A host without a master (none was
    /// ever opened, or the helm never shares connections there) makes ssh
    /// exit non-zero, which is logged at debug level and otherwise ignored:
    /// the goal is that no master remains, and none does.
    fn release_shared_connections<'a>(
        &'a self,
        host: &'a HostRow,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            // Teardown names the row whose master is being retired, even if
            // a newer registry row has since been published.
            let Some(kind) = host.ssh_access() else {
                // A container borrows its place's master. Closing it would
                // disconnect the place and every sibling environment.
                return;
            };
            let Some(dest) = host.destination.as_deref() else {
                warn!(
                    host = host.id,
                    "could not close shared SSH connections without a destination"
                );
                return;
            };
            if kind == crate::ssh::SshAccessKind::Tailscale {
                self.exit_tailscale_masters(host.id, dest).await;
                return;
            }
            let access = match crate::ssh::SshAccess::prepare(kind, &self.state_dir, dest).await {
                Ok(access) => access,
                Err(error) => {
                    warn!(host = host.id, %error, "could not resolve shared SSH access");
                    return;
                }
            };
            for connection in [
                crate::ssh::SharedConnection::Supervisor,
                crate::ssh::SharedConnection::Provisioning,
            ] {
                let args = match crate::ssh::ssh_control_exit_args(
                    dest,
                    &self.state_dir,
                    connection,
                    &access,
                ) {
                    Ok(Some(args)) => args,
                    Ok(None) => continue,
                    Err(error) => {
                        warn!(host = host.id, %error, "could not build the ssh -O exit command");
                        continue;
                    }
                };
                self.exit_master(host.id, args).await;
            }
        })
    }
}

/// How long one `ssh -O exit` may take. It only talks to a local socket, so
/// anything near this bound means a wedged master; the caller goes on
/// without it rather than holding up a suspension or a removal.
const RELEASE_TIMEOUT: Duration = Duration::from_secs(5);

/// Only the supervisor dial uses this projection. Its argv contains paths to
/// keys, never key material. Setup and credential delivery have other contracts.
fn dial_command(
    command: &ProcessCommand,
    ssh_started: bool,
    status: Option<ExitStatus>,
    stdout: &[u8],
) -> CommandFailure {
    CommandFailure::new(
        "Connecting to the supervisor",
        ssh_started,
        command.program.as_os_str(),
        &command
            .args
            .iter()
            .map(std::ffi::OsString::from)
            .collect::<Vec<_>>(),
        status,
        &[],
        stdout,
    )
}

/// Keep the process alive through either an active reader or failure diagnosis.
///
/// No detached task owns or waits for the child. Dropping the last anchor
/// aborts stderr drainage and drops the kill-on-drop child, including when an
/// attempt is cancelled or a descendant keeps the stderr pipe open forever.
struct ProcessLifetime {
    child: tokio::sync::Mutex<tokio::process::Child>,
    stderr_task: tokio::task::AbortHandle,
}

impl Drop for ProcessLifetime {
    fn drop(&mut self) {
        self.stderr_task.abort();
    }
}

/// The reader keeps successful connections alive after the actor drops its
/// diagnostics owner. Failure diagnosis temporarily holds the other anchor.
struct ProcessChannel {
    stdout: Option<StartupStdoutReader<tokio::process::ChildStdout>>,
    capture: Option<Arc<Mutex<DialOutput>>>,
    _lifetime: Arc<ProcessLifetime>,
}

/// A failed handshake may give up the pipe before the wrapper finishes
/// printing its diagnostic. Keep the excerpt and the handoff together.
#[derive(Default)]
struct DialOutput {
    text: PreNulExcerpt,
    // A broken hello write may hand off a pipe midway through the marker.
    // Keep the scanner so the final drain can recognize the rest of it.
    remaining: Option<StartupStdoutReader<tokio::process::ChildStdout>>,
}

impl Drop for ProcessChannel {
    fn drop(&mut self) {
        // The hello write can fail before we read anything. Or the frame
        // decoder may reject the first four text bytes before the rest arrive.
        // Hand the pipe to the existing bounded settle, never a second reader.
        if let Some(capture) = &self.capture {
            capture.lock().expect("dial stdout").remaining = self.stdout.take();
        }
    }
}

impl AsyncRead for ProcessChannel {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        let start = buf.filled().len();
        let result = Pin::new(self.stdout.as_mut().expect("reader owns stdout")).poll_read(cx, buf);
        if let Some(capture) = &self.capture
            && buf.filled().len() > start
        {
            let more = capture
                .lock()
                .expect("dial stdout")
                .text
                .append(&buf.filled()[start..]);
            if !more {
                self.capture = None;
            }
        }
        result
    }
}

/// Natural termination evidence, without inventing a numeric status for a
/// signal or for a failed wait. `None` in a snapshot means not yet observed.
#[derive(Clone, Debug)]
pub(crate) enum SshExit {
    Status(ExitStatus),
    WaitFailed,
}

/// Raw peer bytes from one diagnostic line, never more than 512 bytes.
///
/// `truncated` means bytes beyond that prefix were drained and discarded.
/// Callers may decode lossily and add a truncation suffix, but must pass the
/// assembled failure through the manager's existing escaping boundary once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SshStderrLine {
    pub bytes: Vec<u8>,
    pub truncated: bool,
}

/// Exit codes belong to the outer process. In particular, 255 from a local
/// Podman client carries no evidence about SSH authentication.
///
/// A nested route keeps its place's display name rather than its address,
/// because it is only used to say which host failed (R-SD8RV).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum ProcessRoute {
    #[default]
    DirectSsh,
    LocalPodman,
    NestedSsh {
        place: crate::access::PlaceName,
    },
}

impl ProcessRoute {
    /// At spawn, the SSH routes are starting the local OpenSSH client.
    /// There's no working directory override and the remote command hasn't
    /// run, so NotFound here points to a missing client (R-R73TB). A local
    /// container starts Podman instead. Keep the OS error in Hosts either way.
    pub(crate) fn launch_failure(
        &self,
        evidence: CommandFailure,
        error: &std::io::Error,
        context: String,
    ) -> CommandFailure {
        let evidence = evidence.with_cause(&error.to_string());
        if self.runs_ssh() && error.kind() == std::io::ErrorKind::NotFound {
            let advice = "The ssh program was not found. Install the OpenSSH client.";
            evidence.with_cause(advice).with_message(advice.into())
        } else {
            evidence.with_message(context)
        }
    }

    /// Retain enough route context for diagnosis after the registry changes.
    pub(crate) fn for_route(route: &RemoteRoute) -> Self {
        match route {
            RemoteRoute::Ssh { .. } => Self::DirectSsh,
            RemoteRoute::PodmanExec {
                via: crate::access::BaseRoute::Local,
                ..
            } => Self::LocalPodman,
            RemoteRoute::PodmanExec {
                via: crate::access::BaseRoute::Ssh { name, .. },
                ..
            } => Self::NestedSsh {
                place: name.clone(),
            },
        }
    }

    /// Whether this route's process is, or runs through, an SSH client.
    /// Exhaustive so that a new route has to decide what a failed dial on
    /// it says about SSH, instead of silently counting as SSH (R-48XTJ).
    pub(crate) fn runs_ssh(&self) -> bool {
        match self {
            Self::DirectSsh | Self::NestedSsh { .. } => true,
            Self::LocalPodman => false,
        }
    }
}

/// Recognize the client's mux-session refusal from bounded diagnostic bytes.
/// This evidence survives subsequent noninteractive login failure.
pub(crate) fn ssh_session_refused(bytes: &[u8]) -> bool {
    String::from_utf8_lossy(bytes)
        .to_ascii_lowercase()
        .contains("session open refused by peer")
}

/// Say which place refused a session, by its display name (R-SD8RV). The
/// caller's ordinary final diagnostic step escapes it.
pub(crate) fn ssh_session_limit_detail(place: &crate::access::PlaceName) -> String {
    format!(
        "container host {} refused an SSH session channel. Its SSH session limit may have been reached",
        place.shown()
    )
}

/// Probe refusals normally discard command output because it can contain
/// manager credentials. This typed, locally written diagnosis may survive
/// that redaction without trusting arbitrary peer stderr as a public reason.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub(crate) struct SessionLimitRefusal(String);

impl SessionLimitRefusal {
    /// Only the place's name reaches the public diagnosis. Its type keeps an
    /// address from being passed instead.
    pub(crate) fn at(place: &crate::access::PlaceName) -> Self {
        Self(ssh_session_limit_detail(place))
    }
}

/// A refused mux channel matters only if SSH itself then failed. OpenSSH
/// may successfully open another login and run a command which exits 125,
/// 126 or 127; those failures must retain their actual command diagnosis.
/// Callers with a hello protocol invoke this only before hello completion.
pub(crate) fn nested_session_failure(
    route: &RemoteRoute,
    code: Option<i32>,
    stderr: &[u8],
) -> Option<SessionLimitRefusal> {
    match route {
        RemoteRoute::PodmanExec {
            via: crate::access::BaseRoute::Ssh { name, .. },
            ..
        } if code == Some(255) && ssh_session_refused(stderr) => {
            Some(SessionLimitRefusal::at(name))
        }
        RemoteRoute::Ssh { .. } | RemoteRoute::PodmanExec { .. } => None,
    }
}

/// Evidence available now; it makes no claim that process or stderr is done.
///
/// The tail contains at most two lines, oldest first, including the current
/// unterminated segment. A completed connected marker is never diagnostic
/// text. EOF and a read error are distinct, and neither implies child exit.
#[derive(Clone, Debug, Default)]
pub(crate) struct SshSnapshot {
    /// Only the diagnosis can cross into the logged failure. The excerpt
    /// stays with the attempt's private command evidence (R-H3RQE).
    pub stdout_failure: Option<StartupBannerError>,
    pub process_route: ProcessRoute,
    /// Retain the first capped mux refusal even when later fallback errors
    /// displace it from the ordinary two-line diagnostic tail.
    pub session_refusal: Option<SshStderrLine>,
    pub connected_marker_seen: bool,
    pub stderr_tail: Vec<SshStderrLine>,
    pub earlier_lines_omitted: bool,
    pub stderr_eof: bool,
    pub stderr_read_failed: bool,
    pub exit: Option<SshExit>,
}

impl SshSnapshot {
    /// Sign-in has no supervisor diagnosis to carry its tail. Apply the
    /// same display cap before escaping and flag evicted lines as well.
    pub(crate) fn diagnostic_stderr(&self) -> (Vec<u8>, bool) {
        let mut bytes = Vec::new();
        let mut truncated = self.earlier_lines_omitted;
        for (index, line) in self.stderr_tail.iter().enumerate() {
            if index > 0 {
                bytes.push(b'\n');
            }
            bytes.extend(line.bytes.iter().take(128));
            truncated |= line.truncated || line.bytes.len() > 128;
        }
        (bytes, truncated)
    }
}

/// Read-only observations can outlive the attempt without keeping SSH alive.
///
/// This is deliberately separate from `SshDiagnostics`: the manager may retain
/// evidence of an earlier marker for capability detection, but that historical
/// memory must not become a hidden owner of an obsolete child or drainer.
#[derive(Clone)]
pub struct SshObservation(Arc<SshObserved>);

/// Synchronous state locks cover only bounded copies and parsing. Notification
/// waits never hold that lock; the drainer owns no process lifetime through it.
struct SshObserved {
    state: Mutex<SshState>,
    connected: watch::Sender<bool>,
    finished: Notify,
}

/// Two complete diagnostic lines plus one capped pending segment are enough
/// to expose the newest two without evicting a diagnostic for a marker line.
#[derive(Default)]
struct SshState {
    process_route: ProcessRoute,
    session_refusal: Option<SshStderrLine>,
    complete: VecDeque<SshStderrLine>,
    earlier_lines_omitted: bool,
    pending: Vec<u8>,
    pending_truncated: bool,
    connected_marker_seen: bool,
    stderr_eof: bool,
    stderr_read_failed: bool,
    exit: Option<SshExit>,
}

impl SshObservation {
    /// Observations hold no child, pipes, task handles, or cancellation anchor.
    pub(crate) fn new() -> Self {
        Self(Arc::new(SshObserved {
            state: Mutex::new(SshState::default()),
            connected: watch::channel(false).0,
            finished: Notify::new(),
        }))
    }

    /// Take a bounded synchronous view, without waiting for or polling a child.
    pub(crate) fn snapshot(&self) -> SshSnapshot {
        let state = self.0.state.lock().expect("ssh observation mutex");
        let mut tail: Vec<_> = state.complete.iter().cloned().collect();
        if !state.pending.is_empty() || state.pending_truncated {
            tail.push(SshStderrLine {
                bytes: state.pending.clone(),
                truncated: state.pending_truncated,
            });
        }
        let earlier_lines_omitted = state.earlier_lines_omitted || tail.len() > 2;
        if tail.len() > 2 {
            tail.remove(0);
        }
        SshSnapshot {
            stdout_failure: None,
            process_route: state.process_route.clone(),
            session_refusal: state.session_refusal.clone(),
            connected_marker_seen: state.connected_marker_seen,
            stderr_tail: tail,
            earlier_lines_omitted,
            stderr_eof: state.stderr_eof,
            stderr_read_failed: state.stderr_read_failed,
            exit: state.exit.clone(),
        }
    }

    /// Consume a fixed-size read chunk without allocating uncapped lines.
    /// Marker recognition uses the full line's truncation bit and newline,
    /// so a long line with a marker prefix cannot impersonate progress.
    pub(crate) fn observe_chunk(&self, bytes: &[u8]) -> Vec<SshStderrLine> {
        let mut state = self.0.state.lock().expect("ssh observation mutex");
        let mut diagnostic_lines = Vec::new();
        let mut first_marker = false;
        for byte in bytes {
            if *byte != b'\n' {
                if state.pending.len() < SSH_STDERR_LINE_CAP {
                    state.pending.push(*byte);
                } else {
                    state.pending_truncated = true;
                }
                continue;
            }
            let line = SshStderrLine {
                bytes: std::mem::take(&mut state.pending),
                truncated: std::mem::take(&mut state.pending_truncated),
            };
            if !line.truncated
                && line.bytes == farhelm_proto::io::SUPERVISOR_CONNECTED_MARKER.as_bytes()
            {
                first_marker |= !state.connected_marker_seen;
                state.connected_marker_seen = true;
            } else {
                if state.session_refusal.is_none() && ssh_session_refused(&line.bytes) {
                    state.session_refusal = Some(line.clone());
                }
                state.complete.push_back(line.clone());
                if state.complete.len() > 2 {
                    state.complete.pop_front();
                    state.earlier_lines_omitted = true;
                }
                diagnostic_lines.push(line);
            }
        }
        drop(state);
        if first_marker {
            self.0.connected.send_replace(true);
        }
        diagnostic_lines
    }

    /// Keep a final unterminated segment as diagnostics, never as a marker.
    /// A read error preserves those bytes too, but is not reported as EOF.
    fn finish_stderr(&self, failed: bool) -> Option<SshStderrLine> {
        let mut state = self.0.state.lock().expect("ssh observation mutex");
        state.stderr_read_failed = failed;
        state.stderr_eof = !failed;
        let pending = (!state.pending.is_empty() || state.pending_truncated).then(|| {
            let line = SshStderrLine {
                bytes: std::mem::take(&mut state.pending),
                truncated: std::mem::take(&mut state.pending_truncated),
            };
            if state.session_refusal.is_none() && ssh_session_refused(&line.bytes) {
                state.session_refusal = Some(line.clone());
            }
            state.complete.push_back(line.clone());
            if state.complete.len() > 2 {
                state.complete.pop_front();
                state.earlier_lines_omitted = true;
            }
            line
        });
        drop(state);
        self.0.finished.notify_waiters();
        pending
    }

    /// Record an actual wait result; absent results remain unknown.
    fn record_exit(&self, exit: SshExit) {
        self.0.state.lock().expect("ssh observation mutex").exit = Some(exit);
    }
}

/// An attempt owner permits natural exit diagnosis after the reader has gone.
/// Dropping all diagnostics and the reader cancels the child and stderr task.
#[derive(Clone)]
pub struct SshDiagnostics {
    lifetime: Arc<ProcessLifetime>,
    observation: SshObservation,
    command: Option<Arc<ProcessCommand>>,
    startup: StartupState,
    output: Arc<Mutex<DialOutput>>,
}

impl SshDiagnostics {
    /// A matched marker makes everything before it ordinary startup output.
    /// Until then, nothing the host printed belongs to the command.
    fn stdout(&self, timed_out: bool) -> (Option<StartupBannerError>, PreNulExcerpt) {
        if !self.startup.matched() {
            return (self.startup.failure(timed_out), self.startup.excerpt());
        }
        let text = self.output.lock().expect("dial stdout").text.clone();
        let failure = text.readable().then_some(StartupBannerError::Unexpected);
        (failure, text)
    }

    /// Only Hosts and Copy get this line between the diagnosis and command details.
    /// Include its line break here so a silent host leaves no empty line.
    /// Cut before decoding so even malformed text has the same raw byte cap.
    pub(crate) fn stdout_lead(&self) -> String {
        if !self.observation.snapshot().process_route.runs_ssh() {
            return String::new();
        }
        let (_, text) = self.stdout(false);
        if !text.readable() {
            return String::new();
        }
        let bytes = text.bytes();
        let excerpt = String::from_utf8_lossy(&bytes[..bytes.len().min(EXCERPT_LIMIT)]);
        let cut = if text.truncated() || bytes.len() > EXCERPT_LIMIT {
            " [truncated]"
        } else {
            ""
        };
        format!("The host printed {excerpt:?}{cut}\n")
    }

    /// The manager adds stderr to the diagnosis or, when Update can
    /// restart Farhelm, to Hosts and Copy alone. Add only the private
    /// command evidence here so neither path repeats stderr.
    pub(crate) fn command_failure(&self) -> Option<CommandFailure> {
        let command = self.command.as_ref()?;
        let snapshot = self.snapshot();
        let status = match snapshot.exit {
            Some(SshExit::Status(status)) => Some(status),
            _ => None,
        };
        let (_, text) = self.stdout(false);
        let mut failure = dial_command(
            command,
            snapshot.process_route.runs_ssh(),
            status,
            text.bytes(),
        );
        // The formatter marks a byte over its own cap. A NUL can cut a
        // shorter excerpt. A leading NUL counts as omitted output only
        // before the marker. In the protocol it starts every valid frame.
        if text.bytes().len() < PreNulExcerpt::LIMIT
            && text.truncated()
            && (!text.bytes().is_empty() || !self.startup.matched())
        {
            failure = failure.stdout_truncated();
        }
        Some(if snapshot.earlier_lines_omitted {
            failure.stderr_truncated()
        } else {
            failure
        })
    }

    /// Text can cause a frame error before the child has finished writing.
    /// Give it the same settle window as EOF without classifying the exit.
    pub(crate) fn unexpected_stdout(&self) -> bool {
        !self
            .output
            .lock()
            .expect("dial stdout")
            .text
            .bytes()
            .is_empty()
    }

    /// Read only after the protocol reader relinquishes the pipe, and
    /// publish each chunk so the outer deadline can snapshot a partial line.
    /// An overflow cancels the wait for natural exit. A child still writing
    /// a banner could otherwise keep the attempt waiting for the full grace.
    async fn finish_stdout(&self) -> Result<(), StartupBannerError> {
        use tokio::io::AsyncReadExt as _;

        let Some(mut stdout) = self.output.lock().expect("dial stdout").remaining.take() else {
            return Ok(());
        };
        let mut buf = [0; PreNulExcerpt::LIMIT];
        while let Ok(n) = stdout.read(&mut buf).await {
            if n == 0
                || !self
                    .output
                    .lock()
                    .expect("dial stdout")
                    .text
                    .append(&buf[..n])
            {
                break;
            }
        }
        if self.startup.failure(false) == Some(StartupBannerError::Overflow) {
            return Err(StartupBannerError::Overflow);
        }
        Ok(())
    }

    /// Retain historical evidence without retaining a process lifetime.
    pub fn observation(&self) -> SshObservation {
        self.observation.clone()
    }

    /// Opportunistically reap a completed child, without waiting or acquiring a
    /// contended async lock. A deadline handler can call this synchronously.
    pub(crate) fn snapshot(&self) -> SshSnapshot {
        if self.observation.snapshot().exit.is_none()
            && let Ok(mut child) = self.lifetime.child.try_lock()
        {
            match child.try_wait() {
                Ok(Some(status)) => self.observation.record_exit(SshExit::Status(status)),
                Err(_) => self.observation.record_exit(SshExit::WaitFailed),
                Ok(None) => {}
            }
        }
        let mut snapshot = self.observation.snapshot();
        if snapshot.process_route.runs_ssh() {
            snapshot.stdout_failure = self.stdout(false).0;
        }
        snapshot
    }

    /// Either the attempt deadline or the shorter settle allowance can
    /// interrupt a pending scan. A prior EOF keeps its own diagnosis.
    pub(crate) fn timeout_snapshot(&self) -> SshSnapshot {
        let mut snapshot = self.snapshot();
        if snapshot.process_route.runs_ssh() {
            snapshot.stdout_failure = self.stdout(true).0;
        }
        snapshot
    }

    /// Wait for natural child exit and both pipes under one allowance.
    ///
    /// Only early transport failures use this; the actor's unchanged whole
    /// attempt deadline surrounds it. A deadline expiry snapshots immediately.
    /// Cancellation of `Child::wait` leaves ownership here for kill-on-drop.
    pub(crate) async fn settle(&self) -> SshSnapshot {
        let settle_child = async {
            if self.observation.snapshot().exit.is_none() {
                let result = self.lifetime.child.lock().await.wait().await;
                self.observation.record_exit(match result {
                    Ok(status) => SshExit::Status(status),
                    Err(_) => SshExit::WaitFailed,
                });
            }
            loop {
                let finished = self.observation.0.finished.notified();
                tokio::pin!(finished);
                finished.as_mut().enable();
                let snapshot = self.observation.snapshot();
                if snapshot.stderr_eof || snapshot.stderr_read_failed {
                    break;
                }
                finished.await;
            }
            Ok(())
        };
        match tokio::time::timeout(Duration::from_secs(2), async {
            tokio::try_join!(settle_child, self.finish_stdout())
        })
        .await
        {
            Ok(_) => self.snapshot(),
            Err(_) => self.timeout_snapshot(),
        }
    }

    /// Remain pending until the first exact connected line. EOF is not
    /// progress and must not create a ready-loop while hello is still pending.
    pub(crate) async fn wait_connected(&self) {
        let mut connected = self.observation.0.connected.subscribe();
        loop {
            if *connected.borrow_and_update() {
                return;
            }
            // The sender lives inside this observation, which this borrow
            // retains. The channel cannot close while this future exists.
            connected.changed().await.expect("ssh observation sender");
        }
    }
}

/// Attach exactly one drainer and one shared child anchor to a piped process.
/// The drainer holds observations only, so cancellation cannot form a cycle.
fn process_connection(
    mut child: tokio::process::Child,
    host: HostId,
    destination: String,
    process_route: ProcessRoute,
    command: Option<ProcessCommand>,
    watchdog_enabled: bool,
) -> TransportConnection {
    let stdout = child.stdout.take().expect("piped stdout");
    let (stdout, startup) =
        StartupStdoutReader::new(stdout, command.as_ref().and_then(|cmd| cmd.marker.as_ref()));
    let stdin = child.stdin.take().expect("piped stdin");
    let stderr = child.stderr.take().expect("piped stderr");
    let observation = SshObservation::new();
    observation
        .0
        .state
        .lock()
        .expect("process observation mutex")
        .process_route = process_route;
    let stderr_task = tokio::spawn(relay_process_stderr(
        host,
        destination,
        stderr,
        observation.clone(),
    ));
    let lifetime = Arc::new(ProcessLifetime {
        child: tokio::sync::Mutex::new(child),
        stderr_task: stderr_task.abort_handle(),
    });
    let output = Arc::new(Mutex::new(DialOutput::default()));
    TransportConnection {
        io: (
            Box::new(ProcessChannel {
                stdout: Some(stdout),
                capture: Some(output.clone()),
                _lifetime: lifetime.clone(),
            }),
            Box::new(stdin),
        ),
        ssh: Some(SshDiagnostics {
            lifetime,
            observation,
            command: command.map(Arc::new),
            startup,
            output,
        }),
        watchdog_enabled,
        tailscale_peer: None,
    }
}

/// Longest single line of a connection process's stderr this side will relay.
///
/// Not a formatting preference: the far side decides how long a "line" is,
/// and a remote that writes megabytes without a newline would otherwise be
/// choosing this process's memory usage. A truncated line is marked as
/// such, so an operator can tell "ssh said this" from "ssh said this and
/// more".
const SSH_STDERR_LINE_CAP: usize = 512;

/// How many stderr lines one connection process may relay before the rest are
/// dropped.
///
/// A per-CHILD budget rather than a rate: an ssh that has said two hundred
/// things has said everything diagnostic it was going to say, and the
/// remainder is either a loop or an attack on the log. The actor makes a
/// new child per attempt, so a genuinely chatty host still gets a fresh
/// budget on every reconnect rather than going permanently quiet.
const SSH_STDERR_LINE_BUDGET: usize = 200;

/// Relay one connection process's stderr into the tracing trail, bounded and
/// escaped, and attributed to the host it came from.
///
/// Every line is `Debug`-formatted, because this is text a REMOTE party
/// influences, arriving at a log an operator reads in a terminal emulator.
/// `Display` would replay control bytes verbatim — cursor moves, screen
/// clears, an OSC sequence retitling the window — while `Debug` escapes them
/// into something legible and inert.
///
/// Child exit and stderr EOF are independent: a descendant can retain stderr.
/// The lifetime anchor aborts this task when its final owner drops.
async fn relay_process_stderr<R>(
    host: HostId,
    destination: String,
    mut stderr: R,
    observation: SshObservation,
) where
    R: AsyncRead + Unpin,
{
    use tokio::io::AsyncReadExt as _;

    let mut bytes = [0u8; 4096];
    let mut relayed = 0usize;
    loop {
        match stderr.read(&mut bytes).await {
            Ok(0) => {
                if let Some(line) = observation.finish_stderr(false) {
                    log_process_line(host, &destination, &line, &mut relayed);
                }
                break;
            }
            Ok(count) => {
                // Observation continues past the warning budget. Otherwise a
                // chatty peer could hide its connected marker or final error.
                for line in observation.observe_chunk(&bytes[..count]) {
                    log_process_line(host, &destination, &line, &mut relayed);
                }
            }
            Err(_) => {
                if let Some(line) = observation.finish_stderr(true) {
                    log_process_line(host, &destination, &line, &mut relayed);
                }
                break;
            }
        }
    }
}

/// Warnings stop at the existing per-child budget; drainage never stops there.
/// Saturating the count avoids growing a counter on an endless stderr flood.
fn log_process_line(host: HostId, destination: &str, line: &SshStderrLine, relayed: &mut usize) {
    if *relayed >= SSH_STDERR_LINE_BUDGET {
        return;
    }
    *relayed += 1;
    if *relayed == SSH_STDERR_LINE_BUDGET {
        warn!(
            host,
            destination,
            budget = SSH_STDERR_LINE_BUDGET,
            "the connection process for this host has said enough; dropping the rest of its \
             stderr for this connection"
        );
        return;
    }
    let text = String::from_utf8_lossy(&line.bytes);
    warn!(
        host,
        destination,
        truncated = line.truncated,
        // Debug-formatted deliberately; see relay_process_stderr's docs.
        message = ?text,
        "the connection process reported a problem for this host"
    );
}

/// Tag a failed local-socket dial that means "no supervisor here" with
/// [`LocalSupervisorNotRunning`], leaving every other failure untouched.
///
/// The two `io::ErrorKind`s below are the same pair
/// `farhelm_common::supervisor_socket::connect` itself keys its "no supervisor"
/// message off — nothing is listening on the socket, or there is no socket
/// file at all. That duplication is deliberate and narrow: this side needs
/// the answer as a TYPE (a state-machine input), that side needs it as prose
/// (an operator's message), and re-deriving it here from the kinds is
/// cheaper and clearer than either parsing that prose or reshaping a
/// public API for one caller. Every other kind — permission denied, a
/// non-directory path component — keeps its original error, because "no
/// supervisor is running" would be the wrong diagnosis for all of them.
pub(crate) fn classify_local_dial(error: anyhow::Error) -> anyhow::Error {
    let refused = error
        .chain()
        .filter_map(|cause| cause.downcast_ref::<std::io::Error>())
        .any(|io| {
            matches!(
                io.kind(),
                std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound
            )
        });
    if refused {
        error.context(LocalSupervisorNotRunning)
    } else {
        error
    }
}

/// Let the stand-in SSH process run the real outer-shell prefix, then
/// substitute the test peer for the proxy. Refuse a missing separator so
/// the fixture can never accidentally run the configured proxy.
#[cfg(test)]
pub(crate) const PRINT_DIAL_MARKER: &str = r#"
for remote do :; done
prefix=${remote%% && exec *}
[ "$prefix" != "$remote" ] || exit 99
sh -c "$prefix" || exit 98
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::HostKind;

    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    /// A failed fresh login can print after the mux refusal. The first capped
    /// refusal must survive tail eviction and a final segment without newline.
    #[farhelm_testtrace::test]
    fn session_refusal_survives_later_fallback_diagnostics() {
        let refusal =
            b"mux_client_request_session: session request failed: Session open refused by peer";
        let observation = SshObservation::new();
        observation.observe_chunk(refusal);
        observation
            .observe_chunk(b"\nfirst fallback line\nsecond fallback line\nthird fallback line\n");
        let snapshot = observation.snapshot();
        assert_eq!(snapshot.session_refusal.unwrap().bytes, refusal);
        assert_eq!(snapshot.stderr_tail.len(), 2);
        assert!(
            snapshot
                .stderr_tail
                .iter()
                .all(|line| !ssh_session_refused(&line.bytes))
        );

        let unterminated = SshObservation::new();
        unterminated.observe_chunk(refusal);
        unterminated.finish_stderr(false);
        assert_eq!(
            unterminated.snapshot().session_refusal.unwrap().bytes,
            refusal
        );
    }

    /// A timeout must see the capped current segment even before EOF. A
    /// newline-free peer must not choose the helm's retained allocation.
    #[farhelm_testtrace::test]
    async fn a_newline_free_stderr_flood_stays_bounded() {
        let observation = SshObservation::new();
        let chunk = [b'x'; 4096];
        for _ in 0..1024 {
            assert!(observation.observe_chunk(&chunk).is_empty());
        }
        let snapshot = observation.snapshot();
        assert!(!snapshot.stderr_eof);
        assert_eq!(snapshot.stderr_tail.len(), 1);
        assert_eq!(snapshot.stderr_tail[0].bytes.len(), SSH_STDERR_LINE_CAP);
        assert!(snapshot.stderr_tail[0].truncated);
        let state = observation.0.state.lock().unwrap();
        assert!(state.complete.is_empty());
        assert_eq!(state.pending.len(), SSH_STDERR_LINE_CAP);
    }

    /// The current partial line participates in the newest-two view. Invalid
    /// UTF-8 and controls remain raw until the existing failure-text boundary.
    #[farhelm_testtrace::test]
    async fn stderr_tail_keeps_two_lines_including_the_current_partial() {
        let observation = SshObservation::new();
        observation.observe_chunk(b"old\nfirst\nsecond\n\xff\x1bpartial");
        let snapshot = observation.snapshot();
        assert_eq!(snapshot.stderr_tail.len(), 2);
        assert_eq!(snapshot.stderr_tail[0].bytes, b"second");
        assert_eq!(snapshot.stderr_tail[1].bytes, b"\xff\x1bpartial");
        assert!(!snapshot.stderr_tail[1].truncated);
        observation.finish_stderr(false);
        let ended = observation.snapshot();
        assert!(ended.stderr_eof);
        assert!(!ended.stderr_read_failed);
        assert_eq!(ended.stderr_tail, snapshot.stderr_tail);
    }

    /// Only an exact, newline-terminated, untruncated line proves progress.
    /// Chunk boundaries and an oversized preceding banner cannot hide it.
    #[farhelm_testtrace::test]
    async fn connected_marker_requires_exact_framing_and_survives_split_reads() {
        let marker = farhelm_proto::io::SUPERVISOR_CONNECTED_MARKER.as_bytes();
        let observation = SshObservation::new();
        let mut spoof = marker.to_vec();
        spoof.extend(vec![b'x'; SSH_STDERR_LINE_CAP]);
        spoof.push(b'\n');
        observation.observe_chunk(&spoof);
        assert!(!observation.snapshot().connected_marker_seen);
        observation.observe_chunk(&[vec![b'y'; 4096], b"\n".to_vec()].concat());
        observation.observe_chunk(&marker[..10]);
        observation.observe_chunk(&marker[10..]);
        assert!(!observation.snapshot().connected_marker_seen);
        let lines = observation.observe_chunk(b"\n");
        assert!(lines.is_empty(), "the marker is not warning text");
        assert!(observation.snapshot().connected_marker_seen);
        assert!(
            observation
                .snapshot()
                .stderr_tail
                .iter()
                .all(|line| line.bytes != marker)
        );

        for bytes in [
            [b"prefix-".as_slice(), marker, b"\n"].concat(),
            [marker, b"-suffix\n"].concat(),
            marker.to_vec(),
        ] {
            let invalid = SshObservation::new();
            invalid.observe_chunk(&bytes);
            invalid.finish_stderr(false);
            assert!(!invalid.snapshot().connected_marker_seen);
        }
    }

    /// A noisy peer cannot spend the log budget to prevent later progress or
    /// error capture. Exercise the real relay, not only its line parser.
    #[farhelm_testtrace::test]
    async fn observation_continues_after_the_warning_budget() {
        let mut input = b"banner\n".repeat(SSH_STDERR_LINE_BUDGET + 10);
        input.extend_from_slice(farhelm_proto::io::SUPERVISOR_CONNECTED_MARKER.as_bytes());
        input.extend_from_slice(b"\nlate error\nfinal segment");
        let observation = SshObservation::new();
        relay_process_stderr(1, "fixture".into(), input.as_slice(), observation.clone()).await;
        let snapshot = observation.snapshot();
        assert!(snapshot.connected_marker_seen);
        assert!(snapshot.stderr_eof);
        assert_eq!(snapshot.stderr_tail[0].bytes, b"late error");
        assert_eq!(snapshot.stderr_tail[1].bytes, b"final segment");
    }

    /// An I/O error preserves the partial diagnostic but must not manufacture
    /// EOF or a connected marker from stderr merely having stopped.
    #[farhelm_testtrace::test]
    async fn stderr_read_error_is_not_eof_or_connected_progress() {
        let observation = SshObservation::new();
        observation.observe_chunk(b"partial");
        observation.finish_stderr(true);
        let snapshot = observation.snapshot();
        assert!(snapshot.stderr_read_failed);
        assert!(!snapshot.stderr_eof);
        assert!(!snapshot.connected_marker_seen);
        assert_eq!(snapshot.stderr_tail[0].bytes, b"partial");
    }

    /// A tiny POSIX executable controls descriptor order and blocks on its
    /// own stdin, so tests observe a real readiness boundary instead of sleep.
    /// Only this transport instance uses the script.
    /// Its random state path fits both SSH control sockets and has no SSH wildcards.
    fn fake_ssh(body: &str) -> (tempfile::TempDir, PathBuf) {
        use std::os::unix::fs::PermissionsExt as _;

        let directory = tempfile::tempdir_in("/tmp").unwrap();
        let program = directory.path().join("ssh-fixture");
        std::fs::write(&program, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        (directory, program)
    }

    /// An ordinary SSH row exercises executable injection and real argument
    /// construction without using a real login or editing process environment.
    fn ssh_row() -> HostRow {
        HostRow {
            id: 1,
            entry_uuid: "00000000-0000-4000-8000-000000000001".into(),
            kind: HostKind::Ssh,
            destination: Some("fixture".into()),
            tailscale: false,
            alias: None,
            remote_farhelm: None,
            remote_state_dir: None,
            host_identity: None,
            cache_truncated: false,
            sign_in_needed: false,
            known_manager: None,
            yolo_without_asking: false,
            commands_without_asking: false,
            own_sessions_without_asking: false,
            session_owned: false,
            links_without_asking: false,
            local_links_without_asking: false,
            icon: farhelm_proto::host_appearance::HostIcon::default(),
            color: farhelm_proto::host_appearance::HostColor::default(),
            podman: None,
            environment_suspension: None,
            tensorlake: None,
        }
    }

    /// A container's marker belongs to the outer login shell. An ordinary
    /// greeting without a newline must leave the same binary stream on a
    /// direct dial and on a container dial through its place (R-A4PAR).
    /// If the connection then fails, neither the greeting nor the frame
    /// counts as unexpected or truncated stdout in Hosts (R-H3RQE).
    #[farhelm_testtrace::test]
    async fn direct_and_nested_ssh_skip_a_greeting_before_the_first_frame() {
        use crate::access::{ConnectionPolicy, ContainerUser, RemoteCommand, base_route};
        use farhelm_proto::{Frame, FrameKind, io::FrameReader};

        let (directory, program) = fake_ssh(&format!(
            r"printf 'ordinary greeting'
            {PRINT_DIAL_MARKER}
            printf '\000\000\000\006\001\000\000\000\001X'"
        ));
        let row = ssh_row();
        let direct = SystemTransport::with_ssh_program(directory.path(), &program)
            .connect(&row)
            .await
            .unwrap();
        let route = RemoteRoute::PodmanExec {
            via: base_route(&row).unwrap(),
            podman: "/usr/bin/podman".into(),
            container: "a".repeat(64),
            user: ContainerUser {
                name: "developer".into(),
                home: "/home/developer".into(),
                uid: 1000,
            },
        };
        let (argv, watchdog) = HostAccess::Remote(route.clone()).stdio_argv("farhelm", None);
        let mut command = route
            .command(
                directory.path(),
                ConnectionPolicy::OneShot,
                RemoteCommand::Argv(&argv),
            )
            .await
            .unwrap();
        assert_eq!(command.program, std::path::Path::new("ssh"));
        command.program = program;
        let child = command
            .command()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let nested = process_connection(
            child,
            row.id,
            route.destination().to_owned(),
            ProcessRoute::for_route(&route),
            Some(command),
            watchdog,
        );
        for connection in [direct, nested] {
            assert!(connection.watchdog_enabled);
            let mut reader = FrameReader::new(connection.io.0);
            let frame = reader.read_frame().await.unwrap().unwrap();
            assert_eq!(
                frame,
                Frame {
                    kind: FrameKind::Data,
                    channel: 1,
                    body: vec![b'X']
                }
            );
            assert!(reader.read_frame().await.unwrap().is_none());
            drop(reader);
            let diagnostics = connection.ssh.unwrap();
            diagnostics.settle().await;
            assert!(diagnostics.stdout_lead().is_empty());
            let failure = diagnostics.command_failure().unwrap();
            let detail = failure.detail();
            // The invocation itself contains "farhelm-stdout-start-v1".
            assert!(!detail.contains(" · stdout"), "{detail}");
        }
    }

    /// A frame decoder can reject four bytes before the rest of the
    /// wrapper's message arrives. A failed hello write can skip even those.
    /// Both cases must retain the unexpected text, stopping at the first
    /// frame, and record a successful exit without claiming a good hello.
    #[farhelm_testtrace::test]
    async fn failed_dial_keeps_text_but_never_the_following_frame() {
        for read_prefix in [true, false] {
            let (directory, program) = fake_ssh(&format!(
                r"printf 'ordinary greeting'
                {PRINT_DIAL_MARKER}
                printf 'Unexpected wrapper failure\000\000\000\016\000\000\000\000\000sensitive'",
            ));
            let transport = SystemTransport::with_ssh_program(directory.path(), program);
            let connection = transport.connect(&ssh_row()).await.unwrap();
            let diagnostics = connection.ssh.unwrap();
            let (mut reader, _writer) = connection.io;
            if read_prefix {
                let mut prefix = [0; 4];
                reader.read_exact(&mut prefix).await.unwrap();
                assert_eq!(&prefix, b"Unex");
                assert!(diagnostics.unexpected_stdout());
            }
            drop(reader);
            diagnostics.settle().await;
            let failure = diagnostics.command_failure().unwrap();
            let detail = failure.detail();
            assert!(detail.contains("Unexpected wrapper failure"));
            assert!(detail.contains("stdout [truncated]"), "{detail}");
            assert!(!detail.contains("ordinary greeting"));
            assert!(!detail.contains("sensitive"));
            assert!(detail.contains("Exit status: 0"));
            assert!(detail.contains("ssh-fixture"));
            assert!(detail.contains("BatchMode=yes"));
        }
    }

    /// Even a fragmented header must permanently rule out capturing frame
    /// contents. Conversely a newline-free banner cannot grow the excerpt.
    #[farhelm_testtrace::test]
    fn dial_stdout_stops_at_a_frame_or_the_excerpt_bound() {
        let mut output = DialOutput::default();
        assert!(!output.text.append(&[0]));
        assert!(!output.text.append(b"frame contents"));
        assert!(output.text.bytes().is_empty());
        let mut output = DialOutput::default();
        assert!(!output.text.append(&[b'x'; 4096]));
        assert_eq!(output.text.bytes().len(), 1025);
    }

    /// Only SSH routes should suggest installing OpenSSH. A missing local
    /// Podman executable gives the same OS error. Both keep argv private.
    #[farhelm_testtrace::test]
    async fn missing_dial_program_keeps_private_command_evidence() {
        let directory = tempfile::tempdir_in("/tmp").unwrap();
        let transport = SystemTransport::with_ssh_program(
            directory.path(),
            directory.path().join("missing-ssh"),
        );
        let Err(error) = transport.connect(&ssh_row()).await else {
            panic!("unexpectedly opened the missing executable");
        };
        let advice = "The ssh program was not found. Install the OpenSSH client.";
        assert_eq!(format!("{error:#}"), advice);
        let failure = error.downcast_ref::<CommandFailure>().unwrap();
        assert!(failure.detail().contains("SSH started: no"));
        assert!(failure.detail().contains("missing-ssh"));
        assert!(
            failure
                .detail()
                .contains(&std::io::Error::from_raw_os_error(libc::ENOENT).to_string())
        );
        assert!(failure.detail().contains("BatchMode=yes"));

        let mut transport = transport;
        transport.sign_in = Some(Arc::new(crate::ssh_sign_in::SignIn::new(
            directory.path().to_owned(),
            "/bin/true".into(),
            Arc::default(),
        )));
        let error = transport
            .sign_in(&ssh_row(), Duration::from_secs(5), false, &mut |_| {})
            .await
            .unwrap_err();
        assert_eq!(format!("{error:#}"), advice);
        let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
        assert!(
            detail.contains("missing-ssh") && detail.contains("-O check"),
            "{detail}"
        );
        assert!(detail.contains("SSH started: no"));

        use crate::access::{BaseRoute, ConnectionPolicy, ContainerUser, RemoteCommand};
        let route = RemoteRoute::PodmanExec {
            via: BaseRoute::Local,
            podman: directory.path().join("missing-podman"),
            container: "a".repeat(64),
            user: ContainerUser {
                name: "developer".into(),
                home: "/home/developer".into(),
                uid: 1000,
            },
        };
        let command = route
            .command(
                directory.path(),
                ConnectionPolicy::OneShot,
                RemoteCommand::Script("true"),
            )
            .await
            .unwrap();
        let error = command.command().spawn().unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
        let failure = ProcessRoute::for_route(&route).launch_failure(
            dial_command(&command, false, None, &[]),
            &error,
            error.to_string(),
        );
        assert_eq!(failure.to_string(), error.to_string());
        assert!(failure.detail().contains("missing-podman"));
        assert!(!failure.detail().contains("OpenSSH"));
    }

    /// A failed ssh -G may print both the error and a partial configuration.
    /// Hosts can show the former. The agent refusal gets only the remedy (R-H3RQE).
    #[farhelm_testtrace::test]
    async fn ssh_configuration_errors_stay_out_of_agent_refusals() {
        use crate::manager::{Cadence, ConnectionManager, HostState};

        let (dir, program) = fake_ssh(
            r#"for arg do
                if [ "$arg" = -G ]; then
                    echo 'proxycommand private-config'
                    echo 'private-keyword' >&2
                    exit 23
                fi
            done
            exit 255"#,
        );
        let mut transport = SystemTransport::with_ssh_program(dir.path(), program);
        transport.sign_in = Some(Arc::new(crate::ssh_sign_in::SignIn::new(
            dir.path().to_owned(),
            "/bin/true".into(),
            Arc::default(),
        )));
        let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        let host = store
            .add_ssh_host("fixture.invalid", None, None)
            .await
            .unwrap();
        let manager = ConnectionManager::start(store, Arc::new(transport), Cadence::default())
            .await
            .unwrap();
        let state = tokio::time::timeout(
            Duration::from_secs(10),
            manager.wait_for_state(host, |state| {
                matches!(
                    state,
                    HostState::Connecting {
                        last_error: Some(_),
                        ..
                    }
                )
            }),
        )
        .await
        .unwrap_or_else(|_| panic!("no SSH configuration refusal: {:?}", manager.state(host)))
        .unwrap();
        let HostState::Connecting {
            last_error: Some(public),
            ..
        } = state
        else {
            unreachable!()
        };
        assert_eq!(
            public,
            "SSH could not read its configuration. Check ~/.ssh/config."
        );
        let detail = manager
            .snapshots()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap()
            .connection_failure
            .unwrap()
            .detail;
        assert!(
            detail.contains("private-keyword") && detail.contains("Exit status: 23"),
            "{detail}"
        );
        assert!(!detail.contains("private-config"));
        let refusal = crate::sessions::session_refusal_for_test(&manager, host).await;
        assert!(refusal.contains(&public), "{refusal}");
        assert!(!refusal.contains("private-"), "{refusal}");
        manager.shutdown_and_wait().await;
    }

    /// stdout may close before the final stderr and natural status. Keeping
    /// diagnostics after the read half drops must preserve that late evidence.
    #[farhelm_testtrace::test]
    async fn stdout_closure_does_not_kill_the_child_before_failure_settles() {
        let body = format!(
            "exec 1>&-\nprintf '%s\\n' '{}' >&2\nIFS= read -r proceed\nprintf 'late error\\n' >&2\nexit 127",
            farhelm_proto::io::SUPERVISOR_CONNECTED_MARKER
        );
        let (directory, program) = fake_ssh(&body);
        let transport = SystemTransport::with_ssh_program(directory.path(), program);
        let connection = transport.connect(&ssh_row()).await.unwrap();
        let ((mut reader, mut writer), diagnostics) = (connection.io, connection.ssh.unwrap());
        tokio::time::timeout(Duration::from_secs(5), diagnostics.wait_connected())
            .await
            .expect("fixture reached its stdin gate");
        assert!(
            diagnostics.snapshot().exit.is_none(),
            "the child is still gated"
        );
        assert_eq!(reader.read(&mut [0u8; 1]).await.unwrap(), 0);
        drop(reader);
        assert!(
            diagnostics.snapshot().exit.is_none(),
            "reader drop kept the child alive"
        );
        writer.write_all(b"continue\n").await.unwrap();
        drop(writer);
        let snapshot = diagnostics.settle().await;
        assert!(snapshot.stderr_eof);
        assert!(
            matches!(snapshot.exit, Some(SshExit::Status(status)) if status.code() == Some(127))
        );
        assert_eq!(snapshot.stderr_tail.len(), 1);
        assert_eq!(snapshot.stderr_tail[0].bytes, b"late error");
    }

    /// Poll only the owned child's disappearance. The readiness handshake in
    /// the caller proves this is cancellation of a live process, not a child
    /// that had already exited naturally before its lifetime anchor dropped.
    async fn wait_child_gone(pid: u32) {
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                // SAFETY: signal zero only checks this owned child's existence.
                if unsafe { libc::kill(pid as libc::pid_t, 0) } == -1
                    && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
                {
                    return;
                }
                // sleep-ok: bounded polling of the owned kill-on-drop child's reaping.
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("cancelled owned child was killed and reaped");
    }

    /// Historical observations must not keep a cancelled attempt alive. The
    /// direct child is blocked on stdin when its last owner is dropped.
    #[farhelm_testtrace::test]
    async fn retaining_observations_does_not_retain_the_child() {
        let body = format!(
            "printf '%s\\n' '{}' >&2\nIFS= read -r proceed\nexit 0",
            farhelm_proto::io::SUPERVISOR_CONNECTED_MARKER
        );
        let (_directory, program) = fake_ssh(&body);
        let child = tokio::process::Command::new(program)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let pid = child.id().unwrap();
        let connection = process_connection(
            child,
            1,
            "fixture".into(),
            ProcessRoute::DirectSsh,
            None,
            false,
        );
        let ((reader, writer), diagnostics) = (connection.io, connection.ssh.unwrap());
        tokio::time::timeout(Duration::from_secs(5), diagnostics.wait_connected())
            .await
            .expect("fixture reached its stdin gate");
        assert!(diagnostics.snapshot().exit.is_none());
        let observation = diagnostics.observation();
        let lifetime = Arc::downgrade(&diagnostics.lifetime);
        drop(reader);
        drop(diagnostics);
        assert!(lifetime.upgrade().is_none());
        // Keep stdin open: EOF is not what made this process exit.
        wait_child_gone(pid).await;
        assert!(observation.snapshot().connected_marker_seen);
        drop(writer);
    }

    /// EOF without a marker must not make the progress future immediately
    /// ready: the actor races it against hello, and a ready EOF would spin.
    #[farhelm_testtrace::test]
    async fn connected_wait_remains_pending_after_stderr_eof() {
        let child = tokio::process::Command::new("true")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let connection = process_connection(
            child,
            1,
            "fixture".into(),
            ProcessRoute::DirectSsh,
            None,
            false,
        );
        let diagnostics = connection.ssh.unwrap();
        let snapshot = diagnostics.settle().await;
        assert!(snapshot.stderr_eof);
        assert!(!snapshot.connected_marker_seen);
        tokio::select! {
            biased;
            _ = diagnostics.wait_connected() => panic!("EOF is not connected progress"),
            _ = std::future::ready(()) => {}
        }
        drop(connection.io);
    }

    /// stderr can outlive the direct child. Reap first, then pause time so
    /// OS scheduling cannot masquerade as the shared settle deadline expiring.
    /// Dropping the final lifetime owner must abort this still-open drainer.
    #[farhelm_testtrace::test]
    async fn natural_exit_with_open_stderr_has_one_bounded_settle_allowance() {
        let mut child = tokio::process::Command::new("true")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let status = child.wait().await.unwrap();
        assert!(status.success());
        let (stderr, held_open) = tokio::io::duplex(16);
        let observation = SshObservation::new();
        observation.record_exit(SshExit::Status(status));
        let task = tokio::spawn(relay_process_stderr(
            1,
            "fixture".into(),
            stderr,
            observation.clone(),
        ));
        let diagnostics = SshDiagnostics {
            command: None,
            startup: Default::default(),
            output: Default::default(),
            lifetime: Arc::new(ProcessLifetime {
                child: tokio::sync::Mutex::new(child),
                stderr_task: task.abort_handle(),
            }),
            observation,
        };
        assert!(!diagnostics.snapshot().stderr_eof);
        tokio::time::pause();
        let started = tokio::time::Instant::now();
        let snapshot = diagnostics.settle().await;
        // Tokio rounds deadlines up to a millisecond tick, even with time
        // paused. Permit that rounding while still rejecting an early return
        // or an extended wait for the still-open stderr stream.
        let elapsed = started.elapsed();
        assert!(
            (Duration::from_secs(2)..=Duration::from_millis(2001)).contains(&elapsed),
            "one settle allowance, including timer rounding: {elapsed:?}"
        );
        assert!(!snapshot.stderr_eof);
        assert!(matches!(snapshot.exit, Some(SshExit::Status(status)) if status.success()));
        drop(diagnostics);
        assert!(
            task.await.unwrap_err().is_cancelled(),
            "the open drainer was aborted"
        );
        drop(held_open);
    }

    /// [`ssh_row`] as a Tensorlake host: the same row with a sandbox bound.
    fn tensorlake_row() -> HostRow {
        HostRow {
            kind: HostKind::Tensorlake,
            destination: Some("sbx@sbx.sandbox.tensorlake.ai".into()),
            tailscale: false,
            podman: None,
            environment_suspension: None,
            tensorlake: Some(crate::store::TensorlakeBinding {
                sandbox: "sbx".into(),
                sandbox_id: Some("sbx-1".into()),
                pending_create_at: None,
                key: None,
                recipe: "rust".into(),
                resources: None,
            }),
            ..ssh_row()
        }
    }

    /// Why: the transport is where a row's kind becomes an argv; a
    /// Tensorlake host dialed with the user's own ssh setup would consult
    /// the user's agent instead of using the sandbox identity policy (D3).
    ///
    /// Spec: dialing a Tensorlake row runs ssh with Farhelm's key file under
    /// the helm's state directory, no agent or token provider, and a plain
    /// ed25519 accepted type that keeps certificates from taking priority;
    /// an ordinary ssh row's argv names none of them. The stand-in ssh prints its argv on stdout,
    /// which the connection's reader returns.
    #[farhelm_testtrace::test]
    async fn a_tensorlake_row_is_dialed_with_farhelms_key() {
        let (directory, program) = fake_ssh(&format!("{PRINT_DIAL_MARKER}\nprintf '%s\\n' \"$@\""));
        let transport = SystemTransport::with_ssh_program(directory.path(), program);
        let argv = |row: HostRow| {
            let transport = &transport;
            async move {
                let connection = transport.connect(&row).await.unwrap();
                let (mut reader, _writer) = connection.io;
                let mut out = String::new();
                reader.read_to_string(&mut out).await.unwrap();
                out
            }
        };
        let key = directory
            .path()
            .join("tensorlake/ssh-key/id_ed25519")
            .display()
            .to_string();
        let sandbox = argv(tensorlake_row()).await;
        assert!(
            sandbox.contains(&format!("IdentityFile=\"{key}\"")),
            "{sandbox}"
        );
        assert!(
            sandbox.lines().any(|line| line == "IdentitiesOnly=yes"),
            "{sandbox}"
        );
        assert!(
            sandbox.lines().any(|line| line == "IdentityAgent=none"),
            "{sandbox}"
        );
        for option in ["PubkeyAcceptedKeyTypes=ssh-ed25519", "PKCS11Provider=none"] {
            assert!(sandbox.lines().any(|line| line == option), "{sandbox}");
        }
        let plain = argv(ssh_row()).await;
        assert!(!plain.contains("IdentityFile"), "{plain}");
        assert!(!plain.contains("IdentitiesOnly"), "{plain}");
        assert!(!plain.contains("IdentityAgent"), "{plain}");
        assert!(!plain.contains("PubkeyAcceptedKeyTypes"), "{plain}");
        assert!(!plain.contains("PKCS11Provider"), "{plain}");
    }

    /// Why: a suspended or deleted sandbox's shared masters must go, or the
    /// next session on them hangs (P7); the release has to reach both of the
    /// host's masters with the argv that names their sockets.
    ///
    /// Spec: releasing a Tensorlake row runs `ssh ... -O exit -- <dest>`
    /// twice, once per shared connection (the supervisor's `%C` and
    /// provisioning's `p%C` sockets), each with Farhelm's key options, and
    /// returns even though the stand-in ssh fails as it would with no master
    /// running.
    #[farhelm_testtrace::test]
    async fn releasing_a_sandbox_exits_both_shared_masters() {
        // The stand-in shell writes to a quoted path with a known-safe spelling.
        let log = tempfile::tempdir_in("/tmp").unwrap();
        let log_path = log.path().join("argv");
        let (directory, program) = fake_ssh(&format!(
            "printf '%s\\n' \"$@\" >> '{}'\nprintf 'END\\n' >> '{}'\nexit 255",
            log_path.display(),
            log_path.display()
        ));
        let transport = SystemTransport::with_ssh_program(directory.path(), program);
        transport
            .release_shared_connections(&tensorlake_row())
            .await;
        let logged = std::fs::read_to_string(&log_path).unwrap();
        let runs: Vec<Vec<&str>> = logged
            .split("END\n")
            .filter(|run| !run.is_empty())
            .map(|run| run.lines().collect())
            .collect();
        assert_eq!(runs.len(), 2, "{logged}");
        let state = directory.path().display().to_string();
        for (run, socket) in runs.iter().zip(["%C", "p%C"]) {
            assert_eq!(
                &run[run.len() - 4..],
                ["-O", "exit", "--", "sbx@sbx.sandbox.tensorlake.ai"]
            );
            assert!(
                run.contains(&format!("ControlPath=\"{state}/{socket}\"").as_str()),
                "{run:?}"
            );
            assert!(run.contains(&"IdentitiesOnly=yes"), "{run:?}");
            assert!(run.contains(&"IdentityAgent=none"), "{run:?}");
            assert!(
                run.contains(&"PubkeyAcceptedKeyTypes=ssh-ed25519"),
                "{run:?}"
            );
            assert!(run.contains(&"PKCS11Provider=none"), "{run:?}");
        }
    }
}
