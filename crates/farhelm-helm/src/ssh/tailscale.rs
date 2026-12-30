//! Resolve an explicitly selected Tailscale host before building any OpenSSH command.
//!
//! The local daemon supplies both the connection address and the SSH host keys. Keep them together so a name
//! resolved from Tailscale never sends OpenSSH to a different address or falls back to its ordinary trust store.

use crate::diagnostic::CommandFailure;
use anyhow::{Context, anyhow, bail, ensure};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    ffi::OsStr,
    fs,
    io::{Read, Write},
    net::IpAddr,
    os::unix::{
        ffi::OsStrExt as _,
        fs::{DirBuilderExt, FileTypeExt as _, MetadataExt, PermissionsExt},
    },
    path::{Path, PathBuf},
    process::{ExitStatus, Stdio},
    sync::{Arc, LazyLock, Mutex, Weak},
    time::Duration,
};

const STATUS_TIMEOUT: Duration = Duration::from_secs(10);
const STATUS_ARGS: [&str; 2] = ["status", "--json"];
const CONTROL_DIR_PREFIX: &str = "fhs-";
const CONTROL_DIR_RANDOM_BYTES: usize = 10;
const CONTROL_DIR_BASENAME_LEN: usize = CONTROL_DIR_PREFIX.len() + CONTROL_DIR_RANDOM_BYTES;
const CONTROL_DIR_RECORD: &str = "control-dir";

/// Tells the macOS `Tailscale.app` executable to behave as the `tailscale` CLI (R-4B4CD).
///
/// That executable is both the GUI and the CLI. Without the variable it decides which by looking at its environment:
/// with `TERM` or `TERM_PROGRAM` set it acts as the CLI, and without them, as under the desktop's managed helm, it
/// tries to start the GUI instead. With the GUI already running it then prints "Cannot run Tailscale GUI. Another
/// instance is already running." on stdout and exits zero, so `status --json` yields no JSON (seen with Tailscale
/// 1.106.7). A machine with only the app installed has no `tailscale` wrapper on any PATH, so finding a better
/// executable cannot fix that; every Tailscale child the helm starts sets this instead, whichever executable discovery
/// found.
const TAILSCALE_CLI_MODE_ENV: &str = "TAILSCALE_BE_CLI";

type DestinationGate = tokio::sync::Mutex<()>;
static DESTINATION_FILES: LazyLock<Mutex<HashMap<PathBuf, Weak<DestinationGate>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// An owned gate paired with the destination it protects, carried through blocking file operations.
pub(crate) struct DestinationFiles {
    directory: PathBuf,
    _gate: tokio::sync::OwnedMutexGuard<()>,
}

impl DestinationFiles {
    /// The exact private directory protected by this guard for pin publication and retirement.
    pub(crate) fn directory(&self) -> &Path {
        &self.directory
    }
}

/// Serialize publication and retirement of one destination's pin and socket files. An edit holds this from
/// before it frees the destination until the old masters are retired, so a new owner prepares afterward.
/// Like the sign-in gate, entries survive only while there is an owner or a waiter.
///
/// Take a route-write lock first when the caller needs one. Take the cache-write lock after this gate.
/// Stop or park the actor before retiring masters. Other preparation tasks can be waiting for this gate,
/// so join a task here only after cancelling it.
pub(crate) async fn lock_destination_files(directory: PathBuf) -> DestinationFiles {
    let gate = {
        let mut gates = DESTINATION_FILES
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        gates.retain(|_, gate| gate.strong_count() != 0);
        let entry = gates.entry(directory.clone()).or_default();
        entry.upgrade().unwrap_or_else(|| {
            let gate = Arc::new(DestinationGate::new(()));
            *entry = Arc::downgrade(&gate);
            gate
        })
    };
    DestinationFiles {
        directory,
        _gate: gate.lock_owned().await,
    }
}

/// One prepared peer. Every SSH invocation for it uses the address selected with its advertised keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TailscaleSshAccess {
    address: IpAddr,
    /// Only explains a failed login. A stale status must neither prevent
    /// dialing nor change the peer or the master we trust (R-B9B3D).
    pub(crate) peer_online: Option<bool>,
    known_hosts: String,
    proxy: String,
    control_dir: PathBuf,
    socket_scope: String,
}

impl TailscaleSshAccess {
    /// Peer comparison follows the address, verified key snapshot and network path.
    /// A relocated local socket directory only changes where the same peer's master lives.
    pub(crate) fn same_peer(&self, other: &Self) -> bool {
        self.address == other.address
            && self.known_hosts == other.known_hosts
            && self.proxy == other.proxy
    }

    /// Ask the local daemon for current keys on each preparation. An unavailable daemon is a connection error.
    pub(crate) async fn prepare(state: &Path, destination: &str) -> anyhow::Result<Self> {
        let fallbacks = if cfg!(target_os = "macos") {
            macos_app_fallbacks(std::env::var_os("HOME").as_deref())
        } else {
            Vec::new()
        };
        let program = find_program(std::env::var_os("PATH").as_deref(), &fallbacks)
            .map_err(|error| status_failure(Path::new("tailscale"), None, &[], None, error))?;
        Self::prepare_with(&program, state, Path::new("/tmp"), destination).await
    }

    /// Supplying the executable directly keeps the process PATH out of tests and binds the proxy to the same CLI.
    pub(crate) async fn prepare_with(
        program: &Path,
        state: &Path,
        runtime: &Path,
        destination: &str,
    ) -> anyhow::Result<Self> {
        let host = destination_host(destination)?;
        let (contents, address, proxy, peer_online) = resolve_peer(program, host).await?;
        let path = known_hosts_path(state, destination, &contents)?;
        let known_hosts = super::ssh_config_path_option(
            "UserKnownHostsFile",
            path.to_str()
                .context("Tailscale's known_hosts path must be UTF-8")?,
        )
        .map_err(anyhow::Error::msg)?;
        // A shared connection also fixes its network path. A change between direct and userspace modes
        // needs a new master even if the peer's keys and address stay the same.
        let socket_scope = short_digest([contents.as_bytes(), proxy.as_bytes()]);
        let control_dir =
            publish_destination_files(state, runtime, destination, path, contents).await?;
        Ok(Self {
            address,
            peer_online,
            known_hosts,
            proxy,
            control_dir,
            socket_scope,
        })
    }

    /// Use the pinned IP as the key alias so OpenSSH looks up the same entry even with a configured port.
    /// Its optional key commands and SSHFP validation have no role in the daemon's key check.
    pub(crate) fn options(&self) -> Vec<String> {
        vec![
            format!("HostName={}", self.address),
            format!("HostKeyAlias={}", self.address),
            self.known_hosts.clone(),
            "GlobalKnownHostsFile=/dev/null".into(),
            "StrictHostKeyChecking=yes".into(),
            "UpdateHostKeys=no".into(),
            "CheckHostIP=no".into(),
            "VerifyHostKeyDNS=no".into(),
            "CanonicalizeHostname=no".into(),
            "KnownHostsCommand=none".into(),
            // The nc bridge copies bytes. It does not pass an open socket to ssh.
            "ProxyUseFdpass=no".into(),
            self.proxy.clone(),
        ]
    }

    /// OpenSSH resolves %C at connection time from the user's effective SSH settings. The pin scope ensures
    /// the connection also authenticated against the current advertised keys and uses the selected network path.
    pub(super) fn control_socket(&self, connection: super::SharedConnection) -> Option<PathBuf> {
        let purpose = match connection {
            super::SharedConnection::Supervisor => 't',
            super::SharedConnection::Provisioning => 'q',
        };
        let name = format!("{purpose}{}%C", self.socket_scope);
        super::control_socket_named(&self.control_dir, &name, super::MAX_SOCKET_PATH)
    }
}

/// Publish the verified SSH pins and socket record together, after any retirement of this exact destination.
/// The gate begins here so the Tailscale status request can run while the old SSH masters are closing.
async fn publish_destination_files(
    state: &Path,
    runtime: &Path,
    destination: &str,
    path: PathBuf,
    contents: String,
) -> anyhow::Result<PathBuf> {
    let files = lock_destination_files(known_hosts_dir(state, destination)?).await;
    let (state, runtime, destination) =
        (state.to_owned(), runtime.to_owned(), destination.to_owned());
    tokio::task::spawn_blocking(move || {
        // Cancelling the preparing future cannot stop this blocking write once it has started.
        let _files = files;
        write_private_file(&path, &contents).context("Could not publish Tailscale host keys")?;
        control_directory(&state, &runtime, &destination)
    })
    .await
    .context("Preparing the Tailscale host keys did not complete")?
}

/// A 96-bit suffix keeps per-pin sharing paths short while distinguishing independently prepared key sets.
fn short_digest<'a>(fields: impl IntoIterator<Item = &'a [u8]>) -> String {
    let mut hash = Sha256::new();
    for field in fields {
        hash.update((field.len() as u64).to_be_bytes());
        hash.update(field);
    }
    URL_SAFE_NO_PAD.encode(&hash.finalize()[..12])
}

/// Compute the pre-upgrade rendezvous for this destination only. New connections never create it.
fn legacy_control_directory(
    state: &Path,
    runtime: &Path,
    destination: &str,
) -> anyhow::Result<PathBuf> {
    let state = state
        .canonicalize()
        .context("Could not resolve Farhelm's state directory")?;
    // SAFETY: geteuid takes no arguments and reports the effective Unix uid of this process.
    let uid = unsafe { libc::geteuid() };
    let scope = short_digest([
        &uid.to_be_bytes()[..],
        state.as_os_str().as_bytes(),
        destination.as_bytes(),
    ]);
    Ok(runtime.join(format!("fhs-{scope}")))
}

/// Keep the OS-allocated private directory across ordinary helm restarts so earlier masters can still be retired.
/// The record holds only the basename. When the runtime directory is wiped, the next prepare allocates a new
/// directory and replaces the record. The caller serializes this with pin publication and cleanup.
fn control_directory(state: &Path, runtime: &Path, destination: &str) -> anyhow::Result<PathBuf> {
    let record = known_hosts_dir(state, destination)?.join(CONTROL_DIR_RECORD);
    if let Some(path) = recorded_control_directory(&record, runtime)? {
        return Ok(path);
    }
    let dir = tempfile::Builder::new()
        .prefix(CONTROL_DIR_PREFIX)
        .rand_bytes(CONTROL_DIR_RANDOM_BYTES)
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in(runtime)
        .context("Could not allocate Farhelm's private Tailscale socket directory")?;
    require_private_control_directory(dir.path(), &dir.path().symlink_metadata()?)?;
    let basename = dir
        .path()
        .file_name()
        .and_then(OsStr::to_str)
        .context("Tailscale socket directory basename must be UTF-8")?;
    write_private_file(&record, basename)
        .context("Could not record Farhelm's Tailscale socket directory")?;
    // Leave cleanup with retirement once the basename is published. Until then TempDir owns failed allocations.
    Ok(dir.keep())
}

/// Treat stale or malformed records as absent. The record cannot introduce a path outside the runtime root,
/// name a pre-upgrade directory, or ask SSH to use a directory we would refuse in the ordinary preparation path.
fn recorded_control_directory(record: &Path, runtime: &Path) -> anyhow::Result<Option<PathBuf>> {
    let metadata = match record.symlink_metadata() {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error).context("inspecting the Tailscale socket directory record");
        }
    };
    if !metadata.is_file() || metadata.len() != CONTROL_DIR_BASENAME_LEN as u64 {
        return Ok(None);
    }
    let mut basename = Vec::new();
    let read = fs::File::open(record).and_then(|file| {
        file.take(CONTROL_DIR_BASENAME_LEN as u64 + 1)
            .read_to_end(&mut basename)
    });
    if let Err(error) = read {
        if matches!(
            error.kind(),
            std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied
        ) {
            return Ok(None);
        }
        return Err(error).context("reading the Tailscale socket directory record");
    }
    let Some(path) = std::str::from_utf8(&basename)
        .ok()
        .filter(|name| {
            name.len() == CONTROL_DIR_BASENAME_LEN
                && name
                    .strip_prefix(CONTROL_DIR_PREFIX)
                    .is_some_and(|suffix| suffix.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        })
        .map(|name| runtime.join(name))
    else {
        return Ok(None);
    };
    Ok(is_private_control_directory(&path).then_some(path))
}

/// Inspect the directory itself. A symlink to a directory with the right owner and mode is still a foreign route.
fn is_private_control_directory(path: &Path) -> bool {
    path.symlink_metadata()
        .is_ok_and(|metadata| require_private_control_directory(path, &metadata).is_ok())
}

fn require_private_control_directory(
    path: &Path,
    metadata: &std::fs::Metadata,
) -> anyhow::Result<()> {
    // SAFETY: geteuid takes no arguments and reports the effective Unix uid of this process.
    let uid = unsafe { libc::geteuid() };
    ensure!(
        metadata.is_dir() && metadata.uid() == uid && metadata.mode() & 0o777 == 0o700,
        "Farhelm's Tailscale socket directory at {} must be private and owned by this account.",
        path.display(),
    );
    Ok(())
}

/// The exact directories inspected for this retirement, including empty ones. A failed exit leaves its socket
/// in place, so the directory can be removed only if the kernel confirms it is empty.
pub(crate) struct SharedSockets {
    pub(crate) paths: Vec<PathBuf>,
    directories: Vec<PathBuf>,
}

impl SharedSockets {
    /// Retire empty directories after asking their masters to exit. Keep an entry if it stopped being private.
    ///
    /// Callers park or replace the old route first. An empty directory can still be named by a prepared command.
    pub(crate) fn remove_empty_directories(self) {
        for directory in self.directories {
            if is_private_control_directory(&directory) {
                let _ = fs::remove_dir(directory);
            }
        }
    }
}

/// Find published mux sockets without asking the daemon for its current address or keys. That lookup could miss
/// masters from earlier generations, and scanning the runtime root could pick up another destination's masters.
pub(crate) fn shared_sockets(state: &Path, destination: &str) -> anyhow::Result<SharedSockets> {
    shared_sockets_at(state, Path::new("/tmp"), destination)
}

fn shared_sockets_at(
    state: &Path,
    runtime: &Path,
    destination: &str,
) -> anyhow::Result<SharedSockets> {
    let record = known_hosts_dir(state, destination)?.join(CONTROL_DIR_RECORD);
    let recorded = match recorded_control_directory(&record, runtime) {
        Ok(recorded) => recorded,
        Err(error) => {
            tracing::warn!(%error, "could not read the Tailscale socket directory record");
            None
        }
    };
    let legacy = legacy_control_directory(state, runtime, destination)?;
    let mut shared = SharedSockets {
        paths: Vec::new(),
        directories: Vec::new(),
    };
    for directory in recorded.into_iter().chain(Some(legacy)) {
        if !is_private_control_directory(&directory) {
            continue;
        }
        match sockets_in(&directory) {
            Ok(sockets) => {
                shared.paths.extend(sockets);
                shared.directories.push(directory);
            }
            Err(error) => tracing::warn!(%error, "could not inspect a Tailscale socket directory"),
        }
    }
    Ok(shared)
}

fn sockets_in(directory: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut sockets = Vec::new();
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name();
        // One purpose byte, a 96-bit base64url pin scope and OpenSSH's
        // 40-character %C digest. The longer temporary bind names stay out.
        if let [b't' | b'q', rest @ ..] = name.as_bytes()
            && rest.len() == 16 + super::EXPANDED_TOKEN
            && rest[..16]
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(byte))
            && rest[16..].iter().all(u8::is_ascii_hexdigit)
            && entry.file_type()?.is_socket()
        {
            sockets.push(entry.path());
        }
    }
    Ok(sockets)
}

/// The local `status --json` request, always in CLI mode ([`TAILSCALE_CLI_MODE_ENV`]) whatever the helm inherited, so
/// the app-bundle fallback answers the same way the `tailscale` wrapper does (R-8NGCK). It is separate from
/// [`TailscaleSshAccess::prepare_with`] so a test can see that the variable is set on the child explicitly, rather than
/// passed through from the test's own environment.
fn status_command(program: &Path) -> tokio::process::Command {
    let mut command = tokio::process::Command::new(program);
    command
        .args(STATUS_ARGS)
        .env(TAILSCALE_CLI_MODE_ENV, "1")
        .stdin(Stdio::null())
        .kill_on_drop(true);
    command
}

/// Resolve the peer before dropping the command observation. A stopped daemon or a missing key is
/// also a failure at this step. Once we have the pins, errors publishing them are local file errors.
async fn resolve_peer(
    program: &Path,
    host: &str,
) -> anyhow::Result<(String, IpAddr, String, Option<bool>)> {
    use tokio::io::AsyncReadExt as _;

    // Keep what we observed if a wrapper prints an error and stalls, or exits leaving a pipe open.
    // Command::output would throw both streams and the exit status away on timeout.
    let (mut stdout, mut stderr, mut exit) = (Vec::new(), Vec::new(), None);
    let run = async {
        let mut child = status_command(program)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut out = child.stdout.take().expect("piped stdout");
        let mut err = child.stderr.take().expect("piped stderr");
        tokio::try_join!(
            out.read_to_end(&mut stdout),
            err.read_to_end(&mut stderr),
            async {
                exit = Some(child.wait().await?);
                Ok(())
            }
        )?;
        Ok::<_, std::io::Error>(())
    };
    let result = tokio::time::timeout(STATUS_TIMEOUT, run).await;
    let mut unparsed_stdout = Some(stdout.as_slice());
    let resolve = || {
        result
            .context("Tailscale took too long to answer. Check that it is running and retry.")?
            .context("Could not run the local Tailscale command")?;
        let success = exit.is_some_and(|status| status.success());
        // Some non-running states still emit JSON and return nonzero. Preserve the daemon
        // verdict. A deserializer error can quote values from the status, so never relay it.
        let status: Status = serde_json::from_slice(&stdout).map_err(|_| {
            if success {
                anyhow!("Could not read the local Tailscale status")
            } else {
                anyhow!("Could not read Tailscale status. Start Tailscale and retry.")
            }
        })?;
        // From here on stdout is entirely status data. Only the validation error
        // explains why a successful command can still leave us unable to connect.
        unparsed_stdout = None;
        ensure!(
            status.backend_state == "Running",
            "Tailscale is not running. Start Tailscale and retry."
        );
        ensure!(
            success,
            "Could not read Tailscale status. Check that it is running and retry."
        );
        let (address, keys, online) = status.resolve(host)?;
        let proxy = if status.tun {
            "ProxyCommand=none".into()
        } else {
            proxy_option(program)?
        };
        Ok((key_lines(address, keys)?, address, proxy, online))
    };
    resolve().map_err(|error| status_failure(program, exit, &stderr, unparsed_stdout, error))
}

/// Only the host connection uses the private evidence. Setup and logs still format the public
/// reason, including the existing advice for a missing node or advertised key.
fn status_failure(
    program: &Path,
    exit: Option<ExitStatus>,
    stderr: &[u8],
    unparsed_stdout: Option<&[u8]>,
    reason: anyhow::Error,
) -> anyhow::Error {
    let stderr = outside_status(stderr);
    let stdout = unparsed_stdout.map(outside_status).unwrap_or_default();
    let failure = CommandFailure::new(
        "Reading Tailscale status",
        false,
        program.as_os_str(),
        &STATUS_ARGS.map(Into::into),
        exit,
        &stderr,
        &stdout,
    );
    let reason = format!("{reason:#}");
    // An unfamiliar wrapper error is more useful than a generic parse failure.
    // Keep the latter only if there's no error text to show.
    let failure = if exit.is_none()
        || unparsed_stdout.is_none()
        || (stderr.trim_ascii().is_empty() && stdout.trim_ascii().is_empty())
    {
        failure.with_cause(&reason)
    } else {
        failure
    };
    failure.with_message(reason).into()
}

/// A wrapper can print a diagnostic before or after the daemon's JSON. Keep the text on
/// either side, even on success. If the object is incomplete, omit the rest of the stream
/// since we cannot tell where the private data ends.
fn outside_status(mut bytes: &[u8]) -> Vec<u8> {
    // Keep bracketed log prefixes like "[daemon]" while excluding structured output.
    if bytes.trim_ascii_start().starts_with(b"[")
        && serde_json::from_slice::<serde::de::IgnoredAny>(bytes).is_ok()
    {
        return Vec::new();
    }
    let mut text = Vec::new();
    while let Some(start) = bytes.iter().position(|&byte| byte == b'{') {
        text.extend_from_slice(&bytes[..start]);
        // A literal placeholder in an error (e.g. `unknown {route}`) isn't a JSON object.
        let after = &bytes[start + 1..];
        if !matches!(after.trim_ascii_start().first(), Some(b'"' | b'}') | None) {
            text.push(b'{');
            bytes = after;
            continue;
        }
        let mut values = serde_json::Deserializer::from_slice(&bytes[start..])
            .into_iter::<serde::de::IgnoredAny>();
        let Some(Ok(_)) = values.next() else {
            return text;
        };
        bytes = &bytes[start + values.byte_offset()..];
    }
    text.extend_from_slice(bytes);
    text
}

/// Where a macOS install of the Tailscale app keeps its executable, in the order discovery tries them: the user's own
/// `~/Applications` before `/Applications`, the order Apple's application directory search uses (the user domain before
/// the local one).
///
/// `home` is the helm's `HOME`, taken as an `OsStr` so a non-UTF-8 home directory is kept byte for byte (R-039HR). An
/// unset, empty or relative `HOME` contributes nothing: a relative one would be resolved against whatever directory the
/// helm happens to run in, so only `/Applications` is tried then. The list is built on every platform so that tests on
/// Linux exercise it; only the macOS caller uses it (R-4B4CD).
fn macos_app_fallbacks(home: Option<&OsStr>) -> Vec<PathBuf> {
    const BUNDLE_EXECUTABLE: &str = "Applications/Tailscale.app/Contents/MacOS/Tailscale";
    let user = home
        .map(Path::new)
        .filter(|home| home.is_absolute())
        .map(|home| home.join(BUNDLE_EXECUTABLE));
    user.into_iter()
        .chain([Path::new("/").join(BUNDLE_EXECUTABLE)])
        .collect()
}

/// PATH wins over the app-bundle fallbacks, which are tried in the order given; the first executable found, made
/// absolute, also supplies the proxy command.
fn find_program(path: Option<&OsStr>, fallbacks: &[PathBuf]) -> anyhow::Result<PathBuf> {
    let found = path
        .into_iter()
        .flat_map(std::env::split_paths)
        .map(|dir| dir.join("tailscale"))
        .chain(fallbacks.iter().cloned())
        .find(|path| is_executable(path))
        .context("Tailscale was not found. Install Tailscale or add its CLI to PATH.")?;
    std::path::absolute(&found).context("Could not resolve the local Tailscale executable")
}

/// Whether `path` is a regular file the helm itself may execute, asked of the kernel (`faccessat` with the effective
/// ids, which also sees ACLs) because that is the check the Tailscale child's `execve` will face.
///
/// Any execute bit alone is not enough: a file of the user's own with mode 0641 has one, but not for its owner. Taking
/// it would end discovery on a file that cannot run, so a user's broken `~/Applications` copy would hide a working
/// `/Applications` one (or a later PATH entry). The terminal host's `PATH` search makes the same check for the same
/// reason.
fn is_executable(path: &Path) -> bool {
    let Ok(c_path) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: faccessat with a valid NUL-terminated path and no out data.
    let executable = unsafe {
        libc::faccessat(
            libc::AT_FDCWD,
            c_path.as_ptr(),
            libc::X_OK,
            libc::AT_EACCESS,
        )
    } == 0;
    executable && path.metadata().is_ok_and(|meta| meta.is_file())
}

/// Keep the address format guidance when registration or an edit refuses an otherwise usable SSH destination.
#[derive(Debug, thiserror::Error)]
#[error(
    "Tailscale mode needs a node name, full Tailscale DNS name, or IP address. \
     An SSH login is optional (login@address)."
)]
pub(crate) struct InvalidTailscaleDestination;

/// The destination can be a Tailscale IP or a DNS name, optionally prefixed by a login. A port comes from ssh config.
pub(crate) fn destination_host(destination: &str) -> anyhow::Result<&str> {
    let (user, host) = destination
        .split_once('@')
        .map_or((None, destination), |(user, host)| (Some(user), host));
    let host_name = host.strip_suffix('.').unwrap_or(host);
    let dns_name = host_name.len() <= 253
        && host_name.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        });
    ensure!(
        user.is_none_or(|user| {
            !user.is_empty()
                && !user.starts_with('-')
                && user
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_.-+".contains(&byte))
        }) && (host.parse::<IpAddr>().is_ok() || dns_name),
        InvalidTailscaleDestination
    );
    Ok(host)
}

/// Go's status response represents unavailable peers and lists as JSON null.
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Status {
    backend_state: String,
    #[serde(rename = "TUN")]
    tun: bool,
    #[serde(rename = "Self")]
    local: Option<Peer>,
    peer: Option<BTreeMap<String, Peer>>,
    current_tailnet: Option<Tailnet>,
    #[serde(rename = "MagicDNSSuffix")]
    suffix: Option<String>,
}

/// Only the naming domain is relevant to a short lookup. The display name may differ.
#[derive(Deserialize)]
struct Tailnet {
    #[serde(rename = "MagicDNSSuffix")]
    suffix: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Peer {
    #[serde(default)]
    online: Option<bool>,
    #[serde(default)]
    sharee_node: bool,
    host_name: String,
    #[serde(rename = "DNSName")]
    dns_name: String,
    #[serde(rename = "TailscaleIPs")]
    addresses: Option<Vec<IpAddr>>,
    #[serde(rename = "sshHostKeys", alias = "SSH_HostKeys")]
    keys: Option<Vec<String>>,
}

impl Status {
    /// Prefer the current field to its deprecated top-level spelling. On older clients we can
    /// still infer the suffix from Self, but a peer's name says nothing about our own tailnet.
    fn local_suffix(&self) -> Option<&str> {
        [
            self.current_tailnet
                .as_ref()
                .and_then(|t| t.suffix.as_deref()),
            self.suffix.as_deref(),
            self.local
                .as_ref()
                .and_then(Peer::assigned_name)
                .map(|(_, suffix)| suffix),
        ]
        .into_iter()
        .flatten()
        .map(|s| s.trim_matches('.'))
        .find(|s| !s.is_empty())
    }

    /// Self is a possible destination and also counts when deciding whether this network assigns names.
    fn peers(&self) -> impl Iterator<Item = &Peer> {
        self.local
            .iter()
            .chain(self.peer.iter().flat_map(BTreeMap::values))
    }

    /// The chosen peer supplies both the address and the keys. Decide whether the user gave
    /// an explicit address before matching anything, so even a single-label DNSName in status
    /// can't turn a short name into an exact match outside the local tailnet (R-8NGCK).
    fn resolve(&self, host: &str) -> anyhow::Result<(IpAddr, &[String], Option<bool>)> {
        let name = host.trim_end_matches('.');
        let exact_ip = host.parse::<IpAddr>().ok();
        let suffix = self.local_suffix();
        let peer = if exact_ip.is_none() && !name.contains('.') {
            self.resolve_short(name, suffix)?
        } else {
            let mut matches = self.peers().filter(|peer| match exact_ip {
                Some(ip) => peer
                    .addresses
                    .as_deref()
                    .is_some_and(|ips| ips.contains(&ip)),
                None => peer
                    .dns_name
                    .trim_end_matches('.')
                    .eq_ignore_ascii_case(name),
            });
            match (matches.next(), matches.next()) {
                (Some(peer), None) => peer,
                (None, None) => {
                    let old_name = name
                        .split_once('.')
                        .filter(|(_, tail)| {
                            exact_ip.is_none()
                                && suffix.is_some_and(|s| s.eq_ignore_ascii_case(tail))
                        })
                        .map(|(label, _)| label);
                    return Err(self.unmatched(old_name, suffix, &[]));
                }
                _ => bail!(
                    "More than one Tailscale node matches this destination. Enter its Tailscale IP."
                ),
            }
        };
        let keys = peer
            .keys
            .as_deref()
            .filter(|keys| !keys.is_empty())
            .context("Tailscale does not advertise SSH host keys for that node.")?;
        let addresses = peer.addresses.as_deref().unwrap_or_default();
        let address = exact_ip
            .or_else(|| addresses.iter().copied().find(IpAddr::is_ipv4))
            .or_else(|| addresses.first().copied())
            .context("Tailscale does not advertise a network address for that node.")?;
        Ok((address, keys, peer.online))
    }

    /// A machine can report any hostname. Only consider it for a connection if there are
    /// no assigned names anywhere in this status. Otherwise it's a hint at most.
    fn resolve_short(&self, name: &str, suffix: Option<&str>) -> anyhow::Result<&Peer> {
        let assigned = self.peers().any(|peer| !peer.dns_name.is_empty());
        let (local, outside): (Vec<_>, Vec<_>) = self
            .peers()
            .filter(|peer| {
                if assigned {
                    peer.dns_name
                        .split('.')
                        .next()
                        .is_some_and(|label| label.eq_ignore_ascii_case(name))
                } else {
                    peer.host_name.eq_ignore_ascii_case(name)
                }
            })
            .partition(|peer| peer.is_local(suffix));

        // Some status responses have DNSName values but no domain on any machine.
        // Even a populated suffix can't establish membership for a bare label.
        if assigned && (suffix.is_none() || !self.peers().any(|p| p.assigned_name().is_some())) {
            // Without a known suffix, only nameless peers can supply an unverified hint.
            let reported = self.reported_hints(Some(name), None, !outside.is_empty());
            bail!(
                "Farhelm can't tell which machines belong to your tailnet. Check Tailscale's machine list or run `tailscale status` and enter the full Tailscale name or IP.{reported}{}",
                candidates(
                    "Matches",
                    outside.into_iter().filter_map(Peer::display_address),
                    if reported.is_empty() { 253 } else { 128 }
                )
            );
        }
        match local.as_slice() {
            [peer] => Ok(*peer),
            [] if !assigned && !outside.is_empty() => bail!(
                "Short names only work in your own tailnet. Check Tailscale's machine list or run `tailscale status` and enter the Tailscale IP.{}",
                candidates(
                    "Outside your tailnet",
                    outside.into_iter().filter_map(Peer::display_ip),
                    253
                )
            ),
            [] => Err(self.unmatched(Some(name), suffix, &outside)),
            _ => bail!(
                "More than one Tailscale node has that name. Check Tailscale's machine list or run `tailscale status` and enter the machine's Tailscale IP.{}",
                candidates(
                    "Matches",
                    local.iter().filter_map(|peer| peer.display_ip()),
                    253
                )
            ),
        }
    }

    /// Keep reported hostnames out of selection even when there's only one suggestion.
    /// Give the instructions first, since escaping an unusual name can push the end of
    /// the list past the host manager's diagnostic limit (R-GZX6D).
    fn reported_hints(
        &self,
        old_name: Option<&str>,
        suffix: Option<&str>,
        another_list: bool,
    ) -> String {
        let hints = self
            .peers()
            .filter(|peer| {
                old_name.is_some_and(|name| peer.host_name.eq_ignore_ascii_case(name))
                    && peer.is_local(suffix)
            })
            .filter_map(Peer::display_address);
        // Budget for two full DNS names or four shorter excerpts. A nameless peer
        // with no IP takes no space, so it shouldn't shorten the other list.
        candidates(
            "Machines reporting that hostname (unverified — check in Tailscale before changing the address)",
            hints,
            if another_list { 128 } else { 253 },
        )
    }

    /// Show both leads when another tailnet has the old name and a local machine still reports it.
    fn unmatched(
        &self,
        old_name: Option<&str>,
        suffix: Option<&str>,
        outside: &[&Peer],
    ) -> anyhow::Error {
        let reported = self.reported_hints(old_name, suffix, !outside.is_empty());
        let mut message = if outside.is_empty() {
            "No Tailscale node matches this destination. Check Tailscale's machine list or run `tailscale status` to find the machine's Tailscale name or IP."
        } else {
            "Short names only work in your own tailnet. Check Tailscale's machine list or run `tailscale status` and enter the full Tailscale name or IP."
        }.to_owned();
        message.push_str(&reported);
        message.push_str(&candidates(
            "Outside your tailnet",
            outside.iter().filter_map(|peer| peer.display_address()),
            if reported.is_empty() { 253 } else { 128 },
        ));
        anyhow!(message)
    }
}

impl Peer {
    /// Compare the entire suffix after the first label. A common DNS parent isn't enough.
    fn assigned_name(&self) -> Option<(&str, &str)> {
        self.dns_name.trim_end_matches('.').split_once('.')
    }

    /// ShareeNode identifies a peer we shared a machine with. In the other direction,
    /// a machine shared with us keeps its own tailnet's suffix. For nameless peers the
    /// flag is the only signal available, including when considering replacement hints.
    fn is_local(&self, suffix: Option<&str>) -> bool {
        !self.sharee_node
            && (self.dns_name.is_empty()
                || self
                    .assigned_name()
                    .is_some_and(|(_, tail)| suffix.is_some_and(|s| s.eq_ignore_ascii_case(tail))))
    }

    /// Don't suggest the reported hostname itself. It would send the user back to the same refusal.
    fn display_address(&self) -> Option<String> {
        if self.assigned_name().is_some() {
            Some(self.dns_name.trim_end_matches('.').to_ascii_lowercase())
        } else {
            self.display_ip()
        }
    }

    /// A duplicate assigned name can't disambiguate its owners, but an IP can.
    fn display_ip(&self) -> Option<String> {
        self.addresses.as_ref()?.first().map(ToString::to_string)
    }
}

/// Count distinct addresses before cutting or escaping them. Two peers with the same
/// address still count separately when deciding whether a name is ambiguous.
fn candidates(label: &str, addresses: impl Iterator<Item = String>, cap: usize) -> String {
    let addresses: BTreeSet<_> = addresses.collect();
    if addresses.is_empty() {
        return String::new();
    }
    let shown = addresses
        .iter()
        .take(2)
        .map(|address| crate::manager::peer_text_capped(address, cap))
        .collect::<Vec<_>>()
        .join(", ");
    let mut list = format!(" {label}: {shown}");
    if addresses.len() > 2 {
        list.push_str(&format!(" and {} more", addresses.len() - 2));
    }
    list.push('.');
    list
}

/// Keep the private key files for a single destination together, including earlier prepared snapshots.
pub(crate) fn known_hosts_dir(state: &Path, destination: &str) -> anyhow::Result<PathBuf> {
    let digest = URL_SAFE_NO_PAD.encode(Sha256::digest(destination.as_bytes()));
    Ok(std::path::absolute(state)?.join("tailscale").join(digest))
}

/// Discard private pin generations after the registry can no longer start new dials for this destination.
/// Keep the basename while verified socket storage survives so later retirement can reach masters left by a failed exit.
/// The caller holds the destination gate until the cleanup finishes.
pub(crate) async fn forget_keys(files: DestinationFiles) -> anyhow::Result<()> {
    tokio::task::spawn_blocking(move || {
        let DestinationFiles { directory, _gate } = files;
        forget_keys_at(&directory, Path::new("/tmp"))
    })
    .await
    .context("Tailscale key cleanup did not finish")?
}

/// The runtime root is passed by the caller so tests can own the entire lifetime of the socket directory.
fn forget_keys_at(directory: &Path, runtime: &Path) -> anyhow::Result<()> {
    let record = directory.join(CONTROL_DIR_RECORD);
    let remaining = recorded_control_directory(&record, runtime)?.is_some_and(|path| {
        // The master can acknowledge exit before unlinking its socket. Repeat the empty-directory cleanup
        // at the end of retirement, when the master has had time to remove it.
        let _ = fs::remove_dir(&path);
        is_private_control_directory(&path)
    });
    if remaining {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            if entry.file_name() != CONTROL_DIR_RECORD {
                fs::remove_file(entry.path())
                    .context("removing a private Tailscale SSH key snapshot")?;
            }
        }
        return Ok(());
    }
    match fs::remove_dir_all(directory) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).context("removing private Tailscale SSH keys"),
    }
}

/// Freeze the lookup's IP and keys in the name before any caller can launch ssh with this file. Concurrent
/// preparations can refresh the same destination without changing which set an already prepared command reads.
fn known_hosts_path(state: &Path, destination: &str, contents: &str) -> anyhow::Result<PathBuf> {
    Ok(known_hosts_dir(state, destination)?.join(URL_SAFE_NO_PAD.encode(Sha256::digest(contents))))
}

/// The known_hosts grammar has separate host and key fields. Emit just the advertised key type and base64 token.
fn key_lines(address: IpAddr, keys: &[String]) -> anyhow::Result<String> {
    let mut entries = Vec::with_capacity(keys.len());
    for key in keys {
        let mut words = key.split_ascii_whitespace();
        let kind = words.next().filter(|word| {
            ["ssh-", "ecdsa-", "sk-"]
                .iter()
                .any(|prefix| word.starts_with(prefix))
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"@._-".contains(&byte))
        });
        let blob = words.next().filter(|word| {
            word.bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"+/=".contains(&byte))
        });
        let (kind, blob) = kind
            .zip(blob)
            .filter(|_| !key.chars().any(char::is_control))
            .context("Tailscale advertised an invalid SSH host key.")?;
        entries.push(format!("{address} {kind} {blob}\n"));
    }
    // Order is immaterial to the pin. Canonical bytes let repeated lookups share the same file and master.
    entries.sort_unstable();
    entries.dedup();
    Ok(entries.concat())
}

/// Publish the complete destination record or key snapshot in one rename inside the private state directory.
fn write_private_file(path: &Path, contents: &str) -> anyhow::Result<()> {
    let parent = path
        .parent()
        .context("Tailscale destination file has no parent directory")?;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(parent)
        .context("Could not create Farhelm's Tailscale destination directory")?;
    let mut file = tempfile::NamedTempFile::new_in(parent)
        .context("Could not create Farhelm's private Tailscale file")?;
    file.as_file()
        .set_permissions(std::fs::Permissions::from_mode(0o600))
        .context("Could not restrict Farhelm's private Tailscale file")?;
    file.write_all(contents.as_bytes())
        .context("Could not write Farhelm's private Tailscale file")?;
    file.persist(path)
        .context("Could not replace Farhelm's private Tailscale file")?;
    Ok(())
}

/// The userspace-mode ProxyCommand: run `<program> nc %h %p` in CLI mode ([`TAILSCALE_CLI_MODE_ENV`]).
///
/// OpenSSH expands the percent tokens, prepends `exec `, and runs the result with `$SHELL -c` (`/bin/sh` when unset),
/// so the command has to mean the same thing to `sh`, `bash` and `zsh` (R-3EAYV). The variable is set by a fixed
/// `/bin/sh` script that receives the program, host and port as positional parameters, because each shorter form breaks
/// on something: `exec VAR=1 program` makes `exec` look for a program named `VAR=1`, and `/usr/bin/env VAR=1 program`
/// reads a program path containing `=` as another assignment (GNU and BSD `env` both do, even after `--`). Setting the
/// variable on the `ssh` process instead would mean every place that starts `ssh` doing it, and would hand it to
/// askpass helpers and to anything `SendEnv` forwards. Only an absolute path is run, so no wrapper is looked up on
/// PATH.
///
/// The program path stays one literal word: percent signs are doubled for OpenSSH's expansion, and the characters a
/// double-quoted shell word would interpret are escaped.
fn proxy_option(program: &Path) -> anyhow::Result<String> {
    let program = program
        .to_str()
        .context("The Tailscale executable path must be UTF-8")?;
    ensure!(
        !program.contains("${") && !program.chars().any(char::is_control),
        "The Tailscale executable path cannot be represented in OpenSSH's proxy command."
    );
    // Use a double-quoted shell word that also survives OpenSSH's preliminary quote check.
    let mut word = String::from("\"");
    for character in program.chars() {
        match character {
            '%' => word.push('%'),
            '\\' | '"' | '$' | '`' => word.push('\\'),
            _ => {}
        }
        word.push(character);
    }
    // `$1` to `$3` are expanded by the inner `/bin/sh`, not by the login shell: the script is single-quoted, and
    // OpenSSH only expands `%` tokens and `${...}`, neither of which the script contains.
    Ok(format!(
        "ProxyCommand=/bin/sh -c 'export {TAILSCALE_CLI_MODE_ENV}=1; exec \"$1\" nc \"$2\" \"$3\"' sh {word}\" %h %p"
    ))
}

#[cfg(test)]
pub(crate) use tests::failed_status;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ssh::{
        CONNECTION_OVERRIDES, SharedConnection, SshAccess, ssh_base_args, ssh_control_exit_args,
        ssh_sign_in_args,
    };

    // Two different nodes claim the same assigned name. Only their IPs distinguish them.
    const FIXTURE: &str = r#"{
        "TUN": true, "BackendState": "Running",
        "Self": {"HostName": "local", "DNSName": "local.tail.example.",
            "TailscaleIPs": ["100.100.12.33"]},
        "Peer": {
            "nodekey:dev": {"HostName": "dev", "DNSName": "dev.tail.example.",
                "TailscaleIPs": ["100.100.12.34", "fd7a:115c:a1e0::1"],
                "SSH_HostKeys": ["ssh-ed25519 AAAA"]},
            "nodekey:a": {"HostName": "builder", "DNSName": "build.tail.example.",
                "TailscaleIPs": ["100.100.12.35"], "sshHostKeys": ["ssh-ed25519 BBBB"]},
            "nodekey:b": {"HostName": "queue", "DNSName": "queue.tail.example.",
                "TailscaleIPs": ["100.100.12.36"], "sshHostKeys": []},
            "nodekey:c": {"HostName": "one", "DNSName": "race.tail.example.",
                "TailscaleIPs": ["100.100.12.37"], "sshHostKeys": ["ssh-ed25519 CCCC"]},
            "nodekey:d": {"HostName": "two", "DNSName": "race.tail.example.",
                "TailscaleIPs": ["100.100.12.38"], "sshHostKeys": ["ssh-ed25519 DDDD"]},
            "nodekey:e": {"HostName": "three", "DNSName": "guest.other.example.",
                "TailscaleIPs": ["100.100.12.39"], "sshHostKeys": ["ssh-ed25519 EEEE"]}
        }
    }"#;

    /// A status whose peers are `(HostName, DNSName, IP)`, each advertising a host key that names its IP, so a test can
    /// tell which node it was given. This machine reports `helm` and has `own_dns_name`.
    fn status_json(own_dns_name: &str, peers: &[(&str, &str, &str)]) -> serde_json::Value {
        let peers: serde_json::Map<String, serde_json::Value> = peers
            .iter()
            .map(|(host_name, dns_name, ip)| {
                (
                    format!("nodekey:{ip}"),
                    serde_json::json!({
                        "HostName": host_name, "DNSName": dns_name, "TailscaleIPs": [ip],
                        "sshHostKeys": [format!("ssh-ed25519 {ip}")],
                    }),
                )
            })
            .collect();
        serde_json::json!({
            "TUN": true, "BackendState": "Running",
            "Self": {"HostName": "helm", "DNSName": own_dns_name, "TailscaleIPs": ["100.100.1.1"]},
            "Peer": peers,
        })
    }

    /// Use the fields common to older clients. Only Self identifies the local tailnet here.
    fn status_of(own_dns_name: &str, peers: &[(&str, &str, &str)]) -> Status {
        serde_json::from_value(status_json(own_dns_name, peers)).unwrap()
    }

    /// Spec (R-8NGCK): a short name finds the node Tailscale assigned it to. A node that only reports the name is never
    /// found by it and never makes it ambiguous, whether Tailscale lists it under another DNS name or under none.
    ///
    /// Why: a machine chooses the hostname it reports, and the node chosen here supplies the SSH host keys Farhelm
    /// trusts. Any other machine in the tailnet could otherwise block the host or receive its sign-in answers.
    #[farhelm_testtrace::test]
    fn a_self_reported_name_never_competes_with_an_assigned_one() {
        let real = ("box", "dev.tail.example.", "100.100.2.1");
        let renamed = ("dev", "impostor.tail.example.", "100.100.2.2");
        let unnamed = ("DEV", "", "100.100.2.3");
        for others in [vec![renamed], vec![unnamed], vec![renamed, unnamed]] {
            let mut peers = others.clone();
            peers.push(real);
            let status = status_of("helm.tail.example.", &peers);
            let (address, keys, _) = status.resolve("dev").unwrap();
            assert_eq!(address, real.2.parse::<IpAddr>().unwrap(), "{others:?}");
            assert_eq!(keys, [format!("ssh-ed25519 {}", real.2)]);

            // Without the real node, the name belongs to nobody. This machine's own DNS name alone shows that the
            // control server assigns names, so the nameless node's report still does not count.
            let status = status_of("helm.tail.example.", &others);
            let error = status.resolve("dev").unwrap_err().to_string();
            assert!(error.contains("No Tailscale node"), "{others:?}: {error}");
        }
    }

    /// Spec (R-8NGCK): when Tailscale lists no DNS name for any node, this machine included, only local
    /// nodes compete by reported hostname. A ShareeNode still needs an explicit IP.
    ///
    /// Why: a control server without MagicDNS assigns no names at all. Requiring one there would cut off hosts that
    /// connect by name today and gain nothing, since no assigned name exists to protect.
    #[farhelm_testtrace::test]
    fn a_reported_name_works_where_no_node_has_an_assigned_one() {
        let mut json = status_json(
            "",
            &[
                ("dev", "", "100.100.3.1"),
                ("twin", "", "100.100.3.2"),
                ("twin", "", "100.100.3.3"),
                ("dev", "", "100.100.3.4"),
                ("away", "", "100.100.3.5"),
            ],
        );
        json["Peer"]["nodekey:100.100.3.4"]["ShareeNode"] = true.into();
        json["Peer"]["nodekey:100.100.3.5"]["ShareeNode"] = true.into();
        let status: Status = serde_json::from_value(json).unwrap();
        let (address, ..) = status.resolve("Dev").unwrap();
        assert_eq!(address, "100.100.3.1".parse::<IpAddr>().unwrap());
        let error = status.resolve("twin").unwrap_err().to_string();
        assert!(error.contains("More than one Tailscale node"), "{error}");
        assert!(error.contains("100.100.3.2"), "{error}");
        assert!(error.contains("100.100.3.3"), "{error}");
        let error = status.resolve("away").unwrap_err().to_string();
        assert!(
            error.contains("Tailscale IP") && error.contains("100.100.3.5"),
            "{error}"
        );
        assert_eq!(
            status.resolve("100.100.3.5").unwrap().1,
            ["ssh-ed25519 100.100.3.5"]
        );
        let error = status.resolve("absent").unwrap_err().to_string();
        assert!(error.contains("tailscale status"), "{error}");
    }

    /// A disagreeing legacy suffix or Self name must never redirect SSH to another machine. A flagged peer
    /// can't compete even when its suffix looks local (R-8NGCK).
    #[farhelm_testtrace::test]
    fn short_names_use_the_first_available_local_suffix() {
        let mut json = status_json(
            "helm.self.example.",
            &[
                ("a", "dev.current.example.", "100.100.4.1"),
                ("b", "dev.legacy.example.", "100.100.4.2"),
                ("c", "dev.self.example.", "100.100.4.3"),
                ("d", "dev.current.example.", "100.100.4.4"),
                ("e", "dev.sub.current.example.", "100.100.4.5"),
            ],
        );
        json["Peer"]["nodekey:100.100.4.4"]["ShareeNode"] = true.into();
        for (current, legacy, ip) in [
            (
                serde_json::json!({"MagicDNSSuffix": ".CURRENT.example."}),
                "legacy.example",
                "100.100.4.1",
            ),
            (serde_json::Value::Null, ".LEGACY.example.", "100.100.4.2"),
            (
                serde_json::json!({"MagicDNSSuffix": "."}),
                "",
                "100.100.4.3",
            ),
        ] {
            json["CurrentTailnet"] = current;
            json["MagicDNSSuffix"] = legacy.into();
            let status: Status = serde_json::from_value(json.clone()).unwrap();
            let (address, keys, _) = status.resolve("DEV.").unwrap();
            assert_eq!(address, ip.parse::<IpAddr>().unwrap());
            assert_eq!(keys, [format!("ssh-ed25519 {ip}")]);
        }
    }

    /// One outside peer is enough to redirect a login. Even a unique match needs the full name or IP,
    /// and each address in the refusal must lead to the corresponding peer (R-8NGCK).
    #[farhelm_testtrace::test]
    fn outside_machines_require_an_explicit_address() {
        let peers = [
            ("a", "guest.a.example", "100.100.5.1"),
            ("b", "guest.b.example", "100.100.5.2"),
        ];
        for outside in [&peers[..1], &peers[..]] {
            let status = status_of("helm.tail.example.", outside);
            let error = status.resolve("guest").unwrap_err().to_string();
            assert!(
                error.contains("tailnet") && error.contains("full") && error.contains("IP"),
                "{error}"
            );
            for &(_, dns, ip) in outside {
                assert!(error.contains(dns), "{error}");
                for host in [dns, ip] {
                    let (address, keys, _) = status.resolve(host).unwrap();
                    assert_eq!(address, ip.parse::<IpAddr>().unwrap());
                    assert_eq!(keys, [format!("ssh-ed25519 {ip}")]);
                }
            }
        }
    }

    /// An assigned name on a peer tells us nothing about which tailnet is ours. Even a short name with
    /// no match needs the explanation, and a reported name isn't evidence of ownership (R-8NGCK).
    #[farhelm_testtrace::test]
    fn an_unknown_tailnet_refuses_every_short_name() {
        // Even a literal DNSName match isn't a qualified name.
        let mut json = status_json("helm", &[("old", "dev.", "100.100.6.1")]);
        for suffix in ["", "helm"] {
            json["MagicDNSSuffix"] = suffix.into();
            let bare: Status = serde_json::from_value(json.clone()).unwrap();
            let error = bare.resolve("dev").unwrap_err().to_string();
            assert!(
                error.contains("tailnet") && error.contains("100.100.6.1"),
                "{error}"
            );
        }
        // An unknown suffix rules out suggesting the named peer by its report.
        // A nameless peer can still supply an IP to check, never a connection.
        let mut json = status_json(
            "",
            &[
                ("old", "dev.tail.example.", "100.100.6.1"),
                ("old", "", "100.100.6.2"),
                ("old", "", "100.100.6.3"),
            ],
        );
        json["Peer"]["nodekey:100.100.6.3"]["ShareeNode"] = true.into();
        let status: Status = serde_json::from_value(json).unwrap();
        for host in ["dev", "old", "absent"] {
            let error = status.resolve(host).unwrap_err().to_string();
            assert!(
                error.contains("tailnet") && error.contains("full") && error.contains("IP"),
                "{error}"
            );
            assert_eq!(error.contains("dev.tail.example"), host == "dev", "{error}");
            assert_eq!(error.contains("100.100.6.2"), host == "old", "{error}");
            assert_eq!(error.contains("unverified"), host == "old", "{error}");
            assert!(!error.contains("100.100.6.3"), "{error}");
        }
        for host in ["dev.tail.example", "100.100.6.1"] {
            assert_eq!(status.resolve(host).unwrap().1, ["ssh-ed25519 100.100.6.1"]);
        }
    }

    /// A peer chooses its own hostname. It must neither get a connection by reporting an old name
    /// nor advertise itself across tailnets in the instructions for fixing that name (R-8NGCK).
    #[farhelm_testtrace::test]
    fn reported_names_only_suggest_local_addresses() {
        let mut json = status_json(
            "helm.tail.example.",
            &[
                ("old", "foreign.other.example.", "100.100.7.1"),
                ("old", "flagged.tail.example.", "100.100.7.2"),
                ("old", "", "100.100.7.3"),
                ("OLD", "new.tail.example.", "100.100.7.4"),
                ("old", "", "100.100.7.5"),
                ("old", "", "100.100.7.6"),
                ("100.100.7.9", "unrelated.tail.example.", "100.100.7.7"),
            ],
        );
        json["Peer"]["nodekey:100.100.7.2"]["ShareeNode"] = true.into();
        json["Peer"]["nodekey:100.100.7.3"]["TailscaleIPs"] = serde_json::Value::Null;
        json["Peer"]["nodekey:100.100.7.6"]["ShareeNode"] = true.into();
        let status: Status = serde_json::from_value(json).unwrap();
        for host in ["old", "Old.TAIL.example."] {
            let error = status.resolve(host).unwrap_err().to_string();
            for hint in [
                "tailscale status",
                "check",
                "report",
                "new.tail.example",
                "100.100.7.5",
            ] {
                assert!(error.to_ascii_lowercase().contains(hint), "{host}: {error}");
            }
            for excluded in [
                "foreign.other.example",
                "flagged.tail.example",
                "100.100.7.6",
                " more",
            ] {
                assert!(!error.contains(excluded), "{host}: {error}");
            }
        }
        for host in ["old.other.example", "old.sub.tail.example", "100.100.7.9"] {
            let error = status.resolve(host).unwrap_err().to_string();
            assert!(error.contains("tailscale status"), "{host}: {error}");
            assert!(
                !error.contains("tail.example") && !error.contains("100.100.7.5"),
                "{host}: {error}"
            );
        }
    }

    /// A shared peer may have the local machine's old name. Both leads must survive the manager's
    /// 1024-byte limit, even with two addresses on each side (R-8NGCK, R-GZX6D).
    #[farhelm_testtrace::test]
    fn a_shared_name_does_not_hide_a_local_hint() {
        let peers = [
            ("a", "dev.a.example", "100.100.8.1"),
            ("b", "dev.b.example", "100.100.8.2"),
            ("dev", "dev-1.tail.example", "100.100.8.3"),
            ("dev", "dev-2.tail.example", "100.100.8.4"),
        ];
        let status = status_of("helm.tail.example.", &peers);
        let error = status.resolve("dev").unwrap_err().to_string();
        assert!(error.len() <= 1024, "{error}");
        assert!(
            error.contains("tailnet") && error.to_ascii_lowercase().contains("report"),
            "{error}"
        );
        for (_, dns, _) in peers {
            assert!(error.contains(dns), "{error}");
        }
    }

    /// A malformed status can put controls and oversized strings in an address. A cut in a multibyte
    /// character must be safe and visible, so the user can tell the address is incomplete (R-H3RQE).
    #[farhelm_testtrace::test]
    fn candidates_are_escaped_and_marked_when_cut() {
        let dns = format!("dev.\n\x1b{}.end.example", "界".repeat(100));
        let status = status_of("helm.tail.example.", &[("a", &dns, "100.100.9.1")]);
        let error = status.resolve("dev").unwrap_err().to_string();
        assert!(
            error.contains(r"dev.\n\u{1b}") && error.contains("(truncated)"),
            "{error}"
        );
        assert!(
            !error.contains(['\n', '\x1b']) && !error.contains("end.example"),
            "{error}"
        );
    }

    /// A short name matches an assigned DNS prefix, while an explicit IPv6 address stays IPv6.
    #[farhelm_testtrace::test]
    fn finds_peers_by_ip_and_name() {
        let status: Status = serde_json::from_str(FIXTURE).unwrap();
        for (host, ip, key) in [
            ("DEV", "100.100.12.34", "ssh-ed25519 AAAA"),
            ("DeV.Tail.Example.", "100.100.12.34", "ssh-ed25519 AAAA"),
            ("fd7a:115c:a1e0::1", "fd7a:115c:a1e0::1", "ssh-ed25519 AAAA"),
            ("100.100.12.35", "100.100.12.35", "ssh-ed25519 BBBB"),
            ("build.tail.example", "100.100.12.35", "ssh-ed25519 BBBB"),
            ("build", "100.100.12.35", "ssh-ed25519 BBBB"),
        ] {
            let (actual, keys, _) = status.resolve(host).unwrap();
            assert_eq!(actual, ip.parse::<IpAddr>().unwrap());
            assert_eq!(keys, [key]);
        }
    }

    /// Ambiguity in either spelling and a missing key must leave access unprepared. Otherwise
    /// SSH could authenticate a machine the user didn't choose (R-FQ3VN).
    #[farhelm_testtrace::test]
    fn requires_one_node_with_a_key() {
        let status: Status = serde_json::from_str(FIXTURE).unwrap();
        for (host, message) in [
            ("race", "More than one Tailscale node"),
            ("race", "100.100.12.37"),
            ("race", "100.100.12.38"),
            ("race.tail.example", "More than one Tailscale node"),
            ("builder", "No Tailscale node"),
            ("100.100.12.33", "does not advertise SSH host keys"),
            ("queue.tail.example", "does not advertise SSH host keys"),
            ("unknown.tail.example", "No Tailscale node"),
        ] {
            assert!(
                status
                    .resolve(host)
                    .unwrap_err()
                    .to_string()
                    .contains(message)
            );
        }
        assert_eq!(
            destination_host("user@dev.tail.example").unwrap(),
            "dev.tail.example"
        );
        assert_eq!(
            destination_host("user@fd7a:115c:a1e0::1").unwrap(),
            "fd7a:115c:a1e0::1"
        );
        for destination in [
            "",
            "-dev",
            "user@@dev",
            "@dev",
            "dev:2222",
            "dev tail.example",
        ] {
            assert!(destination_host(destination).is_err(), "{destination}");
        }
    }

    /// Discovery takes the first executable in a fixed order: `tailscale` on PATH, then each app-bundle fallback in the
    /// order given (on macOS, `~/Applications` before `/Applications`, R-8NGCK).
    ///
    /// Why: a Mac can have the CLI on PATH, the app in the user's own Applications folder, the app in /Applications, or
    /// any mix, and a file that exists but cannot be run must never stop the search early. Spec: PATH wins over both
    /// fallbacks; the user's app wins over the system one; a missing or non-executable entry anywhere (including one
    /// whose only execute bit is for other users) falls through to the next executable one; nothing executable is an
    /// error. Only the supplied directories are searched, so the test machine's own Tailscale install does not matter.
    #[farhelm_testtrace::test]
    fn discovers_executable_cli() {
        let dir = tempfile::tempdir().unwrap();
        // Each candidate lives in a directory of its own: on a case-insensitive volume (a Mac's default) an app
        // executable `Tailscale` beside the PATH entry would also answer as `tailscale` and hide the fallback order.
        let path_dir = dir.path().join("bin");
        let bundle = "Applications/Tailscale.app/Contents/MacOS";
        let user_bundle = dir.path().join("home").join(bundle);
        let system_bundle = dir.path().join("system").join(bundle);
        for created in [&path_dir, &user_bundle, &system_bundle] {
            std::fs::create_dir_all(created).unwrap();
        }
        let on_path = path_dir.join("tailscale");
        let user = user_bundle.join("Tailscale");
        let system = system_bundle.join("Tailscale");
        let fallbacks = [user.clone(), system.clone()];
        let search = Some(path_dir.as_os_str());
        let install = |file: &Path, mode: u32| {
            std::fs::write(file, "").unwrap();
            std::fs::set_permissions(file, std::fs::Permissions::from_mode(mode)).unwrap();
            assert_eq!(
                file.metadata().unwrap().permissions().mode() & 0o777,
                mode,
                "premise: {} has mode {mode:o}",
                file.display()
            );
        };

        assert!(
            find_program(search, &fallbacks).is_err(),
            "nothing installed"
        );
        install(&system, 0o700);
        assert_eq!(
            find_program(search, &fallbacks).unwrap(),
            system,
            "only /Applications"
        );
        install(&user, 0o600);
        assert_eq!(
            find_program(search, &fallbacks).unwrap(),
            system,
            "a non-executable user app falls through"
        );
        // Mode 0641 sets an execute bit, but only for other users, so its owner cannot run it. Whether uid 0 may run it
        // depends on its capabilities (a container can drop CAP_DAC_OVERRIDE), so the case runs only for an ordinary
        // test account, where the answer is fixed.
        // SAFETY: geteuid takes no arguments and reports the effective Unix uid of this process.
        if unsafe { libc::geteuid() } != 0 {
            install(&user, 0o641);
            assert!(
                !is_executable(&user),
                "premise: the owner cannot run its own mode 0641 file"
            );
            assert_eq!(
                find_program(search, &fallbacks).unwrap(),
                system,
                "a user app its owner cannot run falls through"
            );
        }
        install(&user, 0o700);
        assert_eq!(
            find_program(search, &fallbacks).unwrap(),
            user,
            "the user's app wins"
        );
        install(&on_path, 0o600);
        assert_eq!(
            find_program(search, &fallbacks).unwrap(),
            user,
            "a non-executable PATH entry falls through"
        );
        install(&on_path, 0o700);
        assert_eq!(
            find_program(search, &fallbacks).unwrap(),
            on_path,
            "PATH wins"
        );
        assert_eq!(find_program(search, &[]).unwrap(), on_path, "PATH alone");

        install(&on_path, 0o600);
        install(&user, 0o600);
        install(&system, 0o600);
        assert!(
            find_program(search, &fallbacks).is_err(),
            "nothing executable"
        );
    }

    /// The macOS fallbacks are the user's `~/Applications` app, then the `/Applications` one, and only the latter
    /// without a usable home directory.
    ///
    /// Why: the user's own Applications folder comes first in Apple's search order, but a `HOME` that is unset, empty
    /// or relative must not turn into a path resolved against the helm's working directory. Spec: an absolute `HOME`
    /// gives `<home>/Applications/Tailscale.app/Contents/MacOS/Tailscale` then the `/Applications` one; an unset, empty
    /// or relative `HOME` gives only the `/Applications` one; a `HOME` that is not UTF-8 is kept byte for byte
    /// (R-039HR). The home directory is passed in, so the test never touches its own environment.
    #[farhelm_testtrace::test]
    fn macos_app_fallbacks_try_the_users_applications_first() {
        let system = PathBuf::from("/Applications/Tailscale.app/Contents/MacOS/Tailscale");
        assert_eq!(
            macos_app_fallbacks(Some(OsStr::new("/Users/someone"))),
            [
                PathBuf::from("/Users/someone/Applications/Tailscale.app/Contents/MacOS/Tailscale"),
                system.clone(),
            ]
        );
        for home in [
            None,
            Some(OsStr::new("")),
            Some(OsStr::new("relative/home")),
        ] {
            assert_eq!(
                macos_app_fallbacks(home),
                std::slice::from_ref(&system),
                "{home:?}"
            );
        }
        let raw = OsStr::from_bytes(b"/Users/caf\xe9");
        let fallbacks = macos_app_fallbacks(Some(raw));
        assert_eq!(fallbacks.len(), 2);
        assert_eq!(
            fallbacks[0].as_os_str().as_bytes(),
            b"/Users/caf\xe9/Applications/Tailscale.app/Contents/MacOS/Tailscale".as_slice()
        );
        assert_eq!(fallbacks[1], system);
    }

    /// Run the actual preparation command with controlled output. The fake checks its arguments
    /// so a change to the request cannot accidentally pass a test of the recorded command.
    pub(crate) async fn failed_status(stdout: &str, stderr: &str, code: u8) -> anyhow::Error {
        let dir = tempfile::tempdir().unwrap();
        let program = dir.path().join("tailscale");
        let state = dir.path().join("state");
        fs::write(
            &program,
            format!(
                "#!/bin/sh\n[ \"$#:$1:$2\" = '2:status:--json' ] || exit 91\nprintf '%s' {}\nprintf '%s' {} >&2\nexit {code}\n",
                super::super::shell_quote(stdout),
                super::super::shell_quote(stderr),
            ),
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
        let error = TailscaleSshAccess::prepare_with(&program, &state, dir.path(), "dev")
            .await
            .unwrap_err();
        assert!(!state.exists());
        let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
        assert!(detail.contains("/tailscale"));
        assert!(detail.contains("status") && detail.contains("--json"));
        assert!(detail.contains(&format!("Exit status: {code}")));
        error
    }

    /// An alias hides the destination, but the user still needs to see which machines to check (R-SD8RV).
    /// Check the ordinary error an agent gets, without opening the private command detail.
    #[farhelm_testtrace::test]
    fn candidates_remain_in_the_public_refusal() {
        let known: Status = serde_json::from_str(FIXTURE).unwrap();
        let unknown = status_of("", &[("box", "dev.tail.example.", "100.100.10.1")]);
        for (status, host, candidate) in [
            (&known, "race", "100.100.12.37"),
            (&known, "guest", "guest.other.example"),
            (&known, "builder", "build.tail.example"),
            (&unknown, "dev", "dev.tail.example"),
        ] {
            let reason = status.resolve(host).unwrap_err();
            let error = status_failure(
                Path::new("tailscale"),
                None,
                b"private warning",
                None,
                reason,
            );
            let public = format!("{error:#}");
            assert!(public.contains(candidate), "{host}: {public}");
            assert!(!public.contains("private warning"), "{host}: {public}");
        }
    }

    /// A successful status command can return the entire tailnet. Only two distinct candidate addresses
    /// may reach either audience, even when many peers have the short name (R-H3RQE).
    #[farhelm_testtrace::test]
    async fn status_failure_limits_candidates_in_both_diagnostics() {
        let mut json = status_json(
            "helm.tail.example.",
            &[("box", "other.tail.example.", "100.100.11.1")],
        );
        // One repeated name makes a count of peers differ from a count of addresses.
        for i in 0..=50 {
            json["Peer"][format!("nodekey:{i}")] = serde_json::json!({
                "HostName": "private-host",
                "DNSName": format!("dev.{}.example.", i % 50),
                "TailscaleIPs": [format!("100.100.12.{i}")],
                "sshHostKeys": ["ssh-ed25519 PRIVATEKEY"],
            });
        }
        let error = failed_status(&json.to_string(), "", 0).await;
        let public = format!("{error:#}");
        let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
        for text in [public.as_str(), detail] {
            assert!(text.contains("and 48 more"), "{text}");
            assert_eq!(text.matches("dev.").count(), 2, "{text}");
            let shown = (0..50)
                .filter(|i| text.contains(&format!("dev.{i}.example")))
                .count();
            assert_eq!(shown, 2, "{text}");
            for private in [
                "BackendState",
                "nodekey:",
                "private-host",
                "ssh-ed25519",
                "PRIVATEKEY",
                "other.tail.example",
                "100.100.",
            ] {
                assert!(!text.contains(private), "{text}");
            }
        }
    }

    /// A CLI wrapper can fail without a nonzero exit. Its words belong to the local
    /// diagnostic, including unfamiliar messages, never to the error setup or logging prints.
    #[farhelm_testtrace::test]
    async fn status_failure_keeps_private_output_even_on_success() {
        for (code, message) in [
            (
                0,
                "The Tailscale GUI failed to start: Cannot run Tailscale GUI. Another instance is already running.",
            ),
            (17, "[daemon] an unfamiliar {route} refusal"),
        ] {
            let error = super::failed_status(message, "private warning\x1b[2J", code).await;
            let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
            assert!(detail.contains(message));
            assert!(detail.contains("private warning"));
            assert!(!detail.contains('\x1b'));
            let public = format!("{error:#} {error:?} {error:#?}");
            assert!(!public.contains(message));
            assert!(!public.contains("private warning"));
            assert!(!public.contains("/tailscale status"));
        }

        let error = failed_status(&"unknown ".repeat(300), "", 0).await;
        let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
        assert!(detail.contains("unknown") && detail.contains("[truncated]"));
    }

    /// A successful status command can still leave SSH without a trusted key. Copy
    /// must explain the refusal even with unrelated stderr and omit the peer list.
    /// A silent command with no usable status needs a reason too.
    #[farhelm_testtrace::test]
    async fn status_failure_keeps_the_reason_when_the_command_does_not_explain_it() {
        let no_keys = FIXTURE.replace(r#""ssh-ed25519 AAAA""#, "");
        for (stdout, stderr, reason) in [
            (
                no_keys.as_str(),
                "warning",
                "does not advertise SSH host keys",
            ),
            ("", "", "Could not read the local Tailscale status"),
        ] {
            let error = failed_status(stdout, stderr, 0).await;
            let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
            assert!(detail.contains(reason));
            assert!(!detail.contains("tail.example"));
            assert!(!detail.contains("ssh-ed25519"));
        }
    }

    /// Failed and incomplete status replies can contain the entire tailnet. A banner
    /// around the JSON is useful evidence, while even a parser's quoted field is private.
    #[farhelm_testtrace::test]
    async fn status_failure_omits_the_tailnet() {
        for (code, stdout) in [
            (1, FIXTURE.replace("Running", "Stopped")),
            (0, format!("wrapper failed\n{FIXTURE}\ntrailing error")),
            (
                0,
                format!("wrapper failed\n{}", FIXTURE.trim_end_matches(['}', '\n'])),
            ),
            (0, r#"{"TUN":"private-field"}"#.into()),
        ] {
            let error = failed_status(&stdout, "daemon unavailable", code).await;
            let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
            assert!(detail.contains("daemon unavailable"));
            if stdout.starts_with("wrapper") {
                assert!(detail.contains("wrapper failed"));
            }
            if stdout.ends_with("trailing error") {
                assert!(detail.contains("trailing error"));
            }
            for field in [
                "BackendState",
                "tail.example",
                "ssh-ed25519",
                "private-field",
            ] {
                assert!(!detail.contains(field));
                assert!(!format!("{error:#}").contains(field));
            }
        }
    }

    /// A later lookup must leave the earlier prepared command pointing at its own complete pin file.
    #[farhelm_testtrace::test]
    async fn prepares_private_key_snapshots() {
        let dir = tempfile::tempdir_in("/tmp").unwrap();
        let program = dir.path().join("tailscale % app");
        let state = dir.path().join("state");
        let install_fixture = |json: &str| {
            std::fs::write(
                &program,
                format!(
                    "#!/bin/sh\nprintf '%s' {}\n",
                    super::super::shell_quote(json)
                ),
            )
            .unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        };
        let dest = "user@dev";
        let before = "100.100.12.34 ssh-ed25519 AAAA\n";
        let after = "100.100.12.34 ssh-ed25519 CCCC\n";
        let old_path = known_hosts_path(&state, dest, before).unwrap();
        let new_path = known_hosts_path(&state, dest, after).unwrap();
        install_fixture(&FIXTURE.replace("Running", "Stopped"));
        let error = TailscaleSshAccess::prepare_with(&program, &state, dir.path(), dest)
            .await
            .unwrap_err();
        assert!(error.to_string().contains("Tailscale is not running"));
        assert!(!state.exists());

        // The wrong mode models a pre-upgrade directory occupied by another account without requiring root.
        fs::create_dir(&state).unwrap();
        let legacy = legacy_control_directory(&state, dir.path(), dest).unwrap();
        fs::create_dir(&legacy).unwrap();
        fs::set_permissions(&legacy, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!is_private_control_directory(&legacy));

        install_fixture(FIXTURE);
        let direct = TailscaleSshAccess::prepare_with(&program, &state, dir.path(), dest)
            .await
            .unwrap();
        assert_eq!(direct.proxy, "ProxyCommand=none");
        assert_ne!(direct.control_dir, legacy);
        assert!(is_private_control_directory(&direct.control_dir));
        let record = known_hosts_dir(&state, dest)
            .unwrap()
            .join(CONTROL_DIR_RECORD);
        let basename = fs::read_to_string(record).unwrap();
        assert_eq!(dir.path().join(&basename), direct.control_dir);
        assert_eq!(basename.len(), CONTROL_DIR_BASENAME_LEN);
        let socket = format!("t{}%C", direct.socket_scope);
        assert!(
            super::super::control_socket_named(&Path::new("/tmp").join(basename), &socket, 103)
                .is_some()
        );
        assert_eq!(std::fs::read_to_string(&old_path).unwrap(), before);
        assert_eq!(
            old_path.metadata().unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert!(!state.join("known_hosts").exists());

        let rotated_fixture = FIXTURE.replace("AAAA", "CCCC");
        install_fixture(&rotated_fixture);
        let rotated = TailscaleSshAccess::prepare_with(&program, &state, dir.path(), dest)
            .await
            .unwrap();
        assert_eq!(rotated.proxy, direct.proxy);
        assert_ne!(rotated.known_hosts, direct.known_hosts);
        assert_eq!(rotated.control_dir, direct.control_dir);
        assert_ne!(rotated.socket_scope, direct.socket_scope);
        assert_eq!(std::fs::read_to_string(old_path).unwrap(), before);
        assert_eq!(std::fs::read_to_string(new_path).unwrap(), after);

        // A route change alone also requires a fresh connection. It can reuse the same trusted pin file.
        install_fixture(&rotated_fixture.replace("true", "false"));
        let proxy = TailscaleSshAccess::prepare_with(&program, &state, dir.path(), dest)
            .await
            .unwrap();
        assert!(proxy.proxy.starts_with("ProxyCommand=/bin/sh -c '"));
        assert!(proxy.proxy.ends_with("tailscale %% app\" %h %p"));
        assert_eq!(proxy.known_hosts, rotated.known_hosts);
        assert_eq!(proxy.control_dir, rotated.control_dir);
        assert_ne!(proxy.socket_scope, rotated.socket_scope);
        assert!(proxy_option(Path::new("/example/${UNSUPPORTED}/tailscale")).is_err());
        assert!(proxy_option(Path::new("/example/line\nbreak/tailscale")).is_err());
    }

    /// The app executable answers the status request only in CLI mode, so the helm must ask for it every time.
    ///
    /// Why: under the desktop's managed helm there is no `TERM` or `TERM_PROGRAM`, and on a Mac with only
    /// `Tailscale.app` installed the app executable is the only Tailscale there is. Spec: `prepare_with` succeeds
    /// against an executable that, like that app with its GUI already running, prints the GUI's refusal on stdout and
    /// exits zero unless `TAILSCALE_BE_CLI=1` is set, whatever terminal variables it sees, and the request sets the
    /// variable on the child explicitly.
    #[farhelm_testtrace::test]
    async fn status_request_runs_the_app_executable_in_cli_mode() {
        let dir = tempfile::tempdir_in("/tmp").unwrap();
        let bundle = dir.path().join("Tailscale.app/Contents/MacOS");
        fs::create_dir_all(&bundle).unwrap();
        let program = bundle.join("Tailscale");
        let refusal = "The Tailscale GUI failed to start: \
                       Cannot run Tailscale GUI. Another instance is already running.";
        fs::write(
            &program,
            format!(
                "#!/bin/sh\nif [ \"${{TAILSCALE_BE_CLI-}}\" = 1 ]; then printf '%s' {}; else printf '%s\\n' {}; fi\n",
                super::super::shell_quote(FIXTURE),
                super::super::shell_quote(refusal),
            ),
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();

        // The premise: without the variable, and even with a terminal's variables, the stand-in refuses the way the
        // app does, with a zero exit.
        let refused = std::process::Command::new(&program)
            .args(["status", "--json"])
            .env_remove(TAILSCALE_CLI_MODE_ENV)
            .env("TERM", "xterm-256color")
            .env("TERM_PROGRAM", "Apple_Terminal")
            .output()
            .unwrap();
        assert!(refused.status.success());
        assert_eq!(
            String::from_utf8(refused.stdout).unwrap(),
            format!("{refusal}\n")
        );
        // The child gets the variable from the helm itself, not by inheriting it: a test process that already exports
        // it (a developer using the same workaround) would otherwise let a missing override pass below.
        let command = status_command(&program);
        assert!(
            command
                .as_std()
                .get_envs()
                .any(|(name, value)| name == TAILSCALE_CLI_MODE_ENV
                    && value == Some(OsStr::new("1"))),
            "the status request must set TAILSCALE_BE_CLI=1 explicitly"
        );

        let state = dir.path().join("state");
        let access = TailscaleSshAccess::prepare_with(&program, &state, dir.path(), "user@dev")
            .await
            .unwrap();
        assert_eq!(access.address, "100.100.12.34".parse::<IpAddr>().unwrap());
        assert_eq!(access.proxy, "ProxyCommand=none");
    }

    /// The command line OpenSSH runs for a ProxyCommand: `exec ` and the option's value, with its percent tokens
    /// expanded for `host` and `port`. Panics on any token besides `%%`, `%h` and `%p`, which `proxy_option` never
    /// emits.
    fn openssh_proxy_command(option: &str, host: &str, port: &str) -> String {
        let command = option
            .strip_prefix("ProxyCommand=")
            .expect("a ProxyCommand option");
        let mut expanded = String::from("exec ");
        let mut characters = command.chars();
        while let Some(character) = characters.next() {
            if character != '%' {
                expanded.push(character);
                continue;
            }
            match characters.next() {
                Some('%') => expanded.push('%'),
                Some('h') => expanded.push_str(host),
                Some('p') => expanded.push_str(port),
                other => panic!("unexpected ProxyCommand token %{other:?} in {option}"),
            }
        }
        expanded
    }

    /// The userspace proxy runs the same executable in CLI mode, from any login shell OpenSSH may hand it to.
    ///
    /// Why: in Tailscale's userspace networking mode every SSH connection goes through `tailscale nc`, so the app
    /// executable needs CLI mode there too, and the command passes through OpenSSH's token expansion and the user's
    /// login shell (R-3EAYV) before it runs. Spec: run the way OpenSSH runs it, under each of `sh`, `bash` and `zsh`
    /// found on this machine, with `TAILSCALE_BE_CLI=0` inherited and no terminal variables, the command starts the
    /// executable at a path holding spaces, `%`, `=` and shell-special characters, with `TAILSCALE_BE_CLI=1` and the
    /// arguments `nc <host> <port>`.
    #[farhelm_testtrace::test]
    fn userspace_proxy_runs_the_cli_in_cli_mode_from_every_login_shell() {
        let dir = tempfile::tempdir_in("/tmp").unwrap();
        let awkward = dir.path().join("Tail scale % a=b $x `y` \"q\" \\z 'w'");
        fs::create_dir(&awkward).unwrap();
        let program = awkward.join("Tailscale");
        let record = dir.path().join("record");
        fs::write(
            &program,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"${{TAILSCALE_BE_CLI-unset}}\" \"${{TERM-unset}}\" \
                 \"${{TERM_PROGRAM-unset}}\" \"$@\" > {}\n",
                super::super::shell_quote(record.to_str().unwrap()),
            ),
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
        let option = proxy_option(&program).unwrap();
        let command = openssh_proxy_command(&option, "100.100.12.34", "22");

        // One run per shell name, from the first place it is installed. Each is run by its own name even when it is
        // the same program as another (`/bin/sh` is bash on some systems), since bash behaves differently as `sh`.
        let candidates: [&[&str]; 3] = [
            &["/bin/sh"],
            &[
                "/bin/bash",
                "/usr/bin/bash",
                "/usr/local/bin/bash",
                "/opt/homebrew/bin/bash",
            ],
            &[
                "/bin/zsh",
                "/usr/bin/zsh",
                "/usr/local/bin/zsh",
                "/opt/homebrew/bin/zsh",
            ],
        ];
        let shells: Vec<&str> = candidates
            .iter()
            .filter_map(|paths| paths.iter().copied().find(|path| Path::new(path).is_file()))
            .collect();
        assert!(shells.contains(&"/bin/sh"), "the premise: /bin/sh exists");
        for shell in shells {
            let _ = fs::remove_file(&record);
            let output = std::process::Command::new(shell)
                .arg("-c")
                .arg(&command)
                .env(TAILSCALE_CLI_MODE_ENV, "0")
                .env_remove("TERM")
                .env_remove("TERM_PROGRAM")
                .stdin(Stdio::null())
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{shell} -c {command:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(
                fs::read_to_string(&record).unwrap(),
                "1\nunset\nunset\nnc\n100.100.12.34\n22\n",
                "{shell} -c {command:?}"
            );
        }
    }

    /// The publication path must queue before touching the pin or directory record. The later waiter proves the
    /// publisher actually reached the same gate, even though its blocking filesystem work also yields.
    #[farhelm_testtrace::test]
    async fn tailscale_file_publication_waits_for_retirement() {
        let state = tempfile::tempdir().unwrap();
        let runtime = tempfile::tempdir().unwrap();
        let destination = "user@peer";
        let directory = known_hosts_dir(state.path(), destination).unwrap();
        let pin = known_hosts_path(state.path(), destination, "fixture").unwrap();
        let retirement = lock_destination_files(directory.clone()).await;
        let mut prepare = std::pin::pin!(publish_destination_files(
            state.path(),
            runtime.path(),
            destination,
            pin.clone(),
            "fixture".to_owned(),
        ));
        assert!(futures_util::poll!(&mut prepare).is_pending());
        assert!(!directory.exists());
        let mut later = std::pin::pin!(lock_destination_files(directory.clone()));
        assert!(futures_util::poll!(&mut later).is_pending());
        drop(retirement);
        // Tokio's mutex hands the release to the first waiter, which must be the actual publisher.
        assert!(futures_util::poll!(&mut later).is_pending());
        let control_dir = prepare.await.unwrap();
        let _next = later.await;
        assert_eq!(fs::read_to_string(pin).unwrap(), "fixture");
        assert_eq!(
            recorded_control_directory(&directory.join(CONTROL_DIR_RECORD), runtime.path())
                .unwrap(),
            Some(control_dir)
        );
    }

    /// A restart can reuse only a valid record and private directory. Reboot, changed permissions or a symlink
    /// must cause a fresh allocation instead of making the destination unavailable or redirecting a connection.
    #[farhelm_testtrace::test]
    fn reallocates_missing_or_non_private_socket_directory() {
        let state = tempfile::tempdir().unwrap();
        let runtime = tempfile::tempdir().unwrap();
        let prepare = || control_directory(state.path(), runtime.path(), "peer").unwrap();
        let initial = prepare();
        assert_eq!(prepare(), initial);
        fs::remove_dir(&initial).unwrap();
        assert!(!initial.exists());
        let after_reboot = prepare();
        assert_ne!(after_reboot, initial);
        fs::set_permissions(&after_reboot, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!is_private_control_directory(&after_reboot));
        let after_mode_change = prepare();
        assert_ne!(after_mode_change, after_reboot);
        fs::remove_dir(&after_mode_change).unwrap();
        std::os::unix::fs::symlink(&initial, &after_mode_change).unwrap();
        fs::create_dir(&initial).unwrap();
        fs::set_permissions(&initial, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(is_private_control_directory(&initial));
        assert!(after_mode_change.is_dir());
        let after_link = prepare();
        assert_ne!(after_link, after_mode_change);
        assert_eq!(prepare(), after_link);
    }

    /// A persisted name is just one bounded basename under the runtime root. Retiring an invalid record must
    /// leave other private directories alone, and the next prepare replaces it with a usable record.
    #[farhelm_testtrace::test]
    fn rejects_malformed_control_directory_records() {
        let state = tempfile::tempdir().unwrap();
        let fixture = tempfile::tempdir().unwrap();
        let runtime = fixture.path().join("runtime");
        let record = known_hosts_dir(state.path(), "peer")
            .unwrap()
            .join(CONTROL_DIR_RECORD);
        for invalid in [
            "../foo",
            "bad-0123456789",
            "fhs-01234567890",
            "fhs-0123/56789",
            "fhs-0123%56789",
        ] {
            fs::create_dir_all(&runtime).unwrap();
            let invalid_directory = runtime.join(invalid);
            fs::create_dir_all(&invalid_directory).unwrap();
            fs::set_permissions(&invalid_directory, fs::Permissions::from_mode(0o700)).unwrap();
            assert!(is_private_control_directory(&invalid_directory));
            write_private_file(&record, invalid).unwrap();
            assert!(
                recorded_control_directory(&record, &runtime)
                    .unwrap()
                    .is_none(),
                "{invalid}"
            );
            let shared = shared_sockets_at(state.path(), &runtime, "peer").unwrap();
            assert!(shared.paths.is_empty());
            shared.remove_empty_directories();
            assert!(invalid_directory.is_dir());
        }
        let fresh = control_directory(state.path(), &runtime, "peer").unwrap();
        assert_eq!(
            recorded_control_directory(&record, &runtime).unwrap(),
            Some(fresh)
        );
    }

    /// Teardown finds prior key and network generations without asking the
    /// daemon for status. Another destination's socket and an unpublished
    /// temporary bind name must not be returned.
    #[farhelm_testtrace::test]
    fn tailscale_teardown_finds_only_published_generations_for_the_destination() {
        let state = tempfile::tempdir().unwrap();
        let runtime = tempfile::tempdir_in("/tmp").unwrap();
        let owned = control_directory(state.path(), runtime.path(), "peer").unwrap();
        let other = control_directory(state.path(), runtime.path(), "other").unwrap();
        let legacy = legacy_control_directory(state.path(), runtime.path(), "peer").unwrap();
        fs::create_dir(&legacy).unwrap();
        fs::set_permissions(&legacy, fs::Permissions::from_mode(0o700)).unwrap();
        let digest = "0".repeat(super::super::EXPANDED_TOKEN);
        let socket = |root: &Path, scope: &str| root.join(format!("{scope}{digest}"));
        let first = socket(&owned, "taaaaaaaaaaaaaaaa");
        let second = socket(&owned, "qbbbbbbbbbbbbbbbb");
        let unrelated = socket(&other, "taaaaaaaaaaaaaaaa");
        let earlier = socket(&legacy, "teeeeeeeeeeeeeeee");
        let listeners = [&first, &second, &earlier]
            .map(|path| std::os::unix::net::UnixListener::bind(path).unwrap());
        let _unrelated = std::os::unix::net::UnixListener::bind(&unrelated).unwrap();
        let not_a_socket = socket(&owned, "tcccccccccccccccc");
        std::fs::write(&not_a_socket, b"not a mux socket").unwrap();
        let temporary = socket(&owned, "tdddddddddddddddd").with_extension("tmp");
        let temporary_listener = std::os::unix::net::UnixListener::bind(&temporary).unwrap();
        let mut observed = shared_sockets_at(state.path(), runtime.path(), "peer").unwrap();
        observed.paths.sort();
        let mut expected = [second.clone(), first.clone(), earlier.clone()];
        expected.sort();
        assert_eq!(observed.paths, expected);
        assert!(unrelated.exists());

        // A live or unrecognized entry prevents non-recursive cleanup. An invalid legacy directory stays untouched.
        observed.remove_empty_directories();
        assert!(owned.exists());
        assert!(legacy.exists());
        fs::set_permissions(&legacy, fs::Permissions::from_mode(0o755)).unwrap();
        let observed = shared_sockets_at(state.path(), runtime.path(), "peer").unwrap();
        assert_eq!(observed.paths.len(), 2);
        assert!(!observed.paths.contains(&earlier));
        drop((listeners, temporary_listener));
        for entry in [&first, &second, &earlier, &not_a_socket, &temporary] {
            fs::remove_file(entry).unwrap();
        }
        observed.remove_empty_directories();
        assert!(!owned.exists());
        assert!(legacy.exists());
        assert!(other.exists());
        fs::set_permissions(&legacy, fs::Permissions::from_mode(0o700)).unwrap();
        shared_sockets_at(state.path(), runtime.path(), "peer")
            .unwrap()
            .remove_empty_directories();
        assert!(!legacy.exists());
    }

    /// Pin cleanup after a failed retirement must preserve the only way to find the surviving master's socket.
    /// A bound listener stands in for a master that survived exit. If a later exit unlinks the socket after
    /// the first cleanup attempt, forgetting the pins can remove the now-empty directory and its record.
    #[farhelm_testtrace::test]
    fn tailscale_pin_cleanup_retains_a_surviving_master_record() {
        let state = tempfile::tempdir_in("/tmp").unwrap();
        let runtime = tempfile::tempdir_in("/tmp").unwrap();
        let destination = "user@peer";
        let dir = control_directory(state.path(), runtime.path(), destination).unwrap();
        let pins = known_hosts_dir(state.path(), destination).unwrap();
        let pin = known_hosts_path(state.path(), destination, "fixture").unwrap();
        write_private_file(&pin, "fixture").unwrap();
        let socket = dir.join("qaaaaaaaaaaaaaaaa0000000000000000000000000000000000000000");
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        let retire = || shared_sockets_at(state.path(), runtime.path(), destination).unwrap();
        assert_eq!(retire().paths.as_slice(), std::slice::from_ref(&socket));
        retire().remove_empty_directories();
        forget_keys_at(&pins, runtime.path()).unwrap();
        assert!(!pin.exists());
        assert_eq!(retire().paths.as_slice(), std::slice::from_ref(&socket));
        drop(listener);
        fs::remove_file(socket).unwrap();
        assert!(dir.is_dir());
        forget_keys_at(&pins, runtime.path()).unwrap();
        assert!(!dir.exists());
        assert!(!pins.exists());
    }

    /// A fresh transport after a helm restart must issue exit against the exact recorded and pre-upgrade masters.
    /// Stand-in SSH reports its commands without connecting anywhere, and the live fixture sockets must remain.
    #[farhelm_testtrace::test]
    async fn fresh_transport_retires_persisted_and_legacy_tailscale_masters() {
        use crate::{
            store::HelmStore,
            transport::{HostTransport, SystemTransport},
        };

        let state = tempfile::tempdir_in("/tmp").unwrap();
        let destination = "user@peer";
        let store = HelmStore::open_fixture(&state.path().join("helm.db"))
            .await
            .unwrap();
        let host = store
            .add_ssh_host_with_mode(destination, None, None, true)
            .await
            .unwrap();
        let row = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert_eq!(row.ssh_access(), Some(crate::ssh::SshAccessKind::Tailscale));
        let recorded = tempfile::Builder::new()
            .prefix(CONTROL_DIR_PREFIX)
            .rand_bytes(CONTROL_DIR_RANDOM_BYTES)
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in("/tmp")
            .unwrap();
        let record = known_hosts_dir(state.path(), destination)
            .unwrap()
            .join(CONTROL_DIR_RECORD);
        write_private_file(
            &record,
            recorded.path().file_name().unwrap().to_str().unwrap(),
        )
        .unwrap();
        let legacy_path =
            legacy_control_directory(state.path(), Path::new("/tmp"), destination).unwrap();
        let legacy = tempfile::Builder::new()
            .prefix(legacy_path.file_name().unwrap())
            .rand_bytes(0)
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in("/tmp")
            .unwrap();
        let name = "taaaaaaaaaaaaaaaa0000000000000000000000000000000000000000";
        let (new_socket, legacy_socket) = (recorded.path().join(name), legacy.path().join(name));
        let _listeners = [&new_socket, &legacy_socket]
            .map(|path| std::os::unix::net::UnixListener::bind(path).unwrap());
        let output = state.path().join("exit-argv");
        let program = state.path().join("ssh");
        fs::write(
            &program,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$@\" END >> {}\nexit 255\n",
                super::super::shell_quote(output.to_str().unwrap())
            ),
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(
            control_directory(state.path(), Path::new("/tmp"), destination).unwrap(),
            recorded.path()
        );
        let transport = SystemTransport::with_ssh_program(state.path(), program);
        transport.release_shared_connections(&row).await;
        let invocations = fs::read_to_string(output).unwrap();
        let commands: Vec<_> = invocations.split_terminator("\nEND\n").collect();
        assert_eq!(commands.len(), 2, "{invocations}");
        for (command, socket) in commands.iter().zip([new_socket, legacy_socket]) {
            assert!(
                command
                    .lines()
                    .any(|arg| arg == format!("ControlPath=\"{}\"", socket.display())),
                "{command}"
            );
            assert!(command.ends_with("-O\nexit\n--\nuser@peer"), "{command}");
            assert!(socket.exists());
        }
    }

    /// Batch, sign-in and exit commands must select the same Tailscale master and keep every SSH override.
    #[farhelm_testtrace::test]
    fn all_shared_operations_keep_the_pinned_transport() {
        let access = SshAccess::Tailscale(TailscaleSshAccess {
            peer_online: None,
            address: "100.100.12.34".parse().unwrap(),
            known_hosts: "UserKnownHostsFile=/tmp/pins".into(),
            proxy: "ProxyCommand=none".into(),
            control_dir: "/tmp/fhs-0123456789abcdef".into(),
            socket_scope: "0123456789abcdef".into(),
        });
        let state = Path::new("/tmp/state");
        let destination = "user@dev";
        for (connection, name) in [
            (SharedConnection::Supervisor, "t0123456789abcdef%C"),
            (SharedConnection::Provisioning, "q0123456789abcdef%C"),
        ] {
            let batch = ssh_base_args(destination, state, connection, &access).unwrap();
            let interactive = ssh_sign_in_args(destination, state, connection, &access).unwrap();
            let exit = ssh_control_exit_args(destination, state, connection, &access)
                .unwrap()
                .unwrap();
            for args in [&batch, &interactive, &exit] {
                for option in CONNECTION_OVERRIDES {
                    assert!(args.windows(2).any(|pair| pair == ["-o", option]));
                }
                for option in [
                    "ControlMaster=auto",
                    "HostName=100.100.12.34",
                    "HostKeyAlias=100.100.12.34",
                    "UserKnownHostsFile=/tmp/pins",
                    "GlobalKnownHostsFile=/dev/null",
                    "StrictHostKeyChecking=yes",
                    "ProxyCommand=none",
                ] {
                    assert!(args.windows(2).any(|pair| pair == ["-o", option]));
                }
                assert!(
                    args.contains(&format!("ControlPath=\"/tmp/fhs-0123456789abcdef/{name}\""))
                );
                assert!(args.ends_with(&["--".into(), destination.into()]));
            }
            assert!(batch.contains(&"BatchMode=yes".into()));
            assert!(interactive.contains(&"BatchMode=no".into()));
            // Only the sign-in client reads the banner, where Tailscale's browser-check link arrives (R-9RGY3).
            assert!(
                interactive
                    .windows(2)
                    .any(|pair| pair == ["-o", "LogLevel=INFO"])
            );
            for quiet in [&batch, &exit] {
                assert!(!quiet.iter().any(|arg| arg.starts_with("LogLevel")));
            }
            assert!(exit.windows(2).any(|pair| pair == ["-O", "exit"]));
            assert_ne!(
                access.control_socket(state, connection),
                super::super::control_socket(state, connection)
            );
        }
    }
}
