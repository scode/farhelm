//! Place capabilities are cached observations, refreshed independently of UI reads.
//!
//! The complete result stays private because proxy values may hold credentials.
//! Public views expose readiness and its reason. A result belongs to the exact
//! current base route, so retargeting a host immediately invalidates its cache.
//!
//! Host entries carry each view's readiness (`container_check`), so a check's
//! start and end bump the fleet feed the hosts collection is re-read on.

use crate::access::{BaseRoute, RemoteCommand, base_route};
use crate::diagnostic::{CommandFailure, escaped_lines};
use crate::manager::{
    ConnectionManager, HostState, duplicate_holder_in_rows, duplicate_refusal_text,
};
use crate::provisioning::{
    CommandResult, ENABLE_LINGER_SCRIPT, linger_admin_command, linger_failure_reason,
    linger_log_stderr,
};
use crate::ssh::SharedConnection;
use crate::ssh::startup_banner::{
    EXCERPT_LIMIT, PreNulExcerpt, StartupBannerError, StartupState, UnameOs, classify_uname_os,
    other_uname_token,
};
use crate::store::{DialedAs, HelmStore, HostId, HostRow, PlaceClaim, PodmanPlaceIdentity};
use crate::units::{MANAGER_ENVIRONMENT_BUSCTL_ARGS, ManagerEnvironment, ManagerValue};
use anyhow::Context as _;
use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Launch consumers require a recent observation before using its tool path
/// and proxy inputs. Explicit Refresh ignores this age and only joins in-flight work.
const FRESH_FOR: Duration = Duration::from_secs(300);
/// Check the tools needed on this route before new work can depend on them.
/// Both identity fields come from one invocation.
pub(crate) const PLACE_IDENTITY_READ: &str = r#"
if command -v sha256sum >/dev/null && command -v tr >/dev/null; then
    cat /etc/machine-id && id -u
else
    printf '%s\n' farhelm-identity-tools-missing
fi
"#;
const IDENTITY_TOOLS_MISSING: &str = "This container host needs sha256sum and tr to verify its machine and account. Make these commands available on the host, then press Refresh in Settings → Containers.";
/// The command sees a single shell and a single SSH login. It runs only
/// after the place proves itself, in two steps with digests in separate
/// domains (`place_digest`), both keyed by a per-invocation nonce so a
/// moved SSH route never sees the recorded machine ID:
///
/// - `$1` is the helm's `check` digest. A host whose machine or account
///   differs (an honest wrong host, say after `~/.ssh/config` re-pointed the
///   alias) exits 125 here, before `"$@"` runs, so a mutating command such
///   as `podman rm` never reaches it.
/// - On a match the place prints its own `proof` digest before `exec`. The
///   helm computes the same digest and accepts the output only when the
///   first line matches. Unlike the nonce, which is in argv for anyone to
///   echo back, the proof needs the machine ID, so a shell that merely
///   repeats its arguments cannot pass.
///
/// The proof is written only after a match, so an exit 1 before the guard
/// runs cannot be mistaken for Podman returning "absent".
const VERIFY_PLACE_AND_EXEC: &str = r#"
machine=$(cat /etc/machine-id 2>/dev/null) &&
    machine=$(printf '%s' "$machine" | tr 'ABCDEF' 'abcdef') &&
    uid=$(id -u 2>/dev/null) &&
    check=$(printf 'check\n%s\n%s\n%s\n' "$2" "$machine" "$uid" | sha256sum) &&
    [ "${check%% *}" = "$1" ] || exit 125
proof=$(printf 'proof\n%s\n%s\n%s\n' "$2" "$machine" "$uid" | sha256sum) || exit 125
printf '%s\n' "${proof%% *}" || exit 125
shift 2
exec "$@"
"#;
pub(super) const CONTAINER_PLACE_UNVERIFIED: &str = "Farhelm could not verify this container host's machine and account. Its SSH destination may have changed outside Farhelm. Enter or restore an address that reaches the original machine and account, then try again.";
/// The way on when the machine itself is gone, so that no address can help
/// (**Forget this host**, R-S6JK2). Not said for the local host, which cannot be
/// removed from Farhelm.
pub(crate) const GONE_HOST_REMEDY: &str = " If that machine is gone, remove the host to forget it.";

/// The refusal for a place on `route` that did not prove itself.
fn place_unverified(route: &BaseRoute) -> String {
    match route {
        BaseRoute::Local => CONTAINER_PLACE_UNVERIFIED.to_owned(),
        BaseRoute::Ssh { .. } => format!("{CONTAINER_PLACE_UNVERIFIED}{GONE_HOST_REMEDY}"),
    }
}

/// Whether `error` is [`place_unverified`]'s refusal. It is Farhelm's own text
/// and says what to do, so code that hides host output passes it on whole.
pub(super) fn is_place_unverified(error: &anyhow::Error) -> bool {
    error.to_string().starts_with(CONTAINER_PLACE_UNVERIFIED)
}

/// [`place_unverified`] for any SSH place, which is what most fakes model.
#[cfg(test)]
pub(super) fn ssh_place_unverified() -> String {
    format!("{CONTAINER_PLACE_UNVERIFIED}{GONE_HOST_REMEDY}")
}

/// A single place's identity for command fakes that model one Podman store.
#[cfg(test)]
pub(crate) const TEST_PLACE_IDENTITY: &str = "fe001122aabbccddeeff001122aabbcc\n1000\n";
/// Describe a container command that never reached the host's place check,
/// showing the readable tail as an inline diagnostic in host and session views.
fn container_host_unanswered(
    result: &CommandResult,
    render: impl FnOnce(&str) -> String,
) -> String {
    let status = result.failure_status();
    let detail = render(&result.stderr).replace('\n', " ");
    if detail.is_empty() {
        format!("Farhelm could not reach this container host ({status}).")
    } else {
        format!("Farhelm could not reach this container host ({status}): {detail}")
    }
}
const IDENTITY_UNREADABLE: &str = "Farhelm could not verify this container host's machine and account. Check its SSH destination and press Refresh in Settings → Containers.";
const PROXY_VARIABLES: [&str; 10] = [
    "http_proxy",
    "https_proxy",
    "ftp_proxy",
    "all_proxy",
    "no_proxy",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "FTP_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
];

/// Whether the place's account lingers, as a check last read it.
///
/// Without lingering, the system may end everything the account runs once its
/// last login ends, containers included, and Farhelm's own SSH connection can
/// be that login (R-X1JQC). It is a warning and never a requirement: no value
/// here makes a host unusable (R-8A4M7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lingering {
    On,
    /// Lingering reads off. Only this starts a warning. The command is built
    /// from the account name the host printed, checked by
    /// [`linger_admin_command`].
    Off {
        admin_command: String,
    },
    /// Never starts a warning, but cannot disprove an earlier one either.
    Unknown,
}

/// Inputs used by the real provider. These never enter client JSON or logs,
/// except the administrator's command in `lingering`, which is for display.
#[derive(Clone)]
pub(crate) struct ReadyPlace {
    /// A failed identity check refuses admission while still allowing
    /// existing unguarded bindings to use the observed runtime.
    pub(crate) identity: Result<PodmanPlaceIdentity, String>,
    /// A failed identity read matters only for a binding which needs
    /// that check. The same observation can serve a legacy binding.
    identity_failure: Option<CommandFailure>,
    pub(crate) lingering: Lingering,
    pub(crate) architecture: String,
    pub(crate) version: String,
    #[allow(
        dead_code,
        reason = "the real provider consumes the observed executable next"
    )]
    pub(crate) podman: PathBuf,
    #[allow(
        dead_code,
        reason = "the real provider writes these exact values at creation"
    )]
    pub(crate) proxy: BTreeMap<String, String>,
}

/// An agent launch and the desktop both need current availability. Only
/// the desktop may quote command output from the check.
#[derive(Clone, Copy)]
pub(super) enum ProbeAudience {
    Admission,
    Desktop,
}

/// A projection including hosts never checked in this process.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct ProbeView {
    pub(crate) check_id: Option<u64>,
    pub(crate) checked_at: Option<u64>,
    pub(crate) refreshing: bool,
    pub(crate) usable: bool,
    pub(crate) reason: Option<String>,
    /// A GUI renders the raw ID and name separately. Escaping the
    /// plain-text reason again would disguise spaces in the ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) duplicate_identity: Option<DuplicateIdentityRefusal>,
    /// The command an administrator can run to turn lingering on, present
    /// only for a usable host whose last known setting was off.
    pub(crate) lingering_command: Option<String>,
    pub(crate) lingering_target: Option<String>,
    pub(crate) lingering_unverified: bool,
    pub(crate) architecture: Option<String>,
    pub(crate) version: Option<String>,
}

impl ProbeView {
    /// The part of the view a host entry carries: readiness, its reason and
    /// the lingering warning with its opaque target.
    /// Architecture and version stay on the per-host probe route, which the
    /// launcher reads when it needs them.
    pub(crate) fn container_check(&self) -> farhelm_proto::ui_channel::ContainerCheckView {
        farhelm_proto::ui_channel::ContainerCheckView {
            check_id: self.check_id,
            checked_at: self.checked_at,
            refreshing: self.refreshing,
            usable: self.usable,
            reason: self.reason.clone(),
            duplicate_identity: self.duplicate_identity.clone(),
            lingering_command: self.lingering_command.clone(),
            lingering_target: self.lingering_target.clone(),
            lingering_unverified: self.lingering_unverified,
        }
    }
}

/// The outer connection deadline can drop a status check before it can
/// return an error. The actor either runs a command itself or waits on
/// one shared place refresh. A refresh only ever runs commands directly.
#[derive(Default)]
enum Pending {
    #[default]
    Idle,
    Child(CommandFailure),
    Refresh(Weak<Mutex<Pending>>),
    /// A retarget can revoke the permit while its task still has work
    /// to do. No later spawn by that task belongs to the new destination.
    Revoked,
}

tokio::task_local! {
    /// Scoped to one status call or one background probe. Other callers
    /// of the command runner have no observer.
    static ACTIVE: Arc<Mutex<Pending>>;

    /// One uncached identity check runs one command. Keep its reader's
    /// handle until identify has classified even a cancelled or failed
    /// capture. ACTIVE belongs to an actor or a shared refresh instead.
    static IDENTITY_STARTUP: std::cell::OnceCell<StartupState>;
}

impl Pending {
    /// Build the private display copy only inside an observed call.
    fn record(next: impl FnOnce() -> Self) {
        let _ = ACTIVE.try_with(|active| {
            let mut current = active.lock().unwrap();
            if !matches!(*current, Self::Revoked) {
                *current = next();
            }
        });
    }

    /// A waiter never owns the shared probe's command. Each actor can
    /// time out independently without consuming another actor's evidence.
    fn snapshot(&self) -> Option<CommandFailure> {
        match self {
            Self::Child(command) => Some(command.clone()),
            Self::Refresh(permit) => match &*permit.upgrade()?.lock().unwrap() {
                Self::Child(command) => Some(command.clone()),
                _ => None,
            },
            Self::Idle | Self::Revoked => None,
        }
    }
}

/// Return the provider's answer unchanged. If the actor abandons the
/// wait, leave the command that had actually started in its private slot.
/// There is no child to report during a cache lookup or SSH preparation.
pub(crate) async fn observe_status_command<F: std::future::Future>(
    slot: &mut Option<CommandFailure>,
    future: F,
) -> F::Output {
    // The deadline lives outside the provider future. Its cancellation
    // path can only return evidence through the actor's borrowed slot.
    struct OnCancel<'a> {
        slot: &'a mut Option<CommandFailure>,
        active: Arc<Mutex<Pending>>,
    }

    impl Drop for OnCancel<'_> {
        fn drop(&mut self) {
            *self.slot = self.active.lock().unwrap().snapshot();
        }
    }

    let guard = OnCancel {
        slot,
        active: Arc::default(),
    };
    let result = ACTIVE.scope(Arc::clone(&guard.active), future).await;
    // A completed failure already carries its own evidence. Only
    // cancellation bypasses this reset.
    *guard.active.lock().unwrap() = Pending::Idle;
    result
}

/// Only the probes and lifecycle checks that a connection can depend
/// on need a diagnostic. Private script delivery never opts in.
#[derive(Clone, Copy)]
pub(crate) enum Check {
    Probe,
    Exists,
    Inspect,
    Start,
}

/// Keep the command beside its answer until the caller has validated it.
/// Even a successful exit can be a failed check, e.g. a wrapper printing
/// an error in place of the requested JSON.
pub(crate) struct Observation<T> {
    pub(super) value: T,
    pub(super) evidence: Option<CommandFailure>,
}

impl Observation<CommandResult> {
    /// Lifecycle checks quote stderr in their public errors on a failed
    /// exit. Only the filtered, line-capped excerpt belongs in the detail.
    /// A successful exit can still need a diagnosis, e.g. a missing field.
    pub(super) fn validate<U>(
        self,
        check: impl FnOnce(CommandResult) -> anyhow::Result<U>,
    ) -> anyhow::Result<U> {
        let include_reason = self.value.code == Some(0);
        self.validate_answer(include_reason, check)
    }
}

impl Observation<String> {
    /// Prerequisite checks explain which requirement the answer failed.
    fn validate<U>(self, check: impl FnOnce(String) -> anyhow::Result<U>) -> anyhow::Result<U> {
        self.validate_answer(true, check)
    }
}

impl<T> Observation<T> {
    /// The GUI can show the detail on its own during a retry. Keep the
    /// reason there too when it doesn't repeat unfiltered command output.
    fn validate_answer<U>(
        self,
        include_reason: bool,
        check: impl FnOnce(T) -> anyhow::Result<U>,
    ) -> anyhow::Result<U> {
        check(self.value).map_err(|error| match self.evidence {
            Some(command) if include_reason => check_failure(error.to_string(), Some(command)),
            Some(command) => command.with_message(error.to_string()).into(),
            None => error,
        })
    }
}

/// A wrapper can print errors before or after a JSON reply. Skip the
/// whole reply (which may span several lines) and keep looking. When
/// a reply is cut short, its remaining fields are still private.
fn check_excerpt(mut text: &str) -> String {
    let mut excerpt = String::new();
    while !text.is_empty() {
        let (line, rest) = text.split_once('\n').unwrap_or((text, ""));
        let trimmed = line.trim();
        // An identity read prints the machine ID and UID on their own
        // lines. In a Podman error a long hex run is usually a container
        // ID followed by the reason the operation failed.
        if trimmed == "farhelm-identity-tools-missing"
            || trimmed.bytes().all(|b| b.is_ascii_digit())
            || (trimmed.len() >= 32 && trimmed.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            text = rest;
            continue;
        }
        let start = line.match_indices(['{', '[']).find(|(i, delimiter)| {
            // A bracketed log prefix or a brace in prose isn't a reply.
            let tail = text[i + 1..].trim_start();
            tail.starts_with('"')
                || (*delimiter == "[" && tail.starts_with(['{', '[', ']']))
                || (*delimiter == "{" && tail.starts_with('}'))
        });
        if let Some((start, _)) = start {
            excerpt.push_str(&line[..start]);
            let mut values = serde_json::Deserializer::from_str(&text[start..])
                .into_iter::<serde::de::IgnoredAny>();
            if !matches!(values.next(), Some(Ok(_))) {
                break;
            }
            text = &text[start + values.byte_offset()..];
        } else {
            excerpt.push_str(line);
            excerpt.push('\n');
            text = rest;
        }
    }
    excerpt
}

impl Check {
    /// Never excerpt the user manager's environment. Its output (even
    /// an unsuccessful reply) can carry proxy credentials.
    fn evidence(
        self,
        process: &crate::access::ProcessCommand,
        ssh_started: bool,
        output: Option<&CommandResult>,
        argv: &[String],
        proof: Option<&str>,
    ) -> CommandFailure {
        let step = match self {
            Self::Probe => "Checking the container host",
            Self::Exists => "Checking whether the container exists",
            Self::Inspect => "Checking the container state",
            Self::Start => "Starting the container",
        };
        let mut args = process.args.clone();
        let visible = output.filter(|_| !reads_manager_environment(argv));
        let mut stdout =
            String::from_utf8_lossy(visible.map_or(&[][..], |o| o.stdout.as_slice())).into_owned();
        let mut stderr = visible.map_or("", |o| o.stderr.as_str()).to_owned();
        // Verified commands include a one-use challenge in argv and a
        // proof line on stdout. Neither is part of the command's error.
        if let Some(proof) = proof {
            for private in [argv[4].as_str(), argv[5].as_str(), proof.trim_end()] {
                for arg in &mut args {
                    *arg = arg.replace(private, "<redacted>");
                }
                stdout = stdout.replace(private, "");
                stderr = stderr.replace(private, "");
            }
        }
        // Only a noisy OS reply gets a replacement excerpt. A genuine
        // unsupported name still explains a failed connection in Hosts.
        let excerpt = if ssh_started
            && argv == ["uname", "-s"]
            && visible.is_some_and(|o| {
                o.code == Some(0) && classify_uname_os(&o.stdout) == UnameOs::Unexpected
            }) {
            String::new()
        } else {
            check_excerpt(&stdout)
        };
        CommandFailure::new(
            step,
            ssh_started,
            process.program.as_os_str(),
            &args.into_iter().map(Into::into).collect::<Vec<_>>(),
            None,
            check_excerpt(&stderr).as_bytes(),
            excerpt.as_bytes(),
        )
        .with_exit(output.and_then(|o| o.code), output.and_then(|o| o.signal))
    }
}

/// Neither stream of a manager environment read belongs in a failure.
/// This includes partial captures and failures before the command ran,
/// when there's no way to verify where the output came from.
fn reads_manager_environment(argv: &[String]) -> bool {
    // Creation reads the same environment behind verified_argv's guard.
    // Its outer command is sh even when neither stream may be quoted.
    let argv = match argv {
        [_, _, guard, _, _, _, inner @ ..] if guard == VERIFY_PLACE_AND_EXEC => inner,
        _ => argv,
    };
    matches!(argv.first().map(String::as_str), Some("busctl"))
        || argv == ["systemctl", "--user", "show-environment"]
}

/// A small command seam lets tests script each prerequisite without changing
/// PATH or any process environment, or touching a real user manager.
#[async_trait::async_trait]
pub(crate) trait PlaceCommands: Send + Sync {
    /// Probe text must come from a successful command within twenty seconds.
    /// Use the bounded result seam when nonzero statuses are meaningful data.
    async fn run(&self, route: &BaseRoute, argv: &[String]) -> anyhow::Result<String>;

    /// Scripted checks have no child to describe. Preserve the distinction
    /// between prerequisites (text) and runtime operations (exit status).
    async fn observe(
        &self,
        route: &BaseRoute,
        argv: &[String],
        timeout: Duration,
        check: Check,
        proof: Option<&str>,
    ) -> anyhow::Result<Observation<CommandResult>> {
        let value = match check {
            Check::Probe => CommandResult {
                code: Some(0),
                signal: None,
                stdout: tokio::time::timeout(timeout, self.run(route, argv))
                    .await??
                    .into_bytes(),
                stderr: String::new(),
            },
            _ => self.run_bounded(route, argv, timeout, proof).await?,
        };
        Ok(Observation {
            value,
            evidence: None,
        })
    }

    /// Lifecycle and image work needs the actual exit status and a bound
    /// appropriate to the operation. Probe-only fakes can retain their text
    /// seam; runtime fakes override this method to exercise nonzero exits.
    /// The expected proof also identifies private text on a failed drain,
    /// before the caller has a command result it can check.
    async fn run_bounded(
        &self,
        route: &BaseRoute,
        argv: &[String],
        timeout: Duration,
        _proof: Option<&str>,
    ) -> anyhow::Result<crate::provisioning::CommandResult> {
        let stdout = tokio::time::timeout(timeout, self.run(route, argv)).await??;
        Ok(crate::provisioning::CommandResult {
            code: Some(0),
            signal: None,
            stdout: stdout.into_bytes(),
            stderr: String::new(),
        })
    }

    /// Trust a container command only after this invocation proves that the
    /// recorded endpoint was checked in its own shell. Keep argv positional
    /// and strip the proof before handing output to the Podman parser.
    async fn run_verified(
        &self,
        route: &BaseRoute,
        argv: &[String],
        identity: &PodmanPlaceIdentity,
        timeout: Duration,
    ) -> anyhow::Result<crate::provisioning::CommandResult> {
        let (wrapped, proof) = verified_argv(argv, identity);
        accept_verified(
            route,
            self.run_bounded(route, &wrapped, timeout, Some(&proof))
                .await?,
            &wrapped,
            &proof,
            shown,
        )
    }

    /// [`Self::run_bounded`] over the setup connection instead of the
    /// supervisor's, for an address the user typed and Farhelm has not saved.
    /// Signing in to such an address opens only the setup connection, so a
    /// command sent over the other one could need a sign-in nobody can give.
    /// Scripted places have one endpoint and no connections to tell apart.
    async fn run_on_setup_connection(
        &self,
        route: &BaseRoute,
        argv: &[String],
        timeout: Duration,
        proof: Option<&str>,
    ) -> anyhow::Result<CommandResult> {
        self.run_bounded(route, argv, timeout, proof).await
    }

    /// Why Farhelm cannot ask SSH's questions on `route`'s setup connection, or
    /// `None` when it can. Without the reason, a host that needs a password looks
    /// like one that refuses the user (R-Q7XMP).
    fn setup_sign_in_unavailable(&self, _route: &BaseRoute) -> Option<String> {
        None
    }

    /// Sensitive input shares ordinary argv lowering and bounded capture, but
    /// never becomes an argument at any shell or SSH layer. Fakes must opt in
    /// rather than silently dropping credential-bearing input. Apply the
    /// supplied mask to any stderr retained on a capture failure.
    async fn run_with_input(
        &self,
        _route: &BaseRoute,
        _argv: &[String],
        _input: &[u8],
        _timeout: Duration,
        _mask_error: &(dyn for<'a> Fn(&'a str) -> String + Sync),
    ) -> anyhow::Result<crate::provisioning::CommandResult> {
        anyhow::bail!("this place backend cannot send private command input")
    }
}

/// What checking a container host's recorded machine and account found, for a
/// caller that decides what to do about each answer ([`PodmanPlaces::identify`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PlaceAnswer {
    /// The recorded machine and account answered.
    Confirmed,
    /// Something answered without proving that. It can be another machine,
    /// another account, or a machine that lacks what the check needs; the check
    /// cannot tell these apart, so nothing built on it may claim to know which.
    Unconfirmed,
    /// SSH reached something that would not let Farhelm in, or whose host key
    /// it did not accept, judged from the SSH client's own words
    /// ([`sign_in_refused`]). It only changes what the user is told, never what
    /// is allowed.
    SignInRefused(String),
    /// SSH reached the machine, but the check didn't finish. There may have been
    /// a session limit, shell startup output or an interrupted command, or the
    /// login shell may have exited without running the command properly.
    SessionRefused(String),
    /// SSH could not connect or the check ran out of time. With a recorded
    /// identity this includes a command that started but stalled before proof.
    /// The reason is host text for the user and never decides what to allow.
    NoAnswer(String),
}

/// Whether SSH's error output says that the other end was reached and refused
/// the sign-in, or that its host key was not accepted. OpenSSH has no exit
/// status for this, so its fixed phrases have to do. A banner could imitate
/// them, which is why nothing may be decided by the result.
fn sign_in_refused(stderr: &str) -> bool {
    [
        "Permission denied (",
        "Too many authentication failures",
        "Host key verification failed",
        "No matching host key fingerprint found",
    ]
    .iter()
    .any(|phrase| stderr.contains(phrase))
}

/// Which of `VERIFY_PLACE_AND_EXEC`'s two digests to compute.
#[derive(Clone, Copy)]
enum PlaceDigest {
    /// What the place compares before running anything.
    Check,
    /// What the place prints back once its check passed.
    Proof,
}

/// A command wrapped in `VERIFY_PLACE_AND_EXEC` for `identity`, and the proof
/// line its output must start with.
fn verified_argv(argv: &[String], identity: &PodmanPlaceIdentity) -> (Vec<String>, String) {
    let nonce = format!("farhelm-place-verified-{}", uuid::Uuid::new_v4().simple());
    let proof = format!("{}\n", place_digest(identity, &nonce, PlaceDigest::Proof));
    let mut wrapped = vec![
        "sh".into(),
        "-c".into(),
        VERIFY_PLACE_AND_EXEC.into(),
        "farhelm-container-place".into(),
        place_digest(identity, &nonce, PlaceDigest::Check),
        nonce,
    ];
    wrapped.extend_from_slice(argv);
    (wrapped, proof)
}

/// Only this response warrants the moved-destination remedy. Other
/// unproven replies can be transport errors with their own diagnostics.
fn guard_refused(result: &CommandResult) -> bool {
    result.code == Some(125) && result.stdout.is_empty()
}

/// A shell wrapper can repeat its arguments even on a capture failure.
/// Strip the challenge before the display cap can cut through a digest.
///
/// `wrapped` must be the argv [`verified_argv`] made. Any other command has no
/// challenge at these positions and may be too short to have them at all.
fn scrub_challenge(stderr: &str, wrapped: &[String], proof: &str) -> String {
    stderr
        .replace(&wrapped[4], "<redacted>")
        .replace(&wrapped[5], "<redacted>")
        .replace(proof.trim_end(), "<redacted>")
}

/// Commands without private input can still carry a one-use challenge.
/// Keep that data out of the failure even if capture ended early.
fn challenge_mask<'a>(
    argv: &'a [String],
    proof: Option<&'a str>,
) -> Option<impl Fn(&str) -> String + 'a> {
    proof.map(|proof| move |stderr: &str| scrub_challenge(stderr, argv, proof))
}

/// Accept a wrapped command's output only after the place's proof, and strip
/// the proof before Podman's parser sees the output.
fn accept_verified(
    route: &BaseRoute,
    mut result: crate::provisioning::CommandResult,
    wrapped: &[String],
    proof: &str,
    render: impl FnOnce(&str) -> String,
) -> anyhow::Result<crate::provisioning::CommandResult> {
    result.stderr = scrub_challenge(&result.stderr, wrapped, proof);
    if !result.stdout.starts_with(proof.as_bytes()) {
        // Without the proof line the output is not trusted: the command did
        // not run, or something other than the guard answered (an echo of the
        // arguments proves nothing, since the proof needs the machine ID). Exit
        // 125 with nothing printed is the guard itself: it ran and could not
        // prove the recorded machine and account (a different host, or one
        // that lacks what the check needs). Anything else, such as SSH failing
        // to connect to a host that is asleep, is reported as the host not
        // answering, with its own diagnostic, rather than as a changed
        // destination. Both stay errors, so neither can be read as Podman's
        // own answer.
        if guard_refused(&result) {
            anyhow::bail!(place_unverified(route));
        }
        anyhow::bail!("{}", container_host_unanswered(&result, render));
    }
    result.stdout.drain(..proof.len());
    Ok(result)
}

/// Bind the comparison to this command and the account without sending the
/// recorded machine ID to the endpoint being checked.
///
/// `domain` keeps the place's pre-`exec` check (`check`) and the proof it
/// prints back (`proof`) from being interchangeable: knowing one digest for a
/// nonce gives nothing about the other.
fn place_digest(identity: &PodmanPlaceIdentity, nonce: &str, domain: PlaceDigest) -> String {
    let domain = match domain {
        PlaceDigest::Check => "check",
        PlaceDigest::Proof => "proof",
    };
    let value = format!(
        "{domain}\n{nonce}\n{}\n{}\n",
        identity.machine_id, identity.uid
    );
    Sha256::digest(value.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The identity check needs to distinguish a machine that answered with
/// startup output from one that never answered (R-S6JK2). This message can
/// reach an agent, so any stdout belongs only in CommandFailure.
#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub(super) struct PlaceStartupFailure {
    /// The proxy-directory script reads the whole manager environment.
    /// Only the fixed diagnosis may survive that boundary.
    noise: StartupBannerError,
    /// For ordinary commands this can include status and masked stderr.
    message: String,
}

/// When startup output explains the failure, Settings and the launcher
/// can show the same short excerpt as Hosts (R-Q0BDK).
fn startup_check_failure(
    mut command: CommandFailure,
    noise: StartupBannerError,
    reason: String,
    text: Option<PreNulExcerpt>,
    mask: Option<impl Fn(&str) -> String>,
) -> CommandFailure {
    let public = noise.to_string();
    let mut inline = reason.replace('\n', " ");
    if let Some(text) = text {
        command = with_startup_excerpt(command, text, mask, Some(&mut inline));
    }
    command
        .with_cause(&public)
        .with_message(public)
        .with_inline(inline)
}

/// Keep unexpected stdout in Hosts and Copy even when SSH itself failed.
/// Pass an inline message only when the greeting explains the failure.
/// Scrub before the cut in case the challenge straddles the display limit.
fn with_startup_excerpt(
    mut command: CommandFailure,
    text: PreNulExcerpt,
    mask: Option<impl Fn(&str) -> String>,
    inline: Option<&mut String>,
) -> CommandFailure {
    let raw = String::from_utf8_lossy(text.bytes());
    let masked = match mask {
        Some(mask) => mask(&raw),
        None => raw.into_owned(),
    };
    let excerpt = &masked[..masked.floor_char_boundary(EXCERPT_LIMIT)];
    let truncated = text.truncated() || excerpt.len() < masked.len();
    if !excerpt.is_empty() {
        // Keep the greeting quoted on a single line in both views.
        let quoted = crate::manager::peer_text(excerpt);
        command = command.with_host_output(&quoted);
        if let Some(inline) = inline {
            if !inline.ends_with('.') {
                inline.push('.');
            }
            inline.push_str(" Host output: ");
            inline.push_str(&quoted);
            if truncated {
                inline.push_str(" [truncated]");
            }
        }
    }
    // A leading NUL leaves no quote to label inline. Hosts still
    // accounts for the omitted stdout in its command detail.
    if truncated {
        command = command.stdout_truncated();
    }
    command
}

/// A test can model a login that exits before the command or emits its
/// marker and a scripted reply. Only verified checks supply a proof.
#[cfg(test)]
type TestLogin =
    fn(&crate::access::ProcessCommand, &[String], Option<&str>) -> tokio::process::Command;

/// Execute through the place's ordinary route while keeping the helm's private
/// variables, and those of any tmux the caller runs in, away from helpers that
/// Podman may leave running after the call.
struct SystemPlaceCommands {
    control_dir: PathBuf,
    /// Substitute a local shell for SSH while exercising the production
    /// marker, capture and proof checks. No change to PATH or SSH config.
    #[cfg(test)]
    login: Option<TestLogin>,
}

#[async_trait::async_trait]
impl PlaceCommands for SystemPlaceCommands {
    async fn run(&self, route: &BaseRoute, argv: &[String]) -> anyhow::Result<String> {
        let result = self
            .run_bounded(route, argv, Duration::from_secs(20), None)
            .await?;
        anyhow::ensure!(
            result.code == Some(0),
            "{}",
            command_failure("the container host command failed", &result)
        );
        String::from_utf8(result.stdout)
            .map_err(|_| anyhow::anyhow!("the container host command returned invalid text"))
    }

    async fn observe(
        &self,
        route: &BaseRoute,
        argv: &[String],
        timeout: Duration,
        check: Check,
        proof: Option<&str>,
    ) -> anyhow::Result<Observation<CommandResult>> {
        self.execute(
            route,
            SharedConnection::Supervisor,
            argv,
            None,
            timeout,
            Some((check, proof)),
            challenge_mask(argv, proof),
        )
        .await
    }

    async fn run_bounded(
        &self,
        route: &BaseRoute,
        argv: &[String],
        timeout: Duration,
        proof: Option<&str>,
    ) -> anyhow::Result<crate::provisioning::CommandResult> {
        Ok(self
            .execute(
                route,
                SharedConnection::Supervisor,
                argv,
                None,
                timeout,
                None,
                challenge_mask(argv, proof),
            )
            .await?
            .value)
    }

    async fn run_on_setup_connection(
        &self,
        route: &BaseRoute,
        argv: &[String],
        timeout: Duration,
        proof: Option<&str>,
    ) -> anyhow::Result<CommandResult> {
        Ok(self
            .execute(
                route,
                SharedConnection::Provisioning,
                argv,
                None,
                timeout,
                None,
                challenge_mask(argv, proof),
            )
            .await?
            .value)
    }

    fn setup_sign_in_unavailable(&self, route: &BaseRoute) -> Option<String> {
        // Only the user's own SSH settings put the socket in the helm's state
        // directory, so only there can its path be the obstacle.
        let BaseRoute::Ssh { access, .. } = route else {
            return None;
        };
        access.is_user_config().then_some(())?;
        crate::ssh::sign_in_unavailable(&self.control_dir, SharedConnection::Provisioning)
    }

    async fn run_with_input(
        &self,
        route: &BaseRoute,
        argv: &[String],
        input: &[u8],
        timeout: Duration,
        mask_error: &(dyn for<'a> Fn(&'a str) -> String + Sync),
    ) -> anyhow::Result<crate::provisioning::CommandResult> {
        Ok(self
            .execute(
                route,
                SharedConnection::Supervisor,
                argv,
                Some(input),
                timeout,
                None,
                Some(mask_error),
            )
            .await?
            .value)
    }
}

impl SystemPlaceCommands {
    /// Use the host's own SSH client and share the control directory
    /// with provisioning and supervisor connections.
    fn new(control_dir: PathBuf) -> Self {
        Self {
            control_dir,
            #[cfg(test)]
            login: None,
        }
    }

    /// Both input policies use the same route and scrubbing. Keeping this
    /// description separate lets tests inspect every actual argv layer without
    /// starting an SSH connection or a container.
    async fn process(
        &self,
        route: &BaseRoute,
        connection: SharedConnection,
        argv: &[String],
    ) -> anyhow::Result<crate::access::ProcessCommand> {
        // The remote login has its own environment too. Only validated variable
        // names are unset, and argv remains positional data through this shell.
        let mut clean = vec![
            "sh".into(),
            "-c".into(),
            crate::access::CLEAN_PLACE_EXEC.into(),
            "farhelm-place-command".into(),
        ];
        clean.extend_from_slice(argv);
        let mut process = route
            .command(&self.control_dir, connection, RemoteCommand::Argv(&clean))
            .await?;
        if let BaseRoute::Ssh { .. } = route {
            // Quiet user config must not erase the mux refusal before a
            // failed fallback login. Other SSH sharing options stay intact.
            process
                .args
                .splice(0..0, ["-o".into(), "LogLevel=ERROR".into()]);
        }
        Ok(process)
    }

    /// Feed private bytes while the existing capture drains both output pipes.
    /// A bounded/cancelled command must also drop its feeder; a full stdin pipe
    /// cannot retain the secret or keep the operation alive after capture ends.
    #[allow(
        clippy::too_many_arguments,
        reason = "one runner for every mix of connection, private input, evidence and masking"
    )]
    async fn execute(
        &self,
        route: &BaseRoute,
        connection: SharedConnection,
        argv: &[String],
        input: Option<&[u8]>,
        timeout: Duration,
        check: Option<(Check, Option<&str>)>,
        mask_error: Option<impl Fn(&str) -> String>,
    ) -> anyhow::Result<Observation<CommandResult>> {
        let process = self.process(route, connection, argv).await?;
        let ssh = matches!(route, BaseRoute::Ssh { .. });
        let failed =
            |public: String, reason: String, captured: Option<CommandResult>| -> anyhow::Error {
                match check {
                    Some((check, proof)) => {
                        // Only the public context belongs in the cause. The
                        // inline reason can include stderr, which Hosts gets
                        // through its own filtering and line cap (R-SGMFC).
                        let started = captured.is_some();
                        check
                            .evidence(&process, started && ssh, captured.as_ref(), argv, proof)
                            .with_cause(&public)
                            .with_inline(reason)
                            .with_message(public)
                            .into()
                    }
                    None => anyhow::Error::msg(reason),
                }
            };
        let mut command = process.command();
        #[cfg(test)]
        if let Some(login) = self.login {
            assert!(ssh);
            command = login(&process, argv, check.and_then(|(_, proof)| proof));
        }
        command
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        // A local probe can initialize shared Podman helpers. The helm's private
        // variables, and the caller's tmux ones, must not become those helpers'
        // inherited environment.
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("FARHELM_")
                || matches!(name.to_str(), Some("TMUX" | "TMUX_PANE" | "TMUX_TMPDIR"))
            {
                command.env_remove(name);
            }
        }
        crate::provisioning::isolate_process_group(&mut command);
        let mut child = command.spawn().map_err(|e| {
            // No child ran. The local spawn error explains the failure
            // even to callers that cannot see the invocation in Hosts.
            let reason = format!("could not start the container host command: {e}");
            failed(reason.clone(), reason, None)
        })?;
        if let Some((step, proof)) = check {
            Pending::record(|| Pending::Child(step.evidence(&process, ssh, None, argv, proof)));
        }
        // As with the credential uploader, stdin is a byte stream with no
        // terminal. Cancellation drops this future and therefore its pipe too.
        // Move the pipe out before capture takes the child. The input future
        // owns no task, so cancellation cannot leave a detached writer behind.
        let stdin = child.stdin.take();
        let send = async move {
            if let (Some(input), Some(mut stdin)) = (input, stdin) {
                use tokio::io::AsyncWriteExt as _;
                stdin.write_all(input).await?;
                stdin.shutdown().await?;
            }
            Ok::<_, std::io::Error>(())
        };
        tokio::pin!(send);
        let (capture, startup) = crate::provisioning::capture_child_with_marker(
            child,
            timeout,
            "container host command",
            process.marker.as_ref(),
        );
        let _ = IDENTITY_STARTUP.try_with(|slot| slot.set(startup.clone()));
        tokio::pin!(capture);
        let (result, sent) = tokio::select! {
            biased;
            sent = &mut send => (capture.await, sent),
            result = &mut capture => (result, Err(std::io::Error::other("command ended before private input completed"))),
        };
        // The next prerequisite may itself block before spawning.
        // Never attribute that wait to the command that just finished.
        Pending::record(|| Pending::Idle);
        // A failed drain retains only stderr. Mask it before rendered()
        // escapes or shortens the text, including on private script input.
        let result = result.map_err(|e| {
            // Connection attempts log the public reason. Only the local
            // command detail may include the failed drain's stderr.
            let failure = if reads_manager_environment(argv) {
                e.map_stderr(|_| String::new())
            } else if let Some(mask_error) = &mask_error {
                e.map_stderr(mask_error)
            } else {
                e
            };
            failed(
                failure.context.clone(),
                failure.rendered(),
                Some(failure.into_capture_output()),
            )
        })?;
        let evidence = check.map(|(c, proof)| {
            let command = c.evidence(&process, ssh, Some(&result), argv, proof);
            // On exit 255 the SSH diagnosis wins, but an unmatched
            // greeting is still evidence in Hosts (R-H3RQE). Never
            // return those bytes to the proof check or Podman parser.
            if result.code == Some(255)
                && !reads_manager_environment(argv)
                && startup.failure(false).is_some()
            {
                with_startup_excerpt(command, startup.excerpt(), mask_error.as_ref(), None)
            } else {
                command
            }
        });
        if let BaseRoute::Ssh { name, .. } = route
            && result.code == Some(255)
            && crate::transport::ssh_session_refused(result.stderr.as_bytes())
        {
            return Err(session_limit(name, check.map(|(c, _)| c), evidence));
        }
        // Leave 255 to the SSH failure paths (R-3WMEJ). Any other status before the
        // marker can be the startup file's, even the 1 that Podman uses
        // for absence. Fail before checking the proof or the stdin write.
        if result.code != Some(255)
            && let Some(noise) = startup.failure(false)
        {
            let private = reads_manager_environment(argv);
            let mut output = result;
            let public = noise.to_string();
            let reason = if private {
                public.clone()
            } else {
                if let Some(mask) = &mask_error {
                    output.stderr = mask(&output.stderr);
                }
                command_failure(&public, &output)
            };
            let Some(command) = evidence else {
                return Err(PlaceStartupFailure {
                    noise,
                    message: reason,
                }
                .into());
            };
            let command = startup_check_failure(
                command,
                noise,
                reason,
                (!private).then(|| startup.excerpt()),
                mask_error.as_ref(),
            );
            // Only prerequisite readers replace the diagnosis with
            // fixed text. Give them the typed cause to pass through.
            return Err(if matches!(check, Some((Check::Probe, _))) {
                anyhow::Error::new(command).context(PlaceStartupFailure {
                    noise,
                    message: public,
                })
            } else {
                command.into()
            });
        }
        // A child that refused the command before reading stdin can also
        // break the pipe. Let the caller check its proof and mask its stderr.
        if result.code == Some(0) {
            sent.context("the container host command did not receive its input")?;
        }
        Ok(Observation {
            value: result,
            evidence,
        })
    }
}

/// Only the prerequisite reader needs a typed refusal to distinguish
/// the safe hint from arbitrary output. It consumes the marker before
/// returning the error. Lifecycle failures go directly to callers that
/// print the whole chain, so the public message must occur only once.
fn session_limit(
    place: &crate::access::PlaceName,
    check: Option<Check>,
    evidence: Option<CommandFailure>,
) -> anyhow::Error {
    let refusal = crate::transport::SessionLimitRefusal::at(place);
    match evidence {
        Some(command) if matches!(check, Some(Check::Probe)) => {
            anyhow::Error::new(command).context(refusal)
        }
        Some(command) => check_failure(refusal.to_string(), Some(command)),
        None => refusal.into(),
    }
}

/// Provider tests inspect the exact system runner's complete process argv,
/// including SSH wrapping, without starting a process or using ambient PATH.
#[cfg(test)]
pub(super) async fn lowered_command_for_test(
    control_dir: &Path,
    route: &BaseRoute,
    argv: &[String],
) -> anyhow::Result<crate::access::ProcessCommand> {
    SystemPlaceCommands::new(control_dir.into())
        .process(route, SharedConnection::Supervisor, argv)
        .await
}

/// Model the shell's admission before passing argv to a scripted engine.
/// The production method still checks and removes the returned proof.
#[cfg(test)]
pub(crate) async fn simulate_verified_place<'a, F, Fut>(
    argv: &'a [String],
    observed: &str,
    execute: F,
) -> anyhow::Result<crate::provisioning::CommandResult>
where
    F: FnOnce(&'a [String]) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<crate::provisioning::CommandResult>>,
{
    if argv.get(2).map(String::as_str) != Some(VERIFY_PLACE_AND_EXEC) {
        return execute(argv).await;
    }
    let identity = parse_place_identity(observed).expect("a scripted endpoint has an identity");
    if argv[4] != place_digest(&identity, &argv[5], PlaceDigest::Check) {
        return Ok(crate::provisioning::CommandResult {
            code: Some(125),
            signal: None,
            stdout: Vec::new(),
            stderr: String::new(),
        });
    }
    let mut output = execute(&argv[6..]).await?;
    output.stdout.splice(
        ..0,
        place_digest(&identity, &argv[5], PlaceDigest::Proof)
            .into_bytes()
            .into_iter()
            .chain(*b"\n"),
    );
    Ok(output)
}

/// The stdin/temporary cleanup contract can be exercised without a container
/// engine. Only an owned local shell is started; the route and capture are real.
#[cfg(test)]
pub(super) async fn private_input_for_test(
    control_dir: &Path,
    argv: &[String],
    input: &[u8],
    mask_error: impl Fn(&str) -> String + Sync,
) -> anyhow::Result<crate::provisioning::CommandResult> {
    PodmanPlaces::new(control_dir)
        .command_with_input(
            &BaseRoute::Local,
            argv,
            None,
            input,
            Duration::from_secs(10),
            mask_error,
        )
        .await
}

struct CachedProbe {
    route: BaseRoute,
    check_id: u64,
    /// Survives a failed check even though that check temporarily hides the
    /// warning. Dropping the probe on Adopt or retarget forgets both.
    confirmed_lingering_off: Option<(PodmanPlaceIdentity, String)>,
    checked_at: u64,
    observed: Instant,
    result: Result<ReadyPlace, String>,
    /// Published and invalidated with the route-bound result. The GUI
    /// can show its inline diagnosis. Admission uses the public reason.
    failure: Option<CommandFailure>,
    /// A place can run commands for existing containers while refusing new work.
    admission_refusal: Option<String>,
}

/// A check that couldn't identify the account says nothing about the last
/// warning. Once it can identify it, even an unreadable setting on a *different*
/// account is enough to retire the old account's warning and command.
fn confirmed_off(
    previous: Option<&CachedProbe>,
    result: &Result<ReadyPlace, String>,
) -> Option<(PodmanPlaceIdentity, String)> {
    let previous = previous.and_then(|probe| probe.confirmed_lingering_off.as_ref());
    let Ok(ReadyPlace {
        identity: Ok(identity),
        lingering,
        ..
    }) = result
    else {
        return previous.cloned();
    };
    match lingering {
        Lingering::Off { admin_command } => Some((identity.clone(), admin_command.clone())),
        Lingering::On => None,
        Lingering::Unknown => previous.filter(|(known, _)| known == identity).cloned(),
    }
}

#[derive(Default)]
struct Cache {
    /// Advance on publication, including a failed check. Invalidation drops
    /// the result but must never let the next one reuse its number.
    last_check_id: u64,
    probes: HashMap<HostId, CachedProbe>,
    /// The current task's permit. A retarget removes it so the next request
    /// starts a new probe even if the old route is still answering.
    refreshing: HashMap<HostId, Arc<Mutex<Pending>>>,
}

/// One helm's probe cache and in-flight admission. Refresh tasks retain the
/// service until they publish an observation, even if the requesting client goes away.
pub(crate) struct PodmanPlaces {
    /// Targets are comparable across checks in one helm only. Never export
    /// the machine id or let someone test guesses about it against the view.
    lingering_key: [u8; 32],
    commands: Arc<dyn PlaceCommands>,
    cache: Mutex<Cache>,
    /// Wakes the helm's own waiters ([`Self::runtime`], [`Self::fresh`]).
    changed: tokio::sync::Notify,
    /// Serialize claim writes with publishing their verdicts, so a probe
    /// cannot advertise a claim after another probe has transferred it.
    claim_publication: tokio::sync::Mutex<()>,
    /// Publish through the manager's feed and consult its ordinary host actors
    /// without keeping the manager alive. Before AppState adopts this cache,
    /// there is no GUI to wake. Its first snapshot reads the current check.
    manager: OnceLock<Weak<ConnectionManager>>,
}

impl PodmanPlaces {
    /// Production commands use this helm's ordinary shared SSH control directory.
    pub(crate) fn new(control_dir: &Path) -> Arc<Self> {
        Self::with_commands(Arc::new(SystemPlaceCommands::new(control_dir.into())))
    }

    /// Tests inject command observations instead of process-global environment.
    pub(crate) fn with_commands(commands: Arc<dyn PlaceCommands>) -> Arc<Self> {
        let mut lingering_key = [0; 32];
        getrandom::fill(&mut lingering_key).expect("reading operating-system randomness");
        Arc::new(Self {
            lingering_key,
            commands,
            cache: Mutex::new(Cache::default()),
            changed: tokio::sync::Notify::new(),
            claim_publication: tokio::sync::Mutex::new(()),
            manager: OnceLock::new(),
        })
    }

    /// Attach to the helm that owns these checks. One cache serves one helm,
    /// so a second AppState over the same delivery service cannot redirect it.
    pub(crate) fn publish_to(self: &Arc<Self>, manager: &Arc<ConnectionManager>) {
        if self.manager.set(Arc::downgrade(manager)).is_ok() {
            manager.set_podman_places(Arc::downgrade(self));
        }
    }

    /// Adoption holds this across the registry commit, probe invalidation
    /// and withdrawal of the old actor state.
    pub(crate) async fn lock_claim_publication(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.claim_publication.lock().await
    }

    /// Bump the feed for a change a host entry shows. Callers hold no cache
    /// lock: the re-read this wakes takes it.
    fn announce(&self) {
        if let Some(manager) = self.manager.get().and_then(Weak::upgrade) {
            manager.events().bump();
        }
    }

    /// Release a place claim and invalidate its probe before publishing the
    /// registry edit. A probe in flight during the change cannot reclaim the
    /// old endpoint if the entry is edited back to the same destination.
    pub(crate) async fn retarget(
        &self,
        store: &HelmStore,
        host: HostId,
        destination: &str,
    ) -> anyhow::Result<()> {
        let _published = self.claim_publication.lock().await;
        if store
            .update_ssh_destination_changed(host, destination)
            .await?
        {
            self.invalidate_check(host);
        }
        Ok(())
    }

    /// [`Self::retarget`] for a host that containers or recipe images need,
    /// to an address confirmed to reach `identity` ([`Self::identify`]). The
    /// claim stays, since it names a machine that has not changed; the cached
    /// check goes, because it was made over the address being replaced.
    pub(crate) async fn retarget_confirmed(
        &self,
        store: &HelmStore,
        row: &HostRow,
        destination: &str,
        identity: &PodmanPlaceIdentity,
    ) -> anyhow::Result<()> {
        let _published = self.claim_publication.lock().await;
        store
            .update_confirmed_ssh_destination(row, destination, identity)
            .await?;
        self.invalidate_check(row.id);
        Ok(())
    }

    /// Ask whatever answers on `route` whether it is the machine and account
    /// `identity`, over `connection`, by `deadline`. Without an identity to
    /// compare, a successful command is [`PlaceAnswer::Unconfirmed`]. A
    /// command that started but lost its connection is still an answer
    /// ([`PlaceAnswer::SessionRefused`]). So is a login shell that exited
    /// without running the command, even if it printed nothing.
    ///
    /// Runs the guard every container command runs behind, around a command
    /// that does nothing, and never asks the user anything. The answer is about
    /// this route at this moment. It is not cached and does not count as a check
    /// of the place (R-A7PQ3), because the route may never be saved.
    pub(crate) async fn identify(
        &self,
        route: &BaseRoute,
        connection: SharedConnection,
        identity: Option<&PodmanPlaceIdentity>,
        deadline: tokio::time::Instant,
    ) -> PlaceAnswer {
        let argv = ["true".to_owned()];
        // A proof exists only with the guard that prints it. The runner takes one
        // as the sign that the command is guarded, so the plain command must not
        // be sent with a made-up proof.
        let (wrapped, proof) = match identity {
            Some(identity) => {
                let (wrapped, proof) = verified_argv(&argv, identity);
                (wrapped, Some(proof))
            }
            None => (argv.to_vec(), None),
        };
        let proof = proof.as_deref();
        let timeout = deadline.saturating_duration_since(tokio::time::Instant::now());
        let run = async {
            match connection {
                SharedConnection::Supervisor => {
                    self.commands
                        .run_bounded(route, &wrapped, timeout, proof)
                        .await
                }
                SharedConnection::Provisioning => {
                    self.commands
                        .run_on_setup_connection(route, &wrapped, timeout, proof)
                        .await
                }
            }
        };
        let mut refused = false;
        // The outer deadline also covers preparing the route. It can
        // cancel capture after the shell answered. Without a recorded identity
        // the SSH start marker alone rules out Forget (R-S6JK2). A local reader
        // starts matched and a guarded command still owes its own proof.
        // `unstarted` means a remote shell ended without ever printing that marker.
        let (outcome, answered, unstarted) = IDENTITY_STARTUP
            .scope(std::cell::OnceCell::new(), async {
                let outcome = tokio::time::timeout_at(deadline, run).await;
                let answered = IDENTITY_STARTUP.with(|slot| {
                    slot.get().is_some_and(|startup| {
                        startup.failure(true).is_some()
                            || (proof.is_none()
                                && matches!(route, BaseRoute::Ssh { .. })
                                && startup.matched())
                    })
                });
                let unstarted = IDENTITY_STARTUP
                    .with(|slot| slot.get().is_some_and(|startup| !startup.matched()));
                (outcome, answered, unstarted)
            })
            .await;
        let reason = match outcome {
            Err(_) if answered => return PlaceAnswer::SessionRefused("timed out".into()),
            Err(_) => "timed out".to_owned(),
            Ok(Err(error))
                if answered
                    || error.is::<crate::transport::SessionLimitRefusal>()
                    || error.is::<PlaceStartupFailure>() =>
            {
                return PlaceAnswer::SessionRefused(shown_failure(&format!("{error:#}")));
            }
            Ok(Err(error)) => shown_failure(&format!("{error:#}")),
            Ok(Ok(result))
                if proof.is_some_and(|proof| result.stdout.starts_with(proof.as_bytes())) =>
            {
                return PlaceAnswer::Confirmed;
            }
            // SSH's own failure, or a client that was killed. Any other status
            // came from the machine at the other end.
            Ok(Ok(result)) if matches!(result.code, None | Some(255)) => {
                refused = sign_in_refused(&result.stderr);
                let stderr = match proof {
                    Some(proof) => scrub_challenge(&result.stderr, &wrapped, proof),
                    None => result.stderr.clone(),
                };
                let stderr = shown(&stderr);
                let status = result.failure_status();
                if stderr.is_empty() {
                    status
                } else {
                    format!("{status}: {}", stderr.replace('\n', " "))
                }
            }
            // The unguarded command always succeeds if the shell runs it. A silent
            // early exit would stop ordinary cleanup too. Status 255 went to the
            // arm above because it can't be told from SSH's own failure.
            Ok(Ok(result)) if proof.is_none() && (unstarted || result.code != Some(0)) => {
                return PlaceAnswer::SessionRefused("the login shell did not run the check".into());
            }
            Ok(Ok(_)) => return PlaceAnswer::Unconfirmed,
        };
        let cannot_ask = (connection == SharedConnection::Provisioning)
            .then(|| self.commands.setup_sign_in_unavailable(route))
            .flatten();
        let reason = match cannot_ask {
            // SSH's own message may already end in a period.
            Some(cannot_ask) => format!("{}. {cannot_ask}", reason.trim_end_matches('.')),
            None => reason,
        };
        if answered {
            // SSH's failure stays the reason shown, but the login shell printed
            // something or started the command, so the host did answer
            // (R-S6JK2). This comes before the sign-in check, which only
            // matches phrases: an `ssh` that a startup file runs itself can
            // print the same ones.
            PlaceAnswer::SessionRefused(reason)
        } else if refused {
            PlaceAnswer::SignInRefused(reason)
        } else {
            PlaceAnswer::NoAnswer(reason)
        }
    }

    /// Serializes with probe publication just like a destination edit. Both can change the endpoint.
    pub(crate) async fn set_ssh_tailscale(
        &self,
        store: &HelmStore,
        row: &HostRow,
        tailscale: bool,
    ) -> anyhow::Result<()> {
        let _published = self.claim_publication.lock().await;
        if store.set_ssh_tailscale(row, tailscale).await? {
            self.invalidate_check(row.id);
        }
        Ok(())
    }

    /// Invalidate cached and pending checks under the claim-publication lock.
    pub(crate) fn invalidate_check(&self, host: HostId) {
        let mut cache = self.cache.lock().unwrap();
        cache.probes.remove(&host);
        if let Some(permit) = cache.refreshing.remove(&host) {
            *permit.lock().unwrap() = Pending::Revoked;
        }
        self.changed.notify_waiters();
    }

    /// Read locally without waiting on a host. A changed endpoint has no current
    /// result, regardless of the timestamp of the previous endpoint's probe.
    /// Pass the registry snapshot that supplied `row` to name the current
    /// holder even if the collision outlived the original claim.
    pub(crate) fn view(&self, row: &HostRow, rows: &[HostRow]) -> anyhow::Result<ProbeView> {
        self.view_for(row, rows, ProbeAudience::Desktop)
    }

    /// Select the diagnosis under the same lock as the decision. An
    /// admission refusal can supersede an identity failure, so a displaced
    /// claim must not keep showing an earlier command's diagnostic.
    pub(super) fn view_for(
        &self,
        row: &HostRow,
        rows: &[HostRow],
        audience: ProbeAudience,
    ) -> anyhow::Result<ProbeView> {
        let route = base_route(row)?;
        let ordinary_state = self.ordinary_state(row);
        let duplicate_identity = match &ordinary_state {
            Some(HostState::Duplicate { identity, .. }) => Some(DuplicateIdentityRefusal {
                identity: identity.clone(),
                holder_name: duplicate_holder_in_rows(rows, row.id, identity).map(|(_, name)| name),
                surface: DuplicateIdentitySurface::ContainerCheck,
            }),
            _ => None,
        };
        let ordinary_refusal = duplicate_identity
            .as_ref()
            .map(duplicate_refusal_text)
            .or_else(|| {
                ordinary_state
                    .as_ref()
                    .and_then(ordinary_identity_refusal)
                    .map(str::to_owned)
            });
        let cache = self.cache.lock().unwrap();
        // The registry can show a new installation before Adopt clears the
        // old check. The old actor cannot vouch for a snapshot of that row.
        let current_actor = ordinary_state.is_some() || self.manager.get().is_none();
        let probe = cache
            .probes
            .get(&row.id)
            .filter(|probe| current_actor && probe.route == route);
        let ready = probe.and_then(|probe| probe.result.as_ref().ok());
        let reason = ordinary_refusal.or_else(|| {
            let probe = probe?;
            let (reason, failure) = match &probe.result {
                Err(reason) => (reason, probe.failure.as_ref()),
                Ok(ready) => {
                    let reason = probe.admission_refusal.as_ref()?;
                    let failure = ready
                        .identity_failure
                        .as_ref()
                        .filter(|_| ready.identity.as_ref().err() == Some(reason));
                    (reason, failure)
                }
            };
            if matches!(audience, ProbeAudience::Desktop)
                && let Some(inline) = failure.and_then(CommandFailure::inline)
            {
                return Some(inline.to_owned());
            }
            Some(reason.clone())
        });
        // A host that cannot be used says why instead. Its sessions' fate at
        // logout matters only once something can run there.
        let usable = ready.is_some() && reason.is_none();
        let warning = probe
            .filter(|_| usable)
            .and_then(|probe| probe.confirmed_lingering_off.as_ref());
        Ok(ProbeView {
            check_id: probe.map(|probe| probe.check_id),
            checked_at: probe.map(|probe| probe.checked_at),
            refreshing: cache.refreshing.contains_key(&row.id),
            usable,
            reason,
            duplicate_identity,
            lingering_command: warning.map(|(_, command)| command.clone()),
            lingering_target: warning.map(|(identity, _)| self.lingering_target(row.id, identity)),
            lingering_unverified: warning.is_some()
                && ready.is_some_and(|ready| ready.lingering == Lingering::Unknown),
            architecture: ready.map(|ready| ready.architecture.clone()),
            version: ready.map(|ready| ready.version.clone()),
        })
    }

    /// Preparation consumes exactly the place observation that passed the probe.
    /// Stale results and retargeted endpoints require a background refresh first.
    pub(crate) fn ready(&self, row: &HostRow) -> anyhow::Result<ReadyPlace> {
        let route = base_route(row)?;
        let ordinary_state = self.ordinary_state(row);
        let ordinary_refusal = ordinary_state.as_ref().and_then(ordinary_identity_refusal);
        let cache = self.cache.lock().unwrap();
        let probe = cache
            .probes
            .get(&row.id)
            .filter(|probe| probe.route == route && probe.observed.elapsed() <= FRESH_FOR)
            .context("the container host needs a fresh Podman check")?;
        let ready = probe.result.clone().map_err(anyhow::Error::msg)?;
        if let Some(reason) = ordinary_refusal.or(probe.admission_refusal.as_deref()) {
            anyhow::bail!("{reason}");
        }
        Ok(ready)
    }

    /// Orphan discovery scans already observed capabilities without scheduling
    /// new checks or treating new-work refusal as loss of command access.
    pub(super) fn runtime_observed(&self, row: &HostRow) -> anyhow::Result<bool> {
        let route = base_route(row)?;
        Ok(self
            .cache
            .lock()
            .unwrap()
            .probes
            .get(&row.id)
            .is_some_and(|probe| probe.route == route && probe.result.is_ok()))
    }

    /// A host that runs Podman without a supervisor uses its place claim alone.
    /// An actor's refusal applies only to the registry entry it observed.
    fn ordinary_state(&self, row: &HostRow) -> Option<HostState> {
        self.manager.get()?.upgrade()?.state_for_registry_row(row)
    }

    /// A refusal on the probing entry rules out taking ownership. Otherwise
    /// read the incumbent only on a collision. Its duplicate hello can
    /// identify the ordinary owner even when that owner's supervisor is
    /// unreachable. Any other refusal needs the challenger's own live hello
    /// before the store rechecks both rows and can transfer an unused claim.
    /// The initial collision keeps the prior claim until that decision so a
    /// resource registered between the two writes keeps its place.
    async fn settle_claim(
        &self,
        store: &HelmStore,
        row: &HostRow,
        identity: &PodmanPlaceIdentity,
        ordinary_state: Option<HostState>,
    ) -> anyhow::Result<Option<PlaceClaim>> {
        // A duplicate hello can leave this entry without a recorded
        // identity. Waiting for Retry could let first contact record the
        // new installation before another check can revoke the old choices.
        if ordinary_state
            .as_ref()
            .is_some_and(is_ordinary_identity_refusal)
        {
            if row.host_identity.is_none() {
                return store
                    .release_refused_podman_place(row, identity.clone())
                    .await;
            }
            return Ok(Some(PlaceClaim::Refused));
        }
        let verified_supervisor = match ordinary_state {
            Some(HostState::Connected { identity, .. }) => identity,
            _ => None,
        };
        let claim = store
            .try_claim_podman_place(row, identity.clone(), verified_supervisor.clone())
            .await?;
        let Some(PlaceClaim::Twin { owner, .. }) = &claim else {
            return Ok(claim);
        };
        let incumbent = current_row(store, *owner).await.ok();
        let verified = incumbent.as_ref().and_then(|incumbent| {
            match self.ordinary_state(incumbent) {
                Some(HostState::Duplicate { twin, identity }) if twin == row.id => Some(identity),
                // These refusals can show that the incumbent is barred from new work.
                // The challenger needs its own verified hello to take the claim.
                Some(
                    HostState::Duplicate { .. }
                    | HostState::IdentityMismatch { .. }
                    | HostState::IdentityUnverified { .. },
                ) => verified_supervisor.clone(),
                _ => None,
            }
        });
        let refused = incumbent.as_ref().filter(|_| verified.is_some());
        store
            .claim_podman_place(
                row,
                identity.clone(),
                verified.or(verified_supervisor),
                refused,
            )
            .await
    }

    /// Reconnection cannot depend on somebody opening the launcher. Runtime
    /// accepts an older success for the current endpoint, and refreshes only
    /// this place on a miss. The refresh survives a timed-out actor attempt.
    ///
    /// `expected` is the identity the caller's resources were made on (a
    /// session container's binding, a recipe's place claim). A cached success
    /// for another identity is a miss too: the route's text is unchanged but
    /// it now reaches another machine or account (`~/.ssh/config` re-pointed,
    /// say). One refresh follows; if the place still differs the caller gets
    /// [`CONTAINER_PLACE_UNVERIFIED`], and once the destination is restored the
    /// next refresh matches again, so existing containers recover without a
    /// second cache keyed by identity.
    pub(crate) async fn runtime(
        self: &Arc<Self>,
        store: &HelmStore,
        host: HostId,
        expected: Option<&PodmanPlaceIdentity>,
    ) -> anyhow::Result<(BaseRoute, ReadyPlace)> {
        tokio::time::timeout(Duration::from_secs(30), async {
            let mut requested = false;
            loop {
                let changed = self.changed.notified();
                tokio::pin!(changed);
                changed.as_mut().enable();
                let row = current_row(store, host).await?;
                let route = base_route(&row)?;
                let cached = {
                    self.cache
                        .lock()
                        .unwrap()
                        .probes
                        .get(&host)
                        .filter(|probe| probe.route == route)
                        .map(|probe| (probe.result.clone(), probe.failure.clone()))
                };
                if let Some((result, failure)) = cached {
                    let settled =
                        || requested && !self.cache.lock().unwrap().refreshing.contains_key(&host);
                    match result {
                        Ok(ready)
                            if expected
                                .is_none_or(|want| ready.identity.as_ref().ok() == Some(want)) =>
                        {
                            return Ok((route, ready));
                        }
                        // A check that could not read the identity at all says why,
                        // rather than blaming a moved destination.
                        Ok(ReadyPlace {
                            identity: Err(reason),
                            identity_failure,
                            ..
                        }) if expected.is_some() && settled() => {
                            return Err(cached_failure(reason, identity_failure));
                        }
                        Ok(_) if settled() => anyhow::bail!(place_unverified(&route)),
                        Err(reason) if settled() => return Err(cached_failure(reason, failure)),
                        Ok(_) | Err(_) => {}
                    }
                }
                self.refresh(store.clone(), host).await?;
                requested = true;
                changed.await;
                Pending::record(|| Pending::Idle);
            }
        })
        .await
        .context("the container host's Podman check did not finish in time")?
    }

    /// Launch/preparation needs recent capabilities. Refresh one stale place
    /// and join its current task without waiting on any unrelated host.
    ///
    /// The row returned is the registry entry the admission was confirmed
    /// against. A caller that records ownership afterwards fences that write
    /// to this row (and the identity in the observation) rather than looking
    /// the host up again: by then a retarget or an SSH mode change may have
    /// replaced the settings that passed.
    pub(crate) async fn fresh(
        self: &Arc<Self>,
        store: &HelmStore,
        host: HostId,
    ) -> anyhow::Result<(HostRow, ReadyPlace)> {
        if let Ok(ready) = self.confirm_cached_admission(store, host).await {
            return Ok(ready);
        }
        tokio::time::timeout(Duration::from_secs(30), async {
            self.refresh(store.clone(), host).await?;
            self.wait_for_check(host).await;
            self.confirm_cached_admission(store, host).await
        })
        .await
        .context("the container host's fresh Podman check did not finish in time")?
    }

    /// An explicit route edit releases the claim in storage. Even if the
    /// route later returns to the same text, only a new probe can claim it.
    async fn confirm_cached_admission(
        &self,
        store: &HelmStore,
        host: HostId,
    ) -> anyhow::Result<(HostRow, ReadyPlace)> {
        let _published = self.claim_publication.lock().await;
        let row = current_row(store, host).await?;
        let ready = self.ready(&row)?;
        let identity = ready.identity.clone().map_err(anyhow::Error::msg)?;
        anyhow::ensure!(
            store.owns_podman_place(row.clone(), identity).await?,
            "{CLAIM_NEEDS_REFRESH}"
        );
        Ok((row, ready))
    }

    /// A new session container inherits the place's environment at setup.
    /// Cached capabilities can outlive a change to the manager's settings.
    /// With an identity, the read goes through the place proof, so a moved
    /// route cannot hand another host's proxy values to the new container.
    pub(super) async fn creation_proxy(
        &self,
        store: &HelmStore,
        host: HostId,
        identity: Option<&PodmanPlaceIdentity>,
    ) -> anyhow::Result<BTreeMap<String, String>> {
        let route = base_route(&current_row(store, host).await?)?;
        read_proxy(self.commands.as_ref(), &route, identity).await
    }

    /// Check the same proof as for an ordinary provider command. A
    /// missing proof is a failed check with command evidence even when
    /// the exit code on its own would mean the container is absent.
    pub(super) async fn observe(
        &self,
        route: &BaseRoute,
        argv: &[String],
        identity: Option<&PodmanPlaceIdentity>,
        timeout: Duration,
        check: Check,
    ) -> anyhow::Result<Observation<CommandResult>> {
        let Some(identity) = identity else {
            return self
                .commands
                .observe(route, argv, timeout, check, None)
                .await;
        };
        let (wrapped, proof) = verified_argv(argv, identity);
        let result = self
            .commands
            .observe(route, &wrapped, timeout, check, Some(&proof))
            .await?;
        let evidence = result.evidence.clone();
        // Only the guard's silent refusal has a fixed remedy. The other
        // missing-proof error quotes stderr even if the shell exited 0.
        let refused = guard_refused(&result.value);
        let value = result.validate_answer(refused, |result| {
            accept_verified(route, result, &wrapped, &proof, shown)
        })?;
        Ok(Observation { value, evidence })
    }

    /// Commands outside connection checks need no display copy of their output.
    pub(crate) async fn command(
        &self,
        route: &BaseRoute,
        argv: &[String],
        identity: Option<&PodmanPlaceIdentity>,
        timeout: Duration,
    ) -> anyhow::Result<crate::provisioning::CommandResult> {
        match identity {
            Some(identity) => {
                self.commands
                    .run_verified(route, argv, identity, timeout)
                    .await
            }
            None => self.commands.run_bounded(route, argv, timeout, None).await,
        }
    }

    /// Bind the button to the entry and the machine and account behind it.
    /// All four inputs have fixed widths. The key is private to this use and
    /// the target survives a refresh of the same account (R-1PB86).
    fn lingering_target(&self, host: HostId, identity: &PodmanPlaceIdentity) -> String {
        let digest = Sha256::new()
            .chain_update(self.lingering_key)
            .chain_update(host.to_be_bytes())
            .chain_update(identity.machine_id.as_bytes())
            .chain_update(identity.uid.to_be_bytes())
            .finalize();
        digest.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// A check can identify a replacement even when it refuses new work
    /// there. Don't lose that distinction to the admission error.
    fn lingering_target_changed(&self, host: HostId, target: &str) -> bool {
        self.cache
            .lock()
            .unwrap()
            .probes
            .get(&host)
            .and_then(|probe| probe.result.as_ref().ok())
            .and_then(|ready| ready.identity.as_ref().ok())
            .is_some_and(|identity| self.lingering_target(host, identity) != target)
    }

    /// Turn lingering on for the account at container host `host`, because the
    /// user pressed the button beside the warning. Nothing else may
    /// call this: the setting covers everything the account runs there, so
    /// a check must never change it (R-8A4M7).
    ///
    /// Admission may refresh an expired check and claim a replacement
    /// machine. Compare the result with the button, then require the same
    /// identity in the shell in case the cached result was still fresh
    /// when the address moved. A place that cannot be confirmed
    /// fails with that check's own error. A host that ran the command and
    /// refused it fails in fixed words, without the host's stderr; the warning
    /// stays and already shows what an administrator can run.
    ///
    /// Success and uncertain outcomes (a lost connection, a timeout) start
    /// a background check. Only a reading of "on" clears the warning for
    /// that account. A refusal from the identity guard waits for a new check
    /// so the reply can explain a change of account. A refusal from
    /// `loginctl` itself needs no new check.
    pub(crate) async fn enable_lingering(
        self: &Arc<Self>,
        store: &HelmStore,
        host: HostId,
        target: &str,
    ) -> anyhow::Result<()> {
        let (row, ready) = match self.fresh(store, host).await {
            Err(_) if self.lingering_target_changed(host, target) => {
                return Err(lingering_mismatch(host));
            }
            result => result?,
        };
        let identity = ready.identity.map_err(anyhow::Error::msg)?;
        if self.lingering_target(host, &identity) != target {
            return Err(lingering_mismatch(host));
        }
        let argv = ["sh", "-c", ENABLE_LINGER_SCRIPT].map(str::to_owned);
        let result = self
            .command(
                &base_route(&row)?,
                &argv,
                Some(&identity),
                LINGERING_ENABLE_TIMEOUT,
            )
            .await;
        let (outcome, host_said_no) = match result {
            Ok(result) if result.code == Some(0) => (Ok(()), false),
            Ok(result) => {
                // The reply carries fixed words only, so the log is the one
                // place that says what the host answered.
                tracing::warn!(
                    host,
                    code = ?result.code,
                    stderr = %linger_log_stderr(&result.stderr),
                    "a container host did not turn lingering on"
                );
                let reason = linger_failure_reason(result.code, &result.stderr);
                let host_said_no = reason.is_some();
                let reason = reason.unwrap_or_else(|| "Lingering could not be enabled".to_owned());
                let refused = crate::SupervisorError::helm(
                    farhelm_proto::ErrorKind::Internal,
                    format!("{reason}."),
                );
                (Err(refused.into()), host_said_no)
            }
            Err(error) if is_place_unverified(&error) => {
                // Publish *before* replying. Otherwise this check could erase
                // the guard's refusal even when the recheck itself failed.
                match self.check_again(store.clone(), host).await {
                    Ok(()) => {
                        self.wait_for_check(host).await;
                        if self.lingering_target_changed(host, target) {
                            return Err(lingering_mismatch(host));
                        }
                    }
                    Err(error) => tracing::warn!(host, %error, "could not recheck container host"),
                }
                // An inconclusive check cannot establish a mismatch. Keep
                // the guard's full explanation, including the SSH remedy.
                return Err(crate::SupervisorError::helm(
                    farhelm_proto::ErrorKind::Conflict,
                    format!("{error:#}"),
                )
                .into());
            }
            Err(error) => (Err(error), false),
        };
        if host_said_no {
            return outcome;
        }
        let (places, store) = (Arc::clone(self), store.clone());
        tokio::spawn(async move {
            if let Err(error) = places.check_again(store, host).await {
                tracing::warn!(host, %error, "no container host check after turning lingering on");
            }
        });
        outcome
    }

    /// Start a check that sees what was just changed on the host. A check
    /// already running may have read the old state, and [`Self::refresh`]
    /// would only join it, so let it end first.
    async fn check_again(self: &Arc<Self>, store: HelmStore, host: HostId) -> anyhow::Result<()> {
        self.wait_for_check(host).await;
        self.refresh(store, host).await
    }

    /// Also returns on invalidation. Callers must consult the current cache
    /// after waking, since the host may have moved while the check ran.
    async fn wait_for_check(&self, host: HostId) {
        loop {
            let changed = self.changed.notified();
            tokio::pin!(changed);
            changed.as_mut().enable();
            if !self.cache.lock().unwrap().refreshing.contains_key(&host) {
                return;
            }
            changed.await;
        }
    }

    /// Private script bytes never enter the command description. Callers keep
    /// the same place route, output bounds and cleanup ownership as commands.
    /// With an identity the command goes through the same place proof as
    /// [`PodmanPlaces::command`]. The input still travels to whatever answers
    /// the route, since it is not withheld until the proof arrives; on a wrong
    /// host the guard exits before any command reads it (R-420ZY accepts
    /// this rather than a two-phase exchange). A missing proof can itself
    /// produce a diagnostic, so mask private values before taking its tail.
    pub(crate) async fn command_with_input(
        &self,
        route: &BaseRoute,
        argv: &[String],
        identity: Option<&PodmanPlaceIdentity>,
        input: &[u8],
        timeout: Duration,
        mask_error: impl Fn(&str) -> String + Sync,
    ) -> anyhow::Result<crate::provisioning::CommandResult> {
        let Some(identity) = identity else {
            return self
                .commands
                .run_with_input(route, argv, input, timeout, &mask_error)
                .await;
        };
        let (wrapped, proof) = verified_argv(argv, identity);
        let output = self
            .commands
            .run_with_input(route, &wrapped, input, timeout, &|stderr| {
                mask_error(&scrub_challenge(stderr, &wrapped, &proof))
            })
            .await?;
        accept_verified(route, output, &wrapped, &proof, |stderr| {
            shown(&mask_error(stderr))
        })
    }

    /// Schedule only this host and return immediately. The current row is read
    /// again before execution, and a stale observation cannot replace a result
    /// for a different route. Requests join the current check for a host.
    pub(crate) async fn refresh(
        self: &Arc<Self>,
        store: HelmStore,
        host: HostId,
    ) -> anyhow::Result<()> {
        let row = current_row(&store, host).await?;
        base_route(&row)?;
        let permit = {
            let mut cache = self.cache.lock().unwrap();
            // Observe the exact permit admitted or joined under this lock.
            // The probe can predate this actor and outlive its deadline.
            let entry = cache.refreshing.entry(host);
            let joined = matches!(entry, std::collections::hash_map::Entry::Occupied(_));
            let permit = entry.or_default();
            Pending::record(|| Pending::Refresh(Arc::downgrade(permit)));
            if joined {
                return Ok(());
            }
            Arc::clone(permit)
        };
        // Only an admitted check changes the view (`refreshing` turns on); a
        // joined one changes nothing and so announces nothing.
        self.announce();
        let service = Arc::clone(self);
        tokio::spawn(async move {
            let refreshing = Refreshing {
                service: Arc::clone(&service),
                host,
                permit,
            };
            let Ok(row) = current_row(&store, host).await else {
                return;
            };
            // A place check can start its own shared SSH connection. Wait for
            // a route edit, then check that this probe still owns its permit.
            let lock = service
                .manager
                .get()
                .and_then(Weak::upgrade)
                .map(|manager| manager.ssh_route_lock(host));
            let _routing = match (row.kind, lock) {
                (crate::store::HostKind::Ssh, Some(lock)) => Some(lock.read_owned().await),
                _ => None,
            };
            if !refreshing.is_current(&service.cache.lock().unwrap()) {
                return;
            }
            let Ok(row) = current_row(&store, host).await else {
                return;
            };
            let Ok(route) = base_route(&row) else { return };
            let dialed_as = DialedAs::of(&row);
            let result = ACTIVE
                .scope(
                    Arc::clone(&refreshing.permit),
                    probe_inner(service.commands.as_ref(), &route),
                )
                .await;
            let failure = result
                .as_ref()
                .err()
                .and_then(|e| e.downcast_ref::<CommandFailure>().cloned());
            let result = result.map_err(|e| e.to_string());
            let _published = service.claim_publication.lock().await;
            if !refreshing.is_current(&service.cache.lock().unwrap()) {
                return;
            }
            let Ok(current) = current_row(&store, host).await else {
                return;
            };
            // Setup may have changed the supervisor's install coordinates
            // without changing the Podman route. That actor's result cannot
            // settle a claim for a newly configured entry.
            if row.entry_uuid != current.entry_uuid || dialed_as != DialedAs::of(&current) {
                return;
            }
            let row = current;
            let ordinary_state = service.ordinary_state(&row);
            // Setup can save the new paths before the manager replaces the
            // old actor. A matching Unreachable actor is enough for a
            // Podman-only host. An actor for different settings says nothing
            // about the host that would receive this claim.
            if ordinary_state.is_none() && service.manager.get().is_some() {
                return;
            }
            let (admission_refusal, displaced) = match &result {
                Ok(ReadyPlace { identity: Ok(identity), .. }) => match service.settle_claim(&store, &row, identity, ordinary_state).await {
                    Ok(Some(PlaceClaim::Refused)) => (Some(CLAIM_NEEDS_REFRESH.into()), None),
                    Ok(Some(PlaceClaim::Owned { displaced })) => (None, displaced),
                    Ok(Some(PlaceClaim::Twin { name, .. })) => (Some(twin_refusal(&name)), None),
                    Ok(Some(PlaceClaim::Changed)) => (Some(CHANGED_PLACE.into()), None),
                    Ok(None) => return,
                    Err(_) => (
                        Some("Farhelm could not record this container host's machine and account. Press Refresh in Settings → Containers to try again.".into()),
                        None,
                    ),
                },
                Ok(_) if ordinary_state.as_ref().is_some_and(is_ordinary_identity_refusal) => (Some(CLAIM_NEEDS_REFRESH.into()), None),
                Ok(ReadyPlace { identity: Err(reason), .. }) => (Some(reason.clone()), None),
                Err(_) => (None, None),
            };
            // Publication is route-bound too. A host edited during the command
            // chain receives no stale success for its new endpoint.
            if let Some(displaced) = displaced {
                let mut cache = service.cache.lock().unwrap();
                if let Some(previous) = cache.probes.get_mut(&displaced) {
                    let name = row.display_name();
                    previous.admission_refusal = Some(twin_refusal(&name));
                }
            }
            if let Ok(current) = current_row(&store, host).await
                && row.entry_uuid == current.entry_uuid
                && dialed_as == DialedAs::of(&current)
                && base_route(&current).ok().as_ref() == Some(&route)
            {
                let mut cache = service.cache.lock().unwrap();
                let previous = cache.probes.get(&host).filter(|probe| probe.route == route);
                let confirmed_lingering_off = confirmed_off(previous, &result);
                cache.last_check_id += 1;
                let check_id = cache.last_check_id;
                cache.probes.insert(
                    host,
                    CachedProbe {
                        check_id,
                        confirmed_lingering_off,
                        route,
                        checked_at: SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs(),
                        observed: Instant::now(),
                        result,
                        failure,
                        admission_refusal,
                    },
                );
            }
            // A moved claim can disable templates. Announce the stored
            // result while publication still excludes invalidation, or it
            // could revoke our permit and suppress the only completion bump.
            drop(refreshing);
        });
        Ok(())
    }
}

/// Only a confirmed change gets these words. Like the guard's own refusal,
/// it answers 409 so the app keeps the explanation even without a warning.
fn lingering_mismatch(host: HostId) -> anyhow::Error {
    tracing::warn!(
        host,
        "container host no longer matches the lingering warning"
    );
    crate::SupervisorError::helm(
        farhelm_proto::ErrorKind::Conflict,
        "This host now reaches a different machine or account. Farhelm changed nothing. Review the updated host status before trying again.".into(),
    ).into()
}

const CHANGED_PLACE: &str = "This container host now reaches a different machine or account. Its SSH destination may have changed outside Farhelm. Restore it and press Refresh in Settings → Containers before starting containers.";
const CLAIM_NEEDS_REFRESH: &str =
    "This container host needs a fresh Podman check. Press Refresh in Settings → Containers.";

/// Claim settlement and publication care only about the admission gate.
/// Never cache a holder's name there. It can change before the next read.
fn is_ordinary_identity_refusal(state: &HostState) -> bool {
    ordinary_identity_refusal(state).is_some()
}

/// Refreshing the Podman check won't resolve a host connection refusal.
/// Name the main window's Hosts panel because the Hosts section in
/// Settings has no Retry or Adopt command.
///
/// A background build or launch failure is free text that the GUI
/// escapes as a whole. Only the live check in `view_for` can carry
/// the ID and holder separately and show them escaped exactly once.
fn ordinary_identity_refusal(state: &HostState) -> Option<&'static str> {
    match state {
        HostState::Duplicate { .. } => Some(crate::manager::DUPLICATE_NOTICE),
        HostState::IdentityMismatch { .. } => Some(
            "This host now reaches a different Farhelm installation. If this is an SSH host, check its SSH address. If you expected this change, open the Hosts panel in the main window and choose Adopt from this host’s menu.",
        ),
        HostState::IdentityUnverified { .. } => Some(
            "Farhelm could not verify the installation on this host. If this is an SSH host, check its SSH address. Open the Hosts panel in the main window and choose Retry from this host’s menu.",
        ),
        _ => None,
    }
}

/// Give the user the winning host and how to resolve two entries that reach
/// one Podman store, including the common case of a copied machine.
fn twin_refusal(name: &str) -> String {
    format!(
        "This host reaches the same machine and account as {name}, so new containers go through {name}. If these are different machines, a copied machine may still have the original machine ID. Give the copy a new machine ID and press Refresh in Settings → Containers. Otherwise, remove one entry or change its destination."
    )
}

/// A cancelled or panicking refresh must release its in-flight admission too.
///
/// Its drop is also where a check's end is announced, after the result (if
/// any) is stored and `refreshing` is off. Announcing at the store instead
/// would let the woken re-read see the new result still marked refreshing,
/// with nothing left to announce the flag clearing. A discarded task must
/// leave the slot alone if another check has already taken it.
struct Refreshing {
    service: Arc<PodmanPlaces>,
    host: HostId,
    permit: Arc<Mutex<Pending>>,
}

impl Refreshing {
    /// Compare permit identity so a task from an earlier route can neither
    /// publish nor clear the current task's slot.
    fn is_current(&self, cache: &Cache) -> bool {
        cache
            .refreshing
            .get(&self.host)
            .is_some_and(|permit| Arc::ptr_eq(permit, &self.permit))
    }
}

impl Drop for Refreshing {
    fn drop(&mut self) {
        {
            let mut cache = self.service.cache.lock().unwrap();
            if !self.is_current(&cache) {
                return;
            }
            cache.refreshing.remove(&self.host);
            *self.permit.lock().unwrap() = Pending::Revoked;
        }
        self.service.changed.notify_waiters();
        self.service.announce();
    }
}

/// Resolve the registry entry again at each asynchronous phase boundary.
/// The numeric key never authorizes reusing an earlier endpoint snapshot.
async fn current_row(store: &HelmStore, host: HostId) -> anyhow::Result<HostRow> {
    store
        .list_hosts()
        .await?
        .into_iter()
        .find(|row| row.id == host)
        .context("the container host is no longer registered")
}

/// Check prerequisites in dependency order so every failure has a specific,
/// bounded diagnosis. Raw command errors and environment values stay private.
#[cfg(any(test, all(target_os = "linux", feature = "test-seams")))]
async fn probe(commands: &dyn PlaceCommands, route: &BaseRoute) -> Result<ReadyPlace, String> {
    probe_inner(commands, route)
        .await
        .map_err(|error| error.to_string())
}

/// Run the production local capability check with a test's private Podman
/// arguments. Even `podman info` can initialize or refresh a Podman store.
#[cfg(all(target_os = "linux", feature = "test-seams"))]
pub async fn probe_local_podman_with_test_storage(
    control_dir: &Path,
    storage_args: &[String],
) -> Result<String, String> {
    struct OwnedStoreProbe<'a> {
        native: SystemPlaceCommands,
        storage_args: &'a [String],
    }

    #[async_trait::async_trait]
    impl PlaceCommands for OwnedStoreProbe<'_> {
        async fn run(&self, route: &BaseRoute, argv: &[String]) -> anyhow::Result<String> {
            if argv.get(1).is_some_and(|arg| arg == "info") {
                let mut args = argv.to_vec();
                args.splice(1..1, self.storage_args.iter().cloned());
                self.native.run(route, &args).await
            } else {
                self.native.run(route, argv).await
            }
        }
    }

    let commands = OwnedStoreProbe {
        native: SystemPlaceCommands::new(control_dir.to_owned()),
        storage_args,
    };
    probe(&commands, &BaseRoute::Local)
        .await
        .map(|ready| ready.version)
}

/// Keep the prerequisite or remedy alongside the command. A successful
/// exit and an omitted JSON reply alone don't explain a refusal.
fn check_failure(reason: String, evidence: Option<CommandFailure>) -> anyhow::Error {
    match evidence {
        Some(command) => command.with_cause(&reason).with_message(reason).into(),
        None => anyhow::Error::msg(reason),
    }
}

/// A cached command already includes the reason from the original check.
fn cached_failure(reason: String, evidence: Option<CommandFailure>) -> anyhow::Error {
    match evidence {
        Some(command) => command.into(),
        None => anyhow::Error::msg(reason),
    }
}

/// Show the tail of a Podman diagnostic after the caller has masked private
/// values. Tensorlake's tail formatter strips unsafe characters, which would
/// make two paths differing by a bidi control look identical. Spell them out
/// first so the escapes count against the display limit. Rust Unicode escapes
/// survive both another pass here and the GUI's own host text escaping.
pub(super) fn shown(text: &str) -> String {
    crate::tensorlake::shell::shown(&escaped_lines(text))
}

/// A composed failure starts with the operation and status. Its stderr
/// alone can already fill the tail budget, so reserve room for the start
/// when wrapping the error or saving it for Settings and launch waiters.
/// Callers must mask private values before either end can be shortened.
pub(crate) fn shown_failure(text: &str) -> String {
    shown_with_tail(text, 2000)
}

/// Keep the same space for the status even when several commands failed.
/// Three such excerpts and their separating newlines must fit inside
/// `shown_failure`, which runs again at publication.
pub(super) fn failure_part(text: &str) -> String {
    shown_with_tail(text, 480)
}

/// A failed build command and its failed absence check share one
/// `failure_part` if cleanup fails too. Two 367-character excerpts and
/// a newline fit before the build adds its step. With the step, the
/// middle can shrink a little, keeping the command status and lookup
/// tail. The lookup remains the source because ownership is unsettled.
pub(super) fn failed_absence_check(command: &str, lookup: anyhow::Error) -> anyhow::Error {
    let command = shown_with_tail(command, 110);
    let check = shown_with_tail(&lookup.to_string(), 110);
    lookup.context(format!("{command}\n{check}"))
}

/// Keep the whole diagnostic when its leading context and tail overlap.
fn shown_with_tail(text: &str, tail: usize) -> String {
    const CONTEXT: usize = 256;
    let escaped = escaped_lines(text);
    let text = escaped.trim();
    if let Some((head_end, _)) = text.char_indices().nth(CONTEXT)
        && let Some((tail_start, _)) = text.char_indices().rev().nth(tail - 1)
        && head_end < tail_start
    {
        return format!("{}…{}", &text[..head_end], &text[tail_start..]);
    }
    text.to_owned()
}

/// Failure text for commands with ordinary stderr. Keep stdout private even
/// on failure since it can carry identity fields or Podman configuration.
pub(super) fn command_failure(reason: &str, output: &CommandResult) -> String {
    let status = output.failure_status();
    let detail = shown(&output.stderr);
    if detail.is_empty() {
        format!("{reason} ({status})")
    } else {
        format!("{reason} ({status}): {detail}")
    }
}

/// Keep the failing prerequisite alongside its diagnosis. Environment
/// reads use a separate path since either stream can contain credentials.
async fn run(
    commands: &dyn PlaceCommands,
    route: &BaseRoute,
    argv: &[impl AsRef<str>],
    reason: &'static str,
) -> anyhow::Result<Observation<String>> {
    run_within(commands, route, argv, reason, Duration::from_secs(20)).await
}

/// [`run`] with a bound of its own, for a check that must take less of the
/// time a launch waits. The command is ended at the bound, not abandoned.
async fn run_within(
    commands: &dyn PlaceCommands,
    route: &BaseRoute,
    argv: &[impl AsRef<str>],
    reason: &'static str,
    timeout: Duration,
) -> anyhow::Result<Observation<String>> {
    run_with_remedy(commands, route, argv, reason, timeout, None).await
}

/// A check can suggest a fix when a failed exit identifies the missing
/// prerequisite. A failed login or an unreadable answer tells us less.
async fn run_with_remedy(
    commands: &dyn PlaceCommands,
    route: &BaseRoute,
    argv: &[impl AsRef<str>],
    reason: &'static str,
    timeout: Duration,
    remedy: Option<&'static str>,
) -> anyhow::Result<Observation<String>> {
    let observation = prerequisite(commands, route, argv, reason, timeout, remedy).await?;
    let evidence = observation.evidence.clone();
    let value = observation.validate_answer(true, |output| {
        String::from_utf8(output.stdout).map_err(|_| anyhow::anyhow!(reason))
    })?;
    Ok(Observation { value, evidence })
}

/// Check the exit before interpreting stdout. Keep the bytes intact so
/// even a non-UTF-8 greeting in the OS reply gets a useful diagnosis.
async fn prerequisite(
    commands: &dyn PlaceCommands,
    route: &BaseRoute,
    argv: &[impl AsRef<str>],
    reason: &'static str,
    timeout: Duration,
    remedy: Option<&str>,
) -> anyhow::Result<Observation<CommandResult>> {
    let argv = argv
        .iter()
        .map(|v| v.as_ref().to_owned())
        .collect::<Vec<_>>();
    let observation = commands
        .observe(route, &argv, timeout, Check::Probe, None)
        .await
        .map_err(|error| {
            let evidence = error.downcast_ref::<CommandFailure>().cloned();
            if let Some(limit) = error.downcast_ref::<crate::transport::SessionLimitRefusal>() {
                return check_failure(limit.to_string(), evidence);
            }
            // Only the local compact view may include the actual error.
            // The same probe can gate an agent launch and a logged retry.
            let command = evidence.unwrap_or_else(|| {
                CommandFailure::reason("Checking the container host", false, &error.to_string())
            });
            let cause = command
                .inline()
                .map(str::to_owned)
                .unwrap_or_else(|| error.to_string());
            let inline = format!("{reason} — {}", shown_failure(&cause).replace('\n', " "));
            let public = match error.downcast_ref::<PlaceStartupFailure>() {
                Some(noise) => format!("{}. {noise}", reason.trim_end_matches('.')),
                None => reason.to_owned(),
            };
            anyhow::Error::new(command.with_inline(inline).with_message(public))
        })?;
    if observation.value.code != Some(0) {
        let inline = command_failure(reason, &observation.value).replace('\n', " ");
        let command = observation.evidence.unwrap_or_else(|| {
            CommandFailure::reason("Checking the container host", false, &inline)
        });
        // SSH can exit 255 without running the command. A signal or a
        // missing exit status likewise says nothing about the prerequisite.
        let (public, inline) = match (observation.value.code, observation.value.signal, remedy) {
            (Some(code), None, Some(fix)) if code != 255 => {
                (format!("{reason}. {fix}"), format!("{inline} — {fix}"))
            }
            _ => (reason.to_owned(), inline),
        };
        return Err(command.with_inline(inline).with_message(public).into());
    }
    Ok(observation)
}

/// Read the machine, uid, account name and setting in the same login.
/// The address may reach a different account by the time the required
/// identity check runs. This optional read cannot replace that check,
/// since even a stuck loginctl must leave the host usable.
const LINGERING_READ: &str = "cat /etc/machine-id && id -u && \
     account=$(id -un) && printf '%s\\n' \"$account\" && \
     LC_ALL=C loginctl show-user -p Linger --value -- \"$account\"";

/// How long the lingering read may hold up a check. It is shorter than a
/// prerequisite's bound because the answer is optional: a stuck `loginctl`
/// must not use up the time a launch waits for its check.
const LINGERING_READ_TIMEOUT: Duration = Duration::from_secs(5);

/// How long the host may take to turn lingering on. It is well past
/// [`crate::sessions::HOST_REPLY_BOUND`], because the reply at that bound says
/// that the host may still turn lingering on: a command ended at that moment
/// would make that untrue.
const LINGERING_ENABLE_TIMEOUT: Duration = Duration::from_secs(60);

/// Only an exact answer paired with the identity that gave it counts.
/// A failed or stuck command leaves the setting unknown.
async fn read_lingering(
    commands: &dyn PlaceCommands,
    route: &BaseRoute,
) -> Option<(PodmanPlaceIdentity, Lingering)> {
    // The command gets the bound itself. A timeout around this call would only
    // drop it, which leaves a stuck `loginctl` running under its shell on a
    // local host.
    let read = run_within(
        commands,
        route,
        &["sh", "-c", LINGERING_READ],
        "could not read whether the container host's account lingers",
        LINGERING_READ_TIMEOUT,
    );
    let output = match read.await {
        Ok(observation) => observation.value,
        Err(error) => {
            tracing::info!(%error, "a container host's lingering is unknown");
            return None;
        }
    };
    let mut lines = output.lines();
    let identity = identity_prefix(&mut lines)?;
    let setting = match (lines.next(), lines.next(), lines.next()) {
        (Some(_), Some("yes"), None) => Lingering::On,
        (Some(account), Some("no"), None) => Lingering::Off {
            admin_command: linger_admin_command(account),
        },
        // The output is the host's own text, so the log only says that it
        // was not an answer.
        _ => {
            tracing::info!("a container host's lingering is unknown: unexpected answer");
            return None;
        }
    };
    Some((identity, setting))
}

/// Retain the exact executable and manager environment from this observation.
/// These inputs belong together and expire together before preparation consumes them.
async fn probe_inner(
    commands: &dyn PlaceCommands,
    route: &BaseRoute,
) -> anyhow::Result<ReadyPlace> {
    let os = prerequisite(
        commands,
        route,
        &["uname", "-s"],
        "could not identify the container host's operating system",
        Duration::from_secs(20),
        None,
    )
    .await?;
    match classify_uname_os(&os.value.stdout) {
        UnameOs::Linux => {}
        UnameOs::Darwin | UnameOs::Other => {
            return Err(check_failure(
                "containers require a Linux host".into(),
                os.evidence,
            ));
        }
        UnameOs::Empty => {
            return Err(check_failure(
                "the host did not report its operating system".into(),
                os.evidence,
            ));
        }
        UnameOs::Unexpected if matches!(route, BaseRoute::Ssh { .. }) => {
            let noise = StartupBannerError::Unexpected;
            let mut text = PreNulExcerpt::default();
            text.append(&os.value.stdout);
            let command = os.evidence.unwrap_or_else(|| {
                CommandFailure::reason("Checking the container host", false, "")
            });
            // The OS check already succeeded at the process level.
            // Hosts records that exit status even when the compact
            // message only needs to explain the unexpected reply.
            let inline = if os.value.stderr.is_empty() {
                noise.to_string()
            } else {
                command_failure(&noise.to_string(), &os.value)
            };
            return Err(startup_check_failure(
                command,
                noise,
                inline,
                Some(text),
                None::<fn(&str) -> String>,
            )
            .into());
        }
        UnameOs::Unexpected => {
            return Err(check_failure(
                "the container host returned unexpected text instead of its operating system"
                    .into(),
                os.evidence,
            ));
        }
    }
    let architecture_error = "could not identify the container host's architecture";
    let architecture = prerequisite(
        commands,
        route,
        &["uname", "-m"],
        architecture_error,
        Duration::from_secs(20),
        None,
    )
    .await?;
    let architecture = architecture.validate(|output| {
        // This is another login. Even after a clean uname -s, a late
        // greeting can run into the architecture or use a different
        // encoding. Keep both cases on the same SSH diagnostic path.
        let Ok(architecture) = std::str::from_utf8(&output.stdout) else {
            return Err(match route {
                BaseRoute::Ssh { .. } => StartupBannerError::Unexpected.into(),
                BaseRoute::Local => anyhow::Error::msg(architecture_error),
            });
        };
        let name = architecture.trim();
        let supported = ["x86_64", "aarch64"];
        if supported.contains(&name) {
            return Ok(name.to_owned());
        }
        if name.is_empty() {
            anyhow::bail!("the container host did not report its architecture");
        }
        if matches!(route, BaseRoute::Ssh { .. }) && !other_uname_token(name, supported) {
            return Err(StartupBannerError::Unexpected.into());
        }
        anyhow::bail!("the container host's architecture is unsupported")
    })?;
    let path = run_with_remedy(
        commands,
        route,
        &["sh", "-c", "command -v podman"],
        "could not find Podman on this host",
        Duration::from_secs(20),
        Some("Install Podman 4.9.3 or later and make sure podman is on PATH for non-interactive commands (for example in /usr/bin)."),
    )
    .await?;
    let podman = path.validate(|path| {
        let podman = PathBuf::from(path.trim());
        anyhow::ensure!(
            podman.is_absolute() && !path.trim().contains('\n'),
            "Podman did not resolve to an absolute executable path"
        );
        Ok(podman)
    })?;
    let info = run(
        commands,
        route,
        &[
            podman
                .to_str()
                .context("Podman's executable path is not text")?,
            "info",
            "--format=json",
        ],
        "Podman could not report its rootless configuration",
    )
    .await?;
    let version = info.validate(|text| validate_info(&text, route))?;
    let proxy = read_proxy(commands, route, None).await?;
    let unit = format!("farhelm-env-probe-{}.scope", uuid::Uuid::new_v4().simple());
    let scope = run_with_remedy(
        commands,
        route,
        &[
            "systemd-run",
            "--user",
            "--scope",
            "--collect",
            "--quiet",
            "--unit",
            &unit,
            "--",
            "true",
        ],
        "the container host cannot run a systemd user scope",
        Duration::from_secs(20),
        Some("Make sure this account has a running systemd user session."),
    )
    .await;
    // This nonce belongs only to this attempt. Stop is safe after a normal
    // collected exit and also cleans up a partially failed scope invocation.
    let _ = run(
        commands,
        route,
        &["systemctl", "--user", "stop", &unit],
        "could not clean up the probe scope",
    )
    .await;
    scope?;
    let reading = read_lingering(commands, route).await;
    // Existing bindings can still need command access when the identity probe
    // fails. Only admission of new work requires a successful identity read.
    let observed = run(
        commands,
        route,
        &["sh", "-c", PLACE_IDENTITY_READ],
        IDENTITY_UNREADABLE,
    )
    .await;
    let identity = observed.and_then(|obs| {
        obs.validate(|output| {
            anyhow::ensure!(
                output.trim_end() != "farhelm-identity-tools-missing",
                "{IDENTITY_TOOLS_MISSING}"
            );
            parse_place_identity(&output).context(IDENTITY_UNREADABLE)
        })
    });
    // Neither a warning nor an "on" that clears one may come from a
    // different login than the one this check admits.
    let lingering = match (reading, &identity) {
        (Some((account, setting)), Ok(admitted)) if &account == admitted => setting,
        _ => Lingering::Unknown,
    };
    let identity_failure = identity
        .as_ref()
        .err()
        .and_then(|e| e.downcast_ref::<CommandFailure>().cloned());
    Ok(ReadyPlace {
        identity: identity.map_err(|e| e.to_string()),
        identity_failure,
        lingering,
        architecture,
        version,
        podman,
        proxy,
    })
}

/// Machine IDs are case-insensitive hex. Reject empty, uninitialized and
/// malformed results without including either raw identity field in errors.
pub(super) fn parse_place_identity(output: &str) -> Option<PodmanPlaceIdentity> {
    let mut lines = output.lines();
    let identity = identity_prefix(&mut lines)?;
    lines.next().is_none().then_some(identity)
}

/// Both reads use the same two identity lines. Each caller checks the
/// rest of its own reply, including the absence of extra lines.
fn identity_prefix(lines: &mut std::str::Lines<'_>) -> Option<PodmanPlaceIdentity> {
    let machine_id = lines.next()?;
    let uid = lines.next()?;
    if uid.is_empty() || !uid.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    PodmanPlaceIdentity::from_parts(machine_id, uid.parse().ok()?)
}

/// Neither stream from a manager read belongs in an error, even if a
/// wrapper reports a transport failure with the environment in its message.
/// Keep the local SSH hint, startup advice and the guard's fixed remedy
/// for a moved host. A direct read already has private command detail.
/// The proxy-directory script has only a message that may include
/// stderr, so recover the fixed advice from the typed error.
pub(super) fn manager_read_failure(error: anyhow::Error) -> anyhow::Error {
    let reason = if let Some(limit) = error.downcast_ref::<crate::transport::SessionLimitRefusal>()
    {
        limit.to_string()
    } else if let Some(startup) = error.downcast_ref::<PlaceStartupFailure>() {
        return cached_failure(
            startup.noise.to_string(),
            error.downcast_ref::<CommandFailure>().cloned(),
        );
    } else if is_place_unverified(&error) {
        error.to_string()
    } else {
        MANAGER_UNREADABLE.to_owned()
    };
    check_failure(reason, error.downcast_ref::<CommandFailure>().cloned())
}

const MANAGER_UNREADABLE: &str = "could not read the systemd user manager environment";

/// A pending probe still needs the command in Hosts if the outer deadline
/// expires. Check::evidence excludes both streams for these commands.
/// Creation reads instead need the proof from the admitted place.
async fn read_manager(
    commands: &dyn PlaceCommands,
    route: &BaseRoute,
    argv: &[String],
    identity: Option<&PodmanPlaceIdentity>,
) -> anyhow::Result<Observation<String>> {
    let timeout = Duration::from_secs(20);
    let observation = match identity {
        Some(identity) => commands
            .run_verified(route, argv, identity, timeout)
            .await
            .map(|value| Observation {
                value,
                evidence: None,
            }),
        None => {
            commands
                .observe(route, argv, timeout, Check::Probe, None)
                .await
        }
    }
    .map_err(manager_read_failure)?;
    let evidence = observation.evidence.clone();
    let value = observation.validate_answer(true, |output| {
        anyhow::ensure!(output.code == Some(0), "{MANAGER_UNREADABLE}");
        String::from_utf8(output.stdout)
            .map_err(|_| anyhow::anyhow!("the user manager returned invalid text"))
    })?;
    Ok(Observation { value, evidence })
}

/// Keep exact proxy values, including empty ones, private to the caller.
/// The systemctl fallback supports hosts without structured busctl output.
/// The probe reads them before it knows the place's identity; a new
/// container's setup reads them again with the identity it was admitted on.
async fn read_proxy(
    commands: &dyn PlaceCommands,
    route: &BaseRoute,
    identity: Option<&PodmanPlaceIdentity>,
) -> anyhow::Result<BTreeMap<String, String>> {
    let mut busctl = vec!["busctl".to_string(), "--user".into()];
    busctl.extend(MANAGER_ENVIRONMENT_BUSCTL_ARGS.map(str::to_string));
    let structured = read_manager(commands, route, &busctl, identity).await;
    let environment = match structured
        .ok()
        .and_then(|answer| ManagerEnvironment::from_busctl_json(&answer.value).ok())
    {
        Some(environment) => environment,
        None => {
            let text = read_manager(
                commands,
                route,
                &[
                    "systemctl".into(),
                    "--user".into(),
                    "show-environment".into(),
                ],
                identity,
            )
            .await?;
            text.validate(|text| {
                ManagerEnvironment::from_show_environment_exact(&text).map_err(|_| {
                    anyhow::anyhow!("the user manager returned an unreadable environment")
                })
            })?
        }
    };
    let mut proxy = BTreeMap::new();
    for name in PROXY_VARIABLES {
        match environment.get_exact(name) {
            ManagerValue::Absent => {}
            ManagerValue::Value(value) => {
                proxy.insert(name.to_string(), value);
            }
            ManagerValue::Unreadable => {
                anyhow::bail!("the user manager returned an unreadable proxy value")
            }
        }
    }
    Ok(proxy)
}

/// Reject unknown configuration instead of inferring rootless/systemd from a
/// successful Podman invocation. The existing semantic-version parser also
/// handles build metadata without letting a 4.9.3 prerelease pass the floor.
fn validate_info(text: &str, route: &BaseRoute) -> anyhow::Result<String> {
    let info: serde_json::Value = serde_json::from_str(text)
        .map_err(|_| anyhow::anyhow!("Podman returned unreadable configuration"))?;
    let host = &info["host"];
    anyhow::ensure!(
        host["security"]["rootless"].as_bool() == Some(true),
        "Podman is not rootless. {}",
        match route {
            BaseRoute::Ssh { .. } => "Add this host with a non-root account instead.",
            BaseRoute::Local => "Run Farhelm under a non-root account instead.",
        }
    );
    anyhow::ensure!(
        host["cgroupVersion"].as_str() == Some("v2"),
        "Podman requires cgroup v2. Enable unified cgroup v2 on this Linux host and reboot."
    );
    // Podman can fall back to cgroupfs when the user manager isn't
    // running. This check precedes the scope probe, so the user may
    // never see systemd-run's own diagnosis.
    anyhow::ensure!(
        host["cgroupManager"].as_str() == Some("systemd"),
        "Podman requires the systemd cgroup manager. Make sure this account has a running systemd user session and that containers.conf does not set cgroup_manager to another value."
    );
    let version = info["version"]["Version"]
        .as_str()
        .context("Podman did not report its version")?;
    let parsed = semver::Version::parse(version)
        .map_err(|_| anyhow::anyhow!("Podman reported an unreadable version"))?;
    anyhow::ensure!(
        parsed >= semver::Version::new(4, 9, 3),
        "Podman {version} is too old. Upgrade to version 4.9.3 or later on this host."
    );
    Ok(version.to_string())
}

#[cfg(test)]
mod lingering_tests;

/// What the reader should witness before virtual time advances.
#[cfg(test)]
#[derive(Clone, Copy)]
pub(super) enum Stall {
    Greeting,
    Command { capture_first: bool },
}

/// Stop the shell with both pipes still open. No descendant can keep
/// either pipe open after the outer deadline drops the owned shell.
/// Pause the clock only once the production reader has seen the greeting
/// or the marker. The caller resumes it once identify returns. Put the
/// capture deadline on either side of the identity check's deadline.
#[cfg(test)]
pub(super) async fn hanging_login(
    route: &BaseRoute,
    argv: &[String],
    timeout: Duration,
    proof: Option<&str>,
    stall: Stall,
) -> anyhow::Result<CommandResult> {
    let started = matches!(stall, Stall::Command { .. });
    let capture_first = matches!(
        stall,
        Stall::Command {
            capture_first: true
        }
    );
    let commands = SystemPlaceCommands {
        login: Some(if started {
            |process, _, _| {
                let mut shell = tokio::process::Command::new("sh");
                shell.args([
                    "-c",
                    "printf '%s' \"$1\"; kill -STOP $$",
                    "fixture",
                    std::str::from_utf8(process.marker.as_ref().unwrap().expected()).unwrap(),
                ]);
                shell
            }
        } else {
            |_, _, _| {
                let mut shell = tokio::process::Command::new("sh");
                shell.args(["-c", "echo private-greeting; kill -STOP $$"]);
                shell
            }
        }),
        ..SystemPlaceCommands::new(PathBuf::new())
    };
    let budget = if capture_first {
        timeout / 2
    } else {
        timeout * 2
    };
    let run = commands.run_bounded(route, argv, budget, proof);
    tokio::pin!(run);
    // identify bounds this wait, including the spawn and pipe read.
    loop {
        assert!(futures_util::poll!(run.as_mut()).is_pending());
        if IDENTITY_STARTUP.with(|slot| {
            slot.get().is_some_and(|state| {
                if started {
                    state.matched()
                } else {
                    state.failure(true) == Some(StartupBannerError::Timeout)
                }
            })
        }) {
            break;
        }
        tokio::task::yield_now().await;
    }
    tokio::time::pause();
    if capture_first {
        // Reaping the stopped process needs real I/O. Don't let the paused
        // clock jump to the outer deadline while the kernel reports its exit.
        tokio::time::advance(budget).await;
        tokio::time::resume();
        let result = run.await;
        assert!(
            result
                .as_ref()
                .is_err_and(|e| e.to_string().contains("timed out"))
        );
        // The caller always resumes after a stall. Cancellation by the
        // outer deadline here would leave the clock running and fail that check.
        tokio::time::pause();
        return result;
    }
    let _ = run.await;
    panic!("the outer identity deadline should cancel this capture")
}

/// No greeting. The shell starts the check, then SSH loses the connection.
/// Sign-in text from the command must not override its acknowledgment.
#[cfg(test)]
pub(super) fn interrupted_command() -> impl PlaceCommands {
    SystemPlaceCommands {
        login: Some(|process, _, _| {
            let mut shell = tokio::process::Command::new("sh");
            shell.args([
                "-c",
                "printf '%s' \"$1\"; echo 'private: Permission denied (publickey).' >&2; exit 255",
                "fixture",
                std::str::from_utf8(process.marker.as_ref().unwrap().expected()).unwrap(),
            ]);
            shell
        }),
        ..SystemPlaceCommands::new(PathBuf::new())
    }
}

/// A login shell that exits before the check without printing anything, as
/// with `/bin/false` or an `exit` in a startup file. Only the missing start
/// marker tells a silent success from a working host.
#[cfg(test)]
pub(super) fn silent_login(succeeds: bool) -> impl PlaceCommands {
    SystemPlaceCommands {
        login: Some(if succeeds {
            |_, _, _| tokio::process::Command::new("true")
        } else {
            |_, _, _| tokio::process::Command::new("false")
        }),
        ..SystemPlaceCommands::new(PathBuf::new())
    }
}

/// The check starts, then stderr runs past what Farhelm captures. That loses
/// the exit status, not the start marker. This doesn't model a startup file
/// that floods stderr before the marker. Capture stops too early to see the
/// marker then, and the host counts as silent.
#[cfg(test)]
pub(super) fn loud_command() -> impl PlaceCommands {
    SystemPlaceCommands {
        login: Some(|process, _, _| {
            let mut shell = tokio::process::Command::new("sh");
            shell.args([
                "-c",
                "printf '%s' \"$1\"; i=0; while [ \"$i\" -lt 1024 ]; do printf 'private%080d' 0 >&2; i=$((i+1)); done",
                "fixture",
                std::str::from_utf8(process.marker.as_ref().unwrap().expected()).unwrap(),
            ]);
            shell
        }),
        ..SystemPlaceCommands::new(PathBuf::new())
    }
}

/// Model a startup file that exits before the requested command. The
/// Forget, address-change and proxy fixtures use the actual capture
/// failure, since all three rely on recognizing its type.
#[cfg(test)]
pub(super) fn interrupted_login() -> impl PlaceCommands {
    SystemPlaceCommands {
        login: Some(|_, _, _| {
            let mut shell = tokio::process::Command::new("sh");
            shell.args(["-c", "echo private-greeting; echo refused >&2; exit 1"]);
            shell
        }),
        ..SystemPlaceCommands::new(PathBuf::new())
    }
}

/// Like [`interrupted_login`], but the login ends with SSH's own failure
/// status, as when a startup file ends in a failing `ssh` of its own. Its
/// error is worded like a refused sign-in to this host, which it isn't.
#[cfg(test)]
pub(super) fn login_failing_after_greeting() -> impl PlaceCommands {
    SystemPlaceCommands {
        login: Some(|_, _, _| {
            let mut shell = tokio::process::Command::new("sh");
            shell.args([
                "-c",
                "echo private-greeting; echo 'inner: Permission denied (publickey).' >&2; exit 255",
            ]);
            shell
        }),
        ..SystemPlaceCommands::new(PathBuf::new())
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// Use the actual SSH command builder, replacing only the local process.
    /// No test here needs a listening SSH server or a real container.
    fn ssh_place() -> BaseRoute {
        BaseRoute::Ssh {
            destination: "place.example".into(),
            access: crate::ssh::SshAccessKind::UserConfig,
            name: crate::access::PlaceName::new("place.example"),
        }
    }

    /// Print a greeting without a final newline, then the real login
    /// shell prefix and a scripted command reply, both on the same pipe.
    fn reply(process: &crate::access::ProcessCommand, text: &str) -> tokio::process::Command {
        let prefix = process.marker.as_ref().unwrap().command_prefix();
        assert!(process.args.last().unwrap().starts_with(&prefix));
        let mut shell = tokio::process::Command::new("sh");
        shell.args([
            "-c",
            &format!("printf hello; {prefix}printf '%s' \"$1\""),
            "fixture",
            text,
        ]);
        shell
    }

    /// Each prerequisite starts its own login. A greeting must neither
    /// contaminate a parsed field nor displace the proof in a later check.
    #[farhelm_testtrace::test]
    async fn greetings_precede_both_the_place_check_and_its_proof() {
        let commands = SystemPlaceCommands {
            login: Some(|process, argv, proof| {
                let text = match argv[0].as_str() {
                    "uname" if argv[1] == "-s" => "Linux",
                    "uname" => "x86_64",
                    "sh" if argv[2] == VERIFY_PLACE_AND_EXEC => {
                        return reply(process, &format!("{}payload", proof.unwrap()));
                    }
                    "sh" if argv[2] == PLACE_IDENTITY_READ => TEST_PLACE_IDENTITY,
                    // The reading names the machine and account it came from, and counts only when they match.
                    "sh" if argv[2] == LINGERING_READ => {
                        return reply(process, &format!("{TEST_PLACE_IDENTITY}dev\nyes\n"));
                    }
                    "sh" => "/usr/bin/podman",
                    "/usr/bin/podman" => {
                        r#"{"version":{"Version":"4.9.3"},"host":{"security":{"rootless":true},"cgroupVersion":"v2","cgroupManager":"systemd"}}"#
                    }
                    "busctl" => r#"{"type":"as","data":["no_proxy=internal"]}"#,
                    "systemd-run" | "systemctl" => "",
                    _ => panic!("unexpected prerequisite {argv:?}"),
                };
                reply(process, text)
            }),
            ..SystemPlaceCommands::new(PathBuf::new())
        };
        let route = ssh_place();
        let ready = probe_inner(&commands, &route).await.unwrap();
        assert_eq!(ready.proxy["no_proxy"], "internal");
        assert_eq!(ready.lingering, Lingering::On);
        let output = PodmanPlaces::with_commands(Arc::new(commands))
            .observe(
                &route,
                &["true".into()],
                Some(&ready.identity.unwrap()),
                Duration::from_secs(5),
                Check::Exists,
            )
            .await
            .unwrap();
        assert_eq!(output.value.stdout, b"payload");
        assert!(!output.evidence.unwrap().detail().contains("hello"));
    }

    /// An early exit 1 can look like confirmed absence. Overflow has
    /// the same risk if the shell exits just as capture kills it. Neither
    /// can be a command result, including over the setup connection or
    /// with private input.
    #[farhelm_testtrace::test]
    async fn an_unmatched_greeting_never_answers_a_place_command() {
        let route = ssh_place();
        let argv = ["true".to_owned()];
        let timeout = Duration::from_secs(10);
        let identity = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        for noise in [StartupBannerError::Ended, StartupBannerError::Overflow] {
            let commands = Arc::new(SystemPlaceCommands {
                login: Some(if noise == StartupBannerError::Ended {
                    |_, _, _| {
                        let mut shell = tokio::process::Command::new("sh");
                        shell.args([
                            "-c",
                            "printf 'private-greeting\\007'; echo password >&2; exit 1",
                        ]);
                        shell
                    }
                } else {
                    |_, _, _| {
                        let mut shell = tokio::process::Command::new("sh");
                        shell.args(["-c", "printf 'private-greeting\\007'; i=0; while [ \"$i\" -lt 1024 ]; do printf '%080d' 0; i=$((i+1)); done"]);
                        shell
                    }
                }),
                ..SystemPlaceCommands::new(PathBuf::new())
            });
            let places = PodmanPlaces::with_commands(commands.clone());
            let error = places
                .observe(&route, &argv, Some(&identity), timeout, Check::Exists)
                .await
                .err()
                .unwrap();
            assert_eq!(format!("{error:#}"), noise.to_string());
            assert!(!format!("{error:#?}").contains("private-greeting"));
            let command = error.downcast_ref::<CommandFailure>().unwrap();
            for text in [command.inline().unwrap(), command.detail()] {
                assert!(
                    text.contains("private-greeting") && !text.contains('\x07'),
                    "{text}"
                );
                assert_eq!(
                    text.contains("[truncated]"),
                    noise == StartupBannerError::Overflow,
                    "{text}"
                );
            }
            for (result, expected) in [
                (
                    commands.run_bounded(&route, &argv, timeout, None).await,
                    "password",
                ),
                (
                    commands
                        .run_on_setup_connection(&route, &argv, timeout, None)
                        .await,
                    "password",
                ),
                (
                    commands
                        .run_with_input(&route, &argv, b"input", timeout, &|s| {
                            s.replace("password", "masked")
                        })
                        .await,
                    "masked",
                ),
            ] {
                let error = result.unwrap_err();
                assert!(error.is::<PlaceStartupFailure>());
                let reason = format!("{error:#}");
                assert!(reason.contains(&noise.to_string()), "{reason}");
                assert!(!reason.contains("private-greeting"));
                if noise == StartupBannerError::Ended {
                    assert!(reason.contains("exit status 1"), "{reason}");
                    assert!(reason.contains(expected), "{reason}");
                    assert_eq!(reason.contains("password"), expected == "password");
                }
            }
        }
    }

    /// A wrapper can echo a digest across the display boundary. A cut
    /// before the scrub would reveal the digest's first bytes.
    #[farhelm_testtrace::test]
    async fn a_greeting_is_scrubbed_before_it_is_cut() {
        let commands = SystemPlaceCommands {
            login: Some(|_, argv, proof| {
                let mut shell = tokio::process::Command::new("sh");
                shell.args([
                    "-c",
                    "printf '%s%s%090d%s%0128d' \"$1\" \"$2\" 0 \"$3\" 0",
                    "fixture",
                    &argv[4],
                    &argv[5],
                    proof.unwrap().trim(),
                ]);
                shell
            }),
            ..SystemPlaceCommands::new(PathBuf::new())
        };
        let identity = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        let (argv, proof) = verified_argv(&["true".into()], &identity);
        let error = commands
            .observe(
                &ssh_place(),
                &argv,
                Duration::from_secs(5),
                Check::Inspect,
                Some(&proof),
            )
            .await
            .err()
            .unwrap();
        let command = error.downcast_ref::<CommandFailure>().unwrap();
        let expected = format!("<redacted><redacted>{:090}<redacted>", 0);
        for text in [command.inline().unwrap(), command.detail()] {
            assert!(
                text.contains(&expected) && text.contains("[truncated]"),
                "{text}"
            );
            for secret in [&argv[4][..16], &argv[5], &proof[..16]] {
                assert!(!text.contains(secret), "{text}");
            }
        }
    }

    /// SSH's own connection failure or a refused channel on the shared
    /// master wins. Hosts and Copy put SSH's error before the unexpected
    /// stdout, with the proof scrubbed, except on a private environment read.
    #[farhelm_testtrace::test]
    async fn ssh_failures_take_precedence_over_an_unmatched_greeting() {
        let commands = SystemPlaceCommands {
            login: Some(|_, argv, proof| {
                // The last argument selects the SSH error even under
                // the guard. Echo its proof on the wrong side of the
                // missing marker, where it can't authenticate a reply.
                let mut shell = tokio::process::Command::new("sh");
                shell.args([
                    "-c",
                    "printf 'private-greeting%s\\007%0130d' \"$2\" 0; echo \"$1\" >&2; exit 255",
                    "fixture",
                    if reads_manager_environment(argv) {
                        "private-stderr"
                    } else {
                        argv.last().unwrap()
                    },
                    proof.unwrap_or_default().trim(),
                ]);
                shell
            }),
            ..SystemPlaceCommands::new(PathBuf::new())
        };
        let route = ssh_place();
        let timeout = Duration::from_secs(5);
        let output = commands
            .run_bounded(&route, &["unreachable".into()], timeout, None)
            .await
            .unwrap();
        assert_eq!(output.code, Some(255));
        assert_eq!(output.stderr.trim(), "unreachable");
        assert!(output.stdout.is_empty());
        let error = commands
            .run_bounded(
                &route,
                &["Session open refused by peer".into()],
                timeout,
                None,
            )
            .await
            .unwrap_err();
        assert!(error.is::<crate::transport::SessionLimitRefusal>());

        let places = PodmanPlaces::with_commands(Arc::new(commands));
        let identity = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        for (stderr, diagnosis) in [
            ("unreachable", "unreachable"),
            ("Session open refused by peer", "SSH session limit"),
        ] {
            let error = places
                .observe(
                    &route,
                    &[stderr.into()],
                    Some(&identity),
                    timeout,
                    Check::Exists,
                )
                .await
                .err()
                .unwrap();
            let public = format!("{error:#}");
            assert!(public.contains(diagnosis), "{public}");
            assert!(!public.contains("private-greeting"));
            assert!(!public.contains("shell startup"));
            let command = error.downcast_ref::<CommandFailure>().unwrap();
            assert!(command.inline().is_none());
            let detail = command.detail();
            let (failure, greeting) = detail.split_once("\nHost output: ").unwrap();
            assert!(failure.contains(&format!("stderr: {stderr:?}")), "{detail}");
            assert!(
                greeting.contains("\nChecking whether the container exists · "),
                "{detail}"
            );
            assert!(detail.contains("private-greeting<redacted>"), "{detail}");
            assert!(!detail.contains('\x07'));
            assert!(detail.contains("stdout [truncated]"), "{detail}");
        }

        let error = read_proxy(places.commands.as_ref(), &route, None)
            .await
            .unwrap_err();
        let command = error.downcast_ref::<CommandFailure>().unwrap();
        assert!(!command.detail().contains("private-greeting"));
        assert!(!command.detail().contains("private-stderr"));
    }

    /// A late writer can still pollute uname after the marker. Its text
    /// belongs only in the desktop diagnosis. An empty reply and a
    /// genuine non-Linux kernel have different remedies. Keep a
    /// kernel's actual name in Hosts alone (R-H3RQE).
    #[farhelm_testtrace::test]
    async fn a_noisy_or_missing_os_reply_is_not_a_non_linux_host() {
        let cases: [(TestLogin, String, Option<&str>); 4] = [
            (
                |process, _, _| reply(process, "late-greeting\nLinux\n"),
                StartupBannerError::Unexpected.to_string(),
                None,
            ),
            (
                |process, _, _| reply(process, ""),
                "the host did not report its operating system".into(),
                None,
            ),
            (
                |process, _, _| reply(process, "Darwin"),
                "containers require a Linux host".into(),
                Some("Darwin"),
            ),
            (
                |process, _, _| reply(process, "FreeBSD"),
                "containers require a Linux host".into(),
                Some("FreeBSD"),
            ),
        ];
        for (login, expected, unsupported) in cases {
            let commands = SystemPlaceCommands {
                login: Some(login),
                ..SystemPlaceCommands::new(PathBuf::new())
            };
            let error = probe_inner(&commands, &ssh_place()).await.err().unwrap();
            assert_eq!(format!("{error:#}"), expected);
            let command = error.downcast_ref::<CommandFailure>().unwrap();
            assert!(!command.detail().contains("hello"));
            if let Some(name) = unsupported {
                assert!(command.detail().contains(name), "{}", command.detail());
                assert!(command.inline().is_none());
            }
            if expected == StartupBannerError::Unexpected.to_string() {
                assert_eq!(
                    command.inline().unwrap(),
                    format!("{expected} Host output: \"late-greeting\\nLinux\\n\"")
                );
                assert!(command.detail().contains("late-greeting"));
                assert!(command.detail().contains("Exit status: 0"));
            }
        }

        // A local check has no SSH startup file to fix.
        let local = FakeCommands {
            replies: Mutex::new(VecDeque::from([(
                "uname".into(),
                Ok("late-greeting\nLinux\n".into()),
            )])),
            seen: Mutex::default(),
        };
        let error = probe_inner(&local, &BaseRoute::Local).await.err().unwrap();
        assert_eq!(
            error.to_string(),
            "the container host returned unexpected text instead of its operating system"
        );
    }

    /// A leading NUL hides the entire reply. The compact message
    /// must stand on its own while Hosts marks the omitted output.
    #[farhelm_testtrace::test]
    async fn a_leading_nul_marks_only_the_command_detail_as_truncated() {
        let commands = SystemPlaceCommands {
            login: Some(|process, _, _| {
                let prefix = process.marker.as_ref().unwrap().command_prefix();
                let mut shell = tokio::process::Command::new("sh");
                shell.args(["-c", &format!("{prefix}printf '\\000hidden'")]);
                shell
            }),
            ..SystemPlaceCommands::new(PathBuf::new())
        };
        let error = probe_inner(&commands, &ssh_place()).await.err().unwrap();
        let command = error.downcast_ref::<CommandFailure>().unwrap();
        assert_eq!(
            command.inline().unwrap(),
            StartupBannerError::Unexpected.to_string()
        );
        assert!(command.detail().contains("stdout [truncated]"));
        assert!(command.detail().contains("Exit status: 0"));
        assert!(!command.detail().contains("hidden"));
    }

    /// A clean OS reply says nothing about the next login. A second
    /// greeting belongs only in Hosts' command detail and must not
    /// make a supported CPU look unsupported. A genuine unknown CPU
    /// keeps its own error. Silence gets no startup advice.
    #[farhelm_testtrace::test]
    async fn a_noisy_architecture_reply_is_not_an_unsupported_cpu() {
        // Only the second login carries the simulated fault.
        fn architecture(
            process: &crate::access::ProcessCommand,
            argv: &[String],
            text: &str,
        ) -> tokio::process::Command {
            reply(process, if argv[1] == "-s" { "Linux" } else { text })
        }
        let cases: [(TestLogin, String); 5] = [
            (
                |process, argv, _| architecture(process, argv, "late-greeting\nx86_64\n"),
                StartupBannerError::Unexpected.to_string(),
            ),
            (
                |process, argv, _| {
                    if argv[1] == "-s" {
                        return reply(process, "Linux");
                    }
                    // Emit a Latin-1 greeting after the real marker.
                    // Decoding the whole reply as UTF-8 would lose the advice.
                    let prefix = process.marker.as_ref().unwrap().command_prefix();
                    let mut shell = tokio::process::Command::new("sh");
                    shell.args([
                        "-c",
                        &format!("{prefix}printf 'late-greeting caf\\351\\nx86_64\\n'"),
                    ]);
                    shell
                },
                StartupBannerError::Unexpected.to_string(),
            ),
            (
                |process, argv, _| architecture(process, argv, "late-greetingaarch64\n"),
                StartupBannerError::Unexpected.to_string(),
            ),
            (
                |process, argv, _| architecture(process, argv, ""),
                "the container host did not report its architecture".into(),
            ),
            (
                |process, argv, _| architecture(process, argv, "ppc64le\n"),
                "the container host's architecture is unsupported".into(),
            ),
        ];
        for (login, expected) in cases {
            let commands = SystemPlaceCommands {
                login: Some(login),
                ..SystemPlaceCommands::new(PathBuf::new())
            };
            let error = probe_inner(&commands, &ssh_place()).await.err().unwrap();
            assert_eq!(format!("{error:#}"), expected);
            let command = error.downcast_ref::<CommandFailure>().unwrap();
            assert_eq!(
                command.detail().contains("late-greeting"),
                expected == StartupBannerError::Unexpected.to_string()
            );
            assert!(command.inline().is_none());
        }
    }

    /// Launch admission consumes the same cached check as the launcher.
    /// The check's reason and remedy must survive even when its excerpt
    /// cannot go to the agent that asked for the launch.
    #[farhelm_testtrace::test]
    async fn a_refused_launch_keeps_the_remedy_and_only_the_desktop_gets_the_greeting() {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let host = store
            .add_ssh_host("place.example", None, None)
            .await
            .unwrap();
        let places = PodmanPlaces::with_commands(Arc::new(interrupted_login()));
        let refusal = places.fresh(&store, host).await.err().unwrap();
        let public = format!(
            "could not identify the container host's operating system. {}",
            StartupBannerError::Ended
        );
        assert_eq!(format!("{refusal:#}"), public);
        let row = current_row(&store, host).await.unwrap();
        assert_eq!(
            places
                .view_for(&row, &[], ProbeAudience::Admission)
                .unwrap()
                .reason
                .unwrap(),
            public
        );
        let inline = places.view(&row, &[]).unwrap().reason.unwrap();
        assert!(
            inline.contains("refused. Host output: \"private-greeting\\n\""),
            "{inline}"
        );
    }

    /// The fallback manager read may carry credentials on either pipe,
    /// even when creation wraps the command in a place verification.
    #[farhelm_testtrace::test]
    async fn even_a_noisy_manager_read_keeps_both_streams_private() {
        let identity = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        for expected in [None, Some(&identity)] {
            let error = read_proxy(&interrupted_login(), &ssh_place(), expected)
                .await
                .unwrap_err();
            let message = StartupBannerError::Ended.to_string();
            assert_eq!(format!("{error:#}"), message);
            if expected.is_none() {
                let command = error.downcast_ref::<CommandFailure>().unwrap();
                assert_eq!(command.inline(), Some(message.as_str()));
                assert!(!command.detail().contains("private-greeting"));
                assert!(!command.detail().contains("refused"));
            }
        }
    }

    /// The command that failed can be unrelated to Podman. Preserve its
    /// transport error and the more specific hint for SSH session limits.
    #[farhelm_testtrace::test]
    async fn probe_reports_transport_errors_and_typed_session_limits() {
        let route = BaseRoute::Ssh {
            destination: "place.example".into(),
            access: crate::ssh::SshAccessKind::UserConfig,
            name: crate::access::PlaceName::new("place.example"),
        };
        let commands =
            FakeCommands {
                replies: Mutex::new(VecDeque::from([
                    (
                        "uname".into(),
                        Err(crate::transport::SessionLimitRefusal::at(
                            &crate::access::PlaceName::new("place.example"),
                        )
                        .into()),
                    ),
                    ("uname".into(), Err(anyhow::anyhow!("connection timed out"))),
                ])),
                seen: Mutex::new(Vec::new()),
            };
        let limit = probe(&commands, &route)
            .await
            .err()
            .expect("the command must fail");
        assert!(
            limit.contains("place.example") && limit.contains("SSH session limit"),
            "{limit}"
        );
        let timeout = probe_inner(&commands, &route)
            .await
            .err()
            .expect("the command must fail");
        assert_eq!(
            timeout.to_string(),
            "could not identify the container host's operating system"
        );
        assert_eq!(
            timeout.downcast_ref::<CommandFailure>().unwrap().inline(),
            Some("could not identify the container host's operating system — connection timed out")
        );
        assert!(commands.replies.lock().unwrap().is_empty());
    }

    /// The ordinary probe and the direct place runner both report the
    /// child's actual refusal. A numeric stdout field could be a UID.
    /// Only the inline version folds lines. Both must reveal controls.
    #[farhelm_testtrace::test]
    async fn failed_probe_and_place_command_quote_only_status_and_stderr() {
        let commands = SystemPlaceCommands::new(PathBuf::new());
        let argv = [
            "sh".to_owned(),
            "-c".into(),
            "echo 123456; printf 'disk\\007\\nfu\u{202e}ll\\n' >&2; exit 23".into(),
        ];
        let refusal = run(&commands, &BaseRoute::Local, &argv, "probe failed")
            .await
            .err()
            .unwrap();
        let direct = commands.run(&BaseRoute::Local, &argv).await.unwrap_err();
        assert_eq!(refusal.to_string(), "probe failed");
        assert_eq!(
            refusal.downcast_ref::<CommandFailure>().unwrap().inline(),
            Some(r"probe failed (exit status 23): disk\u{7} fu\u{202e}ll")
        );
        assert_eq!(
            direct.to_string(),
            "the container host command failed (exit status 23): disk\\u{7}\nfu\\u{202e}ll"
        );
    }

    /// Only the user's own SSH settings keep the shared socket in the helm's
    /// state directory. The length of that directory is therefore no reason to
    /// give for Tailscale SSH, and a short one is no reason at all.
    #[test]
    fn only_a_long_state_directory_with_ordinary_ssh_rules_out_questions() {
        let ssh = |access| BaseRoute::Ssh {
            destination: "containers.example".into(),
            access,
            name: crate::access::PlaceName::new("containers.example"),
        };
        let commands = |control_dir: String| SystemPlaceCommands::new(control_dir.into());
        let long = commands(format!("/{}", "d".repeat(120)));
        let reason = long
            .setup_sign_in_unavailable(&ssh(crate::ssh::SshAccessKind::UserConfig))
            .expect("the socket path is too long");
        assert!(reason.contains("the helm's state directory"), "{reason}");
        assert_eq!(
            long.setup_sign_in_unavailable(&ssh(crate::ssh::SshAccessKind::Tailscale)),
            None
        );
        assert_eq!(
            commands("/d".into())
                .setup_sign_in_unavailable(&ssh(crate::ssh::SshAccessKind::UserConfig)),
            None
        );
    }

    /// A rejected argument fails before a child can run. An unanswered
    /// existence check must keep that diagnosis beside the original exit
    /// status without copying the private invocation into the build error.
    #[farhelm_testtrace::test]
    async fn failed_lookup_spawn_keeps_the_local_cause_without_argv() {
        let commands = SystemPlaceCommands::new(PathBuf::new());
        // A NUL in argv reliably prevents spawn without changing PATH
        // or process limits. Use the local runtime's own error wording.
        let argv = ["private-argument\0".to_owned()];
        let cause = commands
            .process(&BaseRoute::Local, SharedConnection::Supervisor, &argv)
            .await
            .unwrap()
            .command()
            .spawn()
            .unwrap_err();
        assert_eq!(cause.kind(), std::io::ErrorKind::InvalidInput);
        let lookup = commands
            .observe(
                &BaseRoute::Local,
                &argv,
                Duration::from_secs(1),
                Check::Exists,
                None,
            )
            .await
            .err()
            .expect("the lookup must fail before starting sh");
        let error = failed_absence_check("create failed (exit status 23)", lookup);
        let reason = error.to_string();
        assert!(reason.contains("exit status 23"), "{reason}");
        assert!(reason.contains(&cause.to_string()), "{reason}");
        assert!(!reason.contains("private-argument"), "{reason}");
        assert!(
            error
                .downcast_ref::<CommandFailure>()
                .unwrap()
                .detail()
                .contains("private-argument")
        );
    }

    /// A failed stderr drain has no normal command result. Its retained
    /// bytes still explain the failure, while a stdout overflow might
    /// contain a machine ID and must never become diagnostic text.
    #[farhelm_testtrace::test]
    async fn failed_capture_only_reports_the_stderr_prefix() {
        let commands = SystemPlaceCommands::new(PathBuf::new());
        for fd in [1, 2] {
            // Start the second marker at byte 129 of one overflowing
            // line. Split both in argv so only a stream excerpt can
            // contain the words we're looking for.
            let script = format!(
                "printf '%s%0113d%s' overflow-''marker 0 beyond-''cap >&{fd}; \
                 i=0; while [ \"$i\" -lt 1024 ]; do printf '%080d' 0 >&{fd}; i=$((i+1)); done"
            );
            let error = run(
                &commands,
                &BaseRoute::Local,
                &["sh".to_owned(), "-c".into(), script],
                "probe failed",
            )
            .await
            .err()
            .expect("the stream must exceed the cap");
            assert_eq!(error.to_string(), "probe failed");
            let command = error.downcast_ref::<CommandFailure>().unwrap();
            let reason = command.inline().unwrap();
            assert!(reason.contains("exceeded"), "{reason}");
            assert_eq!(reason.contains("overflow-marker"), fd == 2, "{reason}");
            assert_eq!(reason.contains("beyond-cap"), fd == 2, "{reason}");
            assert!(!format!("{error:#?}").contains("overflow-marker"));
            let detail = command.detail();
            assert_eq!(detail.contains("overflow-marker"), fd == 2, "{detail}");
            assert_eq!(detail.contains("[truncated]"), fd == 2, "{detail}");
            assert!(!detail.contains("beyond-cap"), "{detail}");
            assert!(!detail.contains("Exit status:"), "{detail}");
            assert_eq!(detail.matches("exceeded").count(), 1, "{detail}");
        }
    }

    /// A host without a recorded machine is asked with a plain command, which
    /// has no challenge to hide. Its login shell decides how much it prints, and
    /// treating the plain command as a guarded one made a loud login panic the
    /// request instead of giving an answer.
    ///
    /// This route is local, so there is no start marker to show that the
    /// command ran. Stderr over the capture limit alone is no answer, and
    /// the reason names the limit. Over SSH a matched marker still counts as
    /// an answer (R-S6JK2).
    #[farhelm_testtrace::test]
    async fn a_loud_login_without_a_recorded_machine_is_no_answer() {
        /// The production runner, around a command as loud as such a login.
        struct Loud(SystemPlaceCommands);
        #[async_trait::async_trait]
        impl PlaceCommands for Loud {
            async fn run(&self, _: &BaseRoute, _: &[String]) -> anyhow::Result<String> {
                unreachable!("identifying a host uses the bounded runner")
            }
            async fn run_bounded(
                &self,
                route: &BaseRoute,
                argv: &[String],
                timeout: Duration,
                proof: Option<&str>,
            ) -> anyhow::Result<CommandResult> {
                assert_eq!(argv, ["true"], "the premise: nothing guards it");
                let loud = [
                    "sh".to_owned(),
                    "-c".into(),
                    "i=0; while [ \"$i\" -lt 1024 ]; do printf '%080d' 0 >&2; i=$((i+1)); done"
                        .into(),
                ];
                self.0.run_bounded(route, &loud, timeout, proof).await
            }
        }
        let places =
            PodmanPlaces::with_commands(Arc::new(Loud(SystemPlaceCommands::new(PathBuf::new()))));
        let answer = places
            .identify(
                &BaseRoute::Local,
                SharedConnection::Supervisor,
                None,
                tokio::time::Instant::now() + Duration::from_secs(20),
            )
            .await;
        let PlaceAnswer::NoAnswer(reason) = answer else {
            panic!("a login that cannot be read is no answer");
        };
        assert!(reason.contains("exceeded"), "{reason}");
    }

    /// The fallback and the creation-time reread both handle a whole
    /// environment. A failed read can echo unrelated credentials too.
    #[farhelm_testtrace::test]
    async fn manager_read_errors_never_quote_either_environment_command() {
        let identity = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        for expected in [None, Some(&identity)] {
            let program = |name: &str| {
                if expected.is_some() {
                    "sh".to_owned()
                } else {
                    name.to_owned()
                }
            };
            let commands = FakeCommands {
                replies: Mutex::new(VecDeque::from([
                    (program("busctl"), Err(anyhow::anyhow!("TOKEN=bus-secret"))),
                    (
                        program("systemctl"),
                        Err(anyhow::anyhow!("TOKEN=fallback-secret")),
                    ),
                ])),
                seen: Mutex::default(),
            };
            let error = read_proxy(&commands, &BaseRoute::Local, expected)
                .await
                .unwrap_err();
            assert_eq!(format!("{error:#}"), MANAGER_UNREADABLE);
            let seen = commands.seen.lock().unwrap();
            assert_eq!(seen.len(), 2);
            assert!(seen[0].iter().any(|arg| arg == "busctl"));
            assert!(seen[1].ends_with(&[
                "systemctl".into(),
                "--user".into(),
                "show-environment".into()
            ]));
        }
    }

    /// An unproven manager response normally goes through the missing-proof
    /// diagnostic, which quotes stderr. Neither it nor a proven nonzero
    /// exit may include any part of the environment.
    #[farhelm_testtrace::test]
    async fn failed_manager_command_stays_private_with_or_without_proof() {
        struct Manager(bool);
        #[async_trait::async_trait]
        impl PlaceCommands for Manager {
            async fn run(&self, _: &BaseRoute, _: &[String]) -> anyhow::Result<String> {
                unreachable!("creation must use the verified route")
            }
            async fn run_bounded(
                &self,
                _: &BaseRoute,
                argv: &[String],
                _: Duration,
                proof: Option<&str>,
            ) -> anyhow::Result<CommandResult> {
                assert_eq!(argv[2], VERIFY_PLACE_AND_EXEC);
                let proof = proof.expect("wrapped manager read");
                Ok(CommandResult {
                    code: Some(1),
                    signal: None,
                    stdout: format!("{}TOKEN=private-output", if self.0 { proof } else { "" })
                        .into_bytes(),
                    stderr: "TOKEN=private-error".into(),
                })
            }
        }
        let identity = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        for proven in [true, false] {
            let error = read_proxy(&Manager(proven), &BaseRoute::Local, Some(&identity))
                .await
                .unwrap_err();
            assert_eq!(format!("{error:#}"), MANAGER_UNREADABLE);
        }
    }

    /// Each answer belongs to one expected command. An unexpected command
    /// fails the fixture instead of silently obtaining a successful response.
    struct FakeCommands {
        replies: Mutex<VecDeque<(String, anyhow::Result<String>)>>,
        seen: Mutex<Vec<Vec<String>>>,
    }

    #[async_trait::async_trait]
    impl PlaceCommands for FakeCommands {
        async fn run(&self, _route: &BaseRoute, argv: &[String]) -> anyhow::Result<String> {
            self.seen.lock().unwrap().push(argv.to_vec());
            let (program, reply) = self
                .replies
                .lock()
                .unwrap()
                .pop_front()
                .expect("unexpected command");
            assert_eq!(argv[0], program);
            reply
        }
    }

    /// Forget holds the last reply of a real probe across host removal. Share
    /// its script so a new prerequisite can't turn that reply into a failure.
    pub(in crate::environment) fn successful_check() -> Arc<dyn PlaceCommands> {
        scripted_places(&[TEST_PLACE_IDENTITY])
    }

    /// A successful capability check with a caller-chosen identity answer.
    /// Each requested answer is consumed only after the preceding probe ran.
    fn scripted_places(identities: &[&str]) -> Arc<FakeCommands> {
        let replies = identities.iter().flat_map(|identity| {
            let lingering = format!("{identity}dev\nyes\n");
            [
                ("uname", "Linux"),
                ("uname", "x86_64"),
                ("sh", "/usr/bin/podman"),
                ("/usr/bin/podman", r#"{"version":{"Version":"4.9.3"},"host":{"security":{"rootless":true},"cgroupVersion":"v2","cgroupManager":"systemd"}}"#),
                ("busctl", r#"{"type":"as","data":[]}"#),
                ("systemd-run", ""),
                ("systemctl", ""),
                ("sh", lingering.as_str()),
                ("sh", *identity),
            ]
            .map(|(program, reply)| (program.into(), Ok(reply.into())))
        });
        Arc::new(FakeCommands {
            replies: Mutex::new(replies.collect()),
            seen: Mutex::new(Vec::new()),
        })
    }

    /// A mux refusal can first appear on the last command of an otherwise
    /// usable probe. Both the probe and a direct start need the session
    /// limit hint in the detail that survives the next retry.
    /// Older bindings can still use the runtime, and the public check
    /// must not acquire the raw SSH error.
    #[farhelm_testtrace::test]
    async fn identity_read_keeps_session_limit_and_private_command_separate() {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let host = store
            .add_ssh_host("place.example", None, None)
            .await
            .unwrap();
        let commands = scripted_places(&[TEST_PLACE_IDENTITY]);
        let refusal = crate::transport::SessionLimitRefusal::at(&crate::access::PlaceName::new(
            "place.example",
        ));
        let diagnostic = CommandFailure::new(
            "Checking the container host",
            true,
            "ssh".as_ref(),
            &[],
            None,
            b"private fallback failure",
            &[],
        );
        let start = session_limit(
            &crate::access::PlaceName::new("place.example"),
            Some(Check::Start),
            Some(diagnostic.clone()),
        );
        assert_eq!(format!("{start:#}"), refusal.to_string());
        let detail = start.downcast_ref::<CommandFailure>().unwrap().detail();
        assert!(detail.contains(&refusal.to_string()));
        assert!(detail.contains("private fallback failure"));
        commands.replies.lock().unwrap().back_mut().unwrap().1 = Err(session_limit(
            &crate::access::PlaceName::new("place.example"),
            Some(Check::Probe),
            Some(diagnostic),
        ));
        let places = PodmanPlaces::with_commands(commands);
        let expected = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        let error = places
            .runtime(&store, host, Some(&expected))
            .await
            .err()
            .expect("identity was not verified");
        assert!(error.to_string().contains("SSH session limit"));
        assert_eq!(format!("{error:#}"), error.to_string());
        assert!(!format!("{error:?}").contains("private fallback failure"));
        let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
        assert!(detail.contains("private fallback failure"));
        assert_eq!(detail.matches(refusal.to_string().as_str()).count(), 1);
        let view = places
            .view(&current_row(&store, host).await.unwrap(), &[])
            .unwrap();
        assert_eq!(view.reason.as_deref(), Some(error.to_string().as_str()));
        assert!(places.runtime(&store, host, None).await.is_ok());
    }

    /// A successful exit on a rootful host would leave only the command
    /// and exit code if omitting the configuration also lost the diagnosis.
    #[farhelm_testtrace::test]
    async fn probe_detail_explains_a_successful_but_unusable_info_reply() {
        let commands = SystemPlaceCommands::new(PathBuf::new());
        let argv = ["podman".into(), "info".into(), "--format=json".into()];
        let process = commands
            .process(&BaseRoute::Local, SharedConnection::Supervisor, &argv)
            .await
            .unwrap();
        let output = CommandResult {
            code: Some(0),
            signal: None,
            stdout: br#"{"host":{"security":{"rootless":false}},"other":"private-data"}"#.to_vec(),
            stderr: String::new(),
        };
        let observation = Observation {
            evidence: Some(Check::Probe.evidence(&process, false, Some(&output), &argv, None)),
            value: String::from_utf8(output.stdout).unwrap(),
        };
        let error = observation
            .validate(|text| validate_info(&text, &BaseRoute::Local))
            .unwrap_err();
        let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
        assert!(detail.contains("podman info --format=json"));
        assert!(detail.contains("Exit status: 0"));
        assert!(detail.contains("Podman is not rootless"));
        assert!(!detail.contains("private-data"));
    }

    /// A wrapper can exit successfully while printing a failure in place of
    /// Podman's JSON. Exercise real capture and make the diagnostic words
    /// absent from argv so showing the command alone cannot pass the test.
    #[farhelm_testtrace::test]
    async fn successful_probe_with_unexpected_text_keeps_the_error_private() {
        let commands = SystemPlaceCommands::new(PathBuf::new());
        let result = run(
            &commands,
            &BaseRoute::Local,
            &["sh", "-c", "printf '%s %s' pecu''liar fail''ure"],
            "probe failed",
        )
        .await
        .unwrap();
        let error = result
            .validate(|text| validate_info(&text, &BaseRoute::Local))
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "Podman returned unreadable configuration"
        );
        assert!(
            error
                .downcast_ref::<CommandFailure>()
                .unwrap()
                .detail()
                .contains("peculiar failure")
        );
    }

    /// Podman often names the container before the runtime explains
    /// why it could not start. Keep both, including errors following an
    /// unrelated structured reply.
    #[farhelm_testtrace::test]
    fn podman_errors_survive_container_ids_and_json() {
        let id = "fe".repeat(32);
        let cause = format!("Error: unable to start container \"{id}\": crun: OCI runtime error");
        let message = format!(
            "{id}\n{{\n  \"Labels\": \"private-label\"\n}}\n{cause}\n[error] unknown {{option}}\n"
        );
        assert_eq!(
            check_excerpt(&message),
            format!("{cause}\n[error] unknown {{option}}\n")
        );
    }

    /// A command wrapper and an unparseable inspection can both print
    /// protocol data. None of the challenge, proof, labels or manager
    /// environment belongs in the display copy.
    #[farhelm_testtrace::test]
    async fn inspection_and_manager_data_stay_out_of_command_details() {
        let identity = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        let (argv, proof) = verified_argv(&["podman".into(), "inspect".into()], &identity);
        let commands = SystemPlaceCommands::new(PathBuf::new());
        let process = commands
            .process(&BaseRoute::Local, SharedConnection::Supervisor, &argv)
            .await
            .unwrap();
        let output = CommandResult {
            code: Some(125),
            signal: None,
            stdout: format!(
                "{proof}unusual inspection failure {} {}\n{{\"Labels\":\"private-label\"}}",
                argv[4], argv[5]
            )
            .into_bytes(),
            stderr: format!(
                "[wrapper] unusual error{proof}{}beyond-cap",
                "x".repeat(128)
            ),
        };
        let failure = Check::Inspect.evidence(&process, false, Some(&output), &argv, Some(&proof));
        // Lifecycle refusals can include stderr. An extra copy from the
        // public message would undo the proof filtering and the line cap.
        let observation = Observation {
            evidence: Some(failure),
            value: accept_verified(&BaseRoute::Local, output, &argv, &proof, shown).unwrap(),
        };
        let error = observation
            .validate::<()>(|result| anyhow::bail!("{}", shown(&result.stderr)))
            .unwrap_err();
        assert!(error.to_string().contains("beyond-cap"));
        assert!(!error.to_string().contains(proof.trim()));
        let detail = error.downcast_ref::<CommandFailure>().unwrap().detail();
        assert!(detail.contains("unusual inspection failure"));
        assert!(detail.contains("unusual error"));
        for secret in [
            &argv[4],
            &argv[5],
            proof.trim(),
            "private-label",
            "beyond-cap",
        ] {
            assert!(!detail.contains(secret));
        }
        let argv = [
            "systemctl".into(),
            "--user".into(),
            "show-environment".into(),
        ];
        let process = commands
            .process(&BaseRoute::Local, SharedConnection::Supervisor, &argv)
            .await
            .unwrap();
        let output = CommandResult {
            code: Some(0),
            signal: None,
            stdout: b"HTTPS_PROXY=private-credential".to_vec(),
            stderr: "private-credential".into(),
        };
        let failure = Check::Probe.evidence(&process, false, Some(&output), &argv, None);
        assert!(!failure.detail().contains("private-credential"));
    }

    /// Duplicate place entries refuse new work. Their cached capability is
    /// still usable to check a container bound before it became a twin.
    #[farhelm_testtrace::test]
    async fn twin_admission_does_not_take_away_runtime_capabilities() {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let first = store
            .add_ssh_host("place-one.test", None, None)
            .await
            .unwrap();
        let second = store
            .add_ssh_host("place-two.test", None, None)
            .await
            .unwrap();
        let places = PodmanPlaces::with_commands(scripted_places(&[
            TEST_PLACE_IDENTITY,
            TEST_PLACE_IDENTITY,
        ]));

        assert!(places.fresh(&store, first).await.is_ok());
        let refusal = places
            .fresh(&store, second)
            .await
            .err()
            .expect("twin must refuse new work");
        assert!(
            refusal
                .to_string()
                .contains("same machine and account as place-one.test")
        );
        let second_row = current_row(&store, second).await.unwrap();
        assert!(!places.view(&second_row, &[]).unwrap().usable);
        let (_, ready) = places.runtime(&store, second, None).await.unwrap();
        assert_eq!(ready.podman, PathBuf::from("/usr/bin/podman"));
    }

    /// Why this matters: an existing container's commands reuse the cached
    /// place check, whose route text cannot show that `~/.ssh/config` now
    /// points the alias at another machine. Without comparing identities the
    /// container's next command would go to the wrong host; with a second
    /// cache keyed by identity (ruled out by the plan) it would cost more
    /// state than the sanity check is worth.
    ///
    /// Specification: with the cache holding place B, a lookup expecting A
    /// refreshes the check exactly once and, still seeing B, refuses with the
    /// changed-destination reason; once the route answers as A again, the next
    /// lookup expecting A refreshes and succeeds; a lookup expecting nothing
    /// takes the cached result as before.
    #[farhelm_testtrace::test]
    async fn runtime_refreshes_once_for_a_moved_identity_and_recovers_when_it_returns() {
        const MOVED: &str = "ab001122aabbccddeeff001122aabbcc\n1000\n";
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let host = store.add_ssh_host("place.test", None, None).await.unwrap();
        let commands = scripted_places(&[TEST_PLACE_IDENTITY, MOVED, MOVED, TEST_PLACE_IDENTITY]);
        let places = PodmanPlaces::with_commands(commands.clone());
        let original = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        let moved = parse_place_identity(MOVED).unwrap();
        let probes = || {
            commands
                .seen
                .lock()
                .unwrap()
                .iter()
                .filter(|argv| {
                    argv[0] == "sh" && argv.get(2).map(String::as_str) == Some(PLACE_IDENTITY_READ)
                })
                .count()
        };

        let (_, ready) = places.runtime(&store, host, None).await.unwrap();
        assert_eq!(ready.identity.as_ref().ok(), Some(&original));
        let (_, ready) = places.runtime(&store, host, Some(&moved)).await.unwrap();
        assert_eq!(
            ready.identity.as_ref().ok(),
            Some(&moved),
            "the premise: the route now answers as another machine"
        );
        assert_eq!(probes(), 2);

        let refusal = places
            .runtime(&store, host, Some(&original))
            .await
            .err()
            .expect("a moved place is refused");
        assert_eq!(refusal.to_string(), ssh_place_unverified());
        assert_eq!(probes(), 3, "exactly one refresh before refusing");
        let (_, ready) = places.runtime(&store, host, None).await.unwrap();
        assert_eq!(
            ready.identity.as_ref().ok(),
            Some(&moved),
            "a lookup with no expectation takes the cache"
        );
        assert_eq!(probes(), 3);

        let (_, ready) = places.runtime(&store, host, Some(&original)).await.unwrap();
        assert_eq!(
            ready.identity.as_ref().ok(),
            Some(&original),
            "restoring the destination recovers the place"
        );
        assert_eq!(probes(), 4);
    }

    /// A check that moves an unused claim can also disable templates. Its
    /// single completion bump must expose the new result and the cleared
    /// refreshing flag before an invalidation can withdraw the permit.
    #[farhelm_testtrace::test]
    async fn a_moved_claim_is_announced_before_publication_unlocks() {
        use crate::rest_harness::{FleetBuilder, HostScript, local_id};

        let builder = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("local".into()),
                ..Default::default()
            })
            .await
            .place_commands(scripted_places(&[TEST_PLACE_IDENTITY]));
        let (builder, host) = builder.ssh("place.example", HostScript::default()).await;
        let harness = builder.start().await;
        harness
            .await_refreshed(local_id(&harness.store).await)
            .await;
        harness.await_refreshed(host).await;
        let row = current_row(&harness.store, host).await.unwrap();
        assert!(row.host_identity.is_none());
        let expected = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        let mut previous = expected.clone();
        previous.uid += 1;
        assert_eq!(
            harness
                .store
                .claim_podman_place(&row, previous, None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None })
        );
        let places = &harness.state.podman_places;
        let observations = Arc::new(Mutex::new(Vec::new()));
        // A subscriber can wake after the publisher has released the lock.
        // Sample inside the bump so either drop order is distinguishable.
        harness.manager.events().observe_bumps({
            let places = Arc::clone(places);
            let observations = Arc::clone(&observations);
            move || {
                let locked = places.claim_publication.try_lock().is_err();
                let cache = places.cache.lock().unwrap();
                let identity = cache
                    .probes
                    .get(&host)
                    .and_then(|probe| probe.result.as_ref().ok())
                    .and_then(|ready| ready.identity.as_ref().ok())
                    .cloned();
                observations.lock().unwrap().push((
                    cache.refreshing.contains_key(&host),
                    identity,
                    locked,
                ));
            }
        });
        places.fresh(&harness.store, host).await.unwrap();
        assert_eq!(
            harness.store.podman_place_identity(host).await.unwrap(),
            Some(expected.clone())
        );
        assert_eq!(
            *observations.lock().unwrap(),
            [(true, None, false), (false, Some(expected), true)]
        );
    }

    /// Settings shows this error beside its own Hosts section. Point to
    /// the main window in both cases and reserve Adopt for an expected
    /// replacement. An unverified peer gave us no ID to adopt.
    #[farhelm_testtrace::test]
    fn ordinary_identity_remedies_point_to_the_main_hosts_panel() {
        let changed = ordinary_identity_refusal(&HostState::IdentityMismatch {
            recorded: "old".into(),
            reported: "new".into(),
        })
        .unwrap();
        let unverified = ordinary_identity_refusal(&HostState::IdentityUnverified {
            recorded: "old".into(),
        })
        .unwrap();
        for (message, action) in [(changed, "Adopt"), (unverified, "Retry")] {
            assert!(
                message.contains(&format!(
                    "Hosts panel in the main window and choose {action} from this host’s menu"
                )),
                "{message}"
            );
        }
        assert!(changed.contains("If you expected this change"), "{changed}");
        assert!(!unverified.contains("Adopt"), "{unverified}");
    }

    /// An ordinary supervisor can refuse its registered identity even when
    /// the Podman endpoint is otherwise usable and has no competing claim.
    #[farhelm_testtrace::test]
    async fn ordinary_identity_mismatch_refuses_container_admission() {
        use crate::rest_harness::{FleetBuilder, HostScript};
        use crate::store::DialedAs;

        let builder = FleetBuilder::new()
            .await
            .place_commands(scripted_places(&[TEST_PLACE_IDENTITY, TEST_PLACE_IDENTITY]));
        let (builder, usable) = builder
            .ssh(
                "place-without-supervisor.test",
                HostScript {
                    reachable: false,
                    ..HostScript::default()
                },
            )
            .await;
        let (builder, host) = builder
            .ssh(
                "place-reinstalled.test",
                HostScript {
                    identity: Some("new-install".into()),
                    ..HostScript::default()
                },
            )
            .await;
        let row = current_row(builder.store(), host).await.unwrap();
        builder
            .store()
            .record_first_contact(host, &DialedAs::of(&row), "previous-install")
            .await
            .unwrap();
        let harness = builder.start().await;
        harness
            .await_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await;

        let places = &harness.state.podman_places;
        assert!(places.fresh(&harness.store, usable).await.is_ok());
        let refusal = places
            .fresh(&harness.store, host)
            .await
            .err()
            .expect("identity mismatch must block new work");
        assert!(
            refusal
                .to_string()
                .contains("different Farhelm installation")
        );
        assert!(!places.view(&row, &[]).unwrap().usable);
        assert!(places.runtime(&harness.store, host, None).await.is_ok());
        assert!(
            places.fresh(&harness.store, usable).await.is_ok(),
            "the refused actor did not displace the usable place"
        );
    }

    /// Adoption changes the accepted supervisor without changing the route.
    /// The previous installation's unused place claim and check must expire
    /// at that boundary even when no one has asked to check the new host.
    #[farhelm_testtrace::test]
    async fn adoption_clears_the_previous_podman_check_and_unused_claim() {
        use crate::rest_harness::{FleetBuilder, HostScript};

        let builder = FleetBuilder::new()
            .await
            .place_commands(scripted_places(&[TEST_PLACE_IDENTITY]));
        let (builder, host) = builder
            .ssh(
                "place.example",
                HostScript {
                    identity: Some("before".into()),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_state(host, HostState::is_connected).await;
        let places = &harness.state.podman_places;
        assert!(places.fresh(&harness.store, host).await.is_ok());

        harness
            .fleet
            .edit(host, |script| script.identity = Some("after".into()));
        harness.manager.retry_now(host).await.unwrap();
        harness
            .await_state(host, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await;
        let before = current_row(&harness.store, host).await.unwrap();
        assert!(places.view(&before, &[]).unwrap().checked_at.is_some());
        assert!(
            harness
                .store
                .podman_place_identity(host)
                .await
                .unwrap()
                .is_some()
        );
        let mut adopted_row = before.clone();
        adopted_row.host_identity = Some("after".into());
        assert!(
            harness
                .manager
                .state_for_registry_row(&adopted_row)
                .is_none(),
            "a late refusal about the old installation cannot settle a check for the adopted row",
        );
        assert_eq!(places.view(&adopted_row, &[]).unwrap().checked_at, None);

        harness.manager.adopt(host, "after").await.unwrap();
        let after = current_row(&harness.store, host).await.unwrap();
        assert_eq!(after.host_identity.as_deref(), Some("after"));
        assert_eq!(places.view(&after, &[]).unwrap().checked_at, None);
        assert_eq!(
            harness.store.podman_place_identity(host).await.unwrap(),
            None
        );
    }

    /// A reinstall can leave an unused place claim on the old host entry
    /// while another entry connects to the new installation. The stale
    /// ordinary claim must not prevent both entries from settling on a
    /// single usable place.
    #[farhelm_testtrace::test]
    async fn verified_supervisor_takes_unused_place_from_refused_incumbent() {
        use crate::rest_harness::{FleetBuilder, HostScript};
        use crate::store::DialedAs;

        let builder = FleetBuilder::new()
            .await
            .place_commands(scripted_places(&[TEST_PLACE_IDENTITY, TEST_PLACE_IDENTITY]));
        let reinstalled = |reachable| HostScript {
            reachable,
            identity: Some("new-install".into()),
            ..HostScript::default()
        };
        let (builder, former) = builder.ssh("former-place.test", reinstalled(true)).await;
        let (builder, next) = builder.ssh("next-place.test", reinstalled(false)).await;
        let row = current_row(builder.store(), former).await.unwrap();
        let identity = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        builder
            .store()
            .record_first_contact(former, &DialedAs::of(&row), "previous-install")
            .await
            .unwrap();
        assert_eq!(
            builder
                .store()
                .claim_podman_place(&row, identity.clone(), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None })
        );
        let harness = builder.start().await;
        harness
            .await_state(former, |state| {
                matches!(state, HostState::IdentityMismatch { .. })
            })
            .await;
        // If the new entry wins the hello first, the former entry sees a
        // duplicate. Keep the new entry down until the mismatch is visible.
        harness.fleet.edit(next, |script| script.reachable = true);
        assert!(harness.manager.retry_now(next).await.unwrap());
        harness
            .await_state(next, |state| {
                matches!(state, HostState::Connected { identity: Some(id), .. } if id == "new-install")
            })
            .await;

        let places = &harness.state.podman_places;
        assert!(places.fresh(&harness.store, next).await.is_ok());
        assert!(
            !harness
                .store
                .owns_podman_place(row, identity)
                .await
                .unwrap()
        );
        assert!(places.fresh(&harness.store, former).await.is_err());
        assert!(places.runtime(&harness.store, former, None).await.is_ok());
    }

    /// A refused incumbent can point to a third registry entry. That hello
    /// cannot identify the challenger, but its own verified connection can
    /// take ownership of the unused Podman place.
    #[farhelm_testtrace::test]
    async fn verified_supervisor_takes_unused_place_from_third_host_duplicate() {
        use crate::rest_harness::{FleetBuilder, HostScript};

        let builder = FleetBuilder::new()
            .await
            .place_commands(scripted_places(&[TEST_PLACE_IDENTITY]));
        let install = |identity: &str| HostScript {
            identity: Some(identity.into()),
            ..HostScript::default()
        };
        let (builder, former) = builder
            .ssh("former-place.test", install("other-install"))
            .await;
        let (builder, other) = builder
            .ssh("other-place.test", install("other-install"))
            .await;
        let (builder, next) = builder
            .ssh("next-place.test", install("next-install"))
            .await;
        for (host, name) in [(former, "previous-install"), (other, "other-install")] {
            let row = current_row(builder.store(), host).await.unwrap();
            builder
                .store()
                .record_first_contact(host, &DialedAs::of(&row), name)
                .await
                .unwrap();
        }
        let former_row = current_row(builder.store(), former).await.unwrap();
        assert_eq!(
            former_row.host_identity.as_deref(),
            Some("previous-install")
        );
        let identity = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        assert_eq!(
            builder
                .store()
                .claim_podman_place(&former_row, identity.clone(), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None })
        );
        let harness = builder.start().await;
        harness.await_state(former, |state| {
            matches!(state, HostState::Duplicate { twin, identity } if *twin == other && identity == "other-install")
        }).await;
        harness.await_state(next, |state| {
            matches!(state, HostState::Connected { identity: Some(id), .. } if id == "next-install")
        }).await;
        harness
            .state
            .podman_places
            .fresh(&harness.store, next)
            .await
            .unwrap();
        let next_row = current_row(&harness.store, next).await.unwrap();
        assert!(
            harness
                .store
                .owns_podman_place(next_row, identity)
                .await
                .unwrap()
        );
        assert!(
            harness
                .store
                .podman_place_identity(former)
                .await
                .unwrap()
                .is_none()
        );
    }

    /// A duplicate hello refuses new containers without recording first
    /// contact. A check that finds another machine must still clear the old
    /// choices. Leave the new place unclaimed so an accidental attempt at
    /// ownership would succeed.
    #[farhelm_testtrace::test]
    async fn duplicate_hello_releases_a_moved_claim_without_taking_the_new_place() {
        use crate::rest_harness::{FleetBuilder, HostScript};
        use crate::store::{assert_container_choices, claimed_container_host};

        let builder = FleetBuilder::new()
            .await
            .place_commands(scripted_places(&[TEST_PLACE_IDENTITY]));
        let (builder, host) = builder
            .ssh(
                "duplicate.test",
                HostScript {
                    identity: Some("origin".into()),
                    ..HostScript::default()
                },
            )
            .await;
        // The entry that supplied the create history owns this installation.
        let (_, old) = claimed_container_host(builder.store(), host).await;
        let owner = builder
            .store()
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.host_identity.as_deref() == Some("origin"))
            .unwrap()
            .id;
        let observed = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        assert_ne!(old, observed);
        let harness = builder.start().await;
        harness
            .await_state(
                host,
                |state| matches!(state, HostState::Duplicate { twin, .. } if *twin == owner),
            )
            .await;
        let store = &harness.store;
        let row = current_row(store, host).await.unwrap();
        assert!(row.host_identity.is_none());
        assert_eq!(store.podman_place_identity(host).await.unwrap(), Some(old));
        assert_container_choices(store, Some(host)).await;

        let places = &harness.state.podman_places;
        // A fresh check that fails after launch admission can surface
        // as free text. It mustn't include a pre-escaped ID.
        let failure = places.fresh(store, host).await.err().unwrap().to_string();
        assert!(
            failure.contains("Hosts panel in the main window"),
            "{failure}"
        );
        assert!(
            !failure.contains("origin") && !failure.contains("<U+"),
            "{failure}"
        );
        let (_, ready) = places.runtime(store, host, None).await.unwrap();
        assert_eq!(ready.identity.unwrap(), observed);
        assert_eq!(
            places.cache.lock().unwrap().probes[&host]
                .admission_refusal
                .as_deref(),
            Some(CLAIM_NEEDS_REFRESH)
        );
        assert_eq!(store.podman_place_identity(host).await.unwrap(), None);
        assert_container_choices(store, None).await;
    }

    /// A duplicate hello can identify the ordinary owner even when that
    /// owner's supervisor is down. A Podman-only check can then reunite the
    /// claims if the duplicate has no recorded resources.
    #[farhelm_testtrace::test]
    async fn duplicate_hello_settles_place_for_unreachable_supervisor() {
        use crate::rest_harness::{FleetBuilder, HostScript};
        use crate::store::DialedAs;

        let builder = FleetBuilder::new()
            .await
            .place_commands(scripted_places(&[TEST_PLACE_IDENTITY]));
        let (builder, owner) = builder
            .ssh(
                "ordinary-owner.test",
                HostScript {
                    reachable: false,
                    ..HostScript::default()
                },
            )
            .await;
        let (builder, twin) = builder
            .ssh(
                "duplicate.test",
                HostScript {
                    identity: Some("ordinary-install".into()),
                    ..HostScript::default()
                },
            )
            .await;
        let row = current_row(builder.store(), owner).await.unwrap();
        builder
            .store()
            .record_first_contact(owner, &DialedAs::of(&row), "ordinary-install")
            .await
            .unwrap();
        let twin_row = current_row(builder.store(), twin).await.unwrap();
        let identity = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        assert_eq!(
            builder
                .store()
                .claim_podman_place(&twin_row, identity.clone(), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None })
        );
        let harness = builder.start().await;
        harness
            .await_state(owner, |state| {
                matches!(state, HostState::Unreachable { .. })
            })
            .await;
        harness
            .await_state(twin, |state| {
                matches!(state, HostState::Duplicate { twin, identity }
                if *twin == owner && identity == "ordinary-install")
            })
            .await;

        let places = &harness.state.podman_places;
        assert!(places.fresh(&harness.store, owner).await.is_ok());
        assert!(
            harness
                .store
                .owns_podman_place(row, identity)
                .await
                .unwrap()
        );
    }

    /// An unusable identity or missing verifier tools refuses only new work.
    /// Existing bindings can still get ordinary command access.
    #[farhelm_testtrace::test]
    async fn unreadable_identity_only_refuses_new_work() {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let host = store.list_hosts().await.unwrap()[0].id;
        for (output, reason) in [
            (
                "00000000000000000000000000000000\n1000\n",
                IDENTITY_UNREADABLE,
            ),
            ("farhelm-identity-tools-missing\n", IDENTITY_TOOLS_MISSING),
        ] {
            let places = PodmanPlaces::with_commands(scripted_places(&[output]));
            let refusal = places
                .fresh(&store, host)
                .await
                .err()
                .expect("unusable identity must block new work");
            assert_eq!(refusal.to_string(), reason);
            let (_, ready) = places.runtime(&store, host, None).await.unwrap();
            assert_eq!(ready.identity, Err(reason.into()));
        }
    }

    /// Fail one prerequisite in an otherwise successful probe. Returning
    /// a plain error models the timeout path, where there is no exit to
    /// interpret. The text-only fake can't supply a nonzero exit or signal.
    struct FailedPrerequisite {
        script: Arc<FakeCommands>,
        program: &'static str,
        /// A timeout gives no reply. A stopped command does reply, but
        /// its exit code and signal can both be absent.
        exit: Option<(Option<i32>, Option<i32>)>,
    }

    #[async_trait::async_trait]
    impl PlaceCommands for FailedPrerequisite {
        async fn run(&self, route: &BaseRoute, argv: &[String]) -> anyhow::Result<String> {
            self.script.run(route, argv).await
        }

        async fn observe(
            &self,
            route: &BaseRoute,
            argv: &[String],
            timeout: Duration,
            check: Check,
            proof: Option<&str>,
        ) -> anyhow::Result<Observation<CommandResult>> {
            let mut answer = self
                .script
                .observe(route, argv, timeout, check, proof)
                .await?;
            if argv[0] == self.program {
                if self.program == "sh" {
                    assert_eq!(argv[2], "command -v podman");
                } else {
                    assert_eq!(argv[1], "--user");
                }
                let Some((code, signal)) = self.exit else {
                    anyhow::bail!("command timed out");
                };
                answer.value = CommandResult {
                    code,
                    signal,
                    stdout: b"private".to_vec(),
                    stderr: "access\ndenied".into(),
                };
            }
            Ok(answer)
        }
    }

    /// A transport failure at the Podman lookup or scope check doesn't
    /// tell us to install anything. When the command does fail, both
    /// audiences get the remedy but only the local one gets stderr.
    #[farhelm_testtrace::test]
    async fn only_a_failed_prerequisite_exit_gets_setup_advice() {
        for (program, reason, remedy) in [
            (
                "sh",
                "could not find Podman on this host",
                "Install Podman 4.9.3 or later and make sure podman is on PATH for non-interactive commands (for example in /usr/bin).",
            ),
            (
                "systemd-run",
                "the container host cannot run a systemd user scope",
                "Make sure this account has a running systemd user session.",
            ),
        ] {
            for (exit, detail, advise) in [
                (
                    Some((Some(1), None)),
                    "(exit status 1): access denied",
                    true,
                ),
                (
                    Some((Some(255), None)),
                    "(exit status 255): access denied",
                    false,
                ),
                (
                    Some((None, Some(9))),
                    "(terminated by signal 9): access denied",
                    false,
                ),
                (
                    Some((None, None)),
                    "(Farhelm stopped the command): access denied",
                    false,
                ),
                (None, "— command timed out", false),
            ] {
                let commands = FailedPrerequisite {
                    script: scripted_places(&[TEST_PLACE_IDENTITY]),
                    program,
                    exit,
                };
                let error = probe_inner(&commands, &ssh_place()).await.err().unwrap();
                let command = error.downcast_ref::<CommandFailure>().unwrap();
                let inline = format!("{reason} {detail}");
                if advise {
                    assert_eq!(error.to_string(), format!("{reason}. {remedy}"));
                    assert_eq!(command.inline().unwrap(), format!("{inline} — {remedy}"));
                } else {
                    assert_eq!(error.to_string(), reason);
                    assert_eq!(command.inline().unwrap(), inline);
                }
            }
        }
    }

    /// Check the minimum supported version as well as each correction.
    /// A rootful SSH host needs a different login. Changing the user
    /// running Farhelm locally would leave that login untouched.
    #[farhelm_testtrace::test]
    fn podman_info_requires_version_rootless_and_systemd_cgroup_v2() {
        let info = serde_json::json!({
            "version": {"Version": "4.9.3"},
            "host": {"security": {"rootless": true}, "cgroupVersion": "v2", "cgroupManager": "systemd"}
        });
        assert_eq!(
            validate_info(&info.to_string(), &BaseRoute::Local).unwrap(),
            "4.9.3"
        );
        for (pointer, value, route, reason) in [
            (
                "/host/security/rootless",
                serde_json::json!(false),
                BaseRoute::Local,
                "Podman is not rootless. Run Farhelm under a non-root account instead.",
            ),
            (
                "/host/security/rootless",
                serde_json::json!(false),
                ssh_place(),
                "Podman is not rootless. Add this host with a non-root account instead.",
            ),
            (
                "/host/cgroupVersion",
                serde_json::json!("v1"),
                BaseRoute::Local,
                "Podman requires cgroup v2. Enable unified cgroup v2 on this Linux host and reboot.",
            ),
            (
                "/host/cgroupManager",
                serde_json::json!("cgroupfs"),
                BaseRoute::Local,
                "Podman requires the systemd cgroup manager. Make sure this account has a running systemd user session and that containers.conf does not set cgroup_manager to another value.",
            ),
            (
                "/version/Version",
                serde_json::json!("4.9.2"),
                BaseRoute::Local,
                "Podman 4.9.2 is too old. Upgrade to version 4.9.3 or later on this host.",
            ),
        ] {
            let mut invalid = info.clone();
            *invalid.pointer_mut(pointer).unwrap() = value;
            assert_eq!(
                validate_info(&invalid.to_string(), &route)
                    .unwrap_err()
                    .to_string(),
                reason
            );
        }
    }

    /// Structured manager values retain spaces, quotes, dollars, newlines and
    /// explicit empty assignments. Public status must never serialize them.
    #[farhelm_testtrace::test]
    async fn probe_preserves_proxy_values_and_collects_its_owned_scope() {
        let proxy = "https://user:p a'ss@$proxy.example/\nline";
        let replies = [
            ("uname", "Linux\n".to_string()),
            ("uname", "x86_64\n".to_string()),
            ("sh", "/usr/bin/podman\n".to_string()),
            ("/usr/bin/podman", serde_json::json!({
                "version": {"Version": "4.9.3"},
                "host": {"security": {"rootless": true}, "cgroupVersion": "v2", "cgroupManager": "systemd"}
            }).to_string()),
            ("busctl", serde_json::json!({"type": "as", "data": [
                format!("https_proxy={proxy}"), "HTTP_PROXY=".to_string()
            ]}).to_string()),
            ("systemd-run", String::new()),
            ("systemctl", String::new()),
            ("sh", format!("{TEST_PLACE_IDENTITY}dev\nyes\n")),
            ("sh", TEST_PLACE_IDENTITY.into()),
        ];
        let commands = FakeCommands {
            replies: Mutex::new(
                replies
                    .into_iter()
                    .map(|(name, reply)| (name.into(), Ok(reply)))
                    .collect(),
            ),
            seen: Mutex::new(Vec::new()),
        };
        let ready = probe(&commands, &BaseRoute::Local).await.unwrap();
        assert_eq!(ready.proxy.get("https_proxy").unwrap(), proxy);
        assert_eq!(ready.proxy.get("HTTP_PROXY").unwrap(), "");
        let seen = commands.seen.lock().unwrap();
        let unit = seen[5].iter().find(|arg| arg.ends_with(".scope")).unwrap();
        assert!(unit.starts_with("farhelm-env-probe-"));
        assert_eq!(seen[6], ["systemctl", "--user", "stop", unit]);
        assert!(commands.replies.lock().unwrap().is_empty());
        let view = ProbeView {
            duplicate_identity: None,
            check_id: Some(1),
            lingering_target: None,
            lingering_unverified: false,
            checked_at: Some(1),
            refreshing: false,
            usable: true,
            reason: None,
            lingering_command: None,
            architecture: Some(ready.architecture),
            version: Some(ready.version),
        };
        let json = serde_json::to_string(&view).unwrap();
        assert!(!json.contains("proxy") && !json.contains("/usr/bin"));
    }

    /// A provider timeout can happen while a child runs or while the
    /// next step has yet to spawn. Only the first case has a command.
    /// Abandon the wait at a named boundary in each case.
    #[farhelm_testtrace::test]
    async fn cancellation_observes_only_the_pending_command() {
        let mut slot = None;
        let child = CommandFailure::new(
            "Checking the container state",
            true,
            "ssh".as_ref(),
            &[],
            None,
            &[],
            &[],
        );
        {
            let attempt = observe_status_command(&mut slot, async {
                Pending::record(|| Pending::Child(child.clone()));
                std::future::pending::<()>().await;
            });
            tokio::pin!(attempt);
            assert!(futures_util::poll!(attempt.as_mut()).is_pending());
        }
        assert_eq!(slot.as_ref(), Some(&child));
        let commands = SystemPlaceCommands::new(PathBuf::new());
        let completed = tokio::sync::Notify::new();
        // A real captured child must clear the slot even if the provider
        // then stalls before returning its answer.
        tokio::select! {
            _ = observe_status_command(&mut slot, async {
                run(&commands, &BaseRoute::Local, &["true"], "local check failed").await.unwrap();
                assert!(ACTIVE.with(|active| matches!(*active.lock().unwrap(), Pending::Idle)));
                completed.notify_one();
                std::future::pending::<()>().await;
            }) => unreachable!(),
            result = tokio::time::timeout(Duration::from_secs(5), completed.notified()) => result.expect("local child did not finish"),
        }
        assert!(slot.is_none());
    }

    /// Background refreshes must join per host and leave reads immediately
    /// available while commands are held. An installation change prevents an
    /// in-flight probe from settling an old actor's claim. A retarget discards
    /// both completed and in-flight observations, even across a text restore.
    /// Actors timing out on the shared probe can each report its current
    /// command until that permit is revoked.
    #[farhelm_testtrace::test]
    async fn refresh_is_background_deduplicated_and_route_bound() {
        struct HeldCommands {
            entered: tokio::sync::Notify,
            release: tokio::sync::Notify,
            calls: std::sync::atomic::AtomicUsize,
            hold: std::sync::atomic::AtomicBool,
        }
        #[async_trait::async_trait]
        impl PlaceCommands for HeldCommands {
            async fn run(&self, _route: &BaseRoute, argv: &[String]) -> anyhow::Result<String> {
                self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let answer = match argv[0].as_str() {
                    "uname" if argv[1] == "-s" => {
                        if self.hold.load(std::sync::atomic::Ordering::Relaxed) {
                            Pending::record(|| Pending::Child(CommandFailure::new(
                                "Checking the container host", true, "ssh".as_ref(), &["uname".into()], None, &[], &[],
                            )));
                            self.entered.notify_one();
                            self.release.notified().await;
                            Pending::record(|| Pending::Idle);
                        }
                        "Linux".to_string()
                    }
                    "uname" => "x86_64".to_string(),
                    "sh" if argv[2] == PLACE_IDENTITY_READ => TEST_PLACE_IDENTITY.into(),
                    "sh" => "/usr/bin/podman".to_string(),
                    "/usr/bin/podman" => serde_json::json!({
                        "version": {"Version": "4.9.3"},
                        "host": {"security": {"rootless": true}, "cgroupVersion": "v2", "cgroupManager": "systemd"}
                    }).to_string(),
                    "busctl" => r#"{"type":"as","data":[]}"#.to_string(),
                    "systemd-run" | "systemctl" => String::new(),
                    other => panic!("unexpected command {other}"),
                };
                Ok(answer)
            }
        }
        /// Wait on the completion signal shared by the real cache waiters.
        async fn wait_for_probe(service: &PodmanPlaces, row: &HostRow) {
            tokio::time::timeout(Duration::from_secs(2), async {
                loop {
                    let changed = service.changed.notified();
                    tokio::pin!(changed);
                    changed.as_mut().enable();
                    if !service.view(row, &[]).unwrap().refreshing {
                        break;
                    }
                    changed.await;
                }
            })
            .await
            .expect("the released fake probe still has a pending cache entry");
        }
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        let host = store
            .add_ssh_host("before.example", None, None)
            .await
            .unwrap();
        let row = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        let commands = Arc::new(HeldCommands {
            entered: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
            calls: std::sync::atomic::AtomicUsize::new(0),
            hold: std::sync::atomic::AtomicBool::new(true),
        });
        let service = PodmanPlaces::with_commands(commands.clone());
        // Abandon the actor's status lookup while its shared refresh
        // is still running. A second actor can join that same command.
        let mut slot = None;
        tokio::select! {
            _ = observe_status_command(&mut slot, service.runtime(&store, host, None)) => panic!("runtime returned before the probe was released"),
            result = tokio::time::timeout(Duration::from_secs(2), commands.entered.notified()) => result.expect("runtime never started the shared probe"),
        }
        assert!(slot.as_ref().unwrap().detail().contains("uname"));
        assert_eq!(commands.calls.load(std::sync::atomic::Ordering::SeqCst), 1);
        // The first probe is held inside its command. A second task would
        // own a service reference as soon as it was queued, before it ran
        // any commands, so the command count alone cannot witness a join.
        let references = Arc::strong_count(&service);
        let mut joined = None;
        let admitted = tokio::sync::Notify::new();
        tokio::select! {
            _ = observe_status_command(&mut joined, async {
                service.refresh(store.clone(), host).await.unwrap();
                admitted.notify_one();
                std::future::pending::<()>().await;
            }) => unreachable!(),
            result = tokio::time::timeout(Duration::from_secs(2), admitted.notified()) => result.expect("second actor never joined the existing probe"),
        }
        assert_eq!(joined, slot);
        assert_eq!(Arc::strong_count(&service), references);
        assert!(service.view(&row, &[]).unwrap().refreshing);
        assert!(!service.view(&row, &[]).unwrap().usable);
        assert_eq!(
            store
                .plant_remote_paths_for_tests(host, "/fixture/farhelm", "/fixture/state")
                .await,
            1,
        );
        let configured = current_row(&store, host).await.unwrap();
        assert_eq!(base_route(&row).unwrap(), base_route(&configured).unwrap());
        commands.release.notify_one();
        wait_for_probe(&service, &configured).await;
        assert!(!service.view(&configured, &[]).unwrap().usable);
        assert!(store.podman_place_identity(host).await.unwrap().is_none());
        let identity = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        assert_eq!(
            store
                .claim_podman_place(&row, identity.clone(), None, None)
                .await
                .unwrap(),
            None,
            "the transaction must recheck install coordinates too",
        );
        let row = configured;
        service.refresh(store.clone(), host).await.unwrap();
        tokio::time::timeout(Duration::from_secs(2), commands.entered.notified())
            .await
            .expect("the newly configured entry must start a fresh check");
        commands.release.notify_one();
        wait_for_probe(&service, &row).await;
        assert!(service.view(&row, &[]).unwrap().usable);
        assert!(service.ready(&row).is_ok());
        service
            .retarget(&store, host, "before.example")
            .await
            .unwrap();
        assert!(
            service.view(&row, &[]).unwrap().usable,
            "a no-op retains the claim"
        );
        assert!(
            store
                .owns_podman_place(row.clone(), identity.clone())
                .await
                .unwrap()
        );
        service.refresh(store.clone(), host).await.unwrap();
        tokio::time::timeout(Duration::from_secs(2), commands.entered.notified())
            .await
            .expect("the second probe must already be in flight");
        let permit = service.cache.lock().unwrap().refreshing[&host].clone();
        service
            .retarget(&store, host, "after.example")
            .await
            .unwrap();
        // The abandoned task still holds its permit, but no waiter
        // may show its old destination as the current command.
        assert!(
            Pending::Refresh(Arc::downgrade(&permit))
                .snapshot()
                .is_none()
        );
        let changed = current_row(&store, host).await.unwrap();
        assert!(!service.view(&changed, &[]).unwrap().usable);
        assert!(service.ready(&changed).is_err());
        service
            .retarget(&store, host, "before.example")
            .await
            .unwrap();
        let restored = current_row(&store, host).await.unwrap();
        assert!(!service.view(&restored, &[]).unwrap().usable);
        commands.release.notify_one();
        // Retarget removed the slot, so only the probe's own reference can
        // witness its exit. Wait for that before checking for publication.
        tokio::time::timeout(Duration::from_secs(2), async {
            while Arc::strong_count(&permit) > 1 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the abandoned probe must exit after its held command answers");
        assert!(!service.view(&restored, &[]).unwrap().usable);
        assert!(
            !store.owns_podman_place(restored, identity).await.unwrap(),
            "the pre-edit probe cannot re-claim the restored destination"
        );

        // Refresh on the edited host must start while the abandoned
        // route's probe is still waiting for its remote answer.
        service.refresh(store.clone(), host).await.unwrap();
        tokio::time::timeout(Duration::from_secs(2), commands.entered.notified())
            .await
            .expect("the check from the old route must be in flight");
        service
            .retarget(&store, host, "after.example")
            .await
            .unwrap();
        commands
            .hold
            .store(false, std::sync::atomic::Ordering::Relaxed);
        tokio::time::timeout(Duration::from_secs(2), service.fresh(&store, host))
            .await
            .expect("a fresh check must not wait for the abandoned route")
            .expect("the current endpoint passes its check");
        assert!(service.view(&changed, &[]).unwrap().usable);
        commands.release.notify_one();
    }

    /// Setup saves install coordinates before replacing the host actor. A
    /// probe in that interval must wait for a matching actor to settle a
    /// claim. An unreachable supervisor on a reconciled place remains valid.
    #[farhelm_testtrace::test]
    async fn refresh_waits_for_the_actor_matching_the_saved_install() {
        use crate::rest_harness::{FleetBuilder, HostScript};

        let builder = FleetBuilder::new()
            .await
            .place_commands(scripted_places(&[TEST_PLACE_IDENTITY, TEST_PLACE_IDENTITY]));
        let offline = |state: &HostState| matches!(state, HostState::Unreachable { .. });
        let (builder, host) = builder
            .ssh(
                "place.example",
                HostScript {
                    reachable: false,
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_state(host, offline).await;
        let places = &harness.state.podman_places;
        assert_eq!(
            harness
                .store
                .plant_remote_paths_for_tests(host, "/fixture/farhelm", "/fixture/state")
                .await,
            1,
        );
        let row = current_row(&harness.store, host).await.unwrap();
        assert!(harness.manager.state_for_registry_row(&row).is_none());
        assert!(places.fresh(&harness.store, host).await.is_err());
        assert!(
            harness
                .store
                .podman_place_identity(host)
                .await
                .unwrap()
                .is_none()
        );
        assert!(!places.view(&row, &[]).unwrap().usable);

        harness.manager.sync_registry().await.unwrap();
        harness.await_state(host, offline).await;
        assert!(
            harness
                .manager
                .state_for_registry_row(&row)
                .is_some_and(|state| offline(&state))
        );
        assert!(places.fresh(&harness.store, host).await.is_ok());
    }

    /// Run the production guard and capture layer with shell functions that
    /// supply a fixture identity. A real command's status 1 counts only
    /// after the guard evaluates and proves the expected account and machine.
    /// A failure before the guard runs (a shell exiting 1, or 255 standing in
    /// for SSH failing to connect) is reported as an unreachable host with its
    /// bounded diagnostic tail. The guard's 125 reports a changed destination, and a
    /// shell that echoes the nonce instead of proving the place is refused.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn absence_needs_a_same_shell_place_proof() {
        struct ShellFixture {
            system: SystemPlaceCommands,
            before_guard: &'static str,
        }
        #[async_trait::async_trait]
        impl PlaceCommands for ShellFixture {
            async fn run(&self, _: &BaseRoute, _: &[String]) -> anyhow::Result<String> {
                unreachable!("a second identity command cannot prove the command's own route")
            }

            async fn run_bounded(
                &self,
                route: &BaseRoute,
                argv: &[String],
                timeout: Duration,
                proof: Option<&str>,
            ) -> anyhow::Result<crate::provisioning::CommandResult> {
                assert_eq!(argv[2], VERIFY_PLACE_AND_EXEC);
                assert!(
                    argv[4].len() == 64 && argv[4].bytes().all(|byte| byte.is_ascii_hexdigit())
                );
                let mut args = argv.to_vec();
                args[2] = format!("{}\n{}", self.before_guard, args[2]);
                self.system.run_bounded(route, &args, timeout, proof).await
            }
        }

        let directory = tempfile::tempdir().unwrap();
        let mut commands = ShellFixture {
            system: SystemPlaceCommands::new(directory.path().into()),
            before_guard: "cat() { echo FE001122AABBCCDDEEFF001122AABBCC; }; id() { echo 1000; }",
        };
        let command = [
            "sh".into(),
            "-c".into(),
            "printf '%s' \"$1\"; exit 1".into(),
            "test-command".into(),
            "a quoted ' argument".into(),
        ];
        let mut expected = parse_place_identity(TEST_PLACE_IDENTITY).unwrap();
        let output = commands
            .run_verified(
                &BaseRoute::Local,
                &command,
                &expected,
                Duration::from_secs(5),
            )
            .await
            .unwrap();
        assert_eq!((output.code, output.signal), (Some(1), None));
        assert_eq!(output.stdout, b"a quoted ' argument");

        expected.uid += 1;
        let error = commands
            .run_verified(
                &BaseRoute::Local,
                &command,
                &expected,
                Duration::from_secs(5),
            )
            .await
            .unwrap_err();
        assert_eq!(error.to_string(), CONTAINER_PLACE_UNVERIFIED);
        let missed = [
            "sh".into(),
            "-c".into(),
            VERIFY_PLACE_AND_EXEC.into(),
            "test-guard".into(),
            place_digest(&expected, "unused-proof", PlaceDigest::Check),
            "unused-proof".into(),
            "sh".into(),
            "-c".into(),
            "echo unexpected".into(),
        ];
        let output = commands
            .run_bounded(&BaseRoute::Local, &missed, Duration::from_secs(5), None)
            .await
            .unwrap();
        assert!(
            output.stdout.is_empty(),
            "the mismatched shell must leave the command unsent"
        );
        assert_eq!(output.code, Some(125));

        // A shell can exit before any verification. Its 1 is not Podman
        // absence, and since the check never ran it is not reported as a
        // changed destination either.
        commands.before_guard = "printf '%03000d\\n\\007no route to host\\n' 0 >&2; exit 1";
        expected.uid -= 1;
        let error = commands
            .run_verified(
                &BaseRoute::Local,
                &command,
                &expected,
                Duration::from_secs(5),
            )
            .await
            .unwrap_err();
        let message = error.to_string();
        let detail = message
            .strip_prefix("Farhelm could not reach this container host (exit status 1): ")
            .expect("the transport exit must keep its status and diagnostic");
        assert_eq!(detail.chars().count(), 2000);
        assert!(detail.ends_with(r" \u{7}no route to host"));
        assert!(!detail.contains('\u{0007}'));

        // SSH's own 255 for a host that cannot be reached is the common case.
        commands.before_guard = "exit 255";
        let error = commands
            .run_verified(
                &BaseRoute::Local,
                &command,
                &expected,
                Duration::from_secs(5),
            )
            .await
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "Farhelm could not reach this container host (exit status 255)."
        );

        // A shell that skips the guard and echoes the nonce it was handed,
        // then runs the command, has not proved the place: the nonce is in
        // argv for anyone to repeat, and the proof needs the machine ID.
        commands.before_guard = "printf '%s\\n' \"$2\"; shift 2; exec \"$@\"";
        let error = commands
            .run_verified(
                &BaseRoute::Local,
                &command,
                &expected,
                Duration::from_secs(5),
            )
            .await
            .expect_err("an echoed nonce is not a proof");
        // The command's own exit 1 shows the forged shell reached `exec`: only
        // the missing proof rejected its output.
        assert_eq!(
            error.to_string(),
            "Farhelm could not reach this container host (exit status 1).",
            "the forged output is an error, never Podman's answer"
        );
    }

    /// A missing busctl must not add a new place prerequisite. systemctl's
    /// escaped values still reach the provider exactly, including empty ones.
    #[farhelm_testtrace::test]
    async fn probe_falls_back_to_exact_systemctl_environment() {
        let info = serde_json::json!({
            "version": {"Version": "4.9.3"},
            "host": {"security": {"rootless": true}, "cgroupVersion": "v2", "cgroupManager": "systemd"}
        }).to_string();
        let replies = vec![
            ("uname".into(), Ok("Linux".into())),
            ("uname".into(), Ok("x86_64".into())),
            ("sh".into(), Ok("/usr/bin/podman".into())),
            ("/usr/bin/podman".into(), Ok(info)),
            ("busctl".into(), Err(anyhow::anyhow!("unavailable"))),
            (
                "systemctl".into(),
                Ok("https_proxy=$'space \\'quote\\' $dollar\\nline'\nHTTP_PROXY=\n".into()),
            ),
            ("systemd-run".into(), Ok(String::new())),
            ("systemctl".into(), Ok(String::new())),
            ("sh".into(), Ok(format!("{TEST_PLACE_IDENTITY}dev\nyes\n"))),
            ("sh".into(), Ok(TEST_PLACE_IDENTITY.into())),
        ];
        let commands = FakeCommands {
            replies: Mutex::new(replies.into()),
            seen: Mutex::new(Vec::new()),
        };
        let ready = probe(&commands, &BaseRoute::Local).await.unwrap();
        assert_eq!(ready.proxy["https_proxy"], "space 'quote' $dollar\nline");
        assert_eq!(ready.proxy["HTTP_PROXY"], "");
        assert!(commands.replies.lock().unwrap().is_empty());
    }
}
