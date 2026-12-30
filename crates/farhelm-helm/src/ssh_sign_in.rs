//! Establish a shared SSH master before starting a noninteractive client. Only this attempt can ask questions.

use std::collections::{HashMap, HashSet};
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use anyhow::Context as _;
use farhelm_proto::ui_channel::{
    SignInOutcome, SshConnectionPurpose, SshQuestion, SshQuestionTarget,
};
use tokio::io::AsyncReadExt as _;
use tokio::net::{UnixListener, UnixStream};
use tokio::process::{Child, Command};
use tokio::sync::{Mutex as AsyncMutex, watch};
use tokio::time::{Instant, sleep_until, timeout_at};
use uuid::Uuid;

use crate::askpass::{self, Answer, QuestionLease, Questions};
use crate::diagnostic::CommandFailure;
use crate::ssh::{self, SharedConnection, SshAccess};
use crate::transport::{ProcessRoute, SshExit, SshObservation, SshSnapshot};

const QUESTION_LIFETIME: Duration = Duration::from_secs(120);
/// A stopped client can leave a proxy holding stderr. Settle an immediate diagnostic without waiting on that proxy.
const DIAGNOSTIC_SETTLE: Duration = Duration::from_millis(100);
/// The first sign-in on a shared socket can outlast the second one's deadline, because a question has two minutes. It
/// can also still be finishing after its answer, so this must not claim that a question is open. Nor may it say whose
/// sign-in that is: another entry for the same machine can share the socket.
const TURN_TAKEN: &str = "Another SSH sign-in to the same machine hasn't finished. If a sign-in prompt is open, \
     finish or cancel it first, then try again.";

/// Where Tailscale's own control server puts its browser checks. The slash belongs to it: without one,
/// `https://login.tailscale.com.example/` would pass.
const TAILSCALE_LOGIN: &str = "https://login.tailscale.com/";
/// Any host can print any Tailscale link, such as one that adds a device to the user's network. So this says who sent
/// it, and never that approving it confirms this connection (R-REZPK).
const TAILSCALE_CHECK: &str = "The host sent a Tailscale link and is waiting. Approve it only if Tailscale asks about \
     this SSH connection.";

/// Failure after the user has been asked ends the retry ladder. A new sign-in starts on explicit Retry or an edit of
/// the host's connection settings; the wait survives a helm restart (R-MX1T3).
#[derive(Debug, thiserror::Error)]
#[error("SSH sign-in needed")]
pub(crate) struct SignInNeeded;

/// The user cancelled a setup question and SSH stopped without leaving a shared connection.
/// Keep SignInNeeded on the same error. Callers outside manual planning still report the failure as usual.
#[derive(Debug, thiserror::Error)]
#[error("SSH sign-in cancelled")]
pub(crate) struct SignInCancelled;

/// Cancel won the race with the question deadline and the child wait. SSH can still finish before the kill.
#[derive(Debug, thiserror::Error)]
#[error("SSH sign-in cancellation requested")]
struct CancelRequested;

/// A failure before the first question may carry bounded stderr through the ordinary connection diagnosis.
#[derive(Debug, thiserror::Error)]
#[error("SSH could not establish the shared connection")]
pub(crate) struct BeforeQuestion {
    pub(crate) snapshot: SshSnapshot,
    /// A timed-out child was stopped by the helm. Its exit cannot diagnose a remote refusal.
    pub(crate) timed_out: bool,
    /// Tailscale's report at preparation time can lag the SSH attempt (R-B9B3D).
    pub(crate) tailscale_offline: bool,
}

impl BeforeQuestion {
    pub(crate) const OFFLINE_HINT: &str = "Tailscale reports the host as offline.";

    /// SSH may have answered despite the report. Give its own error first.
    pub(crate) fn append_offline_hint(&self, reason: &mut String) {
        if self.tailscale_offline {
            reason.push_str(farhelm_proto::text::sentence_gap(reason));
            reason.push_str(Self::OFFLINE_HINT);
        }
    }
}

/// The identity of one proposed interactive SSH process. Setup planning allocates it before returning pending,
/// so the questions and the eventual result carry the same correlation even when no question was needed.
#[derive(Clone, Debug)]
pub(crate) struct Attempt {
    pub(crate) id: String,
    target: SshQuestionTarget,
    connection: SharedConnection,
    startup: bool,
    /// The address this attempt signs in to when it is not the host's stored
    /// one, so the question can say which address it is about.
    new_address: Option<String>,
}

impl Attempt {
    /// Only the sessions actor knows whether it is making an initial startup dial.
    pub(crate) fn for_sessions(host: i64, startup: bool) -> Self {
        Self {
            startup,
            ..Self::for_host(host, SharedConnection::Supervisor)
        }
    }

    pub(crate) fn for_host(host: i64, connection: SharedConnection) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            target: SshQuestionTarget::Host { host },
            connection,
            startup: false,
            new_address: None,
        }
    }

    /// A sign-in to an address typed for a registered host but not saved. The
    /// question belongs to the host's row like any other on its setup
    /// connection, and names the address, because an answer meant for the
    /// stored one must not go to another machine by mistake.
    pub(crate) fn for_new_address(host: i64, address: &str) -> Self {
        Self {
            new_address: Some(address.to_owned()),
            ..Self::for_host(host, SharedConnection::Provisioning)
        }
    }

    /// A fresh id keeps late replies from reaching a later question. The window gets a wall time for display.
    /// Only the sign-in's monotonic deadline determines expiry.
    fn question(
        &self,
        prompt: String,
        notice: bool,
        link: Option<String>,
        deadline: Instant,
    ) -> SshQuestion {
        let left = deadline.saturating_duration_since(Instant::now());
        SshQuestion {
            id: Uuid::new_v4().to_string(),
            attempt: self.id.clone(),
            target: self.target.clone(),
            purpose: match self.connection {
                SharedConnection::Supervisor => SshConnectionPurpose::Sessions,
                SharedConnection::Provisioning => SshConnectionPurpose::Setup,
            },
            startup: self.startup,
            new_address: self.new_address.clone(),
            prompt,
            first_prompt: false,
            repeated_prompt: false,
            notice,
            link,
            expires_at: crate::manager::unix_millis() + left.as_millis() as i64,
        }
    }

    /// A new destination has no registry id. Its pending reply identifies the checking attempt in the Add dialog.
    pub(crate) fn for_draft() -> Self {
        let id = Uuid::new_v4().to_string();
        Self {
            target: SshQuestionTarget::Draft { draft: id.clone() },
            connection: SharedConnection::Provisioning,
            id,
            startup: false,
            new_address: None,
        }
    }
}

/// Use SSH's expanded control path as the gate key. Distinct aliases can name the same socket. Only the ordinary
/// SSH host signs in; a container using the same place and Tensorlake connections keep their usual batch clients.
pub(crate) struct SignIn {
    state_dir: PathBuf,
    cli: PathBuf,
    pub(crate) questions: Arc<Questions>,
    gates: Mutex<HashMap<PathBuf, Weak<AsyncMutex<()>>>>,
}

/// Most sign-ins prepare their current route, including one that planning a
/// setup starts. Planning's check for a live connection and a confirmed setup,
/// Update or Uninstall of a Tailscale host instead use the same access as their
/// batch commands, so both use the same peer and control socket namespace.
pub(crate) enum SignInAccess<'a> {
    Resolve(ssh::SshAccessKind),
    Prepared(&'a SshAccess),
}

impl<'a> SignInAccess<'a> {
    /// A fresh sign-in shares the caller's deadline with access preparation.
    /// Reusing a pin keeps the peer selected by the caller.
    async fn prepare(
        self,
        state_dir: &Path,
        destination: &str,
        deadline: Instant,
    ) -> anyhow::Result<std::borrow::Cow<'a, SshAccess>> {
        match self {
            Self::Prepared(access) => Ok(std::borrow::Cow::Borrowed(access)),
            Self::Resolve(kind) => {
                let access = timeout_at(deadline, SshAccess::prepare(kind, state_dir, destination))
                    .await
                    .context("preparing SSH sign-in timed out")??;
                Ok(std::borrow::Cow::Owned(access))
            }
        }
    }
}

impl SignIn {
    pub(crate) fn new(state_dir: PathBuf, cli: PathBuf, questions: Arc<Questions>) -> Self {
        Self {
            state_dir,
            cli,
            questions,
            gates: Mutex::new(HashMap::new()),
        }
    }

    fn gate(&self, path: PathBuf) -> Arc<AsyncMutex<()>> {
        let mut gates = self.gates.lock().expect("SSH sign-in gate mutex");
        gates.retain(|_, value| value.strong_count() != 0);
        let slot = gates.entry(path).or_default();
        if let Some(existing) = slot.upgrade() {
            return existing;
        }
        let gate = Arc::new(AsyncMutex::new(()));
        *slot = Arc::downgrade(&gate);
        gate
    }

    /// Whether the setup caller can use its ordinary batch path without starting an interactive SSH process.
    /// An unshareable socket keeps the batch path and its existing diagnostic.
    pub(crate) async fn setup_ready(
        &self,
        program: &Path,
        destination: &str,
        access: SignInAccess<'_>,
        deadline: Instant,
    ) -> anyhow::Result<bool> {
        let access = access
            .prepare(&self.state_dir, destination, deadline)
            .await?;
        if access
            .control_socket(&self.state_dir, SharedConnection::Provisioning)
            .is_none()
        {
            return Ok(true);
        }
        let args = ssh::ssh_base_args(
            destination,
            &self.state_dir,
            SharedConnection::Provisioning,
            &access,
        )?;
        Ok(matches!(
            check_master(program, &args, deadline, false).await?,
            Master::Live
        ))
    }

    /// Reuse a live shared connection, even one Farhelm did not start. If sharing is unavailable the ordinary client
    /// still gets its existing batch invocation and diagnostic. Every socket probe is local and bounded.
    ///
    /// A setup caller can distinguish a confirmed cancellation with `error.is::<SignInCancelled>()`. A Cancel
    /// that raced with SSH and left the outcome uncertain gets the same failure as any other interrupted sign-in.
    pub(crate) async fn establish(
        &self,
        program: &Path,
        destination: &str,
        access: SignInAccess<'_>,
        attempt: &Attempt,
        connect_timeout: Duration,
        on_question: &mut (dyn FnMut(bool) + Send),
    ) -> anyhow::Result<()> {
        let connection = attempt.connection;
        let deadline = Instant::now() + connect_timeout;
        let access = access
            .prepare(&self.state_dir, destination, deadline)
            .await?;
        let Some(control_socket) = access.control_socket(&self.state_dir, connection) else {
            return Ok(());
        };
        let args = ssh::ssh_base_args(destination, &self.state_dir, connection, &access)?;
        if matches!(
            check_master(program, &args, deadline, false).await?,
            Master::Live
        ) {
            return Ok(());
        }
        let path = control_path(program, &args, deadline, connection).await?;
        let gate = self.gate(path.clone());
        // The timer's own error says nothing the user can act on, so it is not kept as a cause (R-0GZCQ).
        let _turn = timeout_at(deadline, gate.lock())
            .await
            .map_err(|_| anyhow::anyhow!(TURN_TAKEN))?;
        if matches!(
            check_master(program, &args, deadline, false).await?,
            Master::Live
        ) {
            return Ok(());
        }

        // Use the master's parent so Tailscale sign-in also fits when the
        // helm state directory is longer than a Unix socket address allows.
        let runtime = control_socket
            .parent()
            .context("SSH control socket has no parent")?;
        let private = tempfile::Builder::new()
            .prefix("ask-")
            .tempdir_in(runtime)?;
        let socket = private.path().join("sock");
        let helper = private.path().join(askpass::ASKPASS_PROGRAM_NAME);
        let cli = std::path::absolute(&self.cli)?;
        symlink(&cli, &helper).context("locating the SSH sign-in helper")?;
        let jump = private.path().join(askpass::ASKPASS_JUMP_PROGRAM_NAME);
        symlink(&cli, &jump).context("locating the SSH jump helper")?;
        let listener = UnixListener::bind(&socket).context("opening the SSH sign-in socket")?;
        std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600))?;

        let interactive = ssh::ssh_sign_in_args(destination, &self.state_dir, connection, &access)?;
        let mut command = Command::new(program);
        name_for_jumps(&mut command, &jump);
        command
            .args(interactive)
            .arg("true")
            .env("SSH_ASKPASS", &helper)
            .env("SSH_ASKPASS_REQUIRE", "force")
            .env_remove("SSH_ASKPASS_PROMPT")
            .env(askpass::ASKPASS_SOCKET_ENV, &socket)
            .env(askpass::ASKPASS_SSH_PROGRAM_ENV, program)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        // SAFETY: setsid is async-signal-safe. It drops the controlling terminal and puts ssh, the helper and any
        // ProxyJump processes in an owned process group before they can access an interactive input source.
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() == -1 {
                    Err(std::io::Error::last_os_error())
                } else {
                    Ok(())
                }
            });
        }
        let child = command
            .spawn()
            .map_err(|error| launch_failure(&command, "SSH sign-in", error))?;
        let tailscale_offline = match access.as_ref() {
            SshAccess::Tailscale(peer) => peer.peer_online == Some(false),
            SshAccess::UserConfig | SshAccess::Tensorlake(_) => false,
        };
        let mut process = InteractiveChild::new(child, tailscale_offline);
        let result = process
            .run(
                listener,
                &self.questions,
                attempt,
                deadline,
                connect_timeout,
                on_question,
            )
            .await;
        if process.asked {
            on_question(false);
        }
        let status = match result {
            Ok(status) => status,
            Err(error) => {
                let stopped = process.cancel().await;
                let requested = error.is::<CancelRequested>();
                // A natural exit racing Cancel still belongs in the local diagnostic. Never present our own
                // SIGKILL as an SSH failure or wait to settle the pipes after a timeout.
                let exit = stopped.competing_exit().filter(|_| requested);
                // The run loop only returns local errors here. Neither
                // question text nor answers are part of those errors.
                let cause =
                    (!requested && !error.is::<SignInNeeded>() && !error.is::<BeforeQuestion>())
                        .then(|| format!("{error:#}"));
                let failure = if requested
                    && connection == SharedConnection::Provisioning
                    && stopped.without_master(&path)
                {
                    anyhow::Error::new(SignInNeeded).context(SignInCancelled)
                } else if process.asked {
                    SignInNeeded.into()
                } else {
                    error
                };
                let mut evidence = process.output.failure(&command, process.step, exit).await;
                if let Some(cause) = cause {
                    evidence = evidence.with_cause(&cause);
                }
                // Cancel and expiry describe how the wait ended, even if the child raced
                // cancellation. A local error (including losing askpass) says neither.
                let outcome = match process.step {
                    QUESTION_CANCELLED => Some(SignInOutcome::Cancelled),
                    QUESTION_EXPIRED => Some(SignInOutcome::Expired),
                    _ => None,
                };
                return Err(attach(failure, evidence.with_sign_in_outcome(outcome)));
            }
        };
        // A host may restrict the commands it will run. The socket's answer proves authentication even if the
        // throwaway command was refused. Explicit cancellation never reaches this check.
        let check = check_master(
            program,
            &args,
            Instant::now() + connect_timeout,
            status.success(),
        )
        .await;
        let (error, check_evidence) = match check {
            Ok(Master::Live) => return Ok(()),
            Ok(Master::Missing(evidence)) => (process.without_master(status).await, evidence),
            Err(error) => {
                let evidence = error.downcast_ref::<CommandFailure>().cloned();
                (
                    if process.asked {
                        SignInNeeded.into()
                    } else {
                        error
                    },
                    evidence,
                )
            }
        };
        let step = if status.success() {
            "SSH sign-in finished, but Farhelm could not verify the shared connection"
        } else {
            "SSH sign-in"
        };
        let mut evidence = process.output.failure(&command, step, Some(status)).await;
        // failure() has settled the interactive client's stderr. Only that client
        // can report an authentication refusal. The socket check can itself exit 255.
        if status.code() == Some(255)
            && let Some(before) = process.before_auth_answer
            && process.output.refused_since(before)
        {
            evidence = evidence.with_sign_in_outcome(Some(SignInOutcome::Rejected));
        }
        if let Some(check) = check_evidence {
            evidence = evidence.and_then_command(check);
        }
        Err(attach(error, evidence))
    }
}

/// Call `ssh` by the path of the jump `helper`, so that the client OpenSSH starts for a `ProxyJump` is the helper.
///
/// OpenSSH builds the jump's command from its own name (`argv[0]`) and runs it with `$SHELL -c`. The name must be an
/// absolute path, because a startup file such as `~/.zshenv` can replace PATH before that shell looks a bare name up.
/// It must also mean the same to every shell and in OpenSSH's own `%` expansion, so a path with any other character is
/// not used. Then ssh keeps its own name. The jump still works and its questions still reach the app, without the
/// limit of one password prompt that the helper adds.
fn name_for_jumps(ssh: &mut Command, helper: &Path) {
    let plain = helper.to_str().is_some_and(|path| {
        path.chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._+-".contains(c))
    });
    if plain {
        ssh.arg0(helper);
    }
}

/// Bound purely local SSH inspection even if an operator's config invokes a slow Match command.
fn inspection(program: &Path, args: &[String], inserted: &[&str]) -> Command {
    let (options, destination) = args.split_at(args.len() - 2);
    let mut command = Command::new(program);
    command
        .args(options)
        .args(inserted)
        .args(destination)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    command
}

/// Keep the manager's two classification markers downcastable. For other
/// failures it prints the entire chain. Wrapping the public message around
/// the same error would repeat it in logs and agent refusals.
fn attach(error: anyhow::Error, detail: CommandFailure) -> anyhow::Error {
    if error.is::<SignInNeeded>() || error.is::<BeforeQuestion>() {
        error.context(detail)
    } else {
        detail.with_message(format!("{error:#}")).into()
    }
}

/// The master check, configuration lookup and interactive login all spawn SSH directly.
fn launch_failure(command: &Command, step: &str, error: std::io::Error) -> anyhow::Error {
    ProcessRoute::DirectSsh
        .launch_failure(
            command_failure(command, step, false, None, &[], &[]),
            &error,
            format!("{step}: {error}"),
        )
        .into()
}

/// Capture only the invocation itself. In particular the environment holds
/// the path to the private askpass socket.
fn command_failure(
    command: &Command,
    step: &str,
    started: bool,
    status: Option<ExitStatus>,
    stderr: &[u8],
    stdout: &[u8],
) -> CommandFailure {
    let command = command.as_std();
    let args = command
        .get_args()
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();
    CommandFailure::new(
        step,
        started,
        command.get_program(),
        &args,
        status,
        stderr,
        stdout,
    )
}

/// A missing socket is expected before sign-in and after a failed login.
/// Only a missing socket after exit 0 needs a separate explanation.
enum Master {
    Live,
    Missing(Option<CommandFailure>),
}

/// A normal negative check drives the next step. A failure to run the
/// check at all ends sign-in, even before SSH has asked anything.
async fn check_master(
    program: &Path,
    args: &[String],
    deadline: Instant,
    explain_missing: bool,
) -> anyhow::Result<Master> {
    let mut command = inspection(program, args, &["-O", "check"]);
    let step = "Checking the shared SSH connection";
    let mut child = command
        .spawn()
        .map_err(|error| launch_failure(&command, step, error))?;
    let mut output = SignInOutput::new(&mut child);
    let result = timeout_at(deadline, child.wait())
        .await
        .context("checking the shared SSH socket timed out")
        .and_then(|status| status.map_err(anyhow::Error::from));
    match result {
        Ok(status) if status.success() => Ok(Master::Live),
        Ok(status) if explain_missing => Ok(Master::Missing(Some(
            output.failure(&command, step, Some(status)).await,
        ))),
        Ok(_) => Ok(Master::Missing(None)),
        Err(error) => {
            let evidence = output
                .failure(&command, step, None)
                .await
                .with_cause(&error.to_string());
            Err(attach(error, evidence))
        }
    }
}

/// Parse the control path separately from the failure report (R-H3RQE).
/// A partial dump can already contain credentials in ProxyCommand.
async fn control_path(
    program: &Path,
    args: &[String],
    deadline: Instant,
    connection: SharedConnection,
) -> anyhow::Result<PathBuf> {
    let mut command = inspection(program, args, &["-G"]);
    let step = "Reading the shared SSH socket path";
    let mut child = command
        .spawn()
        .map_err(|error| launch_failure(&command, step, error))?;
    let mut stdout = child
        .stdout
        .take()
        .expect("ssh -G stdout is piped")
        .take(128 * 1024);
    // The drainer owns stderr while we read the configuration. A full
    // stderr pipe must never block SSH before it finishes writing stdout.
    let mut output = SignInOutput::new(&mut child);
    let mut config = Vec::new();
    let mut exit = None;
    let result: anyhow::Result<PathBuf> = async {
        let status = timeout_at(deadline, async {
            stdout.read_to_end(&mut config).await?;
            child.wait().await
        })
        .await
        .context("reading the shared SSH socket path timed out")??;
        exit = Some(status);
        anyhow::ensure!(
            status.success(),
            "SSH could not read its configuration. Check ~/.ssh/config."
        );
        let words = std::str::from_utf8(&config).context("SSH configuration is not UTF-8")?;
        let path = words
            .lines()
            .find_map(|line| line.strip_prefix("controlpath "))
            .context("SSH did not report a shared socket")?;
        Ok(PathBuf::from(path))
    }
    .await;
    match result {
        Ok(path) => Ok(path),
        Err(error) => {
            // Hosts also shows wrapper prose (R-H3RQE). Setup never
            // includes any part of the configuration stream.
            if connection == SharedConnection::Supervisor {
                observe_outside_config(&config, &output.stdout);
            }
            let evidence = output
                .failure(&command, step, exit)
                .await
                .with_cause(&error.to_string());
            Err(attach(error, evidence))
        }
    }
}

/// A wrapper can print errors on either side of an incomplete `ssh -G`
/// dump. Omit everything from the first recognized directive through the
/// last, including unknown directives in between. A new keyword on its own
/// is indistinguishable from prose. Treat assignments and quoted values
/// as settings even when a wrapper uses mixed-case names.
fn observe_outside_config(config: &[u8], output: &SshObservation) {
    const SCALAR: &str = "
        addressfamily batchmode bindaddress canonicalizefallbacklocal canonicalizehostname
        canonicalizemaxdots checkhostip clearallforwardings compression connectionattempts
        connecttimeout controlmaster controlpersist enableescapecommandline enablesshkeysign
        escapechar exitonforwardfailure fingerprinthash forkafterauthentication forwardx11
        forwardx11timeout forwardx11trusted gatewayports gssapiauthentication gssapidelegatecredentials
        gssapikeyexchange gssapirenewalforcesrekey gssapitrustdns hashknownhosts host
        hostbasedauthentication hostname identitiesonly kbdinteractiveauthentication loglevel
        nohostauthenticationforlocalhost numberofpasswordprompts obscurekeystroketiming
        passwordauthentication permitlocalcommand port proxyusefdpass pubkeyauthentication
        requesttty requiredrsasize serveralivecountmax serveraliveinterval sessiontype stdinnull
        streamlocalbindmask streamlocalbindunlink stricthostkeychecking syslogfacility tcpkeepalive
        tunnel tunneldevice updatehostkeys usekeychain user verifyhostkeydns visualhostkey";
    // Paths, commands and lists can all contain spaces. Err on the side of
    // withholding an ambiguous record, especially for proxy and environment data.
    const FREE_FORM: &str = "
        addkeystoagent bindinterface canonicaldomains canonicalizepermittedcnames casignaturealgorithms
        certificatefile channeltimeout ciphers controlpath dynamicforward forwardagent globalknownhostsfile
        gssapiclientidentity gssapikexalgorithms gssapiserveridentity hostbasedacceptedalgorithms
        hostkeyalgorithms hostkeyalias identityagent identityfile ignoreunknown include ipqos
        kbdinteractivedevices kexalgorithms knownhostscommand localcommand localforward logverbose macs
        match permitremoteopen pkcs11provider preferredauthentications proxycommand proxyjump
        pubkeyacceptedalgorithms pubkeyacceptedkeytypes rekeylimit remotecommand remoteforward
        revokedhostkeys securitykeyprovider sendenv setenv tag userknownhostsfile xauthlocation";
    let mut first = None;
    let mut end = 0;
    let mut offset = 0;
    for line in config.split_inclusive(|b| *b == b'\n') {
        let record = line.trim_ascii();
        let key = record
            .split(|b| b.is_ascii_whitespace() || *b == b'=')
            .next()
            .unwrap_or_default();
        // A resolved host or user normally has one value. A sentence
        // such as "Host key verification failed." can start with the
        // same word. Never apply this heuristic to free-form commands.
        let value = record[key.len()..].trim_ascii_start();
        let scalar = matches!(value.first(), Some(b'=' | b'"' | b'\''))
            || !value.iter().any(u8::is_ascii_whitespace);
        let matches_key = |name: &str| key.eq_ignore_ascii_case(name.as_bytes());
        if !value.is_empty()
            && (FREE_FORM.split_ascii_whitespace().any(matches_key)
                || (scalar && SCALAR.split_ascii_whitespace().any(matches_key)))
        {
            first.get_or_insert(offset);
            end = offset + line.len();
        }
        offset += line.len();
    }
    if let Some(start) = first {
        output.observe_chunk(&config[..start]);
    }
    output.observe_chunk(&config[end..]);
}

/// The browser-check link in one line of SSH's stderr, if it has one. Tailscale's SSH server prints it and then waits.
///
/// Printable ASCII only, so that the address the user sees is the address that opens.
fn tailscale_link(line: &[u8]) -> Option<String> {
    let link = line
        .split(u8::is_ascii_whitespace)
        .find(|word| word.starts_with(TAILSCALE_LOGIN.as_bytes()))?;
    link.iter()
        .all(u8::is_ascii_graphic)
        .then(|| String::from_utf8_lossy(link).into_owned())
}

/// Count diagnostic lines independently of eviction from the two-line tail.
/// Count a partial line at the answer boundary too, so completing an old
/// line can't turn it into evidence about the new answer.
#[derive(Default)]
struct SignInLines {
    completed: u64,
    partial: bool,
}

/// What the stderr reader reports besides the diagnostic: the newest sign-in
/// link, and the line positions that [`SignInOutput::refused_since`] compares
/// with the last answer.
type LinkWatch = (watch::Sender<Option<String>>, Arc<Mutex<SignInLines>>);

impl SignInLines {
    fn position(&self) -> u64 {
        self.completed + u64::from(self.partial)
    }

    /// Update both views under the same lock. The observer excludes
    /// complete marker lines, which don't occupy a place in its tail.
    fn observe(
        &mut self,
        tail: &SshObservation,
        bytes: &[u8],
    ) -> Vec<crate::transport::SshStderrLine> {
        let lines = tail.observe_chunk(bytes);
        self.completed += lines.len() as u64;
        self.partial = !bytes.ends_with(b"\n");
        lines
    }
}

/// Sign-in output has no tracing relay. Keep the same bounded tail as the
/// supervisor dial and close the pipes on cancellation even if a proxy
/// inherited them.
struct SignInOutput {
    stderr: SshObservation,
    lines: Arc<Mutex<SignInLines>>,
    stdout: SshObservation,
    /// Tailscale's newest browser-check link on stderr.
    links: watch::Receiver<Option<String>>,
    drain: Option<tokio::task::JoinHandle<()>>,
}

impl SignInOutput {
    /// Both setup and sessions can show SSH's own error after a question.
    /// Only the GUI detail of CommandFailure may carry those bytes (R-9242Z).
    fn new(child: &mut Child) -> Self {
        let stderr = SshObservation::new();
        let lines = Arc::new(Mutex::new(SignInLines::default()));
        let stdout = SshObservation::new();
        let (found, links) = watch::channel(None);
        let drain = child.stderr.take().map(|pipe| {
            let out = child.stdout.take();
            let err_tail = stderr.clone();
            let positions = lines.clone();
            let out_tail = stdout.clone();
            tokio::spawn(async move {
                tokio::join!(
                    Self::read(pipe, err_tail, Some((found, positions))),
                    async {
                        if let Some(out) = out {
                            Self::read(out, out_tail, None).await;
                        }
                    }
                );
            })
        });
        Self {
            stderr,
            lines,
            stdout,
            links,
            drain,
        }
    }

    /// Keep draining even when the diagnostic tail is full. A blocked
    /// SSH child cannot finish authenticating or leave us its master.
    ///
    /// Only stderr passes `links`: ssh prints a server's banner there. A line that was cut is skipped, because a
    /// shortened address would be another address. A repeated link is no news.
    async fn read(
        mut pipe: impl tokio::io::AsyncRead + Unpin,
        tail: SshObservation,
        links: Option<LinkWatch>,
    ) {
        let mut bytes = [0u8; 4096];
        while let Ok(count @ 1..) = pipe.read(&mut bytes).await {
            let Some((links, positions)) = &links else {
                tail.observe_chunk(&bytes[..count]);
                continue;
            };
            let lines = positions
                .lock()
                .expect("sign-in lines")
                .observe(&tail, &bytes[..count]);
            for line in lines.iter().filter(|line| !line.truncated) {
                if let Some(link) = tailscale_link(&line.bytes) {
                    links.send_if_modified(|newest| {
                        let news = newest.as_ref() != Some(&link);
                        *newest = Some(link);
                        news
                    });
                }
            }
        }
    }

    /// Keep the diagnostic intact for Hosts and Copy. Only the wording
    /// decision needs a view relative to the last authentication answer.
    fn refused_since(&self, before: u64) -> bool {
        let lines = self.lines.lock().expect("sign-in lines");
        authentication_refused(
            &self.stderr.snapshot(),
            lines.position().saturating_sub(before),
        )
    }

    /// Share one short allowance between public pre-question and GUI-only
    /// snapshots. Never wait for a proxy that outlived the SSH client.
    async fn settle(&mut self) {
        // Keep the handle in self across the await so cancellation still
        // runs the abort in Drop.
        if let Some(drain) = &mut self.drain {
            if tokio::time::timeout(DIAGNOSTIC_SETTLE, &mut *drain)
                .await
                .is_err()
            {
                drain.abort();
            }
            self.drain = None;
        }
    }

    /// Snapshot immediately on a timeout. Only a natural exit gets a
    /// chance to collect the last bytes still in the pipes.
    async fn failure(
        &mut self,
        command: &Command,
        step: &str,
        status: Option<ExitStatus>,
    ) -> CommandFailure {
        if status.is_some() {
            self.settle().await;
        }
        let (stderr, err_cut) = self.stderr.snapshot().diagnostic_stderr();
        let (stdout, out_cut) = self.stdout.snapshot().diagnostic_stderr();
        let mut evidence = command_failure(command, step, true, status, &stderr, &stdout);
        if err_cut {
            evidence = evidence.stderr_truncated();
        }
        if out_cut {
            evidence.stdout_truncated()
        } else {
            evidence
        }
    }
}

impl Drop for SignInOutput {
    fn drop(&mut self) {
        if let Some(drain) = self.drain.take() {
            drain.abort();
        }
    }
}

const QUESTION_EXPIRED: &str = "SSH sign-in question expired";
const QUESTION_CANCELLED: &str = "SSH sign-in cancelled";

/// Askpass supplies free text, with no credential type. Recognize common
/// password, passphrase and code prompts conservatively. Host-key confirmation
/// can include an arbitrary host name, even one containing "password".
fn authentication_prompt(prompt: &str) -> bool {
    let prompt = prompt.to_ascii_lowercase();
    if prompt.contains("yes/no") || prompt.contains("continue connecting") {
        return false;
    }
    prompt
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|word| {
            matches!(
                word,
                "password" | "passphrase" | "code" | "otp" | "totp" | "passcode"
            )
        })
}

/// Exit 255 covers transport failures too. Look for a fatal refusal in
/// the retained lines. The outer SSH client can report a disconnect after
/// a jump host refuses sign-in. If the refusal has scrolled out of the
/// bounded tail, keep the general wording.
/// Even then a jump host may have accepted an answer, or a passphrase may
/// have unlocked an unauthorized key. Only the sign-in as a whole failed.
/// Like a banner, these words can be imitated. They decide wording only.
fn authentication_refused(snapshot: &SshSnapshot, new_lines: u64) -> bool {
    snapshot
        .stderr_tail
        .iter()
        .rev()
        .take(usize::try_from(new_lines).unwrap_or(usize::MAX))
        .any(|line| {
            if line.truncated {
                return false;
            }
            let text = String::from_utf8_lossy(&line.bytes).to_ascii_lowercase();
            let text = text.trim().trim_end_matches('.');
            // OpenSSH names the authentication methods in parentheses. A file
            // error such as "Permission denied (os error 13)" doesn't count.
            text == "permission denied"
                || text
                    .rsplit_once("permission denied (")
                    .is_some_and(|(_, methods)| {
                        methods.ends_with(')') && !methods.contains(char::is_whitespace)
                    })
                || text.contains("too many authentication failures")
                || text.ends_with("authentication failed")
        })
}

/// The client can exit while a proxy still receives the group signal. Conversely a failed
/// group signal doesn't invalidate a status we collected from the client.
struct Cleanup {
    group_signalled: bool,
    status: Option<ExitStatus>,
}

impl Cleanup {
    /// Keep a competing exit or signal for the local diagnostic. Both cleanup paths can send SIGKILL.
    fn competing_exit(&self) -> Option<ExitStatus> {
        self.status
            .filter(|status| status.signal() != Some(libc::SIGKILL))
    }

    /// A negative `ssh -O check` can also mean the check itself failed. Require the expanded socket name to be
    /// absent while this attempt still holds its gate. Even a dangling symlink leaves that check inconclusive.
    fn without_master(&self, path: &Path) -> bool {
        self.group_signalled && self.status.is_some_and(|status| status.signal() == Some(libc::SIGKILL))
        && path.is_absolute()
        // Looking up the literal template tells us nothing about the socket SSH would have published.
        && path.file_name().is_some_and(|name| !name.as_encoded_bytes().ends_with(b"%C"))
        && std::fs::symlink_metadata(path)
            .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
    }
}

/// Losing the sender ends the attempt too. Only a delivered Cancel records a decision by the user.
async fn notice_reply(notice: &mut Option<QuestionLease<'_>>) -> Option<Answer> {
    match notice {
        Some(notice) => (&mut notice.reply).await.ok(),
        None => std::future::pending().await,
    }
}

/// The socket remains open until cancellation has signalled the process group. Giving a still-running ssh an EOF
/// first could turn a cancelled prompt into an empty authenticator response.
struct InteractiveChild {
    child: Child,
    tailscale_offline: bool,
    helper: Option<UnixStream>,
    output: SignInOutput,
    /// Once SSH asks, a failure freezes retries even after the user answers.
    asked: bool,
    /// Notices and host-key confirmations freeze retries too, but neither
    /// is evidence that SSH received an authentication answer.
    before_auth_answer: Option<u64>,
    step: &'static str,
}

impl InteractiveChild {
    fn new(mut child: Child, tailscale_offline: bool) -> Self {
        let output = SignInOutput::new(&mut child);
        Self {
            tailscale_offline,
            output,
            asked: false,
            before_auth_answer: None,
            child,
            helper: None,
            step: "SSH sign-in",
        }
    }

    /// An already reaped child gives us no group we can safely signal.
    fn stop(&mut self) -> std::io::Result<()> {
        let pid = self.child.id().ok_or(std::io::ErrorKind::NotFound)?;
        // SAFETY: the child is still owned and unreaped, and setsid made its PID the group ID.
        if unsafe { libc::killpg(pid as libc::pid_t, libc::SIGKILL) } == -1 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    /// Reap the SSH client while the helper socket is still held. A live client can substitute an empty answer if
    /// its helper sees EOF before the group is signalled.
    async fn cancel(&mut self) -> Cleanup {
        let group_signalled = self.stop().is_ok();
        if !group_signalled {
            // Still try to stop the client itself. That alone cannot confirm group cleanup.
            let _ = self.child.start_kill();
        }
        Cleanup {
            group_signalled,
            status: self.child.wait().await.ok(),
        }
    }

    /// Relay SSH's questions until it exits. `deadline` covers the time before the first question. A question replaces
    /// it with the question's lifetime, and once that has ended SSH has at least `connect_timeout` to go on (R-CGPVE).
    ///
    /// Askpass holds a connection for each of its questions, which ends with it. A browser check has none: ssh only
    /// prints a link and waits. So its notice stays open across the loop, until ssh asks something else, prints another
    /// link or exits (R-REZPK). Nothing says when the user has approved it; ssh just goes on.
    /// Only an explicit reply can return CancelRequested. The caller still owns stopping and reaping SSH.
    async fn run(
        &mut self,
        listener: UnixListener,
        questions: &Questions,
        attempt: &Attempt,
        mut deadline: Instant,
        connect_timeout: Duration,
        on_question: &mut (dyn FnMut(bool) + Send),
    ) -> anyhow::Result<ExitStatus> {
        let mut check: Option<QuestionLease<'_>> = None;
        // Only the prompts live until the end of this attempt. The same
        // key can come up again after a different question on a jump host.
        let mut answered = HashSet::new();
        loop {
            let (stream, _) = tokio::select! {
                biased;
                status = self.child.wait() => return status.context("waiting for the SSH sign-in client"),
                _ = sleep_until(deadline) => {
                    let error = self.expired();
                    if check.is_some() {
                        self.step = QUESTION_EXPIRED;
                    }
                    return Err(error);
                }
                answer = notice_reply(&mut check) => {
                    if !matches!(answer, Some(Answer::Cancel)) {
                        return Err(SignInNeeded.into());
                    }
                    self.step = QUESTION_CANCELLED;
                    return Err(CancelRequested.into());
                }
                Ok(()) = self.output.links.changed() => {
                    let link = self.output.links.borrow_and_update().clone();
                    // A further link gets only what is left of the first one's time. Otherwise a host that keeps
                    // printing new ones would keep this sign-in, and its gate, open for good.
                    if check.take().is_none() {
                        deadline = Instant::now() + QUESTION_LIFETIME;
                    }
                    self.asked = true;
                    on_question(true);
                    check = Some(questions.open(
                        attempt.question(TAILSCALE_CHECK.to_owned(), true, link, deadline),
                        deadline,
                    ));
                    continue;
                }
                accepted = listener.accept() => accepted.context("accepting the SSH sign-in helper")?,
            };
            if check.take().is_some() {
                deadline = deadline.max(Instant::now() + connect_timeout);
                on_question(false);
            }
            let stream = self.helper.insert(stream);
            let request = tokio::select! {
                biased;
                status = self.child.wait() => return status.context("waiting for the SSH sign-in client"),
                _ = sleep_until(deadline) => return Err(self.expired()),
                request = askpass::read_question(stream) => request,
            };
            let (prompt, notice) = match request {
                Ok(request) => request,
                Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => {
                    // A quick security-key touch can end the notice helper before it has written its whole frame.
                    self.helper.take();
                    continue;
                }
                Err(error) => return Err(error).context("reading the SSH question"),
            };
            deadline = Instant::now() + QUESTION_LIFETIME;
            self.asked = true;
            on_question(true);
            let mut view = attempt.question(prompt.clone(), notice, None, deadline);
            if !notice {
                view.first_prompt = answered.is_empty();
                view.repeated_prompt = answered.contains(&prompt);
                // If SSH exits while waiting for this answer, an earlier
                // answer (possibly at another hop) can't explain that exit.
                self.before_auth_answer = None;
            }
            let mut question = questions.open(view, deadline);
            tokio::select! {
                biased;
                status = self.child.wait() => return status.context("waiting for the SSH sign-in client"),
                _ = sleep_until(deadline) => {
                    question.expire();
                    self.step = QUESTION_EXPIRED;
                    return Err(SignInNeeded.into());
                }
                ended = stream.read_u8() => {
                    if !notice || !ended.is_err_and(|error| error.kind() == std::io::ErrorKind::UnexpectedEof) {
                        return Err(SignInNeeded.into());
                    }
                }
                answer = &mut question.reply => match answer {
                    Ok(Answer::Send(answer)) => {
                        // SSH can already have replied when the write returns.
                        let before = authentication_prompt(&prompt).then(|| self.output.lines.lock().expect("sign-in lines").position());
                        if askpass::send_answer(stream, answer).await.is_err() {
                            return Err(SignInNeeded.into());
                        }
                        self.before_auth_answer = before;
                        answered.insert(prompt);
                    }
                    Ok(Answer::Cancel) => {
                        self.step = QUESTION_CANCELLED;
                        return Err(CancelRequested.into());
                    }
                    Err(_) => return Err(SignInNeeded.into()),
                },
            }
            drop(question);
            self.helper.take();
            // The two minutes are for the user. An answer given just before they end must still leave SSH the time a
            // login ordinarily gets, or the host freezes although its question was answered.
            deadline = deadline.max(Instant::now() + connect_timeout);
            on_question(false);
        }
    }

    /// Preserve the public failure classification. After a question the
    /// only public information is the freeze, even on exit 255.
    async fn without_master(&mut self, status: ExitStatus) -> anyhow::Error {
        if self.asked {
            SignInNeeded.into()
        } else if status.success() {
            anyhow::anyhow!("SSH signed in but did not leave a shared connection")
        } else if status.code() != Some(255) {
            anyhow::anyhow!("the SSH sign-in command exited with {status}")
        } else {
            self.output.settle().await;
            let mut stderr = self.output.stderr.snapshot();
            stderr.exit = Some(SshExit::Status(status));
            BeforeQuestion {
                snapshot: stderr,
                timed_out: false,
                tailscale_offline: self.tailscale_offline,
            }
            .into()
        }
    }

    /// Before a question opens, carry only real diagnostic evidence into the ordinary connection failure.
    fn expired(&mut self) -> anyhow::Error {
        self.step = "SSH sign-in timed out";
        if self.asked {
            SignInNeeded.into()
        } else {
            BeforeQuestion {
                snapshot: self.output.stderr.snapshot(),
                timed_out: true,
                tailscale_offline: self.tailscale_offline,
            }
            .into()
        }
    }
}

impl Drop for InteractiveChild {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[cfg(test)]
mod tests;
